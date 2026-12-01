# M7a Publishable crates

**Goal**: Anyone can install and depend on Candler: every crate it ships is publishable, and CI proves it on each change.
**Pre-conditions**:
- [x] `../m6c_integrity.md` is `done`
- [x] The M6.5/M6d gaps campaign `__roadmap__/m6_gaps/` is `done` (PR #85)
- [ ] Reminder `candler-M7a` read
**Success Gates**:
- ⬜ Every file a package reads at build time lives inside that package: the Docker build contexts that `crates/candler/src/commands/assets.rs` embeds from `assets/docker/` move into the `candler` crate
- ⬜ A guard fails on an `include_*!` or other build-time read outside its package, and is seen red when one is reintroduced on a scratch branch
- ⬜ Crate metadata is complete for crates.io (description, license, repository, readme, keywords), and `publish = true` is set on the six shipped crates; `candler-testkit` stays `publish = false`
- ⬜ `release-plz` is set to publish, and CI runs `cargo publish --dry-run` in dependency order and builds the workspace from the packaged tarballs
- ⬜ A `candler` binary installed from those tarballs runs one job on the fake model with no repository checkout present
- ⬜ The crates.io token and the first real publish are left to Eliott; the evaluator helper goes to PyPI only on his go
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7a-publishable-crates/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: moving the build-time assets inside their package; the out-of-package guard; crate metadata; `publish = true` on the six crates; the release-plz and CI changes (`release-plz.toml`, `.github/workflows/ci.yml`); the installed-binary check with no checkout. Out of scope: the first real publish and the PyPI decision, which are Eliott's. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7a-publishable-crates/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7a-publishable-crates/` (expected: PASS)
**Commit**: `rdm(release): plan the m7a-publishable-crates milestone`

## Step 2: Build and land

**Goal**: The campaign is executed and lands on `main`.
**Implementation Logic**:
Execute the campaign on `feat/m7a-publishable-crates`, then land it on `main` with one `--no-ff` merge. The Success Gates above must pass on `main` after the merge. If a design decision changed, `__design__/architecture.md` changes in the same merge.
**Deliverables**: the moved Docker contexts inside `crates/candler/`; the out-of-package guard; crate metadata in each `Cargo.toml`; the release-plz and CI publishing changes; the installed-binary check
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(release): make every crate publishable`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7a-publishable-crates/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7a` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7a-publishable-crates/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/` (expected: PASS)
**Commit**: `reports(release): close the m7a-publishable-crates milestone`
