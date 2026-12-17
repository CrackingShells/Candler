# Leaf report: classify the test-only `pub` items of `evaluation` and the harness crates (v0, joint 1)

Branch `test/pub-class-evaluation_harness`, base `test/pub-classification` at `1df6faac`. Basis for
every verdict: `__design__/architecture.md`, "What a crate exposes", and the campaign rulings in the
brief. A caller count or a test never decides a row. This section is joint 1: no product code
changed. The joint 2 sections (guards, red runs, counts on the tip, CI edits) are added after the
adjudication.

## Method as run

1. Every `pub` fn, struct, enum, const, trait, type, `pub use` and method under
   `crates/candler-core/src/evaluation/` and `crates/candler-harness*/src/` (143 + 166 + 25 + 15
   declarations; fields and variants excluded) was narrowed to `pub(crate)` by one `sed`. `pub mod`
   lines were left alone.
2. **Pass 1**: `cargo check --workspace --keep-going --message-format json` (lib and bin targets
   only), looped to a fixpoint. Each E0603, E0624, E0364 and E0365 names the item "defined here";
   a script restored that item (and its re-export line). A "type `X` is private" error (a restored
   function whose signature names `X`) restored `X`. 164 restorations over 9 rounds: these are the
   items a non-test user outside the crate needs (the harness crates are consumed by the core, the
   CLI and the fixtures). They are not rows; 207 declarations stay `pub` on that basis (35 in
   `evaluation`, 172 in the harness crates, `pub mod` lines included).
3. **Pass 2**: the same loop with `--all-targets`. What it restored, 68 lines, is what only tests
   reach: the rows (62 items and 6 `pub use` lines that follow them). 74 declarations were still
   narrowed when it was clean: no user outside the module's crate at all (the "unused" group).
4. With every row and every unused item narrowed, a lib/bin check gave the warnings: 4
   `private_interfaces` (C4 facts) and 12 `dead_code` (items no production code calls); see the
   notes. The tree was reverted (`git checkout -- crates`, nothing else was uncommitted).

The scripts are in the scratch directory; they only edit lines that start `pub` and restore them.

## Facts that decide several rows

- **C4 chains** (the four `private_interfaces` warnings once the rows were narrowed):
  `ClientError` is the `source` of `EvaluateError::Describe`; `PlanError` is the field of
  `EvaluateError::Plan`; `NeedError` is the `source` of `RegistryError::Need`; `EvaluateReport` is
  the `report` of `jobs::runtime::evaluate::EvaluateJobOutcome`. `EvaluateError` and `RegistryError`
  stay `pub` (non-test users outside the crate), so these four are API by C4.
- **Dead code** once narrowed: `engine::evaluate` and its `Quiet` sink (production calls
  `evaluate_reporting`), `file_rule_keeps`, `EnvironmentStep::with_path`, `Equivalence::sha256`,
  `rule_names`, `CellKey::digest`, `Selection::get`, `is_empty`, `Client::{with_clock,
  with_graces, with_describe_deadline}`, `Action::http`, `CollectSpec::command`,
  `EnvEntry::secret`, `HarnessId::as_name`, the `SUPPORTED`, `READER` and `LIVE_READER` constants.
- **README rows**: `candler-harness-claude-code/README.md` names `ClaudeCodeReader`,
  `ClaudeCodeReader::new()`, `READER`, `SUPPORTED` and `detect::detect` (C2); `candler-harness`
  README names every type of `spec`, `HarnessDriver`, `DriverError`, `TraceReader`, `FrameIn`,
  `ReaderError`. `candler-harness-opencode` has no README; its crate doc lists `OpenCodeDriver`,
  `OpenCodeLiveReader`, `OpenCodeExportReader`. `crates/candler-core/README.md` §Public modules has
  no `evaluation` row.

## Table: rows (only tests reach them)

Guard ids (all in `crates/candler-core/tests/it/` unless a crate is named): PC `guard_protocol_client`
(2 tests), EN `guard_engine` (13), RG `guard_registry` (3), DF `guard_diff` (4), SL `guard_selection`
(2), RC `guard_run_context` (12), RF `candler/tests/it/guard_run_context_files` (2), RX
`guard_refusal_codes` (shared, only the rows that name these errors), ST `guard_stats` (one use), SE
`guard_session` (shared), RD `candler-harness-claude-code` `guard_reader`, IG `candler`
`guard_ingest`, DA `candler` `guard_driver_answers`, SS `candler-harness` `guard_session_id`, CS
`candler-harness` `conformance_shapes`, SP `candler-harness` `support/mod.rs`, GS `guard_supervise`,
CR `isolation/container/run/tests.rs` (lib), SR `support/session_rig.rs`, JE `support/job_evaluate.rs`.
D1 to D6 are doubts, set out below.

