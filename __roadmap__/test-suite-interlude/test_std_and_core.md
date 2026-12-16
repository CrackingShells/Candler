# Test std and core crates

**Goal**: `candler-test-std` (renamed from candler-testkit) and `candler-test-core` hold every test helper that lived in candler-core, and no guard reaches a `testing` module of a product crate (critical: every later leaf and campaign 2 build on these homes, and a helper left behind keeps test code in the product)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit what compiles with every migrated caller passing, and list in the leaf report the items and callers left.
**Branch**: `test/interlude-std-core`, worktree from `claude/test-suite-interlude-clean`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor claude/test-suite-interlude-clean HEAD` succeeds
- [ ] `[cmd]` `echo $CARGO_TARGET_DIR` prints the campaign's shared target directory
**Success Gates**:
- ⬜ `crates/candler-test-std` exists: package `candler-test-std`, `publish = false`, no dependency on any Candler crate (B4), modules `oracle` (the tree walks; the leak scan if step 1 finds it std-only) and `wait` (`until`, `poll`, `HANG`). `crates/candler-testkit` is gone.
- ⬜ `crates/candler-test-core` exists: package `candler-test-core`, `publish = false`, depending on candler-core and crates below it only (B4), modules `fixtures` (manifest, store, env, template, ids, analysis) and `fakes` (event sinks, `RecordingDocker`, `RecordingDestroyer`, `AllowlistDriver`, `FakeJobView`, `ProbingIsolation`)
- ⬜ B2 over the product `src` set: no hit in candler-core (the candler-harness hit belongs to `test_driver`)
- ⬜ B5: pattern `candler_test_` over the product `src` set, `cfg(test)` modules included, returns 0 hits, re-checked with a semantic query of another shape
- ⬜ B6: patterns `candler_testkit`, `candler_core::testing`, `isolation::testing` over `crates`, `Cargo.toml` and `release-plz.toml` return 0 hits; `candler_test_std` and `candler_test_core` carry the users (counts in the report, against the baseline 32/35, 61/96, 13/14)
- ⬜ `gateway::{Leak, LeakKind, assert_clean}` live in a test crate; pattern `cfg\(any\(test` over `crates/candler-core/src/isolation/gateway.rs` returns 0 hits
- ⬜ `release-plz.toml` has a `release = false`, `changelog_update = false` entry for each new crate, as candler-testkit had, and none for candler-testkit
- ⬜ B1 on the tip: the remaining `test-support` hits are only in the files R04 §Per-seam verdicts gives to depth 1 (`signal.rs`, `supervise/mod.rs`, `sweep.rs`, `docker.rs`, `controls.rs`, `model.rs`)
- ⬜ No guard's assertion changed: the diff of every test file touches `use` lines and setup only, and the report says so per file, or names the assertion and why
- ⬜ `cargo check --workspace --all-targets` and the Linux-target check pass; `cargo clippy -p candler-test-std -p candler-test-core -p candler-core -p candler --all-targets -- -D warnings` passes; `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_container_record::/) | test(/^guard_container_guard::/) | test(/^guard_container_run::/) | test(/^guard_container_stop::/) | test(/^guard_store::/) | test(/^guard_assert_clean::/) | test(/^guard_seams::/)'` passes. The coordinator runs the full suite once after the merge.
**References**: [R04 §Verified facts F1, F2, F6, F12; §Proposed state; §Baseline boundary map](../../__reports__/test_suite_review/04-architecture_interlude_v0.md) — the layout, the rule that keeps test-std std-only, the baseline hits; `crates/candler-core/src/testing/`, `src/isolation/testing.rs`, `src/isolation/gateway.rs:1346-1404`; `crates/candler-testkit/src/lib.rs`
**Reuses**: every item of both `testing` modules, unchanged in behaviour; the candler-testkit walks and waits
**Removes**: `crates/candler-core/src/testing/`, `src/isolation/testing.rs`, their `pub mod` lines, `crates/candler-testkit`
**Verifier**: none; merge on report. The coordinator checks B2, B5 and B6 itself before the merge.

Scope boundary: moving code and rewriting imports. A fake that cannot be written outside candler-core (it implements a trait whose signature names a non-public type, or calls a non-public fn) is reported in step 1, not solved by widening `pub`: the coordinator rules under the I.3 criterion. The seams behind `test-support` that are not in a `testing` module belong to depth 1: leave them.

## Step 1: Inventory and design check
**Goal**: Every item to move is listed with what it needs from candler-core, before anything moves.
**Implementation Logic**:
Build the colgrep index on your worktree. For each item of `candler_core::testing`, `isolation::testing` and `gateway::{Leak, LeakKind, assert_clean}`, list the candler-core paths it uses and whether each is `pub` without the feature. Check three design points and report them: no `#[cfg(test)]` code in any `src/` uses an item to move (if one does, that unit test moves with it or the item stays, and you report which); `assert_clean` needs no candler-core type (then it goes to `candler-test-std::oracle`, else to `candler-test-core::fakes`); the `unix` gate of `candler_core::testing` carries over to `candler-test-core`. A point that does not hold is a spec defect: report it and wait for the coordinator's go.
**Deliverables**: `__reports__/test_suite_review/leaves/test_std_and_core_v0.md` (the inventory, the three checks, the baseline B2/B5/B6 hits re-run on your worktree)
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(test-suite): inventory the moves to the test crates`

## Step 2: candler-test-std
**Goal**: candler-testkit becomes candler-test-std, with `oracle` and `wait` modules, and every user is migrated.
**Implementation Logic**:
`git mv crates/candler-testkit crates/candler-test-std`; rename the package and its workspace entry; split `lib.rs` into `oracle` and `wait` with Grit doc comments, keeping the std-only rule in the crate doc. Rewrite the 32 user files. Update `release-plz.toml`.
**Deliverables**: `crates/candler-test-std/{Cargo.toml,src/lib.rs,src/oracle.rs,src/wait.rs}`; root `Cargo.toml`; `release-plz.toml`; the migrated test files
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: PASS); `cargo clippy -p candler-test-std --all-targets -- -D warnings` (expected: PASS)
**Commit**: `test(test-suite): rename candler-testkit to candler-test-std`

## Step 3: candler-test-core
**Goal**: Both `testing` modules move into `candler-test-core::{fixtures, fakes}`, and the leak scan into its home.
**Implementation Logic**:
Create the crate with `publish = false`, a dependency on candler-core (no feature) and the crates the items need. Move the modules, keeping each item's name and signature; drop the `pub mod testing` lines and the `cfg(any(test, feature))` leak-scan items from candler-core. Add `candler-test-core` as a dev-dependency of candler-core and candler. Rewrite the user files (62 files use one or both modules). Update `release-plz.toml`. The commit removes `candler_core::testing` from the public API: it carries a `BREAKING CHANGE:` footer.
**Deliverables**: `crates/candler-test-core/{Cargo.toml,src/lib.rs,src/fixtures/,src/fakes/}`; `crates/candler-core/src/{lib.rs,isolation/mod.rs,isolation/gateway.rs}`; the manifests; the migrated test files
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: PASS); `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` (expected: PASS); the nextest filter of the Success Gates (expected: PASS)
**Commit**: `refactor(test-suite): move core test support into candler-test-core`
