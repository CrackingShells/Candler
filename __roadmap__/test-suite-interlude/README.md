# Test-suite interlude: test code out of the product crates

## Context
Campaign 1 (`__roadmap__/test-suite/`, done and frozen) landed by #92–#94. #92 had to make a semver break only because tuning constants and two `Measures` fields were `pub` for a test. Eliott's rule (2026-12-16): candler-core is the product core; anything that only helps run tests leaves it, and no item is `pub` only so a test can reach it. [R03 §"Interlude, then campaign 2"](../../__reports__/test_suite_review/03-knowledge_transfer_campaign1_v0.md) proposed items I.1–I.4. [R04](../../__reports__/test_suite_review/04-architecture_interlude_v0.md) checked them against main `7d487453`, and is the design this roadmap implements: its verified facts (F1–F12), crate layout, per-seam verdicts, signal-decision contract, S2/S3 design, risk register and **baseline boundary map (B1–B8)**.
**Rulings** (Eliott, 2026-12-16/17, plan approval):
- Test crates are named `candler-test-<scope>`, the scope being the one product layer the crate may depend on; modules name the role. `candler-test-std` (renamed from candler-testkit; `oracle`, `wait`), `candler-test-driver` (`conformance`), `candler-test-core` (`fixtures`, `fakes`). "Harness" is not used in a test-crate name. Renaming the product crates is out of scope.
- The harness `conformance` feature moves out into `candler-test-driver`.
- Test-only overrides are removed from product source, crate-private ones included: the signal guard and the sweeper become a pure decision over facts behind a thin OS reader; the guards of a private decision live in a sibling `tests.rs`.
- I.3 removes the items test-only by construction: the `test-support` feature, every item gated on it, test tooling outside `cfg(test)`. `pub` items whose only users outside their crate are tests are listed, and campaign 2 classifies them by design (revised 2026-12-17: a count of callers cannot tell a test hook from API only tests exercise yet). Items with no user are listed, not changed.
- Everything lands as one PR, so it costs one minor release of the core line; breaking commits carry a `BREAKING CHANGE:` footer.
**Order.** Depth 0 creates the three test crates (two parallel leaves). Depth 1 (`level1/`) removes or settles every product seam and takes the `pub` inventory, in parallel. Depth 2 (`level1/level2/`) deletes the `test-support` feature with every item gated on it and moves test tooling under `cfg(test)`. Depth 3 (`level1/level2/close/`) states the rule, re-runs the whole boundary map and writes the PR body.
**Ownership.** Siblings share no file unless the table says so; the coordinator checks again before each depth. Root `Cargo.toml`, `Cargo.lock` and `release-plz.toml` conflicts between siblings go to the coordinator.
| Depth | Leaf | Files it owns |
|:--|:--|:--|
| 0 | `test_std_and_core` | `crates/candler-testkit` → `crates/candler-test-std`; new `crates/candler-test-core`; `crates/candler-core/src/{testing,isolation/testing.rs}` (removed); `gateway.rs` leak scan; test imports in `crates/candler-core/tests`, `crates/candler/tests`, `crates/candler-harness-claude-code/tests` (testkit users only) |
| 0 | `test_driver` | new `crates/candler-test-driver`; `crates/candler-harness/src/{conformance.rs,lib.rs}`, `crates/candler-harness/Cargo.toml`; `crates/candler-harness*/tests/it/{conformance*.rs,support/}` and the driver crates' manifests (the `conformance` dev-dependency line only) |
| 1 | `signal_decision` | `crates/candler-core/src/supervise/signal.rs` (and a new `signal/` dir), `src/jobs/runtime/sweep.rs`; `tests/it/guard_signal.rs` |
| 1 | `supervisor_seams` | `src/supervise/mod.rs`, `src/isolation/{docker.rs,model.rs}`, `src/jobs/orchestrate/controls.rs`; the guards listed in R04 §Per-seam verdicts except guard_signal |
| 1 | `pub_inventory` | `__reports__/test_suite_review/leaves/pub_inventory_v0.md` only (read-only on code) |
| 2 | `narrow_core` | candler-core `src/` items gated on the feature, `crates/candler-core/Cargo.toml` (feature and self-dev-dependency), `crates/candler/Cargo.toml` (feature line) |
| 2 | `narrow_schemas_drivers` | test tooling in the `src/` of candler-schemas, candler-harness, both driver crates, candler |
| 3 | `rule_and_close` | `AGENTS.md` §Tests, `crates/candler-core/README.md`, `__reports__/test_suite_review/README.md`, the boundary-map record, the PR body |
**Every brief carries** (the coordinator pastes it; subagents inherit no frugality by default):
- You are not alone: disk, CPU, Docker and quotas are shared with Eliott's work and other sessions.
- Model: Claude Sonnet 5, passed explicitly.
- Your worktree off the integration branch `claude/test-suite-interlude-clean`; one shared `CARGO_TARGET_DIR` for the campaign, which the close leaf removes. Never export `TMPDIR` around sccache.
- colgrep: `index_build` on your worktree path, then path-scoped searches; trust first reads; spend calls on writing.
- Rust 1.99 via cargo; nextest by filter on touched code only; `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` before reporting.
- Docker: remove only the ids you made; never `prune`, never stop the daemon.
- Commits are cog-valid (`type(scope): …` ≤ 72 chars; scope `test-suite`, or the owning product scope), passed with `-F`, ending with the session's trailer.
- Your own scratch subdirectory, named in the brief; never clean the shared scratchpad.
- Your rows of the boundary map: run each search exactly as written, paste the raw hit lists into your leaf report, and re-check an empty result with a second query of another shape (semantic with no pattern, and pattern-only). Do not say done before the searches are recorded.
- Report a spec defect; do not implement around it.

