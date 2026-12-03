# Schema

## Context
Depth 2 onward of the campaign: everything after the design amendment, the inventory and the guard rows. `reference_schemas` adds the reference form to `candler-schemas` beside the old one; `seams/` holds the resolver, layout, planner, import, break and record leaves that build on it.

## Goal
The reference form exists in the schemas, and every deeper level builds on it

## Pre-conditions
- [ ] `[nl]` the depth 1 leaves are merged into `feat/treatment-record`, and Eliott's go on the design amendment is recorded

## Success Gates
- ⬜ `reference_schemas.md` and every node under `seams/` are done

## Status
```mermaid
graph TD
    reference_schemas[Reference schemas]:::inprogress
    seams[Seams]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `reference_schemas.md` | 📄 Leaf Task | 🔄 In Progress |
| `seams/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
