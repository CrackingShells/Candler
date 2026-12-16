# Close: measure, transfer, propose campaign 2

## Context
The last depth. It runs after the campaign pull request's CI has finished, reads that CI, and writes the knowledge transfer; it changes no code.

## Reference Documents
- [R01 Findings](../../../../__reports__/test_suite_review/00-findings_suite_review_v0.md) — the baseline timings
- [R02 Verdicts per test](../../../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — the campaign-2 rows

## Goal
The campaign's effect is measured against the baseline, its lessons are written down, and campaign 2 is proposed from them.

## Pre-conditions
- [ ] `[cmd]` the campaign pull request's Gates and container-e2e runs have finished

## Success Gates
- ⬜ `__reports__/test_suite_review/` holds a knowledge-transfer report with the measurements and the campaign-2 proposal
- ⬜ Every worktree, branch and build directory the campaign made is removed

## Status
```mermaid
graph TD
    measure_and_transfer[Measure and transfer]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `measure_and_transfer.md` | 📄 Leaf Task | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `measure_and_transfer.md` | `test/test-suite` | the close commit | written by the coordinator on the campaign branch, no worktree; CI from #93 runs 49767841381 and 49767841278; open: the oracle gate (S2–S6, S9) and cleanup after the merge |
