# Leaf report: classify the test-only `pub` items of `isolation::{model, image, mod, hardening, layout}` (v0)

Branch `test/pub-class-isolation_model_image`, base `test/pub-classification` at `4de83198`. Basis for every
verdict: `__design__/architecture.md`, "What a crate exposes" (C1 to C4) and the campaign rulings. A caller count
or a test never decides a row. Joint 1 changes no product code (the narrowing below was local and reverted).
The coordinator added `hardening.rs` and `layout.rs` to the group (no leaf owned them); `driver.rs` is the
`isolation_gateway` leaf's and is not classified here.

## Method

Every `pub` item, field and method of the five files (`pub mod` / `pub use` lines left) was narrowed to
`pub(crate)`, then `RUSTC_WRAPPER=sccache cargo check --workspace --keep-going` and `--all-targets`, restoring what
the compiler named, in rounds, until `--all-targets` was clean (7 rounds; error spans carry the definition site, so
each user list is the compiler's, not a text search):

1. **Non-test users outside the module.** Only the binary `candler` (CLI), and `candler-test-core` (a test-support
   crate that includes `src/test_support/docker_fakes.rs`; not a consumer, treated as test). `candler` reaches:
   `DockerImageService` (+`new`), `ImageAssets` (+3 fields), `sidecar_tag`, `BuildRequest` (+4 fields), `Labels`
   (+`new`), `ImageService`, `Refusal`, `ImageInfo` (`commands/{run,preflight,supervise,ps}.rs`), and
   `layout::control_dir` (`preflight.rs`). These are **not rows**: a surface uses them (C1/C2). Re-exported
   `ContainerPlan`, `ContainerOutcome` (and `docker::ExecOutput`) are API already (`isolation::` re-exports).
2. **Test-only users** (the rows): see table. `candler-test-core::fakes::docker` (TC) reaches
   `Isolation`, `StartProbe`, `IsolationError`, `RunOutputs`, `IsolatedRequest`, `ContainerRef`, `Inspect`,
   `LabelSel`, `NetworkInfo`, `NetworkName(+as_str)`, `ContainerPlan.{mounts,env,interactive}`, `LabelSel` fields.
3. **`dead_code`** with every non-API item narrowed: the lib warns on nothing in `model`, `image` (after the
   candler items are public) or `mod`; so every narrowed item has a production caller in the crate
   (`pub(crate)` suffices, no `#[cfg(test)]` needed), except `UserSpec::Host` (never constructed) and
   `layout::CONTAINER_USER` (never used).
4. **`private_interfaces` (C4 facts)** with everything narrowed (pass 1): the types named by `pub` items of other
   groups are listed in the "C4 via" column. They hold only while that item stays API: see D1.

Items with **no user outside the module at all** (not tests, not TC, not candler): grouped table at the end.

## Verdict basis for the group

- `Isolation` is documented in the design (§Contracts "Other interfaces (signatures only)": `plan`, `run_request`,
  `collect_and_destroy`) and named by the README row of `isolation::container` ("the `Isolation` of a job host"):
  **C2**, and C4 through `JobHost::isolation` and `Runtime::isolation`. Every type its methods or the types they
  return name is C4: `ContainerPlan`, `ContainerOutcome`, `RunOutputs`, `IsolatedRequest`, `StartProbe`,
  `IsolationError`, `EndFacts`, and what those carry (`ImageRef`, `Labels`, `NetworkName`, `Limits`, `UserSpec`,
  `Inspect`, `InspectState`, `ContainerSweep`, `ContainerRef`, `Refusal`, `ImageId`). **Whether `Isolation` is C3
  (a consumer extension point) or core's own seam: core's own seam (D2).**
- The `ImageService` trait (C1/C2 by `candler`'s preflight use and the `resolve::steps` services) makes its
  signature types C4: `LockRequest`, `LockSource`, `LockDigest`, `BuildSetting`, `Extension`, `ImageError`,
  `ImageRef`. `JobHost::packages` makes `PackageReadings`, `PackageReading` C4.
- Fields of an API struct stay `pub` (the pilot's rule for `MountSpec`): the type's content. Constructors of
  types that core builds and a consumer only reads (results, records) are internal; constructors of inputs a
  consumer builds are API.

## Table

Users: G = guard file in `crates/candler-core/tests/it/` (`E` for `guard_container_e2e/*`, ignored real Docker),
S = `tests/it/support/` rig file, TS = `src/test_support/` file, TC = test-core, CLI = `candler` test
`guard_cli_e2e`. "Held: rigs" = reached by a `tests/it` job rig (`job_orchestrate`, `session_rig`, `wiring`,
`harness_facts`, `supervision_gates`, `pins`) or `guard_cli_e2e`: the item stays `pub` for the `rigs` leaf.

| item | kind | outside users (tests) | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `mod::Isolation` | trait | TC, S job_orchestrate/session_rig, E create/mcp_tools | API | C2 (design), C4 (`JobHost::isolation`, `Runtime::isolation`) | none | G container_record | not C3 (D2); needs a doc on what a consumer uses it for |
| `mod::IsolationError` | enum | TC, S, G | API | C4 (`Isolation` methods, `runner::ExecError::Isolation`) | none | | depends on runner's `ExecError` staying API |
| `mod::StartProbe` | enum | TC | API | C4 (`Isolation::start_probe`) | none | | |
| `mod::EndFacts` | trait | S job_orchestrate/session_rig, E create | API | C4 (`IsolatedRequest.end_facts`, `runner::exec` signatures) | none | | implemented only in core |
| `mod::RunOutputs` (+`stdout`, `stderr`) | struct | TC, S, E create | API | C4 (`Isolation::run_request`) | none | | `#[non_exhaustive]` |
| `mod::RunOutputs::new` | method | E create/mcp_tools, G container_record | internal | none (input of core's own seam) | B/A (G container_record), E | G container_record, E create, E mcp_tools | production caller in `runner::exec`; `pub(crate)`; hand-build rigs: held: rigs |
| `mod::RunOutputs::with_observer`, `::observer`, `mod::ObservedView` | method, field, alias | none | grouped (unused) / D3 | see D3 | | | `observer` is a field of an API struct; alias is its type: API under the fields rule, narrowed otherwise |
| `mod::IsolatedRequest` (+`request`, `end_facts`, `container`) | struct | TC, S, E create/mcp_tools, G container_record | API | C4 (`Isolation::run_request`, `runner::exec::start_attempt`) | none | | |
| `mod::IsolatedRequest::new` | method | G container_record, S job_orchestrate/session_rig | internal | none (result of core's seam) | B or A (G container_record); S held: rigs | G container_record | production caller `container::run` |
| `mod::IsolatedRequest::with_container` | method | G container_record | internal | none | A | G container_record | production caller `container::run` |
| `model::Labels` (+`new`) | struct | all | API | C1/C4 (`BuildRequest.labels`, used by `candler run`) | none | | not a row (candler) |
| `model::Labels::with` | method | E create/mcp_tools, G container_record, S, TS test_image/container_stop | API | C4 (input builder: a consumer building a `BuildRequest` sets labels) | none | | needs a doc |
| `model::Labels::get`, `::iter` | method | E gateway/supervision_gates (`get`); `iter` none | API | C4 (accessors: the map is private, `get`/`iter` are the only way to read labels) | none | | `iter` has no outside user at all; API by the accessor ruling, not by a count |
| `model::NetworkName` (+`as_str`) | struct | TC, S, E, G | API | C4 (`ContainerPlan.network`, `.egress`) | none | | `as_str` is the accessor of the private field |
| `model::NetworkName::{for_job, egress_for_job}` | method | G container_record/egress_proxy, E x7, S x4, CLI | internal | none (names core's networks; plan step) | A (G egress_proxy, container_record), E/S/CLI held: rigs | G egress_proxy, container_record; held: rigs | production caller: `gateway`, `container` |
| `model::NetworkName::{allow_for, belongs_to}` | method | G egress_proxy, E egress | internal | none | A (G egress_proxy) | G egress_proxy | `allow_for` names `HostPort` (D4) |
| `model::NetworkName::listed` | method | none | grouped (unused) | none | | | |
| `model::ImageId` | struct | 17 test files | API | C4 (`ImageRef.id`, `Inspect.image`, `ImageInfo.id`) | none | | tuple field stays `pub` |
| `model::LayerDigest` | struct | none (via `ImageInfo`) | API | C4 (`ImageInfo.layers`) | none | | |
| `model::ImageInfo` (+`id`, `layers`, `labels`) | struct | TS test_image; candler | API | C1/C4 (`DockerDriver::build` result, candler) | none | | not a row |
| `model::ImageInfo::new` | method | none | internal (unused outside) | none | | | production caller `docker` |
| `model::ImageRef` (+`id`, `harness_version`) | struct | 19 test files | API | C4 (`ContainerPlan.image`, `JobHost::packages`, `ImageService`) | none | | |
| `model::ContainerRef` (+`cid`, `labels`, `created_at`) | struct | TC, E, CLI, G | API | C4 (`ContainerSweep.destroyed`, `GatewayHandle.container`) | none | | |
| `model::ContainerRef::new` | method | G egress_proxy, S job_orchestrate, TS container_stop | internal | none (record core reads from docker) | A (G egress_proxy); TS and S held: rigs | G egress_proxy | production caller `docker` |
| `model::Refusal` (+fields), `ContainerSweep` (+`destroyed`, `refused`, `unknown`) | struct | candler (`Refusal`), G container_record, S wiring | API | C4 (`RecoverReport.refused`, `ContainerOutcome.sweep`) | none | | |
| `model::SweepScope` | enum | E gateway, G container_record/egress_proxy, S wiring | API | C4 (`ContainerSweeper::sweep`, `ContainerGuard`) | none | | depends on the container pilot's D1 |
| `model::SweepScope::wire` | method | none | internal (unused outside) | none | | | production caller `docker` |
| `model::InspectState`, `Inspect` (+all fields) | struct | TC, G container_record/declared_inputs/run_exec, S, TS | API | C4 (`ContainerOutcome.inspect`, `RunOutcome::inspect`) | none | | |
| `model::InspectState::new`, `model::Inspect::new` | method | G container_record/declared_inputs/run_exec, S session_rig, TS container_stop | internal | none (result record parsed by core) | A (G declared_inputs, run_exec, container_record); TS/S held: rigs | those guards | production caller `docker` |
| `model::NetworkInfo`, `model::LabelSel` (+fields) | struct | TC, E gateway | API | C4 (`DockerDriver::network_inspect`, `ps_by_label`) | none | | conditional on `DockerDriver` staying API (D1) |
| `model::BuildRequest` (+fields) | struct | candler | API | C1 (input of `DockerDriver::build`, used by `candler run`) | none | | not a row |
| `model::Limits` (+`pids_limit`, `memory`, `cpus`), `model::UserSpec` | struct, enum | E x4, G container_record, S | API | C4 (`ContainerPlan.limits`, `.user`) | none | | `UserSpec::Host` is never constructed (D5) |
| `model::ContainerPlan` (+18 fields), `ContainerOutcome` | struct | all | API | C1/C4 (`Isolation`, re-exported) | none | | not rows; fields read/built by the rigs by literal |
| `model::GatewayHandle` (+`container`, `base_url`, `network`, `egress`, `dummy_token`) | struct | E x3, G container_record/egress_proxy, S | API | C4 (`runner::JobGateway::handle`, `Gateway::start`, `DockerIsolation::new`) | none | | conditional on the gateway and runner leaves |
| `model::GatewayHandle::new` | method | E create/mcp_tools, G container_record, S job_orchestrate | internal | none (built by `DockerGateway::start`) | A or B (G container_record); E; S held: rigs | G container_record, E create, E mcp_tools | |
| `model::GatewayHandle::{agent_networks, run_tag, run_base_url}` | method | E egress/gateway, S wiring | internal | none (plan steps over its fields) | E; S held: rigs | E egress_e2e, E gateway_e2e | real Docker only |
| `image::ImageService` | trait | candler | API | C1/C2 (preflight use, `M2bServices::images`) | none | | not a row |
| `image::DockerImageService` (+`new`), `ImageAssets` (+fields) | struct | candler | API | C1 (the CLI builds it) | none | | not rows |
| `image::DockerImageService::base` | method | E control, E controls | internal | none (step; `ImageService::base` is the interface) | E | E control_e2e, E controls_e2e | no non-test caller outside `image`: check D6 |
| `image::ImageError` | enum | G x6, S | API | C4 (`ImageService` errors) | none | | |
| `image::BuildSetting` (+`lock`, `extension`, `prune`), `Extension`, `LockDigest`, `LockRequest`, `LockSource` (+fields) | struct | G x8, E env_image/mcp_tools, S pins | API | C4 (`ImageService` signature) | none | | built by literal; documented fields needed |
| `image::PackageReading`, `PackageReadings` | struct, alias | S job_orchestrate/wiring, G, E | API | C4 (`JobHost::packages`, `CellRun::packages`) | none | | conditional on the jobs leaf |
| `image::PackageProbe`, `::new`, `::read` | struct, methods | G image, E control, E env_image | internal | none (how `DockerHost::packages` reads; no API signature names it) | A (G image); E | G image, E control, E env_image | production caller `jobs::orchestrate::session` |
| `image::parse_packages` | fn | G run_evidence | internal | none | A | G run_evidence | |
| `image::package_name_ok` | fn | G import_mini (1 test of 15) | internal | none | A (that one test) | G import_mini | |
| `image::base_tag` | fn | E control, E controls | internal | none | E | E control_e2e, E controls_e2e | |
| `image::context_digest` | fn | TS test_image, E controls | internal | none | TS helper: in-crate only (T4); E | E controls_e2e | doc-named row. No `docs/` or README page names it (searched); its doc comment states what it is |
| `image::probe_env`, `image::probe_spec` | fn | E control | internal | none | E | E control_e2e | |
| `layout::control_dir` | fn | candler (`preflight`) | API | C1 (surface use) | none | | not a row; needs a doc |

### Grouped: no clause, no user outside the module (narrow, one line each)

- `mod`: `ObservedView`, `RunOutputs::{with_observer, observer}` (see D3), `cell_path_error` (already `pub(crate)`).
- `model`: `Labels::iter` (API by accessor, see row), `NetworkName::listed`, `ImageInfo::new`, `SweepScope::wire`.
- `image`: `compile_spec`, `timeout_spec`, `rootfs_prefix`, `HARNESS_VERSION_LABEL` (and the `compile_spec`/`timeout_spec` callers' only users are in-module).
- `hardening` (all 12 `pub` lines: `Role`, `Role::label`, `HardLimits` and its five fields, `HardLimits::{agent, sized}`,
  `tmp_tmpfs`, `hardening`): no user outside the module, not even a test; named by no `pub` signature. Narrow.
- `layout` (13 of 14 lines: `CONTAINER_WORKDIR`, `CONTAINER_HOME`, `state_env`, `CONTAINER_USER`, `LABEL_JOB`,
  `LABEL_RUN`, `LABEL_EXPERIMENT`, `LABEL_CONTROL_JOB`, `LABEL_ROLE`, `EXPIRY_MARGIN`, `CONTAINER_ENV`,
  `SANDBOX_CONTRACT`, `image_lock_path`): same. `CONTAINER_USER` is dead code (never used): delete candidate,
  in its own `refactor` commit if adjudicated.

No docs page generates a label name or `SANDBOX_CONTRACT`.

## Doubts

**D1. Almost every `API` row is C4 through an item another leaf decides.** `Isolation` (runner, jobs), `GatewayHandle`
(gateway, runner), `NetworkInfo`/`LabelSel`/`BuildRequest`/`ImageInfo` (`DockerDriver`, the gateway leaf's `driver.rs`
neighbours), `PackageReading(s)` (`JobHost::packages`, jobs), `SweepScope` (container pilot D1). If one of those
turns internal, its types here turn internal too. Adjudicate on the assumption they stay API, as the pilot did?

**D2. Is `Isolation` a consumer extension point (C3)?** My reading: no, core's own seam. The design documents it
as a signature list beside `LegacyImporter`; its one production implementation is `DockerIsolation`; `JobHost::isolation`
defaults to wrapping it and the README never says a consumer implements it; the default `collect_exec` and
`start_probe` answer `Unavailable` for a "backend with no container", a core fallback. Consequences if so:
`RunOutputs::new`, `IsolatedRequest::{new, with_container}` are internal. If C3, they are API (a backend builds
them) and rigs/fakes (TC) become consumers.

**D3. Fields of API structs.** I keep every field of an API struct `pub` (pilot rule). That keeps `RunOutputs.observer`
and its type `ObservedView`, which nothing outside reads. Alternative: make `RunOutputs` and `IsolatedRequest` opaque
(fields `pub(crate)`, readers none), which narrows about 6 fields but loses `create_e2e`/`mcp_tools_e2e`/rig access
(all held anyway).

**D4. `resolve::steps::egress::HostPort`.** Within my group only `NetworkName::allow_for` names it, and that method is
internal here. The other namers are `isolation::gateway` (`EgressSpec.allowlist`, `render_egress`) and
`jobs::orchestrate::session::allowlists_of`. Neither is mine: narrow it only if the gateway and jobs leaves
both make theirs internal. Not narrowed by me.

**D5. `UserSpec::Host` is never constructed** by production code (the lib warns), yet it is a variant of an API enum.
Delete in its own commit, or keep as part of the documented plan? Unadjudicated.

**D6. `DockerImageService::base`** has no caller outside `image` except two ignored e2e guards; the interface
is `ImageService::base`. Verdict internal; if the e2e guards then go through the trait object, no change to them.

**D7. `src/test_support/{container_stop,test_image}.rs` and `tests/it` guards use items that become internal**
(`ContainerRef::new`, `Inspect::new`, `InspectState::new`, `context_digest`; `Labels::with` stays API). T4 includes
those files into `tests/it` and `candler-test-core`; a file that needs a `pub(crate)` item stays in-crate only. Both
are used by guards that remain under `tests/` (`guard_run_exec`, `guard_declared_inputs`, `guard_container_record`
through rigs). Either those guards move into the lib (route A) or the helpers keep their items `pub` (held: rigs).
I propose route A for `guard_declared_inputs`, `guard_run_exec` and hold the rest for `rigs`.

## Guard routes and helper candidates

- Route A (move to a sibling `tests.rs`): `guard_image` (PackageProbe), the one `guard_run_evidence` test naming
  `parse_packages`, the one `guard_import_mini` test naming `package_name_ok`, `guard_egress_proxy`
  (`allow_for`, `belongs_to`, `ContainerRef::new`), `guard_declared_inputs` and `guard_run_exec` (`Inspect::new`,
  `InspectState::new`) as far as they are not on rigs.
- Route A or B: `guard_container_record` (builds `IsolatedRequest`, `RunOutputs`, `GatewayHandle` by hand; B is possible
  only if it drives `Isolation`, which D2 makes core's own seam).
- Real Docker (ignored): `env_image_e2e`, `control_e2e`, `controls_e2e_runs`, `egress_e2e`, `gateway_e2e`, `create_e2e`,
  `mcp_tools_e2e`, `preflight_e2e`, `supervision_gates_e2e`; internal items reached: `PackageProbe`, `base_tag`,
  `probe_env`, `probe_spec`, `context_digest`, `DockerImageService::base`, `GatewayHandle::{new, agent_networks,
  run_tag, run_base_url}`, `NetworkName::*`. By D2 of the campaign these move into the lib under `<module>::tests::e2e`
  only if they build internals by hand and avoid the rigs; most use `session_rig`, `job_orchestrate` or `wiring`
  (held: rigs). Proposed: `env_image_e2e` and `control_e2e` (PackageProbe, probe_spec, base_tag) move to `image::tests::e2e`;
  the rest stay held.
- Held: rigs: `session_rig`, `job_orchestrate`, `wiring`, `harness_facts`, `supervision_gates`, `pins`, and `candler`
  `guard_cli_e2e` (uses `NetworkName::{for_job, egress_for_job}`, `ContainerRef.cid`).
- Candidate `test_support` helper: none new; the Docker fakes already live there.

## Filter and base counts

Lib: no test lives in `isolation::{model, image, mod, hardening, layout}` today (0). Filter for the leaf, to
be run with `cargo nextest run --workspace -E '<filter>'`:

```
(package(candler-core) & test(/^(guard_image|guard_run_evidence|guard_import_mini|guard_egress_proxy|guard_container_record|guard_declared_inputs|guard_run_exec|guard_ref_context|guard_reference_pin|guard_settings_out_of_cell|guard_harness_facts|guard_egress_setting)::/))
| (package(candler) & test(/^guard_cli_e2e::/))
| test(/^isolation::(model|image|tests|hardening|layout)::/)
```

Base counts (`nextest list` on `4de83198`): the 12 `candler-core` guard files 88 tests (image 8, run_evidence 5,
import_mini 15, egress_proxy 3, container_record 12, declared_inputs 10, run_exec 2, ref_context 3, reference_pin 11,
settings_out_of_cell 4, harness_facts 10, egress_setting 5), none ignored; `guard_cli_e2e` 7 (5 ignored); lib 0.
Ignored real-Docker guards naming rows (under `guard_container_e2e/`): 16 tests (gateway 4, create 2, env_image 2,
control 1, controls_e2e_runs 1, egress 1, mcp_tools 1, opencode_stop 1, preflight 1, supervision_gates 2), of
which `supervision_gates_e2e` has one non-ignored test.

## Adjudication (coordinator, after joint 1)

D1: anchors settled (`JobHost::{isolation, packages}`, `DockerDriver`, `Gateway`, `HostPort`, `ImageService` API;
`runner::exec::ExecError` internal, so `IsolationError` has its other anchor, `Isolation`, only). D2: `Isolation`
is C4 (not C3); `RunOutputs::new` and `IsolatedRequest::{new, with_container}` are internal. D3: fields of API
structs stay `pub`; observation for the close: nothing outside reads `RunOutputs.observer`. D4: `HostPort` API.
D5: `UserSpec::Host` kept (observation: the plan reads it in `container::run`, and no production code builds it
outside the planner). D6: `DockerImageService::base` internal. D7: the T4 helpers keep their items `pub`, held.
`control_e2e` does not move (driver crates); `env_image_e2e` uses `ClaudeCodeDriver`, so it does not move either.

## Joint 2: what was done

Commits: `37902ef1` (R-DEAD), `87936dfd` (narrowing, docs, README, one moved guard).

**Narrowed to `pub(crate)`** (unused outside, or only a test that could move): `RunOutputs::with_observer`,
`NetworkName::listed`, `ImageInfo::new`, `SweepScope::wire`, `image::{package_name_ok, compile_spec, timeout_spec,
rootfs_prefix, HARNESS_VERSION_LABEL}`; `hardening`: `Role`, `Role::label`, `HardLimits::{agent, sized}`,
`tmp_tmpfs`, `hardening`; `layout`: all but `control_dir`. `cargo check --workspace --all-targets` passes.
**Deleted (R-DEAD, `37902ef1`):** `layout::CONTAINER_USER`; the live code is `model::UserSpec` and
`ContainerPlan::user`, read in `container::run`. No guard covered the constant.

**Moved guard (route A):** `a_package_name_is_a_field_path_segment`, from `guard_import_mini.rs` to
`crates/candler-core/src/isolation/image/tests.rs`. Guards/Oracle/Bite lines kept. Red run: mutation = drop the
`!name.contains(['.', '-']) &&` of `package_name_ok`; the test failed on `"a-b"`; restored from a copy,
touched, green.

**Verdicts internal but kept `pub`, held** (each user is a rig, a driver-crate guard or a real-Docker guard that
cannot move; the `rigs` leaf narrows them):
- held: rigs (`job_orchestrate`, `session_rig`, `wiring`, `harness_facts`, `supervision_gates`, `pins`):
  `RunOutputs::new`, `IsolatedRequest::{new, with_container}` (also `guard_container_record`, `create_e2e`,
  `mcp_tools_e2e`), `NetworkName::{for_job, egress_for_job, allow_for, belongs_to}` (also `guard_cli_e2e`,
  `guard_egress_proxy` on `Rig`/`FakeGateway`, `egress_e2e`). Note for `rigs`: `guard_egress_proxy.rs` lines 21-29 call `allow_for` and
  `belongs_to` with no rig, so splitting those tests into route A would free both methods, `GatewayHandle::{new, agent_networks, run_tag,
  run_base_url}`, `parse_packages` (`guard_run_evidence` on `FakeReads`).
- held: rigs via T4 (`src/test_support/{container_stop,test_image}.rs` into `tests/it` and `candler-test-core`):
  `ContainerRef::new`, `Inspect::new`, `InspectState::new`, `context_digest`.
- held: driver crate (the guard links `ClaudeCodeDriver`/`OpenCodeDriver`, a second `candler_core`):
  `PackageProbe`, `PackageProbe::{new, read}` (`guard_image`, `control_e2e`, `env_image_e2e`), `base_tag`,
  `probe_env`, `probe_spec`, `DockerImageService::base` (`control_e2e`, `controls_e2e` on rigs).
- `HardLimits` and its five fields: narrowed after the rebase onto the merged gateway leaf, whose `ControlSpec::new`
  is `pub(crate)`; no user outside the module remains (I5 settled: `hardening` is internal, as the README row says).
`guard_declared_inputs` and `guard_run_exec` (route A in the table) need no move now: their items are the held
T4 constructors.

**Docs and README:** doc comments for `Isolation`, `Labels::{with, get, iter}`, `NetworkName::as_str`,
`layout::control_dir`; README §Public modules rows `isolation::model`, `isolation::image`, `isolation`.
Four intra-doc links to now-private items became plain code (`control.rs` lines 7 and 94, `hardening.rs`
line 3, `model.rs` `SweepScope`): `control.rs` is the gateway leaf's file, so expect a trivial merge there.

**Docker:** no real-Docker guard was edited or moved, none ran, no image or container was made. CI edits for
Eliott: none (`.config/` and `.github/` untouched).

**Filter, base and tip** (`cargo nextest run --workspace -E '<filter>'`): base 90 (88 candler-core guard tests,
2 non-ignored `guard_cli_e2e`), tip 90 (87 guard tests, the moved one now `isolation::image::tests::...`, 2 cli);
one test moved, none added or lost. Lib count of the group: 0 to 1.

**Gates run on the tip:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`RUSTDOCFLAGS="-D warnings" cargo doc -p candler-core --no-deps`, `cargo check --target x86_64-unknown-linux-gnu
--workspace --all-targets`: all pass. `git diff test/pub-classification -- .config/ .github/` is empty.

**Deviations:** most internal rows stayed `pub` and held (above), where the table proposed routes A and B; the
cause is that nearly every guard of the group sits on a rig or a driver crate. `compile_spec`, `timeout_spec`,
`rootfs_prefix` and `HARNESS_VERSION_LABEL` are narrowed, not deleted (production code in `image` uses them).

**Observations for the close:** nothing outside the module reads `RunOutputs.observer`; `Labels::iter` has no
user at all (kept API by the accessor ruling).
