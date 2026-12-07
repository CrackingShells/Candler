# Manifest

## Context
Depth 3 and below. It runs after `derived_layer` merged, when nothing outside `candler-schemas` names the manifest's agent environments or the setting `isolation.build.plugin`. `manifest_contract` changes the wire contract and every manifest writer; `review/` reads the integrated branch once.

## Goal
The plug-in manifest is `plugin-manifest/2`, evaluator-only, written so by every file in the repository, and the integrated branch has passed one review.

## Pre-conditions
- [ ] `[cmd]` `git -C /Users/hacker/Documents/tmp/claude-worktrees/Candler/plugin-evaluator-only grep -n -w -E 'agent_environments|with_agent_environments|ISOLATION_BUILD_PLUGIN' -- crates ':!crates/candler-schemas'` prints nothing
- [ ] `[nl]` The coordinator's depth-2 integration review is recorded in the campaign README's Progress table

## Success Gates
- ⬜ `manifest_contract` is `done`, its verifier's findings fixed, and the coordinator's depth-3 review recorded
- ⬜ `review/` is `done`

## Status
```mermaid
graph TD
    manifest_contract[Manifest contract]:::inprogress
    review[Review]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `manifest_contract.md` | 📄 Leaf Task | 🔄 In Progress |
| `review/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
