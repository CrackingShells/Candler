# Close

## Context
Level 3 of the M6 gaps campaign, after every leaf has merged into `fix/m6-gaps`. It holds one leaf, `close_out.md`: the lead runs the whole-workspace and container gates on the tip, one Sonnet agent writes the knowledge-transfer report, and the integration pull request's text is drafted. The pull request is opened only after the maintainer's go, under CONTRIBUTING.md §Branches and integration.

## Goal
The `fix/m6-gaps` tip passes every gate, and one report closes the three gaps and says what the campaign cost.

## Pre-conditions
- [ ] `[cmd]` `git merge-base --is-ancestor fix/job-refusal-record fix/m6-gaps` and `git merge-base --is-ancestor fix/needs-batches fix/m6-gaps` succeed

## Success Gates
- ⬜ `close_out.md` is `done`
- ⬜ The pull request text exists and is not opened before the maintainer's go

## Status
```mermaid
graph TD
    close_out[Close out]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `close_out.md` | 📄 Leaf Task | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
