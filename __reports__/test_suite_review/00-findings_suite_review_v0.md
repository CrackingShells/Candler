# Test-suite review: findings (v0)

Date: 2026-12-16

---
type: findings
topic: test_suite_review
date: 2026-12-16
version: v0
prior-version: none
key-metric: default-run wall time: 535 s (prior: N/A, delta: N/A)
decision-required: confirm
---

## Headline Result

metric: wall time of the default `cargo nextest run --workspace` on CI
value: 535
unit: s (826 tests, 1990 test-seconds; container-e2e adds 465 s of serial guards)
prior: N/A (first review)
direction: new

Three facts carry the review:
- The controls verdict that failed PR #90 is a **product defect**: it subtracts two durations timed
  from different instants.
- **64 % of the default run** is one statistics battery, `guard_known_truth`, whose assertions are
  weaker than its price.
- The rest of the suite is mostly sound guards, plus three kinds of debt: about a dozen wall-clock
  oracles, test support that assembles stored state by hand, and helpers copied 5 to 10 times.

## Method

- Seven read-only reviewers (Sonnet), one per slice:
  - the timing sweep across the workspace;
  - candler-core analysis, statistics, evaluation and store;
  - candler-core resolution, planning and context;
  - candler-core runtime, supervision and isolation without Docker;
  - the Docker e2e tier and its CI;
  - the `candler` CLI crate;
  - candler-schemas plus the three harness crates.
- Each judged its tests by the `designing-tests` rules: the role (guard, confirm or probe), the
  scope, the question, the Bite, and the distinct-failure rule.
- Code was read through colgrep at origin/main `c69fff62`. Nothing was run locally.
- Costs come from CI logs: run 47755553634 (Gates, push to main) and run 47746585235
  (container-e2e). The failing run is 49724568910, attempt 1.
- Per-test verdicts are in [01-findings_per_test_verdicts_v0.md](01-findings_per_test_verdicts_v0.md).
  The plan is in [02-architecture_consolidation_plan_v0.md](02-architecture_consolidation_plan_v0.md).

## Results Tables

### Suite size per target (`#[test]` attributes at c69fff62)

| Crate | Integration (`tests/it`) | of which `#[ignore]` | Unit (`src/`) |
|---|---|---|---|
| candler-core | 397 | 28 | 21 |
| candler (CLI) | 181 | 9 | 9 |
| candler-schemas | 106 | 0 | 87 |
| candler-harness | 13 | 0 | 0 |
| candler-harness-claude-code | 24 | 1 | 2 |
| candler-harness-opencode | 21 | 0 | 1 |
| **Total** | **742** | **38** | **120** |

### Cost of a run (CI, ubuntu-latest)

| Job | Tests run | Sum of test time | Wall | Step time |
|---|---|---|---|---|
| Gates: `cargo nextest run --workspace` | 826 (36 skipped) | 1990 s | 535 s | about 10 min, 56 s of it compile |
| container-e2e: the real-Docker guards, serial | 29 | 465 s | 465 s | about 9 min, 63–79 s of it compile, no rust-cache |

### Where the default run's time goes

| Module | Tests | Test-seconds | Share | Cause |
|---|---|---|---|---|
| candler-core guard_known_truth | 6 | 1271 | 64 % | Monte Carlo of 1000–4000 full `Report` builds per test, debug profile |
| candler-core guard_wiring | 3 | 96 | 5 % | one test: 4 serial rows, each waits two 10 s stop graces |
| candler guard_analyze | 19 | 54 | 3 % | a `candler run` per factor shape; core facts re-proved through the binary |
| candler guard_cli_evaluate | 13 | 52 | 3 % | the plug-in's `uv` environment rebuilt per test |
| candler-core guard_session | 14 | 51 | 3 % | 11 real-time rows in series; wall caps of 3 s |
| candler-core guard_engine | 13 | 47 | 2 % | import plus `uv sync` per test |
| candler-core guard_run_context | 12 | 44 | 2 % | mini corpus imported per test |
| candler guard_golden_design | 4 | 39 | 2 % | 240-run golden store seeded three times |
| Remaining 125 modules | 742 | 337 | 17 % | |

### Wall-clock oracles found

