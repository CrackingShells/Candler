# pub classification, leaf `rigs` (joint 1: the map)

Method. The held items come from the nine leaf reports on the tip (labels "held: rigs", "held: driver crate", "held: docker_fakes", "held: candler-test-core fixtures", "held: rigs via T4", "held: runner") and from the coordinator's carry-over list. For each item I listed its users outside `src/` by word search over every `tests/` tree, `src/test_support/` and `candler-test-core` (so the users are the leaves' own counts re-checked, not a new compiler pass: the compiler pass is joint 2, one narrowing at a time). No product code changed. Verdicts are the leaves'; nothing is reopened.

## Facts that decide the routes

1. `candler-harness` is a normal dependency of `candler-core`; only `candler-harness-claude-code` and `-opencode` are dev-dependencies (the second `candler_core`). So a guard file moves into the lib unless it, or a rig it includes, names those two crates. Files that do: `support/{driver,session_rig,harness_facts,job_runtime}.rs`, and in `job_orchestrate.rs` exactly one line (543, `ClaudeCodeReader::new()` inside `ObservingDriver`). Guards that name them directly: `guard_harness_facts`, `guard_session`, `guard_run_evidence`, `guard_reference_plan`, `guard_container_e2e/{control,controls,env_image,mcp_tools,opencode_stop}_e2e`.
2. `Runtime` is built by hand only by the rigs (`job_orchestrate`, `wiring`, `job_runtime`, `supervision_gates`, `controls_e2e`) and inside core (`jobs/runtime/session.rs::serve`); `candler` builds none (it goes through `launch`). Its `pub` fields and the types they name (`Slots`, `JobGateway`, `CellRun`, `Holder`, ...) exist for the rigs.
3. `candler` cannot reach `pub(crate)` core items, so its guards (`guard_cli_e2e`, `guard_cli_{run,evaluate,kill_live}`, `support/seam.rs`) can only go route B (a CLI verb or a core operation) or be held.

## The held items by rig

(user = outside `src/`; "none" = the leaf held it but nothing outside the module names it now, so it narrows in joint 2 with no rig work: ruling "no clause is narrowed".)

### R1 `job_orchestrate` (Rig, FakeHost, FakeGateway, Placed, Probed, QuietDriver, ObservingDriver; 944 lines)
Builds: `Runtime` literal and its field types (`Slots::{open,acquire}`, `Slots`, `Slot`, `JobGateway`, `CellRun`, `CellId`, `Inputs`, `ControlRef`), `RunOutputs::new`, `IsolatedRequest::{new,with_container}`, `GatewayHandle::new`, `ContainerRef::new`, `NetworkName::{for_job,egress_for_job}`, `DockerCli::with_binary`, `ClientEnv`, `wall_clock`, `SecretValue::new` (via `FakeGateway`), `ContainerSweeper::with_sweeper`.
Users: `guard_job_orchestrate` 4, `guard_wiring` 6 (through R3), `guard_egress_proxy` 3, `guard_controls` 4, `guard_container_record` 10+2, `guard_declared_inputs` 8, `guard_config_check` 8, `guard_server_check` 5, `guard_ground_truth_refusal` 3, `guard_run_evidence` 2, `guard_reference_plan` 11, `guard_job_runtime` 4 (via R7): about 70 guards, plus 3 real Docker (`create_e2e` 2, `mcp_tools_e2e` 1, `controls_e2e` 1 = 4).
Route: A is open if the one `ClaudeCodeReader` line is replaced (a stub `TraceReader` of the rig or a core one), then `job_orchestrate` is a T4 include and each consumer file goes into its group's `tests` (`jobs::orchestrate`, `runner`, `resolve`, `isolation::container`). Consumers that name a driver crate by themselves (`guard_reference_plan`, `guard_run_evidence`, `mcp_tools_e2e`, `controls_e2e`) cannot; they go route B (assert through `orchestrate_with` and a `Runtime` built by `Rig`, which stays outside the lib and still needs the `Runtime` literal: so `Runtime` and its fields stay `pub` unless a `Runtime` constructor taking API types is added, a design call, D-R1 below).
Size: **large**. About 7,000 lines of guard files to relocate or rewrite, 14 files, and it shares `run_plan`, `pins`, `job_store` with everyone.

