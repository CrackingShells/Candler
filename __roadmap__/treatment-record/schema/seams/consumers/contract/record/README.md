# Record

## Context
Depth 6: the record's writers and readers. `writers` takes levels from the plan and writes per-leaf import records; `readers` judges comparisons and runs every analysis reader over `owns` and `record.level`. They touch `manifest/compare.rs` in disjoint parts (`writers` moves only `maps_one_to_one` out), so `writers` merges first and `readers` rebases; `close/` integrates.

## Goal
Every writer and reader of the record uses it, and no reader derives ownership from paths

## Pre-conditions
- [ ] `[nl]` `manifest_v2` is merged into `feat/treatment-record` and the depth 5 integration gate is recorded

## Success Gates
- ⬜ `writers.md`, `readers.md` and every node under `close/` are done

## Status
```mermaid
graph TD
    writers[Writers]:::planned
    readers[Readers]:::planned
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
| `writers.md` | 📄 Leaf Task | ⬜ Planned |
| `readers.md` | 📄 Leaf Task | ⬜ Planned |
| `close/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
