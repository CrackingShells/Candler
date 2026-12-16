# Rule and close

**Goal**: AGENTS.md states where test code lives and what it may reach, the whole boundary map holds on the tip, and the one PR is ready for Eliott
**Estimate**: coordinator, $2.
**Branch**: `claude/test-suite-interlude-clean` (the integration branch)
**Pre-conditions**:
- [ ] Depth 2 merged and its gates recorded in the Progress table
**Success Gates**:
- ⬜ AGENTS.md §Tests names the three test crates and their boundaries (`candler-test-std`: nothing in Candler, the oracle side; `candler-test-driver`: candler-harness and schemas; `candler-test-core`: candler-core and below), and states: no test feature, test-gated item, test hook or test tooling is compiled into a product crate, and no item is `pub` only so a test can reach it; `#[cfg(test)]` code in a product crate is the norm, and no product `src/`, `cfg(test)` included, uses `candler-test-core` or `candler-test-driver` (they link a second copy of the crate under test); the guards of a private decision live in a sibling `tests.rs`; a seam is built as a pure decision over facts (`CloseRule`, the signal guard) or an injected clock (`deadline::Clock`, `Scheduler::with_clock`)
- ⬜ B8 on the tip: pattern `testkit|test-support|conformance|candler_core::testing|isolation::testing` over `AGENTS.md CONTRIBUTING.md README.md crates/*/README.md .config .github` shows only the new names; the core README has no §Feature for `test-support`
- ⬜ The boundary map B1–B8 is re-run on the tip exactly as R04 writes it, each empty result re-checked with a second query of another shape, and the result table (baseline, after, expected) is recorded in `__reports__/test_suite_review/leaves/interlude_close_v0.md`
- ⬜ The double build is measured: the number of distinct `candler_core` lib artifacts in `cargo build --workspace --tests --message-format json` on `7d487453` and on the tip, recorded in the same report
- ⬜ `__reports__/test_suite_review/README.md` Status says the interlude landed and points to campaign 2
- ⬜ The campaign's shared `CARGO_TARGET_DIR`, the leaf worktrees and their branches are removed after their merges, and the probe branches deleted; recorded in the report
- ⬜ The PR body is written in `__reports__/test_suite_review/leaves/interlude_pr_body.md` (why, changes, hard parts, not covered, observations; title ≤ 66 characters), and Eliott has said yes before any push
**References**: [R04 §Baseline boundary map; §Contracts](../../../../../__reports__/test_suite_review/04-architecture_interlude_v0.md); [R03 §"Interlude, then campaign 2"](../../../../../__reports__/test_suite_review/03-knowledge_transfer_campaign1_v0.md); every leaf report under `__reports__/test_suite_review/leaves/`
**Reuses**: the leaf reports' hit lists
**Removes**: the campaign's target directory, worktrees and scratch branches
**Verifier**: none; the coordinator's own run of the map is the check on the campaign's single purpose.

## Step 1: The rule and the docs
**Goal**: Agents read the rule where they look for it.
**Implementation Logic**:
Rewrite AGENTS.md §Tests' support paragraph and the core README §Feature; update the reports README Status. Run B8.
**Deliverables**: `AGENTS.md`; `crates/candler-core/README.md`; `__reports__/test_suite_review/README.md`
**Consistency Checks**: B8 shows only the new names (expected: PASS)
**Commit**: `docs(test-suite): state where test code lives and what it reaches`

## Step 2: The map, the measure, the PR body
**Goal**: The boundaries are shown moved, and the PR is ready.
**Implementation Logic**:
Re-run B1–B8 and the double-build count; write the close report and the PR body; remove what the campaign made; ask Eliott before pushing.
**Deliverables**: `__reports__/test_suite_review/leaves/{interlude_close_v0.md,interlude_pr_body.md}`
**Consistency Checks**: every row of the map shows its expected result (expected: PASS)
**Commit**: `reports(test-suite): close the interlude with the boundary map`
