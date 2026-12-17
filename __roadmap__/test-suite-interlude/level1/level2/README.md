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
    narrow_core[Narrow core]:::done
    narrow_schemas_drivers[Narrow schemas and drivers]:::done
    close[Close]:::done
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `narrow_core.md` | 📄 Leaf Task | ✅ Done |
| `narrow_schemas_drivers.md` | 📄 Leaf Task | ✅ Done |
| `close/` | 📁 Directory | ✅ Done |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `narrow_core.md` | --- | 4 | Done. Branch `test/interlude-narrow-core`, merge d48c5e71. `test-support` and core's self dev-dependency gone, `supervise::signal` `pub(crate)`, `signal_all` deleted, `Supervisor::guard` narrowed, `run_in` and the trace guard moved into `controls/tests.rs`. Ruling (2026-12-17): the leaf first narrowed ordinary `pub` items by usage and stopped at its cap with about 480 rows left; a count of callers cannot tell a test hook from API only tests exercise yet, so the scope was cut back to items test-only by construction and the usage narrowing dropped from history. The remaining rows go to campaign 2 as design input. Verifier pass: sound; F1 (images left on a panic) fixed with a `Drop`, whose panic path is not demonstrated (it would mean removing a pre-existing image). |
| `narrow_schemas_drivers.md` | --- | 5 | Done. Branch `test/interlude-narrow-rest`, merge af72ac97. Ruling: candler-schemas is the wire contract plugins pin, so a constructor, builder, reader or validator with no caller in this repository is library API, not test-only (R04: every consumer through the API). Landed: the schema drift check and pattern-vector guard moved into the crate's `cfg(test)` modules; the opencode guard reads through public paths. Rows whose only users are tests stay public, listed for campaign 2. |
| `close/` | --- | 4 | Done. Both narrowing leaves are done and the close leaf passed its gates. |
