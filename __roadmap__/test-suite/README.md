# Test suite, campaign 1: no wall-clock oracle, one support layer, the big costs cut

## Context
PR #90's container-e2e failed because the session controls' `verdict` subtracts two durations timed from different instants: `session.yielded_at_ms` counts from `SessionRun::prepare`, before the container exists, and `run.duration_ms` from `attempt_began`, after it. The close interval therefore reads short by the container's creation time, and a correct run was refused ("c2 closed 1989 ms after its last turn, not within 2000 to 3000 ms"). The review that followed ([R01](../../__reports__/test_suite_review/00-findings_suite_review_v0.md)) judged every test under the `designing-tests` rules, and measured the cost from CI:
- the default run takes 535 s wall, and 64 % of its test-seconds go to `guard_known_truth`;
- the container-e2e job takes about 9 min, 465 s of it serial guards;
- about a dozen sites assert on elapsed time or sleep to synchronise;
- test support assembles stored state by hand, and copies its helpers per file.
Eliott approved the plan on 2026-12-16 and cut it in two: this campaign, kept small, and a second one planned after it closes, from the backlog in [R02](../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md).
**What this campaign does.** It fixes the controls verdict, writes the suite's rules down, and lands one test-support foundation designed up front ([R03](../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md) §Contracts). On top of that foundation it does three things:
- removes the wall-clock oracles of the session runner and the stop ladder;
- splits the known-truth battery by layer;
- consolidates the e2e tier and its CI.
**Rulings** (2026-12-16, the plan's approval):
- "No timing tests" means no assertion on elapsed time and no sleep used as synchronisation. Hang deadlines (which hold no oracle and fire only on a real hang) and the product's own bounded waits stay.
- The controls window goes, with `least_yield_ms`, `CLOSE_TOLERANCE_MS` and `C1_JOB_MS`. `Measures` changes shape, so stored control records re-run once through the digest. There are no external users.
- Campaign 2 (the CLI surface, the config and refusal readers, schema tautologies, harness conformance, contract version blocks, doc Bites and labels, re-exec entries) is not started here.
**Order.** Depth 0:
- `suite_rules`, which the coordinator writes;
- `controls_verdict`, which lands in its own pull request as soon as it is verified, because every container-e2e run until then can refuse a correct control;
- `support_foundation`.
Depth 1 (`level1/`) uses the foundation and adds no helper outside it. Depth 2 measures and closes.
**Ownership.** Siblings share no file unless the table says so; the coordinator checks again before each depth.
| Depth | Leaf | Files it owns |
|:--|:--|:--|
| 0 | `suite_rules` | `AGENTS.md` (a new §Tests) |
| 0 | `controls_verdict` | `crates/candler-core/src/jobs/orchestrate/controls.rs`, any reader of `Measures` it forces, `crates/candler-core/tests/it/guard_controls.rs`, `__design__/architecture.md` §Session runner |
| 0 | `support_foundation` | the new `crates/candler-core/src/testing/` items behind `test-support` (manifest, store, env, fakes, ids), `crates/candler-testkit/src/lib.rs` (`until`), `crates/candler-core/tests/it/support/**`, `crates/candler/tests/it/support/**`, the 6 empty support modules (deleted), and every caller of a helper it replaces, migrated in the same leaf |
| 1 | `known_truth_layers` | `crates/candler-core/tests/it/guard_known_truth.rs`, `guard_stats.rs` (the two `t2_*`), `tests/vectors/stats/power.toml`; the analysis fixtures it shares (`Spec`, `manifest`, `record`) as a new `candler_core::testing` item, with the setup of `guard_analysis_report.rs` and `crates/candler/tests/it/guard_analyze.rs` migrated onto it |
| 1 | `session_timing` | `crates/candler-core/tests/it/guard_session.rs`, the session parts of `support/session_rig.rs` |
| 1 | `stop_timing` | `guard_wiring.rs`, `guard_container_record.rs`, `guard_supervise.rs`, `guard_engine.rs` (`e2_one_evaluator_slot…`), `guard_ingest.rs` (`i4_*`), `support/job_runtime.rs` (`all_gone`), `python/candler-evaluator/tests/test_guard_isolation.py`; the foundation's stop-side items it extends: `support/driver.rs` (a grace on `Graced`), `support/job_orchestrate.rs` and `support/wiring.rs` (a `Scenario` grace, a release writer, `Until::After` removed, a ceiling on the fake's release loop), `crates/candler-testkit/` (the `poll` doc and the crate description), `support/harness_facts.rs` (`digest_of` replaced by `testing::ids`) |
| 1 | `e2e_tier` | `crates/candler-core/tests/it/guard_container_e2e/**`, `crates/candler/tests/it/guard_cli_e2e/**`, `assets/docker/fakemodel/**`, `.github/workflows/{container-e2e,ci}.yml`, `.config/nextest.toml`, the new `.config/e2e-guards.txt` |
| 2 | `close/measure_and_transfer` | `__reports__/test_suite_review/`; nothing else |
The coordinator owns the shared hunks: the `mod` lines of `tests/it/main.rs` and `tests/it/support/mod.rs` when two leaves of one depth would touch them, and the merges.
**Branches and builds.** The campaign branch is `test/test-suite`, cut from `origin/main` (c69fff62 or later) after this roadmap merges. Each leaf has its own branch, named in its leaf file, in its own worktree made by `python3 scripts/worktree.py add <path> <branch> --base test/test-suite` and removed at its merge. `controls_verdict` alone is cut from `origin/main` and lands by its own pull request; the campaign branch then rebases onto `origin/main` (`git rebase --rebase-merges`, dropping its early merge of `fix/controls-verdict`), never merges it.
- Every build uses its worktree's own `target/`. `scripts/worktree.py` refuses a shared `CARGO_TARGET_DIR`: worktrees that share one reuse each other's test binaries, and `env!("CARGO_MANIFEST_DIR")` then names the wrong tree. The target goes with the worktree.
- `RUSTC_WRAPPER=sccache` is fine; never export `TMPDIR` around it.
- At most three builds run at once, and `df -h /System/Volumes/Data` is checked before each depth.
- Local `cargo` and `uv`; there is no conda or mamba environment.
- Docker: remove what you built by exact id, never prune or stop the daemon, and put Docker scratch roots under `$HOME`.
**Test runs are scoped, for latency.** A leaf runs only the test files or category it works on, with the filter its leaf file gives, for example `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_session::/)'`.
- It runs `cargo check --workspace --all-targets` after a public-type change.
- It runs `cargo fmt --check` and `cargo clippy -p <crate> --all-targets -- -D warnings` before its merge.
- It never runs the whole workspace suite: CI runs it on the pull request.
- The coordinator alone may run the full suite locally, and only where waiting for CI would cost more, such as after merging `support_foundation`.
- Container guards are `#[ignore]`d: a gate that names one runs it with `--run-ignored only`, and the output must list it as passed, not skipped.
**Conventions.**
- Each leaf that writes a test loads the `designing-tests` skill first.
- A changed guard is seen red under its named Bite before it passes, and carries a `Guards: / Oracle: / Bite:` doc comment.
- A removed guard's commit names the remaining guard that covers its fact, or says why the fact needs none.
- Rust follows Grit and the `rust-conventions` skill, and a `rust-conventions-reviewer` pass reads the Rust each leaf wrote.
- Source files say what is: no comment mentions a roadmap, a plan or the removed design.
- Leaf reports go to `__reports__/test_suite_review/leaves/<leaf>_v0.md`, and verifier reports to `__reports__/test_suite_review/reviews/<leaf>_v0.md`.
**Execution model.** The main thread is the coordinator: it dispatches one implementer per leaf in BFS order, adjudicates, owns the branches and integrates, and writes no feature code.
- Every subagent runs Claude Sonnet 5, with `model: "sonnet"` passed on each Agent call.
- A brief names the leaf file, the leaf's worktree, its own scratch subdirectory (cleaned by that agent on finish, never the shared scratchpad), colgrep-only code reading (`index_build` on the worktree path first, then `paths` scoped to it), the leaf's Consistency Checks as its only test runs, and the full scope boundary instead of a call cap.
- Every brief opens with the "You are not alone" section of the Gotchas, in substance, and instructs the implementer to report a spec defect instead of building on it.
- The coordinator never verifies its own dispatches. The leaves marked **Verifier** get one `spec-verifier` pass (Sonnet) that shows what it attacked. Its findings go back to the implementer that holds the context (`SendMessage`), never to a new agent.
- The other leaves merge on the implementer's report. After each depth, a seam review reads the depth's whole diff and asks one question first: did any leaf add a helper, fixture or fake that already existed, or leave dead code?
- Each verified leaf branch is rebased onto `test/test-suite` and merged with `git merge --no-ff -F <msgfile>`, subject `merge(test-suite): land <leaf>`. The merge is confirmed by reading `git log`.
- `controls_verdict` lands by its own pull request (#92). The rest of the campaign, depths 0 and 1 with the close report, lands on `main` as one pull request from `test/test-suite`, titled `merge(test-suite): …`, at most 66 characters, after Eliott's go (ruled 2026-12-16: depth 1 already builds on depth 0, so a pull request per depth would only add CI runs and a rebase).
**Version effect.**
- `candler-core` changes the public `Measures`, removes the public `CLOSE_TOLERANCE_MS`, and adds the `testing` items behind `test-support`. `controls_verdict` commits its change as `fix(orchestrator)!` with a `BREAKING CHANGE` footer that states the migration: nothing to do, stored control records re-run.
- No commit touches `crates/candler-schemas/`.
- Test-only commits use `test(test-suite)` and CI commits `ci(test-suite)`; they release nothing.

## Reference Documents
- [R01 Findings](../../__reports__/test_suite_review/00-findings_suite_review_v0.md) — the measured cost, the controls analysis, the kinds of fault
- [R02 Verdicts per test](../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — every test row, its verdict, and which campaign acts on it
- [R03 Consolidation design](../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md) — the test-support contract, the known-truth layers, the alternatives and risks
- [R04 Architecture](../../__design__/architecture.md) — §Session runner (the close rule and the controls)
- [R05 Leaf template](../leaf_template.md) — the leaf conventions this campaign follows
- [R06 designing-tests skill](https://github.com/CrackingShells/Pinion) — roles, the Bite, the mutation check

## Goal
The suite holds no assertion on elapsed time and no sleep used as synchronisation. The controls refuse only a broken instrument. One test-support layer serves every leaf. The default run's longest test and the e2e job are measured well below the baseline (304 s, about 9 min).

## Pre-conditions
- [x] `[nl]` Eliott approved the plan and its split into two campaigns (2026-12-16)
- [ ] `[cmd]` `git merge-base --is-ancestor c69fff62 test/test-suite` succeeds
- [ ] `[cmd]` Before dispatching a leaf, the coordinator runs, in its worktree, `cargo metadata --format-version 1 --no-deps | jq -r '.workspace_root, .target_directory'`, and it prints that worktree and `<that worktree>/target`
- [ ] `[cmd]` `df -h /System/Volumes/Data` shows at least 30 GiB free before each depth
- [ ] `[cmd]` `docker info` answers before `controls_verdict` and `e2e_tier` run their container guards

## Success Gates
- ⬜ Every leaf is `done`, and each leaf report shows each changed guard red under its named Bite before it passes
- ✅ `controls_e2e_pinned_harness_passes` passes in CI's container-e2e on the `controls_verdict` pull request, and `verdict` holds no arithmetic on `yielded_at_ms` or `duration_ms`
- ⬜ A colgrep search over `crates/*/tests` and `python/candler-evaluator/tests` for `sleep(`, `elapsed()` and `Instant::now` finds no assertion on elapsed time and no sleep used as synchronisation; the close report lists every remaining hit with its kind (hang deadline, product input, stub script behaviour) — not met: S2–S6 and S9 remain, see the close report
- ✅ No helper that `support_foundation` replaced has a second copy on the tip (its verifier's list of replaced names, searched again by the seam review of depth 1); the two `run_key` copies the foundation kept on purpose are campaign 2's F9
- ✅ The close report gives, from CI on the campaign pull request: the Gates Test step, the 10 slowest tests and the container-e2e step, each against the baseline in R01. These are evidence, never gates.
- ✅ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass on the tip; `cargo nextest run --workspace` passes in CI on each pull request
- ⬜ `dirtree-rdm validate` is clean on this campaign, and no done roadmap is touched
- ✅ Each pull request is opened only after Eliott's go

## Gotchas
**You are not alone.** Every implementer's and verifier's brief opens with this, in substance. Each output is the starting point of the colleagues downstream: the next depth's implementers, the reviewers, campaign 2, and every later reader of this code. What you leave, they carry.
- **Search before you write.** colgrep your worktree and read R03 §Contracts before writing any helper, fixture or fake. The foundation exists so that nobody writes a seventh `Silent` or a fourth `wait_for`. A parallel helper is a defect even when it works.
- **Think the integration through before you code.** Choose the shape a maintainer would keep: the event that proves the fact, not a tighter time bound; the producer's own path, not a copy of its output; one table, not five tests.
- **Leave no trace of failed attempts.** Before you report, reread your whole `git diff <base>...HEAD` and delete dead code, unused imports, commented-out tries, debug output, fixtures and tests nothing reads, and stray files. Scratch work stays in your own scratch subdirectory, deleted when you finish.
- **Favour the sustainable, scalable, efficient shape over the first that compiles.** If the clean shape needs a change outside your leaf's files, report it; do not work around it.
- **Run only your own tests.** The filters in your leaf file are your test runs. A full workspace run costs about 10 minutes and tells you nothing your filters do not.
- **Report and stop on a spec defect.** A wrong claim in the leaf, a consumer the review missed, a guard whose Bite would be lost, a moved stored digest other than the controls': report it, and do not build on it.
- **Verifiers judge the diff against these points as much as against the gates.**
Other traps:
- `guard_container_e2e::*` and `guard_cli_e2e::*` are `#[ignore]`d and need Docker.
- A hang deadline is not an oracle: keep it generous (at least 30 s) and never assert on how long a wait took.
- The stop ladder's graces, sweeper timeouts, lock retries and slot polls are product behaviour. Tests shorten them through the driver they hand in, never by patching the product.
- nextest runs each test in its own process, so a `OnceLock` shares nothing between tests. Shared fixtures live on disk, keyed and locked (R03 §Contracts).
- `session.yielded_at_ms` stays a recorded measure; only the controls stop gating on it.

## Status
```mermaid
graph TD
    suite_rules[Suite rules]:::done
    controls_verdict[Controls verdict]:::done
    support_foundation[Support foundation]:::done
    level1[Level 1]:::inprogress
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `suite_rules.md` | 📄 Leaf Task | ✅ Done |
| `controls_verdict.md` | 📄 Leaf Task | ✅ Done |
| `support_foundation.md` | 📄 Leaf Task | ✅ Done |
| `level1/` | 📁 Directory | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `suite_rules.md` | `docs/test-suite-rules` | 1 | AGENTS.md §Tests; written by the coordinator |
| `controls_verdict.md` | `fix/controls-verdict` | 2 | PR #92: Gates and container-e2e green, `controls_e2e_pinned_harness_passes` PASS in CI (32.9 s); one verifier pass (merge), one fix round isolating the `end` and `nothing_pending` rows; merged into the campaign branch ahead of #92 so depth 1 starts from it |
| `support_foundation.md` | `test/test-suite-support` | 5 | One verifier pass, one fix round (a Linux-only compile error, id copies, hand-built job record, trace header and outcome); `mini_copy` in core support and `poll` beside `until` by the coordinator's rulings |
