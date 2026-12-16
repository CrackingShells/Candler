# Seam review, depth 0, v0

Scope: `git diff fa0b6d3a..test/test-suite` (suite_rules + support_foundation), seam with `fix/controls-verdict`
(`git merge-tree` against the tip merges clean). Read-only; no build run.

Verdict: INTEGRATE, with two small coordinator fixes before the depth-1 dispatch (F1, F2). No blocking defect in the diff.

## Q1 Duplicates and dead code
- F-a (minor) `tests/it/support/harness_facts.rs:214` `digest_of(c: char)` is a second copy of
  `candler_core::testing::ids::digest_of` (same body: `sha256:` + 64 x c). Used once, line 288. The foundation migrated
  the `Silent` of this same file (diff hunk at line 379) and missed the neighbour. Replace by the `ids` item.
- F-b (minor) `guard_known_truth.rs:62` builds the request id with `format!("01926b3a-7c3e-7a1b-8c4d-{n:012x}")`,
  the body of `testing::ids::request`. Same file is already on `testing::ids::digest_text`. Depth-1 known_truth touches it.
- F-c (for depth 1 / campaign 2) The foundation has no outcome-record or analysis-spec builder, and the copies survive:
  the JSON `record(...)` helper (`"expectation_id": expectation`) in 7 files: `guard_known_truth:56`, `guard_seams:161`,
  `candler/guard_analyze:153`, `guard_cli:38`, `guard_cli_surface:361`, `guard_golden_design:214`, `guard_inspect:66`
  (plus `guard_stats:308`, `guard_analysis_report:151`, `guard_diff:72`, `guard_store:72`). `Spec` + `manifest(spec)` with the
  clean-provenance override block is copied between `candler-core/tests/it/guard_analysis_report.rs:74` and
  `candler/tests/it/guard_analyze.rs:67`. They sit in two crates, so only `candler_core::testing` can hold one copy.
  The leaf report (fix round 6) says only `record_by` moved to `OutcomeRecord::builder()`.
- F-d (minor) `Silent` copies in unit-test modules: `src/runner/references.rs:272`, `src/supervise/git.rs:331` (cfg(test), no
  `test-support` feature in the unit-test build, so a real constraint); production sinks `candler/src/commands/{preflight,resolve}.rs`
  `Silent`, `evaluation/engine/mod.rs:215 Quiet`, `controls.rs:514 NullSink` are not test code. Leave.
- Dead/unused: none found. Every pub item of `testing/**` has a caller outside `testing/` (ran a name count per item; `seal_files`
  and `binary_key` have exactly one, both real). No new `#[allow]`; the `#![expect]` in `testing/mod.rs` and the two `#[expect]` in
  `store.rs` carry reasons. No stray files (the added files are the leaf's two reports, `testing/**`, `driver.rs`,
  `guard_test_templates.rs`). `Until::After` is live now (guard_container_record:556, 833) and becomes dead after stop_timing (Q4).
- F-e (minor) `candler-testkit/Cargo.toml` description still says "Tree helpers"; the crate now holds the suite's one wait.

## Q2 AGENTS.md section Tests
Every name exists with that spelling: `candler_testkit::until` (lib.rs:153), `candler_core::testing` (lib.rs, `cfg(all(unix,
feature = "test-support"))`), `CloseRule` (runner/exec/session.rs:118), `Scheduler::with_clock` (jobs/orchestrate/schedule.rs:102),
`RunManifest::builder` (schemas execution.rs:3043), `RunWriter` (store/run.rs:39), `seal_run` (runner/exec/seal.rs:62). The anchor
`#what-sane-work-means-in-candler` exists (AGENTS.md:6). "candler-testkit std only" matches its Cargo.toml. No contradiction with
controls_verdict (its architecture text now says the run-loop guards own the close timing, as the rule does).
- Do not name `poll` in AGENTS.md. Its doc (`candler-testkit/src/lib.rs:128`) already licenses "or asserts that the check does not
  hold", and that clause is the door: `guard_job_runtime.rs:308` is `!poll(200ms, ..)`, a 200 ms absence window, in a campaign that
  removes those. Reword the doc to the "act before failing" use only (F2).
- Optional (minor): one clause naming `Graced` and the release-gated client, so a depth-1 agent who reads only AGENTS.md finds them.

