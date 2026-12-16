# Narrow schemas and drivers

**Goal**: No test tooling is compiled into candler-schemas, candler-harness, the two driver crates or candler outside `cfg(test)`
**Estimate**: Sonnet, $4, cap $8. At the cap, stop, commit what is green, and list the items left.
**Branch**: `test/interlude-narrow-rest`, worktree from `claude/test-suite-interlude-clean` after depth 1
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor claude/test-suite-interlude-clean HEAD` succeeds, and the base holds every depth-1 merge
**Success Gates**:
- ⬜ Every item of these crates that exists only for a test run (the schema drift check, its bless switch and its error) sits in a `#[cfg(test)]` module of its crate, or is kept with a recorded reason in the leaf report
- ⬜ B7 for these crates: no test tooling is public; the inventory's rows for these crates stay public, listed for campaign 2
- ⬜ A guard that used a moved item still runs it, keeps its Oracle and Bite, and was seen red once; the report lists each one
- ⬜ A change in candler-schemas is committed with scope `schemas` and a `BREAKING CHANGE:` footer, so its own release line bumps; the others with their crate's scope
- ⬜ `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc --workspace --no-deps` and the Linux-target check pass; the tests of every file touched pass, each by its own filter (listed in the report)
**References**: [R04 §Contracts (narrowing); §Verified facts F7](../../../../__reports__/test_suite_review/04-architecture_interlude_v0.md); `__reports__/test_suite_review/leaves/pub_inventory_v0.md`; `release-plz.toml` (the schemas line)
**Reuses**: the crates' own test modules
**Removes**: the moved tooling's `pub`
**Verifier**: none; merge on report. The coordinator re-runs B7 for these crates before the merge.

Scope boundary: test tooling in these crates' `src/`. candler-schemas is the wire contract plugins pin: its constructors, builders, readers and validators are its API whether or not this repository calls them. candler-core belongs to `narrow_core`; a row that needs a core change is reported.

## Step 1: Move the tooling
**Goal**: The tooling only tests run is compiled only for tests.
**Implementation Logic**:
Build the colgrep index on your worktree. Find each item of these crates that exists only for a test run; move it, with the guards that use it, into a `#[cfg(test)]` module of its crate, seeing each moved guard red once. One commit per crate, with that crate's scope and a `BREAKING CHANGE:` footer; the schemas one is given below.
**Deliverables**: the `src/` files that hold the tooling; the moved guards; `__reports__/test_suite_review/leaves/narrow_schemas_drivers_v0.md`
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: PASS)
**Commit**: `refactor(schemas): move schema tooling and guards into the crate`
