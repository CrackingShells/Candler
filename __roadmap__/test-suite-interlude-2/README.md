# Test-suite interlude 2: test-only `pub` items classified by design

## Context
The first interlude (`__roadmap__/test-suite-interlude/`, done and frozen) landed by #95 (`6e3e8cc4`). It left about 517 candler-core `pub` items, plus 16 in candler-harness and the two drivers, whose only users outside their module are tests under `tests/` ([pub_inventory_v0](../../__reports__/test_suite_review/leaves/pub_inventory_v0.md)). A first attempt narrowed them by caller count, projected 10× its budget and was dropped from history: a count cannot tell a test hook from API no consumer calls yet (`EffortLevel::from_text`). [R05](../../__reports__/test_suite_review/05-architecture_pub_classification_v0.md) is the design this roadmap implements: its verified facts (G1–G11), criterion (C1–C4, I1–I7), test-support contract (T1–T4), risk register and the two decisions surfaced for their owner. This round runs before campaign 2 ([R03](../../__reports__/test_suite_review/03-knowledge_transfer_campaign1_v0.md)), whose plan it does not touch.
**Rulings** (Eliott, 2026-12-17, plan approval):
- Q1: the criterion measures against the design target: the operations of architecture §Operation API with their inputs, records and errors, the module entry points the core README and architecture.md document, the traits a consumer implements, and the types those signatures name. Today's set of `pub` modules is not the target, so verdicts survive M7b.
- Q2: the pilot group is `analysis` (55 test-only rows, plus 6 named in docs to confirm). Its caveat: it under-measures the Docker-heavy `isolation` groups; the close leaf says whether those need their own pilot.
- The round stays small: a foundation, one pilot, a close. The later campaign that classifies the other groups is shaped by the close leaf, not planned here.
- Everything lands as one PR from `test/pub-classification`, so it costs one minor release of the core line; narrowing commits carry a `BREAKING CHANGE:` footer.
**The criterion** (R05 §Contracts; the foundation writes it into architecture.md §Workspace). API: an operation, its input, result/record or error (C1); a documented module entry point (C2); an extension point a consumer implements (C3); a type in an API item's signature (C4). Internal: a step of how core carries out an operation. Tests are not consumers. An internal item's guard moves beside the code (route A) or drives a consumer path (route B, preferred where one exists), keeps its Guard/Oracle/Bite and is seen red once. A doubt goes to the coordinator, then Eliott; never `pub` "to be safe".
**Order.** Depth 0 writes the criterion and builds `crates/candler-core/src/test_support/`. Depth 1 (`pilot/`) classifies and moves the `analysis` group in two joints: a classification table the coordinator adjudicates, then code. Depth 2 (`pilot/close/`) measures the cost per row and per route and shapes the later campaign.
**Ownership.** One leaf per depth, so no two leaves run at once.
| Depth | Leaf | Files it owns |
|:--|:--|:--|
| 0 | `foundation` | `__design__/architecture.md` §Workspace, `AGENTS.md` §Tests (one sentence), `crates/candler-core/src/lib.rs` (the `test_support` and `extern crate self` lines), `crates/candler-core/src/test_support/`, `src/jobs/orchestrate/controls/tests.rs`, the include lines of `crates/candler-core/tests/it/support/{gateway.rs,test_image.rs}` and of `crates/candler-test-core/src/` if the probe holds |
| 1 | `pilot_analysis` | `crates/candler-core/src/analysis/`, its `tests.rs` files, `crates/candler-core/tests/it/{guard_stats*.rs,guard_analysis_*.rs,guard_known_truth.rs}`, `crates/candler/tests/it/guard_analyze.rs` (only if a narrowed item breaks it), `crates/candler-test-core/src/fixtures/analysis.rs`, additions to `src/test_support/`, the `analysis` row of `crates/candler-core/README.md` §Public modules |
| 2 | `close` | `__reports__/test_suite_review/leaves/pub_class_close_v0.md`, `__reports__/test_suite_review/README.md`, the PR body |
**Every brief carries** (the coordinator pastes it; subagents inherit no frugality by default):
- You are not alone: disk, CPU, Docker and quotas are shared with Eliott's work and other sessions.
- Model: Claude Sonnet 5, passed explicitly (`model: "sonnet"`).
- Your worktree off the integration branch `test/pub-classification`, on your leaf branch. One shared `CARGO_TARGET_DIR=$HOME/.cache/candler-interlude2-target` for the campaign, which the close leaf removes. Never export `TMPDIR` around sccache.
- colgrep: `index_build` on your worktree path, then path-scoped searches; trust first reads; spend calls on writing.
- Rust 1.99 via local `cargo`; nextest by filter on touched code only; `uv` for Python, no mamba env.
- Docker: remove only the ids you made; never `prune`, never stop the daemon.
- Commits are cog-valid (`type(scope): …` ≤ 72 chars; scope `test-suite`, or the owning product scope), passed with `-F`, ending with the session's trailer. Narrowing commits carry a `BREAKING CHANGE:` footer.
- Your own scratch subdirectory `<scratchpad>/<leaf>/`, named in the brief; it is the only thing you delete. Never clean the shared scratchpad.
- The criterion (R05 §Contracts) is the only basis for a verdict. Tests are not consumers.
- Report a spec defect; do not implement around it.
- At 1.5× your estimate, stop, commit what is green, and report what is left.

