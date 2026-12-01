# Review: job refusal record (v0)

Reviewed `fix/job-refusal-record` (`git diff fix/m6-gaps...fix/job-refusal-record`, 15 files, +311/-195). One cold pass; no code changed.

## Validity

| Question | Answer and evidence |
|---|---|
| `refusal.json` written before `job.ended` on every refusal path of `run_job` | Yes. Every path in `orchestrate/mod.rs` (lines 119, 143, 174, 178, 183, 187, 191) returns `refused(what, &error)` (line 54), which builds `refusal: Some(record_of(error))`. `session::run` (`session.rs:458-462`) passes it to `end_job`, which writes the file then emits `job.ended` (`runtime/refusal.rs:64-73`). Their error types are catalogued (`jobs/refusal.rs`), so none falls back to `candler.internal` by accident. Only the three classes are guarded; the other four paths (plan, cells, gate_controls, session open) carry no guard. |
| Absent after a success and a kill | Success: `run_job` ends with `refusal: None` (mod.rs:206) and `end_job` writes nothing without a record; G6's valid-payload rows assert it on Docker per the builder (not rerun). Kill: `session.rs:458` passes the outcome's record even when `told_to_die`. A job refused and SIGTERMed in the same window would end `killed` with a `refusal.json`: unguarded corner, harmless (see F3). A kill of a running job has `refusal: None`. |
| Each code keeps side and pointer | Rerun `cargo nextest run -p candler-core --test it -E 'test(/guard_config_check/) \| test(/guard_server_check/)'`: 12/12 pass. They assert code, side and pointer: harness `/fixed` + `experiment`; config check `jobs.config_check_failed`, `environment`, no path (5 rows); server `jobs.server_exited_at_start`, `experiment`, none. |
| Bite: `refused` handed a string error | Reran by replacing `record_of(error)` with `record_of(&io::Error::other(error.to_string()))`: 4 of 4 red, `left: "candler.internal"` against each of the three codes. Reverted. |
| Bite: drop the record in `session::run` | Reran by passing `None` to `end_job`: all 4 unit guards stay green (`4 passed`). Only G6, ignored and Docker-only, catches it (F1). Reverted. |
| Workspace | `cargo nextest run --workspace`: first run failed `guard_protocol_client::a_deadline_beats_an_answer_that_is_already_waiting` (timing, code untouched by the diff); alone it passes. `cargo nextest run --workspace --no-fail-fast` then passed 772/772 (7 slow, 35 skipped, 213 s; `guard_wiring::wiring_stop_execs_in_the_container_with_the_observed_id` took 92 s while another leaf's build and tests shared the machine). The first-run failure is the O10/O15 timing family, not a finding. |

## Develop

- Scope held: no `JobEnd`/`job.ended` field change, no `schemas@` file in the diff, no CLI print change (the only `crates/candler/src` edit is an import path, `commands/evaluate.rs:24-27`). `supervisor.log` line kept (`refused` still `eprintln!`s).
- Spend: $2.19 over 69 API calls against the $3 estimate and $6 cap (the given figure, not remeasured).
- Deviations from the leaf, disclosed by the builder: not one parameterized guard but one test per class (config check keeps its five-row loop), the server row in `guard_server_check.rs`, and the server row asserts `jobs.server_exited_at_start`. I agree: a `server_check_failed` row passes through the same `refused`/`record_of` path and would catch nothing new. The README gate is already reworded.

## Leave

- One builder and one `end_job`: `record_of`, `write_refusal`, `REFUSAL_FILE`, `end_job` live in `runtime/refusal.rs`; `session::run` (session.rs:462) and evaluate `run` (evaluate.rs:196) both call `end_job`; `evaluate.rs` has no builder. The other `record_of` (`crates/candler/src/commands/refusal.rs:430`) builds from a `CliError`, a different input, not a duplicate.
- State stored twice: no. The record is a file only; `job.ended` gains no field. Two call sites write the file in evaluate (`serve` at evaluate.rs:290 and `run` via `end_job`) but they are exclusive: `serve` returns `Ok(Failed)`, so `run`'s refusal is `None`. Pre-existing shape.
- `refusal_of`/child process gone: the test helper and both `CANDLER_*_CHILD` env vars print nothing. `git grep 'fn refusal_of'` still hits `commands/refusal.rs:416` (unrelated; the leaf gate's grep text over-matches, as the builder observed). Test count: 12 in the two files before and after; none added or removed.
- Each remaining test catches a distinct bug: harness finding vs finding-on-stderr (verdict source) vs five did-not-run rows vs server exit. Yes; the first two overlap only in the code assertion, with different bites.
- Docs once, at source: `architecture.md:400-403` only. Guard doc comments updated in place.

## Consume

- A reader gets the code of any run-job refusal from `jobs/<id>/refusal.json` without parsing a log; `commands/evaluate.rs:105` already reads it. M7's `jobs`/`show` can read the same file.
- Success path I/O: none added (one `Option` match in `session.rs:458`).

## Findings

| # | Finding | Cost | Smallest fix | Severity |
|---|---|---|---|---|
| F1 | Dropping the record in `session::run` is caught only by G6 (ignored, Docker). The workspace gate stays green under that bite. | A regression in the one shared write path reaches M7 unseen until `container-e2e`. | One non-Docker test in `support/job_runtime.rs` running `session::run` with a body returning `refusal: Some(..)` and reading `refusal.json` plus event order. | Low, non-blocking (CI container-e2e lists G6) |
| F2 | `session::run` writes no record when `result` is `Err` (setup failure, `session.rs:458-461`), yet `architecture.md:400` says every job kind leaves `refusal.json` "when an error ended it". Evaluate does write one there. | M7 `show` finds no code for such a job; the sentence overstates. | Either call `record_of` on the `Err` arm (as evaluate does) or narrow the sentence to a refusal the body returns. | Low-medium, non-blocking; builder already lists it |
| F3 | A refused job that is killed concurrently ends `killed` yet leaves a record. | None practical. | None. | Info |
| F4 | Leaf gate text greps `fn refusal_of` over `crates`, matching an unrelated fn. | A false red gate for the close-out. | Reword the gate to name the test helper. | Info |

## Blocking findings

None.
