# Rehearsal with release-plz

**Goal**: The versions each kind of merge produces are observed, not deduced (P0)
**Estimate**: sonnet, $4, cap $8. At the cap, stop and report the cases left. Everything it makes lives in its scratch subdirectory and is deleted at the end.
**Pre-conditions**:
- [ ] `[cmd]` `release-plz --version` of the scratch install prints 0.4.3, the version CI pins
**Success Gates**:
- ⬜ `[run]` The table below holds, each case with its version before and after for all six crates
- ⬜ `[run]` `cargo publish --workspace --dry-run` passes, and so does CI's check for versioned test dependencies between published crates
**References**: [R02 §Versioning](../../../CONTRIBUTING.md) — the rules under test

## Step 1: Run the cases
**Goal**: Fill the table.
**Implementation Logic**:
1. Install `release-plz` 0.4.3 with `cargo install --locked --root <scratch>`. Clone the integration branch into the scratch directory, with no push remote.
2. First case, against crates.io as CI does: `python3 scripts/release_due.py`, then `release-plz update --repo-url https://github.com/CrackingShells/Candler`.
3. For the others, make the baseline: commit what the first case wrote as CI would, tag each released crate locally, and keep a second clone at that commit. Each case adds its commits to a fresh copy and compares through `--registry-manifest-path <baseline>/Cargo.toml`. Run the script first, and `release-plz` only when it lists a commit, as CI does. Write every output outside the clones.
4. Never run `release-plz release`, never pass a token.

| Case | Expected |
|---|---|
| The integration branch as it is, against crates.io | `candler`, `candler-core` and the three harness crates to 0.26.2; schemas unchanged |
| `feat` in the core; `fix` in the core | core and `candler` +patch |
| `refactor` alone; crate README alone | nothing |
| `refactor` in the harness, then `feat` in the core | harness, core, `candler` +patch |
| the same, with a narrowed `release_commits` put back | the harness is left behind (the defect the design avoids) |
| breaking by `!` in the core; breaking by footer only, on a `refactor` of the harness | middle number of that crate moves; the others +patch at most |
| compatible change in the schemas | schemas, core, `candler` +patch; harness crates unchanged |
| `fix` in one driver | that driver, core, `candler` +patch |
| `fix` of `Cargo.lock` alone | core and `candler` +patch |
| `fix` of a crate's `tests/` alone; of the Python helper alone | nothing |
| a second run right after a release | nothing |
**Deliverables**: `__reports__/version-lines/01-findings_rehearsal_v0.md` (the table with observed versions, the commands, each surprise)
**Consistency Checks**: `test -s __reports__/version-lines/01-findings_rehearsal_v0.md` (expected: PASS)
**Commit**: `reports(release): record the rehearsal of the version rules`
