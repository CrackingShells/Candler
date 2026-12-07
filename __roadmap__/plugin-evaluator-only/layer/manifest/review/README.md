# Review

## Context
Depth 4, the last level. One read-only reviewer reads the branch with every implementing leaf merged, against the whole boundary table and the campaign's gates, before the pull request is opened.

## Goal
The integrated branch carries no under-removal, over-removal, accretion or leftover that the review can find, or each one found is fixed.

## Pre-conditions
- [ ] `[cmd]` `git -C /Users/hacker/Documents/tmp/claude-worktrees/Candler/plugin-evaluator-only log --oneline feat/plugin-evaluator-only` shows the merge of `manifest_contract`
- [ ] `[nl]` The coordinator's depth-3 integration review is recorded in the campaign README's Progress table

## Success Gates
- ⬜ `adversarial_review` is `done`, and each blocking finding is fixed by the implementer that holds its context and rechecked by the coordinator

## Status
```mermaid
graph TD
    adversarial_review[Adversarial review]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `adversarial_review.md` | 📄 Leaf Task | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
