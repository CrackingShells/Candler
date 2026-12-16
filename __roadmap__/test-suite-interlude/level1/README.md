# Seams and inventory

## Context
Depth 1 of the interlude. It starts after both depth-0 leaves are merged, so the test crates exist and `testing`/`isolation::testing` are gone from candler-core. It removes or settles every product seam left behind the `test-support` feature (R04 §Per-seam verdicts), probes the S2/S3 seam for campaign 2a.1, and takes the inventory of `pub` items only tests use, for campaign 2.

## Goal
Every test-only seam in candler-core is deleted, made a pure decision, or kept with a recorded product reason, and the `pub` inventory lists every item whose only users outside its crate are tests.

## Pre-conditions
- [ ] `[cmd]` B2 over the product `src` set returns 0 hits on the integration branch (depth 0 merged)

## Success Gates
- ✅ B3 on the tip: every hit is either gone or a row of the seam verdict table in `supervisor_seams`'s leaf report with its reason
- ✅ `__reports__/test_suite_review/leaves/pub_inventory_v0.md` exists, and its table names, for each such item, its crate, path, users and the visibility its crate-internal users would allow
- ✅ The shared verifier's findings over `signal_decision` and `supervisor_seams` are all closed or ruled on by the coordinator, recorded in the Progress table

## Status
```mermaid
graph TD
    signal_decision[Signal decision]:::planned
    supervisor_seams[Supervisor seams]:::planned
    pub_inventory[Pub inventory]:::planned
    level2[Narrowing]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `signal_decision.md` | 📄 Leaf Task | ⬜ Planned |
| `supervisor_seams.md` | 📄 Leaf Task | ⬜ Planned |
| `pub_inventory.md` | 📄 Leaf Task | ⬜ Planned |
| `level2/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
