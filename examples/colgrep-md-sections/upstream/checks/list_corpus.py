#!/usr/bin/env python3
"""List the corpus: tracked, regular, <=2 MB, non-binary, UTF-8 files of every
git repository (a `.git` directory) found up to depth 4 under <src>.
Output: TSV `repo<TAB>relpath` on stdout (sorted); summary on stderr."""
import os, subprocess, sys
ROOT = os.path.expanduser("<src>")
MAX = 2 * 1024 * 1024
repos = []
for dp, dn, fn in os.walk(ROOT):
    depth = dp[len(ROOT):].count(os.sep)
    if ".git" in dn:
        repos.append(dp); dn[:] = [d for d in dn if d != ".git"]
        # do not descend into repos: nested repos are listed by git themselves as gitlinks
        dn[:] = []
        continue
    if depth >= 3: dn[:] = []
repos.sort()
out = []; per = {}
for r in repos:
    p = subprocess.run(["git", "-C", r, "ls-files", "-z"], capture_output=True)
    n = 0
    for rel in p.stdout.decode("utf-8", "replace").split("\0"):
        if not rel: continue
        full = os.path.join(r, rel)
        try:
            if os.path.islink(full) or not os.path.isfile(full): continue
            if os.path.getsize(full) > MAX: continue
            b = open(full, "rb").read()
            if b"\0" in b[:8192]: continue
            b.decode("utf-8")
        except Exception: continue
        out.append(f"{os.path.relpath(r, ROOT)}\t{rel}"); n += 1
    per[os.path.relpath(r, ROOT)] = n
for l in out: print(l)
for k, v in per.items(): print(f"{v}\t{k}", file=sys.stderr)
print(f"TOTAL repos={len(repos)} files={len(out)}", file=sys.stderr)
