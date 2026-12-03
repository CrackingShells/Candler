# Consumers

## Context
Depth 4: the producers of runs move to references while the old form still works through the shim. `planner_cli` pins once per distinct reference and stages from the layout; `import_rules` names references in the import rules. They share no file; `contract/` holds the break that retires the old form.

## Goal
Native runs and imports carry references end to end, beside the old form

## Pre-conditions
- [ ] `[nl]` `reference_resolver` and `driver_layouts` are merged into `feat/treatment-record` and the depth 3 integration gate is recorded

## Success Gates
- ⬜ `planner_cli.md`, `import_rules.md` and every node under `contract/` are done

## Status
```mermaid
graph TD
    planner_cli[Planner and CLI]:::inprogress
    import_rules[Import rules]:::inprogress
    contract[Contract]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `planner_cli.md` | 📄 Leaf Task | 🔄 In Progress |
| `import_rules.md` | 📄 Leaf Task | 🔄 In Progress |
| `contract/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
