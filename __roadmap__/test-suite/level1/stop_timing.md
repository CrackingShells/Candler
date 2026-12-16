# Stop timing

**Goal**: The stop ladder, the supervisor, the evaluator slots and the ingest are guarded by events and orderings: no elapsed bound, no sleep as synchronisation, no full production grace waited out in a test (high: these guards hold what a stopped or killed run leaves behind)
**Estimate**: Sonnet, $8, cap $16. At the cap, stop, commit what is green, and list what is left.
**Branch**: `test/test-suite-stop`, worktree from `test/test-suite`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/test-suite HEAD` succeeds, and `test/test-suite` holds the `support_foundation` merge
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ The leaf report first confirms or refutes the review's hypothesis for `wiring_stop_execs_in_the_container_with_the_observed_id` (87 s): two 10 s graces per row, a fake client that ignores the pre-stop and TERM. It quotes the fake client script.
- ⬜ `wiring_stop_execs…` is one guard per row on `Graced` with a short grace and the release-gated client. Its oracle (the exec ran in the container with the observed id) is unchanged. The child-session row is either kept as a row or moved to the OpenCode driver's guard, with the reason. Each guard is seen red when the exec uses another id.
- ⬜ `stopped_run_has_its_agent_recorded_before_the_hook_sweeps` and `stop_that_races_the_clients_own_exit_is_still_a_stop` use the release-gated client: the race is made by the test writing the release after the cancel, not by a 2 s exit
- ⬜ In guard_supervise:
  - `the_deadline_counts_from_the_spawn` asserts that the child died with nobody waiting, then that `wait` returns `Ended::Deadline`;
  - `a_grandchild_holding_the_pipe_does_not_hold_wait` asserts that `wait` returned while the grandchild is alive;
  - `a_sweeper_that_overruns_the_grace_is_not_waited_for` blocks its sweeper on a latch the test releases after `stop` returns;
  - none asserts an upper bound on elapsed time.
- ⬜ `guard_engine::e2_one_evaluator_slot_serialises_requests_and_two_overlap` judges two slots by a rendezvous (each evaluator waits to see the other's start) and one slot by line order, with no `@SLEEP@` window
- ⬜ `guard_ingest::i4_a_killed_ingest_resumes_to_the_fresh_store` and `i4_nothing_half_written_is_a_record` are deleted. The commit names `guard_run_exec::b30_sealed_layout_and_done_last`, `guard_run_plan::b26_resume_deletes_nothing_and_numbers_attempts` and `guard_ingest::i4_an_unsealed_run_is_replaced`.
- ⬜ `all_gone`'s hang limit is at least 30 s; Python `test_guard_isolation.py::late_select` waits for the child's exit instead of sleeping 0.5 s
- ⬜ Each changed guard is seen red under its Bite, and the report quotes the failing assertion
- ⬜ These pass, and the report gives each filter's slowest test against the baseline:
  - `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_wiring::/) | test(/^guard_container_record::/) | test(/^guard_supervise::/) | test(/^guard_engine::/) | test(/^guard_job_runtime::/)'`;
  - `cargo nextest run -p candler --test it --no-tests=fail -E 'test(/^guard_ingest::/)'`;
  - `uv run --frozen pytest -q tests/test_guard_isolation.py` in `python/candler-evaluator`.
**References**: [R02 §Timing sites, §Cost without timing](../../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — the rows; [R03 §Key flows: A stop under test](../../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md); `crates/candler-core/src/supervise/stop.rs` — the ladder (product behaviour, unchanged); `crates/candler-core/tests/it/guard_job_orchestrate.rs::b34_cap_stops_live_runs_only` — the pattern of an injected clock with no deadline
**Reuses**: the foundation's `Graced`, release-gated client, `until`, `Recorder`; `gone` and the process-liveness helpers of guard_supervise
**Removes**: the slack-band assertions; the `Slow` sweeper's 2 s sleep; the 2 s client exit; the `@SLEEP@` overlap window; the two `i4` kill tests; the Python sleep
**Verifier**: none; the depth's seam review reads this leaf's diff

Scope boundary: the files the campaign README gives this leaf. No production code: graces are shortened through the driver a test hands in, never by patching `supervise/`.

## Step 1: Confirm the cause, then the wiring and record guards
**Goal**: The 87 s and 10 s waits are explained and gone.
**Implementation Logic**:
Load the `designing-tests` skill. Read the fake client script and the `OpenCodeDriver` stop spec; record what each row waits for. Move the rows onto `Graced` and the release-gated client, one guard per row. Rewrite the two container-record guards the same way. See each red under its Bite.
**Deliverables**: `crates/candler-core/tests/it/guard_wiring.rs`; `crates/candler-core/tests/it/guard_container_record.rs`; `__reports__/test_suite_review/leaves/stop_timing_v0.md` (the cause)
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_wiring::/) | test(/^guard_container_record::/)'` (expected: PASS)
**Commit**: `test(test-suite): stop the wiring and record guards waiting out graces`

## Step 2: Supervisor and slots by order
**Goal**: guard_supervise and the slot guard assert orderings.
**Implementation Logic**:
Rewrite the three supervise guards and the slot guard as the gates say; raise `all_gone`'s limit. See each red under its Bite.
**Deliverables**: `crates/candler-core/tests/it/guard_supervise.rs`; `crates/candler-core/tests/it/guard_engine.rs` (`e2_one_evaluator_slot…`); `crates/candler-core/tests/it/support/job_runtime.rs` (`all_gone`)
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_supervise::/) | test(/^guard_engine::/) | test(/^guard_job_runtime::/)'` (expected: PASS)
**Commit**: `test(test-suite): assert the supervisor and the slots by order`

## Step 3: The ingest kill and the Python wait
**Goal**: The last two timing sites go.
**Implementation Logic**:
Delete the two `i4` kill tests in a commit that names the guards keeping their fact. Make `late_select` wait for the child's exit. Run the filters and finish the report.
**Deliverables**: `crates/candler/tests/it/guard_ingest.rs`; `python/candler-evaluator/tests/test_guard_isolation.py`; the leaf report
**Consistency Checks**: `cargo nextest run -p candler --test it --no-tests=fail -E 'test(/^guard_ingest::/)'` (expected: PASS)
**Commit**: `test(test-suite): drop the timed ingest kill and the Python sleep`
