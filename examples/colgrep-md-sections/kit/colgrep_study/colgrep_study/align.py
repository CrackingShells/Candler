"""Align a tool output to the pool: which lines of which files did the agent see (v1 §Efficiency).

Each output line is hashed with the pool's own `line_hash` and looked up in `lines.sqlite`. A line
that is unique in the pool (`"distinct"`) anchors a run: the output lines that follow it match the
file's next lines. Coverage and extent come from the matched lines, never from flags. Prefixes
(`cat -n`, `grep -n`, `path:`) are stripped first. An operand named by the command is looked at first;
without one, a path must be anchored by at least `min_anchors` distinct lines.
"""

from __future__ import annotations

import fnmatch
import json
import re
import shlex
import sqlite3
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path

KIT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(KIT / "pool"))
from build_pool import line_hash  # noqa: E402  (the one definition of the line convention)

CORPUS = "/srv/corpus/"
MIN_ANCHORS = 3  # distinctive lines an unnamed file needs before it counts as shown
WHOLE = 0.95  # a file is `whole` when at least this share of its non-blank lines was shown
_MAJORITY = 0.6
_TAB = re.compile(r"^\s*\d+\t")
_GREPN = re.compile(r"^(?:(?P<path>[^:\n]+?)[:-])?\d+[:-]")
_PATHCOLON = re.compile(r"^(?P<path>[^:\s]+):")
_CODE_EXT = {".py", ".rs", ".sh", ".js", ".ts", ".jq"}
_TOKEN = re.compile(r"[\w./\[\]\-+@]+")
_CHUNK = 500


@dataclass
class Shown:
    """The lines of one pool file that one output showed."""

    path: str
    kind: str
    lines: set[int] = field(default_factory=set)  # pool line numbers, 1-based
    chars: int = 0  # characters of the matched output lines, newline included
    anchors: int = 0


class LineIndex:
    """`lines.sqlite` and `manifest.json`, opened once per request and read-only."""

    def __init__(self, sqlite_path: Path, manifest_path: Path) -> None:
        self.db = sqlite3.connect(f"file:{sqlite_path}?mode=ro&immutable=1", uri=True)
        self.files: dict[str, dict] = {f["path"]: f for f in json.loads(manifest_path.read_text())["files"]}
        self._hashes: dict[str, list[str]] = {}
        self._repeats: dict[str, Counter] = {}

    def pool_path(self, text: str) -> str | None:
        """The pool-relative path a tool-visible path names, or None."""
        text = text.removeprefix(CORPUS).removeprefix("./")
        return text if text in self.files else None

    def hashes(self, path: str) -> list[str]:
        """The line hashes of one file, in order (index `n - 1`)."""
        if path not in self._hashes:
            self._hashes[path] = [h for (h,) in self.db.execute("SELECT hash FROM line WHERE path = ? ORDER BY n", (path,))]
        return self._hashes[path]

    def unique_line(self, path: str, n0: int) -> bool:
        """True when line `n0` (0-based) is not blank and occurs once in its file: the only lines a run may be extended over."""
        if path not in self._repeats:
            self._repeats[path] = Counter(self.hashes(path))
        h = self.hashes(path)[n0]
        return h != line_hash("") and self._repeats[path][h] == 1

    def anchors(self, wanted: set[str]) -> dict[str, tuple[str, int]]:
        """hash -> (path, line) for the wanted hashes that are unique in the pool."""
        found: dict[str, tuple[str, int]] = {}
        todo = sorted(wanted)
        for i in range(0, len(todo), _CHUNK):
            chunk = todo[i:i + _CHUNK]
            marks = ",".join("?" * len(chunk))
            for h, p, n in self.db.execute(f'SELECT hash, path, n FROM "distinct" WHERE hash IN ({marks})', chunk):
                found[h] = (p, n)
        return found

    def kind(self, path: str) -> str:
        return self.files[path]["kind"] if path in self.files else "other"


def kind_of_name(name: str) -> str:
    """md, code or other from a file name alone (for outputs that list names, not content)."""
    suffix = Path(name).suffix.lower()
    return "md" if suffix == ".md" else "code" if suffix in _CODE_EXT else "other"


_NOTATION = re.compile(r"M-\^[@-_?]|M-[ -~]|\^[@-_?]")


def decode_notation(lines: list[str], flags: str) -> list[str]:
    """Undo `cat -A/-e/-t/-v/-E/-T` exactly (flags as the letters of `vET`): `$` ends the line (E), `^I` is a tab (T), and `^X`, `M-x`, `M-^X`
    are control and high-bit bytes (v), which together make the UTF-8 text again (a non-breaking space is `M-BM- `)."""
    def one(ch: str) -> int:
        return 0x7F if ch == "?" else ord(ch) - 64

    def bytes_of(m: re.Match) -> int:
        t = m.group(0)
        return (one(t[3]) | 0x80) if t.startswith("M-^") else (ord(t[2]) | 0x80) if t.startswith("M-") else one(t[1])

    out = []
    for ln in lines:
        if "E" in flags and ln.endswith("$"):
            ln = ln[:-1]
        if "T" in flags:
            ln = ln.replace("^I", "\t")
        if "v" in flags:
            raw, last = bytearray(), 0
            for m in _NOTATION.finditer(ln):
                raw += ln[last:m.start()].encode("utf-8") + bytes([bytes_of(m)])
                last = m.end()
            ln = (bytes(raw) + ln[last:].encode("utf-8")).decode("utf-8", "replace") if raw else ln
        out.append(ln)
    return out


