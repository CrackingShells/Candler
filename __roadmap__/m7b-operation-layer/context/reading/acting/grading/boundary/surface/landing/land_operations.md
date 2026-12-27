# Land the operation layer

**Goal**: The operation layer is on `main` and released, through a reviewed pull request
**Estimate**: the lead's work, counted in the coordination of the campaign README. It is not delegated.
**Pre-conditions**:
- [ ] `../public_surface.md` is `done`
- [ ] `[nl]` The maintainer gave the go to push
- [ ] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` On the branch: each row of the homes table has one implementation, shown by a search per row; full `nextest`, `fmt`, `clippy` and `doc` with `-D warnings`, and the packaged build pass
- ⬜ `[run]` By hand on a scratch store with the real binary: `resolve`, `run`, `ps`, `watch`, `evaluate`, `inspect` and `kill` print tagged JSON that validates against its schema, and `--format text` reads as before
- ⬜ `[run]` `scripts/smoke_installed.py` passes on the installed binary, and `scripts/release_due.py` calls for a release
- ⬜ `[run]` On the pull request, CI and `container-e2e` are green on the rebased head
- ⬜ `[run]` After the merge, the tags `v0.27.0` and `schemas@0.18.2` exist with their releases
**References**: [Campaign](../../../../../../../README.md) — the homes table, the text every implementer is told, the common step contract; [CONTRIBUTING §Branches and integration](../../../../../../../../../CONTRIBUTING.md) — the pull request and its merge commit; [CONTRIBUTING §When a release is due](../../../../../../../../../CONTRIBUTING.md) — what CI computes

## Step 1: Report the campaign
**Goal**: What was built, what surprised and what follows is written down.
**Implementation Logic**:
After the seam reader's last pass. Include the measured cost of `inspect <job>` over a large store, the follow-ups and the spend.
**Deliverables**: `__reports__/m7b-operation-layer/` (knowledge-transfer report)
**Consistency Checks**: `test -d __reports__/m7b-operation-layer` (expected: PASS)
**Commit**: `reports(api): close the m7b-operation-layer milestone`

## Step 2: Land it
**Goal**: `main` holds the campaign as one merge commit.
**Implementation Logic**:
Rebase on `origin/main` with `--rebase-merges` and run the gates above. On the maintainer's go, push and open the pull request; its body gives the reason, what lands, the four breaking outputs with their migration, the evidence and the follow-ups. On the maintainer's approval, merge with a merge commit, never a squash. Then check the release, pull `main`, and propose the reminder; it is ticked only on the maintainer's yes.
**Deliverables**: the merge commit on `main`
**Consistency Checks**: `git merge-base --is-ancestor refactor/m7b-operation-layer origin/main` (expected: PASS)
**Commit**: `merge(api): route every consumer through the core API`
