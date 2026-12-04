#!/usr/bin/env python3
"""Compare two dump files (JSONL from md_checks dump). Non-markdown files must
have byte-identical unit lines; markdown files are summarised by unit type.
usage: compare.py base.jsonl branch.jsonl list.tsv"""
import sys, json, collections
def load(p):
    d = collections.OrderedDict()
    for l in open(p, encoding="utf-8"):
        k = json.loads(l)["path"]; d.setdefault(k, []).append(l)
    return d
b, n = load(sys.argv[1]), load(sys.argv[2])
def is_md(p): return p.lower().endswith((".md", ".markdown", ".mdx"))
ext = lambda p: ("." + p.rsplit(".", 1)[1].lower()) if "." in p.rsplit("/", 1)[-1] else p.rsplit("/", 1)[-1]
st = collections.Counter(); lang = collections.Counter(); diffs = []
mdb = collections.Counter(); mdn = collections.Counter(); mdfiles = 0
for p in b:
    if p not in n: diffs.append((p, "missing in branch")); continue
    if is_md(p):
        mdfiles += 1
        for src, c in ((b, mdb), (n, mdn)):
            for l in src[p]:
                j = json.loads(l); c[j.get("unit_type", "none")] += 1
        continue
    first = json.loads(b[p][0])
    if "skip" in first: st["skipped_nolang"] += 1; continue
    st["compared"] += 1
    if first.get("language"): lang[first["language"]] += 1
    if "panic" in first: st["base_panic"] += 1
    if b[p] == n[p]: st["identical"] += 1
    else: st["different"] += 1; diffs.append((p, "units differ"))
extra = [p for p in n if p not in b]
print("files in dump:", len(b), "branch-only:", len(extra))
print(dict(st)); print("md files:", mdfiles); print("md base units:", dict(mdb), sum(mdb.values())); print("md branch units:", dict(mdn), sum(mdn.values()))
print("differences:", len(diffs))
for p, why in diffs[:20]:
    print(" ", p, why)
print("LANG", json.dumps(lang.most_common()))
