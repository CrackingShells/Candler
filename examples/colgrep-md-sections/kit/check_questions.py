# /// script
# requires-python = ">=3.11"
# dependencies = ["tokenizers"]
# ///
"""Check kit/questions.toml (S1) against the pool (S4): gold, paraphrase, strata.

`uv run kit/check_questions.py [--questions FILE] [--pool DIR]` exits 1 and lists every failure.

`normalise` and `answer_matches` are the study's grading rule. The kit's `colgrep_study/grade.py`
must import this rule (or move it there and have this file import it): there must be one.
"""
from __future__ import annotations

import argparse
from decimal import Decimal
import re
import sqlite3
import sys
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "pool"))
from build_pool import lateon_tokens, split_lines  # noqa: E402  (the only token counter)

DEEP_TOKENS = 2048
WINDOW = 4
# Strata fixed by the analysis plan: (source, stratum) -> count.
STRATA = {
    ("paper", "deep_md"): 12, ("paper", "shallow_md"): 4,
    ("report", "deep_md"): 12, ("report", "shallow_md"): 4,
    ("code", "deep_md"): 4, ("code", "shallow_md"): 4, ("code", "code_answer"): 8,
}
# Windows made only of these words carry no information about the passage.
STOPWORDS = frozenset(
    "a an and are as at be by did do does for from how in is it its many much of on or the "
    "to was were what when where which who with that this than then there their they into "
    "over across per each about after before while been has have had not but can any all one two use used".split())


def normalise(text: str) -> str:
    """casefold, strip, collapse whitespace (S1)."""
    return " ".join(text.casefold().split())


_MONTHS = {m: i for i, m in enumerate(
    "january february march april may june july august september october november december".split(), 1)}
_MONTHS.update({m[:3]: i for m, i in list(_MONTHS.items())})
_MONTHS["sept"] = 9
_MON = "|".join(sorted(_MONTHS, key=len, reverse=True))
_DAY_FIRST = re.compile(rf"\b(\d{{1,2}})(?:st|nd|rd|th)?\s+(?:of\s+)?({_MON})\.?,?\s+(\d{{4}})\b")
_MONTH_FIRST = re.compile(rf"\b({_MON})\.?\s+(\d{{1,2}})(?:st|nd|rd|th)?,?\s+(\d{{4}})\b")
_ISO = re.compile(r"\b(\d{4})-(\d{2})-(\d{2})\b")
_NUM_KEY = re.compile(r"\.?\d[\d,]*(?:\.\d+)?")
_HEX_KEY = re.compile(r"(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{6,40}")
_NUM_TOKEN = re.compile(r"(?<![A-Za-z0-9.,])[\d.,]*\d[\d.,]*")
_HEX_TOKEN = re.compile(r"(?<![0-9a-z])(?=[0-9a-f]*[a-f])[0-9a-f]{6,64}(?![0-9a-z])")
_IDENT = re.compile(r"(?<![\w.])[A-Za-z][\w.]*(?:-[\w.]+)+")
_THOUSANDS = re.compile(r"\d{1,3}(?:,\d{3})+(?:\.\d+)?")


def numbers(hay: str) -> list[Decimal]:
    """Every number written in `hay`, in order. A token of digits, dots and commas; a token with
    two or more dots is a version string and is skipped; a comma is a thousands separator only
    before exactly 3 digits, otherwise it separates two numbers. A token glued to a letter
    or a digit before it (`R85`, `b9076`) does not start a number, and a hyphenated identifier
    that starts with a letter (`claude-haiku-4-5`, `gemma-4-26b`) holds no number."""
    out: list[Decimal] = []
    hay = _IDENT.sub(lambda m: " " * len(m.group(0)), hay)
    for m in _NUM_TOKEN.finditer(hay):
        tok = m.group(0).rstrip(".,").lstrip(",")
        parts = [tok.replace(",", "")] if _THOUSANDS.fullmatch(tok) else tok.split(",")
        for part in parts:
            part = part.rstrip(".")
            if part and part.count(".") < 2 and any(c.isdigit() for c in part):
                out.append(Decimal(part))
    return out


