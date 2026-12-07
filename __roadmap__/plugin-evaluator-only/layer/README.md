# Layer

## Context
Depth 2 and below of the campaign. It runs after `design_amendment` and `container_guards` merged, so the I8 and live-MCP guards already stand on the experiment-side path. `derived_layer` removes the execution-side layer; the manifest's own types and version follow one level deeper, in `manifest/`, because they cannot go while the core still reads them.

## Goal
No code outside `candler-schemas` reads a plug-in agent environment, and the manifest that declared one is `/2` and evaluator-only.

## Pre-conditions
- [ ] `[cmd]` `git -C /Users/hacker/Documents/tmp/claude-worktrees/Candler/plugin-evaluator-only log --oneline feat/plugin-evaluator-only` shows the merges of `design_amendment` and `container_guards`
- [ ] `[nl]` The coordinator's depth-1 integration review is recorded in the campaign README's Progress table

## Success Gates
- ⬜ `derived_layer` is `done`, its verifier's findings fixed, and the coordinator's depth-2 review recorded
- ⬜ `manifest/` is `done`

## Status
```mermaid
graph TD
    derived_layer[Derived layer]:::inprogress
    manifest[Manifest]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `derived_layer.md` | 📄 Leaf Task | 🔄 In Progress |
| `manifest/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
