# Leaf report: classify the test-only `pub` items of `isolation::{gateway,docker,control}` (v0, joint 1)

Branch `test/pub-class-isolation_gateway`, base `test/pub-classification` at `4de83198`. Basis for every
verdict: `__design__/architecture.md`, "What a crate exposes" (C1-C4). A caller count or a test never
decides a row. Joint 1 changes no product code.

## Method

Every `pub` item (fn, method, struct, enum, trait, const) of `gateway.rs`, `docker.rs` and `control.rs`
was narrowed to `pub(crate)` locally (reverted before this commit; fields and variants follow their
type). `cargo check --workspace --all-targets --keep-going` then listed the outside users.

- Pass 1 (non-test users outside the module): `candler` (`commands/preflight.rs`, `commands/run.rs`)
  uses `DockerCli`, `DockerCli::new`, `ClientEnv`, `ClientEnv::from_process` and `DockerError`; the
  re-export `isolation::ExecOutput` keeps `ExecOutput`. Not rows, all stay `pub` (C4 through
  `JobHost::docker_cli`, an API trait named by README `jobs`; C1 for `ExecOutput`, the result of an exec).
- Pass 2 (only tests reach): the rows below. It took six restore-and-recheck rounds, because rustc
  reports import errors, then method privacy, then private types in turn.
- `dead_code` (lib, lib test): `DockerGateway::reinject`, `UpstreamConfig::ca_pem` (the accessor),
  `ClientEnv::from_pairs`, `DockerCli::with_stop_grace` have no caller at all, test or not.
- `private_interfaces` (C4 facts, pass 1): the `pub` items of other groups that name our items:
  `JobHost::docker_cli` (`DockerCli`, `DockerError`), `JobHost::gateway` and `JobGateway.service`
  (`Gateway`), `JobSession::open` (`SecretSource`), `DockerIsolation::with_recorder` (`ChildRecorder`),
  `DockerIsolation::with_egress_proxies` (`EgressProxy`), `DockerDriver::*` in `driver.rs`
  (`DockerError`, `AttachedRun`), `collect_spec`, `compile_spec`, `probe_spec`, `timeout_spec`
  (`ControlSpec`, internal items of `container` and `image`, still `pub`).

Rig names: `support::gateway` (`tests/it/support/gateway.rs`), `supervision_gates`, `wiring`,
`job_orchestrate`, `harness_facts`. G1 = `guard_container_e2e/gateway_e2e` (4 tests), G2 = `egress_e2e` (1),
G3 = `control_e2e` (1), G4 = `guard_census_gateway` (5), G5 = `guard_trace_context_start` (2), G6 =
`guard_egress_setting` (5; one reads `render_egress`), G7 = `guard_egress_proxy` (3), G8 =
`guard_refusal_codes` (3), G9 = `guard_config_check` (8), G10 = `guard_image` (8), G11 =
`guard_container_record` / `guard_controls` / `guard_declared_inputs` (26, name `Gateway`/`ChildRecorder`
only), G12 = `test_support/docker_fakes.rs` (built into `candler-test-core`), G13 = `env_image_e2e`,
`create_e2e`, `mcp_tools_e2e` (name `ChildRecorder`, `DockerCli::binary`).

## Table

### API rows (stay `pub`, C4 through `JobHost::gateway`)

`JobHost` is API (README `jobs`: "the `JobHost` closure of its signature"). Its method
`gateway()` returns `Arc<dyn Gateway>`, so `Gateway` is C4, and the types of `Gateway`'s own signatures
follow (the same closure the pilot applied). See D1 for whether this is also C3.

