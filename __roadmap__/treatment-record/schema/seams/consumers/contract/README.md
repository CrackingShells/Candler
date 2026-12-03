# Contract

## Context
Depth 5: the campaign's one break. `manifest_v2` retires the old treatment forms in `candler-schemas`, adds the footprints, `Cell.levels`, `treatment_of` and the `run-manifest/2` record, then moves every crate onto them; `record/` makes the writers and readers use the record fully.

## Goal
The old form is gone, and the record is written by its single producer

## Pre-conditions
- [ ] `[nl]` `planner_cli` and `import_rules` are merged into `feat/treatment-record` and the depth 4 integration gate is recorded

## Success Gates
- ⬜ `manifest_v2.md` and every node under `record/` are done

## Status
```mermaid
graph TD
    manifest_v2[Manifest v2]:::planned
    record[Record]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `manifest_v2.md` | 📄 Leaf Task | ⬜ Planned |
| `record/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