def _same_number(value: Decimal, key: Decimal, exact: bool = False) -> bool:
    """Grading compares at the key's precision (`0.1` equals `0.10`; `85.4` equals `85`); the
    gold and duplicate checks compare exactly."""
    if exact:
        return value == key
    places = max(0, -key.normalize().as_tuple().exponent)
    return round(value, places) == key


def dates(hay: str) -> list[str]:
    """Every textual or ISO date in `hay`, in order, as YYYY-MM-DD. Numeric slash dates
    (06/07/2020) are ambiguous and are not dates here."""
    found = [(m.start(), f"{m[1]}-{m[2]}-{m[3]}") for m in _ISO.finditer(hay)]
    found += [(m.start(), f"{m[3]}-{_MONTHS[m[2]]:02d}-{int(m[1]):02d}") for m in _DAY_FIRST.finditer(hay)]
    found += [(m.start(), f"{m[3]}-{_MONTHS[m[1]]:02d}-{int(m[2]):02d}") for m in _MONTH_FIRST.finditer(hay)]
    return [d for _, d in sorted(found)]


def _hex_tokens(hay: str, minimum: int) -> list[str]:
    return [t for t in _HEX_TOKEN.findall(hay) if len(t) >= minimum]


def _values_of_kind(hay: str, v: str) -> list:
    """The values in `hay` of the kind of key `v`, in order (word keys: none)."""
    if _ISO.fullmatch(v):
        return dates(hay)
    if _NUM_KEY.fullmatch(v):
        return numbers(hay)
    if _HEX_KEY.fullmatch(v):
        return _hex_tokens(hay, len(v))
    return []


def _matches(value, v: str, exact: bool = False) -> bool:
    if _ISO.fullmatch(v):
        return value == v
    if _NUM_KEY.fullmatch(v):
        return _same_number(value, Decimal(v.replace(",", "")), exact)
    return value.startswith(v)


def _word_in(hay: str, v: str) -> bool:
    return re.search(rf"(?<!\w){re.escape(v)}(?!\w)", hay) is not None


def key_in(text: str, variants: list[str]) -> bool:
    """True when a key variant is anywhere in `text` (gold ranges, duplicate scan): by kind a
    date, a number at the key's precision, a hex token with the key as prefix, or a word."""
    hay = normalise(text)
    for v in map(normalise, variants):
        vals = _values_of_kind(hay, v)
        if vals or _ISO.fullmatch(v) or _NUM_KEY.fullmatch(v) or _HEX_KEY.fullmatch(v):
            if any(_matches(x, v, exact=True) for x in vals):
                return True
        elif _word_in(hay, v):
            return True
    return False


def answer_matches(answer: str, variants: list[str]) -> bool:
    """The grading rule: the FIRST value of the key's kind in the answer is the answer. The
    kit's prompt tells the agent to write the value alone (with its unit) in `answer`. Number:
    first number, versions skipped, compared at the key's precision, no unit conversion; hex:
    first hex token at least as long as the key, key as prefix; date: first textual or ISO date;
    word: normalised containment. An answer that also holds another value is `hedged`."""
    hay = normalise(answer)
    for v in map(normalise, variants):
        vals = _values_of_kind(hay, v)
        if _ISO.fullmatch(v) or _NUM_KEY.fullmatch(v) or _HEX_KEY.fullmatch(v):
            if vals and _matches(vals[0], v):
                return True
        elif _word_in(hay, v):
            return True
    return False


def hedged(answer: str, variants: list[str]) -> bool:
    """Descriptive flag, not part of the grade: the answer holds a second, different value of
    the key's kind."""
    hay = normalise(answer)
    for v in map(normalise, variants):
        vals = _values_of_kind(hay, v)
        if vals and _matches(vals[0], v):
            return any(x != vals[0] for x in vals[1:])
    return False


