# Slice 1: plug-in authoring

## Context
Depth 14, after M7e and M7f. Slice 1, plug-in authoring (M7g): the first journey, and the one source of truth for authoring a plug-in (Eliott's decision D4). Added by amendment A15.

## Goal
Asked in plain words, an agent authors a working plug-in and suite through the plugin's tools and skill.

## Pre-conditions
- [ ] `../m7e_docs_server.md` is `done`
- [ ] `../m7f_tooling_self_eval.md` is `done`

## Success Gates
- ⬜ `m7g_slice_authoring.md` and `after/` are `done`

## Status
```mermaid
graph TD
    m7g_slice_authoring[M7g Slice 1: plug-in authoring]:::amendment
    after[After slice 1]:::amendment
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `m7g_slice_authoring.md` | 📄 Leaf Task | 🔵 Amendment |
| `after/` | 📁 Directory | 🔵 Amendment |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A15 | 2026-12-01 | `__reports__/m7-mcp-server/03-findings_m7_replan_v0.md` (Eliott's decisions of 2026-12-01) | [ "m7g_slice_authoring", "after" ] | Slice 1 comes first; M8 needs it and nothing after it |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
