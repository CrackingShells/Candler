# Publish

## Context
Level 5 and below. Needs the maintainer present: a published version cannot be replaced, and every credential is theirs.

## Goal
Candler and its evaluator helper are on the public registries, and CI keeps them there.

## Pre-conditions
- [ ] `../land_publishable.md` is `done`

## Success Gates
- ⬜ `first_publish.md` and `switch/` are `done`

## Status
```mermaid
graph TD
    first_publish[First publish]:::inprogress
    switch[Publish switch]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `first_publish.md` | 📄 Leaf Task | 🔄 In Progress |
| `switch/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
