# Leaf report: support_foundation (v0)

Branch `test/test-suite-support`, worktree `ts-support`. Step 1: inventory and three design checks.
Searches by colgrep and by plain pattern match over `crates/*/tests`, at the tip of `test/test-suite`
(505befd0).

## Pre-conditions

- The branch was cut at fa0b6d3a, four docs-only commits behind `test/test-suite`
  (`merge-base --is-ancestor` failed). Nothing was committed on it, so it was fast-forwarded:
  now PASS.
- `cargo metadata` target directory is `<worktree>/target`: PASS.

## Inventory: each item, its callers-to-be, the producer it wraps

| Item | Callers-to-be (file:line) | Producer wrapped |
|---|---|---|
| `manifest` | core: `support/run_plan.rs:122` (+ `manifest`, `stored_cell`), `guard_store.rs:44`, `guard_known_truth.rs:53`, `guard_analysis_report.rs:137`, `guard_run_exec.rs:298`, `guard_comparability.rs:155`, `guard_seams.rs:143`, `guard_reference_plan.rs:507`. candler: `guard_cli.rs:34`, `guard_inspect.rs:41`, `guard_cli_surface.rs:343`, `guard_golden_design.rs:217`, `guard_analyze.rs:135`, `guard_cli_observe.rs:636` | `Comparable::builder`, `RunManifest::builder`, `Comparable::digest` |
| `store::sealed` / `unsealed` | `RunWriter::create` + `done()` seeders: `run_plan.rs:203`, `guard_reference_plan.rs:519`, `guard_seams.rs:254`, `guard_run_context.rs:712`; candler `guard_analyze.rs:292`, `guard_cli.rs:90`, `guard_golden_design.rs:341`, `guard_cli_surface.rs:404,428`, `guard_inspect.rs:114`, `guard_cli_observe.rs:668`; `support/sealed_run.rs` is the pattern and stays | `RunWriter`, `seal_run` |
| `mini_copy` | `guard_run_context.rs:50` (`mini_store`, 14 call sites), `guard_engine.rs:109`, `support/job_evaluate.rs:145` (`EvalRig`); also the plain `import_with_reader(&mini(), ..)` at `guard_run_context.rs:590` | importer `import` over `legacy_rules::rules()` |
| `env::evaluator_env` | `guard_engine.rs:110-139`, `support/job_evaluate.rs:160-173`, candler `guard_cli.rs:456-466`, `support/seam.rs:149-166` | `EnvironmentStep::for_plugin`, `EnvironmentKey::of_files` |
| `fakes::Silent` | 27 dropping sinks: core `guard_container_stop:59`, `guard_container_guard:794`, `guard_image:36`, `guard_registry:132`, `guard_reference_pin:528`, `guard_container_run:315`, `guard_ref_context:49`, `guard_ground_truth_refusal:45`, `guard_settings_out_of_cell:43`, `guard_engine:44`, `guard_declared_inputs:206`, `guard_protocol_client:23`, `support/test_image:50`, `support/harness_facts:384`, `support/job_orchestrate:67`; e2e (`ignore`d) `create_e2e:56`, `controls_e2e:41`, `control_e2e:31`, `version_probe_e2e:26`, `egress_e2e:193`, `env_image_e2e:50`, `gateway_e2e:215`, `container_run_e2e:55`, `mcp_tools_e2e:110`, `container_stop_e2e:46`; candler `guard_cli_e2e:252`, `guard_cli_evaluate:400` | `EventSink` |
| `fakes::Recorder` | `guard_supervise.rs:41` (reads its `events` field), `support/job_runtime.rs:56` (has `events()`); the third copy R02 counts was not found | `EventSink` |
| `ids` | `job`/`cid`/`digest`/`run_key` by `n`: `support/container_stop.rs:18-33`; `job_id(n)` `support/job_store.rs:12`; `request(n)` `guard_store.rs:37`; `digest(c)` in `guard_stats:288`, `guard_diff:71`, `guard_selection:13`; `digest_text(c)` in 11 files (`run_plan:16`, `job_store:7`, `guard_store:33`, `guard_known_truth:23`, `guard_analysis_report:28`, `guard_comparability:49`, `guard_run_exec:290`, candler `guard_cli:26`, `guard_inspect:32`, `guard_analyze:26`, `guard_cli_surface:335`, `guard_golden_design:28`); `run_key()` in `guard_supervise:246`, `support/supervision_gates:43`, `gateway_e2e:237` | `JobId`, `ContainerId`, `Digest`, `RunKey` |
| `Graced` | `support/session_rig.rs:204-340` (`Driver`, callers `guard_session` x12, `guard_controls:497,508`, `guard_container_record:1323`), `support/wiring.rs:106-280` (`WiringDriver`, one caller `wiring.rs:548`) | `HarnessDriver` of `ClaudeCodeDriver`/`OpenCodeDriver` |
| release-gated client | `support/job_orchestrate.rs:131` (`FakeAgent.sleep_s` -> `start.delay`, fixture `fixtures/docker/fake-docker`), `support/wiring.rs:351` (`Scenario.sleep_s`); users `guard_wiring:203`, `guard_container_record:563,676,752,840,981` | the fake `docker` script |
| `until` | `support/job_runtime.rs:205` (`wait_for` -> Option) and `:277` (`all_gone`), `support/wiring.rs:587`, candler `support/cli_run.rs:494` (`wait_for` -> bool, 30 call sites), `guard_supervise.rs:234` (`until_ready`) and `:975` (`all_gone`), e2e `egress_e2e.rs:318`, `create_e2e.rs:332` | none (std) |
| empty modules | `support/{comparability,container_run,experiment_resolution,image,run_evidence,run_exec}.rs`, six `pub mod` lines in `support/mod.rs` | none |
| `pins::resolve_references` | `support/pins.rs:23`; callers of it in guards | composition `candler run` uses (to be located in Step 2) |

