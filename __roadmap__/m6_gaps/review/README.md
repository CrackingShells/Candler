# Review

## Context
Level 2 of the M6 gaps campaign. It runs after the three build leaves are `done`: `opencode_stop_guard` is already merged into `fix/m6-gaps`, and `fix/job-refusal-record` and `fix/needs-batches` wait on their branches for the review below.
- Each review is one cold pass by a fresh Sonnet agent (`model: "sonnet"`), read-only on code. It gets the leaf file, the leaf branch's diff against `fix/m6-gaps` and the code, not the builder's report or conclusions, and reads code with colgrep only.
- Each reviewer judges two lenses. **Mechanistic validity:** is the change correct? **Sustainability, scalability and efficiency** at the three levels the work touches: how it was developed, what it leaves in the code, how it is consumed. Each answer cites a `file:line`, a command and its output, or a transcript measure.
- Findings go back to the leaf branch, where the leaf's own builder fixes them (the lead continues that agent with `SendMessage`); a finding not fixed is recorded as an observation with its reason. Then the leaf is rebased onto `fix/m6-gaps` and merged with `git merge --no-ff`, and the lead runs the whole suite. No second review round follows.
- `opencode_stop_guard` has no review leaf. The lead checked, in its place: the Docker logs of the base failure, the bite and the pass; that the image is built through `version_probe_e2e`'s builder, so the layer cache keeps a second build cheap; that the image is removed by id; and the time the guard adds to `container-e2e`.
- `close/` (level 3) runs after both reviewed leaves have merged.

## Goal
Each risky change is judged on validity and on develop, leave and consume before it merges, in one pass.

## Pre-conditions
- [ ] `[cmd]` `git merge-base --is-ancestor test/opencode-stop-guard fix/m6-gaps` succeeds
- [ ] `[nl]` `job_refusal_record` and `needs_batches` are `done` on their branches, each with its leaf report

## Success Gates
- ⬜ `__reports__/m6_gaps/reviews/job_refusal_record_v0.md` and `__reports__/m6_gaps/reviews/needs_batches_v0.md` answer every question of their leaf with evidence
- ⬜ Every finding is fixed on its leaf branch or recorded as an observation with its reason
- ⬜ `git merge-base --is-ancestor fix/job-refusal-record fix/m6-gaps` and `git merge-base --is-ancestor fix/needs-batches fix/m6-gaps` succeed, each merged with `--no-ff`, and `cargo nextest run --workspace` passed after each merge

## Status
```mermaid
graph TD
    review_job_refusal[Review: job refusal]:::done
    review_needs_batches[Review: needs batches]:::done
    review_needs_refusal_code[Review: needs refusal code]:::amendment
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
| `review_job_refusal.md` | 📄 Leaf Task | ✅ Done |
| `review_needs_batches.md` | 📄 Leaf Task | ✅ Done |
| `review_needs_refusal_code.md` | 📄 Leaf Task | 🔵 Amendment |
| `close/` | 📁 Directory | ✅ Done |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