GRADER_CASES = [  # (answer, variants, expected pass, expected hedged)
    ("It took 85 seconds.", ["85"], True, False),
    ("about 85s, then the cap", ["85"], True, False),
    ("a 85-second retry", ["85"], True, False),
    ("It took 850 seconds.", ["85"], False, False),
    ("It took 8.5 seconds, or 185.", ["85"], False, False),
    ("107.7 or 107.1", ["107.7"], True, True),
    ("107.1 or 107.7", ["107.7"], False, False),
    ("The run took 107.7s.", ["107.7"], True, False),
    ("10,320 rows", ["10320"], True, False),
    ("1,200", ["1200"], True, False),
    ("1,2", ["12"], False, False),
    ("the commit 7efa1b7b3c9d0e", ["7efa1b7"], True, False),
    ("the commit 7efa1b", ["7efa1b7"], False, False),
    ("accepted on 6th July 2020", ["2020-07-06"], True, False),
    ("Accepted: July 6, 2020", ["2020-07-06"], True, False),
    ("accepted 06 July 2020", ["2020-07-06"], True, False),
    ("accepted 6 Sept 2020", ["2020-09-06"], True, False),
    ("accepted 06/07/2020", ["2020-07-06"], False, False),
    ("accepted 7 June 2020", ["2020-07-06"], False, False),
    ("Prof. Masahiro Ueda", ["ueda"], True, False),
    ("165 indexes", ["65"], False, False),
    ("about 0.1 s", ["0.10"], True, False),
    ("audit@0.1.0", ["0.1"], False, False),
    ("version 3.0.1", ["3"], False, False),
    ("about 76x (claimed 97x)", ["76"], True, True),
    ("0.10 s, vs 0.09 s for uv", ["0.1"], True, True),
    ("timeout of 5 s, see section 2", ["2"], False, False),
    (".1 s", ["0.1"], True, False),
    ("claude-haiku-4-5: 10.4 %", ["10.4"], True, False),
    ("gemma-4-26b wrote roughly 11", ["11"], True, False),
    ("a 16.2 s cold build", ["16.18"], False, False),
]


def check_grader() -> list[str]:
    return [f"grader: {a!r} with {v}: want pass={ok} hedged={h}, got {answer_matches(a, v)} {hedged(a, v)}"
            for a, v, ok, h in GRADER_CASES
            if answer_matches(a, v) != ok or (ok and hedged(a, v) != h)]


def _words(text: str) -> list[str]:
    return re.findall(r"\w+", text.casefold())


def _span(lines: str) -> tuple[int, int]:
    a, _, b = lines.partition("-")
    return int(a), int(b or a)


def _open(pool: Path) -> sqlite3.Connection:
    return sqlite3.connect(f"file:{pool / 'lines.sqlite'}?mode=ro", uri=True)


def _pool_lines(pool: Path) -> dict[str, list[str]]:
    files: dict[str, list[str]] = {}
    for path, text in _open(pool).execute("SELECT path, text FROM line ORDER BY path, n"):
        files.setdefault(path, []).append(text)
    return files


def check_gold(questions: list[dict], pool: Path, files: dict[str, list[str]] | None = None) -> list[str]:
    """Every gold range exists in the manifest and the line index and holds a key variant; every
    gold range of a deep question starts past token 2048 and of a shallow one at or below it (a
    shallow duplicate fails a deep question: replace it, do not re-tag it);
    `answer_tokens_start` is the first gold file's; a code_answer question has no .md gold."""
    import json
    manifest = {f["path"] for f in json.loads((pool / "manifest.json").read_text())["files"]}
    files = files or _pool_lines(pool)
    errors: list[str] = []
    for q in questions:
        qid = q["id"]
        if not q.get("gold"):
            errors.append(f"{qid}: no gold")
            continue
        for i, g in enumerate(q["gold"]):
            if g["path"] not in manifest:
                errors.append(f"{qid}: gold path not in the manifest: {g['path']}")
                continue
            a, b = _span(g["lines"])
            lines = files.get(g["path"], [])
            if not 1 <= a <= b <= len(lines):
                errors.append(f"{qid}: gold {g['path']}:{g['lines']} outside 1-{len(lines)}")
                continue
            if not key_in(" ".join(lines[a - 1:b]), q["answer_variants"]):
                errors.append(f"{qid}: no answer variant inside {g['path']}:{g['lines']}")
            if q["stratum"] == "code_answer" and g["path"].endswith(".md"):
                errors.append(f"{qid}: code_answer gold in a markdown file: {g['path']}")
            start = lateon_tokens("\n".join(lines[:a - 1]) + ("\n" if a > 1 else ""))
            if i == 0 and start != q["answer_tokens_start"]:
                errors.append(f"{qid}: answer_tokens_start {q['answer_tokens_start']} != {start}")
            deep = start > DEEP_TOKENS
            if q["stratum"] == "deep_md" and not deep:
                errors.append(f"{qid}: tagged deep but {g['path']}:{g['lines']} starts at token {start}")
            if q["stratum"] == "shallow_md" and deep:
                errors.append(f"{qid}: tagged shallow but {g['path']}:{g['lines']} starts at token {start}")
    return errors


