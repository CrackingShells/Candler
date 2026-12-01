# Job refusal record: leaf report (v0)

Date: 2026-12-01. Branch `fix/job-refusal-record`, cut from `fix/m6-gaps`. Closes O11 of [observation round 06](../../agent_config/06-observation_level3_out_of_scope_v0.md).

## What was done

| Step | Commit | Evidence |
|---|---|---|
| 1 | `1e95fd9a test(cli): read a job-start refusal from the job's refusal record` | G6 red on the base (below) |
| 2 | `6d6d1612 refactor(jobs): share the refusal record between job kinds` | whole workspace 772/772; `guard_cli_evaluate::r2_a_refusal_raised_in_the_job_keeps_its_code_through_the_verb` green unchanged |
| 3 | `68720657 fix(jobs)!: keep a run job's refusal in its refusal record` | whole workspace 772/772; G6 green with `--run-ignored only` |
| 4 | `072611a0 docs(jobs): say every job kind leaves its refusal record` | `__design__/architecture.md` near line 400 |
| 5 | this report | bites below; gate below |

`jobs/runtime/refusal.rs` holds `REFUSAL_FILE`, `record_of`, `write_refusal` and `end_job`; `session::run` and evaluate's `run` both end through `end_job`. `JobOutcome` gains `refusal: Option<RefusalRecord>`; `refused` takes the typed error. The `supervisor.log` line stays.

## Guards, seen red and green

| Guard | Red | Green |
|---|---|---|
| G6 `guard_harness_check_refuses` (reads `jobs/<id>/refusal.json`: schema `refusal/1`, code `experiment.harness_rejected_input`, side `experiment`, pointer `/fixed/hooks`, quoted harness output) | On the base: `claude-code: invalid payload: refusal record None, sealed 0` and `opencode: invalid payload: refusal record None, sealed 0` (each followed by the `supervisor.log` line). Under the bite "no record passed to `end_job` in `session::run`": the same two messages. | Step 3 tip, 41 s, and again at the gate |
| `harness_finding_refuses_the_job_before_any_run` | Bite "`refused` gets a string error": `assertion left == right failed; left: "candler.internal"; right: "experiment.harness_rejected_input"` | green |
| `finding_on_stderr_with_a_failing_exit_refuses_as_a_finding` | same bite: `a finding is no failed check; left: "candler.internal"; right: "experiment.harness_rejected_input"` | green |
| `a_check_that_did_not_run_or_printed_nothing_is_refused` (5 rows) | same bite, first row: `empty: the harness check could not run: the check printed nothing; left: "candler.internal"; right: "jobs.config_check_failed"` | green |
| `guard_server_check::server_that_exits_refuses_the_job_with_its_stderr` | same bite: `left: "candler.internal"; right: "jobs.server_exited_at_start"` | green |

Four of the eight selected tests went red under the string-error bite and the other four (the remaining tests of those files) stayed green, as they do not read a refusal.

## Checks on files left behind

- A successful run job leaves no `refusal.json`: G6's valid-payload rows assert it on the real Docker run (`record.is_some()` fails the row) and pass.
- A killed job leaves none: a `confirm_` assertion added to `guard_cli_kill_live::kill_live::b41_kill_all_reaps_running_supervisors` (after the `JobEnd::Killed` check) passed, then was deleted. `git grep -n confirm_ -- crates python` prints nothing.

## Gate

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass. `cargo nextest run --workspace`: the final run passed 772/772 (6 slow, 35 skipped); the runs after steps 2 and 3 passed 772/772 too, once after one flake. G6 alone passes.

Timing flake (the O10/O15 family): in one full run `guard_supervise::a_pre_stop_command_leaves_nothing_in_its_group` failed once with `the command wrote a pid: ... No such file or directory`. Rerun alone it passed (0.9 s), and the full rerun with `--no-fail-fast` passed 772/772.

## Deviations from the leaf file

- The campaign gate names `jobs.server_check_failed` for the server row. The existing test reaches the path where a declared server exits at start, whose code is `jobs.server_exited_at_start` (side `experiment`, no pointer); the row asserts that code. A row for `jobs.server_check_failed` would go through the same `ServerCheckError`, `refused` and `record_of` path and differ only in a code that comes from the error type, so it would catch no bug the existing row misses. The lead agreed and rewords the gate.
- The job-start refusal guard is not one parameterized test in `guard_config_check.rs`: the harness-finding, check-did-not-run (five rows) and server-exit tests are one test per refusal class, each reading `JobOutcome.refusal`, and the server test stays in `guard_server_check.rs` (its setup declares MCP servers; the lead approved the file). `CANDLER_CONFIG_CHECK_CHILD`, `CANDLER_SERVER_CHECK_CHILD` and `refusal_of` in the tests are gone.
- Files edited outside the leaf's list, all forced: `crates/candler/src/commands/evaluate.rs` (import of `REFUSAL_FILE` moves to `jobs::runtime::refusal`), `refusal: None` in `crates/candler-core/tests/it/support/job_runtime.rs`, `.../support/supervision_gates.rs` and `crates/candler/tests/it/guard_cli_kill_live.rs`, and `crates/candler-core/tests/it/guard_server_check.rs`.

## Docker

G6 reused the cached images (none created today) and removes its own containers and networks (its leftover check passed). I built no image, container or network, so nothing was removed. Docker was not stopped and nothing was pruned.

## Observations

- `git grep -nE 'fn refusal_of' -- crates` still prints `crates/candler/src/commands/refusal.rs:416`, an unrelated `refusal_of(&CliError)`. The campaign gate's grep would list it; the gate text should name the test helper only.
- Review finding F2 (fixed): `session::run` wrote no record when the setup failed (the `Err` arm); it now builds one with `record_of` and ends through `end_job`, as evaluate does. No existing test or support reaches that arm and a new fake was ruled out, so the arm is covered by the shared `end_job` path only.
- Review F1 (not fixed): dropping the record from `session::run` is caught only by G6. G6 runs in the CI container-e2e on every pull request that touches `crates/`; a non-Docker copy would catch the same bug a second time, only sooner.
- Review F3 (not fixed): a refused job that is then killed ends `killed` and keeps its record. That is accurate history, not a defect.
- Review F4 (not fixed): the leaf's `git grep` for `fn refusal_of` also matches the unrelated `refusal_of(&CliError)` in `crates/candler/src/commands/refusal.rs`.
