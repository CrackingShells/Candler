# Job refusal record

**Goal**: A job of any kind that ends on a refusal leaves `jobs/<id>/refusal.json`, the `refusal/1` record of its typed error, written before `job.ended` by one function both runtimes call, so a job-start refusal's code is read from the job's state and not from `supervisor.log` (O11)
**Estimate**: Sonnet, $3, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor fix/m6-gaps HEAD` succeeds
- [ ] `[cmd]` `docker info` succeeds (G6 runs on Docker)
**Success Gates**:
- ⬜ G6 `guard_harness_check_refuses` reads `jobs/<id>/refusal.json` and asserts its code `experiment.harness_rejected_input`, its side and its pointer; on the base it is red because the file is absent, and the leaf report records the message; on the tip it passes with `--run-ignored only`
- ⬜ The job-start refusal guards read the record the job body returns, one test per refusal class: in `guard_config_check.rs`, a parameterized guard over `experiment.harness_rejected_input` (its message quotes `REJECT: unknown key hooks.Foo`) and `jobs.config_check_failed`; in `guard_server_check.rs`, the server-exit test, which asserts `jobs.server_exited_at_start`; under the bite "`refused` is handed a string error" every row goes red
- ⬜ `git grep -nE 'CANDLER_CONFIG_CHECK_CHILD|fn refusal_of' -- crates` prints nothing: the child-process helper that read stderr is gone
- ⬜ `crates/candler-core/src/jobs/runtime/refusal.rs` holds the one record builder (`record_of`), `write_refusal`, `REFUSAL_FILE` and `end_job`; `session::run` and evaluate's `run` both end through `end_job`; `evaluate.rs` defines no record builder of its own
- ⬜ `guard_cli_evaluate::r2_a_refusal_raised_in_the_job_keeps_its_code_through_the_verb` passes unchanged, so the order "record, then `job.ended`" holds through the shared path
- ⬜ The `JobOutcome` commit is `fix(jobs)!` with a `BREAKING CHANGE:` footer that gives the migration (`refusal: None`)
- ⬜ `__design__/architecture.md` says every job kind leaves `refusal.json` when an error ended it, in the one sentence that said it of evaluate jobs
- ⬜ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass
**References**: [R02 §O11](../../__reports__/agent_config/06-observation_level3_out_of_scope_v0.md) — the gap and its working theory, one refusal record for every job kind. Code:
- `crates/candler-core/src/jobs/orchestrate/mod.rs`: `refused` (prints the error and returns `failed()`, so the typed error is lost), `run_job` and its refusal paths (`experiment_of`, `plan_runs`, `cells_of`, `gate_controls`, `JobSession::open`, `check_servers`, `check_config`);
- `crates/candler-core/src/jobs/model.rs`: `JobOutcome { end, runs }`, `JobBody`;
- `crates/candler-core/src/jobs/runtime/session.rs`: `run` (emits `job.ended` and nothing else); `crates/candler-core/src/jobs/runtime/evaluate.rs`: `run`, `write_refusal`, `REFUSAL_FILE`;
- `crates/candler-core/src/refusal.rs` (`find`) and `crates/candler-core/src/jobs/refusal.rs` (the jobs codes);
- `crates/candler-core/tests/it/guard_config_check.rs`: `harness_finding_refuses_the_job_before_any_run`, `finding_on_stderr_with_a_failing_exit_refuses_as_a_finding`, `a_check_that_did_not_run_or_printed_nothing_is_refused`, `refusal_of`; `crates/candler/tests/it/guard_cli_e2e/agent_config_e2e.rs`: `guard_harness_check_refuses`; `crates/candler/tests/it/guard_cli_evaluate.rs`: `r2_a_refusal_raised_in_the_job_keeps_its_code_through_the_verb`;
- `__design__/architecture.md` near line 400.

Scope boundary: no new field on `job.ended` and no `schemas@` change; the CLI prints nothing new; the `supervisor.log` line stays for humans.

## Step 1: G6 on the base
**Goal**: G6 states what a consumer reads, and is seen red on the base.
**Implementation Logic**:
Change `guard_harness_check_refuses` to read `jobs/<id>/refusal.json` and assert its code, side and pointer (written by hand from the contract, not read from the code), instead of searching `supervisor.log` for `"rejects it: "`. Update its `Guards: / Oracle: / Bite:` doc comment. Run it with `--run-ignored only` on the base and record the failing message (the file is absent). The guard is ignored, so the workspace gate stays green between commits.
**Deliverables**: `crates/candler/tests/it/guard_cli_e2e/agent_config_e2e.rs` (`guard_harness_check_refuses`)
**Consistency Checks**: `cargo nextest run -p candler --test it -E 'test(/guard_harness_check_refuses$/)' --run-ignored only` on the base (expected: FAIL)
**Commit**: `test(cli): read a job-start refusal from the job's refusal record`

