# Support foundation

**Goal**: One test-support layer, exactly as R03 §Contracts designs it, serves every guard: stored state comes only from Candler's producers, each helper exists once, and the fixtures that tests rebuilt per process are built once per binary build (critical: every depth-1 leaf and campaign 2 build on it, and a wrong builder would corrupt their evidence silently)
**Estimate**: Sonnet, $15, cap $30. At the cap, stop, commit what is green with every migrated caller passing, and list in the leaf report the items and callers left.
**Branch**: `test/test-suite-support`, worktree from `test/test-suite`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/test-suite HEAD` succeeds
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ `candler_core::testing` (behind the existing `test-support` feature) holds `manifest`, `store` (`sealed`, `unsealed`, `mini_copy`), `env::evaluator_env`, `fakes::{Silent, Recorder}` and `ids`; `candler-testkit` holds `until`; core `support/` holds `Graced` and the release-gated fake client; each with the signature shape R03 gives, or a reported reason for a different one
- ⬜ Every item has at least two callers on the tip, and every caller of what it replaces is migrated: a colgrep search over `crates/*/tests` finds no other `impl EventSink for` a dropping or recording sink, no other `wait_for`, no `manifest_json`, no hand `"schema": "run-manifest/2"` object outside wire tests (`candler-schemas` and the gold vectors), no hand `ready` marker, and no `session_rig::Driver` or `wiring::WiringDriver`
- ⬜ `support/run_plan.rs` builds its stored runs through `plan_runs`, `RunWriter` and `seal_run`, and its "killed supervisor" through the writer stopped before `seal_run`; `support/pins.rs::resolve_references` calls the production composition `candler run` uses
- ⬜ The six empty modules `support/{comparability,container_run,experiment_resolution,image,run_evidence,run_exec}.rs` and their `pub mod` lines are gone
- ⬜ `mini_copy` and `evaluator_env` key their on-disk template by the test binary's identity (for the store) and by `EnvironmentKey::of_files` (for the env), under a file lock. Shown by the report: a changed importer or a changed lock file rebuilds; a second test in the same build copies.
- ⬜ The tests of every file this leaf touched pass, each with its own filter (the leaf report lists the filters it ran); `cargo check --workspace --all-targets`, `cargo fmt --check`, and `cargo clippy -p candler-core -p candler -p candler-testkit --all-targets -- -D warnings` pass. The coordinator runs the full suite once after the merge.
- ⬜ No guard's assertion changed: the diff of every migrated test file touches setup only, and the report says so file by file, or names the assertion and why
**References**: [R03 §Contracts, §Alternatives, §Risks](../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md) — the contract this leaf implements; [R02 §Leave-level debt](../../__reports__/test_suite_review/01-findings_per_test_verdicts_v0.md) — every copy site by name; `crates/candler-core/src/isolation/testing.rs` — the precedent for a `test-support` module; `crates/candler-core/tests/it/support/sealed_run.rs` — the right pattern (calls `seal_run`); `crates/candler-core/src/evaluation/registry/environment.rs` — `EnvironmentKey`, the preflight env step that writes `ready`
**Reuses**: `RunManifest::builder`, `Comparable::builder`, `RunWriter`, `seal_run`, `plan_runs`, the importer, the evaluator env preflight step, `EnvironmentKey::of_files`; `support/sealed_run.rs`; `support/legacy_import::mini`; the existing `isolation::testing` fakes, which stay where they are
**Removes**: the per-file copies R02 lists (event sinks, `Recorder`s, id builders, `facts()`, `wait_for`s, hand manifests, hand `ready` markers, the two `HarnessDriver` wrappers); the six empty modules
**Verifier**: `spec-verifier` (Sonnet), one pass. Attack targets: is any stored state still assembled by hand (search for hand `run-manifest/2`, `outcome-record` and job-directory writes in `tests/`); does a builder diverge from the producer (a field set by the builder that the producer would compute); does any replaced helper keep a copy; is any item used by fewer than two callers, or larger than its callers need; can a stale template or env survive a code or lock change; did any guard's assertion change under cover of a setup migration

Scope boundary: test support and the new `testing` module; production code only where the module needs a `pub(crate)` item made reachable under `test-support`, reported in the leaf report. Fixing a guard's assertion, timing or scope belongs to depth 1 or campaign 2: leave it as it is.

## Step 1: Inventory and design check
**Goal**: The contract is checked against the code before anything is written.
**Implementation Logic**:
Build the colgrep index on your worktree. For each item of R03 §Contracts, list its callers-to-be with file:line (R02's copy sites, searched again), and the producer it wraps. Check three design points in code and report them: that `test-support` is enabled for the candler crate's tests and for candler-core's own (`Cargo.toml` dev-dependencies); that the evaluator env preflight step can be called from a test with an `env_root` the test chooses; and how the store importer can be keyed by the test binary's identity (`std::env::current_exe` metadata or a build id). A design point that does not hold is a spec defect: report it and wait for the coordinator's go.
**Deliverables**: `__reports__/test_suite_review/leaves/support_foundation_v0.md` (the inventory and the three checks)
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(test-suite): inventory the support foundation`

## Step 2: State builders over the producers
**Goal**: `candler_core::testing::{manifest, store, ids, fakes}`, and their callers migrated.
**Implementation Logic**:
Write the module under `src/testing/`, gated by `test-support`, with Grit doc comments. `manifest` builds through `RunManifest::builder()` and lets the production code compute every digest. `store::sealed` and `unsealed` write through `RunWriter` and `seal_run`. Migrate `support/run_plan.rs`, `pins.rs` and every hand-manifest and store-seeder site of R02 that sits in a support module or a test's setup. Migrate the sinks, recorders and id builders. Delete the six empty modules. Run each touched file's filter.
**Deliverables**: `crates/candler-core/src/testing/{mod,manifest,store,ids,fakes}.rs`; `crates/candler-core/src/lib.rs` (the gated `pub mod testing`); the migrated support modules and test setups
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: PASS); `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_run_plan::/) | test(/^guard_reference_plan::/) | test(/^guard_analysis_report::/) | test(/^guard_store::/)'` (expected: PASS)
**Commit**: `test(test-suite): build stored state through Candler's producers`

## Step 3: Fixtures built once
**Goal**: `store::mini_copy` and `env::evaluator_env`, and the tests that rebuilt them per process migrated.
**Implementation Logic**:
On-disk templates under the target directory's tmp dir (`CARGO_TARGET_TMPDIR`), keyed as the gate says, under a file lock; a test copies the template it needs. Migrate guard_run_context, guard_comparability, guard_seams, guard_engine, `support/job_evaluate::EvalRig`, candler `guard_cli::sync_environment` and `support/seam::sync_environment`. Show the keying in the report.
**Deliverables**: `crates/candler-core/src/testing/env.rs` (`evaluator_env`); `store.rs` (`mini_copy`); the migrated callers
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_run_context::/) | test(/^guard_comparability::/) | test(/^guard_seams::/) | test(/^guard_engine::/) | test(/^guard_evaluate_job::/)'` (expected: PASS); `cargo nextest run -p candler --test it --no-tests=fail -E 'test(/^guard_cli::/) | test(/^guard_input_seam::/) | test(/^guard_cli_evaluate::/)'` (expected: PASS)
**Commit**: `test(test-suite): build the mini store and the evaluator env once`

## Step 4: One driver wrapper, one client, one wait
**Goal**: `Graced`, the release-gated fake client and `until`, and their callers migrated.
**Implementation Logic**:
`Graced<D: HarnessDriver>` delegates every method once and overrides the stop grace and, optionally, the session hooks; it replaces `session_rig::Driver` and `wiring::WiringDriver`. The fake agent's lifetime becomes `Until::Exit` or `Until::Release(path)` and it exits on TERM; existing `sleep_s` scenarios keep their behaviour for now, since depth 1 moves them. `candler_testkit::until` replaces the three `wait_for`s and `all_gone`'s loop, with the callers' current limits (depth 1 raises them). No assertion changes.
**Deliverables**: `crates/candler-core/tests/it/support/driver.rs` (`Graced`); the fake agent's `Until` in `support/job_orchestrate.rs` and `support/wiring.rs`; `crates/candler-testkit/src/lib.rs` (`until`); the migrated callers
**Consistency Checks**: `cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_session::/) | test(/^guard_wiring::/) | test(/^guard_container_record::/) | test(/^guard_job_orchestrate::/) | test(/^guard_job_runtime::/)'` (expected: PASS); `cargo clippy -p candler-testkit --all-targets -- -D warnings` (expected: PASS)
**Commit**: `test(test-suite): one graced driver, one release-gated client, one wait`
