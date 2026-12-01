# Review: needs refusal code

**Goal**: An adversarial, read-only review of `fix/needs-refusal-code` on validity and on develop, leave and consume, before it merges
**Estimate**: Sonnet, $0.6, cap $1.2. At the cap, stop and hand back what is answered, with the open questions listed. The reviewer reuses the builder's target dir, `/Users/hacker/Documents/tmp/claude-worktrees/Candler/m6-gaps-target/needs_refusal_code`.
**Pre-conditions**:
- [ ] `[nl]` `needs_refusal_code` is `done` on `fix/needs-refusal-code`, with its leaf report
**Success Gates**:
- ⬜ Validity: the report says, with evidence, whether every path that fails a request carries a record, with the code the typed error holds or the fallback; whether the record in `EvaluateReport`, in `to_document()` and in a refused evaluate job's `refusal.json` come from the same builder and agree; and whether the guard goes red when the typed error is dropped (the reviewer reruns that bite)
- ⬜ Develop: whether the leaf stayed inside its scope boundary, and its spend against its $2 estimate, measured from its transcript
- ⬜ Leave: whether there is one record builder, with no copy left in `jobs`; whether evaluation depends on jobs; whether the reason text and the record's message duplicate state a consumer must reconcile; whether each doc change is made once, at its source
- ⬜ Consume: whether the library, the CLI's printed report and the evaluate job's `report.json` give the code without parsing text; whether the `!` commit's migration is enough for a caller outside the workspace
- ⬜ Each finding names its severity and the smallest fix, and the report says which findings block the merge
**References**: [the leaf](../needs_refusal_code.md) — goal, scope boundary, guard and bite; [the gap report](../../../__reports__/m6_gaps/01-gap_refusal_code_v0.md). Read the diff with `git diff fix/m6-gaps...fix/needs-refusal-code` and the code with colgrep; do not read the leaf report until every question has an answer.

## Step 1: Review
**Goal**: Every question of the success gates has an answer with its evidence.
**Implementation Logic**:
Read the leaf file and the diff cold. Answer validity first, then develop, leave and consume. Rerun the bite on a scratch branch that is never committed, and `cargo nextest run --workspace`. Write findings as: what is wrong, where, what it costs a consumer or a later milestone, the smallest fix, blocking or not. Change no code on the leaf branch.
**Deliverables**: `__reports__/m6_gaps/reviews/needs_refusal_code_v0.md`
**Consistency Checks**: `git diff --stat fix/needs-refusal-code` on the reviewer's worktree shows only the review report (expected: PASS)
**Commit**: `reports(evaluation): review the needs refusal code`
