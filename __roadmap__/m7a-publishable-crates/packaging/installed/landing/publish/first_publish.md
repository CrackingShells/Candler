# First publish

**Goal**: Anyone can install Candler from crates.io and its evaluator helper from PyPI
**Estimate**: coordinator with the maintainer, $2, cap $4. At the cap, stop and report.
**Pre-conditions**:
- [ ] `[nl]` The maintainer was pinged and is present
- [ ] `[nl]` No release-type change will reach `main` until the switch lands; the other Candler sessions know
- [ ] `[run]` The six names on crates.io and `candler-evaluator` on PyPI are still free
**Success Gates**:
- ⬜ `[run]` With no checkout, `cargo install candler` gives a binary that passes `smoke_installed.py`
- ⬜ `[run]` A new crate that depends on `candler-core` alone compiles and writes the Docker build contexts
- ⬜ `[run]` In a new environment, `pip install candler-evaluator` gives a helper that passes the wheel check
- ⬜ `[nl]` The maintainer confirmed that the registry token is revoked, and that each crate has the organisation's team as an owner and this repository's `ci.yml` as its trusted publisher
**References**: [cargo: publishing](https://doc.rust-lang.org/cargo/reference/publishing.html) — account, token, permanence; [crates.io: trusted publishing](https://crates.io/docs/trusted-publishing) — the form per crate; [PyPI: pending publishers](https://docs.pypi.org/trusted-publishers/creating-a-project-through-oidc/) — a first release with no token

## Step 1: Publish the crates
**Goal**: The six crates are on crates.io.
**Implementation Logic**:
1. Maintainer: sign in to crates.io with GitHub, verify the email address, create a token limited to publishing new crates and updates with a short expiry, and run `cargo login` in their own terminal. No session sees the token.
2. Coordinator: a clean checkout of the core release tag from the first merge, in its own worktree. The tag is on the `chore(release)` commit; the merge commit before it still holds the old versions. Check that the schemas version in it is the tagged one, run the dry run with a target dir that has never been used, and read the file list of each tarball: this is the last moment to take something out.
3. Maintainer: `cargo publish --workspace`, with another target dir that has never been used (`CARGO_TARGET_DIR`). cargo keeps the siblings it unpacked for a target dir and does not refresh them for the same version, so a used one checks a crate against old siblings. crates.io allows five new crates at once and one more every ten minutes, so the sixth, `candler`, may be refused; then `cargo publish -p candler` after the wait. If it stops elsewhere, publish what is left in order: schemas, harness, claude-code, opencode, core, candler. A version can be yanked, never replaced.
4. Maintainer: add the organisation's GitHub team as an owner of each crate (`cargo owner --add github:crackingshells:<team>`; the one team visible is `devops`, to be confirmed), create the GitHub environment `crates-io`, limited to the branch `main`, and only then add the trusted publisher on each crate (repository, workflow `ci.yml`, environment `crates-io`): without the environment, any branch that edits `ci.yml` could publish. Then revoke the token and run `cargo logout`.
**Deliverables**: six crates on crates.io; `__reports__/m7a-publishable-crates/02-findings_first_publish_v0.md` (versions, what stopped, what the next new crate should know)
**Consistency Checks**: `cargo install --locked candler --root <scratch>/public` (expected: PASS)
**Commit**: `reports(release): record the first publish`

## Step 2: Publish the evaluator helper
**Goal**: `candler-evaluator` is on PyPI.
**Implementation Logic**:
1. Maintainer: on GitHub, create the environment `pypi` with themselves as required reviewer, limited to `candler-evaluator@*` tags. On PyPI, register a pending publisher: project `candler-evaluator`, this repository, workflow `publish-evaluator.yml`, environment `pypi`. A pending publisher does not reserve the name.
2. Coordinator, on the maintainer's go: date the changelog section, and push the tag `candler-evaluator@<version>`.
3. Maintainer: approve the waiting run.
**Deliverables**: the tag `candler-evaluator@<version>`; the project on PyPI; the changelog's date
**Consistency Checks**: `uv venv <scratch>/v && uv pip install --python <scratch>/v candler-evaluator` (expected: PASS)
**Commit**: `chore(evaluator-helper): date the first release`
