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
    signal_decision[Signal decision]:::done
    supervisor_seams[Supervisor seams]:::done
    pub_inventory[Pub inventory]:::done
    level2[Narrowing]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `signal_decision.md` | 📄 Leaf Task | ✅ Done |
| `supervisor_seams.md` | 📄 Leaf Task | ✅ Done |
| `pub_inventory.md` | 📄 Leaf Task | ✅ Done |
| `level2/` | 📁 Directory | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `signal_decision.md` | --- | 3 | Done. Branch `test/interlude-signal`, merge e35f1c9a. Guard split into `signal/{mod,decide,read}.rs`, sweep into `decide_sweep` over `SweepFacts`; overrides `with_verifier`, `with_inspector`, `Inspector`, `with_identity`, `seed_unchecked`, `with_listing` deleted. Scope `orchestrator` (cog has no `supervisor`). Verifier: pass; one behaviour note added to the equivalence table (leader read once, refuses in the race the old code let through, the safe direction). Linux `/proc` reader compiled, not run on this host. |
| `supervisor_seams.md` | --- | 4 | Done. Branch `test/interlude-seams`, merge 8ec7a44f. Rulings: `with_signaller`, `kill_all`, `destroyer_for_tests`, `secret_hex`, `holds_group` deleted; guards observe real TERM-trapping children with bystander groups; `secret_hex` spec defect accepted (scan the `run_tag` of a foreign run key); reap→register refusal rows (own pid, pid 1) dropped as unsafe with real signals, guarded at unit level; `container_stop_e2e` and b36 destroy through `over_docker` (no public constructor for an allowlisted real destroyer, `pub` not widened); probe branch waived, variant described in the report. `run_in` kept, ruled at depth 2. Docker e2e guards run: 17/17 pass, foreign-tag Bite seen red. |
| `pub_inventory.md` | --- | 1 | Done. Branch `test/interlude-inventory`, merge 5299d73b. Classes decided by the compiler; 544 items only tests use (core 481, schemas 51, harness 10, claude-code 2), the evidence for campaign 2's design classification; a probe narrowed them all at once with product targets building. Feature-gated users invisible to the probe; 186 macro-generated items unresolved. |
