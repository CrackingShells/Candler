# Narrow core

**Goal**: candler-core holds no item test-only by construction: the `test-support` feature, core's dev-dependency on itself and every item gated on the feature or on `cfg(any(test, feature))` are gone (critical: this is the release break, and a moved guard can lose its Bite)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit what is green, and list the items left.
**Branch**: `test/interlude-narrow-core`, worktree from `claude/test-suite-interlude-clean` after depth 1
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor claude/test-suite-interlude-clean HEAD` succeeds, and the base holds every depth-1 merge
- [ ] The coordinator has listed the items still gated on the feature on the tip
**Success Gates**:
- ⬜ `crates/candler-core/Cargo.toml` has no `[features]` `test-support` and no `candler-core` dev-dependency; `crates/candler/Cargo.toml` names no `test-support`
- ⬜ B1 over `crates` returns 0 hits, re-checked with a semantic query "code compiled only for tests outside a cfg(test) module"
- ⬜ The gated items `supervisor_seams` and `signal_decision` left for depth 2 (`signal_all`, `Signaller`, the visibility of `supervise::signal`, `DockerControlRunner::run_in`) follow their verdicts; `supervise::signal` is `pub(crate)` unless a verdict says otherwise
- ⬜ A guard that used a gated item goes through a public path, or moves beside its code in a `#[cfg(test)]` module with its support; it keeps its Oracle and Bite and was seen red once; the report lists each one
- ⬜ B7 for candler-core: no item gated on a test feature is public
- ⬜ `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc -p candler-core --no-deps` and the Linux-target check pass; the tests of every file touched pass, each by its own filter (listed in the report)
**References**: [R04 §Contracts (narrowing); §Per-seam verdicts](../../../../__reports__/test_suite_review/04-architecture_interlude_v0.md); `__reports__/test_suite_review/leaves/{pub_inventory_v0,supervisor_seams_v0,signal_decision_v0}.md`; [AGENTS.md](../../../../AGENTS.md) "every consumer through the API"
**Reuses**: the producers `candler-test-core` already wraps
**Removes**: the `test-support` feature; core's self-dev-dependency; the gated items' `pub`
**Verifier**: one `spec-verifier` (Sonnet) pass. Attack targets: a moved guard that lost its Bite; a change that widened something else to compensate; a `cfg(feature = "test-support")` or self-dev-dependency left under another name; an ordinary `pub` item narrowed (out of scope: campaign 2 classifies those by design).

Scope boundary: candler-core's items gated on the feature, its manifest and candler's manifest line. Ordinary `pub` items whose only users are tests stay as they are; the inventory lists them. The other crates belong to `narrow_schemas_drivers`.

## Step 1: Remove the feature and its gated items
**Goal**: Nothing in candler-core is compiled for tests outside `cfg(test)`.
**Implementation Logic**:
Build the colgrep index on your worktree. Re-check each gated item against the tip; make it crate-internal or delete it, as its verdict says; move or rebuild its test users, seeing each moved guard red once. Then delete the feature, its remaining `cfg` lines and the self-dev-dependency. The commit narrows public API: it carries a `BREAKING CHANGE:` footer.
**Deliverables**: the candler-core `src/` files that hold gated items; `crates/candler-core/Cargo.toml`; `crates/candler/Cargo.toml`; the moved guards; `__reports__/test_suite_review/leaves/narrow_core_v0.md` (items done, red runs, B1/B7 hits)
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: PASS); `cargo tree -p candler-core -e dev | grep -c 'candler-core'` prints 1 (expected: PASS)
**Commit**: `refactor(test-suite): drop core's test-support feature and gated items`