## Q3 What depth-1 leaves will find
- `until`: shape `until(what, limit, check)`, panics. R03 gave `until<T>(.. -> Option<T>) -> T`; every caller re-reads after the
  wait. Fine. Limits below 30 s remain: `guard_wiring.rs:219` (10 s), `guard_job_runtime.rs:300,322` (5 s), `guard_supervise.rs:548,940`
  (hand loop, 10 s), `guard_container_record.rs:680,841` (hand loops, 10 s, they cancel before panicking: that is `poll`'s use).
  stop_timing owns all of them. `guard_supervise.rs:226 settle` (async wrapper) stays local; fine unless guard_engine needs it too.
- `Graced`: `Graced::session(hooks)` fixes the grace at 1 s; `Graced::planning(plan)` has `grace: None`, i.e. the OpenCode driver's
  own grace. stop_timing's "short grace" needs `Graced { grace: Some(..), ..Graced::planning(plan) }` (fields are pub, so it works), but
  `support/wiring.rs:420` builds `Graced::planning(plan)` with no way to pass a grace through `Scenario`/`run`. R03 said ~200 ms.
  A `with_grace` on `Graced` and a `grace` on `Scenario` is the minimal addition (F1).
- Release-gated client: `Until::Release(name)` works (fake-docker `<verb>.release`, exits 0 on TERM). Nothing writes the gate:
  the leaf report says "no release helper". stop_timing gate 3 needs "the test writes the release after the cancel", and the
  gate name `"agent.release"` is a literal in two files (guard_wiring:208, guard_container_record:669). Without a
  `Rig::release(name)` the leaf hand-writes `fs::write(rig.canned().join(..))` three times. Also: guard_wiring already uses
  `Release` at :208 (the 87 s row may already be fixed or never reproduce; the leaf must measure before it edits).
  Ownership: `Until`/`Rig` live in `support/job_orchestrate.rs` and `support/wiring.rs`, owned by no depth-1 leaf, and the
  level-1 README says depth 1 adds no helper outside the foundation. (F1)
- The fake's gate loop has no ceiling: a test that panics before writing the file and before a stop leaves `sleep 0.1` loops until the
  supervisor's marker sweep. Minor; a 600 s ceiling in `fake-docker` would bound it.
- Manifest builder for known_truth: sufficient. `guard_known_truth.rs:27 manifest` is already `RunSpec` + `clean_provenance` + `treatment`.
  The gap is the record builder and `view` (F-c): known_truth's gate "fixtures from the foundation or one shared module with
  guard_analysis_report" can be met in the core crate only, which leaves the `candler` crate copies. Decide now where it lands.
- session_timing: `CloseRule` + injected clock + `replay` (guard_session:721) exist; `Graced::session` fits. No gap seen.
- e2e_tier uses only `until` and the fake model; no foundation dependency beyond `poll`/`until` (already migrated at i8_e2e:389,
  parity_e2e:258, which it deletes/merges).

## Q4 Wall-clock doors
- `Until::After(secs)` (support/job_orchestrate.rs:129, `start.delay`): two users, `guard_container_record.rs:556`
  (stopped_run_has_its_agent_recorded...) and `:833` (stop_that_races...). stop_timing step 1 rewrites both on `Release`; it
  should then delete the variant and its `start.delay` branch (job_orchestrate.rs:664).
- Second door, unowned: `Rig::new(delay_s)` (`run.delay`), used with 30 at `guard_job_orchestrate.rs:168` (b34, "the fake run
  sleeps thirty seconds") and `guard_image.rs:92` (`build.delay` = 1). No depth-1 leaf owns guard_job_orchestrate. Give b34 to
  stop_timing by amendment (it is a stop/cancel guard on the same rig) or list it for campaign 2; either way remove `Rig::new`'s
  parameter once unused.
- `poll`: the door is the doc clause quoted in Q2 and its one negative use, `guard_job_runtime.rs:308`. stop_timing (owns
  job_runtime and `all_gone`) should replace it with one plain `!all_gone(&tree[2..])` after the group is gone: the detached process
  is state nobody kills, so a window adds no evidence. Other poll users (job_runtime:140, evaluate_job:381, cli_evaluate x3,
  i8_e2e:389, parity_e2e:258) act before failing; they are the intended use.

## Fixes before dispatch (coordinator)
F1. Add `Graced::with_grace(Duration)`, a `grace` on `Scenario`/`wiring::run`, and `Rig::release(name)` (writes the gate in
    canned); use the helper at the two literal sites. Small, in `support/**`, which the foundation owns.
F2. Reword `poll`'s doc to drop the negative-check clause; replace `guard_job_runtime.rs:308` (or leave it to stop_timing and say
    so in its brief). Replace harness_facts `digest_of` and known_truth's request-id literal by `ids` (F-a, F-b).
Everything else goes to the leaf named above.
