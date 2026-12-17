# Leaf report: classify the test-only `pub` items of `runner` (v0, joints 1 and 2)

Branch `test/pub-class-runner`, base `test/pub-classification` at `4de83198`. Basis for every
verdict: `__design__/architecture.md`, "What a crate exposes" (C1-C4, internal definition) and the
campaign rulings of the brief. A caller count or a test never decides a row. This section is
joint 1: no product code changed. Joint 2 and the counts of the tip are appended after the
coordinator's adjudication.

## Method

Every `pub` fn, struct, enum, type, const, `use` and method under `crates/candler-core/src/runner/`
was narrowed to `pub(crate)` locally (modules stay `pub mod`, fields and variants untouched; 179 lines;
reverted, the diff is kept in the scratch dir). Then `cargo check --workspace --keep-going`:

- **Pass 1** (non-test targets) listed what production code outside `runner` needs; those items were
  restored (not rows): `plan::{PlanError, experiment_of, check_cells, Levels, Levels::with_store, Force,
  PlanCtx, PlanMode, plan_runs, PlanOutcome, RunPlan}`, `references::{Resolved, resolve_each}`,
  `Runtime`, `evidence::provenance::EvalInfra`, `evidence::InputDigest` (the `candler` verbs `run`,
  `resolve`, `ps`, `preflight`, `supervise`). `candler-test-core::fixtures::store` (a test crate) also
  reaches `exec::seal::{SealStep, SealProgress, RawStreamFile, seal_run, seal_run_observed}`: a fixture,
  so rows.
- **Pass 2** (`--all-targets`, restoring each item the errors named, then re-running until clean) listed the items only tests and fixtures reach: the rows. The `private_interfaces` and
  `dead_code` warnings of the lib build gave the C4 facts and the unused items.
- A pass-1 run with all of `runner` narrowed named, by `private_interfaces`, what API signatures of
  other groups mention: `Runtime` (`JobBody`, `orchestrate_with`, `supervise_entry`, `ControlRunner`,
  `JobHost`), `RunOutcome` (`JobOutcome.runs`), `RunPlan`/`Resolved`/`InputDigest`/`PlanError`
  (`JobSpec`, `OrchestrateError`), `EvalInfra` (`JobServices`), `PlanOutcome` and `CellRun`
  (`jobs::orchestrate::session`, not README-listed), `ControlRef` (`ensure`, not README-listed).
  After the restores one fact is left: `Usage` is named by `RunOutcome.usage`.
