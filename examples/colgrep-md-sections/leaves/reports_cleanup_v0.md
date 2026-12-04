# Leaf report: assemble/dry_run/full/close (v0)

Leaf `__roadmap__/colgrep_md_sections/assemble/dry_run/full/close/reports_cleanup.md`, 2026-12-04.

## Reports

- [`../04-findings_v0.md`](../04-findings_v0.md) (a02924c1). A fresh Sonnet verifier checked about 150 numbers against `full_run_real.json` and the leaf records. It found no wrong estimate, interval, count or verdict. It raised three wording points, all applied before the commit: the md classifier share is ≈1.2 % not 1.1 %, Nemotron −1.4 pp is not "within a point", and the band is [0.85, 1/0.85], not ±15 %.
- [`../04-findings_dogfooding_v0.md`](../04-findings_dogfooding_v0.md) (82d34e7d). Covers D1–D59 by kind, each with location, severity and a proposed change. The D-questions_48-1 entry of the status note is D55 in the log.

## Removed

Each item was removed by exact name or path. Ownership was checked first: the images by creation date (2026-12-03) and by the image ids the study stores reference. Nothing was pruned.

| Item | Size |
|---|---|
| Image `colgrep-study-colgrep-base:latest` and its `candler-ext:f9dad63a…` tag (254f3ed62e6a, kit store) | 1.18 GB |
| Image `colgrep-study-colgrep-with-md-matches:latest` and `candler-ext:0426f758…` (3b9f13f8d4d0, kit store) | 1.23 GB |
| Image `candler-ext:32ae7d02…` (af74ba072bbf, base arm of the dry, cap and full stores) | 1.18 GB |
| Image `candler-ext:c0b37927…` (fb691d8acd50, md arm of the dry, cap and full stores) | 1.23 GB |
| Images `colgrep-study-runner:latest`, `colgrep-study-assets:hf` | 146 MB, 191 MB |
| Volume `colgrep-study-hf` | — |
| `<worktrees>/Candler/colgrep-study-target` (the candler 0.20.0 release build) | 605 MB |
| `<study-dir>/{probe,probe-store,probe-state}` | 23 MB |
| `<study-dir>/scratch` (build_binaries, corpus_questions, dry_run with labeller2, questions_48, battery_known_truth, cache-v2) | 89 MB |
| `battery/.venv` (rebuilt by `uv sync --extra glmm` in `battery/`) | 376 MB |
| `<worktrees>/Candler/cq-msg.txt` (a commit message file) | — |
| The coordinator's scratchpad files | — |

Leaf worktrees and branches were removed at each merge. `git worktree list` shows only the study worktree among this study's trees. No container or network was left, and `sweep.sh` reports CLEAN. No wake-up is scheduled.

## Kept

| Item | Why |
|---|---|
| `<study-dir>/store-full` (4.3 GB), with its `.evaluations.jsonl`, `.kit_commit`, `full-analyze.json` (29.6 MB), watch and run logs, `cache-full`, `state` | Until Eliott has read the reports |
| `store` (dry, 86 MB), `store-cap` (86 MB), `kit-store` (36 MB), `kit-state`, `cache-dry`, `locks` | Evidence of the dry-run leaf, same rule |
| Study worktree `<worktrees>/Candler/colgrep-md-sections`, branch `study/colgrep-md-sections`, and `battery/out` (11 MB, ignored) | The deliverable; nothing is pushed |
| BuildKit cache: 11 records, about 3.8 GB, from the study's image builds (the `colgrep-study-cargo-{registry,git,target}` mounts and the `COPY --from=colgrep-study-assets:hf` layers) | Deleting them needs `docker builder prune --filter id=<id>`, which this leaf forbids. Eliott's call; the ids are in the hand-over note |

`candler.path` beside the store names the removed release build. To re-run `analyze` or `inspect` on the store, rebuild Candler at df2fbd27 with `cargo build --release -j 4 -p candler`. A re-run of the experiment would also rebuild both images from the kit.

Host check: `colgrep --version` prints `1.8.5+cs.1`. `colgrep update` was never run.

## Spend

| Item | Amount |
|---|---|
| Full run | 6 h 43 m wall, 1,447 attempts, 4 in flight on RiVault |
| Claude Code's own cost estimate of the full run (RiVault tokens are near free, so this is not a bill) | $366 base, $357 md |
| Evaluate / analyze / export / battery | 5 m 39 s / 2 m 50 s / 3 m 0 s / 17 s |
| RiVault classifier | 356 calls in the full run, at most 4 in flight |
| Disk given back | about 6.3 GB (images, volume, build target, scratch, venv) |
