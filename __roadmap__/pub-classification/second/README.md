# Second level

## Context
Depth 1 of the campaign. It starts once `inputs`, `data` and `isolation_container` are merged into `test/pub-classification` and `origin/main` is brought in if it moved. Its three leaves own disjoint `src/` groups: `evaluation` with the harness crates, `supervise`, `jobs`.

## Goal
Every `evaluation`, harness, `supervise` and `jobs` row is API (documented) or internal (private, guarded), with each moved guard still biting.

## Pre-conditions
- [x] `[cmd]` `git log --merges --format=%s test/pub-classification | grep -Fqx 'merge(test-suite): keep only the API of isolation_container public'` succeeds, and the same for `inputs` and `data` (A1: leaf branches are deleted at their merge, so the merge commit is the check)
- [ ] `[cmd]` `git merge-base --is-ancestor origin/main test/pub-classification` succeeds after the level-0 fetch

## Success Gates
- ✅ The gates of `evaluation_harness.md`, `supervise.md` and `jobs.md` hold, and each verifier's findings are fixed or ruled out by the coordinator
- ✅ The coordinator's seam check on the level's combined diff: no route B guard reaches a narrowed item, no helper is added twice to `src/test_support/`, `.config/` is untouched

## Status
```mermaid
graph TD
    evaluation_harness[Evaluation and the harness crates]:::planned
    supervise[Supervise]:::planned
    jobs[Jobs]:::planned
    third[Third level]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `evaluation_harness.md` | 📄 Leaf Task | ⬜ Planned |
| `supervise.md` | 📄 Leaf Task | ⬜ Planned |
| `jobs.md` | 📄 Leaf Task | ⬜ Planned |
| `third/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