def _formatter_space(exact: list[str], index: LineIndex, operands: list[str]) -> list[str]:
    """After a `N:` or `path:` prefix a formatter may add one space (`printf "%d: %s"`), while `grep -n` adds none and an indented
    pool line starts with its own spaces. Which it was is read from the index: one space is consumed only when that makes more lines match."""
    body = [ln for ln in exact if ln.strip()]
    if not body or sum(ln.startswith(" ") for ln in body) < _MAJORITY * len(body):
        return exact
    alt = [ln[1:] if ln.startswith(" ") else ln for ln in exact]

    def score(lines: list[str]) -> int:
        wanted = {line_hash(ln) for ln in lines if ln.strip()}
        mine = set().union(*(index.hashes(p) for p in operands)) if operands else set()
        return len(index.anchors(wanted)) + len(wanted & mine)

    return alt if score(alt) > score(exact) else exact


def strip_prefixes(lines: list[str], index: LineIndex, operands: list[str] = ()) -> list[str]:
    """Remove a `cat -n` / `grep -n` / `path:` prefix when most non-empty lines carry it."""
    body = [ln for ln in lines if ln.strip()]
    if not body:
        return lines
    def mostly(pred) -> bool:
        return sum(1 for ln in body if pred(ln)) >= _MAJORITY * len(body)
    if mostly(lambda ln: _TAB.match(ln)):
        return [_TAB.sub("", ln, count=1) for ln in lines]
    def grepn(ln: str) -> bool:
        m = _GREPN.match(ln)
        return bool(m) and (m.group("path") is None or index.pool_path(m.group("path")) is not None)
    if mostly(grepn):
        return _formatter_space([_GREPN.sub("", ln, count=1) if grepn(ln) else ln for ln in lines], index, list(operands))
    def pathc(ln: str) -> bool:
        m = _PATHCOLON.match(ln)
        return bool(m) and index.pool_path(m.group("path")) is not None
    if mostly(pathc):
        return _formatter_space([_PATHCOLON.sub("", ln, count=1) if pathc(ln) else ln for ln in lines], index, list(operands))
    return lines


def align_output(output: str, index: LineIndex, operands: list[str] = (), min_anchors: int = MIN_ANCHORS, scope: list[str] = (), best_only: bool = False, notation: str = "") -> list[Shown]:
    """The files and lines `output` shows, by hash lookup and run extension.

    A named operand is accepted on any matching line. A path in `scope` (a glob's expansion) or, without one,
    any path needs `min_anchors` distinctive lines, or one for a scope path. A run is extended past its
    anchors only over non-blank lines that are unique in their file, and with `best_only` a path keeps its
    one best-supported offset group (a `cat`, `head` or `sed` prints one contiguous run per file)."""
    raw = decode_notation(output.split("\n"), notation) if notation else output.split("\n")
    lines = strip_prefixes(raw, index, list(operands))
    hashes = [line_hash(ln) for ln in lines]
    found = index.anchors(set(hashes))
    groups: dict[tuple[str, int], list[int]] = defaultdict(list)  # (path, offset) -> output indices
    for i, h in enumerate(hashes):
        if h in found:
            path, n = found[h]
            groups[(path, n - 1 - i)].append(i)
    for path in operands:  # the operand names the file: any of its lines (rare ones) anchors
        file_hashes = index.hashes(path)
        positions: dict[str, list[int]] = defaultdict(list)
        for n0, h in enumerate(file_hashes):
            positions[h].append(n0)
        for i, h in enumerate(hashes):
            if lines[i].strip() and 0 < len(positions.get(h, ())) <= 3:
                for n0 in positions[h]:
                    groups[(path, n0 - i)].append(i)
    per_path: dict[str, Shown] = {}
    claimed: set[int] = set()
    taken: set[str] = set()
    for (path, offset), idxs in sorted(groups.items(), key=lambda kv: -len(set(kv[1]))):
        if best_only and path in taken:
            continue
        taken.add(path)
        fh = index.hashes(path)
        start, end = min(idxs), max(idxs)
        while start > 0 and 0 <= start - 1 + offset < len(fh) and fh[start - 1 + offset] == hashes[start - 1] and index.unique_line(path, start - 1 + offset):
            start -= 1
        while end + 1 < len(hashes) and 0 <= end + 1 + offset < len(fh) and fh[end + 1 + offset] == hashes[end + 1] and index.unique_line(path, end + 1 + offset):
            end += 1
        shown = per_path.setdefault(path, Shown(path, index.kind(path)))
        shown.anchors += len(set(idxs))
        for i in range(start, end + 1):
            n0 = i + offset
            if 0 <= n0 < len(fh) and fh[n0] == hashes[i]:
                shown.lines.add(n0 + 1)
                if i not in claimed:
                    claimed.add(i)
                    shown.chars += len(lines[i]) + 1
    return [s for s in per_path.values() if s.lines and (s.path in operands or s.anchors >= (1 if s.path in scope else min_anchors))]