| item | kind | outside users (tests) | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `gateway::Gateway` (doc-named) | trait | G1, G2, G7, G11, rigs `job_orchestrate`, `wiring`, `supervision_gates` | API | C4 (`JobHost::gateway`, `JobGateway.service`), C3 if D1 | none | - | has a doc comment; README row to add |
| `gateway::GatewayStart` | struct | G1, G2, G7, rigs | API | C4 (`Gateway::start`) | none | - | |
| `gateway::EgressStart` | struct | G7 | API | C4 (`Gateway::start_egress`) | none | - | names `HostPort` |
| `gateway::EgressProxy` | struct | G7 | API | C4 (`start_egress` result, `DockerIsolation::with_egress_proxies`) | none | - | names `HostPort` |
| `gateway::GatewayStatus` | enum | G7, rigs | API | C4 (`Gateway::probe`) | none | - | |
| `gateway::GatewaySignal` | enum | G1, G7, rigs | API | C4 (`Gateway::run_signals`) | none | - | variant `ProbeFailed` has no producer (note 1) |
| `gateway::GatewayError` | enum | G7, G8, rigs | API | C1, C4 (error of `Gateway`; `OrchestrateError::Gateway`) | none | - | |
| `gateway::NotReadyCause` | enum | G8 | API | C4 (`GatewayError::NotReady`) | none | - | |
| `gateway::SecretError` | enum | G1, G2, G7, G8 | API | C4 (`SecretSource::resolve`, `GatewayError::Secret`) | none | - | |
| `gateway::SecretSource` | trait | G1, G2, G7, rig | API | C4 (`GatewayStart.token`, `JobSession::open`); C3 if D5 | none | - | |
| `gateway::SecretValue` | struct | G1, G2, G7, rig | API | C4 (`SecretSource::resolve` result) | none | - | `Debug` redacts |
| `gateway::SecretValue::new` | const fn | G1, G2, G7, rig | API | C4 constructor: the result a `SecretSource` implementer must build | none | - | D5 |
| `gateway::ChildRecorder` | trait | G1, G2, G11, G13 | API | C4 (`GatewayStart.recorder`, `DockerIsolation::with_recorder`) | none | - | implemented by the job directory |
| `resolve::steps::egress::HostPort` | struct | named by `EgressStart.allowlist`, `EgressProxy.allowlist` | API (confirmed) | C4 | none | - | the anchors above hold; no change in `resolve` |
| `docker::AttachedRun` | struct | G12 | API | C4 (`DockerDriver::attach`, itself named by `Gateway::start`) | none | - | D3 |

### Internal rows

| item | kind | outside users (tests) | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `gateway::render_egress` | fn | G6 (2 asserts) | internal | none | A (lib `gateway/tests.rs`, vector as data) | G6 `render_egress` tests | step: the nginx text of an allowlist. Narrow in joint 2. The 3 other tests of G6 stay (they drive `plan_runs`, a driver crate) |
| `gateway::census_of` (doc-named) | fn | G4, G5, rig `wiring`, G1 | internal | none | A for the pure asserts of G4/G5; **held: rigs** (`wiring`, `support::gateway` via G1) | G1, G4, G5 | step: what the core reads from the gateway log; `census_from_gateway` is the driver fact, not this function. Stays `pub` until `rigs` |
| `gateway::census_context` | fn | G1, G5 | internal | none | as `census_of` | G1, G5 | same |
| `gateway::egress_create_args` | fn | G2 | internal | none | held: rigs (`support::gateway`; real Docker) | G2 | argv builder |
| `gateway::DockerGateway` | struct | G1, G2, rig `supervision_gates` | internal | none | held: rigs (`support::gateway`, `supervision_gates`); real Docker, would go lib `tests::e2e` once the rigs allow | G1, G2 | no API signature names it (`JobHost::gateway` returns `dyn Gateway`); production builds it in `sidecar_gateway` (`pub(super)`) |
| `gateway::DockerGateway::new` | const fn | same | internal | none | held: rigs | G1, G2 | constructor only the orchestrator wires |
| `gateway::DockerGateway::logs` | method | G1 | internal | none | held: rigs | G1 | |
| `gateway::GatewayLogs` (doc-named) | struct | G1 (inferred type) | internal | none | held: rigs | G1 | not named by any API signature |
| `gateway::GatewayLogs::read_since` (doc-named) | method | G1 (2 calls) | internal | none | held: rigs | G1 | step |
| `gateway::UpstreamConfig` | struct | G1, G2, rig `supervision_gates` | internal | none | held: rigs | G1, G2 | input of `DockerGateway::new`; `gateway.upstream_ca` is documented as a setting, not this type |
| `gateway::UpstreamConfigBuilder` and `builder`, `host`, `port`, `ca_pem` (builder), `build` | struct + 5 methods | same | internal | none | held: rigs | G1, G2 | `sidecar_gateway`/`upstream_of` build it in-crate |
| `docker::ExecOutput::printed` | const fn | G12 | internal | none | held: G12 (the type is `#[non_exhaustive]`, so `candler-test-core` can only build it by this constructor) | G12 | D2. Production uses it |
| `docker::ExecOutput::exited` | const fn | G9 (3), G12 | internal | none | B: a `test_support` builder, or `#[cfg(test)]` if every user is in the lib; no production caller | G9 | D2 |
| `docker::attached_request` | fn | G12 (`RecordingDocker::attach`) | internal | none | held: G12 | G12 | D3 |
| `docker::ClientEnv::pairs` | method | rig `supervision_gates` | internal | none | held: rigs | | a consumer builds a `ClientEnv`, never reads one |
| `docker::DockerCli::with_binary` | const fn | G7, G10, rigs `job_orchestrate`, `harness_facts` | internal | none | held: rigs (G7, rigs); G10 is of `isolation_model_image` | G7, G10 | a test points the client at a fake binary |
| `docker::DockerCli::binary` | method | G3, G13 | internal | none | held: rigs (G3 uses a driver crate and `support::gateway`) | G3, G13 | |
| `docker::DockerCli::control` | method | G3 | internal | none | held: rigs | G3 | runs a control container |
| `control::ControlSpec` | struct | G3 | internal | none | held: rigs | G3 | named only by internal `pub` items of `container`, `image` |
| `control::ControlSpec::args` | method | G3 | internal | none | held: rigs | G3 | the argv; G3 pins it |
| `control::outcome` (doc-named) | fn | G3 | internal | none | held: rigs (driver crate) | G3 | step: how a control container's end becomes its stdout |

