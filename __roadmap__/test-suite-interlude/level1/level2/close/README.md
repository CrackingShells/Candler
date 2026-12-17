# Close

## Context
Depth 3, done by the coordinator. It states the rule where agents read it, proves the boundaries moved by re-running the whole map, and opens the one PR.

## Goal
The rule is written in AGENTS.md, the boundary map holds on the tip, and the PR is ready for Eliott.

## Pre-conditions
- [ ] Depth 2 merged and its gates recorded in the Progress table

## Success Gates
- ✅ `rule_and_close.md`'s gates pass

## Status
```mermaid
graph TD
    rule_and_close[Rule and close]:::done
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `rule_and_close.md` | 📄 Leaf Task | ✅ Done |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `rule_and_close.md` | --- | 4 | Done on the integration branch, by the coordinator. AGENTS.md §Tests and the reports Status rewritten for the corrected rule; two candler-test-core doc links and one moved `codes.toml` row fixed. Boundary map re-run on `f798a9f6`: B1–B8 pass; B7 lists 582 items only tests use for campaign 2. Double build: 1 core lib in `build --tests` before and after; a second cause across two invocations (third-party dev-dependency features) recorded. Full nextest run: 838 passed, 31 skipped. Report `interlude_close_v0.md`, PR body `interlude_pr_body.md`. |
