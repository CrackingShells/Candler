# Review: needs batches

**Goal**: An adversarial, read-only review of `fix/needs-batches` on validity and on develop, leave and consume, with the request and process count it costs and how that count scales, before it merges
**Estimate**: Sonnet, $0.8, cap $1.6. At the cap, stop and hand back what is answered, with the open questions listed. The reviewer builds in its own target dir, `/Users/hacker/Documents/tmp/claude-worktrees/Candler/m6-gaps-target/review_needs_batches`, and removes it when done.
**Pre-conditions**:
- [ ] `[nl]` `needs_batches` is `done` on `fix/needs-batches`, with its leaf report
**Success Gates**:
- ⬜ Validity: the report says, with evidence, whether a kind's digest is the same whatever other kinds share its evaluator and stage; whether entries that depend on each other in one evaluator are still sent in one request with their prior; whether prior outcomes are still served across stages; and whether both cases of the new guard go red under the old `(stage, evaluator)` key (the reviewer reruns that bite)
- ⬜ Develop: whether the leaf stayed inside its scope boundary (stages, `send` and `attempt` unchanged, no wire change), and its spend against its $2.5 estimate, measured from its transcript
- ⬜ Leave: whether the change is confined to `plan()`'s grouping key, with no per-entry digest or refusal machinery (Idea B); whether the canonical needs key is cheap and computed once per component; whether the `confirm_` tests were culled; whether each doc change is made once, at its source
- ⬜ Consume and scale: the number of requests and plug-in processes before and after on the largest suite fixture under `crates/candler-core/tests/fixtures/engine/`, measured on both branches; a static count of the distinct needs sets per evaluator and stage of the golden suite (htn-creator-eval 0.4.2) if a checkout of it is on this machine, or a statement that none is; how the count grows with the number of distinct needs sets, whose worst case is one process per kind; and whether the commit body states the one-off reuse miss for outcomes stored from mixed batches
- ⬜ Each finding names its severity and the smallest fix, and the report says which findings block the merge
**References**: [the leaf](../needs_batches.md) — goal, scope boundary, guards and bites; [R03](../../../__reports__/run-context/04-notice_batching_needs_v0.md) — the two effects and both ideas. Read the diff with `git diff fix/m6-gaps...fix/needs-batches` and the code with colgrep; do not read the leaf report until every question has an answer.

## Step 1: Review
**Goal**: Every question of the success gates has an answer with its evidence.
**Implementation Logic**:
Read the leaf file and the diff cold. Answer validity first, then develop, leave, and consume and scale. Count requests and processes by running the fixture suite through the engine on each branch, with a `confirm_` counter in a scratch worktree that is never committed, or from a log the fixture plug-in already writes. Rerun the old-key bite and `cargo nextest run --workspace`. Write findings as: what is wrong, where, what it costs a consumer or a later milestone, the smallest fix, blocking or not. Change no code on the leaf branch.
**Deliverables**: `__reports__/m6_gaps/reviews/needs_batches_v0.md`
**Consistency Checks**: `git diff --stat fix/needs-batches` on the reviewer's worktree shows only the review report (expected: PASS)
**Commit**: `reports(evaluation): review the needs batches`
