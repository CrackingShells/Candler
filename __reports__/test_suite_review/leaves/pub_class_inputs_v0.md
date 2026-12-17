# Leaf report: classify the test-only `pub` items of `inputs` (v0, joints 1 and 2)

Branch `test/pub-class-inputs`, base `test/pub-classification` at `aa3c6445`. Basis for every verdict:
`__design__/architecture.md`, "What a crate exposes". A caller count or a test never decides a row.
Joint 1 changes no product code; joint 2 is written after the coordinator's adjudication.

## Method

Every `pub fn`, `const fn`, `struct`, `enum`, `const` and method of `crates/candler-core/src/{resolve,
experiment,manifest}/` (154 items) was narrowed to `pub(crate)` locally (reverted before this commit).
`cargo check --workspace --keep-going` (no tests) then named the non-test users, read from the
compiler's "defined here" spans (E0603, E0624) and, for a type, the "type is private" errors (here hard
errors, not the `private_interfaces` warnings of the pilot). Each named item was restored and the check
repeated until clean: 47 items are non-test users (not rows). `cargo check --workspace --all-targets
--keep-going` then named what only tests reach (restored the same way, outside users recorded): 56
rows. The remaining 51 items have no user outside their module at all (out of scope, D6). The lib
build's `dead_code` warnings named the items no production code calls.

Non-test users, all stay `pub`, not rows (`candler` commands, `candler-test-core::fixtures::env`):
`config::{Config, Config::new, Config::load, ConfigEnv, ConfigEnv::from_process, UserConfig,
UserConfig::load, ProjectConfig, ConfigError}`, `layers::{ResolveInput, ResolveInput::new/explicit/
explicit_path/file, FileValues, FileValues::new/relative_to, Resolution, Resolution::is_setting,
is_setting, is_known_path}`, `preflight::{Resolver, Resolver::new/register/resolve, PreflightStep,
StepReport, CheckResult, StepError, ResolveError, PreflightError}`, `reference::{PinStore,
PinStore::new}`, `paths::request_keys`, `experiment::inputs::{ResolvedInputs, resolve_inputs,
InputFiles, InputError}`, `steps::{M2bServices, register_m2b_steps, register_gateway_step,
register_secret_step}`, `steps::ground_truth::{GroundTruth, GroundTruthStep}`, `steps::env::EnvRefusal`,
`steps::{gateway,secrets}::*` constructors used by the registrars. Clauses: C1 for the input, result,
error and records of `resolve` and `run` (`resolve_inputs`); C2 for `Resolver`; C3 for `PreflightStep`.

## Table

Guard ids (all in `crates/candler-core/tests/it/` unless a crate is named): R1 `guard_resolve` (10), R2
`guard_resolve_surface` (1, `b20`), R3 `guard_run_plan` (9), R4 `guard_silent_acceptance` (1), R5
`guard_upstream_ca` (1), R6 `guard_reference_pin` (11), R7 `guard_reference_plan` (11), R8
`guard_settings_out_of_cell` (4), R9 `guard_ref_context` (3), R10 `guard_ground_truth_refusal` (3), R11
`guard_image` (8), R12 `guard_declared_inputs` (10), R13 `guard_egress_setting` (6), R14
`guard_egress_proxy` (3), R15 `guard_container_guard` (11), R16 `guard_container_e2e/egress_e2e` (1,
real Docker, never moved), R17 `guard_refusal_codes` (3), R18 `guard_session` (23), R19
`guard_comparability` (6), R20 `guard_census_gateway` (6); support files `support/{harness_facts,
pins,session_rig}.rs`; X1 `candler` `guard_driver_answers` (3), X2 `candler` `contract_pages` +
`support/contract_pages/config_pages.rs` (7), X3 `candler-harness-claude-code` and `-opencode` driver
guards (13 + 18, the `refuse_unanswered` calls).

Facts shared by rows: `ResolveError` (error of `resolve`, C1) carries `Egress`, `GroundTruth`,
`Reference` and `Session` payloads, and `PreflightStep::run` names `ResolveContext`; the compiler says
so (`private_interfaces` once narrowed). `register_m2b_steps(resolver, &M2bServices, ground_truth)` is
the API that builds every concrete step; no consumer constructs one.

