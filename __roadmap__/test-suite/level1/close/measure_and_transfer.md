# Measure and transfer

**Goal**: The campaign's effect on development, on what it leaves and on CI time is measured against R01's baseline, its lessons are written down, and campaign 2 is proposed from the R02 backlog (normal)
**Estimate**: coordinator, with one Sonnet reader if the CI logs are long; $3, cap $6.
**Branch**: `reports/test-suite-close`, worktree from `test/test-suite`
**Pre-conditions**:
- [ ] `[cmd]` the campaign pull request's Gates and container-e2e runs have finished
**Success Gates**:
- ✅ `__reports__/test_suite_review/03-knowledge_transfer_campaign1_v0.md` gives, from CI: the Gates Test step, the 10 slowest tests and the container-e2e step against R01, as evidence and never as a gate
- ⬜ It lists every remaining `sleep(`, `elapsed()` and `Instant::now` hit in `crates/*/tests` and `python/candler-evaluator/tests` with its kind (hang deadline, product input, stub script behaviour), found by colgrep, and none is an oracle — not met: 8 hits (S2–S6) and S9 remain synchronisation, deferred to campaign 2 at the depth-1 seam; the report lists them
- ✅ It gives the spend per agent, measured from transcripts, against the estimates in the leaf files
- ✅ It proposes campaign 2's scope from R02's "Camp. 2" rows and this campaign's lessons, as a plan for Eliott, not a roadmap
- ✅ Every worktree, leaf branch and build directory the campaign made is removed — the coordinator's own worktree goes when its session is archived
**References**: [R01](../../../../__reports__/test_suite_review/00-findings_suite_review_v0.md) — the baseline; [R02](../../../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — the campaign-2 rows; the `writing-reports` skill, knowledge-transfer type

Scope boundary: `__reports__/test_suite_review/` only.

## Step 1: Measure and write the transfer
**Goal**: The numbers and lessons are recorded, and campaign 2 is proposed.
**Implementation Logic**:
Read the campaign pull request's CI logs with `gh` (the job logs' nextest summary and PASS lines, as R01 did). Search the test trees for the timing names. Measure the spend from the agents' transcripts. Write the report, then remove the campaign's worktrees, branches and build directories.
**Deliverables**: `__reports__/test_suite_review/03-knowledge_transfer_campaign1_v0.md`; `__reports__/test_suite_review/README.md` (the document list)
**Consistency Checks**: `test -f __reports__/test_suite_review/03-knowledge_transfer_campaign1_v0.md` (expected: PASS)
**Commit**: `reports(test-suite): measure campaign 1 and propose campaign 2`