- Slots (the `jobs` leaf's "held: runner"): narrowing `jobs::slots::{Slots, Slot, Holder, SlotInfo}` and
  `Slots` methods on top reaches only the rigs (below) and the lib tests.

The 65 inventory rows are the starting list only; the table below is what the oracle found.

## Verdict rules applied

- **Runtime is C4/C1** (it is the argument of `JobBody`, `orchestrate_with`, `supervise_entry`). The CLI's
  `supervise` reads one field, `rt.store`, and passes the rest on. Its other fields (`slots`, `docker`,
  `isolation`, `gateway`, `driver`, `pins`, `cells`, `eval_infra`, `supervisor`, `sink`, `job`) are state
  the orchestration carries: D1 below.
- **exec_run is internal**: a step of the job orchestration (one run of one cell). The operation a
  consumer starts is the job (`supervise_entry`, `orchestrate_with`); no README row and no design page
  names `exec_run`. `RunControl`, `JobMeter`, `ExecError` follow it (named by no API signature).
- `RunOutcome`, `RunStatus`, `Retry`, `Usage` are API: the run record inside `JobOutcome.runs`
  (C1 result, C4 for the field types).
- A constructor of `CellRun` is not an input a consumer builds (the orchestration builds the cells).

## Table

Guard ids: G1 `guard_run_exec` (core it), G2 `guard_run_evidence`, G3 `guard_declared_inputs`
(shared, only the tests naming rows), G4 `guard_run_plan`, G5 `guard_job_orchestrate` (rig
`support/job_orchestrate.rs`), G6 `guard_harness_facts` and rig `support/harness_facts.rs`,
G7 `guard_session` and rig `support/session_rig.rs`, G8 `guard_reference_plan`, G9
`guard_egress_proxy`, G10 `guard_controls`, G11 `guard_refusal_codes`, G12
`guard_container_e2e/preflight_e2e.rs` (real Docker), G13 `guard_container_e2e/create_e2e.rs`
(real Docker), G14 the driver conformance tests (`candler-harness/tests/it/conformance_shapes.rs`,
`candler-harness-claude-code/tests/it/{conformance,guard_claude_code_driver}.rs`,
`candler-harness-opencode/tests/it/{conformance,guard_opencode_driver,guard_layout}.rs`), G15
`candler-test-core/src/fixtures/store.rs` (fixture crate).
D1-D4 are doubts, set out below the table. "doc-named" = the leaf file names it.

| item (path under `runner/`) | kind | outside users | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `exec::ends::EndInput` + `new`, `with_client_exit`, `with_inspect`, `with_container_started`, `with_stop`, `with_deadline`, `with_gateway_failed`, `with_trace`, `with_collect_ok`, `with_attempt` | struct, 10 methods | G1 | internal | none (input of a private decision; the design's own example) | A | G1 | `exec/ends/tests.rs` |
| `exec::ends::TraceFacts` | enum | G1 | internal | none | A | G1 | field of `EndInput` |
| `exec::ends::End` (doc-named) | struct | G1 (type privacy only) | internal | none | A | G1 | result of the private classification; `RunOutcome` keeps `ended_by`, `invalid`, `retry` |
| `exec::ends::classify_end` (doc-named) | fn | G1 | internal | none | A | G1 | the decision itself |
| `exec::ends::Retry` | enum | G1 | **API** | C4 (`RunOutcome.retry`) | none | G1 | stays pub, documented |
| `exec::collect::RetryDecision`, `retry_decision` | enum, fn | G1 | internal | none | A | G1 | step; `exec/collect/tests.rs` |
| `exec::seal::seal_run`, `seal_run_observed`, `SealStep`, `SealProgress` | fn x2, enum x2 | G1, G15 | internal | none | A (G1), D3 (G15) | G1, G15 | seals a run into the store |
| `exec::seal::RawStreamFile` + `new` | struct, ctor | G1, G15 | internal | none | A, D3 | G1, G15 | input of the seal step |
| `exec::session::CloseRule` + `new`, `observe`, `due_at` | struct, 3 methods | G7 | internal | none | A | G7 (the close-rule tests) | step of a session cell; `exec/session/tests.rs` |
| `evidence::session::Idle` (doc-named; also re-exported `exec::session::Idle`) | enum | G7 | internal | none (no API signature names it) | A | G7 | both the item and the re-export narrow; the re-export line is `pub(crate)` |
| `exec::mod::exec_run` | fn | G7 (rig `session_rig`) | internal (decided with Runtime::slots) | none | held: rigs? D4 | G7 | one run of one cell, a step of `orchestrate_with` |
| `exec::ExecError` (also `cell::ExecError`, re-export) | enum | G7 (rig), G11 | internal | none | A (G11), held: rigs? (G7) | G7, G11 | error of the step |
| `runner::RunControl`, `JobMeter` + `new` | struct x2, ctor | G7 (rig) | internal | none | held: rigs? D4 | G7 | inputs of `exec_run` only |
| `exec::cell::CellRun::new`, `with_control` | ctor, builder | G7 (rig), G8, G9, G10 | internal | none (not an input a consumer builds) | A (G8, G9, G10), held: rigs? (G7) | G7-G10 | `CellRun` itself stays: C4 of `Runtime.cells` (D1) |
| `exec::cell::CellRun` | struct | G7-G10 | API (D1: C4 only while `Runtime.cells` stays pub) | C4 | none | G7-G10 | pub fields' types follow it (`Inputs`, `ControlRef`) |
| `plan::CellId` | type | G4, G9 | API (D1: C4) | C4 (`PlanOutcome` maps, `Runtime.cells`) | none | G4, G9 | stays pub; documented |
| `evidence::Inputs` (doc-named) | struct | G3, G7-G10, G12 | API (D1: C4) | C4 (`CellRun.inputs`) | none | G3, G7-G10, G12 | documented |
| `evidence::session::ControlRef` | struct | G7, G10 | API (D1: C4) | C4 (`CellRun.control`) | none | G7, G10 | documented |
| `evidence::Evidence`, `OutputDigest` | struct x2 | G2, G3 | internal | none | A | G2, G3 | input and element of the evidence step |
| `evidence::tree::tree_json`, `EvidenceError` | fn, enum | G2 | internal | none | A | G2 | `EvidenceError` named by `tree_json` only |
| `evidence::leak::input_leak` (doc-named) | fn | G2, G3 | internal | none | A | G2, G3 | step; `evidence/tests.rs` |
| `evidence::census::census` (doc-named), `CensusError` | fn, enum | G2, G6 (rig `harness_facts`) | internal | none | A (G2), held: rigs (G6 rig) | G2, G6 | |
| `evidence::census::census_instructions` | fn | G14 (claude-code, opencode driver guards) | internal, D2 | none | none yet: D2 | G14 | driver crates cannot move into the lib |
| `evidence::run::RunFacts` + `new`, `run_values` | struct, ctor, fn | G6 (rig `harness_facts`) | internal | none | held: rigs | G6 | |
| `exec::spawn::live_observer`, `LiveObserver`, `LiveHandle` + `observed`, `finish`, `LiveTrace` | fn, 3 types, 2 methods | G6 | internal | none | A | G6 | the guard builds a live reader by hand |
| `exec::spawn::RunStopper` + `new`, `request` | struct, ctor, method | G13 | internal | none | A (real Docker, moves to `exec::spawn::tests::e2e`) | G13 | D2 ruling; CI edits listed in joint 2 |
| `exec::stage_cell` | fn | G8, `guard_config_check` | internal | none | A | G8, `guard_config_check` | |
| `exec::mounted_inputs`, `mount_inputs` | fn x2 | G12 | internal | none | A (real Docker, `exec::tests::e2e`) | G12 | |
| `exec::apply_harness_env` | fn | G6 (rig `harness_facts`) | internal | none | held: rigs | G6 | |
| `exec::gather::collect_files` | fn | G14 (the three conformance files, `guard_layout`) | internal, D2 | none | none yet: D2 | G14 | |
| `exec::gather::collect_outputs` | fn | G3 | internal | none | A | G3 | |
| `order::seed_of`, `run_order` (re-export `runner::{seed_of, run_order}`) | fn x2 | G4, G5 (rig `job_orchestrate`) | internal | none | A (G4), held: rigs (G5) | G4, G5 | step; both narrow with the re-export |
| `runner::RunStatus` | enum | G5 | **API** | C4 (`RunOutcome.status`) | none | G5 | documented |
| `runner::JobGateway` | struct | rigs (type privacy) | API (D1: C4 `Runtime.gateway`) | C4 | none | rig `job_orchestrate` | |
| `plan::ExperimentLock` | struct | G4 (type privacy) | API | C4 (`PlanOutcome.lock`) | none | G4 | `path`: D3 |
| `jobs::slots::Slots`, `Slot`, `Holder`, `Slots::open`, `Slots::acquire` | struct x3, 2 methods | rigs `job_orchestrate`, `session_rig`, `job_store`, `guard_job_runtime`, `controls_e2e` | internal (Y of D1) | none (named by `Runtime.slots` and `exec_run` only) | held: rigs | rigs | narrowing is the rigs leaf's |
| `jobs::slots::Slots::try_acquire`, `held`, `SlotInfo` | 2 methods, struct | lib tests only (`evaluation/engine/tests.rs`, `slots/tests.rs`) | internal | none | A (`#[cfg(test)]`, they have no production caller) | lib tests | `read_holder` becomes test-only with them |

## Facts for items with a production user (not rows, all stay `pub`)

`PlanError`, `experiment_of`, `check_cells`, `Levels` (`with_store`), `Force`, `PlanCtx`, `PlanMode`,
`plan_runs`, `PlanOutcome`, `RunPlan` (C1: the input, result and error of planning a run, used by
`candler run`, `resolve`, `ps`, `preflight`); `Resolved`, `resolve_each` (C1, `candler resolve`/`run`);
`Runtime` (C1/C4 argument of `JobBody`); `EvalInfra` (C4: `JobServices.eval_infra`); `InputDigest` (C4:
`JobSpec.inputs`); `RunOutcome`, `RunStatus`, `Retry`, `Usage` (C1/C4: the run record). Each needs a
doc comment saying what a consumer uses it for, and the README gets a `runner` row.

## Unused `pub` items (no outside user at all, narrowed by the ruling)

All of them are `pub(crate)` already in the oracle build and compile, so each has an in-crate user or is
dead. None names a clause.

| file | items |
|---|---|
| `evidence/provenance.rs` | `provenance_values` |
| `evidence/session.rs` | `SessionEnd` (+`as_text`), `SessionMeasures` (+`new`), `control_values`, `session_values` |
| `evidence/mod.rs` | `TreeJson` (dead code: no user, duplicates `RunTree`; delete in its own `refactor` commit) |
| `exec/cell.rs` | `CellRun::with_evaluation_inputs`, `with_packages` |
| `exec/ends.rs` | `EndInput::with_input_leak`, `with_session_stop`, `with_session_hooks_incomplete`, `with_session_cap` |
| `exec/collect.rs` | `Finished`, `finish_attempt` |
| `exec/gather.rs` | `with_context_start`, `Spent` (+`usage`, `facts_tokens`), `spent`, `read_facts`, `Collected`, `collect_commands`, `collect_home`, `StreamRead`, `store_stream`, `read_stream`, `resolved_record`, `glob_regex` |
| `exec/mod.rs` | `compose_container` |
| `exec/session.rs` | `Clock`, `monotonic_clock`, `SessionConfig`, `session_config`, `Verdict`, `add_usage`, `SessionWatch` (+`new`, `feed_stream`, `feed_hook`, `verdict`, `snapshot`, `usage`), `SessionRun` (+`prepare`, `watch`, `start`), `SessionOutcome`, `SessionHandle` (+`finish`, `cap`, `hooks_incomplete`, `usage_counted`, `turns_counted`, `measures`), `session_end`, `CloseRule::is_due`, the `SessionEnd`/`SessionMeasures` re-export |
| `exec/spawn.rs` | `live_observer_with`, `LiveHandle::view`, `Started`, `RunStopper::stop`, `require_isolation`, `start_attempt` |
| `mod.rs` | `JobMeter::add`, `tokens`, `micro_usd` |
| `plan.rs` | `ExperimentLock::path` (dead: D3), `check_facts`, `check_secrets` |
| `references.rs` | `Tuple` |

Dead code the narrowing also exposed (not `pub` rows; reported, not touched): `PlanMode::Check`
and `ends::TraceFacts::FormatUnknown` are never constructed in production, `PlanOutcome.sealed` and
`StreamRead.observed` are fields never read, `references::reference_inputs` has no caller.

## Doubts

**D1. Is `Runtime` an opaque handoff, or a struct a consumer reads field by field?** The CLI's
`supervise` reads `rt.store` and passes `rt` to `orchestrate_with`; nothing else outside the crate
reads a field. Its 12 `pub` fields name `Slots`, `JobGateway`, `CellRun` (and through it `Inputs`,
`ControlRef`, `CellId`), `EvalInfra`, `Supervisor`, `PinStore`, `DockerDriver`, `Isolation`.
- X: the fields stay pub; every field type is API by C4 (`Slots`, `Slot`, `Holder`, `JobGateway`,
  `CellRun`...), each documented. No change to the rigs.
- Y: `Runtime` keeps a `store()` reader, the other fields go `pub(crate)`; `Slots`, `JobGateway`,
  `CellRun`, `CellId`, `Inputs`, `ControlRef` become internal (their constructors and guards as in the
  table) and the rigs that build `Runtime { .. }` need a test constructor: the `rigs` leaf.
My reading favours Y (the criterion's own words: a type a consumer builds or reads). The table is
written for Y where it says "D1" and I applied neither. The three rigs lines marked "held" stay until
the answer.

**D2. Are `collect_files` and `census_instructions` the conformance seam of the driver extension
point?** The driver crates' tests (G14) call them to prove that a driver's `CollectSpec`s select the
files it means and that the census names the instruction files its hook log shows. A driver
implements `HarnessDriver` (C3), and these two are how core reads what a driver answers; no README
row or design page names them, so C2 does not apply, and a guard of a driver crate cannot move into the
lib (it links a second `candler_core`). Internal and held, or API (C3-adjacent conformance helpers)?
I kept neither as `pub` "to be safe": the rows wait for the answer. If internal, those guards must
check the specs and the hook log as data, which is route B through the driver's own methods.

**D3. Three small items.** (a) `ExperimentLock::path` and its field are never read by any code:
delete with the field, or API (C4 accessor of information a consumer cannot reach otherwise)? (b)
`candler-test-core::fixtures::store` calls `seal_run*`, `SealStep`, `SealProgress`, `RawStreamFile`
to build sealed runs for every test that needs a stored run: a fixture crate, not a consumer. Rewrite
it on the public `store::run` writer (a change of a shared fixture, wide) or hold? (c) `TreeJson`,
`Slots::{try_acquire, held}`, `SlotInfo`: no production caller; delete or `#[cfg(test)]`?
I propose delete for `TreeJson` (duplicates `RunTree`) and `#[cfg(test)]` for the slots pair (a lib
test reads them).

**D4. `session_rig` is not one of the rigs the brief lists.** G7 builds `Runtime`, `CellRun`, `RunControl`,
`JobMeter` and calls `exec_run` through `support/session_rig.rs`. If it counts as a rig, the exec_run,
`RunControl`, `JobMeter`, `ExecError`, `CellRun::new/with_control` and `Slots::acquire` rows are "held:
rigs" until the `rigs` leaf; if it does not, G7 moves into the lib (`exec/session/tests.rs`, about
the 900-line `guard_session.rs`, with the rig included by `#[path]`, T4) and is the costly route.

## Guard routes

| guard | route | where it lands | needs |
|---|---|---|---|
| G1 `guard_run_exec` | A | `exec/ends/tests.rs`, `exec/collect/tests.rs`, `exec/seal/tests.rs` | the fixtures as data; `RawStreamFile::new` stays `pub(crate)` |
| G2 `guard_run_evidence` | A | `evidence/tests.rs` | the evidence tree fixtures |
| G3 `guard_declared_inputs` (tests naming `input_leak`, `collect_outputs`, `Evidence`) | A | `evidence/tests.rs`, `exec/gather/tests.rs` | other tests of the file keep using API |
| G4 `guard_run_plan` (`seed_of`, `run_order` tests) | A | `order/tests.rs` | |
| G5, G6 (rig half), G7 | held: rigs, D4 | stay | |
| G6 `guard_harness_facts` (live reader tests) | A | `exec/spawn/tests.rs` | |
| G8-G10 | A | `exec/tests.rs`, `references` and `plan` siblings | `CellRun::new` stays `pub(crate)`; a helper that builds a `CellRun` in `test_support` (written once for the three) |
| G11 `guard_refusal_codes` (ExecError tests) | A | `exec/cell/tests.rs` | |
| G12, G13 | A (real Docker), `exec::tests::e2e`, `exec::spawn::tests::e2e` | lib | CI edits in joint 2 |
| G14 | D2 | | |
| G15 | D3 | | |

Candidate `test_support` helper (needed by at least two moved guards): a `CellRun` builder (G8, G9, G10,
G7 if it moves). `references.rs` unit tests: fold their own `struct Silent` onto `test_support::events::Silent`.

## Filter and base counts

Filter (also in the scratch dir): the lib tests of `runner::`, plus the `it` tests of core named by a
row (`guard_run_exec`, `guard_run_evidence`, `guard_declared_inputs`, `guard_run_plan`,
`guard_job_orchestrate`, `guard_harness_facts`, `guard_session`, `guard_reference_plan`,
`guard_egress_proxy`, `guard_controls`, `guard_refusal_codes`, `guard_container_e2e`), plus the driver
conformance files of G14.

```
(package(candler-core) & kind(lib) & test(/^runner::/))
| (package(candler-core) & binary(it) & test(/^(guard_run_exec|guard_run_evidence|guard_declared_inputs|guard_run_plan|guard_job_orchestrate|guard_harness_facts|guard_session|guard_reference_plan|guard_egress_proxy|guard_controls|guard_refusal_codes|guard_container_e2e)::/))
| (package(candler-harness) & binary(it) & test(/^conformance_shapes::/))
| (package(candler-harness-claude-code) & binary(it) & test(/^(conformance|guard_claude_code_driver)::/))
| (package(candler-harness-opencode) & binary(it) & test(/^(conformance|guard_opencode_driver|guard_layout)::/))
```

Base counts (`cargo nextest list --run-ignored all`, ignored included): `candler-core` lib 3,
`candler-core::it` 100, `candler-harness::it` 6, `candler-harness-claude-code::it` 19,
`candler-harness-opencode::it` 21: 149. (The real-Docker guards of `guard_container_e2e` are `#[ignore]`.)

## Joint 2: outcome

Adjudication applied: D1 Runtime opaque in principle but its field types stay `pub`; D2 `census_instructions` internal; D3a/b/c; D4 session_rig is a rig.

### Deviation from D2

`collect_files` stays `pub` (with `OutputDigest`, `Evidence`-free): the four driver-crate conformance suites (`candler-harness`, claude-code and opencode `conformance.rs`, and opencode `guard_layout.rs`) hand it to the shared `Setup::with_collector`, and the layout guard runs the driver's file specs through the core's own matcher over a real tree. Held: rigs (driver crates). Rewriting them to assert their file specs as data would drop the matcher oracle. `census_instructions` is internal: the two driver guards now assert `loaded_instructions` as data, and a lib test pins the census composition. `collect_outputs` is internal.

### Held (stay `pub`), with the rig

Runtime and its field types, `exec_run`, `ExecError`, `RunControl`, `JobMeter::new`, `CellRun::new/with_control`, `Slots::open/acquire`: session_rig and job rigs. `seed_of`, `run_order`: job_orchestrate. `RunFacts`, `run_values`, `census`, `CensusError`, `apply_harness_env`: harness_facts. `live_observer` family: harness_facts plus the claude-code reader. `RunStopper`: create_e2e (job_orchestrate, job_store, run_plan). `stage_cell`: Rig plus the claude-code driver. `CloseRule`: guard_session replay. `seal_run*`, `SealStep`, `SealProgress`, `RawStreamFile`: candler-test-core fixtures. `collect_files` and `OutputDigest`: driver crates (above).

### Guards moved into the lib

| Guard | Now | Bite mutation that bit |
|---|---|---|
| b29 ends table | `runner::exec::ends::tests::b29_ends_table` | oom check switched off |
| b24 digest-equal output | `runner::evidence::tests::b24_digest_equal_output_is_a_leak` | compare paths instead of digests |
| empty-match leak | `...::declared_input_empty_match_is_no_leak_and_a_real_copy_is` | empty digest counted as a leak |
| b39 x2 (tree) | `runner::evidence::tests::b39_*` | env marker matches nothing |
| mount points not outputs | `runner::exec::gather::outputs::declared_input_mount_points_are_not_outputs` | input paths kept in outputs |
| census composition (new) | `...::the_census_records_the_files_a_driver_loaded_in_order_and_nothing_for_none` | empty list recorded for no files |
| workspace file in Docker (was `preflight_e2e`) | `runner::exec::tests::e2e::workspace_file_reads_and_refuses_a_write_in_docker` | input mount made read-write |

Each: green, red under its mutation (restored from a copy, touched), green. `retry_decision`/`RetryDecision` was removed with its only caller (the ends test), since nothing in production used it; the retry column of the table pins `Retry`.

### Docker runs (under the campaign lock, released)

Cold green 2.3 s test time (26 s with the build), red 1.2 s, green again 1.3 s (11 s with rebuild).

### CI edits Eliott must make (I did not touch these files)

`e2e-guards.txt` is generated, not written: its non-comment lines are the output of `cargo nextest list -p candler-core -p candler --test it --run-ignored only -E '<filter>' --message-format oneline`, and the Gates job (`ci.yml:115-126`) regenerates and diffs it. `--test it` selects the `it` binaries only, so a lib-binary guard would never be listed and the diff would fail. Both the listing and the run must select the lib binary too.

1. Make the filter select the lib guard. In `.config/nextest.toml` (serial group, line 20) and in the `# filter:` line of `.config/e2e-guards.txt`, append, identically and character for character (the Gates job greps the nextest line for the file's text): `| (binary_id(candler-core) & test(/^runner::exec::tests::e2e::/))`. The filter is then `test(/^guard_container_e2e::/) | (test(/^guard_cli_e2e::/) & !test(/^guard_cli_e2e::shim_refusals::/)) | (binary_id(candler-core) & test(/^runner::exec::tests::e2e::/))`.
2. Select the lib binary where the listing and the run are made: replace `--test it` by `--lib --test it` in the `cargo nextest list` of the Gates step of `ci.yml` (line 121), in the regeneration command of the `e2e-guards.txt` header (line 9), and in the `cargo nextest run` of `container-e2e.yml` (line 67). With `-p candler-core -p candler --lib --test it`, nextest lists the lib guard as `candler-core runner::exec::tests::e2e::workspace_file_reads_and_refuses_a_write_in_docker`.
3. Regenerate `.config/e2e-guards.txt` with the header's command: `{ grep '^#' .config/e2e-guards.txt; cargo nextest list -p candler-core -p candler --lib --test it --run-ignored only -E '<filter>' --message-format oneline --color never; } > .config/e2e-guards.new && mv .config/e2e-guards.new .config/e2e-guards.txt` (then add back the Linux-only b09 line on a Mac, as the header says). This removes the `guard_container_e2e::preflight_e2e` line and adds the lib line.
4. Until these edits are made, the stale `preflight_e2e` line of `e2e-guards.txt` keeps the Gates job red (the listing no longer has it).

### BREAKING CHANGE footer of `5b33c915` is incomplete

The footer misses these `gather.rs` items, all narrowed from `pub` to `pub(crate)`: `with_context_start`, `Spent` (with `usage` and `facts_tokens`), `spent`, `read_facts`, `Collected`, `collect_commands`, `collect_home`, `StreamRead` (its never-read field `observed` is also removed), `store_stream`, `read_stream`, `resolved_record` and `glob_regex`. (`collect_outputs` is named in the footer; `collect_files` and `OutputDigest` stay `pub`.) The PR body should carry this sentence. The complete list is the `-pub` lines of `git show 5b33c915 -- crates/candler-core/src`.

### Counts (filter of joint 1, `--run-ignored all`)

Base: lib 3, core::it 100, harness::it 6, claude-code::it 19, opencode::it 21 = 149. Tip: lib 11, core::it 93, 6, 19, 21 = 150. Lib +8: seven guards moved in, plus the new census test. core::it -7: the moved guards (b29, b24, empty-match, two b39, mount points, preflight_e2e). Net +1 is the new census test. All 135 non-ignored tests of the filter pass; clippy `-D warnings`, `cargo doc -D warnings` and the linux-target check are clean.

### Observations for the close

`ExperimentLock::path` is read by nothing (kept API, now documented in the README row). `PlanMode::Check` is never constructed. `TraceFacts::FormatUnknown` is never constructed outside tests (kept under a test-only `expect(dead_code)`). `PlanOutcome.sealed` is never read. `StreamRead.observed` was never read and is removed. `reference_inputs` is private with no caller. `Runtime::store()` is left to the rigs leaf. `references.rs` still has its own `Silent` rather than `test_support::events::Silent` (not folded). `guard_run_exec` keeps only the b30 sealed-layout test. The ends test sits in `exec/ends/tests.rs`, the gather test in `exec/gather/outputs.rs` (the file already had an inline `tests` module).