| item (path) | kind | outside users (tests) | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `client::UnreportedReason` (+ `code`) | enum, method | PC | internal | none | A | PC | accounting of one request; `engine::{run,write}` read it |
| `client::Unreported` (doc-named) | struct | PC | internal | none | A | PC | design prose says "Unreported items"; it names no item (same reading as `assemble`, D4) |
| `client::ItemOutcome` | enum | PC | internal | none | A | PC | |
| `client::ClientOutcome` | struct | (named by `Client::evaluate`) | internal | none | A | PC | result of a step of the engine |
| `client::EvaluatorCommand` (+ `new`, `env`, `cwd`) | struct, 3 methods | PC | internal | none | A | PC | input of the client; the engine builds it |
| `client::Client` (+ `new`, `evaluate`, `with_graces`) | struct, 3 methods | PC | internal | none | A | PC | the protocol client the engine drives; a consumer implements the evaluator (schemas protocol, C3), never the client. `with_graces` is dead once narrowed: `#[cfg(test)]` |
| `client::ClientError` | enum | PC, RX | **API** | C4 | none | PC, RX | `EvaluateError::Describe::source`; RX unchanged |
| `context::assemble` (doc-named), `Assembled`, `AssembledFile`, `AssembledInput`, `Served` | fn, 4 types | RC, RF | internal | none | A (RC); RF held, D4 | RC, RF | steps of `evaluate`: the run context an evaluator gets. The doc-named reading is a backticked word of the design, not a documented entry point (D4) |
| `context::materialise`, `Workspace` | fn, struct | RC, RF | internal | none | A (RC); RF held, D4 | RC, RF | step |
| `context::union_needs` | fn | RC | internal | none | A | RC | step |
| `context::ContextError` | enum | RC, RX | internal | none | A (RC and the RX rows that name it) | RC, RX | no `pub` signature names it (no `private_interfaces`) |
| `engine::evaluate` (doc-named) | async fn | EN | D1 | C1 per the leaf text | see D1 | EN | no production caller (`dead_code`); a 5-line wrapper over `evaluate_reporting` with a sink that drops events |
| `engine::evaluate_reporting` | async fn | EN | D1 | C1 | see D1 | EN | the one the job host calls (`jobs::runtime::evaluate`) |
| `engine::EvaluateRequest`, `EvaluatorSlots` | structs | EN | D1 | C1 (input) | see D1 | EN | |
| `engine::EvaluateReport` (+ `to_document`), `FailedRequest` | struct, method, struct | EN, JE | D1 | C1 (result), C4 | see D1 | EN, JE | `EvaluateReport` is also the C4 fact above |
| `engine::plan::{Batch, RunPlan, applies, plan}` | structs, fns | SR (`RunPlan`) | internal | none | `RunPlan`: held, rigs (`session_rig`); others A, no guard names them | SR | steps; `Batch`, `applies`, `plan` have no outside user at all |
| `engine::plan::PlanError` | enum | RX | **API** | C4 | none | RX | `EvaluateError::Plan::0` |
| `registry::EnvironmentStep::with_path` | method | RG | internal | none | `#[cfg(test)]` | RG | dead once narrowed; `EnvironmentStep` itself stays (consumer registers it) |
| `registry::NeedError` | enum | RX, RG | **API** | C4 | none | RX, RG | `RegistryError::Need::source` |
| `registry::{CheckedEntry, CheckedSuite, CheckedSuite::entries, Registry::check_suite}` | 2 structs, 2 methods | RG | internal | none | A | RG | the suite check is a step of `evaluate`; `Registry::load` stays |
| `selection::diff::Equivalence::from_bytes` | method | DF | internal | none | A | DF | the CLI builds an `Equivalence` through `Equivalence::load`; no consumer builds one from bytes |
| `selection::diff::Equivalence::sha256` | method | DF | internal | none | `#[cfg(test)]` or delete (dead) | DF | `EquivalenceRecord` carries the digest |
| `selection::rates::CellKey::new` | method | ST | internal | none | B: ST reaches it through `rates`/`rates_toml` | ST | constructor only a test calls |
| `selection::rates::CellKey::digest` | method | SL | internal | none | A or delete (dead) | SL | |
| `selection::select::{I4Key, I4Violation, Selection::violations}` | 2 structs, method | SL, EN | internal (D5) | none | A | SL, EN | I4 facts of the selection step |
| `candler-harness-claude-code::ClaudeCodeReader` (doc-named) and `::new` (doc-named) | struct, method | RD, IG, many | **API** | C2 | none | RD and others | README row names both |
| `candler-harness-claude-code::READER` | const | RD | **API** | C2 | none | RD | README row; RD should compare against the text written as data |
| `candler-harness-claude-code::supported` (doc-named) | fn | IG | internal | none | B: IG reaches it through `ClaudeCodeDriver::supported()` (the `HarnessDriver` method, C3); the README names `SUPPORTED`, not the function | IG | |
| `candler-harness-claude-code::detect::init_version` | fn | IG | internal | none | B through `detect::detect` (C2) | IG | `detect::detect` itself stays (README) |
| `candler-harness-claude-code::session::Tracker` | struct | SE | internal | none | B through `ClaudeCodeDriver::session_tracker()` | SE | |
| `candler-harness::spec::EnvEntry::secret` | method | CR | **API** | C4 (D2) | none | CR | `EnvEntry` is `#[non_exhaustive]` and a driver builds it: the constructor is the only way for another crate |
| `candler-harness::spec::Action::http` | method | GS, SP | **API** | C4 (D2) | none | GS, SP | `Action::Http` is `#[non_exhaustive]`: the constructor is the only way for a driver to return an HTTP action |
| `candler-harness::spec::CollectSpec::command` | method | CS, SP | **API** | C4 (D2) | none | CS, SP | same, for `CollectSpec::Command` |
| `candler-harness::spec::CommandSpec::with_session_id`, `Action::with_session_id` | 2 methods | SS, CS | internal | none | A for SS (`spec/tests.rs`, the test uses no driver); B for CS through the wrapper the core calls | SS, CS | step of the wrapper |
| `candler-harness::spec::HARNESS_IDS` | const | DA | internal | none | B: DA states the two ids as data | DA | |
| `candler-harness::spec::Cell::get` | method | SP, SR | internal | none | held: rigs (`session_rig`); SP follows | SP, SR | `Cell::value` gives the same fact as a plain `Value` |

