# Grading

## Context
Level 4. `evaluate` uses the launch, the stop and the wait of level 3.

## Goal
The core evaluates for every verb.

## Pre-conditions
- [ ] `../job_launch.md` and `../job_stopping.md` are `done`

## Success Gates
- ⬜ `evaluate_operation.md` and `boundary/` are `done`; the seam read of level 4 left no open finding

## Status
```mermaid
graph TD
    evaluate_operation[Evaluate operation]:::planned
    boundary[Boundary]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `evaluate_operation.md` | 📄 Leaf Task | ⬜ Planned |
| `boundary/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
