# Session timing

**Goal**: The session runner's guards assert events and orderings, never elapsed time: the close is delivered after the last turn, once, never while work is pending and never under `none`, and each way a session ends is its own guard (high: the session measures are what users' session runs record)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit what is green, and list what is left.
**Branch**: `test/test-suite-session`, worktree from `test/test-suite`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/test-suite HEAD` succeeds, and `test/test-suite` holds the `support_foundation` and `controls_verdict` merges
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ `session_close_wired_through_the_run_loop` asserts, from the stub's trace: the last `result` before the EOF, one EOF, none while a task is pending, none under `idle_s = none`. It runs with `idle_s` 0 or 1 and holds no tolerance band, and is seen red when the run loop closes before the last turn ends and when it closes twice.
- ⬜ `session_measures_by_how_the_session_ended` is one guard per way of ending, each with the `end`, `ended_by`, `close_forced` and totals of its row, and no window on `yielded_at_ms` (`>= floor` may stay, as an ordering fact). Steps that waited out a real wall wait on a stub marker; walls are a few hundred milliseconds where a wall is the point.
- ⬜ `session_hooks_leave_the_run_as_it_is` no longer needs a 4 s wall; the two hook-log refusals (`a_linked_hook_log_is_not_archived`, `an_oversized_hook_log_is_not_archived`) are one table; `session_census_names_the_instruction_files_the_hooks_saw` stays
- ⬜ `session_close_follows_the_turns` is unchanged and remains the only guard of the close rule's timing
- ⬜ Each changed guard is seen red under its Bite, and the report quotes the failing assertion
- ⬜ `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_session::/) | test(/^guard_controls::/)'` passes; the report gives the filter's slowest test against the baseline (20.6 s)
- ⬜ The stub harness sleeps only to play a script's own pauses, never to wait for the core; every core-facing wait is a marker or `until`
**References**: [R02 §Timing sites, §Runtime](../../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — the rows; `crates/candler-core/src/runner/exec/session.rs` — `CloseRule`, `session_end`, `control`; `crates/candler-core/tests/it/support/session_rig.rs` — the stub harness; `__design__/architecture.md` §Session runner
**Reuses**: the foundation's `Graced` and `until`; `session_rig`'s stub and `rig::run`; `CloseRule`'s injected clock through the existing `replay` helper
**Removes**: the tolerance band of the wired test; the window of the "closed" row; the 4 s wall of the hooks test; the stub's sleeps that stood in for synchronisation
**Verifier**: none; the depth's seam review reads this leaf's diff

Scope boundary: `guard_session.rs` and the session parts of `support/session_rig.rs`. The six resolve and plan tests that live in `guard_session.rs` stay where they are (campaign 2 moves them). No production code.

## Step 1: The wired close as an ordering fact
**Goal**: `session_close_wired_through_the_run_loop` holds no time band.
**Implementation Logic**:
Load the `designing-tests` skill. Rewrite the assertions on the stub's trace order. Shorten `idle_s`. See it red under both mutations, then green.
**Deliverables**: `crates/candler-core/tests/it/guard_session.rs` (`session_close_wired_through_the_run_loop`)
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_session::session_close_/)'` (expected: PASS)
**Commit**: `test(test-suite): assert the session close by order, not by time`

## Step 2: One guard per ending
**Goal**: The measures guard splits into rows that run in parallel and wait on events.
**Implementation Logic**:
One `#[test]` per row, sharing a row helper. Replace each real-wall wait by a stub marker or `until`. Keep the c1 totals row whole. Drop the window of the "closed" row.
**Deliverables**: `crates/candler-core/tests/it/guard_session.rs` (one guard per ending); `crates/candler-core/tests/it/support/session_rig.rs` (stub markers)
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_session::/)'` (expected: PASS)
**Commit**: `test(test-suite): guard each way a session ends on its own`

## Step 3: Hooks, then the report
**Goal**: The hook guards stop paying a full wall.
**Implementation Logic**:
Shorten the hooks test, merge the two refusals into one table, run the filters, and write the leaf report with each Bite's red run and the filter's slowest test.
**Deliverables**: `crates/candler-core/tests/it/guard_session.rs` (hook guards); `__reports__/test_suite_review/leaves/session_timing_v0.md`
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_session::/) | test(/^guard_controls::/)'` (expected: PASS)
**Commit**: `test(test-suite): stop the hook guards waiting out a wall`
