# What `candler-core` should stop exposing

**For:** the maintainer, before the one breaking commit `refactor(library)!: keep the steps of an operation private`.
**State:** nothing in groups B to D has been hidden. Group A is already gone or private on the unpushed branch.

Before M7b, the binary called about 120 items of `candler-core` one by one. It now calls the
operations (`candler_core::ops`) and nine types that go with them. Many of the old items are steps
of an operation. While they are public, changing one is a breaking release.

The design's rule (§What a crate exposes): an item stays public when it is an operation or its
input, result or error (C1), an entry point the README or the design documents (C2), something a
consumer implements (C3), or a type one of those names (C4). Use by a test does not count.

Items were found by comparing what rustdoc lists at `934bc9c2` with the branch, and what the binary
imported then and imports now. No other crate outside the tests uses any item of groups B to D.

## A. Already gone, for your information

| Item | Why |
|---|---|
| `mint_job_id`, `ResolvedInputs`, `resolve_inputs`, `InputError` | steps of `run`; the first two are named in the approved plan |
| `reap_one` | now a step of `kill`, `ps` and `wait`; named in the plan |
| `rates_toml` | the text form of `show --rates`, now in the binary |
| `FailedRequest` | replaced by `EvaluateFailure` of `candler-schemas` |

## B. Hide: pieces of starting and following a job

`sidecar_tag`, `spec_digest`, `read_spec`, `REPORT_FILE`, `REFUSAL_FILE`, `SPEC_FILE`,
`START_DEADLINE`, `detach`, `DetachArgs`, `DetachedJob`, `recover_job_dir`, `RecoverReport`,
`RecoverOutcome`, `RecoverError`, `is_known_path`, `request_keys`.

A caller has `run`, `evaluate`, `kill`, `wait` and `ps` instead. **Recommended: hide.** The README
names some of them, but as parts of the job machinery, not as something to call. Two core tests
move beside the code they check.

## C. Doubtful: the checks made before a job starts

- Experiment: `register_execution_steps`, `ExecutionServices`, `register_gateway_step`,
  `register_secret_step`, `EnvSecrets`, `GroundTruth`, `GroundTruthStep`, `PinStore`,
  `check_cells`, `plan_runs` and its types, `resolve_each`, `Resolved`.
- Evaluation: `Registry`, `discover_manifests`, `register_evaluation_steps`, `EnvironmentStep`,
  `EnvironmentKey`, `default_env_root`.

The README documents them as entry points (C2), written when the binary had to call them. `resolve`
and `evaluate::prepare` now run them in the right order. **Recommended: hide**, and shorten the
README rows. Against: a library user who wants one check alone loses it, and would need a new
operation.

## D. Doubtful: running a job in one's own process

`orchestrate_with`, `supervise_entry`, `JobEntry`, `JobServices`, `supervise_evaluate`,
`EvaluateEntry`, `JobBody`, `JobControl`, `JobOutcome`, `Runtime`, `DockerHost`, `ControlContexts`,
`ControlRunner`, `JobHost`, and the Docker types they name: `DockerDriver`, `DockerCli`,
`ClientEnv`, `DockerImageService`, `BuildRequest`, `Labels` and most of `isolation`.

`supervise` is the operation for this. **Recommended: hide**; the approved plan names
`orchestrate_with` and `DockerDriver` as examples. This is the largest group. Against: `JobHost` is
the only place where a consumer could supply another host than local Docker. The earlier review of
public items left that open: only the core implements `JobHost` and `DockerDriver`. No design or
roadmap in the repository speaks of another host. If you have one in mind, `JobHost` and what it
names are an extension point (C3) and stay.
One Docker guard of the binary's tests (`guard_cli_kill_live`) runs a job body of its own through
`supervise_entry`; it moves into the core's tests.

## Staying public

The operations with their context, inputs, records and errors; `Store` and its layout; `JobDir`,
`JobEvents` and `classify`, to read a job; `Config`, `ConfigEnv`, `Resolver`, to read settings;
selecting and analysing stored outcomes (`select`, `Report`, `analysis_report`); importing with
rules (`import`, `ImportRules`, `ingest_raw_with`); `EventSink` and `Harnesses`, which a consumer
supplies.

## To decide

1. Group C: hide, or keep as documented entry points?
2. Group D: hide, or keep `JobHost` and what it names for another execution host?

Hiding costs one line in a changelog now, since this release is already breaking. Hiding later
costs a breaking release of its own; making an item public again never does.