Carry-over of `inputs` (A1). They are in `candler-core`, not in this group's files, but the leaf
narrows them: `resolve::paths::settings_set_by` (users: `guard_silent_acceptance`) and
`resolve::paths::refuse_unanswered` (users: the guards of the two driver crates). Routes in D3.

## Table: unused `pub` items (no user outside the crate; ruling A1: narrowed unless a clause applies)

| group | items | verdict | clause |
|---|---|---|---|
| client | `Unreported::expectation_id`, `Clock`, `SystemClock` (+ its re-export), `DEFAULT_CANCEL_GRACE`, `DEFAULT_DESCRIBE_DEADLINE`, `EvaluatorCommand::run`, `Client::{describe, with_clock, with_describe_deadline}` | internal | none |
| context | `Assembled::{run, store_root, files, inputs, metadata}`, `Workspace::{prepare, root, outputs_dir}`, `FileRule` (+ `new`, `keeps`), `file_rule_keeps` (dead: delete), `RunPart` | internal | none |
| engine | `pending_runs`, `REQUEST_DEADLINE_MARGIN` | internal | none |
| registry | `Plugin::new`, `Registry::plugin` | internal | none |
| selection | `Equivalence::{row_count, rule_names}`, `fields::*::{of, normalised, value_equals, is_error}`, `Selection::{outcomes, is_empty}`, `I4Key::of`, `Selection::get` | internal | none |
| claude-code | `detect::{sample_version, detect}`, `discovery::{EXCLUDED_DIRS, exclusion_patterns}`, `PINNED`, `SUPPORTED`, `prepare::{render_settings, render_hook_files, render_instructions, has_global, render_mcp}`, `session::spec` | internal, except `SUPPORTED` and `detect::detect`: **API (C2)**, README rows | |
| opencode | `OpenCodeExportReader` (+ `new`), `OpenCodeLiveReader` (+ `new`), `SUPPORTED`, `VALIDATED`, `LIVE_READER`, `EXPORT_READER`, `EXPORT_STREAM`, `supported` (doc-named) | `supported`, the constants: internal; the two readers: D6 | none; D6 |
| harness | `mcp::by_name`, `EnvEntry::new`, `PermissionMode::{ALL, from_text}`, `EffortLevel::{ALL, from_text}`, `HarnessId::as_name`, `Cell::{value, text, required_text}`, `render_prompt`, `CommandSpec::uses_session_id` | `EnvEntry::new`, `from_text` x2, `Cell::{value, text, required_text}`: **API** (C4: types of `spec` in the README that a driver builds or reads; the criterion's own `EffortLevel::from_text` example). `ALL`, `by_name`, `render_prompt`, `uses_session_id`: internal. `HarnessId::as_name`: delete (dead; `Display` gives the name) | C4 / none |

`pub mod` lines: `evaluation::{client, context, engine, registry, selection}` and
`selection::{diff, fields, rates, select}` stay `pub mod` while an item inside stays `pub`; a
module whose last `pub` item is narrowed becomes `pub(crate) mod` at joint 2 (none expected in
`evaluation` but `context`, whose `ContextError` and steps all go internal, and perhaps `client`
once `ClientError` is re-exported elsewhere: both stay `pub mod` only if an API item remains).
`crates/candler-core/README.md` gets an `evaluation` row at joint 2.

## Doubts for the coordinator

**D1. Is `engine::evaluate` the operation, or is the operation the job?** The leaf says `evaluate`
is an operation (C1). §Operation API gives `evaluate` "suite + run selection, output job id, a
job": the consumer (the CLI) starts a job and never calls the engine; `jobs::runtime::evaluate`
(in-crate) calls `evaluate_reporting`. Read that way, `evaluate`, `evaluate_reporting`,
`EvaluateRequest`, `EvaluatorSlots` and `EvaluateReport` are steps of the job's body (internal, EN
goes route A, or route B through the job by `guard_evaluate_job`); only `EvaluateError` and the
C4 chain stay. Read the leaf's way they are API (C1) and EN stays under `tests/`. Apart from the
verdict: `evaluate` has no production caller and duplicates `evaluate_reporting` with a `Quiet`
sink (campaign ruling: delete it with its guard's dependent half; EN calls `evaluate` in most of
its 13 tests). I applied neither.