def check_paraphrase(questions: list[dict], pool: Path, files: dict[str, list[str]] | None = None) -> list[str]:
    """(a) No 4-word window of a prompt (words only, case and punctuation ignored, windows of stop
    words only skipped) is inside a line of the `distinct` table. (b) No prompt word of 5+
    characters that is on at most 3 pool lines is on a gold line."""
    import bisect
    db = _open(pool)
    owners, parts = [], []
    for path, n, text in db.execute('SELECT l.path, l.n, l.text FROM "distinct" d JOIN line l '
                                    "ON l.path = d.path AND l.n = d.n"):
        parts.append(" " + " ".join(_words(text)) + " ")
        owners.append((path, n))
    blob = "\x00".join(parts)
    starts, pos = [], 0
    for p in parts:
        starts.append(pos)
        pos += len(p) + 1
    files = files or _pool_lines(pool)
    word_lines: dict[str, int] = {}
    pair_lines: dict[tuple[str, str], int] = {}
    for texts in files.values():
        for t in texts:
            ws = _words(t)
            for w in {w for w in ws if len(w) >= 3}:
                word_lines[w] = word_lines.get(w, 0) + 1
            for pr in {(x, y) for x, y in zip(ws, ws[1:]) if x not in STOPWORDS and y not in STOPWORDS}:
                pair_lines[pr] = pair_lines.get(pr, 0) + 1
    errors: list[str] = []
    for q in questions:
        words = _words(q["prompt"])
        for i in range(len(words) - WINDOW + 1):
            win = words[i:i + WINDOW]
            if all(w in STOPWORDS for w in win):
                continue
            at = blob.find(" " + " ".join(win) + " ")
            if at >= 0:
                path, n = owners[bisect.bisect_right(starts, at) - 1]
                errors.append(f"{q['id']}: prompt window '{' '.join(win)}' is in {path}:{n}")
        gold_words: dict[object, str] = {}
        for g in q.get("gold", []):
            a, b = _span(g["lines"])
            for n in range(a, b + 1):
                ws = _words(files.get(g["path"], [""] * b)[n - 1])
                for w in ws:
                    gold_words.setdefault(w, f"{g['path']}:{n}")
                for pr in zip(ws, ws[1:]):
                    gold_words.setdefault(pr, f"{g['path']}:{n}")
        for w in sorted(set(words)):
            if len(w) >= 3 and w not in STOPWORDS and word_lines.get(w, 0) <= 6 and w in gold_words:
                errors.append(f"{q['id']}: rare prompt word '{w}' ({word_lines[w]} pool lines) is on gold line {gold_words[w]}")
        for pr in sorted(set(zip(words, words[1:]))):
            if pr[0] not in STOPWORDS and pr[1] not in STOPWORDS and pair_lines.get(pr, 0) <= 3 and pr in gold_words:
                errors.append(f"{q['id']}: rare prompt pair '{pr[0]} {pr[1]}' ({pair_lines[pr]} pool lines) is on gold line {gold_words[pr]}")
    return errors


def _scope(path: str, texts: list[str], hits: list[int]) -> set[int]:
    """Line indexes in the scope of the anchor lines `hits`: in markdown the section of each (its
    heading to the next heading of the same or higher level, headings in code fences ignored, cut to
    100 lines either side of the anchor so that heading-less papers do not become one scope),
    elsewhere 10 lines either side."""
    if not path.endswith(".md"):
        return {j for i in hits for j in range(max(0, i - 10), min(len(texts), i + 11))}
    heads, fenced = [], False
    for i, t in enumerate(texts):
        if t.lstrip().startswith("```"):
            fenced = not fenced
        m = re.match(r"(#{1,6})\s", t)
        if m and not fenced:
            heads.append((i, len(m.group(1))))
    out: set[int] = set()
    for i in hits:
        above = [h for h in heads if h[0] <= i]
        start, level = above[-1] if above else (0, 0)
        end = next((j for j, lv in heads if j > start and lv <= level), len(texts)) if above else \
            (heads[0][0] if heads else len(texts))
        out.update(range(max(start, i - 100), min(end, i + 101)))
    return out


