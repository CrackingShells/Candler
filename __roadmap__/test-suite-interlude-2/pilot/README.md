# Pilot

## Context
Depth 1 of the second interlude. It runs after `foundation.md` merges, on the criterion and the `src/test_support/` module that leaf produced. It classifies one module group, `analysis` (ruling Q2), and records the cost of doing so, which `close/` turns into the later campaign's shape.

## Goal
Every `analysis` row is API (documented) or internal (private, its guard beside the code or on a consumer path), with each moved guard still biting.

## Pre-conditions
- [ ] `[cmd]` `git merge-base --is-ancestor test/pub-class-foundation test/pub-classification` succeeds (the foundation is merged)
- [ ] The criterion is in `__design__/architecture.md` §Workspace on the integration tip

## Success Gates
- ✅ `pilot_analysis.md`'s gates hold and its verifier's findings are fixed or ruled out by the coordinator
- ✅ The coordinator's seam check: the pilot's `test_support` additions follow the foundation's shape, and the criterion text still matches every verdict the pilot applied

## Status
```mermaid
graph TD
    pilot_analysis[Pilot: classify the analysis group]:::inprogress
    close[Close]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `pilot_analysis.md` | 📄 Leaf Task | 🔄 In Progress |
| `close/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
