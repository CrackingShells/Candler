# Publish switch

## Context
Level 6 and below. The crates exist on crates.io, so `release-plz` can now be told to publish.

## Goal
A release reaches crates.io from CI, with no stored token.

## Pre-conditions
- [ ] `../first_publish.md` is `done`

## Success Gates
- ⬜ `publish_switch.md` and `close/` are `done`

## Status
```mermaid
graph TD
    publish_switch[Switch CI to publishing]:::planned
    close[Close]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `publish_switch.md` | 📄 Leaf Task | ⬜ Planned |
| `close/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
