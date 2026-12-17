# candler-core

The core library of Candler: the parts that resolve an experiment, supervise processes, store runs
and import legacy results. It holds no domain knowledge of any instrument and spawns no harness of
its own choosing: a harness arrives through the `candler-harness` traits, and the wire records come
from `candler-schemas`. Layering is [R01 §Workspace](../../__design__/architecture.md).

## Public modules

`lib.rs` declares the modules and re-exports nothing. Callers write `candler_core::store::Store`.

| Module | Holds |
|---|---|
| `resolve` | `config` (`candler.toml` and `config.toml`), `layers` (six layers, one value per path with its source), `preflight` (steps, reports and the `Resolver` that runs them), `paths` (`CONFIGURATION_PATHS`, the table of every configuration path, source of `docs/contract/configuration-paths.md`), `reference` (`PinStore`) and `steps` (`register_m2b_steps` and its services, the registrars of the gateway and secret steps, the refusal of each step). |
| `experiment` | `inputs`: `resolve_inputs` stores the declared inputs of an experiment and returns their files and digests. |
| `supervise` | `Supervisor` and `EventSink`. `spawn` holds the `SpawnRequest` a consumer builds (its builder, `StdinSpec`, `OutputSpec`, the `FrameObserver` it implements to read frames live) and the `Child` that `Supervisor::spawn` returns; `stop` holds what ends a child (`Child::stop` and `wait`, `Exit`, `Ended`, `StepRecord`, `Captured`, the `StopHandle` and the `StraySweeper` a consumer implements); `hook` holds the `StopHook` a request carries; `reap` ends a group known only by its record and returns a `ReapReport`. `git`, `http`, `output` and `record` are internal steps of those, and so is the `/proc` reader of `platform`, whose `process_start` stays `pub` for the job rigs of the tests. Unix only. |
| `frames` | `FrameWriter`, `FrameReader` and `frame_bytes`: `raw-frames/1` files, written as `<stream>.jsonl.tmp` and finished as `<stream>.jsonl.gz`. |
| `trace` | `normalise`: feeds the frames of a stored stream to a `TraceReader` and returns the sessions. |
| `store` | `Store` with `layout` (every path), `blob` (write-once content), `run` (a run written step by step and sealed by `run.done`) and `outcome` (outcome files, never replaced). Unix only. |
| `import` | `assemble::import` writes a legacy results folder into a store, and `raw::ingest_raw_with` writes raw trace directories; `rules` carries the caller's domain names and `report` states every difference. `read` (the folder typed), `manifest` (runs mapped to run manifests), `grading` (rows mapped to outcome records), `assets` and `streams` (files and traces imported) are internal steps of the import, as the statistics steps are of `analysis`. |
| `analysis` | `Report::build` turns a selection of outcomes and the listed runs into a `Report`, and `record::analysis_report` writes it as the `analysis/1` record. The error is `StatsError`, or `ReportError` on the refusal path. The statistics steps (`wilson`, `midp`, `cmh`, the permutation and BCa tests) are internal and pinned by tests beside them. |
| `evaluation` | What a consumer that runs or reads an evaluation meets, on Unix for the parts that spawn: `registry` (`Registry::load` and `discover_manifests` read the plug-in manifests, `EnvironmentStep` and `register_evaluation_steps` build a plug-in's environment, `EnvironmentKey`, `default_env_root`, and the errors `RegistryError` and `NeedError`), `engine` (the records of an evaluation job: `RunSelection`, `EvaluateReport` with `FailedRequest`, and the errors `EvaluateError` and `PlanError`; the operation itself is the evaluate job of `jobs::runtime`), `client` (the error `ClientError` that `EvaluateError` names) and `selection` (`select::select` with `Selection`, `rates::rates` and `rates_toml` with `Rates` and `CellKey`, `diff::diff` with `Equivalence` and its `DiffReport`, `Change` and `EquivalenceRecord`, and `fields::FourFields`). The context a plug-in receives, the protocol client, the plan and the engine's steps are internal and pinned by tests beside them. |
| `isolation::model` | The records the isolation speaks in, named by `Isolation`, `ImageService` and `DockerDriver`: `ContainerPlan` and `ContainerOutcome` (with `Limits`, `UserSpec`, `ImageRef`, `ImageId`, `Labels`, `NetworkName`), `Inspect` and `InspectState`, `ContainerRef`, `ContainerSweep`, `Refusal` and `SweepScope`, `GatewayHandle`, and the inputs and results of the docker client (`BuildRequest`, `ImageInfo`, `LabelSel`, `NetworkInfo`). How a network is named, a handle is built and a record is parsed stays internal. |
| `isolation::image` | What a consumer that builds images meets: `ImageService` with its inputs (`LockRequest`, `LockSource`, `LockDigest`, `BuildSetting`, `Extension`) and its error `ImageError`, `DockerImageService` with `ImageAssets`, `PackageReading` and `PackageReadings`, and `sidecar_tag`. Spec builders, tags, digests and the package probe are internal. |
| `isolation` | `Isolation` (what `JobHost::isolation` returns) with `RunOutputs`, `IsolatedRequest`, `EndFacts`, `StartProbe` and `IsolationError`; `layout::control_dir`, the directory of a control call. `hardening` is internal. |
| `isolation::container` | What a consumer that hosts or recovers a job meets of the docker isolation: `DockerIsolation` (the `Isolation` of a job host), `ContainerSweeper` with its error `SweepError` and `LostProof` (the recovery of a lost job), `ContainerGuard` (the guard a recovery names) and `MountSpec` with `MountMode` (the bind mounts of a `ContainerPlan`). Argv builders, sweeps and destroy steps are internal. |
| `isolation::gateway` | What a job host meets of the model gateway: `Gateway`, what `JobHost::gateway` returns (`start`, `start_egress`, `probe`, `run_signals`, `run_census`) with `GatewayStart`, `EgressStart`, `EgressProxy`, `GatewayStatus`, `GatewaySignal` and the error `GatewayError` with `NotReadyCause`; `SecretSource`, how the gateway reads its secret, with `SecretValue` and `SecretError`; and `ChildRecorder`, which records a started container. The sidecar, its upstream and logs, the census readers and the egress renderers are internal. |
| `isolation::docker` | What a consumer that hosts a job meets of the docker client: `DockerCli` (what `JobHost::docker_cli` returns, built by `new`) with `ClientEnv` (`from_process`), the error `DockerError`, `ExecOutput` (the result of a container command) and `AttachedRun`, the request of a supervised client. Calls and destroy steps are internal. |
| `isolation::driver` | The two seams to docker: `DockerDriver` (reads and runs; `Gateway::start` and `ContainerGuard::new` take one) and `DestroyDriver` (removes; held by the container guard). |
| `jobs` | What a consumer that starts, supervises, lists and stops a job meets: `model` (`JobSpec`, `JobSpecFile`, `EvaluateSpec`, `JobBody`, `JobControl`, `JobOutcome`, `JobCause`), `dir` (`JobDir`, `JobError`), `events` (`JobEvents`, `TailPos`), `lost` (`JobLiveness`, `classify`, `RecoverOutcome`, `RecoverReport`), `orchestrate` (`orchestrate_with` runs a job's runs and its two controls, with `OrchestrateError`, `ControlRunner`, `Control`, `Identity`, `Measures`, `Clock`, `DockerHost`, `EnvSecrets` and the `JobHost` closure of its signature), `runtime` (`supervise_entry`, `JobEntry`, `JobServices`, `supervise_evaluate`, `detach`, `reap_one`, `recover_job_dir`, `TEARDOWN_BOUND`, `RuntimeError`, and `launch`: `mint_job_id`, `own_identity`, `spec_digest`) and `slots` (`SlotError`). |
| `runner` | What a consumer that plans, runs and reads a run meets: `plan` (`plan_runs` with `PlanCtx`, `Force`, `PlanMode`, `Levels` and `PlanOutcome`, `RunPlan`, `ExperimentLock`, `CellId`, the error `PlanError`, and `experiment_of`, `check_cells`), `references` (`resolve_each` and `Resolved`), and the run record of a job: `RunOutcome` with `RunStatus`, `Retry` and `Usage`. `Runtime` is what a job body receives (`JobBody`); its fields, `CellRun` and what it names (`Inputs`, `ControlRef`, `InputDigest`, `EvalInfra`, `JobGateway`) are named by it and stay `pub` until the job rigs of the tests are rewritten. The steps of a run (`exec`: staging, ending, sealing, collecting; `evidence`: input leak, run tree, census) are internal and pinned by tests beside them. |

## Dev-dependencies

`candler-harness-claude-code` and `candler-harness-opencode` are dev-dependencies of this crate and
reach the tests only.

## Guard files

Each file under `tests/` pins one module or seam.

| File | Pins |
|---|---|
| `guard_resolve.rs` | configuration loading, layering and preflight |
| `guard_signal.rs` | the source scan for shared control markers; it never spawns a process (the signal guard is `src/supervise/signal/tests.rs`, the `/proc` reader is `src/supervise/platform/tests.rs`) |
| `guard_supervise.rs` | records, liveness, events, stops and reaping; it spawns |
| `guard_frames.rs` | the framing property and the literal frame cases |
| `guard_store.rs` | what a stopped writer leaves, append-only files, the frozen layout |
| `guard_seams.rs` | one run from spawn to its stored outcomes through a fake harness; it spawns |
| `guard_legacy_mapping.rs` | legacy runs to run manifests and outcome records, over the mini-corpus |
| `guard_import_mini.rs` | the import into a store, over the mini-corpus |
| `guard_golden.rs` | the import of the 240-run golden corpus; both tests are `#[ignore]` |
| `guard_oracle_mini.rs`, `guard_oracle_aggregates.rs` | the independent oracle over the mini-corpus and over the golden corpus (the second is ignored) |
| `guard_layering_i1.rs` | the instrument's domain stays out of the core, the harness crate and the schemas |
| `guard_assert_clean.rs` | the scan helper the scan guards share |

`tests/support/` holds the shared helpers, `tests/oracle/` the oracle and its vectors, and
`tests/fixtures/` the data ([fixtures/README.md](tests/fixtures/README.md)).

## Running the guards

```sh
cargo nextest run -p candler-core
```

The golden guards read the corpus named by `CANDLER_GOLDEN_CORPUS` and write their report to
`CANDLER_GOLDEN_REPORT`:

```sh
CANDLER_GOLDEN_CORPUS=<corpus> CANDLER_GOLDEN_REPORT=<file> \
  cargo nextest run -p candler-core --run-ignored only -E 'test(/^guard_golden::/)'
```

`guard_supervise` and `guard_seams` spawn processes. Run the `supervise::signal` tests of the lib binary first and only spawn when they
pass against unmodified `src/`.
