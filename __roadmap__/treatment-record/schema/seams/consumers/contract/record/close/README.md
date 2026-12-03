# Close

## Context
Depth 7: the campaign's integration. It deletes the transient tests and the inventory, runs the golden guards and the full gates once, regenerates the contract pages, migrates htn-eval-clean, and prepares the one PR.

## Goal
The campaign branch is clean, verified and ready for its PR

## Pre-conditions
- [ ] `[nl]` `writers` and `readers` are merged into `feat/treatment-record` and the depth 6 integration gate is recorded

## Success Gates
- ⬜ `integration.md` is done

## Status
```mermaid
graph TD
    integration[Integration]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `integration.md` | 📄 Leaf Task | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
