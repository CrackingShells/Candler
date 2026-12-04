#!/usr/bin/env python3
"""Copy the study directory for publication with private names replaced.

The study files keep the names the agents saw. Publication goes through this
script, which writes an anonymized copy and then checks that no private name is
left in it. The map from private to public names is kept outside the repository.

  anonymize.py make-map --papers DIR --src DIR --repos TSV --out MAP
  anonymize.py export   --map MAP SRC DEST
  anonymize.py check    --map MAP DEST

Papers become `doc-NN.paper.md` and the repositories of the checks corpus
`repo-NN`, numbered by the sha256 of their name so the order says nothing.
Repository names are replaced only under `upstream/checks/`, because public
names such as Candler's are cited elsewhere on purpose. Gzipped text is
rewritten inside; other binary files are copied as is and listed by `check`
for a look by eye.
"""
import argparse
import gzip
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path

REPO_SCOPE = "upstream/checks/"


def _paper_token(papers):
    """A paper file name as it appears, whole or cut short, in tables.

    Built from the map's own names (author-year prefixes), so no private word is in this file.
    """
    prefixes = sorted({"-".join(n.split("-")[:2]) for n in papers})
    return re.compile("(?:" + "|".join(map(re.escape, prefixes)) + r")-[^\s|`\"',)\]\\/:]*")


def _order(names):
    return sorted(names, key=lambda n: hashlib.sha256(n.encode()).hexdigest())


def _tail(path, parts=3):
    """The last directories of a path, as relative references to it often read."""
    return "/".join(path.parts[-parts:])


def _path_forms(path, label):
    """Absolute, home-relative and tail forms of a private directory."""
    forms = {str(path): label, _tail(path): label}
    try:
        forms["~/" + path.relative_to(Path.home()).as_posix()] = label
    except ValueError:
        pass
    return forms


def make_map(args):
    papers = [p.name for p in Path(args.papers).expanduser().glob("*.md")]
    repos = [line.split("\t")[1].strip() for line in Path(args.repos).read_text().splitlines() if "\t" in line]
    out = {
        "papers": {n: f"doc-{i:02d}.paper.md" for i, n in enumerate(_order(papers), 1)},
        "repos": {n: f"repo-{i:02d}" for i, n in enumerate(_order(repos), 1)},
        "paths": _path_forms(Path(args.papers).expanduser(), "<papers>")
        | _path_forms(Path(args.src).expanduser(), "<src>")
        | {str(Path.home()): "~"},
        # Words that must not survive in the copy, beyond the names above: each paper's
        # author-year prefix, venue field, the start of its title slug, and the private paths.
        "leak_words": sorted({"-".join(n.split("-")[:2]) for n in papers}
                             | {n.split("-")[2] for n in papers if len(n.split("-")[2]) >= 5}
                             | {"-".join(n.removesuffix(".md").split("-")[3:])[:24] for n in papers}
                             | {n.removesuffix(".md")[-16:] for n in papers}
                             | {_tail(Path(args.papers).expanduser()), str(Path.home().parent) + "/"}),
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n")
    print(f"map: {len(out['papers'])} papers, {len(out['repos'])} repos -> {args.out}")


def _paper_sub(papers):
    """Replace whole paper stems first, then names cut short in table columns."""
    stems = {n.removesuffix(".md"): new.removesuffix(".md") for n, new in papers.items()}
    whole = re.compile("|".join(re.escape(st) for st in sorted(stems, key=len, reverse=True)))
    cut_token = _paper_token(papers)

    def cut(m):
        tok = m.group(0).rstrip(".…")
        hits = [n for n in papers if n.startswith(tok)]
        if len(hits) != 1:
            raise SystemExit(f"ambiguous or unknown paper token {m.group(0)!r}: {hits}")
        return papers[hits[0]]

    def front_cut(m):  # `doc-04.paper.md`: a name cut at its start
        hits = [n for n in papers if n.endswith(m.group(1))]
        return papers[hits[0]] if len(hits) == 1 else m.group(0)

    def sub(text):
        text = whole.sub(lambda m: stems[m.group(0)], text)
        text = re.sub(r"…([\w-]{6,}\.md)", front_cut, text)
        return cut_token.sub(cut, text)

    return sub


def _text(path):
    """A file's text, gunzipped if needed; None for a binary file."""
    try:
        raw = path.read_bytes()
        if path.suffix == ".gz":
            raw = gzip.decompress(raw)
        return raw.decode("utf-8")
    except (UnicodeDecodeError, OSError):
        return None


def _write(path, text):
    data = text.encode("utf-8")
    path.write_bytes(gzip.compress(data, mtime=0) if path.suffix == ".gz" else data)


def export(args):
    m = json.loads(Path(args.map).read_text())
    src, dest = Path(args.src), Path(args.dest)
    if dest.exists():
        raise SystemExit(f"{dest} exists; give a new directory")
    sub = _paper_sub(m["papers"])
    paths = sorted(m["paths"].items(), key=lambda kv: -len(kv[0]))
    repos = sorted(m["repos"].items(), key=lambda kv: -len(kv[0]))
    n = 0
    for f in sorted(src.rglob("*")):
        if f.is_dir():
            continue
        rel = f.relative_to(src).as_posix()
        out = dest / rel
        out.parent.mkdir(parents=True, exist_ok=True)
        text = _text(f)
        if text is None:
            shutil.copy2(f, out)
            continue
        for old, new in paths:
            text = text.replace(old, new)
        text = sub(text)
        if rel.startswith(REPO_SCOPE):
            for old, new in repos:
                text = re.sub(rf"(?<![\w.-])(?:External/)?{re.escape(old)}(?![\w.-])", new, text)
        _write(out, text)
        n += 1
    print(f"exported {n} text files to {dest}")
    return check_dir(m, dest)


def check_dir(m, dest):
    words = list(m["leak_words"]) + list(m["papers"]) + [p for p in m["paths"] if p not in ("~",)]
    repo_words = [r for r in m["repos"] if "/" in r]
    leaks, binaries = [], []
    for f in sorted(Path(dest).rglob("*")):
        if f.is_dir():
            continue
        rel = f.relative_to(dest).as_posix()
        text = _text(f)
        if text is None:
            binaries.append(rel)
            continue
        found = [w for w in words if w and w in text]
        if rel.startswith(REPO_SCOPE):
            found += [w for w in repo_words if re.search(rf"(?<![\w.-]){re.escape(w)}(?![\w.-])", text)]
        if found:
            leaks.append((rel, sorted(set(found))))
    for rel, found in leaks:
        print(f"LEAK {rel}: {', '.join(found)}")
    for rel in binaries:
        print(f"BINARY (check by eye) {rel}")
    print("RESULT=" + ("LEAK" if leaks else "OK"))
    return 1 if leaks else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sp = ap.add_subparsers(dest="cmd", required=True)
    a = sp.add_parser("make-map")
    a.add_argument("--papers", required=True)
    a.add_argument("--repos", required=True)
    a.add_argument("--src", required=True, help="the directory the checks corpus was listed from")
    a.add_argument("--out", required=True)
    b = sp.add_parser("export")
    b.add_argument("--map", required=True)
    b.add_argument("src")
    b.add_argument("dest")
    c = sp.add_parser("check")
    c.add_argument("--map", required=True)
    c.add_argument("dest")
    args = ap.parse_args()
    if args.cmd == "make-map":
        make_map(args)
        return 0
    if args.cmd == "export":
        return export(args)
    return check_dir(json.loads(Path(args.map).read_text()), args.dest)


if __name__ == "__main__":
    sys.exit(main())
