# Acting

## Context
Level 3. Resolving, launching, stopping and ingesting need the experiment reader or the job state.

## Goal
The core resolves, starts and stops, and ingests, for every verb.

## Pre-conditions
- [ ] `../job_reading.md`, `../experiment_request.md` and `../stored_results.md` are `done`, and Docker answers

## Success Gates
- ⬜ `resolve_operation.md`, `job_launch.md`, `job_stopping.md`, `ingest_and_experiments.md` and `grading/` are `done`; the seam read of level 3 left no open finding

## Status
```mermaid
graph TD
    resolve_operation[Resolve operation]:::done
    job_launch[Job launch]:::done
    job_stopping[Job stopping]:::done
    ingest_and_experiments[Ingest and experiments]:::done
    grading[Grading]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `resolve_operation.md` | 📄 Leaf Task | ✅ Done |
| `job_launch.md` | 📄 Leaf Task | ✅ Done |
| `job_stopping.md` | 📄 Leaf Task | ✅ Done |
| `ingest_and_experiments.md` | 📄 Leaf Task | ✅ Done |
| `grading/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
