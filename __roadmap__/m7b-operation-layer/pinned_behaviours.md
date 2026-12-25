# Pinned behaviours

**Goal**: Nine behaviours of the job, evaluate and transcript verbs that no test holds today are held before their code moves
**Estimate**: Sonnet, $4 with its review, cap $8. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` Each new guard passes on the base and goes red under its own `Bite:`; the report quotes each red. The tests pass on the base by design, so the bite is the proof that they can fail
- ⬜ `[run]` A behaviour an existing test already holds is dropped, and the report names that test
- ⬜ `[static]` No file under `crates/*/src/` changes
- ⬜ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ⬜ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ⬜ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ⬜ `[static]` It sits in its fixed home: tests go in the suite that owns the verb; a helper two suites need goes in `crates/candler/tests/it/support/`, after a search of the three test crates. `ops/` holds no logic, and no general-purpose module appears
- ⬜ `[static]` The next agent can build on it: `job_reading`, `job_stopping`, `evaluate_operation` and `caller_context` move this code with these tests unedited; what they need is there, and the report names what to call
**References**: [Campaign](README.md) — the homes table, the text every implementer is told, the common step contract; [AGENTS §Tests](../../AGENTS.md) — the `Guards:`, `Oracle:`, `Bite:` lines and the no-sleep rule; [Architecture §CLI surface over the jobs](../../__design__/architecture.md) — what each verb prints

## Step 1: Hold partial results
**Goal**: A caller gets every row and exit 2 when one job of several fails.
**Implementation Logic**:
`ps` over a store with a readable and an unreadable job prints both rows, then exits 2. `kill` on two jobs, one of which it cannot stop, reports both, then exits 2. Build the stores with Candler's own producers.
**Deliverables**: `crates/candler/tests/it/guard_cli_observe.rs` (`o3_ps_prints_every_row_then_exits_two`), `crates/candler/tests/it/guard_cli_kill.rs` (`kill_reports_every_job_then_exits_two`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/every_row_then_exits_two|every_job_then_exits_two/)'` (expected: PASS)
**Commit**: `test(jobs): hold the rows ps and kill print beside a failure`

## Step 2: Hold following a job
**Goal**: What `watch` does at the three ends of a log is held.
**Implementation Logic**:
`watch` recovers a lost job and says so; it reports a corrupt log line; it ends quietly, with no error, when its output closes. Synchronise on events, never on time.
**Deliverables**: `crates/candler/tests/it/guard_cli_observe.rs` (`o3_watch_recovers_a_lost_job`, `o3_watch_reports_a_corrupt_log_line`, `o3_watch_ends_quietly_when_its_output_closes`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/o3_watch_(recovers|reports|ends)/)'` (expected: PASS)
**Commit**: `test(jobs): hold how watch follows a job to its end`

## Step 3: Hold kill at a terminal
**Goal**: The confirmation is held through a pseudo-terminal.
**Implementation Logic**:
One guard drives the prompt, a `n` (nothing is stopped) and a `y` (the job is stopped) with a pseudo-terminal on stdin. Assert the prompt's text and not the stream it is on, since `job_stopping` moves it to stderr. Prefer what the workspace already depends on over a new crate.
**Deliverables**: `crates/candler/tests/it/guard_cli_kill.rs` (`kill_at_a_terminal_asks_and_obeys`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(kill_at_a_terminal_asks_and_obeys)'` (expected: PASS)
**Commit**: `test(cli): hold the confirmation of kill at a terminal`

## Step 4: Hold evaluate's edges
**Goal**: A partial report and an early Ctrl-C are held.
**Implementation Logic**:
A report with failed requests prints, then the verb exits 2. Ctrl-C before the job exists ends the command and leaves no job directory; hold the verb before the job with a release the test writes.
**Deliverables**: `crates/candler/tests/it/guard_cli_evaluate.rs` (`e1_a_report_with_failed_requests_prints_then_exits_two`, `e1_ctrl_c_before_the_job_leaves_no_job`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/e1_(a_report_with_failed|ctrl_c_before)/)'` (expected: PASS)
**Commit**: `test(evaluation): hold a partial report and an early interrupt`

## Step 5: Hold the transcript
**Goal**: `inspect --transcript` is held in both formats.
**Implementation Logic**:
The raw lines in the default format and in `--format text`, over a run sealed by Candler's own producer.
**Deliverables**: `crates/candler/tests/it/guard_inspect.rs` (`i3_a_transcript_prints_in_both_formats`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(i3_a_transcript_prints_in_both_formats)'` (expected: PASS)
**Commit**: `test(cli): hold the transcript inspect prints`
