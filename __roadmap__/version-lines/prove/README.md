# Prove

## Context
Level 1 changed the rules by reading `release-plz`'s source. This level runs the tool and has one agent attack the whole change.

## Goal
Every claim about which crate moves, and by how much, has been seen.

## Pre-conditions
- [ ] Both level 1 leaves are merged into the integration branch and their tests pass there

## Success Gates
- ⬜ `rehearsal.md` and `adversarial_review.md` are done, and each finding is fixed or answered in the campaign's report

## Status
```mermaid
graph TD
    rehearsal[Rehearsal with release-plz]:::inprogress
    adversarial_review[Adversarial review]:::inprogress
    land[Land]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `rehearsal.md` | 📄 Leaf Task | 🔄 In Progress |
| `adversarial_review.md` | 📄 Leaf Task | 🔄 In Progress |
| `land/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
