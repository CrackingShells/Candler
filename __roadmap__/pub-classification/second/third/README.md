# Third level

## Context
Depth 2 of the campaign. It starts once the second level is merged. Before it starts, the coordinator measures the `isolation_container` pilot from its transcripts and re-sizes `isolation_gateway` and `isolation_model_image` (an amendment if a leaf is split or merged); if the projection for the rest passes 1.5× the plan, it reports to Eliott first.

## Goal
Every `runner` and remaining `isolation` row is API (documented) or internal (private, guarded), with each moved guard still biting.

## Pre-conditions
- [ ] `[cmd]` `git log --merges --format=%s test/pub-classification | grep -Fqx 'merge(test-suite): keep only the API of jobs public'` succeeds, and the same for `supervise` and `evaluation_harness`
- [x] The pilot's cost per row and per guard is in the sizing note of [A1](../../../../__reports__/test_suite_review/leaves/pub_class_amendment_a1_v0.md), and the two isolation leaves carry their re-sized estimates ($6, cap $9)

## Success Gates
- ✅ The gates of `runner.md`, `isolation_gateway.md` and `isolation_model_image.md` hold, and each verifier's findings are fixed or ruled out by the coordinator
- ✅ The coordinator's seam check on the level's combined diff: no route B guard reaches a narrowed item, no helper is added twice to `src/test_support/`, `.config/` is untouched

## Status
```mermaid
graph TD
    runner[Runner]:::planned
    isolation_gateway[Isolation: gateway, docker, control]:::planned
    isolation_model_image[Isolation: model, image]:::planned
    fourth[Fourth level: the job rigs]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `runner.md` | 📄 Leaf Task | ⬜ Planned |
| `isolation_gateway.md` | 📄 Leaf Task | ⬜ Planned |
| `isolation_model_image.md` | 📄 Leaf Task | ⬜ Planned |
| `fourth/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
