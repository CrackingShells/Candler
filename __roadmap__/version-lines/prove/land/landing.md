# Landing

**Goal**: The change reaches `main` on the maintainer's go, and the first release under it matches the rehearsal (P0)
**Estimate**: coordinator, $4.
**Pre-conditions**:
- [x] `[cmd]` `git fetch origin && git merge-base --is-ancestor origin/main HEAD` succeeds after the rebase
**Success Gates**:
- ✅ `[run]` The gates of `AGENTS.md` §Checks pass on the rebased tip
- ✅ `[nl]` The maintainer gave a go for the push and for the pull request, each asked for
- ✅ `[run]` The release that follows the merge publishes the versions the first rehearsal case showed
**References**: [R02 §Branches and integration](../../../../CONTRIBUTING.md) — the path to `main`

## Step 1: Check, ask, land
**Goal**: Nothing outward happens unasked.
**Implementation Logic**:
Rebase onto `origin/main`, run the gates, report to the maintainer, then push and open the pull request only on their go. After the merge, compare the published versions and tags with the rehearsal.
**Deliverables**: the pull request; the campaign's nodes at `done`
**Consistency Checks**: `cog check origin/main..HEAD` (expected: PASS)
**Commit**: `rdm(release): close the version-lines campaign`