## Design checks

**1. `test-support` is enabled for both crates' tests: holds.** `candler-core` dev-depends on itself
with the feature (`crates/candler-core/Cargo.toml` `[dev-dependencies]`), and `candler` has
`candler-core = { workspace = true, features = ["test-support"] }` under its `[dev-dependencies]`
(`crates/candler/Cargo.toml:28`). No `[dependencies]` edge enables it.

**2. The env preflight step can be called from a test with a chosen `env_root`: holds.**
`EnvironmentStep::for_plugin(&Plugin, &Path /*env_root*/, Arc<Supervisor>)` takes the root as an
argument and the step writes `ready` itself (`environment.rs:119,241`). `candler/tests/it/guard_registry.rs`
already runs it that way: `Registry::load`, `for_plugin`, `Resolver::resolve`. Needs a `Config`
(`Config::new`) and a `Supervisor` over a sink, both available. Points that shape the design:
- It is async, so `evaluator_env` is `async fn`. Callers `guard_cli::sync_environment` and
  `seam::sync_environment` are sync and build a runtime today; they keep doing so.
- `candler evaluate` (a subprocess in the candler guards) reads `<state home>/candler/environments`;
  the shared root is linked there from each world, not rebuilt.
- The step runs `uv sync --project <plugin dir>/env`. The plugin dir the callers make is a per-test
  temp dir holding a symlink to `python/candler-evaluator`. A shared env built through that path
  could name a deleted temp path (uv installs the project itself). Step 3 checks this on the first
  build, and if it does, `evaluator_env` builds from a plugin dir it keeps beside the template.

**3. Keying by the test binary's identity: holds, with two home changes (below).** The key of a
store template is `sha256(len, mtime_ns of std::env::current_exe(), digest of the corpus tree)`.
The importer is linked into the test binary, so any change to it relinks and changes the metadata.
The corpus is read at run time, so its digest (160 files, 1.3 MB) is in the key. A stale
template dir is deleted when a new key builds. The env key is `EnvironmentKey::of_files`, which is
also the step's own directory name, so a changed lock or `pyproject.toml` is a new directory.