**D2. Three constructors with no driver caller.** `EnvEntry::secret`, `Action::http`,
`CollectSpec::command` are dead once narrowed, and no driver in the workspace calls them. They are
API by my reading of the ruling "a constructor of a C4 type is API only if the type is an input a
consumer must build": the three types are `#[non_exhaustive]` outputs a driver author builds, so
the constructor is the only way across a crate. If instead a driver author may be given struct
literals, they are `#[cfg(test)]`.

**D3. Routes of the carry-over guards.** Both driver-crate guards (`claude_code_refuses_codemode_true`
in `guard_claude_code_driver`, the `sse` refusal in `guard_opencode_driver`) call
`refuse_unanswered(&Driver::new(), &Cell)`; they cannot move into the lib (they use the driver
crate). Proposal: route B through `HarnessDriver::answer(AgentSetting::…)` (C3), which carries the
reason text the guards pin and is the line their Bite names; the path-to-setting mapping
(`settings_set_by`) is pinned by the `at_set_by` row of `guard_silent_acceptance`, which I would
move (route A) into `resolve/paths/tests.rs` (the row builds a `Cell` and needs no driver crate).
What no guard would pin any more is the composition (a set path, mapped to its setting, answered
`Refused`, refused with the driver's id). `plan_runs` with a driver observes it, but builds on the
`support::run_plan` rig (held for `rigs`). Is that loss acceptable until `rigs`, or do the two
items stay `pub` "held: rigs"?

**D4. RF (`candler` `guard_run_context_files`) and the doc-named `context::assemble`.** RF reaches
`assemble` and `materialise` through the CLI crate's `cli_run::World` rig; it cannot move into the
core lib. B would be a rewrite through `candler evaluate`, which is the only consumer path to the
run context. Do the two items stay `pub` for it (held, naming that rig, although `rigs` lists only
core's job rigs), or do I rewrite RF as a core lib test over a store built by `test_support`? The
design names `assemble` only as a backticked word in prose, not as an entry point.

**D5. `Selection::violations` and `I4Violation`.** The facts of the I4 invariant are read by the
engine (in-crate) and surface as a refusal; a consumer cannot read them otherwise. If a consumer
that composes `select` should see them, C4 makes them API; I read the refusal as the consumer's
view and made them internal.

**D6. The two OpenCode readers.** `OpenCodeLiveReader` and `OpenCodeExportReader` (and their
`new`) have no user outside the crate; the crate doc (not a README, the crate has none) lists them
beside the driver. By analogy with `ClaudeCodeReader` (README row, C2) they would be API: a library
user who normalises a stored OpenCode stream builds a reader. I classified them internal (no
README row) pending your ruling; the `candler-harness` README also says "three modules" where seven
are `pub mod`, which is out of scope here.

## Guard routes and candidate `test_support` helpers

| guard | route | where it lands | needs |
|---|---|---|---|
| PC (2 tests) | A | `evaluation/client/tests.rs` | `test_support::process` (exists), the `Silent` event fake of `candler-test-core` by T4 |
| RG (3) | A | `evaluation/registry/tests.rs` | `Silent`, `copy_tree` |
| DF (4), SL (2) | A | `evaluation/selection/tests.rs` or per module | `fixtures::ids` (`digest_of`, `request`) by T4 |
| RC (12) | A | `evaluation/context/tests.rs` | `test_support::legacy`; `sealed_run` (now in `tests/it/support/`) moves to `test_support` |
| EN (13) | none (D1) or A | `tests/it/` or `evaluation/engine/tests.rs` | `Recorder`, `evaluator_env`, `legacy` |
| RX rows of the four errors | `ClientError`, `PlanError`, `NeedError` stay; `ContextError` rows A | `context/tests.rs` | codes written as data |
| SS | A | `candler-harness/src/spec/tests.rs` (needs `spec.rs` to become `spec/mod.rs` or a `#[path]` sibling) | none |
| CS, IG, SE, RD, DA | B | stay | data for expected values |

Shared helpers needed by at least two moved guards: the `Silent` and `Recorder` event fakes (PC,
RG, EN), `fixtures::ids` (DF, SL), `sealed_run` (RC, maybe RF).

## Filter and base counts

Filter (the scratch file `filter.txt`), run on the base with `cargo nextest list`:

```
package(candler-harness) | package(candler-harness-claude-code) | package(candler-harness-opencode)
| (package(candler-core) & (test(/^evaluation::/) | test(/^guard_(protocol_client|engine|registry|diff|
  selection|run_context|refusal_codes|silent_acceptance|session|harness_facts|run_evidence|seams|reader|
  stats|supervise|evaluate_job|ingest)::/)))
| (package(candler) & test(/^guard_(run_context_files|driver_answers|ingest)::/))
```

Base counts (none ignored): `candler-core` lib 1, `candler-core::it` 109, `candler-harness-claude-code` lib
2, its `it` 24, `candler-harness-opencode` lib 1, its `it` 21, `candler-harness::it` 13, `candler::it`
25; total 196. The tip run must differ only by the guards that moved (lib tests gain what `it`
loses), and the report will name each difference.

## Joint 2: result

Rulings D1 to D6, the deletion of `HarnessId::as_name` and I5 are applied as the coordinator
adjudicated them.

### Narrowing

Each internal item is `pub(crate)`, private or deleted; each API item has a doc comment.

- Deleted: `engine::evaluate`, `Quiet`, `HarnessId::as_name`, the opencode `SUPPORTED` and
  `LIVE_READER`, `file_rule_keeps`, `stop_fault` (two fields), `Client::with_clock`,
  `Client::with_describe_deadline`, `Selection::get`, `Selection::is_empty`, the `Clock` re-export.
- `#[cfg(test)]` (only tests call them): `with_graces`, `with_path`, `CellKey::digest`,
  `Equivalence::sha256`, `notes` and `stderr` of the client outcome and exchange, `Accounted.violations`.
- `evaluation::context` is `pub(crate)`; `settings_set_by` and `refuse_unanswered` are `pub(crate)`.
- Kept `pub` by clause: `EnvEntry::secret`, `Action::http`, `CollectSpec::command` (D2); the two
  opencode readers (D6); `Cell::get` (C3: `HarnessDriver::plan(&Cell)` implementers read cells with it).
- Rustdoc links from public docs to now-private items are plain backticks.
- `crates/candler-core/README.md` lists the `evaluation` module (I5).

### Guards, routes and red runs

One batched mutated run per crate group; a red is attributed by test name. "No Bite" means the
original guard had no `Bite:` line; the mutation named is the one I chose.

| Guard | Route | Mutation | Red |
|---|---|---|---|
| client: deadline beats a waiting answer; every failure path accounted | A (lib) | `select!` arm order; no cancel line | both |
| registry: E1 manifests; second preflight spawns nothing (no Bite) | A | ignore the second manifest; skip the ready check | both |
| selection: SEL1, RT1 (no Bite) | A | no violation recorded; blocked weight miscounted | both |
| diff: DF1, DF2 x3 (no Bite) | A | `compared` counted twice; unknown keys allowed | all four |
| engine: grouping, refusal, reuse key, events, marker, deadline, slots, regrade (no Bite on several) | A | needs key constant, no event, constant marker, margin 31 s, `cpus` whole | 8 of 13 red; the rest are covered by the same mutations' neighbours |
| context: file rule, private copy, served kinds, inputs, executable (no Bite on ~12) | A | keep `._*`; mode left writable | 5 red |
| ContextError over Store (new) | A | Store row answers its own code | red |
| paths: effort and mode; driver refusal with pointer (new) | A | refusal never raised; `effort_at` error swallowed | both |
| harness: dot segment; close action | A | `plain_segment` check skipped | both |
| claude-code Codemode(true) | B (`answer`) | answered Mapped | red |
| opencode sse | B | answered Mapped | red (`the_config_holds_the_keys_opencode_documents`) |
| candler driver answers, ingest | B | unknown harness id, detect returns none | red |
| candler run-context files (2) | B (CLI) | blob mode 0644; executable bit dropped | both |
| stats, session, evaluate job, refusal codes row | rewrite | regrade weight, `turn_ended`, empty counts, Store row | red |

Five engine tests were not named red in the batch. Each was then seen red alone, under one
mutation of the product code, and restored (all 12 engine tests green afterwards):

| Test | Mutation | Red |
|---|---|---|
| `independent_entries_of_one_evaluator_share_one_request` | `plan.rs`: group key uses the component head, not the stage | red |
| `the_persisted_context_digest_is_the_digest_of_what_the_plugin_received` | `run.rs`: persist `empty_digest` instead of the sent context's digest | red |
| `a_regrade_that_changes_a_value_is_an_i4_violation` | `mod.rs`: apply the `Pending` filter to every selection | red |
| `e2_agent_slots_held_by_a_job_do_not_delay_an_evaluator` | `mod.rs`: open the agent pool dir (`slots`) for the evaluator pool | red (60 s timeout) |
| `e1_selection_keys_and_pending_pick_the_runs_they_name` | `mod.rs`: `Keys` selects every run | red |

The first three had no `Bite:` line and now carry the mutation above; the last one's Bite named
mutations that were not run, and now names the one that bit.

### Counts

Base 196, tip 199 (all pass, none ignored). Differences: +1 `a_context_error_over_a_store_refusal...`
(new core test); +1 candler `guard_run_context_files` (3 tests became 2 CLI tests plus 2 core ports);
+1 harness `a_close_action_is_resolved...`. Two more new tests in `resolve::paths::tests` are outside
the filter and pass (3 of 3).

### Gates

`cargo check --workspace --all-targets` (host and `x86_64-unknown-linux-gnu`), clippy `-D warnings`
and rustdoc `-D warnings` are clean. `git diff test/pub-classification -- .config/` is empty.

### CI edits Eliott must make

None. No real-Docker guard moved, and no moved guard is named in `.config/e2e-guards.txt`,
`.config/nextest.toml` or `container-e2e.yml`.

### Deviations and observations

- Joint 2 commits are split per crate, each narrowed crate with its own `BREAKING CHANGE:` footer.
  The commits of the harness crates and core do not each build on their own (core guards use the
  harness drivers); the tip does.
- The four harness narrowings and the guard routing (5faba0cb..7770c894) do not build one by one, because the core guards use the harness drivers. Only the merge builds; bisect with `--first-parent`.
- `seal_files` is duplicated in `test_support/sealed_run.rs`: the lib build and the `it` build link
  different `candler_core`s.
- The harness README says three modules; the crate has seven `pub mod`s (D6, for the close).
- Many original guards had no `Bite:` line; they stay without one except where I added the line for
  a new test.
