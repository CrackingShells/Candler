# Supervisor seams

**Goal**: Every remaining test-only seam of candler-core has a verdict, applied: deleted, or kept as product API with a product caller or a documented library use; and the S2/S3 seam is probed for campaign 2a.1
**Estimate**: Sonnet, $5, cap $10. At the cap, stop, commit what is green, and list the seams left with their proposed verdict.
**Branch**: `test/interlude-seams`, worktree from `claude/test-suite-interlude-clean` after depth 0
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor claude/test-suite-interlude-clean HEAD` succeeds, and the base holds both depth-0 merges
**Success Gates**:
- ⬜ The leaf report holds the verdict table for `holds_group`, `with_signaller` + `Signaller`, `kill_all` (and what `signal_all` becomes), `destroyer_for_tests`, `DockerControlRunner::run_in`, `GatewayHandle::secret_hex`: each with its verdict, the product caller (file:line) or the library use its doc states, or the rewritten test users
- ⬜ `holds_group` is gone; pattern `holds_group` over `crates` returns 0 hits
- ⬜ Each seam kept as product API carries no `cfg(feature)` or `cfg(any(test, …))` line and has a Grit doc comment saying who calls it and why; each seam removed has 0 hits over `crates` (its pattern in the report)
- ⬜ B3 on the tip, over the product `src` set: every hit is gone or a row of the verdict table; the raw hit list is in the report
- ⬜ Each rewritten guard (R04 §Per-seam verdicts, list of guards losing access, guard_signal excepted) keeps its Bite and was seen red once under the mutation the report names
- ⬜ `crates/candler-core/tests/vectors/platform_inventory.toml` agrees with the `kill_all` verdict
- ⬜ If an e2e guard was renamed or removed, `.config/e2e-guards.txt` is regenerated as its header says
- ⬜ S2/S3 probe: the report says whether a paused-clock variant of `the_deadline_counts_from_the_spawn` (tokio `test-util`, `current_thread`, `start_paused`) goes red when the deadline is broken and stays green over 20 runs otherwise, and gives the seam campaign 2a.1 should use (the paused clock, or `Supervisor::with_clock` over `deadline::Clock`). The probe code stays on a scratch branch, not merged; S2 and S3 themselves are not changed.
- ⬜ `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_supervise::/) | test(/^guard_protocol_client::/) | test(/^guard_container_stop::/) | test(/^guard_container_guard::/) | test(/^guard_job_runtime::/) | test(/^guard_engine::/) | test(/^guard_seams::/) | test(/^guard_trace_context_start::/)'` passes; `cargo check --workspace --all-targets` compiles the e2e guards; the Linux-target check passes. The e2e guards themselves run in container-e2e on the PR; run one locally only if Docker is free, and remove only the ids you made.
**References**: [R04 §Per-seam verdicts; §The S2/S3 seam](../../../__reports__/test_suite_review/04-architecture_interlude_v0.md); `crates/candler-core/src/supervise/mod.rs:128-147`; `src/isolation/docker.rs:555-561`; `src/jobs/orchestrate/controls.rs:599-617`; `src/isolation/model.rs:528-539`; `src/supervise/spawn.rs:25,464,665`; `src/supervise/stop.rs:45,782-789`; `src/evaluation/client/deadline.rs`; `tests/it/guard_supervise.rs:124-140,1180-1222`; context7 `/tokio-rs/tokio` on `start_paused` and auto-advance
**Reuses**: `Supervisor::reap`/`stop`, the public docker and gateway paths, `deadline::Clock`
**Removes**: `Supervisor::holds_group`; each seam the verdict deletes
**Verifier**: shared with `signal_decision` (see there). Attack targets for this leaf: a seam kept as product API with no real caller or library use; a guard rebuilt through a public path that no longer reaches what it guarded; a probe verdict that rests on fewer than 20 runs or on no red run.

Scope boundary: the seams above and their guards. `signal.rs` belongs to `signal_decision`: if a verdict needs `signal_all` or `Signaller` to change there, write it in the report for depth 2 instead of editing the file. Deleting the `test-support` feature belongs to depth 2.

## Step 1: Verdicts
**Goal**: Each seam has a verdict grounded in the code.
**Implementation Logic**:
Build the colgrep index on your worktree. For each seam, search its product callers over the product `src` set (pattern and semantic shapes) and its test users over `crates/*/tests`. A seam with a product caller, or a library use a consumer of candler-core plausibly needs (as `deadline::Clock` has), stays as product API; otherwise its tests go through public paths or real processes and it is deleted. Write the table before changing code.
**Deliverables**: `__reports__/test_suite_review/leaves/supervisor_seams_v0.md` (the verdict table with every search and its hits)
**Consistency Checks**: every seam of the Success Gates has a row (expected: PASS)
**Commit**: `reports(test-suite): rule on the supervisor seams`

## Step 2: Apply the verdicts
**Goal**: The table is true of the code.
**Implementation Logic**:
Delete `holds_group` and each seam the table deletes; rewrite their test users, keeping each guard's name, Oracle and Bite, and see each rewritten guard red once. For each seam kept, drop its gate and write its doc comment. The commit removes public items: it carries a `BREAKING CHANGE:` footer.
**Deliverables**: `crates/candler-core/src/{supervise/mod.rs,isolation/docker.rs,isolation/model.rs,jobs/orchestrate/controls.rs}`; the rewritten guards and support modules; `tests/vectors/platform_inventory.toml`; `.config/e2e-guards.txt` if needed
**Consistency Checks**: the nextest command of the Success Gates (expected: PASS); `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` (expected: PASS)
**Commit**: `refactor(supervisor): settle the test-only supervisor seams`

## Step 3: S2/S3 probe
**Goal**: Campaign 2a.1 knows which clock seam S3 needs.
**Implementation Logic**:
On a scratch branch off your leaf branch, add tokio `test-util` as a dev-dependency and write the paused-clock variant of S3. Run it 20 times green, then break the deadline (spawn without it) and see whether it goes red. Record runs and outcome; do not merge the branch.
**Deliverables**: the probe section of the leaf report
**Consistency Checks**: the report gives 20 green runs and one red run, or names why red cannot be reached (expected: PASS)
**Commit**: `reports(test-suite): probe the paused clock for the spawn deadline`