## Where the contract does not hold as written

0. **Step 3 names two callers that are not `mini_copy` callers.** `guard_seams` never imports the corpus (it only reads one stream file from it, `guard_seams.rs:52`; its store is seeded by `RunWriter`, a Step 2 site). `guard_comparability.rs:390` imports the corpus with rules it builds per table row (`source_digest` varies), so a shared template of the standard rules is not that store. Three callers remain (`guard_run_context`, `guard_engine`, `EvalRig`), enough for the item. Both files keep their setup in Step 3, and `guard_comparability` keeps its import.
1. **`mini_copy` cannot live in `candler_core::testing::store`.** The importer needs a trace reader
   (`ClaudeCodeReader`, a dev-dependency of core only) and the mini-corpus rules
   (`tests/it/support/legacy_rules.rs`). All five callers are core tests. Proposal: `mini_copy`
   lives in `tests/it/support/legacy_import.rs` beside `mini()`. The keyed, locked template
   mechanism is one generic function in `candler_core::testing` that both it and `evaluator_env`
   use, so the lock exists once. No dependency edge changes.
2. **`CARGO_TARGET_TMPDIR` is compile-time and only for integration-test crates** (cargo docs,
   `compiler/mod.rs`), so `candler_core::testing` (library code) cannot read it. Proposal:
   `evaluator_env(plugin: &Path, scratch: &Path)` and the generic template function take the
   directory, and the test crates pass `Path::new(env!("CARGO_TARGET_TMPDIR"))`. One argument more
   than R03's shape.
3. **`Graced` does not cover `WiringDriver`.** `WiringDriver` also replaces `plan` with a fixed
   command and preparation (`wiring.rs:175`), and does not change the grace (OpenCode's own 10 s).
   Proposal: `grace: Option<Duration>` (none keeps the inner grace, which preserves wiring's
   present behaviour) and `fixed_plan: Option<fn() -> Plan>`; `layout`, `base_image` and `detect`
   are the same in both wrappers and exist once.
4. **`until` panics; two callers expect a timeout.** `guard_job_runtime.rs:297` asserts that
   processes are NOT gone after 200 ms, and `guard_cli_run.rs:499,545` and `guard_analyze.rs:1357`
   ignore the bool. A panicking `until` cannot express the first without changing the assertion.
   Proposal: `until` as in R03; the negative site keeps a plain check without a wait (it asserts
   on a state after a fixed stop, depth-1 `stop_timing` owns `all_gone`), and I report it there
   rather than change an assertion. Ignored-result sites fail earlier, with `what`.
5. **`facts()` is in R02 and absent from R03.** Five copies of `Facts { secrets: Vec::new(),
   ..Facts::base() }` (`guard_server_check:26`, `guard_config_check:271`, `guard_job_orchestrate:34`,
   `guard_container_record:448`, `support/wiring.rs:446`). Proposal: `Facts::bare()` in
   `run_plan.rs`, which stays the crate's planning rig over `testing::manifest`.
6. **Two manifest sites feed a gold vector's `comparable` JSON** (`guard_seams.rs:143`, with the
   vector's own `digest`; `guard_comparability.rs:155` builds a table-driven arm). The builder takes
   a `Comparable`, so they pass `serde_json::from_value::<Comparable>` of the vector's comparable
   through it. If a guard's run key is meant to differ from the cell digest, I stop and report it.
7. **Ownership overlap.** The sink and hand-manifest sites sit in files that depth 1 owns
   (`guard_known_truth.rs`, `guard_container_e2e/**`, `guard_cli_e2e/**`, `guard_wiring.rs`,
   `guard_supervise.rs`). The leaf's "migrate every caller" governs: I touch their setup only. The
   `ignore`d e2e files can only be compile-checked here (no Docker), so I limit their change to
   the sink import.
8. **Event-selective sinks stay** (`StepLog`, `Spawned`, `JobLog`, `Events`): each keeps a chosen
   subset or writes a file, so they are not a dropping or recording sink.

## Go

Recorded by the coordinator below.
