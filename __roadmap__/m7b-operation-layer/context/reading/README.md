# Reading

## Context
Level 2. Three concepts need the caller's context and not each other: a job's life, a request, stored results.

## Goal
The core reads jobs, requests and stored results for every verb.

## Pre-conditions
- [ ] `../caller_context.md` is `done`

## Success Gates
- ⬜ `job_reading.md`, `experiment_request.md`, `stored_results.md` and `acting/` are `done`; the seam read of level 2 left no open finding

## Status
```mermaid
graph TD
    job_reading[Job reading]:::inprogress
    experiment_request[Experiment request]:::inprogress
    stored_results[Stored results]:::inprogress
    acting[Acting]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `job_reading.md` | 📄 Leaf Task | 🔄 In Progress |
| `experiment_request.md` | 📄 Leaf Task | 🔄 In Progress |
| `stored_results.md` | 📄 Leaf Task | 🔄 In Progress |
| `acting/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
