# Pub classification: the remaining groups

## Context
The second interlude (`__roadmap__/test-suite-interlude-2/`, done and frozen) wrote the criterion into `__design__/architecture.md` §Workspace "What a crate exposes", built `crates/candler-core/src/test_support/`, and classified `analysis` as a pilot for about $8.9 against $29 ([pub_class_close_v0](../../__reports__/test_suite_review/leaves/pub_class_close_v0.md)). This campaign classifies what is left: about 462 candler-core rows in 13 groups and the 16 rows of candler-harness, candler-harness-claude-code and candler-harness-opencode, by design, with the same criterion (C1–C4, I1–I7) and test-support contract (T1–T4) of [R05](../../__reports__/test_suite_review/05-architecture_pub_classification_v0.md). It runs on the same integration branch, before campaign 2 ([R03](../../__reports__/test_suite_review/03-knowledge_transfer_campaign1_v0.md)), whose plan it does not touch.
**Rulings** (Eliott, 2026-12-17):
- One version bump for the whole classification. Every leaf lands on `test/pub-classification` as a `--no-ff` merge; the branch goes to `main` as one PR at the very end, opened only when Eliott says so. Nothing is pushed before that.
- `origin/main` comes into the branch by a merge commit at each level, never a rebase of the integration branch and never a history rewrite; the touched filters re-run after each one.
- Commit types and footers stay honest: a narrowing is `refactor(test-suite): …` with a `BREAKING CHANGE:` footer. One bump comes from one merge, not from hiding the marker.
- The `Report` opacity (D1, internal by design) is not in this campaign: it is timed with M7b.
- Plan approval (2026-12-17) settled the shape below, including F1–F5.
**Facts that shaped the plan** (checked on `ef50f66e`, `origin/main` `7b2b9a52`):
- F1. `scripts/worktree.py` refuses a shared `CARGO_TARGET_DIR`: worktrees sharing a target write workspace members to the same artifact names, and a build there links a sibling worktree's code. With leaves in parallel, each worktree builds in its own `target/` (2.0 GB measured on the tip, 45 s cold with `RUSTC_WRAPPER=sccache`, 156 of 200 compiles served by sccache), removed at its merge. This replaces the close report's single shared dir.
- F2. Real-Docker guards (`tests/it/guard_container_e2e/*`, `candler`'s `guard_cli_e2e`) name test-only items of `isolation`, but also of `supervise`, `runner::exec`, `jobs`, `resolve::steps`, `store` and `frames`. Their serial group builds and removes shared images, so real-Docker runs take the campaign's Docker lock (Gotchas).
- F3. `.config/e2e-guards.txt` is the exact listing the Gates job compares; it and `.config/nextest.toml` are Eliott's. A guard moved into the lib binary leaves every CI filter (R05 G10). Amended by A1 after Eliott's D2 ruling ("Move into crate", 2026-12-17): a guard that builds internal items by hand may move into the lib binary, a real-Docker one under `<module>::tests::e2e`, still `#[ignore]`. No leaf edits `.config/` or `.github/`; each writes the CI edits Eliott must make into its report, and the close merges them into the PR body.
- F4. Some test files name rows of many groups (`guard_refusal_codes.rs`, `guard_declared_inputs.rs`, `guard_egress_proxy.rs`, `guard_session.rs`, `support/{session_rig,job_orchestrate,wiring,harness_facts}.rs`, `guard_container_e2e/create_e2e.rs`), as do the core README §Public modules and `src/test_support/mod.rs`. Leaves own disjoint `src/` groups; in a shared test file a leaf edits only the tests that name its rows; the coordinator settles conflicts at the merge. A route B guard reaches only items that stay API under C1–C3, which no leaf narrows.
- F5. Since the inventory (`f8c5d499`), `supervise` (4 commits), `jobs` (5) and `isolation` (1) changed; no other group did. Each leaf re-derives its rows with the compiler; inventory counts size the leaves only.
**Order.** Depth 0 (this directory): `inputs`, `data` and the `isolation_container` pilot, three at once. Depth 1 (`second/`): `evaluation_harness`, `supervise`, `jobs`. Depth 2 (`second/third/`): `runner`, `isolation_gateway`, `isolation_model_image`, re-sized from the pilot first. Depth 3 (`second/third/fourth/`, A1): `rigs`, which rewrites the `tests/it` job rigs and narrows the items every leaf held for them. Depth 4 (`second/third/fourth/close/`): the coordinator's close.
**Ownership.**
| Depth | Leaf | `src/` it owns |
|:--|:--|:--|
| 0 | `inputs` | `crates/candler-core/src/{resolve,experiment,manifest}/` |
| 0 | `data` | `crates/candler-core/src/{store,import,frames,trace}/`, `src/tree.rs` |
| 0 | `isolation_container` | `crates/candler-core/src/isolation/container/` |
| 1 | `evaluation_harness` | `crates/candler-core/src/evaluation/`, `crates/candler-harness*/src/` |
| 1 | `supervise` | `crates/candler-core/src/supervise/` |
| 1 | `jobs` | `crates/candler-core/src/jobs/` |
| 2 | `runner` | `crates/candler-core/src/runner/` |
| 2 | `isolation_gateway` | `crates/candler-core/src/isolation/{gateway,docker,control}.rs` |
| 2 | `isolation_model_image` | `crates/candler-core/src/isolation/{model,image,mod}.rs` |
| 3 | `rigs` (A1) | `crates/candler-core/tests/it/support/{job_orchestrate,wiring,harness_facts,run_plan,job_store,gateway}.rs` and the guards built on them, `candler`'s `guard_cli_e2e` setup, and every item a leaf held "held: rigs" |
| 4 | `close` | `__reports__/test_suite_review/leaves/pub_class_campaign_close_v0.md`, `__reports__/test_suite_review/README.md` |
Each leaf also edits the tests that name its rows (any crate), adds to `src/test_support/`, and writes its rows of the core README §Public modules and its report `__reports__/test_suite_review/leaves/pub_class_<leaf>_v0.md`.
**Per leaf, as in the pilot.** Joint 1: re-derive the rows with the compiler, write the table, send it to the coordinator and stop. The coordinator adjudicates; a doubt the criterion does not decide goes to Eliott. Joint 2 (the same agent): narrow, document, move or rewrite the guards, each seen red once. One verifier pass on the risky leaves (every leaf with real-Docker guards). The coordinator rebases the leaf branch onto the integration tip, merges `--no-ff`, and runs `cargo check --workspace --all-targets` and the leaf's filter on the tip.
**Every brief carries** (the coordinator pastes it; subagents inherit no frugality by default):
- You are not alone: disk, CPU, Docker and quotas are shared with Eliott's work and other sessions.
- Model: Claude Sonnet 5.5, passed explicitly (`model: "sonnet"`).
- Your worktree off `test/pub-classification`, on your leaf branch, with its own `target/`. Every cargo command runs with `RUSTC_WRAPPER=sccache`; never export `TMPDIR` around it.
- colgrep: `index_build` on your worktree path, then path-scoped searches; trust first reads; spend calls on writing.
- Rust 1.99 via local `cargo`; nextest by filter on touched code only; `uv` for Python.
- Docker: real-Docker runs only under the campaign's Docker lock; remove only the ids you made; never `prune`, never stop the daemon.
- A guard that builds internals by hand may move into the lib (A1); a real-Docker one goes under `<module>::tests::e2e`, runs green, red, green under the lock, and its CI edits go in the report. Never touch `.config/`, `.github/` or `__reports__/test_suite_review/03-*`. Guards on the `tests/it` job rigs are held for `rigs`.
- Spend is measured from the transcript by the coordinator, who gives the figure at each joint; usage-note tokens are context size, not spend.
- Commits are cog-valid (`type(scope): …` ≤ 72 chars, scope `test-suite`), passed with `-F`, ending with the session's trailer. Narrowing commits carry a `BREAKING CHANGE:` footer.
- Your own scratch subdirectory `<scratchpad>/<leaf>/`, named in the brief; it is the only thing you delete.
- The criterion is the only basis for a verdict. Tests are not consumers.
- Report a spec defect; do not implement around it.
- At 1.5× your estimate, stop, commit what is green, and report what is left.

## Goal
Every remaining test-only `pub` item of candler-core and the harness crates is API (documented) or internal (private, its guard beside the code or on a consumer path), every moved guard still bites, and the whole classification is ready to reach `main` as one PR.

## Pre-conditions
- [x] `[cmd]` `git fetch && git merge-base --is-ancestor origin/main test/pub-classification` succeeds (checked at `7b2b9a52`, 2026-12-17)
- [x] Eliott has approved the plan (2026-12-17)
- [x] `[cmd]` this roadmap is committed on `test/pub-classification`

## Success Gates
- ✅ Every remaining row has a verdict, the clause it rests on and a guard route in its leaf report, adjudicated by the coordinator; no row is kept `pub` without a clause
- ✅ Every moved or rewritten guard was seen red under its Bite, recorded in its leaf report; every edited real-Docker guard ran green on Docker under the lock, and every moved one also red under its Bite
- ✅ `git diff origin/main test/pub-classification -- .config/ .github/` is empty
- ✅ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` pass on the tip
- ✅ One full `cargo nextest run --workspace` passes on the tip, and one `--run-ignored only` run of the e2e filter of `.config/e2e-guards.txt` and of the lib `tests::e2e` modules passes under the Docker lock
- ✅ A PR body for the whole branch (interlude 2 and this campaign) is drafted in the close report, speaking from outside, title ≤ 66 characters; nothing is pushed

## Gotchas
- **Docker lock.** Before any `--run-ignored` run of a real-Docker guard: `until mkdir "$HOME/.cache/candler-pubclass-docker.lock" 2>/dev/null; do sleep 30; done`, then run, then `rmdir "$HOME/.cache/candler-pubclass-docker.lock"` (also on failure). A lock older than two hours with no live leaf is the coordinator's to clear. Scratch roots for Docker go under `$HOME`, not `/private/tmp`.
- **Target dirs.** Each worktree's own `target/` (F1). The coordinator removes the worktree, its `target/` and the leaf branch at each merge. `scripts/worktree.py` warns that sccache is not the machine's rustc wrapper: that is Eliott's call, so the briefs set it per command.
- **Merges of `origin/main`.** At each level close: `git fetch`; if `origin/main` moved, `git merge --no-ff origin/main` into the integration branch, then `cargo check --workspace --all-targets` and the filters of every merged leaf.
- **Shared test files** (F4): the coordinator merges in the order the leaves finish and resolves conflicts there; it re-runs the second leaf's filter after resolving.
- The trace-context guard is in no CI filter (R05 G10), and `EnvironmentStep` syncs into a half-built venv (R05 G11): both are their owners' decisions; no leaf changes them.
- The `Report` opacity (D1) is out of scope. Unused `pub` items (no outside user at all) are in scope since level 1: a `pub` item with no clause is narrowed (A1).
- A test file that uses a harness driver crate cannot move into candler-core's lib: the driver links a second `candler_core`, so the T4 include does not reach it. Such a guard goes route B or waits for `rigs`.
- Red runs: restore a mutation from a copy and `touch` the file (cargo can keep a stale mutated build); never revert with a name-based `git checkout`, which also reverts uncommitted work.

## Status
```mermaid
graph TD
    inputs[Inputs: resolve, experiment, manifest]:::done
    data[Data: store, import, frames, tree, trace]:::done
    isolation_container[Isolation pilot: container]:::done
    second[Second level]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `inputs.md` | 📄 Leaf Task | ✅ Done |
| `data.md` | 📄 Leaf Task | ✅ Done |
| `isolation_container.md` | 📄 Leaf Task | ✅ Done |
| `second/` | 📁 Directory | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A1 | 2026-12-18 | `__reports__/test_suite_review/leaves/pub_class_amendment_a1_v0.md` | ["second/third/fourth/", "second/third/fourth/rigs.md"] | Level 1 found guards built on the tests/it job rigs that no single leaf can route, and Eliott's D2 ruling let e2e guards move into the lib: adds the rigs leaf, sweeps the open gates, re-sizes the isolation leaves |
| A2 | 2026-12-18 | `__reports__/test_suite_review/leaves/pub_class_rigs_v0.md` | [] | The rigs map showed that driver crates depend on candler-harness only, so driver-naming guards may move into the lib, and that the harness crates' tests reach up into candler-core; Eliott chose the full scope: three agents, the harness crates lose candler-core as a dev-dependency, D-R1/2/4/6/7 ruled |
| A3 | 2026-12-18 | Eliott, in the coordinating session | [] | Eliott lifted the rule that left the CI files to him: the coordinator makes the CI edit at the close, once every guard move is known (leaves still never touch CI files); the close's CI gates are reworded from an untouched `.config/` and an edit list to an edit the Gates job's listing step accepts |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
