# Narrowing

## Context
Depth 2. It starts after depth 1 is merged and the coordinator has checked the seam between them: depth 1 removed some of the items gated on the feature, so each one left is re-checked against the tip before it goes.

## Goal
No product crate holds an item test-only by construction: candler-core has no `test-support` feature and nothing gated on it, and test tooling sits under `cfg(test)`.

## Pre-conditions
- [ ] `[cmd]` the coordinator has listed, on the integration tip, the items still gated on the feature

## Success Gates
- ✅ B1 and B7 on the tip show their "Expected after" result
- ✅ `cargo tree -p candler-core -e dev` shows no dependency of candler-core on itself

## Status
```mermaid
graph TD
    narrow_core[Narrow core]:::inprogress
    narrow_schemas_drivers[Narrow schemas and drivers]:::inprogress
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
| `narrow_core.md` | 📄 Leaf Task | 🔄 In Progress |
| `narrow_schemas_drivers.md` | 📄 Leaf Task | 🔄 In Progress |
| `close/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
