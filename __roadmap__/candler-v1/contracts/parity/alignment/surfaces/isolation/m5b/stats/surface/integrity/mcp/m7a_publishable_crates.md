# M7a Publishable crates

**Goal**: Anyone can install and depend on Candler: every crate it ships is publishable, and CI proves it on each change.
**Pre-conditions**:
- [x] `../m6c_integrity.md` is `done`
- [x] The M6.5/M6d gaps campaign `__roadmap__/m6_gaps/` is `done` (PR #85)
- [ ] Reminder `candler-M7a` read
**Success Gates**:
- ⬜ Every file a package reads at build time lives inside that package: the Docker build contexts under `assets/docker/` and their loader (`crates/candler/src/commands/assets.rs`) move into `candler-core`, which builds the images
- ⬜ CI builds the six shipped crates from their packaged tarballs, in dependency order (`cargo publish --workspace --dry-run`); this is the guard against a build-time read outside a package, and it is seen red when one is reintroduced on a scratch branch
- ⬜ Crate metadata is complete for crates.io (description, license, repository, readme, keywords) on the six shipped crates, each page says who the crate is for, and `cargo install candler` is the one advertised install; the test-only crates stay `publish = false`
- ⬜ A `candler` binary installed from those tarballs runs one job on the fake model with no repository checkout present
- ⬜ The evaluator helper's built wheel, installed in a clean environment, answers `describe`, and its release workflow refuses a tag that differs from the package version
- ⬜ The six crates and the evaluator helper are installable from crates.io and PyPI; the maintainer enters every credential and makes the first publish
- ⬜ `release-plz` is set to publish, and CI has published one release with no stored token
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order; [the M7a boundaries](../../../../../../../../../../../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md) — what the plan session changed, and why

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7a-publishable-crates/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: moving the build-time assets into `candler-core`; the packaged build in CI as the out-of-package guard; crate metadata and pages; the installed-binary check with no checkout; the evaluator helper's packaging and release workflow; the first publish, made by the maintainer with the session's guidance; the release-plz and CI switch (`release-plz.toml`, `.github/workflows/ci.yml`). Out of scope: optional features (M7e decides for the MCP server). The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7a-publishable-crates/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7a-publishable-crates/` (expected: PASS)
**Commit**: `rdm(release): plan the m7a-publishable-crates milestone`

## Step 2: Build and land

**Goal**: The campaign is executed and lands on `main`.
**Implementation Logic**:
Execute the campaign on `feat/m7a-publishable-crates`, then land it on `main` with two `--no-ff` merges: the first makes every crate publishable, the maintainer publishes, and the second switches `release-plz` to publishing, which fails before the crates exist on the registry. The Success Gates above must pass on `main` after the second merge. If a design decision changed, `__design__/architecture.md` changes in the same merge.
**Deliverables**: the moved Docker contexts and loader inside `crates/candler-core/`; the packaged-build job; crate metadata in each `Cargo.toml`; the installed-binary check; the evaluator helper's release workflow; the release-plz and CI publishing changes
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(release): make every crate publishable`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7a-publishable-crates/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7a` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7a-publishable-crates/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/` (expected: PASS)
**Commit**: `reports(release): close the m7a-publishable-crates milestone`
