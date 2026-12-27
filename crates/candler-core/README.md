# candler-core

The core library of [Candler](https://crates.io/crates/candler), a tool that runs and grades
experiments on LLM agents. It is for a Rust program that uses Candler as a library. To run
experiments from a terminal, install [`candler`](https://crates.io/crates/candler) instead.

It holds the parts that resolve an experiment, supervise processes, run agents in containers,
store runs, grade and analyse them, and import legacy results. It holds no domain knowledge of any
instrument and spawns no harness of its own choosing: a harness arrives through the
[`candler-harness`](https://crates.io/crates/candler-harness) traits, and the wire records come
from [`candler-schemas`](https://crates.io/crates/candler-schemas). The layering is described in
the [architecture](https://github.com/CrackingShells/Candler/blob/main/__design__/architecture.md#workspace).

The reference is the [API documentation](https://docs.rs/candler-core).

## Calling an operation

[`candler_core::ops`](https://docs.rs/candler-core/latest/candler_core/ops/) is where to start:
every verb of the `candler` command line is a call of one of its operations, such as
`ops::run::run`, `ops::evaluate::prepare` or `ops::show::show`. Each takes a `Context` (the
working directory, store, harness drivers and supervisor executable of the caller), fails with an
`OpError` whose `record()` is the refusal the command line prints, and shows a call in its
documentation. The harness drivers are crates of their own, such as
[`candler-harness-claude-code`](https://crates.io/crates/candler-harness-claude-code).

## Public modules

`lib.rs` declares the modules and re-exports nothing. Callers write `candler_core::store::Store`.

| Module | Holds |
|---|---|
| `ops` | The operations every surface calls, with their `Context`, `Outcome` and `OpError`. |
| `resolve` | `config` (`candler.toml` and `config.toml`), `layers` (six layers, one value per path with its source), `preflight` (steps, reports and the `Resolver` that runs them), `paths` (`CONFIGURATION_PATHS`, the table of every configuration path, source of `docs/contract/configuration-paths.md`), `store_root`, and `steps` (the refusal of each step, which `ResolveError` names). To resolve an experiment, call `ops::resolve`. |
| `experiment` | `inputs`: `InputFiles`, the files and digests of a declared input of an experiment. |
| `supervise` | `Supervisor` and `EventSink`. `spawn` holds the `SpawnRequest` a consumer builds (its builder, `StdinSpec`, `OutputSpec`, the `FrameObserver` it implements to read frames live) and the `Child` that `Supervisor::spawn` returns; `stop` holds what ends a child (`Child::stop` and `wait`, `Exit`, `Ended`, `StepRecord`, `Captured`, the `StopHandle` and the `StraySweeper` a consumer implements); `hook` holds the `StopHook` a request carries; `reap` ends a group known only by its record and returns a `ReapReport`. `git`, `http`, `output`, `platform` and `record` are internal steps of those. Unix only. |
| `frames` | `FrameWriter`, `FrameReader` and `frame_bytes`: `raw-frames/1` files, written as `<stream>.jsonl.tmp` and finished as `<stream>.jsonl.gz`. |
| `manifest` | No public item. It holds the comparison of run manifests, which `analysis` uses to decide whether two arms may be compared. |
| `refusal` | The catalogue of the refusals an author can cause: `catalog` (one row per coded error), `find` (the first coded error in a chain of causes), and `record_of` and `fallback` (the refusal record of an error). |
| `trace` | `normalise`: feeds the frames of a stored stream to a `TraceReader` and returns the sessions. |
| `store` | `Store` with `layout` (every path), `blob` (write-once content), `run` (a run written step by step and sealed by `run.done`) and `outcome` (outcome files, never replaced). Unix only. |
| `import` | `assemble::import` writes a legacy results folder into a store, and `raw::ingest_raw_with` writes raw trace directories; `rules` carries the caller's domain names and `report` states every difference. `read` (the folder typed), `manifest` (runs mapped to run manifests), `grading` (rows mapped to outcome records), `assets` and `streams` (files and traces imported) are internal steps of the import, as the statistics steps are of `analysis`. |
| `analysis` | `Report::build` turns a selection of outcomes and the listed runs into a `Report`, and `record::analysis_report` writes it as the `analysis-report/1` record. The error is `StatsError`, or `ReportError` on the refusal path. The statistics steps (`wilson`, `midp`, `cmh`, the permutation and BCa tests) are internal and pinned by tests beside them. |
| `evaluation` | What a consumer that reads an evaluation meets: `engine` (the records of an evaluation job: `RunSelection`, `EvaluateReport`, and the errors `EvaluateError` and `PlanError`), `client` (`ClientError`) and `registry` (`RegistryError`, `NeedError`), errors that `EvaluateError` names, and `selection` (`select::select` with `Selection`, `rates::rates` with `Rates` and `CellKey`, `diff::diff` with `Equivalence` and its `DiffReport`, `Change` and `EquivalenceRecord`, and `fields::FourFields`). Plug-in manifests and environments, the context a plug-in receives, the protocol client, the plan and the engine's steps are internal; `ops::evaluate` runs them. |
| `isolation` | `isolation::model` holds the record a `StopHook` answers with: `ContainerSweep`, with `ContainerRef`, `Refusal` and `Labels`. Everything else about docker is internal to the jobs that `ops::run` and `ops::evaluate` start. |
| `jobs` | What a consumer that reads a job meets: `dir` (`JobDir`, `JobError`), `events` (`JobEvents`, `TailPos`, `Progress`), `lost` (`classify`, `JobLiveness`), `follow::Waited` (what `ops::wait` returns), `slots::SlotError` and `runtime::TEARDOWN_BOUND`. To start, supervise, list and stop jobs, call `ops` (`run`, `supervise`, `list_jobs`, `kill`, `wait`). Unix only. |
| `runner` | `harnesses::Harnesses`, the drivers a caller supplies, and `evidence::provenance::EvalInfra`, the build a caller records in its runs. Planning and running a run are steps of `ops::run` and `ops::supervise`. |