| item (path) | kind | outside users (tests) | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `config::ConfigEnv::new` | const fn | R1, R5 | API | C4 | none | R1, R5 | the only way to build the `#[non_exhaustive]` input of `Config::load` besides `from_process`; documented |
| `config::ProjectConfig::discover` | fn | R1 | internal | none | B | R1 | a step of `Config::load`; drive `Config::load(cwd, &env)` over a tempdir |
| `layers::Layered` (struct) | struct | R1, R3, R4 | internal | none | B | R1, R3, R4 | the six layers `Resolver::resolve` builds; observe the `Resolution` |
| `layers::Layered::new` | fn | R1, R3, R4 | internal | none | B | same | step; `Resolver::new(config).resolve(input)` with no step registered |
| `layers::Layered::resolve` | fn | R1, R3, R4 | internal | none | B | same | step; `Resolution.sources` shows the layer a value came from |
| `preflight::ResolveContext` | struct | R2, R6, R8, harness_facts | API | C4 | none | same | named by `PreflightStep::run` (C3) |
| `preflight::ResolveContext::get` | fn | R1 | API | C3 | none | R1 | how a step reads a value resolved so far; document |
| `preflight::StepReport::new` / `derive` / `check` | fns | R1, R2, R6, R8 | API | C3 | none | same | how a step builds the report `run` returns; document |
| `preflight::CheckResult::new` | const fn | R1 | API | C3 | none | R1 | argument of `StepReport::check`; document |
| `reference::Pinned` | struct | R7 | internal | none | A | R7 | what the planner reads of a pin; no API signature names it |
| `reference::PinStore::held` | fn | R7 | internal | none | A | R7 | step of the plan's reference reading |
| `steps::egress::EgressRefusal` | enum | R13, R17 | API | C4 | none | R13, R17 | payload of `ResolveError::Egress`; document |
| `steps::egress::EgressRefusal::detail` | fn | R13 | internal (D5) | none | A | R13 | a consumer matches the variants or prints the error |
| `steps::egress::HostPort` | struct | R13, R14 | API provisional (D4) | C4 | none | R13, R14 | named by `pub` items of `isolation` (other leaves) |
| `steps::egress::settle` | fn | R14, R15, R16 | internal | none | B (R14, R15, R16 build `HostPort` literals) / A (R13) | R13-R16 | the parse of `isolation.egress`; R16 setup only |
| `steps::egress::EgressStep` + `new` | struct, fn | R13 | internal | none | A (B via `register_m2b_steps` where a `Resolution` shows it) | R13 | step wired by `register_m2b_steps` |
| `steps::ground_truth::GroundTruthRefusal` | enum | R17 | API | C4 | none | R17 | payload of `ResolveError::GroundTruth`; document |
| `steps::ground_truth::TruthFile` | struct | R6, R7, R9, R10 | internal | none | A | same | element of a hand-built `GroundTruth`; dead in production |
| `steps::ground_truth::GroundTruth::new` | const fn | R6, R7, R9, R10 | internal | none | A | same | `dead_code`; production builds it with `from_inputs` |
| `steps::identity::HarnessIdentityStep` + `new` | struct, fn | harness_facts (R2 support) | internal | none | B | support | `register_m2b_steps` wires it |
| `steps::image::ImageIdStep` + `new` | struct, fn | R6, R8, R9, R11, R12, harness_facts | internal | none | B | same | `register_m2b_steps` with a fake `ImageService` |
| `steps::reference_pin::ReferenceRefusal` | enum | R6, R17 | API | C4 | none | R6, R17 | payload of `ResolveError::Reference`; document |
| `steps::reference_pin::ReferencePinStep` + `new` | struct, fn | R6, R9, R10 | internal | none | B | same | step |
| `steps::register_reference_steps` | fn | `support/pins.rs` | internal | none | B | R6, R7 via pins.rs | only `register_m2b_steps` calls it in production |
| `steps::session::SessionRefusal` | enum | R17 | API | C4 | none | R17 | payload of `ResolveError::Session`; document |
| `steps::session::SessionRefusal::check` | fn | R18 | internal (D5) | none | A | R18 | accessor |
| `steps::session::SessionModeStep` + `new` | struct, fn | R18 | internal | none | B | R18 | via `register_m2b_steps`, `session_capable` is a `M2bServices` field |
| `steps::session::MODE_SESSION` | const | `session_rig.rs` | internal | none | A / B | R18 | the value text; the guard may write the string |
| `paths::{Kind, Class, ConfigFile, Reach, PathRow}` (Class, Kind doc-named) | enums, struct | X1, X2 | internal (D1) | none | none found | X1, X2 | the row schema of the path table |
| `paths::Class::text` | const fn | X2 | internal | none | A | X2 | `dead_code`; the page prints it |
| `paths::CONFIGURATION_PATHS` | const | X1, X2 | internal (D1) | none | none found | X1, X2 | data behind `is_known_path`, `is_setting`, `request_keys` |
| `paths::NO_PATH` | const | X1 | internal (D1) | none | none found | X1 | `dead_code` |
| `paths::settings_set_by` | fn | R4 | internal | none | B | R4 | step of `refuse_unanswered`, run by `runner::plan` |
| `paths::refuse_unanswered` | fn | X3 | internal (D2) | none | none found | X3 | called by `runner::plan` only; two harness crates' guards |
| `experiment::budget::RunCaps` | struct | R2 | internal (D3) | none | delete or A | R2 | no production caller |
| `experiment::budget::to_caps` | const fn | R2 | internal (D3) | none | delete or A | R2 | `dead_code` |
| `experiment::budget::RunCaps::flags` / `expiry` | fns | R2 | internal (D3) | none | delete or A | R2 | `dead_code` |
| `manifest::compare::ArmView` | struct | R19, R20 | internal | none | A | R19, R20 | input of `class_verdict`, which `analysis::report` calls |
| `manifest::compare::ArmView::from_manifest` | fn | R19, R20 | internal | none | A | same | step |
| `manifest::compare::ArmView::is_imported` | const fn | R19 | internal | none | A | R19 | step |
| `manifest::compare::class_verdict` | fn | R19, R20 | internal | none | A | same | step of the report's pooling decision |
| `manifest::compare::Verdict` | enum | R19, R20 | internal | none | A | same | result of the step; the report shows it as the omit reason |
| `manifest::compare::VerdictError` | enum | R19, R20 | internal | none | A | same | error of the step; not in an API signature |
| `steps::env::check` (doc-named) | fn | none outside (inventory: 1, now none) | internal | none | none | none | narrows with no breakage; only `Layered::new` calls it |

