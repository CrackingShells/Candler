# Test-suite campaign 1 — Knowledge Transfer (v0)

Date: 2026-12-16

Campaign 1 of [the consolidation plan](02-architecture_consolidation_plan_v0.md): roadmap
`__roadmap__/test-suite/`. It landed as two pull requests: #92 (controls_verdict) and #93
(everything else). The numbers below come from CI on #93, against the baseline in
[R01](00-findings_suite_review_v0.md). They are evidence, not gates.

## Executive Summary

- **What changed.**
  - The controls verdict judges events only.
  - Test support lives in one layer: `candler_core::testing`, `candler-testkit` and the release-gated fake client.
  - The known-truth guards are split by layer.
  - Session and stop guards wait on events, a release the test writes, or a short grace. They no longer wait on wall time.
  - The e2e tier was trimmed to 25 guards, and its list is checked in Gates.
  - AGENTS.md §Tests states these rules.
- **CI time.** The default suite takes a third of the time it did. The e2e job is 18 % faster. The rest of the e2e time is serial Docker work, not sleeps.
- **Not met.** One campaign gate: 8 timing hits (S2–S6), plus the S9 assertion that no regex finds, are still synchronisation. They were deferred to campaign 2 at the depth-1 seam because most need a product change (an injectable clock or start time). The [inventory](#remaining-timing-hits) lists them.

```mermaid
graph LR
  subgraph Gates["Gates, Test step"]
    G0["R01: 535 s wall<br/>1990 test-s"] --> G1["#93: 164 s wall<br/>645 test-s"]
  end
  subgraph E2E["container-e2e, guards"]
    E0["R01: 465 s, 29 guards"] --> E1["#93: 379 s, 25 guards"]
  end
```

## CI against R01

Runs: Gates 49767841381, container-e2e 49767841278 (#93, after af701219). Baselines: 47755553634 and
47746585235.

| Job | R01 | #93 | Change |
|---|---|---|---|
| Gates Test step, compile included | about 10 min (56 s compile) | 4 min 19 s (94 s compile) | −57 % |
| Gates nextest wall | 535 s, 826 tests | 164 s, 836 tests | −69 % |
| Gates test-seconds | 1990 | 645 | −68 % |
| container-e2e guard step | about 9 min (63–79 s compile) | 7 min 38 s (78 s compile) | −15 % |
| container-e2e nextest wall | 465 s, 29 guards | 380 s and 379 s (two runs), 25 guards | −18 % |

On #93, both jobs compiled without a restored cache. The new cache key is saved only by Gates on
main, so compile time should drop after the merge. The first run on main will show it.

**10 slowest tests in Gates**

| R01 | s | #93 | s |
|---|---:|---|---:|
| kt_h0_binary_nominal | 304.1 | kt_h0_unequal_blocks_nominal | 48.6 |
| kt_h0_weighted_continuous | 244.7 | kt_h0_weighted_nominal | 44.0 |
| kt_h0_weighted_nominal | 231.5 | kt_simpson_blocked_holds | 40.3 |
| kt_power_at_0_2 | 227.5 | the_file_rule_decides_the_paths_and_the_digest | 20.2 |
| kt_simpson_blocked_holds | 181.3 | u1_each_verb_runs_from_an_unrelated_directory | 15.4 |
| wiring_stop_execs_in_the_container_with_the_observed_id | 87.0 | gd_agrees_with_second_engine | 15.3 |
| kt_h0_one_block_nominal | 82.0 | gd_comparisons_shape | 15.2 |
| session_measures_by_how_the_session_ended | 20.6 | gd_readings | 14.5 |
| the_file_rule_decides_the_paths_and_the_digest | 18.0 | e4_evaluate_with_no_plugin_option_grades_exactly_the_runs_just_run | 12.6 |
| name_and_session_classes_hold_exactly_the_characters_the_parser_refuses | 14.6 | stopped_run_has_its_agent_recorded_before_the_hook_sweeps | 10.4 |

**Modules in R01's cost table** (test-seconds/tests): guard_known_truth 1271/6 → 133/5;
guard_wiring 95/3 → 21/6; guard_session 51/14 → 11/23; guard_engine 47/13 → 25/13;
guard_run_context 44/12 → 10/12. Unchanged, all campaign-2 rows: guard_analyze 54 → 50,
guard_cli_evaluate 52 → 58, guard_golden_design 39 → 45.

**container-e2e.** Every guard present in both runs is within about 1 s of R01, except two changes,
which account for the whole gain:
- i8 dropped from 106 s to 62 s once its hold and elapsed assertion were removed.
- Four guards were folded into others that hold the same facts: b12, parity, egress_proxy and version_probe, 43 s in all.

The parallel group (b08, b09) gains about 5 s. The five CLI guards still take 202 s, 53 % of the job.
`guard_agent_config_e2e` takes 72 s: as the first real-harness guard, it builds the images on a cold
runner.

## Remaining timing hits

Search: colgrep, pattern `sleep\(|elapsed\(\)|Instant::now|time\.sleep|time\.monotonic`, over
`crates/*/tests` and `python/candler-evaluator/tests`, on the tip af701219. It found 105 hits in 29
files. The Python tests have none. The table below compares them with
[the depth-1 seam review](reviews/seam_depth1_v0.md) before its fixes.

| Kind | Before fixes | Tip |
|---|---:|---:|
| HD hang deadline: a wait loop whose only timing is its limit | 75 | 74 |
| SB stub script's own behaviour | 13 | 13 |
| PI product input | 6 | 6 |
| DG wall time printed, never asserted | 4 | 4 |
| SY synchronisation or oracle | 11 | 8 (+ S9) |

Paths are under `crates/candler-core/tests/` unless they start with `candler/`.

- **SY, campaign 2:**
  - `it/guard_supervise.rs:128` (S2, 30 ms so start times differ);
  - `:1209-1211` (S3, wall wait past the product deadline);
  - `it/guard_engine.rs:811` (S4, 25 ms slot sampler);
  - `it/guard_protocol_client.rs:283-284` (S5, thread block so a deadline passes);
  - `it/guard_container_e2e/create_e2e.rs:569` (S6, 20 ms container sampler);
  - S9 has no regex hit: `it/guard_session.rs` `yielded >= floor`.
- **HD:**
  - `fixtures/engine/kinds/engine_pool.py:48,54`;
  - `it/guard_container_e2e/`: `container_stop_e2e.rs:224,230,231`; `create_e2e.rs:483,485,486`; `egress_e2e.rs:516,519,522,851,852`; `gateway_e2e.rs:268,272,275,310,315,318,510,512,513,961,964,967`; `supervision_gates_e2e.rs:225,232,236,311,314,318,396,402,406`; `opencode_stop_e2e.rs:113,119,122`;
  - `it/`: `guard_evaluate_job.rs:322,334,335`; `guard_job_orchestrate.rs:208`; `guard_job_runtime.rs:166,171,176`; `guard_supervise.rs:198,550,554`;
  - `it/support/`: `job_runtime.rs:260,275,276`; `job_evaluate.rs:315,320,323`; `session_rig.rs:509,516,517`; `supervision_gates.rs:108,111,114`;
  - `candler/tests/it/`: `guard_cli_evaluate.rs:485,491,494,1192,1198,1201`; `guard_cli_kill_live.rs:242,247,248,306,313,318,452,462,463`.
- **SB:**
  - `fixtures/engine/kinds/engine_pool.py:31,37,47,56`;
  - `fixtures/gateway/tls_upstream.py:97`;
  - `it/support/session_rig.rs:47,59,129`;
  - `it/guard_container_e2e/gateway_e2e.rs:819`; `opencode_stop_e2e.rs:123` (the decoy);
  - `it/guard_container_record.rs:1311`; `it/guard_job_store.rs:160`; `it/guard_session.rs:1272`.
- **PI:**
  - `it/guard_protocol_client.rs:134` (`cancel_after_ms`);
  - the recorded command text `time.sleep(30)` in five harness fixture files (both `PROVENANCE.toml`, the claude-code fixture `README.md`, and `shell_exit_stderr_timeout/export.json` and `stdout.jsonl`).
- **DG:**
  - `it/guard_container_e2e/egress_e2e.rs:452,1107`;
  - `candler/tests/it/guard_cli_e2e/agent_config_e2e.rs:278,412`.

## Spend per agent

Measured from the transcripts, at list rates. Each leaf's estimate is in its leaf file.

| Work | Agents | Spent | Estimate |
|---|---|---:|---:|
| controls_verdict | implementer 0.90, verifier 0.43 | 1.33 | 5 |
| support_foundation | implementer 9.99, verifier 1.78 | 11.77 | 15 |
| known_truth_layers | implementer 2.79, verifier 0.73 | 3.52 | 8 |
| session_timing | implementer 1.99, Rust review 0.66 | 2.65 | 6 |
| stop_timing | implementer 4.91, Rust review 0.83 | 5.74 | 8 |
| e2e_tier | implementer 4.79, verifier 1.23 | 6.02 | 10 |
| Seams | depth-0 review 1.45, depth-1 review 2.50, fixes 1.52 | 5.47 | none |
| Coordinator | suite_rules, merges, rebase, CI fix, close | 15.00 at this report | close: 3 |
| **Total** | | **51.50** | leaves: 52 |

Every leaf came in under its estimate. The coordinator thread cost 29 % of the total, and seam work
another 11 %. Neither was budgeted.

## Wins

- **Measure before cutting.** known_truth's first probe measured a trial: 41.5 ms in assembly
  against 1.9 µs in `test_blocked`. That number set the layer split, and the split took the module
  from 1271 to 133 test-seconds.
- **A release the test writes beats a wait.** `Until::Release` and `Graced::with_grace` replaced
  fixed holds. The slowest stop guard went from 90 s to 14 s, and a fake no longer outlives its action
  by a guess.
- **One review pass per leaf held.** Every leaf ended under its estimate. Only stop_timing needed a
  real fix round: its one-slot half could never go red.
- **Seam reviews found what single-leaf reviews cannot:**
  - helpers duplicated across leaves (`gone`, `read_tree`);
  - 109 timing hits classified in one place;
  - an unbounded loop;
  - the e2e filter catching fake-docker shim tests.

## Pain Points

- **support_foundation broke the Linux build.** A local `until` shadowed the import (E0618). Mac-only checks did not see it.
- **#92 merged green, then main's CI failed** on an intermittent race in e3: the marks file exists before the pid is in it. The release job was skipped, so #92's breaking change is still unreleased until #93 merges.
- **Process slips that cost rework:**
  - the controls branch lacked the `test-suite` commit scope;
  - the shared preamble named the wrong model in commit trailers, so every leaf reworded its commits.
- **#93's first Gates run failed on colour codes alone.** The guard-list check pipes nextest, and the job's `CARGO_TERM_COLOR=always` coloured the output. The local replay never had that variable set.
- **The coordinator thread grew long.** It cost $15, and one context compaction.

## Root Causes

- Local checks ran on the host's target and environment, not CI's (`x86_64-unknown-linux-gnu`, CI's env).
- A race is invisible to a single green PR run. The e3 wait read a file's existence, not the fact it needed.
- The timing gate was written as absolute ("no sleep used as synchronisation") before anyone counted the hits. Of the 11 found, 5 need a product change.
- Coordination stayed in one thread: merges, rebase, CI and close.

## Next-cycle Changes

- **Instructions.**
  - Every brief that touches Rust runs `cargo check --target x86_64-unknown-linux-gnu --tests` on its crates.
  - A brief that adds a CI step replays it locally with the job's `env:` block.
  - The preamble's trailer and scope come from the repo: the cog config and the session's attribution.
- **Gates.** Take the inventory first, then write the gate from it, naming each hit the gate allows. A wait guarded by "a file exists" checks the content it needs.
- **Workflow.** Hand the close leaf to a fresh session, with this report's template. Keep the coordinator to merges and seams.

## Interlude, then campaign 2

This is a plan for review, not a roadmap.

### Interlude: test support leaves candler-core

The interlude continues campaign 1. The rule, set by the maintainer on 2026-12-16: candler-core is
the product core. Anything that only helps run tests belongs in `candler-testkit`, and no item is
`pub` only so that a test can reach it. #92 showed the cost of breaking that rule:
- `CLOSE_TOLERANCE_MS` and `C1_JOB_MS` were public and used only in `controls.rs`;
- `Measures`' two clock fields were public only so `guard_controls` could build one by hand;
- so deleting internal tuning values was a semver break.

What the tip holds today:
- **`candler_core::testing`:** 7 modules, 1040 lines, behind the `test-support` feature. Its only users are integration tests under `tests/` in candler-core and candler, none in `src/`. It imports only items in public modules (`store::run`, `runner::exec::seal`, `analysis::tally`, `resolve::*`, `evaluation::registry`, `supervise::{Supervisor, EventSink}`).
- **`candler-testkit`:** depends on nothing in the workspace, and is `publish = false`.
- **Supervisor internals the feature also opens:**
  - the `signal` module is public under the feature, `pub(crate)` otherwise;
  - `Supervisor::with_signaller`, `kill_all` and `holds_group`;
  - the guard's `verifier` and `inspector` overrides, with the `Inspector` type.

| Order | Scope | Done when |
|---|---|---|
| I.1 | Move `candler_core::testing` into `candler-testkit`, which then depends on candler-core. Integration tests reach the builders through testkit; Cargo accepts this dev-dependency cycle because no unit test in `src/` uses the module | candler-core has no `testing` module; Gates passes |
| I.2 | Settle each supervisor internal: a production caller makes it product API with its own doc; otherwise the guard that needs it tests the behaviour through the public API, or gets an injection point designed as product API. The S2 and S3 waits of campaign 2 need a start time and a clock in this same place, so I.2 designs that seam too | candler-core has no `test-support` feature, or an item-by-item record of why one stays |
| I.3 | Test-only `pub` audit across the published crates (candler-core, candler-schemas, the harness crates): list the public API (rustdoc JSON or cargo-public-api), and search each item for a user outside its module that is not a test. An item with none becomes `pub(crate)`, and the tests build it through a producer or a testkit builder over the public API | every remaining `pub` item has a non-test user, or a recorded reason |
| I.4 | AGENTS.md §Tests: test support lives in `candler-testkit` and in each crate's `tests/it/support`; candler-core holds no test-only code and no test-only `pub` | the rule is stated where agents read it |

Narrowing `pub` items is itself a breaking change. I.1 to I.3 should land as one pull request, so
they cost a single minor release.

### Campaign 2

It draws on [R02](01-findings_per_test_verdicts_v0.md)'s campaign-2 rows and the lessons above. It
runs as two small campaigns, each with a foundation leaf first. 2a.1 starts from the seam I.2
designs:

| Order | Scope | Source | Expected effect |
|---|---|---|---|
| 2a.1 | Close S2–S6 and S9: an injectable start time and clock for supervise `Child` (S2, S3); read the slot files at the stub's rendezvous (S4); a deadline row that does not block the runtime thread (S5); a label- or event-based container record in place of the sampler (S6); decide S9, or state the exception in AGENTS.md | seam d1 S2–S6, S9 | meets campaign 1's open gate |
| 2a.2 | e2e parallelism: build `candler-test-testagent` once per run, label each guard's containers, then 3 threads for the serial group | e2e_tier leaf (a 3-thread trial ran in 124 s with two sharing failures) | about 380 s → 2–3 min |
| 2a.3 | Trim the CLI e2e guards: `guard_agent_config_e2e` split per harness, rows lower guards own dropped; harness checks in the control container; b40's loop moved to `guard_cli_kill`; fold x1-without-requirements and b13 after verifying | R02 rows for agent_config, harness_check, b40, x1, b13 | the 202 s CLI block shrinks |
| 2a.4 | Cache the harness images across runs, if a probe shows the first guard's 72 s is image build | measured here | up to about 60 s |
| 2b.1 | Gates top cost: golden store built once; one `candler run` for the file-rule cases; shared `uv` env in guard_cli_evaluate; lazy worlds in u1; the 1.1 M-call primitives test cut to one validation plus about 30 code points | R02 rows for golden_design, run_context_files, cli_evaluate, u1, primitives | about 90 test-seconds |
| 2b.2 | Dedupe backlog: guard_analyze moves to core; one `codes.toml` reader; one owner of the cell-digest literals; one `run_key` over `CELL_HEX` for its three copies (F9); the six JSON `record` copies; `wait_ready` twins and local wait loops on `until`; `CELL_HEX`; the migration-confirm snapshots; missing Bite lines | R02 dedupe rows; seam d1 "left" list | less to maintain; no CI target |

Known_truth's three remaining 40–49 s guards are Monte Carlo in the debug profile. A probe of
`opt-level` for the test profile of candler-core would tell whether 2b needs a leaf for them.

## Artifacts to Preserve

- [R01](00-findings_suite_review_v0.md), [R02](01-findings_per_test_verdicts_v0.md), [the plan](02-architecture_consolidation_plan_v0.md)
- Leaf reports in [leaves/](leaves/) and seam reviews in [reviews/](reviews/); [seam_depth1_v0.md](reviews/seam_depth1_v0.md) holds the timing-hit method
- `.config/e2e-guards.txt` and the Gates step that checks it
- AGENTS.md §Tests

## Open Questions

- Does the compile time on main drop once Gates saves the cache under the new key? The first run after the merge will show it.
- How much of `guard_agent_config_e2e`'s 72 s is image build? That decides 2a.4.
- S9: change the test, or state the exception in AGENTS.md?