### Grouped: `pub` with no outside user at all (no clause, narrowed in joint 2, no guard outside)

| group | items |
|---|---|
| `gateway` | `census_init`, `SecretValue::expose` |
| `gateway`, no caller anywhere (`dead_code`) | `DockerGateway::reinject`, `UpstreamConfig::ca_pem` (the accessor) |
| `docker` | `PROGRAM`, `Call`, `Call::{new, stdin, marker}`, `DockerCli::call`, `DockerDestroyer`, `ExecOutput::into_stdout` |
| `docker`, no caller anywhere | `ClientEnv::from_pairs`, `DockerCli::with_stop_grace` |
| `control` | `ControlNetwork`, `ControlSpec::{new, network, detached, user, for_job, workdir, entrypoint, env, mount, command}` |

The four no-caller items have no production caller and duplicate live code (the builder `ca_pem`, the
production `with_binary`/`from_process`): I propose deleting them in one `refactor`, with no guard to
remove (no test reads them). Live code: `UpstreamConfigBuilder::ca_pem`, `DockerCli::with_binary`, `ClientEnv::from_process`.

## Doubts

**D1. Is `Gateway` also an extension point (C3)?** It is C4 either way, so it stays `pub`; the answer
only fixes the README wording ("a consumer implements" or "closure of `JobHost`"). Same for `SecretSource`
(**D5**, and whether `SecretValue::new` is then API by C3 rather than by C4 constructor).
Nothing consumer-side implements either today; tests do.

**D2. `ExecOutput::{printed, exited}`.** `ExecOutput` is `#[non_exhaustive]` with `pub` fields, so no
other crate can build one but by these. `docker_fakes.rs` (G12, `FakeDocker.print`) builds them inside
`candler-test-core`, a different crate from core's lib. If tests are not consumers they are internal, and
G12 holds them `pub` until a decision on cross-crate fakes. Choose: (a) keep them `pub` "held: docker_fakes"
until the `rigs` leaf; (b) forbid the fakes crate-crossing (the fakes live only in the lib, and `tests/it`
loses `RecordingDocker`: the rigs leaf). I did neither; `exited` has no production caller.

**D3. `DockerDriver` and its closure.** `Gateway::start(docker: &dyn DockerDriver)` makes `DockerDriver`
C4, so `AttachedRun` (C4 through `attach`) and `DockerError` stay. `attached_request` (the step an
implementer of `attach` runs) is then what a driver implementer needs: internal (no consumer implements
`DockerDriver`; `RecordingDocker` and `DockerCli` do), so it is held for G12. `driver.rs`, `hardening.rs`
and `layout.rs` belong to no leaf in the ownership table (README of the campaign): who classifies them?

