# Land publishable crates

**Goal**: `main` holds crates that can be published, and its CI proves it
**Estimate**: coordinator with one review agent, $4, cap $8. At the cap, stop and report.
**Pre-conditions**:
- [ ] `[cmd]` Every leaf above is `done` in `dirtree-rdm ls`
- [ ] `[nl]` The maintainer said yes to the push and the pull request
**Success Gates**:
- ⬜ `[run]` On `main`, after the merge, the jobs `gates`, `package`, `installed` and `release` are green
- ⬜ `[run]` The release tagged a new core version and a new schemas version, as the rehearsal predicted, and nothing went to a registry
- ⬜ `[nl]` The seam review's findings are fixed or answered in its report
**References**: [R03 §Branches and integration](../../../../../CONTRIBUTING.md) — title, body and merge; [the campaign rules](../../../README.md) — what needs a go

## Step 1: Review the seams
**Goal**: What no leaf owns has been read once.
**Implementation Logic**:
One cold reviewer reads `origin/main...feat/m7a-publishable-crates` and these questions: does the public API for the contexts serve M7b's `run` in the core without a second move; do the pages, the design and CONTRIBUTING say the same thing; can the no-checkout job pass while a user's install fails; does anything published by accident stay forever. Fixes go to the agent that wrote the code.
**Deliverables**: `__reports__/m7a-publishable-crates/01-findings_seam_review_v0.md`
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `reports(release): review the seams of the publishable crates`

## Step 2: Land
**Goal**: The first merge is on `main`.
**Implementation Logic**:
Mark the levels done. On the maintainer's go: rebase onto `origin/main`, push, open the pull request, wait for `ci` and `container-e2e`, merge with a merge commit when the maintainer says so. Tell the sessions that work on Candler that `assets/docker` moved.
**Deliverables**: the merge commit on `main`; the leaf branches, worktrees and target dirs removed
**Consistency Checks**: `gh run list --branch main --workflow ci --limit 1 --json conclusion --jq '.[0].conclusion'` (expected: PASS)
**Commit**: `merge(release): make every crate publishable`
