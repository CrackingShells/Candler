# Evaluate operation

**Goal**: A library caller prepares, starts and reads an evaluation in three calls, and `evaluate` prints `evaluate-report/1`
**Estimate**: Sonnet, $6 with its review, cap $12. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [ ] `../job_launch.md` and `../job_stopping.md` are `done`
- [ ] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` `evaluate` prints `evaluate-report/1`; on the base the report has no tag and no job id. A report with failed requests still prints, then exits 2
- ⬜ `[run]` Ctrl-C before the job exists leaves no job; after it, the job ends killed
- ⬜ `[run]` `guard_cli_evaluate` and `guard_run_evaluate` pass (ignored guards run, Docker up), only the assertions on the untagged report edited
- ⬜ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ⬜ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ⬜ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ⬜ `[static]` It sits in its fixed home: `ops/evaluate.rs` strings the calls together; launch, stop and wait are the ones that exist; the log tail beside the job directory. `ops/` holds no logic, and no general-purpose module appears
- ⬜ `[static]` The next agent can build on it: M7d's server calls the three operations; `api_boundary` finds no job logic left in the binary; what they need is there, and the report names what to call
**References**: [Campaign](../../../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Live: run, then evaluate](../../../../../../__design__/architecture.md) — the flow; [Architecture §CLI surface over the jobs](../../../../../../__design__/architecture.md) — the id on stderr and Ctrl-C

## Step 1: Move prepare and start
**Goal**: Every refusal and environment build comes before any job exists.
**Implementation Logic**:
`runs_of_job` and the preparation move into `prepare`; `start` uses the one launch. The binary installs its Ctrl-C handler between the two.
The binary waits with `ops::wait` raced against Ctrl-C and stops the job with `ops::kill`: `jobs::follow::wait`, `launch` and `stop_job` lose their last caller outside the core. A wait dropped by Ctrl-C forgets how many processes a recovery stopped; the next wait recovers again, so only that number can be missing from the text of a lost job.
**Deliverables**: `crates/candler-core/src/ops/evaluate.rs` (`prepare`, `start`)
**Consistency Checks**: `! git grep -nE 'fn runs_of_job' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/e1_ctrl_c|e4_|e5_/)'` (expected: PASS)
**Commit**: `refactor(evaluation): prepare and start an evaluation in the core`

## Step 2: Move the report
**Goal**: The report, or the failed job's refusal and log tail, come from the core.
**Implementation Logic**:
`job_failure`, `log_tail`, `log_lines` and the reading of the report move; the core's `FailedRequest` gives way to the record's `EvaluateFailure`; what `wait` and the collection of supervisors already do is deleted here.
**Deliverables**: `crates/candler-core/src/ops/evaluate.rs` (`report`)
**Consistency Checks**: `! git grep -nE 'fn (job_failure|log_tail|log_lines|reap_supervisor)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_cli_evaluate::/)'` (expected: PASS)
**Commit**: `refactor(evaluation): read an evaluation's report in the core`

## Step 3: Print the record
**Goal**: The report names its job.
**Implementation Logic**:
The verb prints `evaluate-report/1`. The body states the migration: the same fields plus `schema` and `job`, or `--format text`.
**Deliverables**: `crates/candler/src/commands/evaluate.rs`, `crates/candler/tests/it/guard_op_parity.rs` (`evaluate_prints_the_record_of_the_operation`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::evaluate/)'` (expected: PASS)
**Commit**: `feat(cli)!: print evaluate-report/1 from evaluate`