**D4. Four dead items** (above): deletion, in its own `refactor`. Also `GatewaySignal::ProbeFailed`
is never constructed once the enum is private; the enum stays `pub` (C4), so no warning, but no producer exists:
a spec defect to report, not to implement around.

**D6. `HostPort` (the leaf's re-check):** stays API (C4). Its anchors are the fields `allowlist` of `EgressStart`
and `EgressProxy`, which are API through `Gateway`. If `Gateway` were internal it would go with them.

## Guard routes and helpers

| guard | route | where it lands | needs |
|---|---|---|---|
| G6 `render_egress` tests (2) | A | `isolation/gateway/tests.rs` | the allowlist as data |
| G4, G5 (7 tests) | held: rigs (`wiring`) | stay | their asserts on `census_of` could move later |
| G1, G2, G3, rig `supervision_gates` | held: rigs (`support::gateway`; G3 also a driver crate) | stay, no change | the items listed `pub` above |
| G7 | held: rigs (`job_orchestrate`) | stay | `with_binary`, `FakeGateway` |
| G9 `exited` (3) | B | stays | a `test_support` `ExecOutput` builder (D2) |
| G12 | held | stays | `printed`, `attached_request` (D2, D3) |

Joint 2 would therefore narrow: the grouped table (about 25 items), `render_egress`, and the four deleted
dead items; everything else stays `pub` with the rig named. No real-Docker guard moves (all build on the
rigs), so no Docker run, and no CI edit is needed by Eliott from this leaf.
Candidates for `test_support`: an `ExecOutput` builder (D2). Nothing is written twice.

## Filter and base counts

Filter :

```
(binary_id(candler-core) & test(/^isolation::(gateway|docker|control)::/)) |
(binary_id(candler-core::it) & test(/^(guard_census_gateway|guard_trace_context_start|guard_egress_setting|guard_egress_proxy|guard_refusal_codes|guard_config_check|guard_container_record|guard_controls|guard_declared_inputs|guard_image|guard_container_e2e)::/))
```

Base (`cargo nextest list -p candler-core -E <filter>`): 63 tests run by default, 78 with `--run-ignored all`
(2 lib, 76 `it`, 15 of them real-Docker `#[ignore]`d under `guard_container_e2e`). The lib has no gateway or
control test and 2 docker tests (`egress_network_keeps_its_defaults`, `internal_network_gets_no_host_address`).
`candler`'s tests name no row (the workspace compiled with them narrowed).

# Joint 2: adjudication, changes, red runs

## Adjudication applied

- D1, D5: `Gateway` and `SecretSource` are C4, not C3 (only core and test fakes implement them). The README rows say
  "what `JobHost::gateway` returns" and "how the gateway reads its secret". `SecretValue::new` is internal (R-CTOR), but
  `support::gateway` (via `gateway_e2e`, `egress_e2e`), `supervision_gates`, `job_orchestrate` and `guard_egress_proxy`
  build one: **held: rigs**, still `pub`.
- D2: `ExecOutput::{printed, exited}` and `attached_request` are internal, **held: rigs (`docker_fakes` in
  `candler-test-core`)**. No builder added.
- D3, addendum: `isolation/driver.rs` is classified here by the compiler (both traits narrowed to `pub(crate)`):
  | item | outside users | verdict | clause |
  |---|---|---|---|
  | `driver::DockerDriver` | `candler` `commands/run.rs` (non-test), `docker_fakes` | API, not a row | C4 (`Gateway::start`, `ContainerGuard::new`, `DockerIsolation::new`, `Runtime.docker`) |
  | `driver::DestroyDriver` | `docker_fakes` (test) | API | C4 (`ContainerGuard::new`) |
  No change to `driver.rs`; README row added.
- D4: `GatewaySignal::ProbeFailed` stays. Observation for the close: no code produces it, so a probe failure is never signalled.
- The four dead items. Deviation: `ClientEnv::from_pairs` and `UpstreamConfig::ca_pem` are read by in-lib tests of other
  groups (`container/run/tests.rs`, `jobs/orchestrate/session.rs`), so they are not dead: they are `#[cfg(test)]` and then
  `pub(crate)` (R-CTOR ruling), not deleted. `DockerGateway::reinject` and `DockerCli::with_stop_grace` are deleted
  (commit `aaf6a205`, `BREAKING CHANGE` footer). Live code: the start path (`inject`, `wait_ready`) and the five-second
  default stop grace. No guard covered either.
- `HostPort` stays API (C4); no change in `resolve`.

## Changes

Commits: `aaf6a205` (the two deletions and the two `cfg(test)`), `c7f1a129` (narrowing, moved guard, README).
- Narrowed to `pub(crate)`: `gateway::{render_egress, census_init}`, `SecretValue::expose`, `UpstreamConfig::ca_pem` (`#[cfg(test)] pub(crate)`),
  `docker::{PROGRAM, Call, Call::{new, stdin, marker}, DockerCli::call, DockerDestroyer, ExecOutput::into_stdout,
  ClientEnv::from_pairs` (`#[cfg(test)] pub(crate)`)}`, `control::{ControlNetwork, ControlSpec::{new, network, detached, user, for_job, workdir,
  entrypoint, env, mount, command}}`.
- Still `pub`, held: rigs: `DockerGateway`, `new`, `logs`; `GatewayLogs`, `read_since`; `UpstreamConfig`, its builder and
  `builder/host/port/ca_pem/build`; `census_of`, `census_context`; `egress_create_args`; `SecretValue::new`;
  `ControlSpec`, `ControlSpec::args`, `outcome`; `DockerCli::{with_binary, binary, control}`; `ClientEnv::pairs`;
  `ExecOutput::{printed, exited}`, `attached_request` (docker_fakes). `exited` also: `guard_config_check` (3 asserts).
- README §Public modules: rows for `isolation::gateway`, `isolation::docker`, `isolation::driver`. No `isolation::control`
  row: nothing of it is API (its three held items are for the rigs).
- Doc comments of `Gateway` and `SecretSource` now say what a consumer uses them for; the other API rows already did.
- Moved guard (route A): the two `render_egress` tests of `guard_egress_setting` went to
  `src/isolation/gateway/tests.rs`, using the shared `hostports` helper, now `src/test_support/hostports.rs` (T4 file, included by `tests/it/support/mod.rs`; `pins.rs` re-exports it), so the allowlist builder is written once. The file's other tests stay.

## Guards seen red

| guard | route | mutation (named in its Bite) | result |
|---|---|---|---|
| `isolation::gateway::tests::plan_render_one_host_per_port` | A | `ssl_preread on` misspelt in the server block | red; green after restore |
| `isolation::gateway::tests::plan_render_shared_port_needs_sni` | A | `if let [only]` widened to `[only, ..]` (plain row rendered for a shared port) | red; green after restore |
Run alone, one mutation per build, restored from a copy and touched: the `ssl_prerea` run left `plan_render_shared_port_needs_sni` green and turned `plan_render_one_host_per_port` red; the `[only, ..]` run left the first green and turned the second red. Each test bites its own mutation.
No real-Docker guard was edited or moved, so no Docker run was taken and no CI edit is asked of Eliott.
`git diff test/pub-classification -- .config/ .github/` is empty.

## Gates on the tip

`cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`,
`RUSTDOCFLAGS="-D warnings" cargo doc -p candler-core --no-deps`, `cargo check --target x86_64-unknown-linux-gnu
--workspace --all-targets` and `cargo fmt --check` pass. The filter: base 63 tests by default (78 with ignored: 2 lib,
76 `it`); tip 63 by default, 63 passed. The difference in the full count: the two `render_egress` tests moved from
`it` to the lib (lib 4 with them, `it` 74); the default count is unchanged. Files touched: `isolation/{gateway,docker,control}.rs`,
`isolation/gateway/tests.rs`, `tests/it/guard_egress_setting.rs`, `crates/candler-core/README.md`.

## Deviations and observations

- Two of the four "dead" items were test-read (above). Rows held for the `rigs` leaf are listed under Changes.
- `ProbeFailed` has no producer (observation for the close).
