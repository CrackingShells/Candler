# Level 1: the timing oracles and the big costs, on the foundation

## Context
Depth 1 of the campaign. It starts once `support_foundation` is merged into `test/test-suite`, and uses only what that leaf landed (R03 §Contracts): the manifest and store builders, the template store, the evaluator env, the shared fakes and ids, `Graced`, the release-gated client and `until`. A leaf that needs a helper the foundation lacks reports it to the coordinator, who decides whether it joins the foundation; it never writes one in place. The four leaves share no file, so they run in parallel. `e2e_tier` and `stop_timing` both use fakes the foundation owns; they read them and never change them.
**Verifiers** at this depth: `known_truth_layers` (statistical validity) and `e2e_tier` (the I8 and secrecy guards). `session_timing` and `stop_timing` merge on the implementer's report and the depth's seam review.

## Reference Documents
- [R01 Campaign README](../README.md) — rulings, ownership, test-run policy, Gotchas
- [R02 Verdicts per test](../../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — the rows each leaf acts on (Camp. 1)
- [R03 Consolidation design](../../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md) — §Contracts, §Known truth, the two key flows

## Goal
No guard of the session runner, the stop ladder, the evaluator slots, the ingest or the e2e tier asserts on elapsed time or sleeps to synchronise; the known-truth battery keeps its Bites at a fraction of its cost; the e2e job's guard list is generated.

## Pre-conditions
- [ ] `[cmd]` `git -C <campaign worktree> log --oneline -1 --grep 'merge(test-suite): land support_foundation'` prints one line
- [ ] `[nl]` The depth-0 seam review found no duplicated helper, or its findings are fixed

## Success Gates
- ⬜ Each leaf's gates pass, and each leaf report quotes the failing assertion of every changed guard under its Bite
- ⬜ The seam review of the depth's merged diff finds no helper, fixture or fake that duplicates the foundation, and no dead code
- ⬜ The campaign pull request is green in Gates and in container-e2e

## Status
```mermaid
graph TD
    known_truth_layers[Known truth by layer]:::done
    session_timing[Session timing]:::done
    stop_timing[Stop timing]:::done
    e2e_tier[E2e tier]:::done
    close[Close]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `known_truth_layers.md` | 📄 Leaf Task | ✅ Done |
| `session_timing.md` | 📄 Leaf Task | ✅ Done |
| `stop_timing.md` | 📄 Leaf Task | ✅ Done |
| `e2e_tier.md` | 📄 Leaf Task | ✅ Done |
| `close/` | 📁 Directory | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `known_truth_layers.md` | `test/test-suite-known-truth` | 7 | Probe: binary trial 41.5 ms in assembly vs 1.9 µs in `test_blocked`, so split by layer; filter 24 s; one verifier pass (merge), two cosmetic fixups; `rand_chacha` dropped as unused; `testing::analysis` added |
| `session_timing.md` | `test/test-suite-session` | 4 | Filter 2.4 s (baseline slowest 20.6 s); one Rust review pass (merge), one fixup round; the "closes twice" Bite is not attainable (closing drops stdin once), the order assertion guards a second `eof`; the wired `idle_s = none` row and three wall rows keep a 1 s wall, which is their fact |
| `stop_timing.md` | `test/test-suite-stop` | 4 | 87 s cause confirmed (two 10 s graces per row; the fake exits on TERM); slowest 90 s → 14 s; one Rust review pass (fix first: the one-slot half could not go red), one fix round; deadline guard on a yield, not a window; `stopped_run_has_its_agent_recorded…` keeps 14 s through `QuietDriver`'s fixed graces; `Rig::new(delay_s)` left for campaign 2 |
| `e2e_tier.md` | `test/test-suite-e2e` | 4 | Local e2e 24/24 in 285 s (baseline 465 s); one verifier pass (merge), one fixup round (cache shared with Gates, one filter source, stale pointers, 720 s hang ceiling); parallel group holds b08/b09 only, as the shared testagent image and the `create_attach` label race (campaign 2); the Linux-only `b09` line is checked first by CI |
