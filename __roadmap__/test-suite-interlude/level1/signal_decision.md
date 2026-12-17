# Signal decision

**Goal**: The signal guard and the marker sweeper decide by a pure function over facts, read by a thin OS reader, and their four overrides and `with_listing` are deleted (critical: this is the kill path, and a rule that changes here signals the wrong process)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit what is green, and list the rules not yet moved.
**Branch**: `test/interlude-signal`, worktree from `claude/test-suite-interlude-clean` after depth 0
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor claude/test-suite-interlude-clean HEAD` succeeds, and the base holds both depth-0 merges
**Success Gates**:
- ⬜ `crates/candler-core/src/supervise/signal/` holds a crate-private decision (`decide` over `Facts`, as R04 §Contracts sketches) and an OS reader; the decision calls no OS function: colgrep pattern `rustix|libc|/proc|getpgid|getpid|process_start|std::fs` over the decision's file returns 0 hits
- ⬜ B3 subset: pattern `with_verifier|with_inspector|with_identity|seed_unchecked|with_listing|Inspector` over `crates` returns 0 hits; `ProcMarkerSweeper` decides over a pid list it is handed
- ⬜ The leaf report holds an equivalence table: each rule of today's `Guard::signal_*` and of the sweep, in today's order, with the branch of the decision that applies it and the guard that shows it
- ⬜ guard_signal's tests that needed an override live in `src/supervise/signal/tests.rs` (and the sweep's in a sibling `tests.rs`), each reached by one `#[cfg(test)] mod tests;` line; each keeps its Guard, Oracle and Bite and was seen red once under the mutation the report names
- ⬜ Tests left in `tests/it/guard_signal.rs`, if any, go through the public API and real processes only
- ⬜ `cargo nextest run -p candler-core --lib --no-tests=fail -E 'test(/supervise::/) | test(/jobs::runtime::sweep::/)'` and `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_signal::/) | test(/^guard_supervise::/) | test(/^guard_job_runtime::/)'` pass (drop a filter whose tests all moved, and say so); the Linux-target check passes (the reader reads `/proc` on Linux)
- ⬜ `signal_all` and the `test-support` gates in `signal.rs` that serve `supervisor_seams`' seams stay as they are; the report lists them for depth 2
**References**: [R04 §Contracts (the signal guard as a pure decision); §Per-seam verdicts](../../../__reports__/test_suite_review/04-architecture_interlude_v0.md); `crates/candler-core/src/supervise/signal.rs:159-419`; `src/jobs/runtime/sweep.rs:85-92`; `tests/it/guard_signal.rs`; `src/runner/exec/session.rs` (`CloseRule`, the precedent)
**Reuses**: `ProcessStart`, `platform::process_start`, the guard's table and refusal types
**Removes**: `Guard::{with_verifier, with_inspector, with_identity, seed_unchecked}`, `Inspector`, `ProcMarkerSweeper::with_listing`, the guard_signal tests that needed them
**Verifier**: shared with `supervisor_seams`: one `spec-verifier` (Sonnet) pass over both leaves. Attack targets: a fact set on which `decide` differs from today's rules (take each guard_signal test's facts, and the boundary cases: leader gone, pid reused with another start, caller in the target group); a rewritten guard that no longer goes red under its Bite; an OS read left inside the decision; a fact the reader can fail to read that the decision does not refuse on.

Scope boundary: `signal.rs`, its new sibling directory, `sweep.rs` and guard_signal. `Supervisor`, `Signaller`, `kill_all` and every other seam belong to `supervisor_seams`.

## Step 1: The decision and the reader
**Goal**: `Guard` and `ProcMarkerSweeper` keep their public behaviour, built on a pure decision.
**Implementation Logic**:
Build the colgrep index on your worktree. Write the equivalence table first, from the code, into the leaf report. Split each `signal_*` into `read_facts` then `decide` then act, keeping refusal values as they are; reader failures become absent facts, which the decision refuses on. Do the same for the sweep. Delete the overrides. The commit removes public items behind `test-support`: it carries a `BREAKING CHANGE:` footer.
**Deliverables**: `crates/candler-core/src/supervise/signal/{mod.rs,decide.rs,read.rs}` (or names the code suggests, reported); `src/jobs/runtime/sweep.rs`; `__reports__/test_suite_review/leaves/signal_decision_v0.md` (the equivalence table)
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: FAIL only in guard_signal, which step 2 rewrites); the Linux-target check of `-p candler-core --lib` (expected: PASS)
**Commit**: `refactor(supervisor): decide signals over read facts`

## Step 2: The guards over facts
**Goal**: Each rule is shown by a guard that hands the decision its facts.
**Implementation Logic**:
Move each guard_signal test that used an override to `signal/tests.rs`, as a test of `decide` over the facts the override used to fake; keep its name, Oracle and Bite, and see it red once by breaking the rule it guards. Keep in `tests/it/guard_signal.rs` only tests over real processes. Record B3's raw hits in the report.
**Deliverables**: `crates/candler-core/src/supervise/signal/tests.rs`; the sweep's `tests.rs`; `tests/it/guard_signal.rs` (reduced or removed, with its `mod` line in `tests/it/main.rs`); the report's red-run list and B3 hits
**Consistency Checks**: the nextest commands of the Success Gates (expected: PASS); `cargo clippy -p candler-core --all-targets -- -D warnings` (expected: PASS)
**Commit**: `test(supervisor): guard the signal rules over facts`
