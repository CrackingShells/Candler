# Seams

## Context
Depth 3: the two seams every later reader uses. `reference_resolver` pins each reference through one local-git-directory function; `driver_layouts` says where each harness lays a reference out. They share no file; `consumers/` builds on both.

## Goal
Every reference is pinned once and has a layout, or is refused

## Pre-conditions
- [ ] `[nl]` `reference_schemas` is merged into `feat/treatment-record` and its integration gate is recorded

## Success Gates
- ⬜ `reference_resolver.md`, `driver_layouts.md` and every node under `consumers/` are done

## Status
```mermaid
graph TD
    reference_resolver[Reference resolver]:::inprogress
    driver_layouts[Driver layouts]:::inprogress
    consumers[Consumers]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `reference_resolver.md` | 📄 Leaf Task | 🔄 In Progress |
| `driver_layouts.md` | 📄 Leaf Task | 🔄 In Progress |
| `consumers/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
