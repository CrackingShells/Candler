# Packaged build gate

**Goal**: Each of the six shipped crates could be published as it stands, and a change that breaks that fails CI
**Estimate**: Sonnet, $7, cap $14. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor feat/m7a-publishable-crates HEAD` succeeds in the leaf's worktree
- [ ] `[cmd]` `git ls-files assets` prints nothing
**Success Gates**:
- ⬜ `[run]` `cargo publish --workspace --dry-run` builds the six crates from their tarballs, and skips the test-only crates. On the base it publishes nothing, since every crate says `publish = false`
- ⬜ `[run]` The same command fails when `crates/candler/src/` reads a file from outside its package at build time; the failing message is in the report
- ⬜ `[run]` Each tarball holds its README and the full licence text, and none holds an integration test or its fixtures; `candler-schemas` keeps `schema/`. The report gives each compressed size
- ⬜ `[static]` Each crate's page opens with who it is for; the five supporting ones point to `candler`; none claims what the crate no longer does
- ⬜ `[static]` The release job needs the package job
**References**: [R02 §Decisions](../../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md) — E4 and the consumer of each crate; [R03 §Versioning](../../../CONTRIBUTING.md) — the `schemas` commit rule; [R01 §Workspace](../../../__design__/architecture.md) — the crate table

## Step 1: Complete the schemas crate
**Goal**: `candler-schemas` is publishable, in a commit that releases its own line alone.
**Implementation Logic**:
Remove `publish = false`; write a description, keywords and categories (at most five each, categories from crates.io's list); add a README that says it holds the types and JSON Schema files of Candler's records, for a Rust program that reads them; include the licence text, as a symlink to the root `LICENSE` if the tarball then holds the text itself, else as a copy; exclude tests from the package and keep `schema/`. It is a `fix` because `schemas@0.18.0` is tagged with other content, so the published version must be a new one. It touches no other crate.
**Deliverables**: `crates/candler-schemas/{Cargo.toml,README.md,LICENSE}`
**Consistency Checks**: `cargo package -p candler-schemas --list` (expected: PASS)
**Commit**: `fix(schemas): complete the crate for crates.io`

## Step 2: Complete the other five
**Goal**: The core line's crates are publishable.
**Implementation Logic**:
The same for `candler-core`, `candler-harness`, the two drivers and `candler`. The internal entries of `[workspace.dependencies]` gain a `version` beside their `path`; the test-only crates do not, so cargo drops them when it packs. Those three keep `publish = false`. `candler`'s page is the one a user lands on: what Candler is, `cargo install candler`, what it needs at run time (Docker), and a link to the repository; it is written as true after the first publish. The pages of `candler-harness` ("No driver implementation is in the workspace") and `candler-harness-claude-code` (only a trace reader) are out of date: rewrite them from the code. Keep pages short; the reference is the rustdoc. Do not use the root README as a crate page: its relative links break on crates.io. `candler-core/tests` is most of 6.5 MB, so it stays out. The type is `fix` for the same reason as step 1.
**Deliverables**: root `Cargo.toml` (`[workspace.dependencies]`); `Cargo.toml`, `README.md` and `LICENSE` of the five crates
**Consistency Checks**: `cargo publish --workspace --dry-run` (expected: PASS)
**Commit**: `fix(release): complete the core line's crates for crates.io`

## Step 3: Build from the tarballs in CI
**Goal**: The packaged build is the guard against a read outside a package.
**Implementation Logic**:
A `package` job in `ci.yml`, under the same `changes` condition as the gates, runs the dry run. `release` needs it. cargo only warns about a version already on the registry in a dry run (read in cargo 1.99's `verify_unpublished`), so the job keeps working after the first publish. See it red on a scratch commit that puts an `include_bytes!` of a file outside the package into `crates/candler/src/`, then drop the commit. Measure the job's time locally with a cold and a warm target dir, and reuse the `workspace` cache if it helps. No source scanner is added: it would be a second, weaker reader of the same rule.
**Deliverables**: `.github/workflows/ci.yml` (job `package`, `needs` of `release`); the red run in `__reports__/m7a-publishable-crates/leaves/package_gate_v0.md`
**Consistency Checks**: `uvx --from actionlint-py actionlint -shellcheck= .github/workflows/ci.yml` (expected: PASS)
**Commit**: `ci(release): build every shipped crate from its tarball`

## Step 4: Record the crate boundaries
**Goal**: The design says which crate is for whom, and why there are six.
**Implementation Logic**:
In §Workspace of the architecture, the crate table gains who names each crate, one sentence says why the supporting crates are published and that `candler` is the install, and the packaged build is named as the guard. The table and §The shared fixture suite place that suite in `candler-harness` under a feature `conformance`; it now lives in the test-only crate `candler-test-driver`, so both sentences say that, and a driver author reading `candler-harness`'s page is not promised it.
**Deliverables**: `__design__/architecture.md` (§Workspace, §The shared fixture suite)
**Consistency Checks**: `git grep -n 'feature .conformance' -- __design__/architecture.md` (expected: FAIL)
**Commit**: `docs(design): say who each published crate is for`
