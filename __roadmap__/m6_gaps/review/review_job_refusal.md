# Review: job refusal

**Goal**: An adversarial, read-only review of `fix/job-refusal-record` on validity and on develop, leave and consume, before it merges
**Estimate**: Sonnet, $0.8, cap $1.6. At the cap, stop and hand back what is answered, with the open questions listed. The reviewer builds in its own target dir, `/Users/hacker/Documents/tmp/claude-worktrees/Candler/m6-gaps-target/review_job_refusal`, and removes it when done.
**Pre-conditions**:
- [ ] `[nl]` `job_refusal_record` is `done` on `fix/job-refusal-record`, with its leaf report
**Success Gates**:
- ⬜ Validity: the report says, with a `file:line` or a command's output for each, whether `refusal.json` is written before `job.ended` on every refusal path of `run_job`; whether it is absent after a successful job and after a kill; whether each of the three codes keeps its side and pointer; and whether each changed guard goes red under the bite the leaf names (the reviewer reruns at least one bite)
- ⬜ Develop: whether the leaf stayed inside its scope boundary (no `job.ended` field, no `schemas@` change, nothing new printed by the CLI), and its spend against its $3 estimate, measured from its transcript
- ⬜ Leave: whether there is one record builder and one `end_job` that both runtimes call; whether any state is stored twice (the file and an event, or two writers of the file); whether `refusal_of` and its child process are gone and the test count held or fell; whether every remaining test catches a bug another test on the same behaviour misses; whether each doc change is made once, at its source
- ⬜ Consume: whether a reader (the CLI, later M7's `jobs` and `show`, an agent) gets the code of any job kind's refusal from one file without parsing a log; whether the success path pays any extra I/O
- ⬜ Each finding names its severity and the smallest fix, and the report says which findings block the merge
**References**: [the leaf](../job_refusal_record.md) — goal, scope boundary, guards and bites; [R02 §O11](../../../__reports__/agent_config/06-observation_level3_out_of_scope_v0.md) — the gap. Read the diff with `git diff fix/m6-gaps...fix/job-refusal-record` and the code with colgrep; do not read the leaf report until every question has an answer.

## Step 1: Review
**Goal**: Every question of the success gates has an answer with its evidence.
**Implementation Logic**:
Read the leaf file and the diff cold. Answer validity first, then develop, leave and consume, in that order. Rerun what is cheap to rerun: the parameterized guard and one of its bites, and `cargo nextest run --workspace`. G6 needs Docker; rerun it only if a finding depends on it, and remove by id what it built. Write findings as: what is wrong, where, what it costs a consumer or a later milestone, the smallest fix, blocking or not. Change no code.
**Deliverables**: `__reports__/m6_gaps/reviews/job_refusal_record_v0.md`
**Consistency Checks**: `git diff --stat fix/job-refusal-record` on the reviewer's worktree shows only the review report (expected: PASS)
**Commit**: `reports(jobs): review the job refusal record`
