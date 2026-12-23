# Installed binary

## Context
Level 3 and below. The packaged build proves that the crates compile; these leaves prove that the installed program works and that the release tooling behaves once internal dependencies carry versions.

## Goal
The installed binary runs a job with no checkout, and the way CI will publish has been rehearsed.

## Pre-conditions
- [ ] `../package_gate.md` is `done`

## Success Gates
- ⬜ `installed_binary_job.md`, `release_rehearsal.md` and `landing/` are `done`

## Status
```mermaid
graph TD
    installed_binary_job[Installed binary job]:::inprogress
    release_rehearsal[Release rehearsal]:::inprogress
    landing[Landing]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `installed_binary_job.md` | 📄 Leaf Task | 🔄 In Progress |
| `release_rehearsal.md` | 📄 Leaf Task | 🔄 In Progress |
| `landing/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
