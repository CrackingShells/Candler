# Job launch

**Goal**: A library caller starts a job from an experiment file and gets `job-started/1`, through the one launch path `evaluate` also uses
**Estimate**: Sonnet, $6 with its review, cap $12. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [x] `../experiment_request.md` and `../../../operation_contract.md` are `done`
- [x] `resolve_operation.md` is `done`
- [x] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` `run` prints `job-started/1`; on the base it prints a bare id. `--format text` prints the bare id
- ✅ `[run]` `guard_cli_run` and `guard_cli_e2e` (with `--run-ignored all`, Docker up) pass, only the parse of the id edited, there and in the suites `observe`, `surface` and `evaluate`; the report lists them as passed, not skipped
- ✅ `[run]` `run` hands its supervisor the allowlist and `evaluate` the whole environment, as `guard_cli_evaluate`'s `e5_` guards hold
- ✅ `[static]` One function starts a supervisor
- ✅ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ✅ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ✅ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ✅ `[static]` It sits in its fixed home: the launch beside `detach` in `jobs::runtime`, with the environment policy as an argument; the harness of a job in `controls.rs`, on `JobSpec`'s first resolution; the job plan in `experiment` or `runner`. `ops/` holds no logic, and no general-purpose module appears
- ✅ `[static]` The next agent can build on it: `evaluate_operation` starts its job through this launch; what they need is there, and the report names what to call
**References**: [Campaign](../../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Job](../../../../../__design__/architecture.md) — `job.json` and `spec.json`; [Architecture §Process supervision](../../../../../__design__/architecture.md) — detaching and identity

## Step 1: Move the body of the hidden verb
**Goal**: The core runs a supervised job from a `Context`.
**Implementation Logic**:
`orchestrate_here`, `run_job`, `control_contexts` and the upstream CA lookup move. `harness_of` and the walk in `controls.rs` become one function that returns the harness value. The job body takes its driver from the `Runtime`, so no public signature changes. The hidden arguments and `build_infra.rs` stay.
**Deliverables**: `crates/candler-core/src/ops/supervise.rs` (`supervise`), `crates/candler-core/src/jobs/orchestrate/controls.rs`
**Consistency Checks**: `! git grep -nE 'fn (harness_of|orchestrate_here|control_contexts|run_job)' -- crates/candler/src` (expected: PASS)
**Commit**: `refactor(jobs): run a supervised job from the core`

## Step 2: One launch path
**Goal**: `run` and `evaluate` start their supervisor through one function.
**Implementation Logic**:
Mint the id, write `JobRecord`, create the directory, detach. The two `supervisor_env` become the two values of the policy argument.
**Deliverables**: `crates/candler-core/src/jobs/runtime/launch.rs` (the launch and its policy)
**Consistency Checks**: `! git grep -nE 'fn supervisor_env|mint_job_id' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/e5_|b35_/)'` (expected: PASS)
**Commit**: `refactor(jobs): start every supervisor through one launch`

## Step 3: Move run
**Goal**: Sidecar, plan and start are in the core.
**Implementation Logic**:
`ensure_sidecar`, `with_declared_inputs`, `plan_job` and `start` move. Refusals come in today's order: `r3_factor_refusal_precedes_docker` holds one such order.
**Deliverables**: `crates/candler-core/src/ops/run.rs` (`run`)
**Consistency Checks**: `! git grep -nE 'fn (ensure_sidecar|with_declared_inputs|plan_job)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_cli_(run|refusal)::/)'` (expected: PASS)
**Commit**: `refactor(experiment): start an experiment in the core`

## Step 4: Print the record
**Goal**: A script reads the id from a field.
**Implementation Logic**:
The verb prints `job-started/1`; the installed smoke test reads `.job` in the same commit. The body states the migration: `.job`, or `--format text`.
**Deliverables**: `crates/candler/src/commands/run.rs`, `scripts/smoke_installed.py` (`run_job`), `crates/candler/tests/it/guard_op_parity.rs` (`run_prints_the_record_of_the_operation`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::run/)'` (expected: PASS)
**Commit**: `feat(cli)!: print job-started/1 from run`
