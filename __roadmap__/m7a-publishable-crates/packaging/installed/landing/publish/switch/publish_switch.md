# Switch CI to publishing

**Goal**: From now on a merge that releases also publishes
**Estimate**: coordinator, $2, cap $4. At the cap, stop and report.
**Pre-conditions**:
- [ ] `[run]` The six crates resolve on crates.io at the version `main` holds
- [ ] `[nl]` The maintainer said yes to the push and the pull request
**Success Gates**:
- ⬜ `[run]` The release that follows the merge appears on crates.io, published by the CI run, and `gh secret list` names no registry token
- ⬜ `[static]` The root README tells a user to run `cargo install candler`
**References**: [R03 §Branches and integration](../../../../../../../CONTRIBUTING.md) — the pull request; branch `ci/publish-switch` — the prepared commit

## Step 1: Turn publishing on
**Goal**: The prepared commit is current.
**Implementation Logic**:
Rebase `ci/publish-switch` onto `origin/main`. Add to its commit what the seam review asked for: `environment: crates-io` on the job `release`, the actions of that job pinned by commit as in `publish-evaluator.yml`, a note that the publisher forms name this workflow file, and the installed binary among what the release waits for in CONTRIBUTING. Run `release-plz update` in a scratch clone: it now has to find every crate and say that nothing needs a release.
**Deliverables**: `release-plz.toml`; `.github/workflows/ci.yml` (job `release`); `CONTRIBUTING.md`; `__design__/architecture.md`
**Consistency Checks**: `uvx --from actionlint-py actionlint -shellcheck= .github/workflows/ci.yml` (expected: PASS)
**Commit**: `ci(release): publish each release to crates.io`

## Step 2: Tell users how to install it
**Goal**: The README's first command works for someone who has nothing.
**Implementation Logic**:
`README.md` still says that Candler is not published yet. Quick start becomes `cargo install --locked candler` and what it needs, with the build from source second. `docs(readme)` releases a patch, which is the proof wanted: this merge's own release goes out through the new path. The root file belongs to no package and releases nothing (`leaves/release_rehearsal_v0.md`), so the same commit also touches `crates/candler/README.md`, with a change its reader needs; check the bump in the scratch clone. If CI's publish fails after the tag is cut, the tag stays and the maintainer publishes that version by hand; say so in the pull request.
**Deliverables**: `README.md` (§Quick start); `crates/candler/README.md`; the merge on `main`
**Consistency Checks**: `cargo info candler --registry crates-io` (expected: PASS)
**Commit**: `docs(readme): install candler from crates.io`
