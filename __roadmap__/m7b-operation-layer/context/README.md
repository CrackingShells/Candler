# Context

## Context
Level 1. The error and the refusals are in the core, so the shared lookups can return them.

## Goal
A caller hands the core what it supplies in one value, and one operation is complete.

## Pre-conditions
- [ ] `../operation_contract.md` and `../pinned_behaviours.md` are `done`

## Success Gates
- ⬜ `caller_context.md` and `reading/` are `done`

## Status
```mermaid
graph TD
    caller_context[Caller context]:::inprogress
    reading[Reading]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `caller_context.md` | 📄 Leaf Task | 🔄 In Progress |
| `reading/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