def check_duplicates(questions: list[dict], pool: Path, files: dict[str, list[str]] | None = None) -> list[str]:
    """The uniqueness screen of record. Every pool line that holds the key and lies in the scope
    of an anchor (the anchor's markdown section; 10 lines either side in other files) is in gold
    or in an `excluded` range with a reason."""
    files = files or _pool_lines(pool)
    errors: list[str] = []
    for q in questions:
        qid, anchors = q["id"], [normalise(a) for a in q.get("anchors", [])]
        if not 1 <= len(anchors) <= 3:
            errors.append(f"{qid}: anchors must hold 1 to 3 words")
            continue
        cover: dict[str, list[tuple[int, int]]] = {}
        for g in q.get("gold", []):
            cover.setdefault(g["path"], []).append(_span(g["lines"]))
        for x in q.get("excluded", []):
            if not str(x.get("reason", "")).strip():
                errors.append(f"{qid}: excluded {x.get('path')}:{x.get('lines')} has no reason")
            cover.setdefault(x["path"], []).append(_span(x["lines"]))
        for path, texts in files.items():
            low = [t.casefold() for t in texts]
            hits = [i for i, t in enumerate(low) if any(a in t for a in anchors)]
            if not hits:
                continue
            for i in sorted(_scope(path, texts, hits)):
                if key_in(texts[i], q["answer_variants"]) and not any(a <= i + 1 <= b for a, b in cover.get(path, [])):
                    errors.append(f"{qid}: unexplained duplicate {path}:{i + 1}: {texts[i].strip()[:90]}")
    return errors


def check_overlap(questions: list[dict]) -> list[str]:
    """No gold range of one question overlaps a gold range of another: each question has its own
    passage (versioned duplicates of one answer belong to the same question)."""
    seen: dict[str, list[tuple[int, int, str]]] = {}
    errors: list[str] = []
    for q in questions:
        for g in q.get("gold", []):
            a, b = _span(g["lines"])
            for a2, b2, other in seen.get(g["path"], []):
                if other != q["id"] and a <= b2 and a2 <= b:
                    errors.append(f"{q['id']}: gold {g['path']}:{g['lines']} overlaps {other} ({a2}-{b2})")
        for g in q.get("gold", []):
            a, b = _span(g["lines"])
            seen.setdefault(g["path"], []).append((a, b, q["id"]))
    return errors


def check_strata(questions: list[dict]) -> list[str]:
    errors: list[str] = []
    ids = [q["id"] for q in questions]
    if len(set(ids)) != len(ids):
        errors.append("duplicate question ids")
    counts: dict[tuple[str, str], int] = {}
    for q in questions:
        counts[(q["source"], q["stratum"])] = counts.get((q["source"], q["stratum"]), 0) + 1
        depth = "code" if q["stratum"] == "code_answer" else ("deep" if q["stratum"] == "deep_md" else "shallow")
        if not re.fullmatch(rf"{q['source']}-{depth}-\d\d", q["id"]):
            errors.append(f"{q['id']}: id must be <source>-<depth|code>-<nn> for {q['source']}/{q['stratum']}")
    for key, want in STRATA.items():
        if counts.get((key), 0) != want:
            errors.append(f"stratum {key}: {counts.get(key, 0)} questions, plan says {want}")
    for key in counts.keys() - STRATA.keys():
        errors.append(f"stratum {key} is not in the plan")
    return errors


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--questions", type=Path, default=HERE / "questions.toml")
    ap.add_argument("--pool", type=Path, default=HERE / "pool")
    ap.add_argument("--no-strata", action="store_true", help="screen a candidate list")
    a = ap.parse_args()
    questions = tomllib.loads(a.questions.read_text())["question"]
    files = _pool_lines(a.pool)
    errors = check_grader() + check_gold(questions, a.pool, files) + check_paraphrase(questions, a.pool, files)
    errors += check_duplicates(questions, a.pool, files) + check_overlap(questions)
    if not a.no_strata:
        errors += check_strata(questions)
    for e in errors:
        print("FAIL", e)
    print(f"{len(questions)} questions, {len(errors)} failures")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
