# Close

## Context
Depth 2 of the second interlude. It runs after `pilot_analysis.md` merges. It measures what the foundation and the pilot cost, shapes the later campaign from that measure, and readies the PR.

## Goal
The round's cost per row and per route is measured, the later campaign is shaped from it, and the PR to main is ready for Eliott.

## Pre-conditions
- [ ] `[cmd]` `git merge-base --is-ancestor test/pub-class-analysis test/pub-classification` succeeds (the pilot is merged)

## Success Gates
- ✅ `close.md`'s gates hold

## Status
```mermaid
graph TD
    close[Close: measure and shape the later campaign]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `close.md` | 📄 Leaf Task | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
