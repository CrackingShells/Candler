# Verification: support_foundation (v0)

Verdict: FIX FIRST (VERIFY_MISSING/DEVIATION). Confidence: medium-high (Mac only; Linux cfg read, not compiled).

## Blocking
1. crates/candler-core/tests/it/guard_evaluate_job.rs:322 declares `let until = Instant::now() + ...` and line 350 calls `until(...)`
   (imported at :296, linux-only) in the same fn (e3_a_setsid_term_ignoring_stray...). The local shadows the fn: E0618
   "expected function, found Instant". Reproduced with a 5-line rustc snippet. guard_job_runtime was fixed by renaming to
   `ends`; this site was missed because it is cfg(linux). Fix: rename the local (`ends`), as in guard_job_runtime.
2. Id/digest builders the leaf names are still copied (inventory listed them as callers-to-be; report does not declare them left):
   - run_key(): guard_supervise.rs:240, support/supervision_gates.rs:43, guard_container_e2e/gateway_e2e.rs:230
   - job_id(n): support/job_store.rs:8 (ids::job exists; 15 job_record callers around it)
   - digest(c): guard_diff.rs:71, guard_selection.rs:13, guard_stats.rs:288; request(n): guard_store.rs:36, guard_diff:77,
     guard_selection:19, guard_stats:309, candler guard_analyze:208, guard_golden_design:179, guard_inspect:81 (no ids::request at all).
   Depth-1 leaves copy what they see. Migrate or add `ids::request` and report what is left on purpose.

## Minor
3. `poll` is a second wait. Needed for: guard_job_runtime:139 (kills child before panic), :307 (negative 200 ms), guard_evaluate_job:381,
   guard_cli_evaluate:459 (message carries stderr). But ~8 sites are `assert!(poll(..), "msg")` and fit `until`:
   guard_cli_evaluate:519,959,991,1218; i8_e2e:315,440,466; parity_e2e:117. Convert those; keep poll for the 4 diagnostic/negative sites.
4. Remaining inline waits in migrated files, same shape as `until`: guard_job_runtime:165,270; guard_container_record:676,842;
   guard_wiring:235; guard_job_orchestrate:201; guard_supervise:554,946 (pid "ready" file); support/job_evaluate::wait_exit (:318);
   supervision_gates:104. Not named in the gate; depth 1 owns them; list in the report.
5. Single-caller items in the shared lib: store::sealed and store::unsealed (one importer, support/run_plan.rs, always called with a
   one-element slice via from_ref): the batch signature is larger than the caller needs. store::seal_files: one external caller
   (sealed_run.rs). Graced::planning: one caller (wiring). Gate "at least two callers" not met for these.
6. Hand-assembled stored state left (not in the allowed list): support/job_store.rs:22 builds a `job-record/1` by hand though
   JobRecord::builder() exists (used by dir.rs:234); testing/store.rs:15 builds the `normalised-trace/1` header as a JSON string
   though TraceFile::new exists; guard_analysis_report.rs:177 builds OutcomeRecord from json (guard_diff uses OutcomeRecord::builder).
7. `unsealed` is not "the writer stopped before seal_run": it runs seal_run_observed and breaks after the Manifest step, and it no
   longer writes the old hand partial `events` file. Guards pass. Also RunSpec::manifest marks every source `experiment_file`, so
   run_plan's turns source went from project_config to experiment_file (no guard failed).
8. Template leaks: keyed_dir leaves `<name>-<key>.partial-<pid>` and `env-stub.<pid>` when a build is killed or hits the 180 s
   lock fallback; prune skips names with '.', so they are never removed (an env partial is hundreds of MB). Built venv keeps
   absolute `.partial-<pid>` paths in activate and console-script shebangs (python itself is fine; tests pass).
9. Grit: `CellSpec::of` has `# Panics ... Never in practice` but cannot panic; `EvalRig::new` is a leftover `async fn` with no await
   kept by an `#[expect(unused_async...)]` whose reason narrates the migration (job_evaluate.rs:140); drop the async.
10. Report says guard_job_runtime:297 "stays a plain check"; code is `!poll(200ms, ..)`. Behaviour kept, report wording wrong.

## Held (attacked, no finding)
- Hand `run-manifest/2` / `"ready"` / `uv sync` / `wait_for` / `session_rig::Driver` / `WiringDriver` / `facts()` / `mini_store` /
  `sync_environment` / dropping sinks: none left in crates/*/tests (git grep -w). Remaining `impl EventSink` are selective
  (StepLog, Events, Spawned, JobLog). guard_seams, guard_comparability tables hand-build by ruling.
- Builders do not set computed fields: RunSpec::manifest takes run key from Comparable::digest(), sources from the cell, all
  through RunManifest::builder; seal goes through seal_run.
- Template keying: store = binary_key (exe len+mtime+path) + tree_key(corpus); env = EnvironmentKey::of_files(lock, pyproject);
  lock + rename + prune; guard_test_templates covers once-per-key, rebuild+remove, tree key. Editable install points at the real
  project, not the stub. A changed lock gives a new dir.
- Assertions: scanned all removed/added assert lines of the diff; only setup changed. guard_reference_plan:store_all gains a setup
  assert_eq (cell equals planner digest). guard_cli_run:499,545 and guard_analyze now panic on a hang: as ruled.
- Wiring: no Cargo.toml change; testkit is std only; test-support not enabled on any production edge; testing is
  cfg(all(unix, feature = "test-support")); `cargo check -p candler-core --features test-support --lib` passes.

## Gates
- testing modules + testkit until + Graced + release gate: PASS (evaluator_env takes scratch, mini_copy in core support: accepted).
- >=2 callers / all callers migrated: DEVIATION (findings 2, 5).
- run_plan through producers; pins via register_reference_steps: PASS (finding 7 noted).
- six empty modules gone: PASS (support/mod.rs).
- keyed template: PASS (finding 8 minor).
- tests pass + commands: core step 2-4 filters 88/88 and 68/68, candler filters 89/89 pass; fmt PASS; clippy -D warnings PASS;
  Linux cfg compile: FAIL by reading (finding 1).
- no assertion changed: PASS (sampled all assert diffs).
