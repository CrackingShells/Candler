# Fourth level: the job rigs

## Context
Depth 3, added by A1. `rigs` runs after every group the `tests/it` job rigs reach (`supervise`, `jobs`, `runner`, `isolation`) is classified, and narrows the items those leaves held for the rigs; the close follows one level deeper.

## Goal
No item stays `pub` only because a test rig builds it by hand.

## Pre-conditions
- [x] `[cmd]` `git log --merges --format=%s test/pub-classification | grep -Fqx 'merge(test-suite): keep only the API of runner public'` succeeds, and the same for `isolation_gateway` and `isolation_model_image`

## Success Gates
- ✅ The gates of `rigs.md` hold and its verifier's findings are fixed or ruled out

## Status
```mermaid
graph TD
    close[Close]:::planned
    rigs[Rigs: the tests/it job rigs and the items held for them]:::amendment
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `close/` | 📁 Directory | ⬜ Planned |
| `rigs.md` | 📄 Leaf Task | 🔵 Amendment |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A1 | 2026-12-18 | `__reports__/test_suite_review/leaves/pub_class_amendment_a1_v0.md` | ["second/third/fourth/", "second/third/fourth/rigs.md"] | Level 1 found guards built on the tests/it job rigs that no single leaf can route, and Eliott's D2 ruling let e2e guards move into the lib: adds the rigs leaf, sweeps the open gates, re-sizes the isolation leaves |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