## Step 2: One refusal path for every job kind
**Goal**: The record builder and the "record, then `job.ended`" order have one home, and evaluate jobs behave as before.
**Implementation Logic**:
Move the record builder out of `evaluate.rs` into `crates/candler-core/src/jobs/runtime/refusal.rs` with `REFUSAL_FILE`: `record_of(&(dyn Error + 'static)) -> RefusalRecord` (code, side and path from `refusal::find`, the fallback `candler.internal`, the chain of causes, as now) and `write_refusal(dir, &RefusalRecord)` through `write_atomic`. Add `end_job(sink, dir, end, refusal)`, which writes the record when there is one and then emits `job.ended`. Evaluate's `run` calls it. No behaviour changes.
**Deliverables**: `crates/candler-core/src/jobs/runtime/refusal.rs` (`REFUSAL_FILE`, `record_of`, `write_refusal`, `end_job`); `crates/candler-core/src/jobs/runtime/evaluate.rs`; `crates/candler-core/src/jobs/runtime/mod.rs`
**Consistency Checks**: `cargo nextest run --workspace`, with `r2_a_refusal_raised_in_the_job_keeps_its_code_through_the_verb` green (expected: PASS)
**Commit**: `refactor(jobs): share the refusal record between job kinds`

## Step 3: Run jobs keep their refusal
**Goal**: A refusal in `run_job` reaches `refusal.json` with its code, and each refusal class is guarded.
**Implementation Logic**:
`JobOutcome` gains `refusal: Option<RefusalRecord>`. `refused` takes `&(dyn Error + 'static)`, builds the record with `record_of` and keeps its stderr line. Every refusal path of `run_job` passes its typed error. `session::run` ends through `end_job`, handing it the outcome's record. Fix every constructor of `JobOutcome` in the workspace with `refusal: None`.

Rewrite the job-start refusal tests of `guard_config_check.rs` as one parameterized guard over the three classes named in the success gates, each row reading `JobOutcome.refusal`; this retires `refusal_of` and its child process. The server row is the existing `guard_server_check.rs` test that reaches `check_servers`, reading `JobOutcome.refusal`; its child process retires too. It asserts `jobs.server_exited_at_start`, the code that path raises. G6 sees only the first class, so this guard exists for a wrong mapping of the other two (for example every refusal falling back to `candler.internal`).

The commit body names the rewritten guard and gives the `BREAKING CHANGE:` footer with the migration.
**Deliverables**: `crates/candler-core/src/jobs/model.rs` (`JobOutcome.refusal`); `crates/candler-core/src/jobs/orchestrate/mod.rs` (`refused`, `run_job`); `crates/candler-core/src/jobs/runtime/session.rs` (`run`); `crates/candler-core/tests/it/guard_config_check.rs` (the parameterized guard)
**Consistency Checks**: G6 with `--run-ignored only`, and `cargo nextest run --workspace` (expected: PASS)
**Commit**: `fix(jobs)!: keep a run job's refusal in its refusal record`

## Step 4: The design says every job kind
**Goal**: The architecture states the record for every job kind, once.
**Implementation Logic**:
Rewrite the sentence of `__design__/architecture.md` near line 400 ("A finished evaluate job leaves `report.json`, or, when an error ended it, `refusal.json` …") so that every job kind leaves `refusal.json` when an error ended it, written before `job.ended`, and an evaluate job also leaves `report.json` when it finished. Change no other page: `docs/contract/codes.toml` holds no reason text, and there is no jobs contract page.
**Deliverables**: `__design__/architecture.md`
**Consistency Checks**: `grep -n 'refusal.json' __design__/architecture.md` shows the sentence naming every job kind (expected: PASS)
**Commit**: `docs(jobs): say every job kind leaves its refusal record`

## Step 5: Bite and verify
**Goal**: Each guard goes red under its bite, and nothing is left behind.
**Implementation Logic**:
On a scratch branch, hand `refused` a string error (so every record falls back to `candler.internal`) and see each row of the parameterized guard go red; then drop the `end_job` call from `session::run` and see G6 go red. Record each message. Check that a successful job and a killed job leave no `refusal.json` (read from an existing guard's job directory, or a `confirm_` test deleted afterwards). Remove what Docker built by id. Delete every `confirm_` test. Write the leaf report.
**Deliverables**: `__reports__/m6_gaps/leaves/job_refusal_record_v0.md`
**Consistency Checks**: `git grep -n confirm_ -- crates python` prints nothing (expected: PASS)
**Commit**: `reports(jobs): close the job refusal record`
