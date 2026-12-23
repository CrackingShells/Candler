# Slice 3: plan, run and monitor

## Context
Depth 16, after M7h. Slice 3, plan, run and monitor (M7i), with the spending ceiling enforced in the core op. Last of M7. Added by amendment A15.

## Goal
Asked in plain words, an agent designs, costs, starts and watches a job within a spending ceiling set in Candler's own configuration.

## Pre-conditions
- [ ] `../m7h_slice_analysis.md` is `done`

## Success Gates
- ⬜ `m7i_slice_driving.md` is `done`

## Status
```mermaid
graph TD
    m7i_slice_driving[M7i Slice 3: plan, run and monitor]:::amendment
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `m7i_slice_driving.md` | 📄 Leaf Task | 🔵 Amendment |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A15 | 2026-12-01 | `__reports__/m7-mcp-server/03-findings_m7_replan_v0.md` (Eliott's decisions of 2026-12-01) | [ "m7i_slice_driving" ] | Driving comes last: it needs the ceiling, and its check runs host-side |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
