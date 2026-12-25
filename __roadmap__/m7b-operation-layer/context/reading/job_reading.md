# Job reading

**Goal**: A library caller lists the jobs of a store, follows one and waits for its end through the same code the verbs use
**Estimate**: Sonnet, $4 with its review, cap $8. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [ ] `../caller_context.md` and `../../pinned_behaviours.md` are `done`
- [ ] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` `guard_cli_observe` and `guard_cli_evaluate` pass with their files unedited, the pinned guards included
- ⬜ `[run]` `ps`: the operation returns the record and the failure where the verb prints and exits 2
- ⬜ `[static]` One fold over the event log, one job listing, one wording of a job's state, one follow-and-recover loop
- ⬜ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ⬜ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ⬜ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ⬜ `[static]` It sits in its fixed home: the fold beside `JobEvents`; the listing on the store layout, built on `visible_names` as `Store::runs` is; the state wording and the wait in `jobs`. `ops/` holds no logic, and no general-purpose module appears
- ⬜ `[static]` The next agent can build on it: `job_stopping` uses the listing and the wording; `evaluate_operation` uses `wait`; what they need is there, and the report names what to call
**References**: [Campaign](../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Job](../../../../__design__/architecture.md) — `job.json`, the event log and its ends; [Architecture §CLI surface over the jobs](../../../../__design__/architecture.md) — what `ps` and `watch` print

## Step 1: One fold over the event log
**Goal**: Started and ended runs are counted in one place.
**Implementation Logic**:
`Progress` of `watch.rs` becomes the incremental fold; `ps`, `watch`, `evaluate` and `jobs/lost.rs` use it. A follower still reads only the new part of the log.
**Deliverables**: `crates/candler-core/src/jobs/events.rs` (`Progress`)
**Consistency Checks**: `! git grep -nE 'struct Progress|fn progress_of' -- crates/candler/src` (expected: PASS)
**Commit**: `refactor(jobs): count the runs of a job in one fold`

## Step 2: Move the job list
**Goal**: `ps` prints the record the core built.
**Implementation Logic**:
One listing serves `ps`, `kill` and `reap_lost_jobs`; each keeps its own treatment of a name that is no job id. Row building, recovery wording and state wording move. `list_jobs` returns `Outcome<JobList>`.
**Deliverables**: `crates/candler-core/src/store/layout.rs` or `crates/candler-core/src/store/mod.rs` (the listing), `crates/candler-core/src/ops/list_jobs.rs`, `crates/candler/tests/it/guard_op_parity.rs`
**Consistency Checks**: `! git grep -nE 'fn (row_of|describe_recovery|end_text)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::ps/)'` (expected: PASS)
**Commit**: `refactor(jobs): list the jobs of a store in the core`

## Step 3: Move following and waiting
**Goal**: One loop follows a job and recovers it when it is lost.
**Implementation Logic**:
`events` yields envelopes, followed or not; `wait` returns how the job ended and whether it was recovered; both are uses of one loop in `jobs`. Printing and the closed pipe stay in the binary.
**Deliverables**: `crates/candler-core/src/jobs` (the loop), `crates/candler-core/src/ops/events.rs` (`events`), `crates/candler-core/src/ops/wait.rs` (`wait`)
**Consistency Checks**: `! git grep -nE 'fn (print_from|follow)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_cli_(observe|evaluate)::/)'` (expected: PASS)
**Commit**: `refactor(jobs): follow and await a job in the core`