def read_tool_shown(inputs: dict, file: dict, index: LineIndex) -> Shown | None:
    """The lines a Read call returned, exactly: Claude Code's own `startLine` and `numLines` (no alignment). None off the pool."""
    path = index.pool_path(str(inputs.get("file_path", "")))
    num = int(file.get("numLines") or 0) if file else 0
    if path is None or num <= 0:
        return None
    start = int(file.get("startLine") or 1)
    lines = set(range(start, min(start + num - 1, index.files[path]["lines"]) + 1))
    return Shown(path, index.kind(path), lines, chars=len(str(file.get("content", ""))) + 1, anchors=len(lines)) if lines else None


def coverage(shown: Shown, index: LineIndex) -> float:
    """Shown non-blank lines over the file's `nonblank` count of the manifest (the plan's definition)."""
    blank = line_hash("")
    hashes = index.hashes(shown.path)
    seen = sum(1 for n in shown.lines if 0 < n <= len(hashes) and hashes[n - 1] != blank)
    return seen / max(1, index.files[shown.path]["nonblank"])


def extent(cov: float) -> str:
    return "whole" if cov >= WHOLE else "partial"


_PATTERN_FLAGS = frozenset(("-name", "-iname", "-path", "-ipath", "-regex", "--include", "--exclude", "-e", "-g", "-m", "-k", "--glob"))


def operands_of(tool: str, inputs: dict, words: list[str], index: LineIndex) -> tuple[list[str], list[str]]:
    """(exact pool files a call names, pool files its globs expand to). A word after `-name` or `-e` is a pattern, not an operand."""
    if tool == "Read":
        p = index.pool_path(str(inputs.get("file_path", "")))
        return ([p] if p else []), []
    exact: list[str] = []
    scope: list[str] = []
    for prev, word in zip(["", *words], words, strict=False):  # shifted by one: each word with the one before it
        if prev in _PATTERN_FLAGS:
            continue
        word = word.removeprefix(CORPUS).removeprefix("./")
        if word in index.files:
            exact.append(word)
        elif any(c in word for c in "*?["):
            scope.extend(p for p in index.files if fnmatch.fnmatch(p, word) or ("/" not in word and fnmatch.fnmatch(Path(p).name, word)))
    return list(dict.fromkeys(exact)), list(dict.fromkeys(scope))


def attribute_chars(output: str, index: LineIndex, notation: str = "") -> dict[str, int]:
    """Characters of a search or list output by file kind: each line takes the kind of the file it names, else the line before's."""
    out: dict[str, int] = defaultdict(int)
    current = "other"
    for ln in (decode_notation(output.split("\n"), notation) if notation else output.split("\n")):
        names = [t for t in _TOKEN.findall(ln) if "." in t]
        if names:
            first = names[0]
            pool = index.pool_path(first.split(":")[0])
            current = index.kind(pool) if pool else kind_of_name(first.split(":")[0])
        out[current] += len(ln) + 1
    return dict(out)


def command_words(command: str) -> list[str]:
    """The words of a shell command, operators as words of their own (`&&`, `|`, `;`); a plain split when it will not parse."""
    try:
        lexer = shlex.shlex(command, posix=True, punctuation_chars=True)
        lexer.whitespace_split = True
        return list(lexer)
    except ValueError:
        return command.split()


def _segments(words: list[str]):
    seg: list[str] = []
    for w in words:
        if w and all(c in "&|;()" for c in w):
            if seg:
                yield seg
            seg = []
        else:
            seg.append(w)
    if seg:
        yield seg


def asked_range(tool: str, inputs: dict, words: list[str] = ()) -> str | None:
    """The range the call stated (descriptive; extent never comes from it)."""
    if tool == "Read":
        offset, limit = inputs.get("offset"), inputs.get("limit")
        if offset is None and limit is None:
            return None
        start = int(offset or 1)
        return f"{start}-{start + int(limit) - 1}" if limit else f"{start}-"
    for seg in _segments(list(words)):
        name = Path(seg[0]).name
        if name in ("head", "tail"):
            for i, w in enumerate(seg):
                m = re.fullmatch(r"-n?(\d+)", w)
                count = m.group(1) if m else (seg[i + 1] if w == "-n" and i + 1 < len(seg) and seg[i + 1].isdigit() else None)
                if count:
                    return f"1-{count}" if name == "head" else f"-{count}"
        if name == "sed":
            for w in seg[1:]:
                m = re.fullmatch(r"(\d+),(\d+)p", w)
                if m:
                    return f"{m.group(1)}-{m.group(2)}"
    return None

