# Inputs: resolve, experiment, manifest

**Goal**: a library user or surface that resolves an experiment sees exactly the `resolve`, `experiment` and `manifest` items the criterion makes API, each documented, while the resolution steps behind them are private and still guarded (critical: this narrows public API and moves guards)
**Estimate**: Sonnet, $5, cap $7.5. At the cap, stop, commit what is green, and list the rows left in the leaf report. Builds use this worktree's own `target/`, with `RUSTC_WRAPPER=sccache` per command; the coordinator removes the worktree and its `target/` at the merge.
**Branch**: `test/pub-class-inputs`, worktree from `test/pub-classification` at the start of level 1
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/pub-classification HEAD` succeeds
- [ ] `[cmd]` `git -C <worktree> diff --quiet origin/main...HEAD -- .config/` succeeds
**Success Gates**:
- ⬜ Every `pub` item of `crates/candler-core/src/{resolve,experiment,manifest}/` whose only users outside its module are tests, re-derived on the base with the compiler, has a row in `__reports__/test_suite_review/leaves/pub_class_inputs_v0.md`: item, verdict (API or internal), the clause it rests on (C1–C4, or the internal definition), route (A, B, or none for API), the guards affected, and the coordinator's adjudication. The doc-named items (`resolve::paths::{Class,Kind}`, `resolve::steps::env::check`) have rows too
- ⬜ No row is kept `pub` without a clause; no verdict cites a caller count or test convenience
- ⬜ Each API row has a doc comment saying what a consumer uses it for; `crates/candler-core/README.md` §Public modules has a row for each module that keeps an API item
- ⬜ Each internal row is private (`pub(crate)`, `pub(super)` or private) on the tip and was `pub` on the base; `cargo check --workspace --all-targets` passes, so no surface or other crate's test reaches a narrowed item
- ⬜ Every guard moved (route A) or rewritten (route B) keeps its `Guards:`, `Oracle:` and `Bite:` lines and was seen red once under its Bite; the report lists each guard, its route and the mutation that turned it red. A route B guard reaches only items that stay API under C1–C3
- ⬜ Every real-Docker guard the leaf edited ran green once on Docker, under the campaign's Docker lock, with `--run-ignored only`; the report names each with its wall time. No real-Docker guard is moved, renamed or deleted, so `git diff test/pub-classification -- .config/` is empty
- ⬜ A helper that two moved guards need lives in `src/test_support/`, shaped like the foundation's; none is written twice
- ⬜ The filter the report names (every lib test of the leaf's modules and every `it` test that names a row) passes on the tip; the report gives its counts on the base and the tip and names each difference
- ⬜ `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc -p candler-core --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` pass
**References**: [R05 §Contracts & Invariants](../../__reports__/test_suite_review/05-architecture_pub_classification_v0.md) — the criterion, routes, invariants and the test-support contract; `__design__/architecture.md` §Workspace "What a crate exposes" and §Operation API — the criterion as written and what each operation's consumer gets; [pub_class_analysis_v0](../../__reports__/test_suite_review/leaves/pub_class_analysis_v0.md) — the pilot's method, table shape and guard routes; [pub_inventory_v0](../../__reports__/test_suite_review/leaves/pub_inventory_v0.md) — the starting list, not the authority
**Reuses**: `src/test_support/`, `tests/it/support/`, `candler-test-std`
**Removes**: the `pub` of each internal item of the group
**Verifier**: none; the coordinator adjudicates the table and checks the seam at the merge.

Rows: `resolve` (47 inventory rows: `steps` 24, `paths` 10, `preflight` 6, `layers` 3, `config` 2, `reference` 2), `experiment::budget` (4), `manifest::compare` (6), 57 in the inventory. Real Docker: two `resolve::steps` rows are named by `guard_container_e2e/egress_e2e.rs`. `resolve` is an operation of §Operation API (C1) and `Resolver` a documented entry point (C2). `resolve::paths` is named by tests of other crates: `crates/candler/tests/it/support/contract_pages/config_pages.rs`, `guard_driver_answers.rs`, and the two driver guards; those files are in scope where a narrowed item breaks them.

Scope boundary: the leaf's own `src/` groups, the tests that name its rows (in any crate), additions to `src/test_support/`, and its rows of the core README §Public modules. Rows of other groups, unused `pub` items, candler-schemas, the `Report` opacity (D1), `.config/nextest.toml`, `.config/e2e-guards.txt` and `__reports__/test_suite_review/03-*` are out of scope; a row whose verdict needs another group changed is reported, not done.

## Step 1: Classify (joint 1)
**Goal**: The coordinator holds a table to adjudicate before any code changes.
**Implementation Logic**:
Build the colgrep index on your worktree. Re-derive the rows on the base with the compiler as the oracle: narrow every `pub` item of the group to `pub(crate)` locally and run `RUSTC_WRAPPER=sccache cargo check --workspace --all-targets --keep-going`. Pass 1 lists the non-test users outside the module; restore those items (they are not rows). Pass 2 lists the items only tests reach (the rows), the `private_interfaces` warnings (C4 facts) and the `dead_code` warnings (items no production code calls). Revert. Decide each row by the criterion only: an operation's input, result, record or error (C1), a documented entry point (C2), an extension point a consumer implements (C3), a type an API signature names (C4); otherwise internal. For each internal row choose route B where a guard can drive an operation or entry point and still observe the property, else route A. Name the leaf's test filter and its base counts. Send the table to the coordinator with `SendMessage` and stop until it answers; doubts go to Eliott through the coordinator.
**Deliverables**: `__reports__/test_suite_review/leaves/pub_class_inputs_v0.md`, first section: the method as run, the table (item, kind, outside users, verdict, clause, route, guards, note), doubts set out below it, the guard routes and candidate `test_support` helpers, the filter and its base counts
**Consistency Checks**: the table has a row for each re-derived item and each doc-named item, and no empty clause cell (expected: PASS)
**Commit**: `reports(test-suite): classify the test-only pub items of inputs`

## Step 2: Narrow, document and move (joint 2)
**Goal**: The adjudicated verdicts are in the code and every guard still bites.
**Implementation Logic**:
Apply the adjudicated table only. Narrow each internal item to the smallest visibility its in-crate users need. Move each route A guard into a sibling `tests.rs` of the module it guards, reached by one `#[cfg(test)] mod tests;` line, using `test_support` for shared helpers; rewrite each route B guard to go through an operation or entry point and keep it under `tests/`. A real-Docker guard is never moved, renamed or deleted: only its setup may change, and it then runs once on Docker under the Docker lock. Run each moved or rewritten guard by its own filter, mutate the product line its `Bite:` names, see it fail, revert, see it pass; record each. Add the doc comments for the API rows and the README rows. The narrowing commit carries a `BREAKING CHANGE:` footer listing the items made private. Finish the leaf report: table, guards with routes and red runs, Docker runs, filter counts base and tip, files touched, deviations.
**Deliverables**: `crates/candler-core/src/{resolve,experiment,manifest}/` and their new `tests.rs` files; the rewritten guards under `tests/`; additions to `crates/candler-core/src/test_support/`; the README rows; `__reports__/test_suite_review/leaves/pub_class_inputs_v0.md`
**Consistency Checks**: the leaf's filter from the report, `RUSTC_WRAPPER=sccache cargo nextest run --workspace -E '<filter>'` (expected: PASS); `cargo clippy --workspace --all-targets -- -D warnings` (expected: PASS)
**Commit**: `refactor(test-suite): keep only the API of inputs public`
