# Operation layer and doc frictions

## Context
Depth 11, after M7a Publishable crates. Two Candler pre-conditions of any agent tooling, in parallel: every consumer goes through `candler-core`'s API (M7b), and the contract pages say what the code does (M7c). Added by amendment A15.

## Goal
The CLI, a future MCP server and a library user reach Candler through the same core ops and the same records, and the four contract gaps P7 found are closed.

## Pre-conditions
- [ ] `../m7a_publishable_crates.md` is `done`

## Success Gates
- ⬜ `m7b_operation_layer.md`, `m7c_p7_doc_frictions.md` and `design/` are `done`

## Status
```mermaid
graph TD
    m7b_operation_layer[M7b One operation layer]:::amendment
    m7c_p7_doc_frictions[M7c P7 doc frictions]:::amendment
    design[Agent-first design]:::amendment
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `m7b_operation_layer.md` | 📄 Leaf Task | 🔵 Amendment |
| `m7c_p7_doc_frictions.md` | 📄 Leaf Task | 🔵 Amendment |
| `design/` | 📁 Directory | 🔵 Amendment |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A15 | 2026-12-01 | `__reports__/m7-mcp-server/03-findings_m7_replan_v0.md` (Eliott's decisions of 2026-12-01) | [ "m7b_operation_layer", "m7c_p7_doc_frictions", "design" ] | M7b and M7c run in parallel after M7a; the agent-first design waits for both, so it reasons over a published, API-only Candler whose pages are right |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
