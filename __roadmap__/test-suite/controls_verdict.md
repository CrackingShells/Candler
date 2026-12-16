# Controls verdict

**Goal**: The session controls refuse a broken instrument and never a correct run: `verdict` reads events (`turns`, nothing pending, `end == closed`, `close_forced == false`) and no clock arithmetic (critical: today it refuses correct runs on a fixed-sign clock error, in CI and for users)
**Estimate**: Sonnet, $5, cap $10. At the cap, stop, commit what is green, and list what is left in the leaf report.
**Branch**: `fix/controls-verdict`, worktree from `origin/main`; lands by its own pull request
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor c69fff62 HEAD` succeeds
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[cmd]` `docker info` answers, for the one container guard this leaf runs
**Success Gates**:
- ⬜ On the base, `guard_controls` given a working control whose container creation (δ) exceeds the harness's exit latency is refused with "closed … ms after its last turn"; on the tip the same measures pass. The leaf report quotes both outcomes; the case is a row of `controls_refuse_a_broken_harness_only` built from the real field meanings, not a constant.
- ⬜ `verdict` no longer reads `yielded_at_ms` or `duration_ms`; `least_yield_ms`, `CLOSE_TOLERANCE_MS`, `C1_JOB_MS`, `Measures.yielded_at_ms`, `Measures.duration_ms` and their keys in `control_digest` are gone, and a colgrep search for each name over `crates/` finds nothing
- ⬜ Every other row of `controls_refuse_a_broken_harness_only` still fails on its own fault, `close_forced` included: the report shows the `close_forced` row red when `verdict` stops checking `close_forced`
- ⬜ `__design__/architecture.md` §Session runner says the controls check the harness leaving on end of input without being forced, and no longer "between `idle_s` and `idle_s + 1 s`"
- ⬜ `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_controls::/) | test(/^guard_session::session_close_follows_the_turns$/)'` passes, and `cargo nextest run -p candler-core --test it --run-ignored only --no-tests=fail -E 'test(/controls_e2e_pinned_harness_passes$/)'` lists the e2e guard as passed
- ⬜ `cargo check --workspace --all-targets`, `cargo fmt --check` and `cargo clippy -p candler-core --all-targets -- -D warnings` pass
- ⬜ The pull request's container-e2e is green
**References**: [R01 §Observations](../../__reports__/test_suite_review/00-findings_suite_review_v0.md) — the two clock origins; [R03 §Controls verdict](../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md) — what stays and what goes, the key flow; `crates/candler-core/src/runner/exec/mod.rs::drive` — where each clock starts; `runner/exec/session.rs::session_end`, `CloseRule`
**Reuses**: `guard_controls`' existing `Fake::broken` and `working()` rig; `guard_session::session_close_follows_the_turns`, which already holds the idle wait with injected stamps
**Removes**: the window and the C1 yield floor of `verdict`; the two rows of `controls_refuse_a_broken_harness_only` that pin the window ("c2 closes 1.5 s late", "c2 closes before idle_s"); the `duration = yielded + idle*1000 + 300` arithmetic of `working()`
**Verifier**: `spec-verifier` (Sonnet), one pass. Attack targets: does any Bite the window held now go unguarded (name the guard that holds each); does `close_forced == false` really catch a harness that ignores end of input (apply the mutation); does any reader of the removed `Measures` fields remain, including a stored record read back; is the design amendment faithful to the code; is `session.yielded_at_ms` still recorded as a measure

Scope boundary: `controls.rs`, any reader of `Measures` the compiler names, `guard_controls.rs`, `__design__/architecture.md` §Session runner. Do not change the session runner, `CloseRule` or how `yielded_at_ms` is measured.

## Step 1: Show the defect on the base
**Goal**: The refusal of a correct run is a red row before any fix.
**Implementation Logic**:
Load the `designing-tests` skill. Add the row to `controls_refuse_a_broken_harness_only`, or a sibling table if the existing one only lists faults: a working C2 whose `yielded_at_ms` is counted from preparation and whose `duration_ms` from after a container creation longer than the exit latency, as `drive` produces them. It must be refused on the base. Record the message in the leaf report and keep the row uncommitted: it lands with the fix in Step 2, so no commit of the branch is red.
**Deliverables**: `__reports__/test_suite_review/leaves/controls_verdict_v0.md` (the base's refusal, quoted); the row, in the working tree
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_controls::/)'` (expected: FAIL)
**Commit**: `reports(test-suite): record the controls refusing a correct run`

## Step 2: Verdict on events
**Goal**: `verdict` keeps only the event checks.
**Implementation Logic**:
Delete the window, `least_yield_ms`, `CLOSE_TOLERANCE_MS`, `C1_JOB_MS` and the two `Measures` fields with their parsing in `from_manifest`. Remove their keys from `control_digest`. Delete the two window rows and the arithmetic of `working()`. Update the doc comments of `verdict`, `Measures` and the guard's `Guards: / Oracle: / Bite:` text to say what is. Run the mutation on the `close_forced` row. Then amend §Session runner of the architecture in the same commit, since it specifies the window.
**Deliverables**: `crates/candler-core/src/jobs/orchestrate/controls.rs` (`verdict`, `Measures`, `control_digest`); `crates/candler-core/tests/it/guard_controls.rs`; `__design__/architecture.md` §Session runner
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_controls::/) | test(/^guard_session::session_close_follows_the_turns$/)'` (expected: PASS); `cargo check --workspace --all-targets` (expected: PASS)
**Commit**: `fix(orchestrator)!: judge the session controls by events, not clocks`

## Step 3: The real harness
**Goal**: The pinned Claude Code passes both controls on a real daemon.
**Implementation Logic**:
Run the e2e guard alone. Remove what it built by exact id. Write the leaf report with both outcomes of Step 1, the mutation of Step 2 and this run.
**Deliverables**: `__reports__/test_suite_review/leaves/controls_verdict_v0.md` (Steps 2 and 3 added)
**Consistency Checks**: `cargo nextest run -p candler-core --test it --run-ignored only --no-tests=fail -E 'test(/controls_e2e_pinned_harness_passes$/)'` (expected: PASS)
**Commit**: `reports(test-suite): record the controls verdict leaf`