### R2 `session_rig` (534 lines) over `exec_run`
Builds: `exec_run`, `ExecError`, `RunControl`, `JobMeter::new`, `CellRun::{new,with_control}`, `Holder`, `RunPlan`, `Cell::get` (candler-harness, not core), `Inspect::new`, `InspectState::new`, `IsolatedRequest::new`, `RunOutputs`.
Users: `guard_session` 23, plus `guard_container_record` and `guard_controls` (shared with R1). No real Docker. Names `ClaudeCodeDriver`, so route B only: `exec_run` is a step; B is the whole-run operation (`orchestrate_with`) which cannot place a script as the agent (the rig's whole point), so B reaches the property only through R1's `Rig`.
Size: **large** and coupled to R1 (session_rig imports `Rig`); 23 guards. Doubt D-R2.

### R3 `wiring` (471 lines)
Builds: `census_of`, `census_context`, `GatewayHandle::{new,run_tag}`, `Runtime`, `JobHost` over R1.
Users: `guard_wiring` 6, `guard_census_gateway` 5, `guard_trace_context_start` 2 = 13 guards, no Docker. Depends on R1 (Rig, FakeHost, FakeGateway) and `support::driver` (driver crates). Pure asserts of `census_of` in `guard_census_gateway`/`guard_trace_context_start` can move route A as soon as the census composition (a log text in, a census out) is read from data; the `wiring` ones are route B through R1.
Size: **medium**, after R1.

### R4 `harness_facts` (574 lines)
Builds: `RunFacts`, `run_values`, `census`, `CensusError`, `apply_harness_env`, `live_observer` family, `agent_argv`, `RunArgvError`, `MountError`, `start_argv`, `record_packages`, `parse_packages`? (`guard_run_evidence`), `DockerCli::with_binary`, `DockerImageService::base`.
Users: `guard_harness_facts` 10, `guard_run_evidence` 2. Both link the claude-code driver/reader and compare against values recorded from cf3de30, so route A is closed. Route B: the argv comes out of `Isolation::create` (record through the fake client), the census out of a run; the facts are the recorded values, so the rewrite is feasible but each producer (`agent_argv`, `census`, `run_values`) is a step the guard names.
Size: **medium-large** (574 lines of adapter, 12 guards); separable from R1 except for `run_plan` and `pins`.

### R5 `run_plan` / `pins` / `job_store` (261 / 183 / 16 lines)
These are fixture builders; they hold no item themselves but are shared by R1-R4, R6. `Pinned` and `PinStore::held` (inputs leaf): `guard_reference_plan::cells_that_share_a_reference_share_one_extraction` reads pointer identity of the shared `Arc<Pinned>`. The inputs leaf's own finding: no operation shows the difference. `guard_run_plan` also names `Pinned`, `seed_of`, `run_order`, `CellId`, `JobDir::new`. `JobDir::new` and `Slots::{open,acquire,try_acquire}` also come from `guard_job_store` 3 (1 real Docker, ignored), `guard_detach`, `guard_spec_file`.
Size: **small each**, but they must be edited in R1's commit, not apart.

### R6 `gateway` + `supervision_gates` + `test_image` + `container_stop` (real Docker)
Builds: `DockerGateway` family (`new`, `logs`), `GatewayLogs::read_since`, `UpstreamConfig` + builder, `egress_create_args`, `census_of`, `census_context`, `SecretValue::new`, `ControlSpec` + `args`, `outcome`, `DockerCli::{binary,control,with_binary}`, `ClientEnv::pairs`, `NetworkName::{allow_for,belongs_to,for_job,egress_for_job}`, `GatewayHandle::{agent_networks,run_base_url,run_tag}`, `PackageProbe` family, `base_tag`, `probe_env`, `probe_spec`, `DockerImageService::base`, `destroy_network`, `destroy_lost`, `destroy_network_lost`, `over_docker`, `ContainerGuard`, `JobView`, `ChildEntry`, `JobViewError`, `LostProof::held`, `recover_job_dir_with`, `JobDir::control_dir`, `process_start`, `JobLock`.
Users (all real Docker, `#[ignore]`): `gateway_e2e` 4, `egress_e2e` 1, `control_e2e` 1, `controls_e2e` 1 (R1 too), `env_image_e2e` 2, `supervision_gates_e2e` 1 ignored of 2, `opencode_stop_e2e` 1. `control_e2e`, `env_image_e2e`, `controls_e2e`, `opencode_stop_e2e` name driver crates: route A closed, they keep route B or hold. `gateway_e2e`, `egress_e2e` and `supervision_gates_e2e` name none: route A (lib `isolation::gateway::tests::e2e`, `jobs::...::tests::e2e`), each moved guard run green, red, green under the Docker lock. Route B for the gateway is the whole job through the CLI, which is what `guard_cli_e2e` already is (not cheaper).
Size: **large** by Docker cost: 8 real-Docker guards to run three times each, 3,000+ lines of files, one shared helper set (`gateway.rs`, `test_image`).

### R7 `job_runtime` / `job_evaluate` / `process` (supervise holds)
Builds: `process_start`, `Runtime` literal, `JobLock`, `LockState`, `Slots`, `ZombieTick`, `become_subreaper`, `sweep_orphans` (b33, Linux only).
Users: `guard_job_runtime` 4, `guard_evaluate_job` 5, `guard_supervise` 17 (stray trees; `process_start` for detached pids), `src/test_support/process.rs`, `candler` `guard_cli_{evaluate,kill_live,run}` (`process_start`, `JobLock`, `LockState`, `recover_job_dir_with`).
Route: `process_start` readers where the pid is the test's own: `Child::record()` (B); the detached ones: a shared helper in `test_support` (T4) that reads `/proc` or `ps` for the start, no core item. The Linux three (`ZombieTick`, `become_subreaper`, `sweep_orphans`): the red run for b33 needs the Linux target, which this Mac cannot run: **left `pub`, said so**, per the brief.
Size: **medium**. `guard_supervise` uses a driver crate (2 lines).

### R8 `candler` CLI rigs (`guard_cli_e2e` + `kill_e2e`, `guard_cli_{run,evaluate,kill_live,registry,surface,observe}`, `support/seam.rs`)
Builds: `ContainerGuard`, `destroy_lost`, `destroy_network_lost`, `JobDir::new`, `JobLock`, `LockState`, `NetworkName::{for_job,egress_for_job}`, `process_start`, `recover_job_dir_with`, `LostProof::held`, `ClientEnv`.
Users: 69 guards in the filter; real Docker: `guard_cli_e2e` (`kill_e2e` 1, `agent_config_e2e` 2, `graded_trace_e2e` 1, `i8_e2e` 1, plus `shim_refusals` 2 not Docker).
Route: B only. `kill_e2e` builds a lost job by hand (directory, record, lock, label sweeper) and then runs the CLI's kill; the alternative is to start a real job and kill its supervisor from outside, then run the CLI. That changes the guard's setup, so Bite and wall time must be re-seen. `LockState`/`JobLock` probes: B through `classify`/the CLI's reads.
Size: **medium** (1 Docker guard, ~6 non-Docker files each with a small edit).

### R9 T4 fixtures (`docker_fakes`, `container_stop`, `test_image`, `sealed_run`, `candler-test-core fixtures/store.rs`)
Builds: `ContainerRef::new`, `Inspect::new`, `InspectState::new`, `context_digest`, `ExecOutput::{printed,exited}`, `attached_request`, `seal_run*`, `SealStep`, `SealProgress`, `RawStreamFile`.
Users: `docker_fakes` itself (a cross-crate fake: `candler-test-core` is a separate crate, so it cannot see `pub(crate)`), `guard_run_exec` (seal), and every consumer above. `printed` is used by the driver-crate guards of `claude-code` and by `candler` guards as well (`guard_cli_*`, `guard_mcp_origin`, `guard_inspect`), so it is not a rig item: its users are outside `candler-core` for a reason the leaf did not weigh (see D-R9).
Size: **small to medium**, but it decides what R1 and R6 can narrow.

### Items held that no test outside `src/` names now (narrow in joint 2, no rig)
`GuardError`, `Destroyed`, `GuardRefusal`, `to_arg`, `agent_home`, `TeardownReport`, `JobGateway` (named only through `Runtime.gateway`), `OutputDigest`, `GatewayLogs`, `UpstreamConfigBuilder`, `ControlSpec` (the type: `args`/`control` are used, by inference, in `control_e2e`), `RecoverError` (named by `guard_refusal_codes`), `attached_request` (`docker_fakes` only).
Items that need no rig because the consumer file is not a rig (route A/B directly): `allow_for`, `belongs_to` (`guard_egress_proxy` lines 21-29, split into route A), `parse_packages` (`guard_run_evidence`, `FakeReads`), `with_container` and `DockerDirs`/`with_dirs` (`guard_container_record`), `gate_controls`, `from_manifest` (`guard_controls`), `JobSession`/`allowlists_of` (`guard_egress_proxy`), `stage_cell` (`guard_reference_plan`, `guard_config_check`), `CloseRule` (`guard_session`), `cells_of` (5 users), `lost::recover` (isolation doc link, see D-R3), `collect_files`/`OutputDigest` (driver crates).

## Sizing and separability

| Rig | Guards (Docker) | Route | Size | Shares with |
|---|---|---|---|---|
| R1 job_orchestrate | ~70 (4) | A after one-line decouple; B for 4 driver files | large | run_plan, pins, job_store, wiring, session_rig |
| R2 session_rig | 23 (0) | B | large | R1 (imports `Rig`) |
| R3 wiring | 13 (0) | A (census) / B | medium | R1, driver.rs |
| R4 harness_facts | 12 (0) | B | medium-large | run_plan, pins |
| R5 fixtures run_plan/pins/job_store | n/a | edited with R1 | small | R1-R6 |
| R6 gateway/supervision_gates | 11 (11) | A for 3 files, B/held for driver files | large | test_image, container_stop |
| R7 job_runtime/process | 26 (0) | B + T4 helper; Linux three held | medium | R1 (`job_orchestrate` import) |
| R8 candler CLI | 69 (4) | B | medium | none (separate crate) |
| R9 T4 fixtures | n/a | decided by R1/R6 | small-medium | R1, R6 |

Separable in their own worktrees: **R8** (candler crate only), **R7** (supervise helpers, but its `job_runtime.rs` is imported by R6's `supervision_gates_e2e`), **R4**. **R1+R2+R3+R5** must be one agent (R2 and R3 import R1, all share `run_plan`/`pins`, and the `Runtime` question decides all four). **R6** can be its own agent after R9's fixtures are settled, with the Docker lock the long pole. Suggested split: A = R1+R2+R3+R5 (the big one), B = R6+R9, C = R7+R8+R4. My estimate for all of them in one agent is more than the $13.5 cap; for the split, A about $12, B about $8, C about $9 (a guess from line counts, not measured).

## Doubts for the coordinator

- D-R1. `Runtime` opaque. Facts 2 above: no consumer builds a `Runtime` but the rigs. If its fields go private, the rigs need a constructor, and a constructor over `Slots`, `JobGateway`, `CellRun` keeps them C4 by C4 (a type a consumer must build). Options: (a) rigs move into the lib (A) so `Runtime` is built in-crate and every field is `pub(crate)`; closed for the four driver-crate guard files and for `candler`'s `guard_cli_kill_live` (names `Runtime`); (b) keep the fields `pub`, held for those. I propose (a) for everything that links no driver crate, (b) for the rest, and ask whether `Runtime::store()` is added for the CLI.
- D-R2. `session_rig` over `exec_run`: no operation places a script as the agent, so route B is the whole job over `Rig`. If the coordinator prefers to hold `exec_run`/`ExecError`/`RunControl`/`JobMeter::new`/`CellRun::new` until a driver-free `session_rig` exists, say so; I read the verdict "internal" as binding and would put `guard_session` on `Rig`.
- D-R3. `lost::recover` stays `pub` only for an intra-doc link in the isolation docs; joint 2 can fix the link as the jobs leaf asked. `recover_job_dir_with` and the D2 chain (`RecoverError`, `ContainerGuard`, `JobView`, `ChildEntry`, `JobViewError`, `LostProof::held`) are anchored by `supervision_gates_e2e` (R6, route A, no driver crate) and `candler` `guard_cli_evaluate` (R8, route B).
- D-R4. Real-Docker moves into the lib change CI (e2e-guards listing, nextest serial filter, `container-e2e.yml`); I will write the edits, not make them. Eleven real-Docker guards at three runs each plus the lock is the main wall-time cost; ask whether R6 may keep `gateway_e2e` (4 guards, 1,199 lines) held if its cost is too high.
- D-R5. `ExecOutput::printed` has users in `candler` and the driver crates, so "held: docker_fakes" is not a rig matter: it is internal by verdict but needed by a cross-crate fake. Hold or add a cross-crate builder? The gateway leaf said no builder.
- D-R6. `Pinned`/`PinStore::held`: the inputs leaf found no operation shows the pointer-identity property. Keep held (no consumer), or the guard is dropped as having no observable effect? I will not drop a guard without your ruling.
- D-R7. `guard_supervise` and `process_start`: the T4 helper replaces `process_start(pid)` for detached pids. A reader of `/proc`/`ps` in test_support is a second implementation of what core does: the brief's rule "never re-implement the step" is in tension with it. Alternative: expose the start of a pid as an operation (it is `Child::record()` for the supervisor's own child only). Ruling needed.

## The filter and its base counts

Filter (every guard built on a rig, in `candler-core::it` and `candler::it`; the lib will be added as guards move):

```
(package(candler-core) & binary(it) & test(/^(guard_job_orchestrate|guard_wiring|guard_harness_facts|guard_reference_plan|guard_container_record|guard_controls|guard_session|guard_egress_proxy|guard_declared_inputs|guard_run_evidence|guard_job_runtime|guard_job_store|guard_evaluate_job|guard_supervise|guard_census_gateway|guard_trace_context_start|guard_run_plan|guard_config_check|guard_server_check|guard_ground_truth_refusal|guard_detach|guard_spec_file|guard_run_exec|guard_image|guard_settings_out_of_cell|guard_refusal_codes|guard_container_e2e)::/)) | (package(candler) & binary(it) & test(/^guard_(cli_e2e|cli_run|cli_evaluate|cli_kill_live|cli_kill|cli_observe|cli_surface|registry)::/))
```

Base (`cargo nextest list --workspace --run-ignored all`, on `test/pub-classification` tip `96c49945`): 247 = `candler-core::it` 178 + `candler::it` 69, lib 0. Real-Docker (`#[ignore]`) in it: `guard_container_e2e` 14 (`gateway_e2e` 4, `create_e2e` 2, `env_image_e2e` 2, `supervision_gates_e2e` 1 and one non-ignored, `control_e2e`, `controls_e2e`, `egress_e2e`, `mcp_tools_e2e`, `opencode_stop_e2e` 1 each), `guard_job_store` 1, `guard_cli_e2e` 5 (`kill_e2e` 1, `agent_config_e2e` 2, `graded_trace_e2e` 1, `i8_e2e` 1). The ignored count is from source (`#[ignore]` per file); the oneline listing does not mark them.

## Joint 2 (Agent A, amendment A2)

### Moves

`6c8c9c10` moves the R1/R2/R3/R5 rigs and their guards into the lib (`jobs::orchestrate::tests`,
`isolation::container::tests`, `runner::exec::tests`, `isolation::image::tests`); the four real-Docker
files built on R1 (`create_e2e`, `mcp_tools_e2e`, `controls_e2e`, `control_e2e`) and B's
`opencode_stop_e2e` (it imports `control_e2e::build_base_image`) sit under `<module>::tests::e2e`,
still `#[ignore]`. `54148040` moves `guard_refusal_codes` (to `refusal::tests`), the order guards cut
from `guard_run_plan` (to `runner::order::tests`) and `guard_egress_setting`, and narrows the items
listed in its `BREAKING CHANGE` footer. `76799522` unlinks two docs.

### Held `pub`

| Item | Reason |
|---|---|
| `Runtime` fields, `Slots`, `Slot`, `Holder`, `JobGateway`, `CellId`, `Inputs`, `ControlRef`, `JobDir::new` | D-R1 blocked: C's `guard_job_runtime` (in `it`) builds a `Runtime` literal and uses `support::job_orchestrate`; `candler`'s `guard_cli_kill_live` names `Runtime`. Edit after C moves `guard_job_runtime`: make the fields private, add an operation for the `candler` guard. |
| `ExecError` was narrowed; `PackageProbe`, `census_of`, `census_context`, `DockerDirs`, `with_sweeper`, `with_binary`, `IsolatedRequest::new` | named by B's `gateway_e2e`/`env_image_e2e`, `harness_facts`, or by `job_orchestrate` while it is still dual-source (`it` includes it for `guard_job_runtime`) |
| `seal_run*`, `SealStep`, `SealProgress` | used by the `store_fixtures` fixtures that `candler-test-core` shares and by `guard_run_exec`; not cheaply resolvable |
| `ZombieTick`, `become_subreaper`, `sweep_orphans` | b33's red run needs Linux |

`job_orchestrate`, `pins` and `run_plan` stay dual-source (lib and `it`) until C moves
`guard_job_runtime`; `guard_seams`, `guard_agent_config`, `guard_run_plan` stay in `it` on the pins/run_plan API.

### Red runs (one representative Bite per file; about 104 guards moved, not one run each)

| Guard | Mutation | Result |
|---|---|---|
| `b3_other_seed_other_order` | seed fixed to 0 | red, restored, green |
| `control_each_kind_runs_on_the_real_base` (Docker) | probe env without `HOME` | red, restored, green |
| `isolation::image::tests` (`guard_image`) | env key without the prune list | 5 of 9 red, restored, green |

### Docker runs

Under the lock, `create_e2e` (2), `mcp_tools_e2e`, `controls_e2e`, `control_e2e`, `opencode_stop_e2e`:
6 green serially in 50 s wall (`controls_e2e` 32 s). With the default parallelism two fail on
`No such image`, so the serial group is required (CI edits below). The red Docker run above is `control_e2e`.

### CI edits (not made)

- `e2e-guards.txt`: replace each moved `it` entry by its lib path, for example
  `isolation::container::tests::e2e::create_e2e::agent_create_then_attach`, and the same for the others.
- `# filter:` line equals the nextest serial filter (`ci.yml:115-117`).
- List with `--lib --test it`; `container-e2e.yml` runs the lib binary with `--run-ignored only`.
- Serial group: `| (binary_id(candler-core) & test(/^isolation::container::tests::e2e::/))` and
  `| (binary_id(candler-core) & test(/^jobs::orchestrate::tests::e2e::/))`.

### Filter counts

Base 247 (`candler-core::it` 178, `candler::it` 69). Tip: `candler-core::it` 62, `candler::it` 69, plus
119 in the lib modules (includes B's e2e and the new order/refusal tests, not in the base filter).

## Final pass (Agent A, on the merged branch)

### Commits

- `fd9874dd` D-R1: `Runtime` opaque (fields crate-private, `Runtime::store()` added because `candler supervise` reads the store root in production); `guard_job_runtime`, `guard_evaluate_job`, `guard_supervise` and their rigs, with the evaluator environment and template helpers, move into the lib.
- `aa5ed70b` R4 route A: `harness_facts` and `guard_harness_facts` into the lib (`runner::exec::tests`); `guard_job_store` and `guard_run_plan` into the lib; the docker fakes leave `candler-test-core` (nothing outside core used them); narrowing.
- `27147056` narrowing, and the job spec/services and liveness probe become one each (`candler-test-std::start::{gone, gone_unless}`, std only, replacing `alive_since` and `job_runtime::gone`).
- A last commit fixes four doc links of private items.

### Made private

`Runtime` fields; `CellRun` (type), `Inputs`, `ControlRef`, `JobGateway`; `Slots` (with `open`, `acquire`), `Slot` (its unread `index` field removed), `Holder`; `JobDir::new`, `JobLock::acquire`; `ExecOutput::printed` (`exited` is `#[cfg(test)]`); `NetworkName::{for_job, egress_for_job, allow_for, belongs_to}`, `GatewayHandle::run_tag`; `DockerCli::{binary, control, with_binary}`, `ControlSpec`, `ControlSpec::args`, `control::outcome`; `census_of`, `census_context`, `PackageProbe`, `IsolatedRequest::new`, `with_sweeper`, `DockerDirs`; `ContainerGuard::{over_docker, destroy_lost (cfg(test))}`, `DockerIsolation::guard`, `recover_job_dir_with`. All verdicts come from the compiler: narrow one item, `cargo check --workspace --all-targets` with no error and no warning.

### Left `pub`, with the reason

| Item | Reason |
|---|---|
| `ClientEnv` | a consumer builds it: `candler`'s `commands/preflight.rs` (production) and `candler`'s test image helper; it is named by `DockerCli::new` and `DockerImageService::new`, which are public. |
| `SecretValue` (type) | named by the public trait `SecretSource::resolve`, which `candler-core`'s consumers implement or call through the orchestration; narrowing it is a `private_interfaces` warning. `SecretValue::new` is now `pub(crate)`. |
| `NetworkName` | named by `ContainerGuard::destroy_network*` and the `DockerDriver` trait (`networks_of_job`, `network_create`), which is nameable by C4. |
| `ZombieTick`, `become_subreaper`, `sweep_orphans` | b33's red run needs Linux (said in joint 2). |

### Red runs of guards whose body changed

A script compared every moved or edited guard file with its base after dropping `use` lines, comments and the mechanical `candler_core::`/`support::` path rewrites. What remains: renamed re-exec strings (`--exact` names), `fp`/`js` helpers replaced by the shared ones, `failed_check`, `gone` replaced by the shared probe, `JobLock::probe` and `process_start` replaced by `is_held` and `start::of` (C), the order guards cut verbatim from `guard_run_plan`. Every other moved guard is a verbatim move (identical after that normalisation).

| Guard | Mutation | Result |
|---|---|---|
| `guard_session` (`failed_check`) | check name `idle_s_needs_session@1` made `@9` | 2 red, restored, green |
| `guard_supervise`, `guard_job_runtime` (the shared `gone`) | `gone_unless` made always false | 5 red (b32 included), restored, green |

Re-exec strings were proven by running the guards that use them (`guard_job_store::slot_worker`, `supervisor_child`, `reap_child`, `evaluate_child` all pass). C's and B's changed guards carry their red runs in their reports.

### Docker runs

All 21 `--run-ignored only` tests of the lib, serially, under the lock: 21 green in 188 s wall, including `supervision_gates_e2e` after `alive_since` became the shared probe.

### Consolidated CI edit list (not made)

- `e2e-guards.txt`: every `it` e2e path becomes its lib path. The 18 lib e2e guards: `isolation::container::tests::e2e::{container_run_e2e::{b06_kernel_facts, b08_self_expiry}, container_stop_e2e::{b13_client_killed_container_gone, destroy_verifies_by_one_inspect}, control_e2e::control_each_kind_runs_on_the_real_base, create_e2e::{agent_create_then_attach, server_that_exits_refuses_the_job_in_docker}, mcp_tools_e2e::experiment_environment_serves_live_mcp_tools, opencode_stop_e2e::opencode_real_binary_is_interrupted_by_the_stop_script}`; `isolation::gateway::tests::e2e::{egress_e2e::egress_allowlist_holds_on_a_real_daemon, gateway_e2e::{b17_canary_absent, b18_internal_network_no_route, b37_untrusted_upstream_gets_no_credential, trace_context_gateway_records_the_first_request_with_tools_that_holds_a_context}}`; `isolation::image::tests::e2e::env_image_e2e::{x1_env_image_prunes_the_named_file_and_reads_the_pin, x1_env_image_without_requirements_has_only_seed_packages}`; `jobs::orchestrate::tests::e2e::controls_e2e::controls_e2e_pinned_harness_passes`; `jobs::orchestrate::controls::tests::e2e::trace_context_first_event_is_the_first_request_with_tools_on_both_harnesses`; `jobs::runtime::tests::e2e::supervision_gates_e2e::b36_supervisor_sigkill_nothing_left`; `runner::exec::tests::e2e::workspace_file_reads_and_refuses_a_write_in_docker`.
- The `# filter:` line equals the nextest serial filter (`ci.yml:115-117`).
- List with `--lib --test it`; `container-e2e.yml` runs the lib binary with `--run-ignored only`.
- Serial group entries: `| (binary_id(candler-core) & test(/^isolation::container::tests::e2e::/))`, `| (binary_id(candler-core) & test(/^isolation::gateway::tests::e2e::/))`, `| (binary_id(candler-core) & test(/^isolation::image::tests::e2e::/))`, `| (binary_id(candler-core) & test(/^jobs::orchestrate::(controls::)?tests::e2e::/))`, `| (binary_id(candler-core) & test(/^jobs::runtime::tests::e2e::/))`. Without them two of the container e2e guards fail on `No such image` when run in parallel.
- One ignored test is not under an `e2e::` path: `jobs::slots::tests::guard_job_store::slot_worker`, a re-exec entry, no Docker, ignored by design; it needs nothing. The former stray Docker guard now lives at `jobs::orchestrate::controls::tests::e2e::trace_context_first_event_is_the_first_request_with_tools_on_both_harnesses` (see the next section): add it to `e2e-guards.txt` and widen the `jobs::orchestrate` serial entry to `/^jobs::orchestrate::(controls::)?tests::e2e::/`.

### Counts

Whole workspace at the tip: `candler-core` lib 334, `candler-core::it` 102, `candler::it` 177. The `it` binary of core fell from 178 to 102 guards, the rest are in the lib.

### Follow-up pass (three rulings)

- `a5f439dd` (`seal_run`, `seal_run_observed`, `SealStep`, `SealProgress` made `pub(crate)`): `store_fixtures::{sealed, unsealed}` now write a run through the steps of `RunWriter` (`manifest`, `tree`, `trace`, `done`; `unsealed` stops after `manifest`), so `candler-test-core` keeps including the file and no longer reaches the seal. `guard_run_exec` moved to `runner::exec::tests::guard_run_exec` (the seal-order guard stays on `seal_run_observed`); `AGENTS.md` no longer lists `seal_run`. `store_fixtures::seal_files` had no other user and went. CI: remove `guard_run_exec` from the `it` filter list (line 97), it is now a lib guard.
- `959a0ae6` `SecretValue::new` is `pub(crate)`; the type stays `pub` for `SecretSource::resolve`.
- `ebbfb618` the ignored Docker guard moved from `controls::tests` to `controls::tests::e2e` (file `jobs/orchestrate/controls/tests/e2e.rs`), name and Guards/Oracle/Bite unchanged. It ran green under the lock in 10 s, serially. It lives in `controls`, whose helpers are private to that module, so it did not go under `jobs::orchestrate::tests::e2e` and the serial entry is widened as written above.
- Counts: `candler-core` lib and `it` together run 412 passed, 24 skipped (`-E 'not test(/e2e/)'`), the same total as before the moves; `candler` runs 176 passed, 10 skipped.
