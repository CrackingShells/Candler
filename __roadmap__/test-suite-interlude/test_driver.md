# Test driver crate

**Goal**: The driver conformance suite lives in `candler-test-driver`, and candler-harness has no test feature
**Estimate**: Sonnet, $2.5, cap $5. At the cap, stop, commit what compiles, and list what is left in the leaf report.
**Branch**: `test/interlude-driver`, worktree from `claude/test-suite-interlude-clean`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor claude/test-suite-interlude-clean HEAD` succeeds
**Success Gates**:
- ⬜ `crates/candler-test-driver` exists: package `candler-test-driver`, `publish = false`, depending on candler-harness and candler-schemas only (B4), module `conformance` with the suite's items under their current names
- ⬜ `crates/candler-harness/Cargo.toml` has no `[features]` `conformance`; `crates/candler-harness/src/conformance.rs` is gone; B1 and B2 over `crates/candler-harness` return 0 hits
- ⬜ B6: pattern `candler_harness::conformance` over `crates` returns 0 hits; `candler_test_driver` carries the users (baseline 3 files/4 uses)
- ⬜ B5: pattern `candler_test_driver` over the product `src` set returns 0 hits
- ⬜ `release-plz.toml` has a `release = false`, `changelog_update = false` entry for `candler-test-driver`
- ⬜ `cargo nextest run -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode --test it --no-tests=fail -E 'test(/conformance/)'` passes with the same test count as on the base (both counts in the report)
- ⬜ `cargo clippy -p candler-test-driver -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode --all-targets -- -D warnings` and the Linux-target check pass
**References**: [R04 §Verified facts F3; §Proposed state](../../__reports__/test_suite_review/04-architecture_interlude_v0.md); `crates/candler-harness/src/{conformance.rs,lib.rs}`; `crates/candler-harness/tests/it/{conformance_shapes.rs,support/mod.rs}`; both drivers' `tests/it/conformance.rs`
**Reuses**: the suite as it is
**Removes**: the `conformance` feature, `src/conformance.rs`, the feature's `cfg` lines in candler-harness
**Verifier**: none; merge on report.

Scope boundary: the harness crates only. Root `Cargo.toml`, `Cargo.lock` and `release-plz.toml` are shared with `test_std_and_core`: keep your edits there to the lines of your crate, and leave conflicts to the coordinator.

## Step 1: Move the suite
**Goal**: The suite and its users move to `candler-test-driver` in one change.
**Implementation Logic**:
Build the colgrep index on your worktree. Check that `conformance.rs` uses only candler-harness's public API and candler-schemas without the feature (R04 F3); report any other need as a spec defect. Create the crate, `git mv` the file into `src/conformance.rs` behind a `lib.rs` with a Grit crate doc stating its boundary, drop the feature and its `cfg` lines, and point the three test crates' dev-dependencies and imports at it. The commit removes a public feature of candler-harness: it carries a `BREAKING CHANGE:` footer.
**Deliverables**: `crates/candler-test-driver/{Cargo.toml,src/lib.rs,src/conformance.rs}`; `crates/candler-harness/{Cargo.toml,src/lib.rs,tests/it/}`; the two driver crates' `Cargo.toml` and `tests/it/conformance.rs`; root `Cargo.toml`; `release-plz.toml`; `__reports__/test_suite_review/leaves/test_driver_v0.md` (the B1/B2/B4/B5/B6 hit lists and the test counts)
**Consistency Checks**: the nextest and clippy commands of the Success Gates (expected: PASS)
**Commit**: `refactor(test-suite): move driver conformance into candler-test-driver`