| Kind | Sites |
|---|---|
| Product verdict on mixed clocks | `controls.rs::verdict` close window (the PR #90 failure) |
| Elapsed-time assertion | `session_close_wired` 1.0–1.4 s; the session "closed" row; three slack bands in guard_supervise; `b08` < 40 s; i8 `arrived.elapsed()` |
| Sleep used as synchronisation | `Slow` sweeper 2 s; container-record race; engine slot overlap inside `@SLEEP@ 1.0`; Python `late_select` 0.5 s; i8 100 s hold |
| Kill timed against progress | ingest `i4` |
| Hang deadlines and product bounded waits | about 25 sites. **Kept**: they hold no oracle and fire only on a real hang. |

## Charts & Visualizations

![Where the suite's time goes](figures/suite_cost.png)

*Left: test-seconds per module in the default run, log scale. Right: seconds per guard in the serial
container-e2e job. Red: modules that campaign 1 changes.*

## Observations

| Signal | Baseline / Expected | Observed [source] | Interpretation |
|---|---|---|---|
| Controls close window | `duration_ms` and `yielded_at_ms` share an origin | `yielded_at_ms` counts from `SessionRun::prepare`, before `run_request`. `duration_ms` counts from `attempt_began`, after `run_request`, `announce_agent` and `run_started` [`runner/exec/mod.rs::drive`] | The interval reads short by the container's creation time. The error has a fixed sign, so the 1989 ms against 2000 refusal will recur, and `ensure` refuses session mode for users too. |
| What the window adds | a fact no other check holds | Lower bound: the `CloseRule` decision, held with injected stamps by `guard_session::session_close_follows_the_turns`. Upper bound: tighter than the driver's grace that `close_forced == false` already checks [`controls.rs`, `session.rs::session_end`] | Removing the window loses no Bite. C1's `least_yield_ms` is implied by `turns == 2` plus nothing pending: the fake emits turn 2 only on the job's notification. |
| Known-truth battery | a guard whose price matches its Bite | `kt_h0_binary_nominal` names a Bite (Fisher in place of the mid-p) that its 4-cell path never takes; `kt_power_at_0_2` checks only power > alpha; `kt_h0_one_block_nominal` repeats a vector row [guard_known_truth.rs] | 1271 s buy two real Bites, Simpson and size. The statistic layer can hold size with 20 000 trials in seconds; the report layer needs only to separate 0.05 from about 0.9. |
| Test support and the one-producer rule | stored state made by Candler's own code (AGENTS.md) | `support/run_plan.rs` builds manifests by `json!` with a dummy-digest round trip; 9 hand `run-manifest/2` sites; a hand `ready` marker; `pins.rs` re-implements the `candler run` composition | Second producers agree with the first only by luck, and each needs an edit on every schema change. |
| Shared helpers | one copy each | event sinks defined ≥ 9 times; id builders 4–5; `fp`/`js` 10; store seeders 5–6; `facts()` 5; two hand `HarnessDriver` wrappers of about 25 methods; 6 empty support modules | Each new test grows its own scaffolding. This is the develop-level cost that consolidation must stop rather than move. |
| The e2e expected-guard list | names every guard the job decides | 29 run, 25 listed; `guard_agent_config_e2e` (68 s) and 3 others are unlisted; the check greps nextest's human log format [container-e2e.yml] | A skipped guard among those four passes silently, and a nextest format change fails every name at once. |

## Contradictions & Surprises

- The PR #90 failure is not a flaky test. The test correctly caught a product that refuses a correct
  harness, and widening the window would have hidden it.
- The largest cost is not timing at all. It is a statistics battery that is deterministic, seeded and
  never flaky, just expensive.
- The brief asked for one shared `CARGO_TARGET_DIR`. The repository measured that hazard in M6.5:
  shared targets reuse test binaries across worktrees, `env!("CARGO_MANIFEST_DIR")` then names the
  wrong tree, and `scripts/worktree.py` refuses it. The plan uses one target dir per leaf, removed at
  its merge (leaf template, convention 6).
- Few true tautologies exist; duplication across scopes is the commoner fault. Examples: "list form
  refused" is guarded in ≥ 7 places, cell-digest literals are pinned in 3, and three `codes.toml`
  readers break the single-reader rule.
- Two guards read frozen roadmap files (`refusal_scope.tsv`, `reference_flags.txt`). A README
  promises a `guard_fixture_provenance` that does not exist.

## Steering Questions

- [now] Approve campaign 1 as scoped in 02: the controls fix, a test-support foundation designed up
  front, then the known-truth, timing and e2e leaves. Campaign 2, the dedupe backlog, is planned
  after it closes.
- [now] Confirm the reading of "no timing tests": no elapsed assertion and no sleep as
  synchronisation, while hang deadlines and product bounded waits stay.
- [now] Confirm that `Measures` (a stored control record) may change shape. Its digest changes, so
  the controls re-run once; there are no external users.
- [next run] The known-truth leaf begins with a probe: time `test_blocked` against `Report::build` on
  one trial. If the cost is not assembly, the split by layer changes shape.
- [later] Nothing in CI holds the fake model to the real API, or the synthetic and OpenCode recorded
  streams to their real binaries. Is that an accepted boundary?

## Pointers

- [01-findings_per_test_verdicts_v0.md](01-findings_per_test_verdicts_v0.md)
- [02-architecture_consolidation_plan_v0.md](02-architecture_consolidation_plan_v0.md)
- CI runs: 47755553634 (Gates), 47746585235 (container-e2e), 49724568910 attempt 1 (the failure)
- `crates/candler-core/src/jobs/orchestrate/controls.rs` (`verdict`, `control_digest`)
- `crates/candler-core/src/runner/exec/mod.rs` (`drive`), `runner/exec/session.rs` (`CloseRule`,
  `session_end`)
- `__design__/architecture.md` §Session runner
- `__roadmap__/leaf_template.md`
