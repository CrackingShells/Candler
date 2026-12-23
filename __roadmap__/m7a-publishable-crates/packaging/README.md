# Packaging

## Context
Level 2 and below. Once `candler-core` owns the Docker files, every shipped crate reads only what is inside its package, so the packaged build can become the guard that keeps it so.

## Goal
Every shipped crate is complete for crates.io and is built from its own tarball on each change.

## Pre-conditions
- [ ] `../assets_in_core.md` and `../evaluator_package.md` are `done`

## Success Gates
- ⬜ `package_gate.md` and `installed/` are `done`

## Status
```mermaid
graph TD
    package_gate[Packaged build gate]:::inprogress
    installed[Installed binary]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `package_gate.md` | 📄 Leaf Task | 🔄 In Progress |
| `installed/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
