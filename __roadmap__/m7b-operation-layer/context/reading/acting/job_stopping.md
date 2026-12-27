# Job stopping

**Goal**: A process that starts jobs and stops them gets `kill-report/1` as soon as the supervisor exits, and keeps no zombie
**Estimate**: Sonnet, $5 with its review, cap $10. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [x] `../job_reading.md`, `../../../pinned_behaviours.md` and `../../../operation_contract.md` are `done`
- [x] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` A long-lived process starts a job and stops it: the stop returns on the supervisor's exit and leaves no zombie. On the base it returns when the grace period ends. Asserted on events, never on elapsed time
- ✅ `[run]` Only the process recorded in `job.json` is ever collected: another child of the caller stays
- ✅ `[run]` `kill` at a terminal: stdout holds only `kill-report/1`; on the base the prompt is there too
- ✅ `[run]` `guard_cli_kill` and `guard_cli_kill_live` pass (ignored guards run, Docker up), only the assertions on `kill`'s text edited
- ✅ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ✅ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ✅ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ✅ `[static]` It sits in its fixed home: `stop_job` and its per-job outcome in `jobs`; the collection is `reap_one`, behind the identity check `kill` builds from `job.json`. `ops/` holds no logic, and no general-purpose module appears
- ✅ `[static]` The next agent can build on it: `evaluate_operation` stops its job through `stop_job` and collects its supervisor the same way; what they need is there, and the report names what to call
**References**: [Campaign](../../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Process supervision](../../../../../__design__/architecture.md) — pid and start time as identity; [Architecture §CLI surface over the jobs](../../../../../__design__/architecture.md) — the confirmation

## Step 1: Move targets and stop
**Goal**: Listing and stopping are two calls.
**Implementation Logic**:
`targets` becomes `kill_targets`, on the one job listing; `stop_job`, `supervisor_record`, `NotStopped` and `KillFailed` move. The binary confirms between the two.
**Deliverables**: `crates/candler-core/src/ops/kill.rs` (`kill_targets`, `kill`), `crates/candler-core/src/jobs` (`stop_job`)
**Consistency Checks**: `! git grep -nE 'fn (stop_job|supervisor_record)|struct NotStopped' -- crates/candler/src` (expected: PASS)
**Commit**: `refactor(jobs): stop jobs from the core`

## Step 2: Collect ended supervisors
**Goal**: A caller that is the supervisor's parent is not left with a zombie.
**Implementation Logic**:
`kill`, `list_jobs` and `wait` collect the supervisor with `reap_one` after checking the recorded pid and start time. The guard re-executes itself as the long-lived caller.
**Deliverables**: `crates/candler-core/src/jobs` (the check and the collection), `crates/candler/tests/it/guard_op_supervisor.rs` (`a_caller_that_starts_and_stops_a_job_keeps_no_zombie`, `another_child_is_never_collected`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_supervisor::/)'` (expected: PASS)
**Commit**: `fix(jobs): collect the supervisor a long-lived caller started`

## Step 3: Print the record
**Goal**: The document on stdout is the record alone.
**Implementation Logic**:
The verb prints `kill-report/1`; the prompt goes to stderr. The body states the migration: the record's rows, or `--format text`.
**Deliverables**: `crates/candler/src/commands/kill.rs`, `crates/candler/tests/it/guard_op_parity.rs` (`kill_prints_the_record_of_the_operation`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::kill/)'` (expected: PASS)
**Commit**: `feat(cli)!: print kill-report/1 from kill`