## Goal
No test feature, test-gated item or test tooling outside `cfg(test)` is left in a product crate, every guard in `tests/` reaches shared support through a test crate named for its layer, and every `pub` item only tests use is listed for campaign 2.

## Pre-conditions
- [ ] `[cmd]` `git merge-base --is-ancestor 7d487453 claude/test-suite-interlude-clean` succeeds
- [ ] `[cmd]` R04 and this roadmap are committed on `claude/test-suite-interlude-clean`
- [ ] Eliott has approved the plan (2026-12-17) and the start of execution

## Success Gates
- ✅ Every row B1–B8 of R04's boundary map, re-run on the tip by the close leaf, shows its "Expected after" result; the record sits in `close/rule_and_close.md`'s leaf report next to the baseline
- ✅ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc --workspace --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` pass on the tip
- ✅ Gates and container-e2e are green on the PR, with the same number of tests as main or each difference named in the PR body
- ✅ Every guard R04 lists as losing access was seen red under its Bite after its rewrite, recorded in the owning leaf report
- ✅ One PR to main; its commits on main are the leaves' merges, breaking ones with a `BREAKING CHANGE:` footer

## Status
```mermaid
graph TD
    test_std_and_core[Test std and core crates]:::done
    test_driver[Test driver crate]:::done
    level1[Seams and inventory]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `test_std_and_core.md` | 📄 Leaf Task | ✅ Done |
| `test_driver.md` | 📄 Leaf Task | ✅ Done |
| `level1/` | 📁 Directory | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `test_std_and_core.md` | --- | 3 | Done. Branch `test/interlude-std-core`, merge f4fdf675. Ruling: the leak scan's base64 is an independent std-only encoder in `candler-test-std::oracle` (an oracle must not come from the code it checks, F6), with an RFC 4648 guard. AGENTS.md's three support paths renamed here; rule_and_close rewrites §Tests. B2/B5/B6 re-run by the coordinator: 0 old paths; test-std 33/36, test-core 62/110. |
| `test_driver.md` | --- | 1 | Done. Branch `test/interlude-driver`, merge a1304e0d. Ruling: four `_` arms over harness `#[non_exhaustive]` enums accepted (forced across crates; fail closed; `EXHAUSTIVE:` comments). Conformance tests 13 → 13. Coordinator fix ab41cb6c: `codes.toml` gains an `[internal]` row for `candler_test_driver::conformance::Failure` (append-only, old row kept), found red by the full run after depth 0. |
