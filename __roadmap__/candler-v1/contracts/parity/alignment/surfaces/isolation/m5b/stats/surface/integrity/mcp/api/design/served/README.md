# Docs server and self-evaluation

## Context
Depth 13, after M7d. Two enablers in parallel: the docs MCP server that serves the contract pages offline (M7e), and the self-evaluation that gives the slice cycles a feedback channel (M7f). Added by amendment A15.

## Goal
An offline agent can read every contract page through a server, and an agent's journey through Candler can be graded.

## Pre-conditions
- [ ] `../m7d_agent_first_design.md` is `done`

## Success Gates
- ⬜ `m7e_docs_server.md`, `m7f_tooling_self_eval.md` and `authoring/` are `done`

## Status
```mermaid
graph TD
    m7e_docs_server[M7e Docs MCP server]:::amendment
    m7f_tooling_self_eval[M7f Tooling self-evaluation]:::amendment
    authoring[Slice 1: plug-in authoring]:::amendment
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `m7e_docs_server.md` | 📄 Leaf Task | 🔵 Amendment |
| `m7f_tooling_self_eval.md` | 📄 Leaf Task | 🔵 Amendment |
| `authoring/` | 📁 Directory | 🔵 Amendment |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A15 | 2026-12-01 | `__reports__/m7-mcp-server/03-findings_m7_replan_v0.md` (Eliott's decisions of 2026-12-01) | [ "m7e_docs_server", "m7f_tooling_self_eval", "authoring" ] | The docs server and the self-evaluation run in parallel after the design; slice 1 needs both |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