## Goal
The criterion is written down, one crate-internal test-support module exists with the duplicated Docker world folded onto it, every `analysis` row is classified API or internal with its guards still biting, and the later campaign is shaped from a measured cost.

## Pre-conditions
- [ ] `[cmd]` `git fetch && git merge-base --is-ancestor origin/main test/pub-classification` succeeds (checked at `7b2b9a52`, 2026-12-17)
- [ ] `[cmd]` R05 and this roadmap are committed on `test/pub-classification`
- [ ] Eliott has approved the plan (2026-12-17) and the start of execution

## Success Gates
- ✅ The criterion is in `__design__/architecture.md` §Workspace with its three worked examples, and `AGENTS.md` §Tests points to it
- ✅ `crates/candler-core/src/test_support/` exists under `#[cfg(test)]`, and `jobs/orchestrate/controls/tests.rs` no longer holds a copy of a helper `test_support` or `tests/it/support/` provides
- ✅ Every `analysis` row has a verdict, the clause it rests on and a route in `pilot_analysis`'s leaf report, and no row is kept `pub` without a clause
- ✅ Every moved or rewritten guard was seen red under its Bite, recorded in the owning leaf report
- ✅ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc -p candler-core --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` pass on the tip
- ✅ Gates and container-e2e are green on the PR, with the test count of main or each difference named in the PR body
- ✅ The close report gives the measured cost per row and per route, and the later campaign's shape

## Gotchas
- Shared target dir: `$HOME/.cache/candler-interlude2-target`, created by the foundation leaf's first build (planning made one to check the leaf filters, then removed it). Leaves are sequential, so one target serves all. At each new worktree, run `cargo clean -p candler-core -p candler-test-core -p candler` first: Cargo keys some build-script output on `CARGO_MANIFEST_DIR`, and a stale entry from another worktree can be reused. The close leaf removes the directory (leaf template convention 6 asks for a dir per leaf; the first interlude ruled one shared dir, and this campaign follows that ruling).
- container-e2e triggers on `crates/**`, so every leaf touches its path. Nothing is pushed until Eliott says so; the PR's container-e2e run is the one that counts (convention 5), and the foundation runs its Docker guard by hand.
- The trace-context guard (`jobs::orchestrate::controls::tests::trace_context_first_event_…`) is `#[ignore]` and in no CI filter (R05 G10). Adding it to `.config/nextest.toml` and `.config/e2e-guards.txt` is Eliott's decision, not this campaign's: no leaf edits those files.
- `EnvironmentStep` syncing into a half-built venv (R05 G11) is out of scope.
- The inventory's test-user column is stale for some modules (R05 G8). The pilot re-derives its rows on the tip; it does not trust the inventory's column.

## Status
```mermaid
graph TD
    foundation[Foundation: criterion and test-support module]:::inprogress
    pilot[Pilot]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `foundation.md` | 📄 Leaf Task | 🔄 In Progress |
| `pilot/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
