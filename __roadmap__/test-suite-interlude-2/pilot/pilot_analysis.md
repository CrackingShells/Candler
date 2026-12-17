# Pilot: classify the analysis group

**Goal**: a library user or surface calling `analyze` sees exactly the `analysis` items the criterion makes API, each documented, while every statistics step behind them is private and still guarded (critical: this narrows public API and moves guards)
**Estimate**: Sonnet, $12, cap $18. At the cap, stop, commit what is green, and list the rows left in the leaf report. Builds use the shared target dir the campaign README names; the close leaf removes it.
**Branch**: `test/pub-class-analysis`, worktree from `test/pub-classification` after the foundation merge
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/pub-class-foundation HEAD` succeeds
- [ ] The criterion subsection "What a crate exposes" is in `__design__/architecture.md` on the base
**Success Gates**:
- ⬜ Every `pub` item of `crates/candler-core/src/analysis/` whose only users outside its module are tests, re-derived on the tip, has a row in the leaf report: item, verdict (API or internal), the criterion clause it rests on (C1–C4, or the internal definition), route (A, B or none for API), and the coordinator's adjudication. The 6 items named in docs (`blocking::{Design,Stratum}`, `holm::rejected`, `newcombe::Difference`, `splitmix::SplitMix64`, `tally::Rate`) have rows too.
- ⬜ No row is kept `pub` without a clause; no verdict cites a caller count or test convenience
- ⬜ Each API row has a doc comment saying what a consumer uses it for; `crates/candler-core/README.md` §Public modules has an `analysis` row
- ⬜ Each internal row is private (`pub(crate)`, `pub(super)` or private) on the tip and was `pub` on the base; `cargo check --workspace --all-targets` passes, so the CLI and the binary's tests reach no narrowed item
- ⬜ Every guard moved (route A) or rewritten (route B) keeps its `Guards:`, `Oracle:` and `Bite:` lines and was seen red once under its Bite; the report lists each guard, its route and the mutation that turned it red
- ⬜ A helper that two moved guards need lives in `src/test_support/`, shaped like the foundation's; none is written twice
- ⬜ `cargo nextest run -p candler-core -E 'test(/analysis::/) | (binary(it) & test(/guard_stats|guard_analysis|guard_known_truth/))'` passes, and the same filter on the base selected 1 lib test and 57 `it` tests (G9): the report gives the tip's counts and names each difference
- ⬜ `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc -p candler-core --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` pass
**References**: [R05 §Contracts & Invariants; §Rulings Q2](../../../__reports__/test_suite_review/05-architecture_pub_classification_v0.md) — the criterion, routes and invariants; `__design__/architecture.md` "What a crate exposes" — the criterion as written by the foundation; `__design__/architecture.md` §Analysis statistics and §Operation API (`analyze`) — what a consumer of analysis gets; [pub_inventory_v0](../../../__reports__/test_suite_review/leaves/pub_inventory_v0.md) — the starting list, not the authority; `__reports__/test_suite_review/leaves/pub_class_foundation_v0.md` — the test-support shape
**Reuses**: `src/test_support/`, `candler_test_core::fixtures::analysis`, `candler-test-std`
**Removes**: the `pub` of each internal `analysis` item
**Verifier**: one `spec-verifier` (Sonnet) pass, $2, told to assume something is wrong. Attack targets: (a) an item made private that a consumer needs under the criterion (read `analyze`'s result and the CLI's `analyze` verb, not the call sites); (b) a moved or rewritten guard that lost its Bite (re-run its mutation); (c) a helper written twice, or outside `test_support` when two guards need it. Nothing wider.

Scope boundary: the `analysis` module, its guards, `fixtures::analysis` where a narrowed item breaks it, and the README row. Other modules' rows, unused `pub` items and candler-schemas are out of scope; a row whose verdict needs another module changed is reported, not done.

## Step 1: Classify (joint 1)
**Goal**: The coordinator holds an adjudicated table before any code changes.
**Implementation Logic**:
Build the colgrep index on your worktree. Re-derive the group's rows on the tip: for each `pub` item under `src/analysis/`, find its users outside its module (colgrep, then the compiler: narrowing an item to `pub(crate)` locally and running `cargo check --workspace --all-targets` lists the real users; revert after). Keep the rows whose only outside users are tests, plus the 6 doc-named items. For each, decide by the criterion only: is it the `analyze` operation's input, result, record or error (C1), a documented entry point (C2), an extension point (C3), or named in an API signature (C4)? Otherwise it is internal. For each internal item pick route B when the guard can drive `analyze` or a documented entry point and still observe the property, else route A. Send the table to the coordinator with `SendMessage` and stop until it answers; doubts go to Eliott through the coordinator.
**Deliverables**: the classification table, sent to the coordinator and kept as the first section of `__reports__/test_suite_review/leaves/pub_class_analysis_v0.md`
**Consistency Checks**: the table has a row for each re-derived item and each doc-named item, and no empty clause cell (expected: PASS)
**Commit**: `reports(test-suite): classify the test-only pub items of analysis`

## Step 2: Narrow, document and move (joint 2)
**Goal**: The adjudicated verdicts are in the code and every guard still bites.
**Implementation Logic**:
Apply the adjudicated table only. Narrow each internal item to the smallest visibility its in-crate users need. Move each route A guard into a sibling `tests.rs` of the module it guards, reached by one `#[cfg(test)] mod tests;` line, using `test_support` for shared helpers; rewrite each route B guard to go through `analyze` or the entry point and keep it under `tests/it/`. Run each moved guard by its own filter, mutate the product line its `Bite:` names, see it fail, revert, see it pass; record each. Add the doc comments for the API rows and the `analysis` row of the core README. The narrowing commit carries a `BREAKING CHANGE:` footer listing the items made private. Finish the leaf report: table, guards with routes and red runs, filter counts tip vs base, files touched, spend.
**Deliverables**: `crates/candler-core/src/analysis/*.rs` and their new `tests.rs` files; the rewritten guards under `crates/candler-core/tests/it/`; additions to `crates/candler-core/src/test_support/`; `crates/candler-test-core/src/fixtures/analysis.rs` (only if a narrowed item breaks it); `crates/candler-core/README.md` (`analysis` row); `__reports__/test_suite_review/leaves/pub_class_analysis_v0.md`
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/analysis::/) | (binary(it) & test(/guard_stats|guard_analysis|guard_known_truth/))'` (expected: PASS); `cargo nextest run -p candler -E 'test(/guard_analyze/)'` (expected: PASS); `cargo clippy --workspace --all-targets -- -D warnings` (expected: PASS)
**Commit**: `refactor(test-suite): keep only the API of analysis public`
