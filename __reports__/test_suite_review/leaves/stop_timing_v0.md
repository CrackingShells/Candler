# Leaf report: stop_timing (v0)

Branch `test/test-suite-stop`, cut from `test/test-suite` at 83bb512f. Baseline measured at e5bdc7c7.

## 1. What each timed row waits for, on the base

The four rows of `wiring_stop_execs_in_the_container_with_the_observed_id` took about 22 s each
(90.15 s in all, run in sequence). Temporary instrumentation of the ladder (reverted) gave, per row:

| Step | Wait |
|---|---|
| stop requested, driver's pre-stop exec runs (instant) | none |
| `hook pre_stop done` (the hook's `docker stop`, which the fake client ignores) | none |
| wait for the client to leave by itself after the stop request (`wait_leader(grace)`) | 10 s, the `OpenCodeDriver` grace |
| a second 10 s wait at the same call, the first being the exec's own bound | 10 s |
| `signal` step: TERM sent, leader gone within about 12 ms | none |
| `terminate_group`, `kill_group` "group already empty", `destroy_container` | none |

The 87 s hypothesis is confirmed for "two 10 s graces per row because the client ignores the
pre-stop", and refuted for "the client ignores TERM": the fake exits on TERM within about 12 ms.
The fake client is the `.release` branch of `crates/candler-core/tests/fixtures/docker/fake-docker`:

    trap 'exit 0' TERM; while [ ! -e "$gate" ]; do sleep 0.1 & wait $!; done

(it now gives up after 120 s, 1200 ticks, so a forgotten release cannot leave it running).
`QuietDriver.stop`'s 5 s grace is a fixed unit struct embedded in many tests and was left alone:
`stopped_run_has_its_agent_recorded_before_the_hook_sweeps` still spends two of those 5 s graces.

## 2. Slowest test per filter, baseline against after

| Filter | Baseline | After |
|---|---|---|
| core filter (wiring, container_record, supervise, engine, job_runtime), 53 tests | 90.15 s (`wiring_stop_execs…`); whole run 98 s | 14.2 s (`stopped_run_has_its_agent_recorded…`; the wiring rows 7.6-7.9 s in parallel) |
| `guard_ingest` (19 tests) | not measured, the two kill guards grew a fixture up to 3 times | 1.76 s |
| `test_guard_isolation.py` | not measured; held a fixed 0.5 s sleep | 0.9 s (2 tests) |

Wall time of the whole core filter after: 14.2 s.

## 3. Bites, each seen red

| Guard | Mutation | Failing assertion |
|---|---|---|
| the four `wiring_stop_*` rows | the exec's last argument replaced by `ses_other` | `guard_wiring.rs:222` "the observed id is the last argument", left `Some("ses_other")`, right `Some("ses_e32c…")` (three rows; the no-id row is not red here, it has no exec) |
| `wiring_stop_skips_the_exec_when_no_session_id_was_observed` | resolve skipped: the exec runs with the placeholder | `guard_wiring.rs:218` the steps `["exec done", "hook pre_stop done"]` against the literal list |
| `wiring_stop_reports_a_failed_exec_and_goes_on` | `Err` reported as `exec done` | `guard_wiring.rs:233` |
| `wiring_stop_execs_with_the_root_session_when_a_child_was_seen` | `first()` to `last()` in the observed root session | `guard_wiring.rs:222`, left `Some("ses_childchild…")` |
| `stop_that_races_the_clients_own_exit_is_still_a_stop` | only `Ended::Stopped` counts as a stop | `guard_container_record.rs:860` "BudgetStop: the reason", left `Some(Infrastructure)`, right `Some(BudgetStop)` |
| `stopped_run_has_its_agent_recorded…`, `job_close_destroys…` | the record write removed | "the record did not appear while the run was live" (about 70 s, the hang limit) |
| `the_deadline_counts_from_the_spawn` | the sleeper counts 1 s from `wait` | `guard_supervise.rs:1282` "the deadline was counted from wait", left `Exited`, right `Deadline` |
| `a_grandchild_holding_the_pipe_does_not_hold_wait` | the pump join without the cut-off | `guard_supervise.rs:453` "wait returned only once the grandchild had ended" (30 s) |
| `a_sweeper_that_overruns…` | the sweep not bounded by the grace | left `"swept 0 process(es)"`, right `"sweeper timed out; what it found is unknown"` (60 s) |
| `e2_one_evaluator_slot…` (two slots) | the pool's permits capped at 1 | `guard_engine.rs:819` "two evaluator processes ran: [(47907, start), (49466, start), (49466, end)]" (62 s) |
| `e2_one_evaluator_slot…` (one slot) | the one-slot pool admits two (`count + 1` permits and slot files in `Slots::open`) | `guard_engine.rs:825` "1 slot(s): the requests ran together: [(86892, start), (86893, start), (86892, end), (86893, end)]" (2 s) |
| `test_an_outcome_written_before_the_reap_is_not_lost` | `_drain` dropped | `Faulted(reason='item process exited without an outcome')` |

Not seen red: the `guard_job_runtime` tree guard is `cfg(target_os = "linux")` and does not run on
this Mac; it compiles under `--target x86_64-unknown-linux-gnu`. Its removed control (a 200 ms
`!poll` that the detached process was still there) is covered by the later assertion that the
sweep names `detached`.

## 4. Deviations and findings

- Gate 4, `the_deadline_counts_from_the_spawn`: "the child died with nobody waiting, then `wait`
  returns `Deadline`" cannot be built. Nothing ends a child that nobody waits for (the deadline is
  a `sleep_until` inside `Child::wait`), and a child that exits first reads `Exited` (the select is
  biased to the exit). The guard takes its clock right after `spawn` returns (the product takes
  its deadline inside it), calls `wait` once that clock is past the deadline, and has the child
  leave when the test writes its gate after `wait` has had its first poll (`yield_now` inside
  `join!`, `Child::wait` has no await before its select). Counted from the spawn the exit says
  `Deadline`, counted from `wait` it says `Exited`. The yield is deterministic here, so no
  window is kept and no clock orders the two.
- Gate 5, one slot (changed after review): the evaluator pauses `hold_s` (1 s, its own stub
  dwell, never asserted) after its start, so a second request the pool admits starts inside the
  pause. It is seen red with the one-slot pool admitting two. The dwell only sets how likely the
  overlap is seen; it cannot make the guard red by itself. The holder-file check (`most >= 1`) now
  samples a slot held for the pause, and also covers a request that takes no slot. The
  `interval` kind stays for `guard_cli_evaluate`'s Ctrl-C guard.
- The hang limit is one `candler_testkit::HANG` (60 s) beside `until`; the three-fold "poll the
  record, else cancel and panic" of `guard_container_record` is one helper, `await_record`.
- Child-session row of the wiring stop: kept as a row, because it is the only place where the real
  driver stop script and the real live reader meet.
- Left for the next campaign: `Rig::new(delay_s)` (`b34` in `guard_job_orchestrate`, `guard_image`)
  and `QuietDriver`'s fixed 5 s grace.
