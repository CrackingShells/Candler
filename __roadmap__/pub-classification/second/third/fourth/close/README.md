# Close

## Context
Depth 4 (A1): the coordinator's close, on `test/pub-classification` itself, after every leaf is merged. It runs the whole-branch gates once, measures the campaign, and drafts the one PR that takes the classification to `main`.

## Goal
The branch passes every gate once on its tip, the campaign's cost is measured, and a PR body is ready for Eliott to push.

## Pre-conditions
- [ ] `[cmd]` every leaf of this campaign, `rigs` included, has its merge commit `merge(test-suite): keep only the API of <leaf> public` on `test/pub-classification`

## Success Gates
- ✅ `close.md`'s gates hold

## Status
```mermaid
graph TD
    close[Close: gates, measure, PR body]:::inprogress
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
