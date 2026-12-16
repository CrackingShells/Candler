# Pub inventory

**Goal**: A list of every `pub` item of the product crates whose users outside its crate are tests only: the evidence campaign 2 classifies by design
**Estimate**: Sonnet, $3, cap $6. At the cap, stop, and report the crates done and the method's state for the rest.
**Branch**: `test/interlude-inventory`, worktree from `claude/test-suite-interlude-clean` after depth 0 (read-only on code)
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor claude/test-suite-interlude-clean HEAD` succeeds, and the base holds both depth-0 merges
- [ ] `[cmd]` `RUSTC_BOOTSTRAP=1 cargo rustdoc -p candler-harness --lib -- -Zunstable-options --output-format json` writes `$CARGO_TARGET_DIR/doc/candler_harness.json`
**Success Gates**:
- ⬜ `__reports__/test_suite_review/leaves/pub_inventory_v0.md` gives, per product crate (candler-core, candler-schemas, candler-harness, both drivers, candler), the count of `pub` items by class: used by product code outside the crate, test-only, unused, re-export, ambiguous
- ⬜ It holds a table of the test-only items: crate, path, kind, test users (files/uses), the visibility its crate-internal users would allow (`pub(crate)`, `pub(super)`, private, or none if no crate-internal user remains)
- ⬜ The list is confirmed by a compile probe: on a scratch branch, every listed item narrowed at once, `cargo check --workspace --lib --bins` passes; the probe branch is not merged and is deleted after
- ⬜ Ambiguous items (a name matched in more than one place) are resolved by hand for the listed items, and counted, not resolved, for the rest
- ⬜ No file outside `__reports__/` changes on the leaf branch
**References**: [R04 §Verified facts F7, F8; §Contracts (narrowing)](../../../__reports__/test_suite_review/04-architecture_interlude_v0.md); the rustdoc JSON format docs (`rustdoc-types`)
**Reuses**: rustdoc's JSON output on the pinned 1.99
**Removes**: nothing
**Verifier**: none; merge on report. Campaign 2 re-checks each row against its own tip before it rules on it.

Scope boundary: read-only. Matching 2,600 names is mechanical: a script in your scratch subdirectory may count uses with `COLGREP_BYPASS=1 rg` over `crates/*/src` and `crates/*/tests`, since colgrep cannot serve thousands of exact-name counts; use colgrep for the hand checks. The rustdoc JSON is built without the `test-support` feature.

## Step 1: Inventory and probe
**Goal**: The table, confirmed by the compiler.
**Implementation Logic**:
Build the rustdoc JSON of each product crate. Take each item's path and name; count users outside its crate in non-test code and in tests, matching qualified paths, imports and method calls on the item's type. Class each item. Narrow every listed item on a scratch branch and run the compile probe; drop from the list any item whose narrowing breaks a product target, and say why. Record the counts and the table.
**Deliverables**: `__reports__/test_suite_review/leaves/pub_inventory_v0.md`
**Consistency Checks**: `git diff --stat claude/test-suite-interlude-clean -- . ':!__reports__'` is empty (expected: PASS)
**Commit**: `reports(test-suite): inventory the test-only pub items`
