# Close: measure and shape the later campaign

**Goal**: whoever plans the later campaign finds the measured cost per row and per guard route, a module order and a leaf size derived from it, and a PR ready for Eliott (supporting: no product change)
**Estimate**: coordinator, $3, cap $4.5. At the cap, stop and report what is left.
**Branch**: on `test/pub-classification` itself (coordinator)
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor test/pub-class-analysis test/pub-classification` succeeds
- [ ] The pilot verifier's findings are fixed or ruled out
**Success Gates**:
- ⬜ `__reports__/test_suite_review/leaves/pub_class_close_v0.md` gives each leaf's spend measured from its transcripts with `__reports__/agent-token-costs/scripts/spend.py` (main and subagents apart), against its estimate
- ⬜ The same report gives the cost per classified row and per guard route (A, B, API with doc), from the pilot's table and spend, and says which costs did not depend on rows (joints, review, rebase)
- ⬜ It shapes the later campaign: the remaining module groups in an order, a leaf size in rows derived from the measured cost, whether `isolation` (129 rows, Docker-heavy) needs a pilot of its own, and where the 16 harness and driver rows go; it is a shape, not a roadmap
- ⬜ It restates the two decisions R05 surfaced (the trace guard's CI filter; `EnvironmentStep`'s half-built venv) for their owner, unchanged unless a leaf learned something new
- ⬜ `__reports__/test_suite_review/README.md` has a row for the close report and a status line for the round
- ⬜ One full `cargo nextest run --workspace` passes on the tip; `dirtree-rdm validate` passes on every README and leaf of this campaign
- ⬜ The shared target dir `$HOME/.cache/candler-interlude2-target` is removed, and the leaf worktrees and branches merged
- ⬜ A PR body is written that speaks from outside (why, changes, hard parts, not covered, observations), with a title of at most 66 characters, e.g. `merge(test-suite): classify the test-only pub items of analysis`; nothing is pushed until Eliott says so
**References**: [R05 §Roadmap handoff; §Surfaced for their owner](../../../../__reports__/test_suite_review/05-architecture_pub_classification_v0.md); `__reports__/test_suite_review/leaves/{pub_class_foundation_v0,pub_class_analysis_v0}.md`; [pub_inventory_v0](../../../../__reports__/test_suite_review/leaves/pub_inventory_v0.md) — rows per group; `__reports__/agent-token-costs/scripts/spend.py`
**Reuses**: the leaf reports and transcripts
**Removes**: the shared target dir; the leaf worktrees
**Verifier**: none; the coordinator writes it from measured inputs.

Scope boundary: measurement, the later campaign's shape, status and the PR body. No product or test code changes; the later campaign is not planned here.

## Step 1: Measure and shape
**Goal**: The later campaign can be sized from a measure.
**Implementation Logic**:
Run `spend.py` on the transcript directory for the coordinator and each leaf session, separating main thread and subagents. Divide the pilot's spend by its rows and by route, keeping fixed costs (joints, verification, rebase) apart. From that, and the rows per group in the inventory, propose the order of the remaining groups (pure groups first, Docker-heavy last), a leaf size that fits one Sonnet estimate, and whether `isolation` needs its own pilot. Restate the two surfaced decisions. Update the topic README.
**Deliverables**: `__reports__/test_suite_review/leaves/pub_class_close_v0.md`; `__reports__/test_suite_review/README.md`
**Consistency Checks**: `python3 __reports__/agent-token-costs/scripts/spend.py <transcript dir> <session ids>` prints a total per session (expected: PASS)
**Commit**: `reports(test-suite): measure the pub classification round`

## Step 2: Ready the PR
**Goal**: The integration branch is whole, green and described.
**Implementation Logic**:
Run one full `cargo nextest run --workspace` on the tip, then `dirtree-rdm validate` on each campaign file and mark the nodes done in one batch. Write the PR body to the scratch subdirectory. Remove `$HOME/.cache/candler-interlude2-target` and the leaf worktrees. Report to Eliott; push and open the PR only on his word, then read CI (Gates and container-e2e) and compare the test count with main.
**Deliverables**: the PR body; rdm status of every node
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS); `dirtree-rdm validate __roadmap__/test-suite-interlude-2/README.md` (expected: PASS)
**Commit**: `rdm(test-suite): close the second interlude`
