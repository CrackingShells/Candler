# /// script
# requires-python = ">=3.11"
# dependencies = ["tokenizers"]
# ///
"""Build the study's pinned document pool, its manifest (S4) and its line index.

The only builder: the kit bakes the same files at /srv/corpus and declares the manifest and
lines.sqlite as evaluator inputs. Run `uv run kit/pool/build_pool.py` (optionally
`--paper-dir DIR`, `--candler-repo DIR`, `--code-repo DIR`, `--out DIR`).

Conventions (consumed by align / the gold check):
- a file's lines are `text.split("\\n")` minus a final empty element (1-based line numbers);
- a line's hash is the first 16 hex digits of sha256 of the line with trailing whitespace
  stripped; `distinct` keeps lines of >= 20 characters (after that strip) unique in the pool;
- `lateon_tokens` counts LateOn-Code-edge tokens without special tokens or truncation.
"""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import sqlite3
import subprocess
import tarfile
import time
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
HOME = Path.home()
CANDLER_SHA = "df2fbd27"
CODE_SHA = "cbc51b1"
MIN_DISTINCT_CHARS = 20
CODE_EXT = {".py", ".rs", ".sh", ".js", ".ts", ".jq"}
TOKENIZER_REPO = "lightonai/LateOn-Code-edge"

_tokenizer = None


def lateon_tokens(text: str) -> int:
    """Number of LateOn-Code-edge tokens in `text` (the model's own tokenizer.json)."""
    global _tokenizer
    if _tokenizer is None:
        from tokenizers import Tokenizer

        _tokenizer = Tokenizer.from_pretrained(TOKENIZER_REPO)
        _tokenizer.no_truncation()
        _tokenizer.no_padding()
    return len(_tokenizer.encode(text, add_special_tokens=False).ids)


def split_lines(text: str) -> list[str]:
    lines = text.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    return lines


def line_hash(line: str) -> str:
    return hashlib.sha256(line.rstrip().encode("utf-8")).hexdigest()[:16]


def _extract_archive(repo: Path, sha: str, subdir: Path, paths: list[str]) -> None:
    data = subprocess.run(["git", "-C", str(repo), "archive", sha, *paths],
                          check=True, capture_output=True).stdout
    subdir.mkdir(parents=True, exist_ok=True)
    with tarfile.open(fileobj=io.BytesIO(data)) as tar:
        tar.extractall(subdir, filter="data")


def build_pool(out: Path, paper_dir: Path, candler_repo: Path, code_repo: Path) -> list[Path]:
    """Assemble `out/files/{paper,report,code}/`; return the pool-relative paths, sorted."""
    files = out / "files"
    if files.exists():
        subprocess.run(["rm", "-rf", str(files)], check=True)
    (files / "paper").mkdir(parents=True)
    for md in sorted(paper_dir.glob("*.md")):
        (files / "paper" / md.name).write_bytes(md.read_bytes())
    _extract_archive(candler_repo, CANDLER_SHA, files / "report", ["__reports__", "__design__"])
    _extract_archive(code_repo, CODE_SHA, files / "code", [])
    return sorted(p.relative_to(files) for p in files.rglob("*") if p.is_file())


def _kind(path: Path) -> str:
    if path.suffix == ".md":
        return "md"
    return "code" if path.suffix in CODE_EXT else "other"


def read_text(path: Path) -> str:
    return path.read_bytes().decode("utf-8", errors="replace")


def write_manifest(out: Path, rels: list[Path]) -> Path:
    files = out / "files"
    entries = []
    for rel in rels:
        raw = (files / rel).read_bytes()
        text = raw.decode("utf-8", errors="replace")
        lines = split_lines(text)
        entries.append({
            "path": rel.as_posix(),
            "source": rel.parts[0],
            "kind": _kind(rel),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "lines": len(lines),
            "nonblank": sum(1 for l in lines if l.strip()),
            "chars": len(text),
            "lateon_tokens": lateon_tokens(text),
        })
    paper = "\n".join(f"{e['path']} {e['sha256']}" for e in entries if e["source"] == "paper")
    manifest = {
        "snapshot": {"paper": hashlib.sha256(paper.encode()).hexdigest(),
                     "report": CANDLER_SHA, "code": CODE_SHA},
        "files": entries,
    }
    target = out / "manifest.json"
    target.write_text(json.dumps(manifest, indent=1, sort_keys=True) + "\n")
    return target


def write_line_index(out: Path, rels: list[Path]) -> Path:
    target = out / "lines.sqlite"
    target.unlink(missing_ok=True)
    db = sqlite3.connect(target)
    db.executescript("""
        CREATE TABLE line(path TEXT, n INTEGER, hash TEXT, text TEXT);
        CREATE TABLE "distinct"(hash TEXT, path TEXT, n INTEGER);  -- S4 name; quoted: SQL keyword
    """)
    rows = []
    for rel in rels:
        for n, text in enumerate(split_lines(read_text(out / "files" / rel)), start=1):
            rows.append((rel.as_posix(), n, line_hash(text), text))
    db.executemany("INSERT INTO line VALUES (?,?,?,?)", rows)
    counts = Counter(r[2] for r in rows if len(r[3].rstrip()) >= MIN_DISTINCT_CHARS)
    db.executemany('INSERT INTO "distinct" VALUES (?,?,?)',
                   [(r[2], r[0], r[1]) for r in rows
                    if len(r[3].rstrip()) >= MIN_DISTINCT_CHARS and counts[r[2]] == 1])
    db.executescript("""
        CREATE INDEX line_path ON line(path, n);
        CREATE INDEX line_hash ON line(hash);
        CREATE INDEX distinct_hash ON "distinct"(hash);
        CREATE INDEX distinct_path ON "distinct"(path);
    """)
    db.commit()
    db.close()
    return target


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", type=Path, default=HERE)
    ap.add_argument("--paper-dir", type=Path, default=HOME / "Documents/<papers>")
    ap.add_argument("--candler-repo", type=Path, default=HOME / "Documents/src/CrackingShells/Candler")
    ap.add_argument("--code-repo", type=Path, default=HOME / "Documents/src/CrackingShells/colgrep-mcp")
    a = ap.parse_args()
    t0 = time.time()
    rels = build_pool(a.out, a.paper_dir, a.candler_repo, a.code_repo)
    t1 = time.time()
    manifest = write_manifest(a.out, rels)
    t2 = time.time()
    write_line_index(a.out, rels)
    t3 = time.time()
    digest = hashlib.sha256(manifest.read_bytes()).hexdigest()
    print(f"files={len(rels)} manifest_sha256={digest}")
    print(f"assemble={t1-t0:.1f}s manifest={t2-t1:.1f}s line_index={t3-t2:.1f}s")


if __name__ == "__main__":
    main()
