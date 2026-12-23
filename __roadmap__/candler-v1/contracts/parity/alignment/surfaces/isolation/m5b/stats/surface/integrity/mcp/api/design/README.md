# Agent-first design

## Context
Depth 12, after M7b and M7c. The agent-first design (M7d), reasoned from measured facts after colgrep-mcp's method. It gates everything agent-facing below it. Added by amendment A15.

## Goal
Eliott has approved a reasoned design of what LLM agents need to use all of Candler: tools, resources, prompts, skills, the docs-server shape and the slice order.

## Pre-conditions
- [ ] `../m7b_operation_layer.md` is `done`
- [ ] `../m7c_p7_doc_frictions.md` is `done`

## Success Gates
- ⬜ `m7d_agent_first_design.md` and `served/` are `done`

## Status
```mermaid
graph TD
    m7d_agent_first_design[M7d Agent-first design]:::amendment
    served[Docs server and self-evaluation]:::amendment
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `m7d_agent_first_design.md` | 📄 Leaf Task | 🔵 Amendment |
| `served/` | 📁 Directory | 🔵 Amendment |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A15 | 2026-12-01 | `__reports__/m7-mcp-server/03-findings_m7_replan_v0.md` (Eliott's decisions of 2026-12-01) | [ "m7d_agent_first_design", "served" ] | M7d gates the docs server, the self-evaluation and every slice |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