## Doubts

**D1. The configuration path table.** `CONFIGURATION_PATHS` (rows of `PathRow`, with `Kind`, `Class`,
`Reach`, `ConfigFile`) is the data behind `is_known_path`, `is_setting`, `request_keys` (API, used by
`candler ls` and the refusals). Two guards of `candler` read it as a table: X2 renders the published
contract page "configuration paths" from it, X1 checks it against every driver's answers
(`AgentSetting::ALL`, drivers of the harness crates). Neither fits route A (they live in the `candler`
crate and walk other crates' drivers) nor route B (no operation returns the table). X: the table is a
documented entry point (C2: the contract pages are its documentation), kept `pub` and documented.
Y: internal, and X1 and X2 stay on the page generator, which is test support, not a consumer: the
guard moves into core beside the table and drives the page text through a `test_support` renderer.
My reading favours Y for the data and X for nothing in particular; the criterion does not decide
whether a generated doc page makes its source documented. I applied neither.

**D2. `paths::refuse_unanswered`.** It is the one place a refused setting is refused, called by
`runner::plan`. The driver guards of `candler-harness-claude-code` and `-opencode` (X3, 31 tests, the
group `evaluation_harness`) call it directly to check what a driver refuses. By the criterion it is a
step of `run` (internal), but its guards live in another leaf's crates and route B would go through
`runner::plan`, which is `runner`'s group. Is it reported and deferred to the later leaf, or do I
change X3 here (scope boundary says reported, not done)?

**D3. `experiment::budget` has no production caller** (4 rows: `RunCaps`, `to_caps`, `flags`,
`expiry`). Production builds the agent's flags and the container expiry elsewhere. Narrowed, `dead_code`
fires. Delete them with guard R2 (`b20`), or keep them under `#[cfg(test)]` as the guard's oracle?

**D4. `HostPort`** is C4 only if the `pub` items of `isolation::{gateway,model}` and
`jobs::orchestrate::session` that name it stay API, which their leaves decide. I keep it `pub` until
then, as API provisional.

**D5. Accessors of API error payloads** (`EgressRefusal::detail`, `SessionRefusal::check`). The
variants have public fields and `Display`; the criterion does not say whether a convenience reader of an
API error is API. I propose internal (route A).

**D6. 51 items have no user outside their module** (`resolve` and `manifest::refusal` helpers, the
`steps::{gateway,secrets}` internals, `ResolveContext::value_at` and others). They are not rows and
the leaf's scope excludes unused `pub` items, but narrowing them compiles today and nothing else
needs the `pub`. Do I narrow them in the same commit?

## Guard routes and helpers

| guard | route | where it lands | what it needs |
|---|---|---|---|
| R1, R3, R4 (`Layered`, `discover`) | B | stay, through `Resolver::resolve` and `Config::load` | the config fixtures of `candler-test-core::fixtures::env` |
| R6-R12, R18 and `support/{harness_facts,pins,session_rig}.rs` (steps) | B | stay, through `register_m2b_steps` and `M2bServices` | a fake `ImageService`, `session_capable`, a `GroundTruth` from `resolve_inputs`' `from_inputs` path; where only a hand-made `GroundTruth` of `TruthFile`s drives the property, A in `resolve/steps/ground_truth/tests.rs` |
| R13 `guard_egress_setting` | A | `resolve/steps/egress/tests.rs` | none |
| R14, R15, R16 (`settle`) | B | stay; setup builds `HostPort { host, port }` literals; R16 is real Docker, only its setup changes | the canonical sort/dedup `settle` did, written once in each setup or in `test_support` |
| R19, R20 | A | `manifest/compare/tests.rs` | the manifest builders the two files duplicate (candidate `test_support` helper) |
| R7 (`Pinned`, `held`) | A | `resolve/reference/tests.rs` | a `PinStore` fixture |
| R2 (budget) | D3 | | |
| X1, X2, X3 | D1, D2 | | |

Candidate helpers for `src/test_support/`: the manifest builder R19 and R20 both write (arm from a
census or treatment table); the `settle`-equivalent allowlist builder if R14-R16 and R13 need it.

## Filter and base counts

Filter (saved in the scratch dir of the run): `(binary_id(candler-core) & test(/^(resolve|experiment|
manifest)::/)) | (binary_id(candler-core::it) & test(/^(guard_resolve|guard_resolve_surface|guard_run_plan|
guard_silent_acceptance|guard_upstream_ca|guard_reference_pin|guard_reference_plan|
guard_settings_out_of_cell|guard_ref_context|guard_ground_truth_refusal|guard_image|
guard_declared_inputs|guard_egress_setting|guard_egress_proxy|guard_container_guard|
guard_container_e2e::egress_e2e|guard_refusal_codes|guard_session|guard_comparability|
guard_census_gateway)::/)) | (binary_id(candler::it) & test(/^(guard_driver_answers|contract_pages)::/)) |
(binary_id(candler-harness-claude-code::it) & test(/guard_claude_code_driver::/)) |
(binary_id(candler-harness-opencode::it) & test(/guard_opencode_driver::/))`.

Base: 177 tests listed with `--run-ignored all` (176 without; the difference is the one real-Docker
guard `egress_e2e`): `candler-core` lib 5, `candler-core::it` 131, `candler::it` 10,
`candler-harness-claude-code::it` 13, `candler-harness-opencode::it` 18. The base was not run; tip
counts and differences come at joint 2.

Note: `guard_refusal_codes` and `guard_container_guard` name rows in only part of their tests; the
filter keeps the whole file, so a difference at the tip names each moved test.

---

# Joint 2: adjudication and what landed

Adjudication (coordinator, then Eliott): D1 is "Public, documented (Recommended)", Eliott, 2026-12-17:
the path table (`CONFIGURATION_PATHS`, `PathRow`, `Kind`, `Class`, `Class::text`, `Reach`,
`ConfigFile`, `NO_PATH`) is **API, C2**, each documented, `docs/contract/configuration-paths.md`
named as its page. D2: `refuse_unanswered` is internal (a step of `run`), "guard route decided in
evaluation_harness", kept `pub` with `settings_set_by`, X3 untouched. D3: delete `experiment::budget`.
D4 `HostPort` API provisional. D5 internal, route A. D6 narrow the unused items.

The design text is changed in the refactor commit (C2 sentence, `CONFIGURATION_PATHS` as a worked
example); the core README has the `resolve` row extended and an `experiment` row.

## Commits

| commit | what |
|---|---|
| `048ac888` | the joint 1 table |
| `b2d33b4f` | `refactor(test-suite): remove the unused run caps`, BREAKING CHANGE: `RunCaps`, `to_caps`, `flags`, `expiry` |
| `3d38eb31` | `refactor(test-suite): keep only the API of inputs public`, BREAKING CHANGE footer lists each item |

## D3: where production builds the flags and the expiry

The container expiry is `plan.expiry + EXPIRY_MARGIN` in `isolation/container/run.rs`. Nothing in
`crates/*/src` builds `--max-turns` or `--max-budget-usd`: **gap**, no guard covers either, and none
was written. Guard `b20` kept its digest-split half (per-run caps move the cell digest, job caps do
not), which is a live property of `resolve`; its Bite now names the `budget.per_run.wall_s` row of
`CONFIGURATION_PATHS` (deviation from "remove guard b20": only the dead half went).

## Rows done

| row | result |
|---|---|
| `ProjectConfig::discover` | private; R1 (3 call sites) now goes `Config::load(dir, &ConfigEnv::default()).map(\|c\| c.project)` (B) |
| `GroundTruth::new`, `GroundTruthRefusal::check` | removed (no caller); `TruthFile` private |
| `TruthFile` users R6, R7, R9, R10 | B: `support::pins::ground_truth(digest)` builds the ground truth through `GroundTruth::from_inputs(&[InputFiles])`, one helper in `tests/it/support/pins.rs` (6 call sites) |
| D6 unused items | narrowed, listed in the commit footer (resolve config/layers/paths/reference/steps internals, `ArmView` readers) |
| API rows | documented; kept `pub` |
| `ConfigEnv::new`, `ResolveContext` (+ `get`, `value_at`), `StepReport` (`new`, `derive`, `derive_from`, `check`, `passed`), `CheckResult::new` | API (C3/C4), kept and documented |
| four step refusal enums | API (C4), kept |

## Rows left (not done; still `pub`, each with its guard unmoved)

Cost cap reached before these: they need a fixture rig for `register_m2b_steps` or a move of mixed
files into lib tests.

| row | why left | route when taken up |
|---|---|---|
| `Layered` (`new`, `resolve`), R1 layering tests, R3, R4 | `the_highest_layer...` drives all six layers by hand, no `Resolver` route shows the same | A (`resolve/layers/tests.rs`) for it, B for R3, R4 |
| `EgressStep`, `HarnessIdentityStep`, `ImageIdStep`, `ReferencePinStep`, `SessionModeStep` and their `new`, `register_reference_steps`, `MODE_SESSION`, `SessionRefusal::check`, `EgressRefusal::detail`, `settle` | R6, R8, R11, R12, R13, R14, R15, R16, R18 and `support/{harness_facts,pins,session_rig}.rs` need a `register_m2b_steps` rig with a fake `ImageService`; reference-only guards (R6, R7) cannot register the image and harness steps | B via `register_m2b_steps`; `settle` literals for R14-R16 only once R13 stops using `settle` |
| `Pinned`, `PinStore::held` | R7 | A |
| `manifest::compare::{ArmView, from_manifest, is_imported, class_verdict, Verdict, VerdictError}` | R19 needs the import and store support, R20 the wiring support: not self-contained for a lib test (T4 plumbing). Why not route B: `Report::build` needs a whole store of runs per arm, a 578-line table written over manifests | A |
| `settings_set_by`, `refuse_unanswered` | D2, `evaluation_harness` | decided there |
| `HostPort` | D4 | other leaves |
| `NUISANCE_PATHS` | unused, but the group's module stays as it is | with `compare` |

## Red runs

| guard | Bite run | result |
|---|---|---|
| `guard_resolve_surface::b20_budget_split_and_expiry` | `budget.per_run.wall_s` row classed `Setting` | red; green after revert |
| `guard_ground_truth_refusal`, `guard_ref_context`, `guard_reference_pin` (2), `guard_reference_plan` (1) | `GroundTruth::from_inputs` takes no evaluator files (`input.evaluator && false`) | 5 red (4 in the first three files, 1 in the plan); green after revert |
| `guard_resolve` (2: `unknown_keys_are_refused...`, `e2_user_config_reads_slots...`) | `ProjectConfig::discover` never sees `slots` (`table.get("slots").filter(\|_\| false)`) | 2 red; green after revert |

No guard was moved (route A) in this leaf; no real-Docker guard was edited, so no Docker run was made.

## Filter on the tip

Same filter as joint 1: 177 tests listed with `--run-ignored all` (base 177), 176 non-ignored, all
pass (25.7 s). No difference. `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D
warnings" cargo doc -p candler-core --no-deps` and `cargo check --target x86_64-unknown-linux-gnu
--workspace --all-targets` pass. `git diff test/pub-classification -- .config/` is empty.

Files touched: `experiment/{budget,mod}.rs`, `resolve/**` and `manifest/compare.rs` visibility, doc links in
`runner/exec/session.rs`, `crates/candler-core/tests/it/{guard_resolve,guard_resolve_surface,
guard_ground_truth_refusal,guard_ref_context,guard_reference_pin,guard_reference_plan,support/pins}.rs`,
the core README, `__design__/architecture.md`.

---

# Joint 2, second pass (coordinator's ordered list)

Commits: `refactor(test-suite): keep Layered and the egress detail private` (Layered),
`keep EgressRefusal::detail private`, `keep egress settle private`, plus a lint-fix commit.

| row | result |
|---|---|
| `EgressRefusal::detail` | private. Route B in the end: the 6 reads in `guard_egress_setting` use `Display` (it is `{detail}`); red under "drop the entry from the detail text": `egress_checked_at_resolve`, `egress_parse_table` |
| `Layered` (struct, `new`, `resolve`) | private. `the_highest_layer_*` moved (route A) into `resolve/layers/tests.rs`; `guard_resolve`, `guard_run_plan`, `guard_silent_acceptance` go through `Resolver::resolve` with no step, one helper `support::pins::layers`. Red under "file layer outranks explicit": the moved test, `guard_run_plan::set_replicates_is_honoured`, `guard_resolve::job_caps_and_replicates_...` (the first mutation, dropping one `.rev()`, did not bite: it only reorders duplicates inside one layer) |
| `settle` | private. The parse table `egress_parse_table` moved (route A) into `resolve/steps/egress/tests.rs`; R13, R14, R15, R16 build `HostPort` from hand-sorted data (`support::pins::hostports`, no sort or dedup). Red under "drop `entries.dedup()`": the moved test. R16 `egress_allowlist_holds_on_a_real_daemon` ran green once on Docker under the lock, `--run-ignored only`, 35.7 s test, 53 s wall; it cleans its own objects, none of mine left |
| `manifest::compare` (7 rows) | **held: support chain (data leaf)**, per the coordinator; not touched |

## Still held, not done (cost cap)

- Concrete steps (`EgressStep`, `HarnessIdentityStep`, `ImageIdStep`, `ReferencePinStep`, `SessionModeStep`, their `new`), `register_reference_steps`, `MODE_SESSION`: need the `register_m2b_steps` rig (or a lib-test move of mixed files that use `ClaudeCodeDriver`, which links a different `candler_core`, so the T4 route does not reach them).
- `SessionRefusal::check`: `guard_session` asserts the failed check name; no API route shows it besides the variant, so route A means moving the 1585-line file.
- `Pinned`, `PinStore::held`: the pointer-identity guard in `guard_reference_plan` needs the plan rig.

## Fact asked for: `--max-turns` and `--max-budget-usd`

My joint 2 statement was wrong for the harness crates. `candler-harness-claude-code`
`driver.rs::argv` (lines 142 to 148) pushes `--max-turns` and `--max-budget-usd` from
`cap_text(cell, BUDGET_PER_RUN_TURNS / BUDGET_PER_RUN_MAX_COST_USD)`, i.e. from the cell's
`budget.per_run.*` values; `check_settings` validates them, and `guard_claude_code_driver` names both
flags. `candler-harness-opencode` builds neither: `prepare.rs` refuses the turn cap
(`TURNS_REFUSAL`). So the removed `RunCaps::flags` duplicated the Claude Code driver; the expiry is
still built only in `isolation/container/run.rs`, with no guard.

## Filter on the tip

Same filter: 177 listed (base 177), 176 non-ignored all pass, plus the one ignored guard run on
Docker. Per file moves change the split (lib `resolve::` tests 5 to 7 where two guards moved in, `it` tests two fewer), not the total. Clippy, `cargo doc -D warnings` and the linux check pass.

---

# Joint 2, third pass (rows 1, 2, 4 and compare), on the tip 921c03d0

| row | result |
|---|---|
| `SessionRefusal::check` | private. Route B in place: `guard_session` reads the failed check from the public field of `SessionRefusal::Refused` (`failed_check` helper). Red under "the second `idle_s_needs_session@1` renamed": `session_resolve_table`, `session_resolve_settles_each_cell` |
| `Pinned`, `PinStore::held` | **held: no observable effect.** `cells_that_share_a_reference_share_one_extraction` protects that each distinct reference is extracted once for all cells (pointer identity of the shared `Arc<Pinned>`). Cells hold equal pins whether or not the extraction is shared, so no operation shows the difference. Kept `pub`; the coordinator rules |
| concrete steps (`EgressStep`, `HarnessIdentityStep`, `ImageIdStep`, `ReferencePinStep`, `SessionModeStep`, their `new`), `register_reference_steps`, `MODE_SESSION` | private. All guards go through `register_m2b_steps` with one rig, `support::pins::production` (+ `fresh_pins`, `StubImages`, `claude_code`, `hostports`); 10 files changed (egress_setting, session, ground_truth_refusal, reference_pin, ref_context, image, declared_inputs, settings_out_of_cell, harness_facts, support/pins). `MODE_SESSION` is the literal `"session"` in `session_rig`. Changes beyond the call: the `OtherRoots` fakes no longer derive `harness` (the real step does); the egress guard retains only its written paths before planning (its digests are literals worked without the image facts); `guard_image` level varies a plain value instead of a `skills` reference (the pin step now runs and needs a real repo); `passes_without_a_copy_and_reads_nothing_without_ground_truth` accepts the image step's own refusal and asserts the ground-truth step reports nothing. Red: egress step unregistered (1 red), session unregistered (2 red, `guard_session`), reference+ground-truth steps unregistered (12 red) |
| `manifest::compare` (7 rows) | private (module too). `guard_comparability.rs` moved whole by `git mv` to `src/manifest/compare/tests.rs` over `test_support::legacy::{import,rules}` (6 tests); the census verdict guard moved out of `guard_census_gateway` into it, its base manifest from `RunSpec::new(CellSpec::of(&[]))` (R20). `NUISANCE_PATHS` had no reader and is removed. Red under "residual diff dropped" (3 red) and "`tools_unexplained` always false" (2 red incl. the census guard) |

Filter on the tip, with `isolation::container::guard` added to the lib part (the tip moved `guard_container_guard` there): 177 listed (base 177), 176 pass. The real-Docker `egress_allowlist_holds_on_a_real_daemon` ran green once in the second pass; its setup did not change since. Clippy `-D warnings`, `cargo doc -D warnings` (finished) and the linux check pass.
