# Release rehearsal

**Goal**: It is known, before the first merge, what `release-plz` does to these crates now and after the switch to publishing
**Estimate**: Sonnet, $4, cap $8. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor feat/m7a-publishable-crates HEAD` succeeds in the leaf's worktree
- [ ] `[cmd]` `git remote get-url --push origin` in every scratch clone names a local bare repository, so nothing can reach GitHub
**Success Gates**:
- ⬜ `[run]` In a scratch clone of the integration branch, `release-plz update` with the version CI pins (0.4.3) bumps the schemas line and the core line once each, rewrites the internal version requirements to match, and the bumped tree passes `cargo publish --workspace --dry-run`
- ⬜ `[run]` In the same clone, a later `fix(schemas)` commit alone is replayed, and the report says whether the core line is bumped with it, before (base) and after (tip) the requirements carry versions
- ⬜ `[run]` With the switch applied, `release-plz update` accepts the configuration and stops only because the crates are not on the registry; the message is in the report
- ⬜ `[static]` Branch `ci/publish-switch` holds the switch as one commit, unpushed
**References**: [R03 §Versioning](../../../../CONTRIBUTING.md) — the bump each commit type gives; [R02 §Evidence](../../../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md) — what release-plz refuses, and why

## Step 1: Rehearse the release as it is
**Goal**: The first merge will release what we expect.
**Implementation Logic**:
Clone into scratch from the local repository with its tags, with a local bare repository as `origin`. Install release-plz 0.4.3 into a scratch root; the machine has 0.4.2. Run the release job's own steps by hand, without the push: `update`, `scripts/contract_versions.py`, commit. Read the versions, the changelogs and the rewritten `[workspace.dependencies]`. Then the schemas-only case, on the base and on the tip. If versions in requirements change which crates bump, that is a finding for CONTRIBUTING, which states the rule; correct its text here.
**Deliverables**: `__reports__/m7a-publishable-crates/leaves/release_rehearsal_v0.md` (a table: case, base, tip); `CONTRIBUTING.md` (§Versioning, only if the behaviour differs from its text)
**Consistency Checks**: `cog check origin/main..HEAD` (expected: PASS)
**Commit**: `reports(release): rehearse the release of versioned crates`

## Step 2: Prepare the switch
**Goal**: Turning publishing on is one reviewed commit that waits.
**Implementation Logic**:
On `ci/publish-switch`, cut from the leaf's tip: `release-plz.toml` drops `git_only` and sets `publish = true`, with comments that say what is true then; the release job of `ci.yml` gains `id-token: write` and exchanges it as release-plz's documentation describes for trusted publishing (read it, do not recall it); CONTRIBUTING's enforcement row and the architecture's tooling sentence say that CI publishes. A new crate's first version still has to be published by hand: CONTRIBUTING says so in one sentence. The README change is not in this commit; the switch leaf writes it. This branch is not merged into the integration branch.
**Deliverables**: branch `ci/publish-switch` with one commit on `release-plz.toml`, `.github/workflows/ci.yml`, `CONTRIBUTING.md`, `__design__/architecture.md`
**Consistency Checks**: `git log --oneline feat/m7a-publishable-crates..ci/publish-switch` (expected: PASS)
**Commit**: `ci(release): publish each release to crates.io`
