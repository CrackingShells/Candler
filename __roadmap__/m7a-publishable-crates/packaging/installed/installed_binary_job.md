# Installed binary job

**Goal**: Someone who installs `candler` and has no checkout can run an experiment, and CI shows it on each change
**Estimate**: Sonnet, $8, cap $16. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor feat/m7a-publishable-crates HEAD` succeeds in the leaf's worktree
- [ ] `[cmd]` `cargo publish --workspace --dry-run` passes
- [ ] `[cmd]` `docker info` succeeds
**Success Gates**:
- ⬜ `[run]` A CI job with no checkout step takes a `candler` installed from the tarballs and completes one fake-model run on real Docker: the job ends well and the store holds a sealed run
- ⬜ `[run]` The same script passes on this machine from a directory outside the repository
- ⬜ `[run]` The script fails when the binary cannot find its Docker files, shown with one context taken out of the embedded table in a scratch build
- ⬜ `[behavioral]` No real model is called and no real token is used
**References**: `crates/candler/tests/it/guard_cli_e2e/{graded_trace_e2e,agent_config_e2e}.rs` — `start_fake`, `run_job`, `world`: the recipe of a fake-model job through the real binary; [the campaign rules](../../README.md) — Docker and cleanup

## Step 1: Install from the tarballs
**Goal**: One command turns the packaged crates into an installed `candler`.
**Implementation Logic**:
After the dry run, the `.crate` files are under `<target>/package/tmp-crate/`. On a machine that repeats the dry run, cargo reuses the siblings it unpacked for that target dir under `~/.cargo/registry/src/`: the script installs from the `.crate` files themselves and never from there. A script unpacks the six into a directory of its own and runs `cargo install --locked --path <unpacked candler>` with the five sibling crates patched to their unpacked copies (`--config 'patch.crates-io.<crate>.path="…"'`), because they are not on the registry yet, and a newer sibling never is before its release. No path points into the checkout. It shares the dry run's target dir to save a build. The binary's own `candler --version` or build record must name the commit, which the packaged `.cargo_vcs_info.json` carries.
**Deliverables**: `scripts/install_packaged.py` (standard library only, like its neighbours)
**Consistency Checks**: `python3 scripts/install_packaged.py --root <scratch>/root && <scratch>/root/bin/candler --help` (expected: PASS)
**Commit**: `ci(release): install candler from its own tarballs`

## Step 2: Run one job with it
**Goal**: The installed binary does its work with only Docker and the script beside it.
**Implementation Logic**:
A script takes the binary's path and a work directory. It writes a minimal one-cell experiment and user configuration, builds and starts the fake model as `start_fake` does, runs `candler run`, waits for the job's end through the binary, reads the result through the binary, and removes the containers, networks and images it made, by id, on every exit. The fake model's build context comes from the unpacked `candler-core` tarball, never from a checkout. Every wait has a limit, and a failure prints the job's own logs. Prefer the smallest experiment the existing guards already prove; do not add a new fake-model script.
**Deliverables**: `scripts/smoke_installed.py`
**Consistency Checks**: `cd <scratch> && python3 smoke_installed.py --candler root/bin/candler --fakemodel <unpacked candler-core>/assets/docker/fakemodel` (expected: PASS)
**Commit**: `test(release): run a fake-model job with an installed candler`

## Step 3: Do both in CI, the second without a checkout
**Goal**: The release cannot happen when the installed binary does not work.
**Implementation Logic**:
The `package` job installs the binary and uploads it with the smoke script and the fake model's context. A new job `installed` downloads that and runs the script; it has no checkout step. `release` needs it. Read the time both add and put it in the report; if `installed` is slow because it builds the base image from cold, say so rather than caching images.
**Deliverables**: `.github/workflows/ci.yml` (job `installed`; steps of `package`; `needs` of `release`); `__reports__/m7a-publishable-crates/leaves/installed_binary_job_v0.md`
**Consistency Checks**: `uvx --from actionlint-py actionlint -shellcheck= .github/workflows/ci.yml` (expected: PASS)
**Commit**: `ci(release): hold a release until the installed binary runs a job`
