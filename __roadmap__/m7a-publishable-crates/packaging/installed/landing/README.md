# Landing

## Context
Level 4 and below, all led by the coordinator. Everything up to here is local.

## Goal
`main` holds publishable crates, and then the registries hold them.

## Pre-conditions
- [ ] `../installed_binary_job.md` and `../release_rehearsal.md` are `done`

## Success Gates
- ⬜ `land_publishable.md` and `publish/` are `done`

## Status
```mermaid
graph TD
    land_publishable[Land publishable crates]:::inprogress
    publish[Publish]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `land_publishable.md` | 📄 Leaf Task | 🔄 In Progress |
| `publish/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
