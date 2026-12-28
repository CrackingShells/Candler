# Candler — Architecture

The design of Candler. The wire schemas and milestones M1 (contracts), M2a (evaluation parity)
and M2b (execution parity) are built; what a later milestone owns names it. Where built code
still falls short of a rule stated here, the rule stands and the shortfall is a code defect. Points marked *provisional* are expected
to move once code meets real harnesses; the rest stand unless implementation proves them wrong, and
then this document changes together with the code. The reasoning behind the design, and its review,
are in the `candler_core` reports of mcp-python-ingestion (`__reports__/candler_core/` on branch
`feat/skill-htn-creator`).

## Executive Summary

- **Problem.** Running and evaluating LLM agents is welded into one domain-specific Python harness
  (`htn_creator_eval`, 22k lines): a closed grader dispatch over 10 `grading_spec.type` values,
  trace parsing for Claude Code only, a CLI whose flags are mostly derivable, and one Python process
  spawned per expectation per run.
- **Proposed change.** A standalone Rust core with two equal halves behind one operation API:
  - **execution:** run agents through shipped harness drivers under controlled conditions;
  - **evaluation:** grade traces and artifacts, fresh or on disk, through out-of-process evaluator
    plug-ins speaking one protocol.

  The library, a lean CLI and (later) an MCP server are thin surfaces over the API. Domain science
  enters only as plug-ins. The core depends on no project.
- **Non-goals.** Domain science (HTN tiers, PlanTrace, the `check_*` scripts stay in their project);
  LLM-as-judge gates; adversarial security isolation; dashboards and figures.
- **Biggest risks.** A trace model that drops signal; a driver trait shaped like Claude Code;
  supervision leaks (orphans, detached descendants); parity failures that are really instrument
  drift; fork safety in the Python helper on macOS; the team's first Rust project.
- **Validation.** Golden-regrade parity on the 240-run corpus (the 8,880 Tier A–C rows of its
  10,320; Tier D uncompared); execution
  parity with today's `run` on a smoke matrix; a second harness (OpenCode v2) and a second plug-in
  (`waiting-on-processes`) that has exercised the contract, in a dogfoodable 0.x.

## Current State

```mermaid
graph TD
  subgraph htn_creator_eval [htn_creator_eval: one Python package, 22k lines]
    CLI[CLI: run / grade / show / inspect / run-config] --> SUITE[suite: orchestration, resume with wipe, results layout]
    SUITE --> SB[sandbox build + confinement hook]
    SUITE --> AG[claude --print, killed by pid only]
    AG --> SP[stream_profiler: Claude Code events only]
    SUITE --> GR[grader: closed grading_spec.type dispatch]
    GR -->|one python -m per expectation, 60 s each, stdout regex| SK[skill's check_* scripts, editable working tree]
    GR --> TD[check_tier_d: per-run servers since 0.4.2]
    SPEC[eval.json: 43 expectations] --> GR
    GR --> OC[_outcome.py: pass, fail, blocked counted; not_measured, not_applicable excluded]
  end
```

Measured on the eval env (2026-10-28): a bare interpreter starts in 34 ms; a spawn plus checker
import costs 40–285 ms. 18 expectations per run are graded by spawned skill scripts, so a 240-run
regrade spends roughly 5–15 CPU-minutes on startup alone.

## Proposed State

```mermaid
graph TD
  subgraph Surfaces
    LIB[library] --> API
    CLI[lean CLI] --> API
    MCP[MCP server: later] --> API
  end
  API[operation API: resolve, jobs, budgets] --> JOB
  JOB[job supervisor: one detached process per job] --> EXE
  JOB --> EVA
  API --> ANA
  SUP[process supervisor: spawn, child records, deadlines, stop escalation, stray sweep, slots]
  subgraph EXE [Execution]
    ORCH[orchestrator: matrix, run identity, resume, budgets] --> HD{harness driver: Claude Code, OpenCode v2, ...}
    ORCH --> ISO{isolation: host or container}
    HD -.describes.-> SUP
  end
  subgraph ING [Ingestion]
    RAW[raw traces with receive times] --> TR[trace readers] --> TM[normalised trace model]
    LEG[legacy importer] --> TM
  end
  SUP --> RAW
  EXE --> STORE[(run store: files-first)]
  TM --> STORE
  subgraph EVA [Evaluation]
    REG[registry: plug-in manifests + suites] --> ENG[evaluation engine + outcome algebra]
    ENG -->|JSON-RPC on stdio| EVP[evaluator process per request]
    ENG --> OUT[(outcome store: one file per request)]
  end
  STORE --> ENG
  EVP -.spawned by.-> SUP
  JOB --> EVT[(job dir: job.json, events.jsonl, children, lock)]
  subgraph ANA [Analysis]
    AGG[selection rule, rates over weights, stats: tables out]
  end
  OUT --> AGG
  subgraph PLUG [Domain plug-in, e.g. htn, Python]
    MAN[plug-in manifest] --> REG
    SS[suite file] --> REG
    EV[evaluator command + pinned checker library + Python helper] -.declared by.-> MAN
    FX[fixtures, inputs] --> ORCH
  end
```

### Layer responsibilities

| Layer | Owns | Never owns |
|---|---|---|
| Operation API | The operation set, argument resolution with the source of every value, jobs, budgets, confirmations | Any domain notion |
| Job supervisor | Job identity, the job directory, the event stream, cancellation | What a run or an outcome means |
| Process supervisor | Every process Candler starts (agents, evaluators): spawn into its own process group, child records, deadlines, stop escalation, stray sweep, machine-wide slots | Harness or evaluator semantics |
| Execution | Experiment matrix, run identity, resume, isolation, the resolved MCP configuration, artifact collection | What the artifacts mean |
| Harness drivers | Harness-specific data: config files, command line, stop action and signal, exit classification, what to collect, version detection | Starting, timing or killing processes |
| Ingestion | Trace readers, the normalised trace model, the legacy importer | Judgement |
| Run store | Run identity, content-addressed artifacts, the workspace view, manifest, integrity, the invalid-run ledger | Grades |
| Evaluation | Plug-in registry, suite resolution, `applies_to` and dependency `blocked`, evaluator requests, the outcome store | Domain logic |
| Evaluators (plug-in) | Domain science over trace + artifacts + snapshots + inputs + metadata | Layout, statistics, which runs an expectation applies to |
| Analysis | The selection rule, rates, tests, intervals, multiplicity; JSON or CSV tables | Re-deciding any outcome; drawing figures |

### Documents and surfaces

**Four audiences, one source per fact.** Candler's text is written for four audiences. Each fact has one source, and every other place that shows it is generated from that source or does not show it.

| Audience | Serves | Files | May hold | May not hold | Source of truth |
|:--|:--|:--|:--|:--|:--|
| Store window | a person or agent deciding whether Candler fits | `README.md` | what Candler is and is not, its main features, a quick start, the way to more | crate or verb inventories, version numbers, plans, anything a code fact owns | hand-written, short, with no copy of a code fact |
| Web-wide | a visitor who reads, with internet, what Candler specifies | `docs/` (contract pages, statistics, config pages), `crates/candler-schemas/schema/` | reference: fields, rules, refusals, versions, method and caveats | design rationale, roadmap, contributor rules | tables and samples generated from schemas, manifests, `codes.toml`, the path table and fixtures that tests parse, under a drift test; hand text only where generation cannot speak (Surface, Notes, method prose) |
| Interactive | an agent or person using Candler in an isolated environment, offline | the CLI (`--help`, refusals, JSON), the MCP server, the skills, the package docstrings | everything the caller needs to act: values, domains, exit codes, the same facts the web pages show | a link to `docs/`, a URL, a pointer that needs a network; a hand copy of a fact | the binary and the package: the same schemas, registry and tables the pages are generated from |
| Development | an agent or person who changes Candler | `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `__design__/`, `__reports__/`, `__roadmap__/` | rules, rationale, plans, history | a consumer entry point; a claim a consumer relies on and no guard checks | hand-written; a rule a test can hold is held by a guard |

**The offline rule.** The interactive surfaces (CLI, MCP, skills) are self-contained and work with no network: they never link to `docs/` and never need it. What a page of `docs/` says that an interactive caller needs must reach that caller from the same source, through the binary or the package. The rule requires of the MCP server only that its content is served from what it ships; the shape of its tools and resources is decided when the server is planned. The generator of the config pages is test code, so offline delivery of the path vocabulary and the config keys is not built yet.

**Consequences.**
1. A hand copy of a code fact, in any audience, is a second source: remove it or generate it.
2. A page never says in prose what a guard or a refusal already says.
3. Web pages may link each other and the repository; interactive text may not link them.
4. A fact two items would both own gets one owner in the owning crate; pages are slices of it.

One named exception to (1): an example a test imports may repeat a signature (the helper's author page).

**The box border.** The experiment file declares what the box must hold: its servers, the configuration it references (skills, instructions), its read-only mounts. Candler builds the box from those declarations and the author's build context. Software the agent uses at run time, MCP servers included, belongs in the image build; read-only mounts are for the files the agent works on (data, or code it analyses, even when that code is an MCP server). Candler is responsible that each declared stdio server starts in the box it built: once per job, before the first run, in a container set up as a run's, each server's start command must start and stay up, or the job is refused. Whether a server answers MCP correctly once started is recorded by the harness's census at each run; what the author's build context adds beyond the declarations is the author's.

### Workspace

crates.io has one flat namespace without organisation scopes, so crates carry the project prefix
(`candler-*`, hyphenated; Rust code sees `candler_core`), not the organisation's name. The
maintainer who published them is their one owner on crates.io, by choice: no team is a co-owner. CI
publishes new versions through each crate's trusted publisher (`CONTRIBUTING.md` §Enforcement).

| Crate | Holds | Who names it | Tag |
|---|---|---|---|
| `candler-schemas` | Every wire type as a serde struct; generated JSON Schema files committed beside them | A Rust program that reads Candler's records | `schemas@x.y.z` |
| `candler-core` | API, resolution, job and process supervisors, orchestrator, store, evaluation engine, outcome algebra, analysis (`statrs`) | A Rust program that uses Candler as a library | `vx.y.z`, shared with `candler` |
| `candler-harness` | The public `HarnessDriver` (with its reference layout), `TraceReader` and `SessionTracker` traits and the settings table types | The author of a driver for another agent | `candler-harness@x.y.z` |
| `candler-harness-claude-code`, `candler-harness-opencode` | Shipped drivers, readers and reference layouts, one crate per harness | A library user who runs agents | `candler-harness-claude-code@x.y.z`, `candler-harness-opencode@x.y.z` |
| `candler` | The binary: CLI, and later the MCP server as a subcommand | Anyone running experiments | `vx.y.z` |

The published crates are one product: each inherits the workspace version, requires its siblings by
exactly that version, and is released with all the others. A program that uses several of them
therefore always gets crates built together, whichever one it updates.

`cargo install --locked candler` is the install; the five supporting crates are published because
cargo requires every dependency of a published crate to be published. The test-only crates are not
published. CI builds each published crate from its own tarball
(`cargo publish --workspace --dry-run`), so a crate that reads a file outside its package fails the
pull request. A crate that its tests alone need is a dev-dependency by path, with no version: cargo
drops it from the published crate, and `release-plz`, which ignores dev-dependencies when it orders
the crates, can publish them in its order.

**Python helper for plug-in authors** (`python/candler-evaluator` in this repo, outside the cargo
workspace, published to PyPI as `candler-evaluator` on its own tag line; the protocol does not
require it, the HTN plug-in uses it): the JSON-RPC loop; the file-descriptor stdout guard; one forked child per
expectation with its deadline; instrument digests and dirty flags; models generated from the JSON
Schema.

Tooling: Rust 2024 edition, Grit `rust-conventions`, `release-plz` (versions and changelogs from
Conventional Commits; CI releases from `main` when `scripts/release_due.py` says a release is due,
shipping every published crate to crates.io by trusted publishing, under one version, with the tags
of the table above and a GitHub release for the core and the schemas; `CONTRIBUTING.md` §Versioning), `cocogitto`
(`cog verify` in a `commit-msg` hook and in CI). `serde_json` with `float_roundtrip`.

#### What a crate exposes

An item is **API** when a consumer the README names needs it to use candler-core: a library user
doing execution or evaluation, or a surface (the CLI today, the MCP server later). It is API when it
is one of:

| Clause | API item | Example |
|---|---|---|
| C1 | an operation (§Operation API), its input, its result or record, or its error | the `analyze` result |
| C2 | a module entry point the core README or this design documents; a published `docs/contract/` page that an item generates counts as that item's documentation | `Store`, `Resolver`, `CONFIGURATION_PATHS` |
| C3 | an extension point a consumer implements | `EventSink` |
| C4 | a type that appears in the signature of an API item, so it stays nameable | `EffortLevel` and its `from_text` |

An item is **internal** when it is a step in how core carries out an operation: a statistics step,
an argv builder, the input of a private decision, a constructor only the orchestrator wires.

- Tests are not consumers. Neither a caller count nor test convenience decides a verdict.
- The target is this design: the operations, the documented entry points, the extension points and
  the types they name. Today's set of `pub` modules is not the target.
- An internal item is not `pub`. Its guard sits beside the code (a sibling `tests.rs`) or drives
  the operation or entry point that uses it from `tests/`, preferring the second where a consumer
  path exists.
- A doubtful item goes to the maintainer; it is never kept `pub` "to be safe".

Worked examples:

- `EffortLevel::from_text` is API by C4. `EffortLevel` sits in the signature of an API item, and
  its parser is how a consumer builds one from text, so it stays `pub` even though no consumer calls
  it yet; a caller count of zero would have made it private.
- `holm_groups` is internal. It is one step of the statistics behind the `analyze` operation, whose
  result is the API (C1); no consumer composes the step on its own. A count of its callers, all of
  them tests, would have made it look like API.
- `CONFIGURATION_PATHS` is API by C2. The contract page `docs/contract/configuration-paths.md` is
  generated from it, so the page documents it, and a harness-driver author checks a driver's answers
  against it. It and its row types (`PathRow`, `Kind`, `Class`, `Reach`, `ConfigFile`) stay `pub`,
  though no surface calls them.
- `EndInput` is internal, by route A. It carries the facts of a private decision (which end a run
  had, `runner::exec::ends`) and no API signature names it, so it is private and its guard moves beside the decision. A
  count of the tests that build it would have kept it `pub`.

### Workspace targets

Candler builds and runs on Linux and macOS. On Windows it runs inside WSL2, where it is Linux;
Docker Desktop on Windows already runs on WSL2. The binary refuses to compile on a non-unix target,
with one `compile_error!` whose message names WSL2, so no stub arm compiles nowhere. `candler-schemas`
and the Python helper stay portable.

A native Windows port is a milestone of its own, after M7. It starts from the committed inventory
`crates/candler-core/tests/vectors/platform_inventory.toml`, which lists every file that calls a
unix-only API (`std::os::unix`, `rustix`, `libc`): 20 at the time of writing, each with what it uses
and its Windows counterpart. A guard fails when a file outside the list starts to use one, so new
code goes through the existing seams (`Signaller`, `Supervisor`, the job lock and the slots) or
extends the list deliberately. The counterparts:

| Candler needs | Unix | Windows |
|---|---|---|
| Stop a process group, with escalation | process groups, `killpg` | Job Objects |
| Catch descendants that escape | subreaper and marker sweep | Job Objects (no sweep) |
| Never signal a reused pid | pid plus start time | a held process handle |
| Job lock, machine-wide slots | `flock` | `LockFileEx` |
| Detached supervisor | `setsid`, re-exec | `DETACHED_PROCESS` |
| Agent isolation | Docker CLI | the same CLI, with host path forms for mounts |
| The helper's isolation of each expectation | `os.fork` | a spawn mode |

## Terms

Each word is defined here once. Later sections use it and point back.

- **Factor.** A field path declared in `factors`, with its ordered levels.
- **Level.** One value of a factor: a scalar, a table that fills the values under the factor's path, or a reference taken whole.
- **Footprint.** The leaf paths a factor's levels fill, as `leaves_of` unfolds them. `ExperimentFile::build` computes one per factor and refuses two that overlap (`check_overlaps`). The run manifest records it as the factor's `owns`. A reference is one leaf, and so is a table kept whole at a table-valued path.
- **Cell.** One level of each factor together with the fixed values: the resolved values a run holds. Its digest is the cell digest (§Run manifest). An arm is a cell.
- **Treatment.** What a run receives under the design: its level of each declared factor. The run manifest records it as `treatment` (§Run manifest). The word names no kind of configuration: a skill is a treatment only when a factor varies it, and a value held fixed is a condition.
- **Reference.** A value that names agent configuration kept outside the experiment file, by source and path, instead of holding its content (§Configuration by reference).
- **Pin.** What a cell holds in place of a reference: the extracted content's path, digest and git identity, resolved once (§Configuration by reference).
- **Block.** The level combinations of the declared factors other than the compared one (§Analysis statistics).

## Operation API

`candler_core::ops` is what every surface calls; the binary reads arguments, renders and picks the
exit code. Every operation takes a `Context` (the caller's working directory, store, harness
drivers, supervisor executable, build and event sink). Every one that can fail does so with an
`OpError`, whose `record()` is the `refusal/1` record below. Where the work can be partly done, the
answer is an `Outcome`: the record and the failure that goes with it.

| Operation | Input, besides the context | Record | Error when |
|---|---|---|---|
| `resolve` | experiment file + overrides (`ExperimentRequest`) | `resolution-report/1`, in an `Outcome` | the file, an override, the harness or a cell is refused; a check fails |
| `run` | `ExperimentRequest`, `force` | `job-started/1` | resolution or planning refuses; docker, the store or the supervisor fails |
| `evaluate::prepare` | suite file, job or run glob | none: a `PreparedEvaluation`, no job made | no plug-in, slot or store; the suite, a plug-in or the preflight fails |
| `evaluate::start` | a `PreparedEvaluation` | `job-started/1` | the job's directory or supervisor fails |
| `evaluate::report` | job id, the `Waited` of `wait` | `evaluate-report/1`, in an `Outcome` | the job was killed, failed or left no report; a request failed |
| `wait` | job id | none: a `Waited`, how the job ended | no such job; its recovery fails |
| `events` | job id, `follow` | none: `Events`, batches of the event envelopes | no such job; its log cannot be opened |
| `list_jobs` | — | `job-list/1`, in an `Outcome` | `jobs/` cannot be listed; a job cannot be read or recovered |
| `kill_targets` | a job id, or none for all | none: the job names | `jobs/` cannot be listed |
| `kill` | those names | `kill-report/1`, in an `Outcome` | a job could not be stopped |
| `ingest` | raw trace directories, or legacy results folders + rules file | `ingest-report/1`, one or one per folder, in an `Outcome` | the rules, a reader or a path is refused |
| `analyze` | `AnalyzeOptions`: evaluator, experiment file | `analysis-report/1` | the evaluator cannot be chosen; the treatments disagree |
| `diff` | `DiffOptions`: two evaluator versions, equivalence file | `diff-report/1` | a version or the equivalence file is refused; nothing was compared |
| `show` | an evaluator, or none for all | `show-counts/1` | the evaluator is refused; the store cannot be read |
| `rates` (in `show`) | an evaluator, or none when the store has one | `rates/1` | the evaluator cannot be chosen |
| `inspect` | run directory, run key prefix or job id | `inspect-run/1` or `inspect-job/1` | the target names no run or job, or several |
| `transcript` (in `inspect`) | the same target, a `TranscriptForm` | none: one line per trace event | the target is a job, or the run has no trace |
| `list_experiments` | paths | `experiment-list/1` | the configuration cannot be read |
| `supervise` | job id, the job's spec as a stream | none: returns when the job has ended | the spec is refused; the job's directory or supervisor fails |

`run` and `evaluate::start` are the long-running ones: both start a detached supervisor and return
its job's id. A library caller then calls `wait` or `events`, and `kill` to stop it. Ingestion runs
in the caller, repeats to the same store and is safe to interrupt. `run` and `evaluate` need the
`candler` executable (or one that calls `supervise`) as `Context::supervisor_exe`.

**Resolution order (all surfaces):** explicit argument > experiment or suite file > project config
> user config > derived value > core default. `resolve` reports each value's source and the
manifest records it. Values that can be known are derived, never asked for. `resolve` is the real
preflight: skill checkout at the pinned tag, isolation build, plug-in environments (built once per
lock digest), evaluator `describe`, harness version and capabilities, secrets present, gateway auth
probe. No tokens are spent.

**Value sources** (`ValueSource`, recorded per value): `explicit_argument`, `experiment_file`,
`project_config`, `user_config`, `derived {step}` (the preflight step that derived it),
`core_default`, `imported {file}` (the legacy importer, naming the run-relative source file), and
`unrecorded`, which carries no value: the source system did not record it, and nothing guesses it.

**Preflight steps** are registered with the resolver, which runs them in registration order. Each
step sees the configuration, the caller's working directory and the values resolved so far
(including what earlier steps derived); a duplicate step name is refused, and so is a path that
two steps both derive. Every failed check is
reported before resolution fails. The milestones that own a check (evaluation, execution) register
its step; `resolve` itself knows none.

### Configuration

| File | Where | Keys |
|---|---|---|
| Project config | `candler.toml` in the project root, the nearest ancestor of the working directory holding one | `store.root` (default `<project root>/.candler/store`; with no project, `$XDG_STATE_HOME/candler/store`, else `~/.local/state/candler/store`), `plugins.dirs[]`, the directories `evaluate` finds plug-ins in |
| User config | `$XDG_CONFIG_HOME/candler/config.toml`, else `~/.config/candler/config.toml` | `slots.count`, `slots.evaluators`, `gateway.upstream_ca` (a PEM file of the CAs the gateway sidecar trusts for the model upstream; its bytes reach only the sidecar, never the cell digest, argv, the job record or the agent) |

Unknown keys are refused, naming the file and key. A machine-wide setting (`slots.count`, `slots.evaluators`, `gateway.upstream_ca`) is
refused in a project config; a `gateway.upstream_ca` that cannot be read as PEM is refused with
`config.upstream_ca_invalid`. The supervisor is given the launcher's `XDG_CONFIG_HOME`, so it reads
the same user config. A relative path written in a config file resolves against that file's
directory; a relative path given as an argument resolves against the caller's working directory
(I14).

**Formats.** Documents people write (configs, experiment and suite files, plug-in manifests) are
TOML; records and messages are JSON. Either is validated, after parsing, against its JSON Schema.
Keys with a unit carry it: `deadline_ms`, `grace_ms`, `wall_s`, `max_cost_usd`.

### Budget

| Field | Meaning | On reaching it |
|---|---|---|
| `per_run.wall`, `per_run.turns?`, `per_run.cost?` | Caps on one agent run; a condition, the same for every arm | The run ends, `ended_by = cap`; the run is valid |
| `max_runs?`, `max_tokens?`, `max_cost?`, `wall?` | Caps on the job | Runs in flight end `invalid(budget_stop)`; no new run starts |
| `max_parallel` | Concurrent agent runs or evaluator processes in this job; default 1 | — |

Across jobs, without a daemon, there are two machine-wide pools of slot files, because an agent run
holds its slot for minutes or hours while an evaluator is a short, CPU-bound process. Each agent
process takes one slot file of the agent pool (`~/.local/state/candler/slots/<n>.lock`, N from
`slots.count`). Each evaluator process takes one slot file of its own pool
(`~/.local/state/candler/evaluator-slots/<n>.lock`, N from `slots.evaluators`), so an evaluation
never waits behind agent runs. Both are taken with `flock` and released by the kernel when the
holder dies. The default of `slots.evaluators` is derived from the CPU count: half of it, rounded
down, and at least 1. The default of `slots.count` is *provisional*.

### Experiment file (`experiment/1`, on the `schemas@` line)

A TOML document: `schema`; `fixed` (field path → value, the same in every cell); `factors` (field
path → its levels, in order); `replicates`; `budget` (the fields above, with units in the keys:
`per_run.wall_s`, `per_run.turns`, `per_run.max_cost_usd`, `max_runs`, `max_tokens`,
`max_cost_usd`, `wall_s`, `max_parallel`); `harness`; `secrets[]` (variable names
only); `inputs[]`. A level is a value, or a table that fills the values under its path (a model
level sets the model id and its provider settings together). The cells are the cartesian product
of the factor levels, in the order the factors and levels are written; listing them is a pure
function of the file (`ExperimentFile::cells`), and running them belongs to the orchestrator. A
field path is dotted: `^[a-z][a-z0-9_-]*(\.[a-z][a-z0-9_-]*)*$`, so a skill or harness name such as `htn-creator` is a segment.

- **Table-valued paths.** Any other table in `fixed` or in a level flattens into one value per
  leaf. A path whose value is a table kept whole does not: `candler_schemas::execution::
  HELD_WHOLE_PATHS` lists them (`prompt.values`, the free-key `hooks` and `instructions.global`, and
  the paths that take a reference), and `takes_reference` answers for the last. Every value written at or below such a
  path, in `fixed` or in a factor's levels, nested (`[fixed.prompt.values]`) or quoted
  (`"prompt.values.x"`), folds into one object value at that path, placed where the first of them
  stood, so a cell holds one `prompt.values`. Two values that give one leaf, or one leaf below
  another, are refused (`Duplicate`, `PathOverlap`), and so is a table there that holds no value
  (`EmptyTable`), written in TOML or in a hand-built JSON document. The rule changes the cells of
  no file that has no table under a table-valued path, and no TOML file that was valid becomes
  invalid. `cells()` stays in `candler-schemas`, where the list lives.
- **References.** A configuration path that takes a reference holds a table `{source, path?, tag?, commit?}` in `fixed` or as a level (§Configuration by reference).
- **Inputs.** `[[inputs]] {kind, path, at?, audience}` declares a file or a directory a run reads.
  `kind` is a name, unique in the file; `build_inputs` is reserved for the files an environment
  build reads. `path` is relative to the experiment file (I14). `at` is the workspace directory
  the input is mounted under: relative, with no `..` segment, `.` when absent. `audience` is
  `agent` (the default) or `evaluators`. Each file of an agent input is mounted read-only at
  `at/<path>`, from its blob, and the input's digest enters the cell. An input for `evaluators`
  never enters the isolation (I8): it reaches an evaluator through its context only, and its
  digest stays outside the cell (§Run manifest). The files are read before any job directory
  exists, and the declaration is refused when a path is empty, absolute or holds `..`; a path or
  anything under it is a symlink, a special file or a name that is not UTF-8; a directory holds no
  file; a name or `at` holds a comma, a newline, a carriage return or a NUL; two mounts collide
  (one workspace path, or one inside the other); a kind repeats; or the kind is `build_inputs`.
  An empty file is a valid input.
- **Agent environment.** The experiment declares the environment's contents in two settings under
  `isolation`, next to `isolation.build.requirements`, the sources of the env lock. They are
  settings, not cell values (§Agent environment and secrets), and `resolve` validates both before
  any docker call.
  - `isolation.build.prune` lists file names the env build deletes after the install, each
    `^[A-Za-z0-9._-]+$` and neither `.` nor `..`. It is part of the env image's key: with nothing
    pruned the key is the lock's digest, otherwise the sha256 of the lock's hex digest followed by
    a NUL byte and each distinct name, sorted. The env image's tag joins that key and the base
    image's content tag (`<key>-src-<12 hex>`), so each base has its own env image for one lock.
    The image's own id enters the cell as `isolation.image`, unless the experiment file or an
    argument sets `isolation.image`: the cell then holds the image it names, and the run starts in
    that image.
  - `isolation.build.context` is a path relative to the experiment file, or a `ref:` path
    (§Configuration by reference): a tree of the extraction of a reference the cell holds. The image
    step writes it to a scratch directory and gives that directory to the
    experiment's own layer, so `inputs[build_inputs]` digests the extracted bytes: equal trees at
    two commits give one digest and one image. A link in the tree is refused. A package in the tree installs offline from the experiment's Dockerfile
    with `uv pip install --python /opt/env/bin/python --no-deps --no-build-isolation /tmp/pkg`
    after `COPY . /tmp/pkg`, non-editable; the env venv carries setuptools, so a package with
    another build backend (hatchling, poetry-core) lists the backend in
    `isolation.build.requirements`.
  - `isolation.record_packages` lists import package names, each `^[a-z_][a-z0-9_]*$`. Each run
    reads the distribution and version of each from its env image and records them under
    `provenance.packages` (§Run manifest).

### Configuration by reference

The agent's configuration under test (a skill, an instruction file) enters an experiment by naming it, not by copying it. One form serves every configuration path that takes a reference. There is no section, setting, typed root or factor exception per kind of configuration, and a study with no reference at all is valid.

```toml
skills.htn-creator              = { source = "../..", path = ".claude/skills/htn-creator", tag = "v0.4.2" }
instructions.global.claude-code = { source = ".", path = "variants/AGENTS-b.md" }
```

- **The form.** A table `{source, path?, tag?, commit?}`, written in `fixed` or as a factor's level. `source` is a local directory. `path` is a file or a directory inside it, the root by default. `tag` and `commit` name a git identity. A local directory that is not a git checkout has neither and is pinned by its content digest alone.
- **Local sources only.** A `source` with a URL scheme is refused as `config.reference_source_not_local`. Candler fetches nothing from a remote. A relative `source` written in the experiment file resolves against that file's directory, and given by `--set` against the current directory (I14).
- **One leaf.** A reference is one leaf for `leaves_of` and for the footprint, as `prompt.values` is, so a factor's level is the whole reference. Two levels whose pins are equal are refused at plan time (`ExecutionError::Document` at `/factors`); levels that differ in commit alone are two cells.
- **The pin.** The step `reference_pin@1` replaces each reference in the cell by its pin `{path, digest, commit?, tag?}`, and the pin is what the cell hashes. A tag or a commit is resolved in the source's git directory first, so a reference that names a tag carries the commit it resolves to; a tag and a commit that disagree are refused, and a tag that no longer names the recorded commit is refused at resume, naming the path with both commits. `digest` is the content digest of the extracted `path`. `source` is recorded in `sources[]` as an absolute, lexically normalised path (no `.` segment, each `..` applied to the text, no symlink followed) and never enters the digest, so two checkouts of one commit give one cell.
- **Extracted once.** The planner pins and extracts each distinct reference once per plan, at its pinned commit and never from the working tree. The image build context, the ground-truth refusal and the staging read that one extraction.
- **The layout contract.** The harness driver says where a reference lands in the agent's home or workspace: `HarnessDriver::layout(path) -> Option<Target>`. The layouts are `skills.<name>` (a tree: `.claude/skills/<name>/` for Claude Code, `.opencode/skills/<name>/` for OpenCode), and `instructions.global.<harness>` and `instructions.workspace` (a file, laid out as that harness's instruction file). The core extracts the tree and the driver only places it. Which paths take a reference is said once, by the experiment file's path catalogue, and a value there is a reference when it is a table (at `instructions.*` a string stays inline text); a reference is never recognised by its keys, since `source` is a legal hook event or file name. A path that takes a reference but has no layout in the cell's driver is refused at `resolve` as `config.reference_not_laid_out`. Hooks, MCP server trees and agent plug-ins take no reference: a reference-shaped table there is read as that path's own value and refused by its reader, so no reference is ignored either way; those paths take a reference when a design says where their script lands and how its command names it. The staging collision refusal covers every laid-out reference, so none displaces Candler's observation hooks or a rendered file, and the driver's `collect()` takes its exclusions from the same layout, so a laid-out tree never returns as agent output.
- **The `ref:` grammar.** `isolation.build.context` and `isolation.build.requirements` take `ref:<config path>/<subpath>`: `<config path>` is a dotted field path (it holds no `/`), `<subpath>` a path inside the extraction of the reference the cell holds there. The prefix is valid in the experiment file. A cell that holds no reference at `<config path>` is refused as `config.reference_absent`. `dockerfile` and `lock` stay the experiment's files.
- **References and inputs.** An input (`[[inputs]]`) is task material, mounted for the agent or kept for the evaluators. A reference is agent configuration, laid out by the driver. Both enter the cell by content digest: an input as `comparable.inputs[]`, a reference as its pin in `comparable.values`. Ground truth never reaches the agent through a reference either: the ground-truth refusal scans every extracted tree and file (I8).
- **The seam.** One function gives each reader the local git directory of a reference's source: the resolver. The image build, the ground-truth refusal and the staging receive that directory and the pin, never the source as written. A remote-source feature extends that function, lifts `config.reference_source_not_local` and puts the URL where `sources[]` holds a path today; no reader changes.
- **Retired forms.** The `[treatment]` section, the setting `request.treatment` and the prefix `treatment:<path>` are refused, each naming the reference form that replaces it.

### CLI surface over the jobs

| Command | Does |
|---|---|
| `candler run <experiment> [--set PATH=VALUE ...] [--force]` | Resolves (file first, `--set` overrides), plans, then starts a job; prints `job-started/1`, or the job id under `--format text` |
| `candler ls` | Lists experiment files under `<project root>/experiments/`, recursively, plus any path given; with no project, under `./experiments/`. A TOML file that does not parse as `experiment/1` is listed as skipped, with the reason |
| `candler ps` | Lists jobs with id, experiment, state, progress |
| `candler kill <id> \| --all` | Stops jobs and prints `kill-report/1`; asks for confirmation unless `--yes` / `-y`, and is refused off a terminal without it |
| `candler watch <id> [--live]` | Follows a job's events: it prints event records by default; `--live` or `--format text` draws progress |
| `candler ingest <path>...` | Turns raw harness trace directories (one run per stream; the registry's drivers recognise the stream and supply the reader) into runs; with `--rules <file>`, imports a legacy results folder under the import rules the TOML file states. It runs to completion in the caller, repeats to the same store and is safe to interrupt; `candler import` stays as a hidden alias for a results folder |
| `candler resolve <experiment> [--set PATH=VALUE ...]` | Prints `resolution-report/1`: every value and setting with its source and the preflight results, or every failure; starts no job |
| `candler inspect <run dir \| key prefix \| job id>` | Shows the run, or the job's runs, with outcomes, evidence, provenance and integrity, deriving the store from a run directory |
| `candler analyze [--evaluator <name@version \| version>] [--experiment <file>] [--format json\|csv]` | Reports rates, Wilson intervals and pairwise tests (§Analysis statistics). It reads the experiment file `--experiment` names |
| `candler evaluate <suite> [<job-id> \| --runs <glob>]` | Starts the evaluate job, prints its id on stderr, waits for it and prints `evaluate-report/1`; Ctrl-C stops the job. With no selection it grades the runs with no complete outcome set for the suite's evaluator versions |
| `--format text` | On every verb: the text rendering of the output, and of a refusal on stderr (below); without it a data verb prints its JSON record and a refusal prints one `refusal/1` record |
| `candler show`, `diff` | The other operations |

Every verb reads one store root: `--store <dir>`, given anywhere on the line, else `CANDLER_STORE`,
else the configuration's `store.root`, else the default above, as `resolve` layers them. A verb
that finds none refuses, naming the three ways to give one.

**Terminals.** `watch` prints event records by default, and `--live` draws progress.
Colour is on only when stdout is a terminal and `NO_COLOR` is unset; there is no `--no-color`. The
`candler-core` embeds the Docker build contexts (`crates/candler-core/assets/docker`) with
`include_bytes!` and a run writes them below the store root, in a
directory keyed by their digest, so the binary and a library user run from any directory.

Every data verb prints its record as JSON on stdout, and a refusal prints one `refusal/1` record
per line on stderr. The option `--format text` asks for the text rendering of both. It is neither
derived nor a file setting: what parses the caller's output is not visible from the terminal, and a
refusal can come before any file is read. Deriving it from whether a stream is a terminal would hand
JSON to a human who pipes and text to an agent behind a pty.

"Experiment" names the file that declares factors, levels, replicates and budget (today's
`run_config` YAML). The experiment is never called a plan, which collides with HTN planning: the
file, its schema and every user-facing name say "experiment". The ban covers that configuration
only; what execution derives from an experiment (the runner's `RunPlan`, a cell's
`ContainerPlan`) and the `plan.*` keys of an imported legacy `experiment.json` keep their own
names.

## Jobs, runs and supervision

### Job

- **No daemon.** Each job is one detached supervisor process. When no job runs, nothing of Candler
  runs.
- **Job directory** `<store>/jobs/<job-id>/`: `job.json` (id, supervisor pid and start time, spec
  digest, state), an append-only `events.jsonl`, `children/`, and a `lock` the supervisor holds with
  `flock`. `ps` reports a job `lost` when its lock is free and no `job.ended` event exists.
- **Event envelope** (on the `schemas@` line): `{v, seq, at, job_id, run?, kind, payload}`.
  Consumers skip kinds they do not know.
- **First event set** (*provisional*): `job.started`, `job.ended`; `run.started`, `run.ended` (with
  `ended_by` and exit status), `run.failed` (reason code), `run.stray` (survivors found by the
  sweep); `evaluation.outcome`; `process.spawned`, `process.stop_step`, `process.exited`. The job
  record (`job.json`), the envelope and these payloads are on the `schemas@` line.
- **Evaluate job.** An evaluation is a job like a run job: the same record, lock, children,
  subreaper and sweep. Its events add `evaluation.planned {outcomes}`, the number of records the job
  will try to commit, before its first outcome, and `evaluation.outcome` for each committed record.
  `JobSpec` stays the run spec; the job directory holds a `JobSpecFile` (`Run` or `Evaluate`), read
  and written at the job-directory boundary only. The evaluate body has its own serve path, with no
  container. `candler evaluate` starts the job at once and waits for it; the job form is what lets
  `kill` and the recovery of a lost job reap evaluator processes after a crash, and lets one
  `events.jsonl` serve `watch`.
  Every job kind, run or evaluate, leaves `refusal.json` when an error ended it: the `refusal/1`
  record of that error, written before `job.ended` by one function both supervisors call. A
  finished evaluate job also leaves `report.json`, whose `failed_requests` each hold the request
  id and the `refusal/1` record of the error that failed it, built by that same function (the code
  `candler.internal` when the failure holds no coded error); the command prints the record in
  place of a report. The command stops the job on Ctrl-C only: SIGTERM or SIGHUP of the command leaves
  the job running, as it does for any job. Two evaluations over the same runs at once may grade a
  run twice; the readers (`show`, `analyze`, `diff`, the pending selection) take the current
  record under each I4 key, so the run counts once. A claim per run is not in place.
- **Order of delivery:** `run` + events + `ps` + `kill` → `watch` → `ls` + `watch --live`.

### Run identity and resume

- **Run key** = `(cell digest, replicate, attempt)`. The cell digest hashes the cell's comparability
  fields (see the run manifest). Replicates count valid attempts only.
- **One supervisor per experiment:** `<store>/experiments/<digest>/lock`, held with `flock`.
- **Completion** = `run.done`, written (fsync, then rename) after collect and ingest. It seals the
  run: nothing in its directory changes afterwards, and the manifest's `integrity` says whether the
  run counts. The manifest may be rewritten until then.
- **Resume** replays the stored resolved values, never re-derives them. If a value that is re-checked
  differs (a harness that auto-updated, a missing secret, a moved tag), resume refuses unless forced,
  and a forced deviation is recorded on every run it affects. Before reusing a run, resume reaps the
  recorded children of any lost job.
- **Which stored cell is replayed:** a stored cell answers a fresh cell when they have the same
  harness name and the same value on every path the experiment file or an argument sets, each pin
  compared by its identity: its path and tag, plus its commit when no tag names one. The digest,
  and the commit a tag names, are re-checked facts, so a moved tag, or edited content in a source
  that is no git checkout, is a changed fact and not another cell. An `isolation.image` the file
  or an argument sets is compared like any such path; the image ID the image step derives is a
  re-checked fact only when nothing sets the image. A stored cell that answers a
  fresh cell holding its own pins is the stored cell of that cell alone, and no other stored cell
  answers it. A past experiment none of whose cells answers is ignored. One with a cell that
  answers nothing is refused (`runner.stored_cell_unknown`), and so is a stored cell left
  answering several fresh cells (`runner.stored_cell_answers_many`).
- An attempt without `run.done` is sealed `invalid(interrupted)` and stays in the ledger; the next
  attempt gets the next number. Nothing is ever deleted. A forced deviation is listed in the
  manifest's `deviations[] {path, stored?, observed?}`, outside the hash.

### Ends

| End | Run status |
|---|---|
| Completed, agent error, or a per-run cap | valid; `ended_by` measured |
| Gateway or provider error (connection refused, 0 tokens, or an error result carrying a provider status) | `invalid(gateway)`; retried once as a new attempt |
| Job budget, `candler kill`, supervisor lost | `invalid(budget_stop \| killed \| interrupted)`; never charged to an arm |
| Input passed off as output | `invalid(input_leak)` |
| Collection failed, or the reader cannot parse the stream or does not know its format version | `invalid(collection_error \| reader_error \| format_unknown)`; raw kept |
| Infrastructure: the daemon failed (`docker run` exit 125, or the container never started), the container was OOM-killed or killed by someone else (137 with no stop of ours), or the trace is silent | `invalid(infrastructure)`; `ended_by` unknown; never retried |

The driver's `classify_exit` sees the parsed sessions, so an exit 0 with an error result, or a run
with zero tokens, is classified from the trace, not from the exit status.
An error result with no provider status, such as a usage-policy refusal after the agent has
worked, is an agent error: the run is valid and graded, never retried as a gateway failure.
In a container the end also reads `docker inspect` (`State.OOMKilled`, `ExitCode`). The entrypoint's
own `timeout` (exit 124) is the wall cap, as is the supervisor's deadline. When several signals
hold, the first match wins: our stop (`budget_stop`, `killed`), daemon facts, OOM, a foreign 137,
the gateway, the reader, the trace's gateway signals, collection, input leak, then the valid ends.

### Process supervision

- Every child is spawned into its own process group with `CANDLER_RUN=<run key>` (or the request id
  for evaluators) in its environment. Its pid, pgid and start time are written to `children/` as soon
  as the spawn returns.
- **Stop escalation:** the driver's pre-stop action, if any (an HTTP call or a command the core
  runs) → the request's stop hook, if any → the driver's stop signal and grace → terminate the
  process group → kill it → **stray sweep** → the stop hook's destroy step. Every step is an event.
- **Containers (Docker, through the `docker` CLI).** One docker client (`isolation/docker.rs`)
  builds every docker process the core starts: the agent's attached client, the gateway's calls,
  the controls, the image build and the probes. It runs the absolute path of the `docker` binary
  found at start, with an environment allowlist of `DOCKER_HOST`, `DOCKER_CONTEXT` and `HOME`. It
  has no `PATH`, because nothing the core runs through it resolves a program by `PATH`: the
  binary is absolute, and a gateway created from a local image id never pulls, builds or pushes,
  so no credential helper runs. A docker context that needs a helper on `PATH` (an `ssh://` host)
  therefore fails for every call alike.
- **The agent container** is created, recorded, then attached. The core runs `docker create`,
  which returns the id; it writes the container record; it then spawns `docker start -a <id>` as
  the supervised child, and that client's stdout is the stream. `-i` is on both `create` and
  `start` when a session feeds stdin. There is no cidfile and nothing polls for the id.
- **Stopping a container.** Killing the client does not stop the container, so a run in a
  container carries a **stop hook**, attached per spawn request. A stop is `docker container stop -t
  <grace> <id>`, sent to the daemon; while the daemon is reachable the attached client is never
  signalled, so it relays what the agent prints after TERM and exits with the container's own
  exit code. The supervisor's own ladder on the client (signal, terminate, kill) is only the
  fallback for a lost daemon. An agent that ends by itself gets no stop, and the full grace is
  spent only when the agent ignores TERM. A cap or a cancel that was requested classifies the run
  as a stop (`BudgetStop`, `Killed`) even when the agent exits by itself in the race, because the
  attached client returns the container's exit code and validity is keyed on the observed event
  and not on how the client ended; a deadline is unaffected. The hook re-verifies the container before it stops it;
  its destroy step runs only when the escalation ended the child. A run that exits by itself is
  inspected, collected, then destroyed. Agent and gateway containers never use `--rm`, so the
  exit facts survive for the inspect.
- **Container records.** Each container gets `children/container-<cid12>.json`
  (`container-record/1`: `{cid, labels {job, run, experiment}, created_at, image_id, role:
  agent|gateway, spawned_at}`) and the labels `candler.job`, `candler.run`, `candler.experiment`
  and `candler.role` (`agent` or `gateway`, which the destroy guard reads). A control container
  (a version readout, the image build) is the exception: `--rm`, only the label
  `candler.role=control`, and no network except for the image build, which reaches the package
  index over the default bridge; no sweep meets it and the guard never destroys it.
  The entrypoint runs under `timeout <wall_s + 60 s>`, so an orphaned container expires by itself
  on any engine.
- **Stray sweep.** Harnesses start descendants in new sessions (Claude Code 2.1.304 spawns its Bash
  shell and its hooks detached), so a group kill misses them. Inside a container they die with the
  container. On the host, on Linux, the job supervisor is a child subreaper and scans `/proc` for
  the marker; orphans it adopts are signalled one pid at a time after their parent (itself) and
  start time are re-verified, and reaped with `waitpid(pid)`, never `waitpid(-1)`. The scan sees
  every process of the user, other jobs' children among them, so a marker is shared with no other
  job: it ends in its caller's pid and a counter, or in an id minted for the call. A run's is the
  exception and a known gap: it is the run key, which two jobs share when they run one experiment
  over two stores at once, and each may then kill the other's docker client. macOS has no
  host scan and no subreaper: a descendant that leaves its group (an evaluator's `setsid` child)
  survives a `kill` and the end of the job, and the gap is recorded. The docker client and
  first-party commands are the only host children the design vouches for there, and an evaluator
  is neither: its stray survives on macOS, so the end of an evaluate job is complete on Linux
  only. The container sweep lists the job's labelled containers and destroys the strays
  among them. Survivors are evented as `run.stray`, then killed.
- **Supervisor death.** A job is lost when its lock is free and its events have no `job.ended`.
  `ps`, `kill` and `run` reap a lost job's recorded children, its labelled containers, its network
  and its strays; until one of them runs, an orphaned container runs at most to its own `timeout`.
  A lost evaluate job owns no container: its recovery builds no docker client, so `ps` and `kill`
  recover it on a machine with no `docker`. It ends the evaluators' groups and seals the job; it
  does not end a descendant that left its group with `setsid`, because once the supervisor is dead
  such a process has no Candler parent and I22 signals only a process whose parent is the caller.
  Containment by cgroup or pidfd would close that gap and is not in place.
  There is no parent-death signal: setting one needs a `pre_exec` hook, which
  `forbid(unsafe_code)` excludes, and a container outlives its client anyway. Labels, self-expiry
  and the Linux child subreaper (safe through `rustix`) bound orphans instead.
- **Child record** (`child-record/1`, on the `schemas@` line): `{pid, pgid, start, marker,
  spawned_at}`, written and fsynced in `children/` before `spawn` returns. `start` is `{kind: linux,
  boot_id, ticks}` (field 22 of `/proc/<pid>/stat`), `{kind: darwin, sec, usec}`, or `{kind:
  unavailable}`. A liveness check compares the pid *and* `start`, so a reused pid never looks alive;
  `unavailable` never reads as alive.
- **Exit status** `{kind: code, code}` or `{kind: signal, signal}`, the same type in the driver's
  `ProcessExit` and in the `process.exited` payload.
- **Reaping from a record.** `reap(record, stop)` stops a group from its child record alone, so
  resume and `kill` reap a lost job's children with the same escalation.
- **Signalling (I22).** Every signal goes through one choke point, which denies by default. It
  signals only a pid or group this supervisor spawned and still holds in its live child table,
  re-verified (leader pid and `start` match the child record) right before the signal. It also
  refuses a pid or group of 1 or less, its own pid and its own process group, since `kill(-1)`
  signals every process the user owns. A group read back from disk (`reap`, the stray sweep, a
  container census by marker) passes the same re-verification; a mismatch is refused and
  reported, never signalled. Delivery sits behind a crate-internal `Signaller` seam. The
  decision to signal is a function of facts, tested in `supervise/signal/tests.rs`; the guards
  of delivery and of the escalation signal real children that log the signals they receive.
  The guard also signals two kinds of process this supervisor did not spawn, the class of call
  behind the `kill(-1)` incident, so their rules are stricter:
  - a host stray found by the marker scan (`signal_marked`), and an orphan the subreaper adopted
    (`signal_adopted`, its parent is this process);
  - right before the signal, the guard re-verifies the target's pid, its `start` and the run
    marker read again from that process (on Linux, `/proc/<pid>/environ`); a marker match from
    an earlier scan never suffices;
  - it refuses a pid of 1 or less, its own pid, its own process group, a process of another uid,
    and a target that no longer carries the marker. A refusal is a recorded outcome, never a
    fallback to a wider signal;
  - each call names one pid. No path takes a pattern, a name or "all": `kill --all` walks the
    job records one verified target at a time;
  - a group is adopted for stopping only when the job's `children/` records list it and its
    verification passes, never on a marker scan alone;
  - an orphan the subreaper adopted is signalled only if, right before each signal, its parent
    is this process, its `start` is not earlier than the supervisor's own (the same boot; a Linux
    start is counted in 10 ms ticks, so a descendant can share the supervisor's tick), the marker
    re-read from it matches and its uid is ours. The guard signals that pid; it signals the
    pid's group only if the group's leader passes the same check, never because one member
    passed. A reparented process without the marker is refused and left alive.
- **Destroying containers (I22 for containers).** Destroying a container or a network is as
  dangerous as a signal, so one guard holds the only destroy capability. It never destroys by name,
  pattern or "all". A container is destroyable if the job's `children/` records it, or if it is
  labelled for the current job or a lost one (its lock is free) with the matching run, and
  `docker inspect` re-verifies its labels and creation time right before `stop` or `rm`. A
  mismatch is refused and reported. The gateway sidecar, the egress proxies and the per-job
  networks follow the same rule. The destroy calls sit behind a seam with a recording fake, as
  `Signaller` does. The verification is made once per decision: a sweep that destroys many
  containers runs one inspect per decision (`inspect_many`), not one per step. The identity facts
  it checks (the labels and the creation time) are immutable, so one inspect stays true for the
  whole decision. The sweep finds its candidates by listing the run label. A container that was
  created but never run (a failure between `docker create` and `docker start`) is destroyed by
  its creator, by id, through the same guard in the run scope (`SweepScope::Run`), never by a name
  or a label match.
- **Pre-stop over HTTP** reaches loopback only: the host is parsed, never matched as text, and must
  be `localhost`, `127.0.0.0/8` or `::1`; redirects are not followed. A failed or timed-out pre-stop
  continues the escalation.
- **Supervision events:** `process.spawned`, `process.stop_step` (which step, and when),
  `process.exited`. The sink that receives them owns the envelope's `seq`, `job_id` and `at`.

### Agent environment and secrets

- The core builds each child's environment from an allowlist (`PATH`, `LANG`, an isolated `HOME`
  and XDG directories, `TMPDIR`) plus the driver's overlay. Nothing else is inherited (today's code
  removes `CLAUDECODE` and the conda and venv variables explicitly; under an allowlist they never
  arrive).
- An evaluator is the exception: an evaluate job's supervisor and the evaluator processes inherit
  the caller's environment, passed as the process environment and written to no file, event or
  error. Agent jobs inherit nothing.
- Secrets are referenced by variable name in the experiment, resolved when the process is spawned,
  checked at `resolve` and again at resume, and recorded as `{name, present}`, never as a value.
- **In a container** the environment is built from nothing and passed with `-e` only; the docker
  client itself gets its own allowlist (`DOCKER_HOST`, `DOCKER_CONTEXT`, `HOME`; §Process
  supervision). The
  container runs non-root, with a read-only root, tmpfs `/tmp`, no capabilities,
  `no-new-privileges`, and pids, memory and CPU limits. Only the workspace, a per-run HOME (a
  host directory outside the workspace, so sub-agent transcripts survive), the tmpfs `/tmp` and
  the agent environment at `/opt/env` are writable; inputs are mounted read-only at their
  workspace paths. `/opt/env` is an anonymous volume with no host source, which docker fills from
  the locked image for each container, so the agent can install into its own environment while
  every run starts from the same copy and the root stays read-only.
- **The model token never enters the agent container.** The agent sits alone on a per-job
  internal network with a gateway sidecar, which holds the token (passed through stdin into a
  tmpfs file, never env or argv) and forwards to the provider. The agent gets a base URL and a
  dummy token that mean nothing off that network. The sidecar reaches the provider on the job's
  second network, a user-defined egress network. A cell may ask for `bridge`
  (`isolation.network`) when the agent needs the internet: its container then joins the egress
  network as well (two `--network` flags on one `docker run`, Docker Engine 25 or newer).
  A cell that lists hosts in `isolation.egress` reaches only those, through an egress proxy (below).
  An internal network does not shut the host out by itself. Docker's `--internal` isolation sits
  in the FORWARD chain, while traffic to an address the host owns on a bridge, its gateway, goes
  through INPUT: a host listener bound on every address was reachable from an agent on an
  internal network on a Linux daemon. Every internal network (the job network and each allow
  network) is therefore created with `-o com.docker.network.bridge.inhibit_ipv4=true` and
  `--ipv6=false`, so the bridge carries no host address to reach, and no agent has a host gateway.
  The option needs no version check of its own: the bridge driver has honoured it since Docker
  Engine 20.10 (moby/libnetwork#2317, merged 2020-02-14), older than the Engine 25 that two
  `--network` flags already require.
  The host reaches the sidecar and the proxy through `docker exec` and `docker inspect` only. The
  egress guard's row 8 binds a listener on `0.0.0.0` and on `::` and tries the bridge gateways,
  `host.docker.internal` and the host's link-local IPv6 address on the bridge, from an agent with
  an allowlist and from an agent on the job network alone; each listener must receive no byte.
- **The configuration surface.** Each path is a cell value (hashed and compared), a setting
  (dropped from `Comparable`) or a typed root (filled by derived steps, never by the file):

  | Path | Class |
  |---|---|
  | `model.id`, `model.endpoint`, `model.effort` | cell value |
  | `tools.allowed`, `tools.disallowed`, `mcp.*`, `permission_mode` | cell value |
  | `prompt.template`, `prompt.values` | cell value |
  | `isolation.image` (the derived local image ID, or the image the file or an argument sets in its place), `isolation.network`, `isolation.env_lock`, `isolation.limits.*` | cell value |
  | `isolation.egress` (a list of `host:port` strings; parsed and canonicalised as a sorted set, `[]` meaning absent; enforced by the egress proxy, see below) | cell value |
  | `budget.per_run.{wall_s, turns, max_cost_usd}` | cell value |
  | `runner.mode` (`headless` or `session`; no core default, so an absent value is headless and every existing cell keeps its digest), `runner.idle_s` (whole seconds or `none`; session mode only) | cell value |
  | `isolation.build.{dockerfile, context}` (its content enters `inputs[]`); `isolation.build.{requirements, lock}` (the lock they give enters the cell as `isolation.env_lock`); `isolation.build.prune` (part of the env image's key, so it reaches the cell through `isolation.image`) | setting |
  | `isolation.record_packages` (read from the env image, recorded in `measured[]`, never in the cell) | setting |
  | `skills.<name>`, `instructions.global.<harness>`, `instructions.workspace` (a reference; the cell holds its pin, §Configuration by reference; any other path refuses one) | cell value |
  | `request.harness`, `request.inputs`, `model.token_secret` | setting |
  | `harness`, `inputs[]`, `snapshots` (an imported run's cell only), `environments` (reserved) | typed root |

  A CLI path resolves against the caller's cwd, a path in the experiment file against that
  file's directory (I14).

- **`isolation.egress`** is parsed and canonicalised (lowercase `host:port` entries, a sorted
  set, `[]` the same as absent, so a cell without it keeps its digest). A malformed entry is `isolation.egress_invalid`, and an entry
  beside `isolation.network = bridge` is `isolation.egress_with_bridge`: a cell has the bridge or
  an allowlist, never both.
- **The egress proxy** enforces the allowlist. There is one proxy per distinct allowlist in a job,
  on its own `--internal` network `candler-<job12>-allow-<digest8>`; the proxy is nginx pinned by
  digest, with an njs filter taken from the image. The rule is per port and per SNI: a connection
  to a listed `host:port` is forwarded, any other is closed. The proxy resolves the name at connect
  time, so a listed name that moves is followed. The filter refuses loopback and link-local
  addresses and closes the session before any client byte is forwarded; the TCP connect to that
  address still happens, and that is a residual. There is no TLS interception: the proxy reads the
  SNI and forwards the stream untouched, so it cannot allow part of a host (a URL path), and a
  listed host behind a shared CDN front is reachable by fronting (§Future features).
  Each allowlisted agent reaches a listed name through `--add-host <name>:<proxy allow IP>`, one
  per listed name, sorted. The proxy carries no network alias equal to a listed name: such an alias
  would resolve to the proxy itself through Docker's embedded resolver and bypass the rule. The
  proxy's IP is read once after it starts and is run-time only: it is in the argv and the
  container record, never in a cell value or a digest, so the same allowlist keeps one digest. The
  proxy is never restarted inside a job; if it dies, the egress cells that use it fail. There is
  no readiness probe after start, and `ssl_preread` stalls a protocol where the server speaks
  first on a shared SNI port.

### Raw traces

The supervisor archives each harness output stream as a framed file. That file is the raw input of
I3, so event times are reproducible even where the harness emits none.

**`raw-frames/1`** (JSONL, on the `schemas@` line):

- **Header**, the first line: `{kind: header, schema, stream, clock, source?}`. `stream` is a stream
  name (`stdout`, `stderr`, or a collected file's name). `clock` is `{kind: monotonic, anchor{wall,
  mono_ns}}`, one wall-clock reading paired with the monotonic clock, or `{kind: unrecorded}`.
  `source` is the digest of the file the frames were cut from, as that file is stored, when they
  were cut after the fact: for an imported agent stream, the gzipped legacy file, though the
  frames hold its decompressed bytes.
- **Frames**, the following lines: `{kind: frame, t_mono_ns?, data}`, with `data` either `{kind: text,
  text}` (valid UTF-8) or `{kind: bytes, base64}`. Frame indices count the lines after the header,
  from 0.
- **Line framing.** One frame per line of the stream, its `\n` kept. A trailing line without `\n` is
  its own frame. Concatenating the frames' data reproduces the stream byte for byte. A stream read
  by a `Document` reader is framed whole instead: one frame holding the stream.
- **Writing.** The file is written plain and flushed after each frame; on close it is gzipped (header
  mtime 0) and renamed into place. A stream framed after the fact (an imported legacy stream) has
  `clock: unrecorded` and no `t_mono_ns`.
- **Times.** `Event.at`, `Session.started_at` and `Session.ended_at` are optional. Each comes from
  the harness's timestamp, else from the frame time; neither is ever interpolated.

## Harness drivers

### What the runner needs from a harness

| Phase | Needed | Varies between harnesses |
|---|---|---|
| Prepare | Model, endpoint, skill or plug-in, MCP servers, permissions, and instructions written into the home (global) and mounted read-only in the workspace | File names and formats; model ids and provider configuration |
| Confine | An in-harness guard where one exists (Claude Code's PreToolUse hook) | Some have none; the container is then the only boundary |
| Launch | Headless command line, environment overlay, working directory | Flags; budget options |
| Observe | Live events, normalised; the session ids seen | Streamed on stdout, or kept in a local database |
| Stop | An optional pre-stop action, then a signal and grace period | Execution may live in a server outside the child (OpenCode v2) |
| Classify the exit | Exit status, output tail and the parsed sessions → `ended_by` | Codes, messages, error results |
| Collect | Files, or the output of an export command | Home-dir transcripts, stdout, a SQLite store |
| Read offline | Parse a trace on disk, no process | Line streams or whole documents; format versions |
| Census | The tools the agent actually had | How to list built-in and MCP tools |

### Traits (signatures only)

Every item added for the second harness (`answer`, `fact`, `check_settings`, `gateway`,
`state_paths`, `census_from_gateway`, `session`, `session_tracker`, `classify_end`) has a default body, so a driver
implements only what its harness has.

- `HarnessDriver`
  - `id() -> HarnessId`; `supported() -> VersionReq`
  - `version_probe() -> CommandSpec`; `parse_version(output) -> Version`; the core runs the probe
    in a control container of the base image
  - `fact(DriverFact) -> Answer`: what the harness does about each of its own facts, such as the graceful stop, the census and the session
  - `prepare(cell, workspace) -> Prepared { files[], env_overlay }`, where a file is rooted in the
    workspace or in the agent's home (`FileRoot`)
  - `command(cell, workspace) -> CommandSpec { argv, env_overlay, cwd }`
  - `answer(AgentSetting) -> Answer`: one answer per setting family, value or name the driver knows,
    `Mapped` (with the harness construct it writes) or `Refused` (with the reason). The driver
    builds its command and files from the same rows. A setting the harness cannot honour is
    refused with `experiment.setting_unsupported`, naming the setting's pointer, never dropped
  - `check_settings(cell) -> Result<(), DriverError>`: the same refusal `prepare` and `command`
    give, which the core asks for each planned cell, so the cell is refused before a job starts
  - `gateway() -> Option<GatewayEnv { base_url, auth_token, reserved[] }>`: the names of the two
    variables through which the core hands the gateway to the agent. The core sets the values; a
    harness configured by file refers to the names (`prepare`), so no value passes through the
    driver. No default names exist: a driver that names none is refused at run time
  - `state_paths() -> StatePath { env, kind: Dir | File, subpath }[]`: the places the harness
    keeps state under the agent's home. The core makes each per run and sets its variable
  - `census_from_gateway() -> bool`: the harness has no init event, so the core reads the census
    from the gateway's record of the first request
  - `session(cell, workspace) -> Option<SessionSpec { command, input, close, hooks }>` and
    `session_tracker() -> Option<Box<dyn SessionTracker>>`
  - `stop() -> StopSpec { pre_stop: Option<Action>, signal, grace }`, with
    `Action = Command(CommandSpec) | Exec(CommandSpec) | Http { method, url, body }`. `Exec` runs
    inside the agent's container, with the agent's user, environment and mounts, and may hold the
    placeholder `{session_id}`, which the core fills from the live reader's observed root session
    id (an id outside `[A-Za-z0-9._-]`, or none yet, skips the action and the signal follows)
  - `live_reader() -> Option<Box<dyn TraceReader>>`; `offline_reader(stream) -> Option<Box<dyn TraceReader>>`
    for a stream the core collected (an export)
  - `classify_exit(exit {status, ended, tail}, sessions) -> EndedBy`, `ended` saying whether the
    process exited, hit its deadline or was stopped; `classify_end(exit, sessions, observed)`,
    which the core calls, defaults to `classify_exit` and lets a harness whose exit status covers
    several endings read the live reader's last word or the export
  - `collect(workspace, observed) -> CollectSpec[]`, with
    `CollectSpec = File(glob) | Command(CommandSpec, name) | Exec(CommandSpec, name) | Home(path, name)`.
    `Home` archives a file under the agent's home as the stream `name`, read on the host after the
    run. The core runs `Exec` after the agent exited, in a throwaway container over the run's mounts and state
    variables (`candler.role=control`, no network, no gateway name), and archives its stdout as
    the stream `name`
- `TraceReader`
  - `id() -> name@version`, written into the trace header; the version is bumped whenever the
    reader's output changes
  - `framing() -> Lines | Document`; the runner frames the raw stream by it
  - `detect(sample) -> Option<(FormatVersion, Confidence)>`
  - `feed(FrameIn {raw_ref, at?, frame}) -> Event[]` (one line, or the whole document); the core
    supplies the frame's place and its wall time from the raw header's clock
  - `observed() -> Observed { session_ids[], init?, end?, totals? }`: the ids, the init report
    (the tool inventory, labelled by its source: `Harness`, `Gateway` or `Collected`; never an
    empty one), the stream's last word (`Finished`, `Error{kind}` or `Aborted`) and the run
    totals (usage, cost, turns) when the harness reports them
  - `finish() -> Result<Session[], ReaderError>` (root first; children linked by `parent_session`)
- `SessionTracker`: `feed(record: Stream(frame) | Hook(line))` and
  `state() -> PendingState { turns, turn_ended, known, pending[] }`. It holds no clock; the core
  decides when to close. `known` is false until the harness's pending work has been read, and
  again after anything unreadable: unread pending work is never "nothing"
- `HarnessDriver::layout(path) -> Option<Target>`: where a reference at a configuration path lands
  in the agent's home or workspace, or `None` when the driver has no place for it (§Configuration
  by reference). The core extracts the tree; the driver only places it, and `collect()` takes its
  exclusions from the same layout

Drivers return data and never act on processes; the core runs every command and HTTP call they
describe. The reader is synchronous, so the core owns all async I/O and drivers stay usable as
`dyn` trait objects. A reader can exist without a driver. Missing capabilities are refused at
`resolve`.

**What the core owns and what a driver supplies.** The core names no harness. A driver supplies
the version probe and its parse, the gateway variable names, the state paths, the census source,
the reference layout, the session surface, the stop and collect actions and the exit classification.
The core supplies the values of the gateway and state variables, the hardening, the stop
escalation, the raw archive, the census read at the gateway, the session close rule and every
process.

**The registry.** The binary holds the drivers in one table (`crates/candler/src/drivers.rs`),
keyed by the name a driver gives. Each entry holds the driver, the directory
under `candler-core/assets/docker` that builds its base image, the streams it collects for offline reading, its
reader and the recogniser of its raw streams. `request.harness` selects the entry before any
image or resolver is built, and an unknown name is refused (`experiment.unknown_harness`), never
run as another harness. `comparable.harness.driver` is `None` for live cells. The label
`candler.cc_version` on a base image holds the harness version, whatever the harness.

**The job-start harness check.** A driver may name a command that has its harness read the files
Candler installs for a cell (`config_check(plan)`) and a reader of what it printed
(`read_config_check(output) -> Clean | Rejected { output }`). Before the first run, the core groups
the planned cells by everything that command reads (the harness, the image, the home and
workspace files, the declared inputs, the command with its cwd and overlay, the container
environment and the pins of its references), runs it once per group in a container without network, and passes the reader standard
output followed by standard error, whatever the exit status. A check that cannot run (the container
does not start, the command is missing, times out or is ended by a signal, or it prints nothing or
too much) is refused as `jobs.config_check_failed`, an environment fault; a rejection is refused as
`experiment.harness_rejected_input`, naming the files and the setting they come from. The check
container mounts the cell's declared inputs as the run does, so the verdict
(`provenance.harness_config_check`) covers every file the harness reads at start.

**The shared fixture suite.** The test-only crate `candler-test-driver`, which is not published,
holds one suite that every driver crate of the workspace runs over its recorded streams. It checks that gateway names, state paths,
actions and written files are well formed (no secret in argv, every `{env:NAME}` a written file
refers to is declared, no `pgrep -f`), that a declared capability has what it needs (a session has
a spec, a census has a source), and that an export, where there is one, decides the end.

The core feeds the child's stdout to `live_reader()` whenever the driver returns one, and the ids
that `collect` receives are that reader's `observed()`. A driver whose harness writes its events
elsewhere (OpenCode v2) returns a Lines reader over stdout that emits no events and only reports
the session ids it sees and its last word; `live_events` is then false. The export it collects
goes to `offline_reader`, and the sessions read from the export are authoritative for the trace
and the end. A run the experimenter stopped (job budget, `candler kill`) is classified by the
core, whatever `classify_end` returns (I20).

Drivers are compiled in, one crate each, selected by the experiment at runtime. A third-party
driver is a crate against `candler-harness`, contributed upstream or built in. The trait can still change while
Candler is `0.y.z`; §Future features lists the stability review.

**Model levels.** An experiment's model level maps, per harness, to a model id plus the provider and
endpoint configuration the driver writes in `prepare`. A level may be a table under `model.*`
(for example a reasoning-effort flag a gateway model requires); each cell's table reaches its
driver's command line.

### OpenCode v2 (second driver)

The driver is written against OpenCode 2.2.7 and accepts exactly that version: `opencode
--version` prints `opencode v2.2.7`, and `parse_version` refuses any other. The binary is one file,
`opencode`, installed only inside a Candler image (`candler-core/assets/docker/base-opencode`), pinned by
version and by the sha256 of the release archive of each architecture.

- **Command.** `opencode run --standalone --format json --auto -m candler/<model>[#<effort>] -- <prompt>`.
  `--standalone` keeps the session out of a shared background server (without it a run also writes
  a service file with a password). `--auto` is the only permission behaviour, so `bypassPermissions`
  is the one mode accepted. `--` keeps a prompt that starts with `-` a message. `run` has no
  turn, cost or port option.
- **Provider.** `prepare` writes `opencode.json` under `$XDG_CONFIG_HOME/opencode` in the agent's
  home. The provider `candler` (package `@ai-sdk/anthropic`) takes its base URL and key from
  `{env:CANDLER_GATEWAY_URL}/v1` and `{env:CANDLER_GATEWAY_TOKEN}`, which the core sets, so the
  token never enters a file. Each MCP server is written in the V2 shape `mcp.servers.<name>` with
  `codemode` always explicit: MCP code mode is on by default in OpenCode and bundles a server's
  tools into one `execute` tool, so the resolved cell holds `codemode = false` for a server that
  leaves it out, and `codemode` is a cell value under `mcp.*`, a leaf a factor may own (I7). Claude Code
  has no code mode and refuses `codemode = true`. A server shape the driver cannot translate is
  refused.
- **State.** `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME` are
  directories under the agent's home and `OPENCODE_DB` is the file `.xdg/data/oc.db` (SQLite in WAL
  mode); `/tmp/opencode` needs only the noexec tmpfs. OpenCode also reads skills from
  `$HOME/.claude/skills`, so the home is per run.
- **Events.** The live NDJSON has six event kinds (`step_start`, `text`, `tool_use`,
  `step_finish`, `retry`, `error`), every one carrying `sessionID`, the first on the first stdout
  line. A `tool_use` event comes only after the call completed, so tool calls come from the export,
  not the stream. The live reader emits no event: it reports the session id and the last word
  (`error` event type).
- **Export.** `opencode session export --standalone <id>` prints JSON on stdout (`info` with an
  `outcome` of `succeeded`, `interrupted` or `failed`, and `messages`), after any ending, signals
  included. The driver collects it with `CollectSpec::Exec` for the first session id the live reader reports, as the
  stream `export`, framed `Document` and read by `offline_reader`. The export is authoritative for
  the trace and the end; a child session is linked to its parent.
- **Exit codes and signals.** Exit 0 is `succeeded`. Exit 1 covers three endings (a provider or
  agent error, an interrupt through the API, a failure), told apart only by the last `error` event's
  `type` or the export's `outcome`. SIGTERM ends the run in under 100 ms with exit 143 and SIGINT
  with exit 130, killing the server child and the running tool; no escalation is needed. The
  driver classifies from the export: `provider.auth`, `provider.invalid-request` and
  `provider.transport` are gateway errors (R01 §Ends), `provider.no-route` is an agent error, and
  an interrupt or signal is `unknown`, since the core's stop or cap explains it. An exit with no
  trace is never completed. A transport failure retries for about 85 s, so the wall cap ends it.
- **Stop.** The execution runs in a `serve --stdio --port 0` child, so a signal to the client
  alone does not stop the tool. The pre-stop is an `Exec` of `python3 -I -c <script>
  {session_id}`: the script finds the server child by its whole argument vector and its parent
  (`opencode run`), reads its loopback port from `/proc/net/tcp` and its random password from its
  environment, and calls `session.interrupt` through `opencode api`. The run then exits 1 with
  `aborted`. SIGTERM follows, with a 10 s grace. A stop before the first stdout line has no session
  id, and the signal alone runs.
- **Budgets.** There is no cost cap, and `agents.<id>.steps` is not a turn cap (it ends the run
  `succeeded` with a tool-less last request), so `budgets` is false and
  `budget.per_run.{turns, max_cost_usd}` are refused. The same session id also appears in one
  tool-less title request per session, so `info.tokens` counts one more request than the stream.
- **Settings.** The driver's settings table maps what OpenCode can honour and refuses the rest:
  `permission_mode` `bypassPermissions` is `--auto` and every other mode is refused;
  `model.effort` (`low` to `max`, on a Claude opus, sonnet, fable or mythos of 4.6 or later) is a
  config-declared model variant (`xhigh` from 4.7); `tools.allowed` and `tools.disallowed` are
  `permissions` rows per tool name (`Write` and `Edit` are the one action `edit`, so they are listed together or refused; MCP names are
  `<server>_<tool>`), the deny rows last. A name with no OpenCode action is refused.
- **Census.** No event, command or export lists OpenCode's tools. The tool names in the request the
  agent sends to the model are the inventory, so the gateway sidecar records the names of each
  request, and the core takes the first request that carries tools (`census_from_gateway`,
  `census.source = gateway`). A run whose requests carry no tools records no inventory. The verdict never takes a
  gateway inventory for a harness's own.
- **Facts.** `graceful_stop`, `census` and `execution_outside_child`. Not `SessionMode`.
- **Not exercised.** Reasoning events (`--thinking`), a code-mode `execute` call in a recorded run,
  permission prompts without `--auto`, resume, and the interrupt and a mid-tool SIGTERM against a
  real model: the recorded cases come from the scripted fake model.

### Session runner

A headless run (`claude --print <prompt>`) ends at the agent's first final answer, which kills
background tasks, so behaviour between turns (a job finishing, its notification, a monitor event, a
wake-up) never happens in it. **Session mode** is an opt-in way to run a cell: the prompt goes
through stdin and stdin stays open, so a notification starts a further turn.

- **Mode.** `runner.mode` is `headless` or `session`. It has no core default, so an absent value
  runs headless and every cell keeps its digest; an explicit `headless` is a cell of its own.
  `runner.idle_s` (whole seconds or `none`) is refused unless the mode is `session`; in session mode
  a preflight step derives 60 s when the cell gives none. The rule is one function, applied to the
  experiment-wide values and to each cell, so a session cell is the same cell whether `runner.mode`
  is fixed or a factor level. A driver without `capabilities.session` is refused
  (`experiment.session_refused`). The container runs with `docker run -i`.
- **Close rule.** The core closes the input only when all three hold: the agent's latest turn has
  ended, read from stdout (Claude Code's `result` event), which the agent cannot forge; the
  driver's tracker reports that nothing pending could wake the agent (a background task, a monitor,
  a cron, a wake-up) and has read it (`known`); and `runner.idle_s` seconds have passed since the
  session became quiet. A new turn, a turn end, pending work or an unreadable state restarts the
  wait. Idle is never counted mid-turn, and `none` never closes. The rule cuts no behaviour short: it
  never closes while anything is pending, so no notification, wake-up or cron is dropped. After the close
  the core waits for the harness to exit; past the driver's stop grace it stops the harness with
  the normal escalation (`session.close_forced`). A driver that closes by an action instead of end of
  input is refused at run time. The turn cap ends the run when the session's turns exceed
  `budget.per_run.turns`, counted by the core, since a harness's own turn cap ends one turn, not the
  session; the wall and the budget end it as in a headless run.
- **Claude Code.** The command keeps the headless arguments and adds `--input-format stream-json`
  and `--settings`. The pending list comes from the Stop hook payload (`background_tasks`,
  `session_crons`), which is the only source that lists wake-ups and crons; a stream
  `background_tasks_changed` event lists background tasks only. A Stop payload is tied to its turn
  by order and by `prompt_id`, so the state is known only when every turn that needs a Stop payload
  has one. A turn that ends with no Stop payload (a turn cap error, an API error) leaves the state
  unknown, and the session runs to its cap rather than closing.
- **Hooks.** The driver installs observation hooks outside the workspace (a settings file in the
  agent's home, passed with `--settings`; `user` joins `--setting-sources` when a global
  instruction text is set). The hook command appends the payload of `InstructionsLoaded`, `Stop`
  or `SessionEnd`, with the container's clock, to a log, in a headless run as in a session, prints
  nothing and always exits 0, so it never blocks or decides (I9). The log is archived as the raw
  stream `hooks`, so the session measures can be re-derived (I3). Hooks are never trusted for the
  turn end.
- **Measured, never filtered.** The agent's own stopping is recorded as `measured[]` paths:
  `session.idle_s`, `session.turns` (turns that ended), `session.yielded_at_ms` (from the runner's
  preparation of the session to the end of the last turn), `session.pending_at_end` (a list of
  `{kind, id}`; absent when it could not be read, never an empty list), `session.end` (`closed`,
  `cap`, `budget`, `harness_exit` or `hooks_incomplete`) and `session.close_forced`; the control
  record a run relied on is `session.control`. `run.num_turns` is the sum over the session's
  results, `run.usage` the sum of their usage and `run.cost_usd` the harness's cumulative cost. A
  session that reaches the wall with an ended turn whose Stop payload was never read is
  `invalid(infrastructure)` with `session.end = hooks_incomplete`: the instrument failed, not the
  agent. An agent that never stops runs to its cap, and that is a result. An end the experimenter
  caused (budget stop, kill) is the core's and records no `session.end`.
- **Controls validate the instrument, never the model.** Control C1 (the agent starts a background
  job and must be woken by its notification: the session must wait) and control C2 (the agent
  must stop: the session must close) run the real harness in the cell's base image, through the
  production gateway sidecar, against a scripted fake model that speaks TLS and spends no tokens.
  The fake model is embedded in `candler-core` with the other build contexts and built as `candler-fakemodel:src-<digest>`.
  The check runs when a job opens, once and before any run, if any fresh cell is a session cell;
  each cell's mode is known only after planning, because `runner.mode` can be a factor level, and a
  job with no session cell never runs a control. Control runs go to a scratch store and never
  reach `runs/`. The verdict is a pure function over the control run's own manifest, and reads
  events, never clocks: the run is valid and completed, the recorded `idle_s` is the control's,
  `session.turns` is the script's (C1's second turn is the woken one, so C1 waited), nothing is
  pending at the end, and the session ended `closed` with `session.close_forced` false, which is
  the harness leaving on end of input without being forced. The controls prove the close rule at
  the control's own short `idle_s` only; the run-loop guards cover the other values and the
  timing of the close. The record is keyed by the digest of the base image's
  build sources and a control digest (the fake model's files, the control's parameters, the
  bytes of the running executable, and the commit and dirty flag compiled into the running
  program; the build holds the verdict and the close rule), so a changed script or parameter, or a
  rebuilt Candler, re-runs the controls with no manual version. Both name the build, because a
  program replaced while it runs may read the new file's bytes but keeps its own commit. It is
  written once and never rewritten (I11), and a failing verdict is not written. A failure refuses
  the whole job before any run with
  `jobs.session_controls_failed` (environment side), naming the harness version and the failed
  control. Every session run records `session.control` (the record's path and digest) in
  `measured[]`, outside the cell digest. A model's behaviour never refuses a run.
- **Tool inventory.** The census (`census.tools`, `census.init_tools`) is captured per run; when
  `census.init_tools` differs between arms of one comparability class that no declared factor owning a differing `tools.*` or `mcp.*`
  leaf explains, that comparability class is refused (I7). Claude Code reports the list at each turn's start
  (`init` is emitted again every turn), so the core takes the first init that lists tools.

## Plug-ins

### Plug-in manifest (static; on the `schemas@` line)

| Field | Meaning |
|---|---|
| `name`, `version` | Must equal what `describe` returns |
| `protocol` | Protocol major.minor it speaks |
| `command` | argv, relative to the plug-in directory |
| `environment` | `{kind: uv \| none, project, lock}`; the core builds one environment per lock digest and reuses it, and runs `command` inside it (`VIRTUAL_ENV` set, its `bin/` first on `PATH`) |

The core reads manifests without running anything. Plug-ins come from the directories of
`plugins.dirs[]`, which `evaluate` reads; each plug-in directory holds one manifest, named
`plugin.toml` or `candler-plugin.toml`, and a directory with both, with neither, or with a manifest
only in a subdirectory is refused. A suite names an evaluator as `name@range`.

**What the core knows of a domain.** Nothing (I1). An evaluator reports the packages of its own
environment through `describe`, in `environment.packages{}`. The agent's environment is declared
by the experiment: its requirements, the files it
prunes and the import packages it records (§Experiment file). The core records a domain's facts only under names the experiment gives, as
`provenance.packages.<import>.*` (§Run manifest), and no plug-in adds a domain field to the core.
Every field of the experiment file and the run manifest that these rules add is optional and
absent when unset, so `experiment/1` and `run-manifest/2` keep their tags and the cell-digest
function is unchanged.

### Suite file (on the `schemas@` line)

Each expectation: `id`, `group`, `role` (gate / quality / descriptive), `evaluator` (`name@range`),
`kind`, `params`, `depends_on[]`, `applies_to` (arms or conditions), `deadline_ms?`.

- The core decides `applies_to`: an expectation that does not apply to a run is recorded
  `not_applicable` with cause `{reason: not_applicable_to_arm}` and is not sent.
- The core decides dependency `blocked`: when a dependency is `fail` or `blocked`, the dependant is
  recorded `blocked` with cause `{expectation: id}` and is not sent.
- Dependencies graded by the same evaluator go in the same request (C6 uses C1 and C5); outcomes of
  dependencies graded elsewhere are passed in `prior[]`.
- Parameters are not templates. Evaluators read run facts from `metadata` and `inputs` (today's
  `{domain_name}` and `{servers_dir}` substitutions become declared needs).

## Evaluator protocol

JSON-RPC 2.0, one message per line on the evaluator's stdin and stdout. stderr is free text, stored
as the evaluator's log.

| Message | Direction | Kind | Content |
|---|---|---|---|
| `describe` | core → evaluator | request | none |
| ↳ result | | response | `protocol`, `name`, `version`, `instruments[] {name, version, digest, dirty}`, `environment {lock_digest, packages{}}`, `kind` (deterministic / probabilistic), `kinds[] {kind, params_schema, needs, default_deadline_ms}`, `reuse` (reserved) |
| `evaluate` | core → evaluator | request | `context` (below), `items[] {expectation_id, kind, params, deadline_ms}`, `prior[]`, `scratch` |
| `outcome` | evaluator → core | notification | one outcome record, as soon as known |
| `progress`, `log` | evaluator → core | notification | free payload, forwarded into job events |
| ↳ result | | response | `{reported: n}` |
| `cancel` | core → evaluator | notification | request id; the evaluator answers `evaluate` with error `-32800` (request cancelled) |

**`needs`** = `{trace: bool, raw: bool, manifest: bool, artifacts[] (globs relative to the run, each starting with `outputs/`),
snapshots[] (kinds), inputs[] (kinds), metadata[] (run-manifest field paths)}`; `raw` and
`manifest` read as `false` when absent. `resolve` checks every need the core can meet
without a run; an `inputs` need for `build_inputs` is refused there, by name. A need a run cannot
meet, such as a kind the run holds in neither list, is refused for that run, by name.
The core builds one context per request, from the union of the needs of the kinds the request
sends. A request holds the kinds of one evaluator and stage whose entries, with those they depend
on, have the same needs; a part the run does not store refuses only the requests that need it.

A pin is a cell value, so `needs.metadata` reaches it by path (for example
`skills.htn-creator.tag`), and an evaluator that needs the treatment record sets `needs.manifest`. The
protocol does not change.

**Run context:** `run` (key); `root` (a read-only, workspace-shaped view of the run: content-
addressed blobs materialised under their workspace paths as private copies, so `domain.py`
sits beside `problems.py`); `trace {path, abs, sha256}` (the normalised trace file) and `manifest {path, abs, sha256}`
(the run manifest), each present only when a kind of the request needs it, with `path` relative to `root`;
`raw[] {stream, path, sha256}` (`path` absolute; the stream is gzip-compressed JSON lines, `.jsonl.gz`);
`artifacts[] {path (relative to the run's outputs), abs, sha256}`; `snapshots[] {kind, path, digest}`; `inputs[] {kind, path, digest}`
(a need for kind K is served from `comparable.inputs` or from `evaluation_inputs`, with `path` a
read-only tree: its files read-only, its directories writable, as under `outputs/`; an input only
the evaluators see never enters the isolation, I8); `metadata` (the declared manifest fields). Absolute paths are valid where the
evaluator runs (host or container) and exist only in requests. `scratch` is the evaluator's; the run
store is read-only to it.

`needs.snapshots` and `context.snapshots` are always empty for runs Candler makes. They are kept so
the released helper and stored grading contexts stay valid, and they go once a helper that treats
them as optional is released.

**Digests of a request.** Both are `sha256` over RFC 8785 JSON, so any language recomputes them.

- `context_digest` covers the projection `{artifacts: [{path, sha256}], snapshots: [{kind,
  digest}], inputs: [{kind, digest}], metadata: {<field path>: value}}`: lists sorted by `path` or
  by `(kind, digest)`, every key present (lists possibly empty). Each served part adds a key, and
  only when it is served: `trace` (its sha256), `raw` (`[{stream, sha256}]` sorted by `stream`)
  and `manifest` (its sha256), so a context that serves none of them has the digest of the
  projection above. The run key, `root`, `scratch`, every absolute path and the relative paths
  of the trace and the manifest are outside it: they say where the run is, not what was graded.
  An artifact's `path` is inside it.
- `suite_entry_digest` covers `{kind, params, role, depends_on, applies_to?}` of one suite entry:
  `depends_on` sorted, `applies_to` omitted when absent. `id`, `group`, `evaluator` and
  `deadline_ms` are outside it, so renaming an expectation or moving its deadline keeps its digest.

**Lifetime.** The core starts one evaluator process per request, in its own process group, sends
`describe` then `evaluate`, and keeps stdin open until the `evaluate` result arrives; it then closes
stdin. End of input means "finish in-flight work, then exit". On cancel: send `cancel`, close stdin,
then escalate as for any child. Reusing a worker across runs later is a core setting plus `reuse`;
the protocol does not change.

**Deadlines and isolation per expectation.** Each item carries `deadline_ms` (suite value, else the
kind's default; 60 s for the HTN checkers, as today). An evaluator may run children inside its own
request: the Python helper imports the checker libraries once, then forks one child per item and
enforces that item's deadline, so a hanging or exiting agent `domain.py` costs one expectation, not
the run, and planner state never leaks between expectations. The core enforces the request deadline
(the sum of item deadlines plus a margin) by killing the evaluator's process group.

**Stdout guard.** The helper duplicates file descriptor 1 to a private protocol descriptor and
points descriptor 1 at stderr before any import, so C extensions, `os.write(1, …)` and subprocesses
cannot reach the protocol pipe. On the core side, a line that is not JSON is logged and counted and
never aborts a request; a JSON line that is not a valid protocol message is a malformed message.

**Version.** The core accepts a plug-in whose `protocol` has its own major and a minor no newer than
its own; a mismatch fails `resolve` and names the side to upgrade. `describe` must match the
manifest's name and version.

**Failures.** Every item the evaluator did not report becomes `not_measured` with cause
`{reason: instrument_error}` (or `{reason: deadline}`), never `fail`. Outcomes already received are
kept.

## Data Model

```mermaid
erDiagram
  EXPERIMENT ||--o{ CELL : "expands into"
  CELL ||--o{ RUN : "replicate x attempt"
  JOB ||--o{ RUN : executes
  JOB ||--o{ JOB_EVENT : emits
  RUN ||--o{ SESSION : produced
  SESSION ||--o{ EVENT : ordered
  SESSION ||--o{ SESSION : "spawned (subagents)"
  RUN ||--o{ ARTIFACT : "left behind"
  RUN ||--|| MANIFEST : provenance
  PLUGIN ||--o{ EVALUATOR_VERSION : provides
  SUITE ||--o{ EXPECTATION : declares
  EXPECTATION }o--|| PLUGIN : "evaluated by"
  RUN ||--o{ REQUEST : "evaluated in"
  REQUEST ||--o{ OUTCOME : streams
  EXPECTATION ||--o{ OUTCOME : graded
```

### Run store (files-first)

| Path | Holds |
|---|---|
| `runs/<run key>/` | `manifest.json`, `run.done`, `raw/` (`raw-frames/1`), `trace.jsonl` (`normalised-trace/1`), `tree.json` (`run-tree/1`: `{schema, entries[]}`, each file entry `{path, sha256, executable}` and each empty directory its own entry, sorted by path), and under container isolation the kept `workspace/` and the per-run `home/` |
| `blobs/<sha256>` | Artifact contents, once: the bytes of every file entry of each run's `tree.json`, native and session runs alike, stored by the seal before the manifest |
| `outcomes/<run key>/<evaluator@version>/<request id>.jsonl` | One request's outcomes; written as `.partial`, renamed when the result arrives; one writer, no locks |
| `jobs/<job id>/` | `job.json`, `events.jsonl`, `children/`, `lock` |
| `experiments/<digest>/lock` | One supervisor per experiment |

Every reader lists these directories; the store keeps no index. Stored paths are relative to the run root (I17).

- **Marker.** `store.json` `{schema: candler-store/1}` at the root; a directory without it is not
  opened as a store. The default root is `<project root>/.candler/store`; outside any project it is
  `$XDG_STATE_HOME/candler/store`, else `~/.local/state/candler/store`, beside the slot files, so a
  command finds the same store from any working directory.
- **Blobs** are written to a temporary file, verified against their digest, renamed, and made
  read-only (0444). A blob that exists is never rewritten.
- **Outcome files** are written as `.partial`, fsynced, and renamed when the request ends. Readers
  never see a `.partial`; a final file is never replaced.
- **Runs.** `raw/` holds finished `raw-frames/1` files (`<stream>.jsonl.gz`); the store does no
  framing itself. `run.done` is written last.

### Run manifest (`run-manifest/2`, on the `schemas@` line)

`{run, experiment, treatment[], comparable, sources[], secrets[], measured[], started_at?, ended_at?,
host?, job?, integrity, import?, evaluation_inputs[]?}`.

- **`comparable`** `{values[] {path, value?}, harness {name, version, driver?}, snapshots[],
  inputs[], environments[]}`: every resolved value by field path (isolation under
  `isolation.*`), the harness, the input digests, the
  plug-in environment lock digests and, for an imported run, the catalog digests it recorded. A value without `value` was
  `unrecorded`. Every list rises strictly by its key, so it is sorted and holds no duplicate:
  `values` by path, `snapshots` and `inputs` by kind then digest, `environments` by plug-in then
  lock digest. A reader refuses a list that does not.
  `Comparable::from_resolved` builds it from the resolved values: the roots `harness`,
  `snapshots`, `inputs` and `environments` fill the typed fields, every other path goes to
  `values`. Operational settings (config keys, explicit paths) are resolved apart and never enter
  it, and a string value that is an absolute path is refused: a file enters a cell as an `inputs[]`
  digest. The per-run caps are cell values under `budget.per_run.*`; the job caps (every other
  `budget.*` path) and `replicates` are operational settings, which `resolve` classifies by path. A
  `snapshots` is the imported old shape: an imported run's cell lists the bare sha256 its legacy
  provenance recorded, and the cell hashes it with the list, empty or not. A cell Candler makes
  carries no `snapshots` key and hashes without it. A run's MCP servers are its resolved `mcp.*`
  values.
- **A reference** is a cell value at its configuration path: its pin `{path, digest, commit?, tag?}`, never its `source` (§Configuration by reference). A live run's pin carries the commit its source resolved to whenever the reference names a tag or a commit; an imported run's carries a tag alone.
- **Inputs.** Every file of an input is a store blob under its sha256. The input's list
  `[{path, sha256}]`, sorted by `path` and relative to the input's root (a file is a list of one
  entry, named by its file name), is a blob whose bytes are its RFC 8785 form, and the input's
  digest is that blob's key, so any language recomputes it. `comparable.inputs[]` holds one
  `{kind, digest}` for each build input and each agent input, sorted by kind then digest (an
  imported run may repeat a kind). An input for the evaluators is in `evaluation_inputs[] {kind,
  digest}`, sorted by kind and digest, outside the hash, and its blobs are in the store. What the agent's container can see (the argv, the mounts,
  the workspace, `tree.json` and `comparable`) never names it. The job record may hold its
  `{kind, digest}`, never its content, and the job directory is never mounted. The mount
  points of agent inputs are not outputs, and an output that matches an input only by being empty
  is no leak.
- **Cell digest** = `sha256` of the RFC 8785 form of `comparable`, computed by one function
  (`RunManifest::cell_digest`). Changing the digest an existing manifest yields requires a new
  schema tag.
- **Outside the hash:** `treatment[] {factor, owns, level}`, `sources[] {path, source}` (where each value came from, I12: one entry for
  every path in `values` and for every typed root present, or a path under it such as
  `harness.version`; settings have no entry, since they never enter the manifest; moving a value
  from the command line to the experiment file keeps its cell; a value a preflight step derived
  carries the step and, in `from`, the location it read, such as a reference's `source`, as an
  absolute, lexically normalised path or, once remote sources exist, a URL), `evaluation_inputs[] {kind, digest}`, `secrets[] {name, present}` (I19),
  `measured[] {path, value, source}` (values observed during the run, the run's end under
  `run.ended_by` and `run.exit`), `deviations[]`, timestamps, host, job id and the attempt. This nuisance set is part of the schema, not an implementer's choice. Stored paths are
  run-relative (I17).
- **`treatment[]`** is the run's treatment (§Terms): one `{factor, owns, level}` for each declared
  factor. `factor` is the path as the file declares it. `owns` is its footprint, sorted. `level`
  maps each owned leaf to the value the run holds, as resolved, so a reference's level is its pin.
  A forced resume keeps the stored record. One function produces it, `ExperimentFile::treatment_of`,
  for the native writer, the planner and `--experiment`; every reader reads the record and none
  derives ownership or levels from field paths. **`experiment`** is the digest of the sorted cell
  digests. One function computes it.
- **Format.** `run-manifest/1` is refused with `format.schema_tag_mismatch`, whose message gives the
  way out: import the folder again, or run the experiment again. Stores are not migrated.
- **`integrity`** `{kind: valid}` or `{kind: invalid, reason}`. **`import`** records how an imported
  run was read: format label, base commit, the legacy integrity block, `sources[] {path,
  sha256}`, each stored as a blob, and `requests[] {evaluator, request}`, the outcome files it
  wrote, by which a diff finds the imported reference.

**Provenance.** The run records where its measurement came from as `measured[]` entries under
`provenance.`. A value the build or the run cannot know is left out, never recorded as `false` or
as an empty string. A verdict reads three of them (the gated paths); the rest describe the run.

| Path | Meaning | Gates a comparability class |
|---|---|---|
| `provenance.eval_infra.commit` | The commit the binary was built from, 40 hexadecimal digits | Yes: every arm records it as a non-empty string, and the arms agree |
| `provenance.eval_infra.dirty` | Whether the sources the binary is built from differed from that commit | Yes: every arm records it, and it is `false` |
| `provenance.sandbox_contract` | The container contract (`name@version`) the agent ran under | Yes: every arm records it, and the arms agree |
| `provenance.eval_infra.tag` | The release tag of the build: the nearest `v<digit>` tag in a git checkout, else `v<version>` | No |
| `provenance.eval_infra.commits_ahead` | The commits between the tag and the commit; known from a git checkout only | No |
| `provenance.packages.<import>.{distribution,version}` | The distribution and version of each import package named in `isolation.record_packages`, read from the env image | No |

A gated path an arm did not record is refused by name; it is never equal to another arm's, and
never equal to itself. A git build and a packaged build of one commit differ in `tag` and
`commits_ahead` and still pool. The packages gate nothing: the env lock is already a cell value,
and the analysis reads them. The build's identity comes from the first origin that has one:

1. a git checkout: `git rev-parse HEAD`, in full; `dirty` is whether `git status` finds a
   difference in the files the binary is built from, and stays unrecorded when `git status`
   fails;
2. a packaged crate's `.cargo_vcs_info.json`: its `git.sha1`, with `dirty` true only when the file
   holds it and false otherwise, and the tag `v<version>`. The file wins over a git checkout
   that surrounds the package;
3. the packager's `CANDLER_EVAL_INFRA_TAG`, `CANDLER_EVAL_INFRA_COMMIT` and
   `CANDLER_EVAL_INFRA_DIRTY`, inputs to the build: the build records only what it can prove,
   parsed strictly. A commit is 40 lowercase hexadecimal digits and `dirty` is `true` or
   `false`; anything else, or a name left unset, is unrecorded, and the verdict refuses it. The
   tag defaults to `v<version>`;
4. otherwise the tag `v<version>` alone, with `commit` and `dirty` unrecorded.

**Imported comparability classes.** An arm is imported if and only if its manifest holds `import`. A comparability class that
mixes imported and live arms is refused, naming `import`. A class of imported arms swaps the
gate on `measured[]` provenance for the import's own record, since the legacy folder recorded the
build in `comparable.values` and no run measured it. The class is refused unless every arm
records the digest of its import rules and the arms agree (`import.rules`; an import without
rules is refused), and every arm records `provenance.eval_infra.commit` (a non-empty string),
`provenance.eval_infra.dirty` and `provenance.sandbox_contract` in `comparable.values` with equal
values. The verdict compares these three itself, so no declared factor pools arms of two legacy
builds. A dirty legacy build does not refuse: arms that agree on commit, flag, contract and rules
pool, on the assumption that one legacy launch is one checkout. Live classes keep the gate above. An imported class has
no other exemption: the importer writes the value leaves that map one to one onto a reference
factor into that factor's `owns` (§Golden corpus, Importing the corpus), so I7 covers them.

**Session and census measures.** A session run records the `session.*` values of §Session runner
and `session.control`. A census whose source is not the harness's own init event also records
`census.source` (`gateway` or `collected`); a record without it is the harness's own, and a verdict
never compares an inventory with one of another source. The census names no server.

### Normalised trace model (`normalised-trace/1`, on the `schemas@` line)

`Session {id, source{harness, harness_version, reader, reader_version}, model, started_at?,
ended_at?, ended_by, parent_session?, raw_ref}`; `Event {seq, at?, kind, span?, raw_ref, ext}` with
kinds `context_start` (`system`, `first_message`: the run's first model request that carries tools, as the
gateway received it; the root session's first event), `user_message`, `assistant_message`, `tool_call` (`origin`, `argv?`, `wrapped_calls[]?` for a
call that bundles several MCP calls), `tool_result` (`is_error`, `denied?`, `exit?`: the shell call's `ExitStatus` as the harness reported it, absent for a non-shell, denied or uncoded result), `notification`, `usage`
(`scope: message | session_total`). `at` comes from the harness when it emits one, else from the
frame time in the raw file, else it is absent.

- **File.** JSONL: a header `{schema, reader: name@version, raw[]}`; then the sessions, root first and
  each parent before its children; then the events `{session, event}` in feed order.
- `seq` counts from 0 in each session, without gaps. `span` is the harness's id pairing a call with
  its result (Claude Code's `tool_use` id). `raw_ref` is `{stream, frame}`.
- **Session ids.** A child session's id is `<parent id>/<tool_use id>`; ids hold no `#` or white
  space, so they read as the session part of an `event:` evidence ref.
- **Usage.** A message split over several lines reports its usage once, on the first line carrying
  its message id. A `session_total` is the session's running total, so a later one supersedes an
  earlier one. For Claude Code it sums the usage of the session's result lines; it does not
  reconcile with the result's `modelUsage`, which accumulates across the whole process, and only
  the cost agrees between the two. An unknown line becomes a `notification` with the line in
  `ext`, and readers skip kinds they do not know (I18).
- **Reproducibility.** The trace is a function of the raw files and the reader at its version (I3):
  feeding the same frames, however they are chunked, gives the same file byte for byte.

### Wire schema: outcome record

| Field | Type | Notes |
|---|---|---|
| `run` | run key | |
| `expectation_id` | string | must exist in the suite |
| `role` | gate / quality / descriptive | copied from the suite entry when graded |
| `evaluator` | `name@version` | |
| `instruments[]` | `{name, version, digest, dirty}` | I6: a `gate` or `quality` record has no dirty instrument |
| `suite_entry_digest` | hash | of the expectation's `kind`, `params`, `role`, `applies_to`, `depends_on` |
| `context_digest` | hash | of the artifacts, snapshots, inputs and metadata sent |
| `request_id` | id | |
| `status` | `pass` / `fail` / `blocked` / `not_measured` / `not_applicable` | five-state algebra |
| `value?` | number / fraction `{num, den}` / count / text / named counts | a fraction carries its counts |
| `weight?` | `{num, den}`, `1 ≤ den`, `num ≤ den`; `0/0` only on a `pass` with a legacy cause | contribution to a rate; defaults: pass 1/1, fail 0/1, blocked 0/1; a `pass` has `num = den`, a `fail` `num < den`, a `blocked` `num = 0`; absent on `not_measured` and `not_applicable`, which have no effective weight |
| `probability?` | `{p, calibration_ref}`, `p` in [0, 1] | reserved; never set by deterministic evaluators, so never on a `gate` or `quality` record (I5) |
| `evidence[]` | `{ref?, note?}`, at least one | ref = `event:<session>#<seq>` or `path:<run-relative path>` |
| `cause?` | `{expectation: id}` / `{artifact: path}` / `{reason: code}` / `{legacy: code}` (deprecated) | required for `blocked`, `not_measured`, `not_applicable`; absent on `pass` and `fail` except `legacy` |

**Identity key:** `(run, expectation_id, evaluator@version, instruments digest, suite_entry_digest,
context_digest)`.

**Rates.** Per role, a rate is Σ `weight.num` / Σ `weight.den` over the `pass`, `fail` and `blocked`
outcomes, summed per expectation, never per eval. `blocked` is a failure, attributed to its cause:
the agent under-produced, and that must not vanish. `not_measured` and `not_applicable` are excluded
and always reported as counts with their causes.

**Selection rule (analysis, `show`, `diff`).** An analysis selects one evaluator version per
expectation; mixing versions is refused unless asked for. Among outcomes with the same identity key,
the latest complete request wins. Differing outcomes under one key, other than an
`instrument_error` or `deadline` replaced by a measured one, are reported as I4 violations. Roles
and weights are read from the outcomes, never from today's suite.

### The MCP configuration of a run

A run's MCP servers are the resolved `mcp.*` values in `comparable.values`, which the cell digest
hashes and `inspect` shows. Candler stores no capture of what a server offered: the tools the
harness had are the census's list, and the calls are in the trace. `tool-catalog-snapshot/1` is
the HTN consumer's own schema, not Candler's.

### Wire encodings

The rules every wire type of the `schemas@` line follows.

| Topic | Rule |
|---|---|
| Unions | Internally tagged on `kind`, with the payload named after the variant: `{"kind": "number", "number": 1.46}`, `{"kind": "count", "count": 14}`, `{"kind": "fraction", "num": 0, "den": 14}`, `{"kind": "text", "text": "…"}`, `{"kind": "counts", "counts": {"measured": 3}}`. A value fraction has `den ≥ 1`; a number is finite (no NaN or infinity); counts are 64-bit unsigned. |
| Causes | One-key objects, as in the outcome record table. Reason codes match `^[a-z][a-z0-9_]*$`; the core reserves `not_applicable_to_arm`, `instrument_error` and `deadline`. |
| Legacy marker | `{legacy: code}` marks a record whose status, weight or cause the other causes cannot state exactly, such as the zero weight `0/0` of a gate pass in the golden corpus; the code says which case (`zero_weight`, `no_replay_target`, `zero_mappings`, `unrecorded`). It is deprecated (`deprecated: true` in the schema, `#[deprecated]` in Rust), written only by the legacy importer and refused from evaluators. It is the only cause a `pass` or `fail` may carry, and a `0/0` weight, allowed only on a `pass`, requires it. It is removed at the first schema major after M2a's parity is signed off. |
| Absent vs null | An optional field is omitted when absent. `null` is never written, and both the schema and the Rust reader reject it: the generator strips the `null` type schemars gives `Option`, and record deserialisation refuses an explicit `null`. Collections are always present, possibly empty. |
| Unknown fields | Schemas are strict (`additionalProperties: false`): they define what a writer at that version emits. Readers of the records Candler writes ignore unknown fields, so that an older reader reads a newer record. Readers of the three author documents (experiment, suite, plug-in manifest) refuse an unknown field with `<surface>.unknown_field` and its pointer (§Refusals). Every reader reads objects only, never a struct written as an array. MCP tool objects, `inputSchema`, `outputSchema` and `ext` are open. |
| Run key | `{"cell": "sha256:<hex>", "replicate": n, "attempt": m}` in records, both counters from 1. Paths and `CANDLER_RUN` use `<cell hex>-r<n>-a<m>`. |
| Digests | `sha256:` + 64 lowercase hex; blob paths use the bare hex. An instrument digest may also be `git:<40 or 64 hex>`, a commit of a clean tree, valid only with `dirty: false`. Digests of JSON values (`suite_entry_digest`, `context_digest`, the cell digest) are taken over RFC 8785 canonical JSON. |
| `name@version` | Split at the last `@`; the name has no `@` or whitespace. Evaluator and instrument versions are SemVer 2.0; a step name's version is a free token `[0-9A-Za-z.+-]+`. |
| Ids, paths, times | `request_id`: UUIDv7, lowercase hyphenated. `expectation_id`: `^[A-Za-z0-9][A-Za-z0-9._-]*$`. Run-relative paths: POSIX, non-empty, no leading `/`, no empty, `.` or `..` segment, no `\`. Timestamps: RFC 3339 with an uppercase `T`, and `Z` or a `±HH:MM` offset, naming a real instant, kept as written. |
| Evidence refs | `event:<session-id>#<seq>`: the session id is non-empty, without `#` or white space; `seq` is a decimal without leading zeros (`0` allowed). `path:<relpath>` optionally followed by `#L<n>` or `#L<n>-<m>`: lines count from 1, `n ≤ m`, and the path holds no `#`. |
| Version marker | A standalone document (the `inspect` record) carries its `schema` tag. Records that travel inside versioned messages or files (the outcome record) carry none. |
| Schema files | JSON Schema 2020-12, generated by `schemars` from the structs, one self-contained file per root in `crates/candler-schemas/schema/<name>.schema.json`, `$id` `urn:candler:schemas:<name>`, no crate version inside. Cross-field rules are `if`/`then` clauses; rules JSON Schema cannot state (`num ≤ den`, the pass and fail weight rules, unique names, 64- and 32-bit integer limits) are enforced in Rust and stated in a `$comment`. Patterns end with `(?![\s\S])` in place of `$`, and spell white space as Unicode's `White_Space` set plus the byte-order mark in place of `\s`: Python's `re`, which Python `jsonschema` uses, lets `$` match before a final newline and gives `\s` a different set, so only this form reads alike under ECMA 262, Rust and Python. The regexes this document writes with `$` (reason codes, ids, field paths) are published in this form. A test refuses any published pattern that uses `$` or `.` outside a character class, or a shorthand class or assertion (`\s`, `\d`, `\w`, `\b`, `\A`, `\Z`, `\p` and their negations) anywhere but in the end anchor, and requires every pattern to end with the anchor except one inside an `if`, such as the prefix `^git:`, which only tells variants apart; the other refusals still apply to it. `///` docs become `description`s, so a doc edit on a wire type is a schema patch. |
| Drift check | `tests/schema_drift.rs` compares every root in `generated_schemas()` byte for byte with its committed file; `CANDLER_BLESS_SCHEMAS=1` rewrites them. |
| Rust shape | Wire structs are `#[non_exhaustive]`, built through validating builders and deserialised through `try_from` from a JSON object only (never an array), so a record is valid however it was made and a new optional field is a minor in Rust as in the schema. Evolving enums are `#[non_exhaustive]`; `Status` and `Role` are closed. `serde_json` has `float_roundtrip`. JSON text holding an unpaired surrogate escape is refused by the Rust reader. |
| Source files | Source says what is: comments, docs, `#[deprecated]` notes and `$comment`s carry no history, origin or meta-discourse. Reasons live in `__design__/` and `__reports__/`. |

### The `schemas@` line holds

Outcome record · raw frames · normalised trace (header, session, event records)
· workspace tree (`run-tree/1`) · child record · evaluator messages (`describe` result, `evaluate`
params, notifications, and the request side: method names, `{reported}` and `-32800`) · plug-in manifest · suite file · run manifest · job record, event envelope
and event payloads · experiment file · the records of the operations (`job-started/1`,
`kill-report/1`, `resolution-report/1`, `evaluate-report/1`). All are generated from
`candler-schemas`.

## Analysis statistics

`analyze` reports Candler's default statistics. The unit of replication is the run, and an arm is a
cell: the outcomes of one run share the agent's behaviour, so they are not independent. The
experiment file fixes which test applies before any data are seen. `docs/statistics.md` says what
each method answers, where it stops being valid and what Candler does not claim.

### Question and estimand

For each comparison and each gate or quality expectation: does B change the pass rate compared with
A? The question is two-sided, since a regression matters as much as a gain. The estimand is the
difference in pass rate within blocks, and every difference reads **B − A**. H0 is no difference in
any block; H1 is a difference. Candler sets no smallest effect of interest: every effect is reported
with its interval.

### Design facts

1. **The unit is one run.** Runs are isolated containers and their order is randomised, so
   independence is argued from the design, not from the data.
2. **Runs are not paired.** Replicate r of A and replicate r of B share nothing: the sampling is
   unseeded and every replicate gets the same task. A paired test (McNemar) therefore does not
   apply; a Future features row covers designs that do pair runs.
3. **One margin is fixed by design.** The replicates per arm are fixed. Fisher's exact test
   conditions on both margins, so it is conservative here; the exact test uses its mid-p instead
   (Lydersen, Fagerland and Laake 2009, doi:10.1002/sim.3531: Fisher's test with the mid-p
   adjustment performs about as well as an unconditional test, and the traditional test should
   practically never be used).
4. **Blocks** are the level combinations of the declared factors other than the compared one.

### Comparisons

There is one comparison per (declared factor, pair of its levels), with the remaining declared
factors as blocks. Each block's own risk difference is shown, and not tested. A comparison needs a
block with cells at both levels; `Comparison.a` and `.b` are the first cell of each level. A and B are the two levels in their recorded key order, not the declared order; `Comparison.levels` holds the two levels as the record's level maps, A first.

- **Read from the record.** A comparison's levels, its blocks and the leaves a factor owns come from `treatment[]` (`level` and `owns`), never from field paths. A level orders by value; a reference orders by tag, then commit, then digest.

- A reference is a declared factor like any other (`skills.htn-creator`, §Configuration by reference),
  and the model is another. A store that declares both gives one comparison per pair of skill versions,
  blocked by model, and one per pair of models, blocked by version. The HTN golden design, 3 models
  by 4 versions, gives 6 version comparisons over 3 blocks and 3 model comparisons over 4 blocks.
- A store that declares one factor gives one comparison in one block: today's output, with the
  mid-p p-value and the B − A sign.
- An experiment that declares no reference factor keeps its comparisons under the same battery and
  the same Holm families.

### Rates and intervals

- **Rate.** Per role, Σnum/Σden as defined in §Wire schema: outcome record, reported with its counts
  and no interval, because an interval over correlated outcomes is falsely narrow.
- **Interval.** The Wilson 95 % interval, per (arm, expectation), on k passes over n graded runs. It
  applies only where every weight is 0/1; otherwise it is omitted, with the reason `weighted`. Its
  exact coverage dips below 95 % at small n (0.9185 at n = 5, p = 0.1) and stays at or above 0.91
  for the sizes replicates give; the implementation equals a second engine's table.
- **Difference.** The Newcombe hybrid score interval for the difference of two proportions,
  consistent with Wilson, for a single block.

### The battery

| Case | Test | Effect and interval | Validity evidence | Named fallback |
|:--|:--|:--|:--|:--|
| Binary, 1 block | Fisher **mid-p**, two-sided | Risk difference, Newcombe interval | Independence, by design | none (exact) |
| Binary, 2 or more blocks | **CMH** χ² without continuity correction, 1 df | MH odds ratio (B over A) with the RBG interval; each block's risk difference | Mantel–Fleiss criterion, computed per comparison; homogeneity (Breslow–Day) is shown, never a gate | Exact conditional test: the convolution of the blocks' hypergeometrics, as a mid-p |
| Weighted (num/den) | Stratified **permutation** test of the difference in Σnum/Σden, B = 10 000, p = (b + 1)/(B + 1) | Stratified **BCa** interval | Exchangeability under H0, by design; labels permuted within blocks | none |

- **mid-p.** With f the null pmf of A's passes given the margins, p is Σ f(x) over x with f(x) <
  f(obs), plus half of Σ f(x) over x with f(x) = f(obs). "Equal" means within a relative 1e-7 of
  f(obs), the tolerance R's `fisher.test` uses.
- **CMH.** (Σ(a_k − E a_k))² / Σ Var a_k (Mantel and Haenszel 1959) with the hypergeometric mean
  and variance per block; the odds ratio is the Mantel–Haenszel pooled estimator, with the variance
  of its logarithm from Robins, Breslow and Greenland (1986), consistent in both the sparse-data
  and the large-strata limits. A block with a zero margin is dropped from every quantity.
- **Validity.** The χ² approximation is adequate when min(Σ E − Σ L, Σ U − Σ E) ≥ 5, where L_k and
  U_k bound the first cell of block k given its margins (Mantel and Fleiss 1980). When the criterion
  fails, or CMH yields no p, the exact conditional test runs instead. The homogeneity test (Breslow
  and Day 1980) is reported as information.
- **Permutation.** The statistic is Σ w_k (r_Bk − r_Ak), w_k = n_k/N, two-sided; the observed
  labelling counts as one of the B + 1 so p is never 0 (Phipson and Smyth 2010). The seed is a
  fixed constant, so a re-run gives the same p; a new seed moves every permutation p-value.
  A tie with the observed statistic counts as at least as extreme, so the test is valid but
  conservative when weights take few values (measured size about 0.025 with 5 values) and nominal
  when they do not.
- **BCa.** The bias-corrected and accelerated interval of Efron (1987), with the jackknife
  acceleration; an arm with fewer than two runs gets no interval, with the reason `too_few_runs`.
- **Second engines** run offline: scipy `hypergeom`, statsmodels `StratifiedTable`, a Python
  SplitMix64 twin of the shuffle, and scipy `permutation_test` and `bootstrap(method="BCa")`
  within 3 Monte Carlo SE. The generator asserts the agreement, so `--check` stays deterministic.
  The multi-block BCa has only the twin as a check.

### Readings

The analysis record names an interval's reading `interval_reading`; its values are below.

- "effect": the interval excludes 0 (for CMH and the exact conditional test, the odds-ratio interval
  excludes 1, and the risk-difference fields are empty).
- "inconclusive": the interval spans 0, or has no width (a flat bootstrap).
- "no difference" is never stated; a declared margin read with TOST is a Future features row.

### Multiplicity and what a run counts for

- **Holm** runs over one comparison's gate expectations, and separately over its quality
  expectations: one family per comparison and role. A descriptive entry is never rejected.
- **What a run counts for.** An invalid run is in neither k nor n; it is reported per arm with its
  reason, and an end the experimenter caused is never charged to an arm. A pair the comparability verdict
  refuses is reported as refused, with its cause and its rates.
- **Constants.** α is 0.05, recorded with the source `core_default`; there is no option.
- **I5.** Only gate and quality outcomes are tested, and no model call is made.

### The verdict over the treatment record, and the importer

I7 reads the record. The leaves that differ between two arms come from `leaves_of` over both arms'
resolved values, and each must lie in the `owns` of a declared factor whose levels differ. Two rules
are stated over `owns`: a difference in `isolation.image`, `inputs` or `environments` is explained
when an owned reference differs and a `ref:` build entry reads it, and a difference in
`census.init_tools` is explained when an owned `tools.*` or `mcp.*` leaf differs. Arms whose records
name different factors or footprints are refused (`analysis.treatment_records_disagree`).

The importer writes one factor for each leaf that varies across the imported cells, and one factor
for each reference its rules name (`[[reference]] {path, pointer}`, §Golden corpus, Importing the corpus). A reference factor also
owns the value leaves that map one to one onto it, such as `resolved_skill_version`, so an imported
store and its native rerun declare the same factors and own the same leaves. Values stay in the cell
untouched.

### Known truth

Simulated experiments go through the real `analyze`: under H0 the false-positive rate's Monte Carlo
interval contains α; the power at a 0.2 difference is reported; a Simpson H0 case shows the blocked
test holding its nominal rate where the pooled test does not. The HTN golden design is one Candler
experiment file that plans 12 cells, and its version and model pairs are analysed as above.

### Residuals

The experiment declares the domain dependencies, shared across arms, and the `ref:` sources read at each
arm's pinned commit (N3). What stays open:

- The env lock differs between arms by the declared factor. Equal lock bytes give one image.
- Job-wide settings (model endpoint, token secret, harness choice) are read from the primary level.
- The per-level `provenance.packages` reading is not guarded by a test.

### Sources

- Lydersen S, Fagerland MW, Laake P (2009). Recommended tests for association in 2×2 tables.
  Statistics in Medicine 28(7):1159–1175. doi:10.1002/sim.3531.
- Mantel N, Haenszel W (1959). Statistical aspects of the analysis of data from retrospective
  studies of disease. J Natl Cancer Inst 22(4):719–748.
- Mantel N, Fleiss JL (1980). Minimum expected cell size requirements for the Mantel-Haenszel
  one-degree-of-freedom chi-square test and a related rapid procedure. Am J Epidemiol
  112(1):129–134. doi:10.1093/oxfordjournals.aje.a112962.
- Robins J, Breslow N, Greenland S (1986). Estimators of the Mantel-Haenszel variance consistent in
  both sparse data and large-strata limiting models. Biometrics 42(2):311–323.
- Breslow NE, Day NE (1980). Statistical Methods in Cancer Research, vol. I, The Analysis of
  Case-Control Studies. IARC Scientific Publications 32.
- Phipson B, Smyth GK (2010). Permutation P-values should never be zero: calculating exact P-values
  when permutations are randomly drawn. Stat Appl Genet Mol Biol 9(1): article 39.
  doi:10.2202/1544-6115.1585.
- Efron B (1987). Better bootstrap confidence intervals. J Am Stat Assoc 82(397):171–185.
  doi:10.1080/01621459.1987.10478410.
- Agresti A, Categorical Data Analysis (Wiley): exact conditional inference for 2×2×K tables.

## Key Flows

### Live: run, then evaluate

```mermaid
sequenceDiagram
  participant S as Surface
  participant A as API
  participant J as Job supervisor
  participant D as Harness driver
  participant P as Process supervisor
  S->>A: resolve(experiment + overrides)
  A->>D: version_probe, capabilities
  A-->>S: resolved experiment, sources, preflight
  S->>A: run(resolved, budget)
  A->>J: start detached job (experiment lock)
  J-->>S: job id
  loop each cell x replicate (resumable)
    J->>D: prepare, command, stop, live_reader
    J->>P: take slot, spawn(CommandSpec) in isolation, record child
    P-->>J: framed stdout -> reader -> events, session ids
    P-->>J: exit status
    J->>P: stray sweep
    J->>D: classify_exit(status, tail, sessions) -> ended_by
    J->>D: collect(workspace, observed)
    J->>J: collect, census, ingest, run.done
  end
  S->>A: evaluate(suite, the job's runs)
```

### Evaluation of one run by one evaluator

```mermaid
sequenceDiagram
  participant E as Evaluation engine
  participant P as Process supervisor
  participant V as Evaluator (helper)
  participant C as Forked child per item
  E->>E: applies_to, dependency blocked, build context
  E->>P: take slot, spawn(manifest command), request deadline
  E->>V: describe
  V-->>E: protocol, versions, instruments
  E->>V: evaluate(context, items, prior, scratch)
  loop each item
    V->>C: fork after imports, item deadline
    C-->>V: result or timeout
    V-->>E: outcome
  end
  V-->>E: result {reported: n}
  E->>V: close stdin
  V-->>P: exit
  E->>E: unreported -> not_measured(instrument_error); rename .partial
```

Post-hoc, legacy and regrade flows: `ingest → evaluate → analyze` on disk. A regrade writes new
request files under the new evaluator version; `diff` compares versions.

## Contracts & Invariants

### Other interfaces (signatures only)

- `Isolation`, one container per run: `plan(cell, workspace) -> ContainerPlan`;
  `run_request(plan, command, marker, run key, outputs) -> IsolatedRequest` (the spawn request,
  with the run's stop hook attached, and the handle that reports the end facts);
  `collect_and_destroy(plan, workspace, exit, run key) -> ContainerOutcome` (the final inspect,
  then the destroy through the guard). A long-lived handle (`create`, `exec`, `inject`, a
  whole-container `census`, `destroy`) is listed in §Future features, beside this one.
- `LegacyImporter.import(results_folder) -> runs[]`

### Invariants

| # | Invariant |
|---|---|
| I1 | The core never names a domain. |
| I2 | A status is never projected onto a number. Rates always carry their counts. |
| I3 | The normalised trace is a pure function of `(framed raw, reader@version)`; the raw is kept. |
| I4 | A deterministic evaluator is a pure function of `(context, params, evaluator@version, instruments)`. A regrade of unchanged inputs reproduces `(status, value, weight, cause)` exactly; evidence text is not compared. |
| I5 | Only deterministic evaluators may hold the `gate` or `quality` role. |
| I6 | **Instrument pinning.** A checker shared by the configuration under test and the evaluator is a library with its own version. The evaluator depends on a pinned version and reports it in `describe` with a content digest and a dirty flag; every outcome records them. Dirty instruments cannot grade `gate` or `quality` expectations. One experiment grades all its arms with one instrument version unless it says otherwise. |
| I7 | Arms differ only in their treatment: every differing leaf is owned by a declared factor whose levels differ. The diff of comparability fields against the record proves it. |
| I8 | Ground truth never exists inside the isolation boundary, and no surface exposes it while its run is live. The refusal `isolation.ground_truth_exposed` enforces it at `resolve`, and scans every referenced tree and file; the guards are `guard_ground_truth_refusal::refuses_*` and `i8_canary_never_reaches_the_agent`. |
| I9 | Observation never alters behaviour. |
| I10 | An invalid run is never a failure. Invalid runs are reported per arm, with a reason. |
| I11 | Outcomes, events and run attempts are append-only. A sealed record (a run with `run.done`, a committed outcome file, a written event) is never replaced or deleted; what never sealed, such as a `.partial` or an unfinished import, is not a record. |
| I12 | Every resolved argument records its source. Nothing is defaulted silently. |
| I13 | A `run` without a budget is refused on the MCP surface. |
| I14 | One front door, one environment. Plug-in environments are provisioned by the core from their manifests. Relative paths given as arguments resolve against the caller's working directory; relative paths written in a config file resolve against that file's directory. |
| I15 | The core supervises every process it starts, and reaps it and its descendants. Drivers never act on processes. An evaluator may run children only inside its own request; they die with it. |
| I16 | Nothing of Candler runs when no job runs. |
| I17 | Every path-typed field of a stored record is relative: to the run root, or, for what an import read, to the imported cell or folder. Content a harness wrote is kept as written (I3), so a raw stream or a trace event's `ext` may hold absolute paths. |
| I18 | Event and message consumers skip kinds they do not know. |
| I19 | Secret values are never written to the store, a job directory, an event or a log. |
| I20 | An end caused by the experimenter (job budget, kill, lost supervisor) is never charged to an arm. |
| I21 | Analysis reads roles and weights from outcomes, never from the current suite. |
| I22 | The core never signals a process group or pid it did not spawn and re-verify. |

### Error model

| Failure | Surfaces as |
|---|---|
| Reader cannot parse, or the format version is unknown | Run `invalid` (`reader_error` / `format_unknown`); raw kept |
| Harness version outside the supported range, a missing capability, an unmet `need`, a missing secret | `resolve` fails; no run starts |
| Plug-in protocol major differs, or `describe` disagrees with the manifest | `resolve` fails, naming the side to fix |
| Artifact the agent never produced | The evaluator emits `blocked` with cause `{artifact}`, or `fail` when the expectation is about that artifact's existence |
| Artifact missing because collection failed | Run `invalid` (`collection_error`) |
| Evaluator crash, item or request deadline, malformed message, outcome for an item it was not sent | Unreported items `not_measured` (`instrument_error` / `deadline`); stderr kept |
| Gateway or provider error (a transport failure, or an error result carrying a provider status) | Run `invalid(gateway)`; retried once as a new attempt |
| Per-run cap reached | Valid run; `ended_by = cap` |
| Job budget, kill, supervisor lost | Run `invalid` (`budget_stop` / `killed` / `interrupted`) |
| Resume finds a re-checked value changed | Refused unless forced; a forced deviation is recorded per run |
| Arms differ outside declared factors | The comparability class is invalid; comparisons are refused |
| Dirty instrument asked to grade a gate or quality expectation | `resolve` fails |
| An input that would put ground truth inside the isolation boundary | `resolve` refuses with `isolation.ground_truth_exposed` (side `experiment`); no run starts |
| A reference at a path the driver has no layout for | `resolve` refuses with `config.reference_not_laid_out`; no run starts |
| A reference whose `source` is a URL | `config.reference_source_not_local` |
| A `ref:` build entry at a path where the cell holds no reference | `config.reference_absent` |
| `[treatment]`, `request.treatment` or `treatment:<path>` in a file | Refused by name, with the reference form that replaces it |
| A run manifest tagged `run-manifest/1` | `format.schema_tag_mismatch`; the message gives the way out |
| Arms whose treatment records name different factors or footprints | The comparison is refused with `analysis.treatment_records_disagree` |

The record and the reference form lift two codes: `analysis.factor_broader_than_variation` and
`jobs.treatment_unset` are no longer raised, and the registry keeps their rows, marked lifted. The
names above are proposals, and the code leaves align them to `docs/contract/codes.toml`.

### Refusals

A refusal is an input the caller can fix: a field in a document they wrote, a flag, a setting, a
missing prerequisite. Each has three parts, so that a coding agent can match on it without parsing
prose.

- **Code.** A stable dotted name, `<surface>.<reason>` (for example `manifest.unknown_field`,
  `suite.params_invalid`, `experiment.setting_as_factor`). Numeric codes are unreadable to an agent,
  and a code kept only in a message cannot be matched.
- **Side.** Whose input is at fault: `plugin`, `suite`, `experiment`, `config`, `environment` or
  `candler`. `candler` is never the side of an author's error; it marks a defect in Candler.
- **Path.** An RFC 6901 JSON pointer into the parsed document, or a file. A pointer reads the same
  for TOML and for JSON documents. A parse error gets its pointer through `serde_path_to_error`.

The record is `refusal/1`, `{schema, code, side, path?, file?, message, causes[]}`, on the
`schemas@` line, and the trait `candler_schemas::refusal::Refusal` (`code`, `side`, `path`) is
implemented by each error enum an author can reach. The three documents an author writes
(experiment, suite, plug-in manifest) refuse unknown fields, naming the field; the records Candler
writes stay lenient (§Wire encodings).

The registry is `docs/contract/codes.toml`, hand-written and append-only: a released code is never
renamed or removed, which makes stability checkable. It is the oracle of the tests that read the
codes, so no test takes its expectation from the code it checks. Every other error that reaches the
CLI carries the fallback code `candler.internal`, side `candler`, and is listed in the registry's
`[internal]` allowlist; `OpError::failed` keeps its bound, and `OpError::refused_by` takes a
`Refusal`. Exit codes stay 0, 1 and 2.

### Contract pages

The pages of `docs/contract/` tell a coding agent what each surface expects: its fields, their
classes and the refusals it can raise. A field's class comes from the committed schema files, the
files plug-in authors validate against: a property in `required` is `required`; one with a default
or optional is `optional`. Only `candler` (written by Candler, never set by an author) and `free`
(stored, never read) are declared, as the annotation keyword `x-candler-class`. A class table kept
outside the types would drift from them.

The pages are generated by the drift test `contract_pages`, which mirrors `schema_drift` and is
regenerated with `CANDLER_BLESS_CONTRACT=1`. It reads the committed schema files, never the Rust
types. The code-side catalogue is `candler_core::refusal::catalog()`; the helper's codes are the
`[helper]` section of `codes.toml`, read by the helper's tests and by the generator. The page of
the driver traits (`driver-traits.md`) is written by hand by the session-runner milestone and
folded into the generator by whichever milestone merges to `main` second; until then the generator
lists it in the index and leaves its file alone.

## Golden corpus (M2a exit gate)

**Reference, done 2026-10-28.** The 240 runs of 2026-08-06 (12 cells: Haiku 4.5, Sonnet 4.6, Sonnet
5 × skill v0.2.3–0.2.6, 20 runs each, rikyu domain), regraded by `htn-creator-eval@0.4.2`
(mcp-python-ingestion `28be2c15`, clean tree) against the HTN's own committed tool catalog for the rikyu domain. Frozen in
`agenticai4hpc26-artifact` on branch `regrade/htn-creator-eval-0.4.2`, commit `7efa1b7`, tag
`candler-m2a-golden`; the published `main` is untouched. `expectations.jsonl` holds one row per
`(run, expectation)`: 10,320 rows.

**Legacy import mapping.** `score` / `max_score` → `weight` (omitted when it equals the default,
dropped on `not_measured`); `blocked_by` → `cause {artifact}`; an integer value → `count`, a float
→ `number`, text → `text`; per-row `role` kept; evaluator `htn-creator-eval@0.4.2`, instrument
`htn_creator_scripts` `0.4.2` with digest `git:28be2c15…` and `dirty: false`. What the clean model
cannot state takes the legacy marker: a `not_measured` row has no cause column, so its cause is
`{legacy: <code>}` with the `reason=` of its `TIER_D_REPLAY` marker (`no_replay_target`, 181 runs ×
4), `zero_mappings` (the mapping declares no entries, 3 runs), or `unrecorded`; a `pass` weighing
`0/0` (209 gate rows) carries `{legacy: zero_weight}`. `expectations.jsonl` carries `status`,
`value`, `score`, `max_score` and `role` only: `blocked_by` and the evidence are in each run's
`eval-N-grading.json`, so the importer reads those (half of those blobs are AppleDouble `._*`
files, which it skips). In this corpus no row has a text value (every
D-E1 and D-E2 row is `blocked` or `not_measured`) and no row is `not_applicable`; fixtures for those
cases are synthetic. Integrity `incomplete`
(`missing_genuine_output`, the agent never produced the file; 56 runs) is a **valid** run;
`contaminated` is `invalid(input_leak)`. Invalid runs are never sent to `evaluate`.

**Parity test (scope: Tiers A–C).** Candler plus the HTN plug-in `htn-creator-eval@0.5.2`, with
its checker pinned at `28be2c15` and run one forked child per expectation with a 60 s deadline,
regrades the corpus, and `diff htn-creator-eval@0.4.2 htn-creator-eval@0.5.2` reproduces `(status,
value, weight, cause)` on the 8,880 rows of the 37 Tier A–C expectations: exactly on clean rows, and
on the one legacy-marked kind through an equivalence file. The 1,440 Tier D rows (D-E1…D-E6 × 240)
are **uncompared**: `diff` lists them with their counts, and their parity is work on the HTN side
after M2a. The plug-in emits clean records only, so a `pass` weighing `0/0` (`{legacy:
zero_weight}`, 209 gate rows) is live `not_applicable` with cause `{reason: empty_population}`, an
evaluator reason code (outcome reasons are free strings; the core's own are `not_applicable_to_arm`,
`instrument_error` and `deadline`). The equivalence file names each of those 209 rows by run key and
expectation; a listed row is excused only when it shows exactly that change, excused rows are counted
apart from unchanged ones, and the file's digest is recorded in the diff. The reference's known
defects are reproduced too: C-M2's bijection check false-fires on 88 of 89 failing runs. Statuses
over all rows: pass 8,291, blocked 802, not_measured 742, fail 485; over Tiers A–C: pass 7,999,
blocked 466, fail 415. Rates are compared per cell for quality and for the A–C gates. Fixes come
after parity, as evaluator version bumps, visible through `diff`.

**Mismatch triage, in order:** the instrument digest differs from the pin (re-pin, rerun) → an
input the legacy importer reconstructed (importer defect) → anything left is a core defect.

**Importing the corpus (M1).**

- **Extraction.** The corpus is read from a `git archive` of the tag, with the empty directories the
  archive drops recreated; nothing is written in the artifact repository.
- **Manifest fields.**

| Field | From | Rule |
|---|---|---|
| `comparable.values` | `experiment.json` `plan.*`, `provenance.*`, and the top-level key the import rules name for the version a reference resolved to (`resolved_skill_version` here) | Each JSON leaf becomes a dotted field path with source `imported{experiment.json}`; a `null` leaf has no value and is `unrecorded`. `plan.out_dir` goes to `import`. |
| `comparable.harness` | the harness name the import rules give, and the version at their JSON pointer into the stream's first line (`claude_code_version` here) | Must agree across a cell, else the import is refused |
| `comparable.values` at a reference's path | `experiment.json`, at the JSON pointer the import rules name in `[[reference]] {path, pointer}` | A string written `<name>@<tag>`, else the import is refused; the value at `path` holds the tag and no commit or digest, which the legacy folder does not record |
| `comparable.snapshots[]` | `PROVENANCE.json`, at the JSON pointers the import rules name | The imported old shape, and only an import writes it: one entry per snapshot rule, with the rule's kind and the bare sha256 the legacy provenance recorded at its pointer |
| `comparable.inputs[]` | each run's `timing.json` `copied_inputs[] {role, sha256}` | `role` is the kind; the lists must agree across a cell, else the import is refused |
| `comparable.environments[]` | — | Empty: the legacy folder records no plug-in environment |
| `measured` | each run's `eval_metadata.json` `provenance.*`, where the cell-level value is `null` | Source `imported{<run-relative path>}`; the copies within one run must agree, else the import is refused |
| `treatment` | — | One record for each leaf whose values differ across the imported cells, and for each reference; a reference owns the value leaves that map one to one onto it |
| `experiment` | — | The digest of the sorted cell digests |
| `run` | — | `(cell digest, N, 1)`, N from the run folder |
| `started_at`, `ended_at` | `progress.jsonl` `run_start` + `elapsed_seconds`, `run_complete.completed_at` | |
| `integrity` | `PROVENANCE.json` `runs[].original_integrity.verdict` | `clean` and `incomplete` → `valid`; `contaminated` → `invalid{input_leak}`; any other value is refused; cross-checked with the cell's `contamination_catalog.jsonl` |
| `import` | — | The format label, base commit, legacy integrity block, and every source file read with its sha256, each kept as a blob |

- **Evaluator identity** comes from `PROVENANCE.json` `pinned` (`describe`, `commit`, `dirty`). The
  instrument name, the marker patterns, the format label, the harness name, the pointers to the
  harness version, the references and the snapshots, and the key of the version a reference resolved to
  come from import rules the caller supplies, so the core names no domain (I1).
- **Outcome identity.** One request per run per evaluator. `request_id` is a UUIDv7 whose 48-bit
  time is the regrade's finish time in milliseconds (`PROVENANCE.json` `regraded_at.finished`) and
  whose 74 random bits are the first 74 bits of `sha256(<run key path form> 0x00 <evaluator
  name@version>)` (12 bits of `rand_a`, then 62 of `rand_b`), so a re-import yields the same id. `suite_entry_digest` is computed over a synthesised suite entry and
  `context_digest` over the context projection, with the functions live runs use. Imported digests
  never equal live ones, so M2a joins imported and live outcomes on `(run, expectation_id,
  evaluator@version)`.
- **Edges.** An invalid run gets no outcomes; its grading files stay as blobs. A reader failure lands
  the run without a trace and is listed in the import report. A run without `outputs/` is refused.
- **Re-import (I11).** A byte-identical re-import is a no-op. Every finished run is compared with the
  folder, manifest and workspace tree, before the first write, and one that differs is refused, so a
  refused import writes nothing. A run that began importing but has no `run.done` is moved aside,
  its moved-aside copy is deleted, and it is imported again: it never sealed, so I11 does not hold it.

**Known gaps:** the corpus is `with_skill` only, so parity exercises `not_applicable` only through
the 209 `empty_population` rows, and never a contaminated run. The sandbox planner version is `null` in `experiment.json`, which is written when
the experiment is planned; the value each run actually used is in its `eval_metadata.json`, written
by the original artifact commit `36290ab`, and is imported under `measured`. At cell level it stays
`unrecorded`.

## Alternatives Considered

| Decision | Options | Chosen | Tradeoff accepted |
|---|---|---|---|
| Language | Python + uv / **Rust** | Rust | First Rust project; the first plug-in stays Python, so the protocol is the main path |
| Wire schema source | Hand-written JSON Schema / **serde structs, schema generated** | structs | Schema shape follows Rust types; CI checks the generated files match |
| Protocol framing | MessagePack / gRPC / **JSON-RPC 2.0 lines on stdio** | JSON-RPC | Text parsing, negligible against small messages; every language speaks it |
| Evaluator isolation | Process per expectation / **process per request, forked child per expectation** / long-lived worker | fork | One interpreter start per run per evaluator; fork safety must hold on macOS; long-lived workers stay a future feature |
| Paths | Inline payloads / **file paths into a workspace-shaped view** | paths | Evaluators need filesystem access; links cost nothing |
| Outcome storage | One shared JSONL / **one file per request** | per request | More files; no locks, no races, partial requests visible |
| I6 | Independent re-implementation / **one pinned checker library** | pinning | The agent may hold the same checker as its grader; whether it used it is measured separately (instructed coverage) |
| `blocked` in rates | Excluded / **counted as a failure** | counted | An arm that produces less cannot look better |
| Harness support | External protocol / **compiled-in drivers behind public traits** | compiled in | A new driver needs a rebuild or an upstream PR |
| Jobs | Daemon / blocking CLI / **detached supervisor per job, kernel-released locks** | per job | `ps` reconstructs state from job directories; orphan reaping on macOS waits for the next command |
| Figures | In core / **tables out** | tables | Users bring their own plotting |

## Risks & Mitigations

| Risk | Mitigation |
|---|---|
| The trace model drops signal (side-chains, denials, hook payloads, bundled MCP calls) | `ext`, `raw_ref`, `wrapped_calls`; a fixture corpus per harness format version |
| The driver trait ends up shaped like Claude Code | OpenCode v2 runs on the same traits; the core names no harness and a shared fixture suite runs every driver |
| Detached descendants or orphans survive (Claude Code starts its shells in new sessions) | Marker sweep after every group kill; child records; Linux child subreaper; reaping from records by `ps`, `kill` and `run`; a test kills a supervisor mid-run and checks no marked process survives. A Linux parent-death signal is not in place: the execution milestone decides between an isolated `unsafe` module and the subreaper plus marker sweep alone |
| `fork` after imports is unsafe on macOS when threads or system frameworks are loaded | The helper refuses to fork when more than one thread exists and falls back to one process per item; tested on macOS in M2a |
| Parity mismatches are instrument drift | Instrument digests and dirty flags; the pinned reference; the triage order |
| The legacy importer reconstructs inputs wrongly | Importer fixtures; triage step 2 |
| Harness churn (formats, flags, auto-updates) | Supported ranges; unknown formats `invalid`; resume refuses a changed harness version |
| OpenCode behaviour outside the recorded runs | The driver accepts one validated version, declares what it cannot do and refuses the settings it cannot honour; the unexercised cases are listed in §OpenCode v2 |
| First Rust project | Grit conventions and their reviewer; small crates; schemas and protocol first |
| The lean CLI regrows flags | Every new option must say why it cannot be derived or live in the experiment file |
| An agent driving the MCP surface spends without bound or reads ground truth | Mandatory budgets (I13); read/mutate split; I8 at the surface |
| An agent reaches a host outside its allowlist (egress bypass) | One `--internal` network and one proxy per allowlist; per-port and SNI rule; name resolved at connect time; loopback and link-local closed before any client byte; no alias equal to a listed name; the attack rows of the egress guard are the evidence. Residuals (domain fronting, the connect to a refused address) are in §Future features |

## Future features

What is not built, and what would make us build it. An item is built when its trigger is met by
evidence, not by a date, and no milestone builds one on spec: a milestone needs an item's trigger
first. Candler stays at `0.y.z` through a long dogfooding period, so no item here waits on a freeze.
Decided and scheduled work is not listed: M6a settles the execution order and the blocking factor
(recorded in §Analysis statistics); M7 builds the MCP tool
shapes and the agent skills; M8 builds the second plug-in and adds its gaps to this list. The
container backend is decided (M2b): Docker through its CLI, one `docker run` per run; `Isolation`
turns a plan into a spawn request, then collects and destroys.

### Execution and isolation

| Item | What it is | Why it might be needed | Trigger |
|:--|:--|:--|:--|
| Plug-in sidecar services | A service the plug-in starts beside the agent container, such as a server stub the agent talks to; its second consumer is an MCP server that reaches a real system with a secret (HTN's rikyu servers), run on the runner side as the model gateway holds its key, never in the agent container | An eval's hidden state cannot sit in the workspace or the plug-in's own process | An eval whose hidden state can't live outside the agent container |
| Pre-destroy collection from the agent container | A hook that copies named files or process facts out of the container before `destroy` | The in-workspace process record may miss what ran in the container | M8's in-workspace process record proves insufficient |
| Whole-container census and the long-lived handle | `create`, `exec`, `inject` and a whole-container `census` on one container handle | A process the agent starts outside the workspace tree, visible only from inside the container | M8's gap report names a stray that the in-workspace record missed |
| macOS host backend | An `Isolation` that runs the agent on the host, as its own comparability class | Behaviour that differs between BSD and GNU tools | An eval comparing BSD and GNU behaviour |
| Environment kinds | A declared kind for the agent environment, with the Python venv as the first kind | Agents whose environment is not a Python venv | A second agent environment that isn't Python |
| Outcome injection | The core acts inside a running container at a time the agent does not see | A hidden event the eval must deliver mid-run | An eval that must act inside the container at a hidden time |
| `isolation.image` content identity | A comparable identity for the image a cell ran in; with it, collection of orphaned env images | Two runs on rebuilt images cannot be told apart or compared | Eliott's decision on comparable identity |
| Native Windows port | The binary on Windows without WSL2, from the committed platform inventory | A user who cannot run WSL2 | A named user or lab that needs it |
| macOS orphan watchdog | A macOS-side reaper for orphans that outlive the core | Orphans on a Mac that Linux's subreaper would have caught | An orphan that survives a marker sweep on macOS |
| SIGCHLD-driven reaping (A3) | Reap children on signal instead of by polling | Less polling, faster exit facts | A measured reap delay or a missed exit |
| Long-lived workers | A worker that serves many runs | Start-up cost per run | A measured start-up cost that dominates a run |
| Signals error versus census | One ruling for `runner/exec/mod.rs:777`, which reads a signals error as "gateway did not fail" while the census reads it as "not collected" | The two readings can disagree on the same fact | The next change to either reader |
| URL-path allowlist | An allowlist that admits part of a host, through TLS interception at the proxy | The proxy reads only the SNI, so it cannot tell two paths of one host apart | An eval that must allow part of a host |
| Domain fronting | Closing the residual that a listed host behind a shared CDN front is reachable under another name | The SNI rule trusts the name the client presents | A listed host behind a shared CDN front |
| Transformed copy of ground truth | Detection of ground truth that was encoded or reformatted before it reached the boundary | Digests of the original miss a transformed copy | A leak that digests missed |
| Ground truth through a symlink; one context walk | Refusal of ground truth reached through a symlink, and one context walk shared by the refusal (D9) and the build | The refusal and the build walk the context separately | The triggers in `__reports__/m5b-egress-proxy/leaves/ground_truth_refusal_v0.md` |
| Fixed `--ip` for the egress proxy | A proxy address set by Candler instead of read after start | The proxy cannot restart inside a job, because its IP is read once | A proxy that must restart inside a job |
| Proxy readiness probe; server-first protocols | A probe after the proxy starts, and a way to pass a protocol where the server speaks first on a shared SNI port, which `ssl_preread` stalls | A first connect can race the proxy's start, and a server-first service stalls | An eval whose listed service speaks first, or whose first connect races the proxy's start |
| Proxy denial record | A job-level record of the connections the egress proxy refuses, written the way the model gateway logs: a stream `log_format` (`escape=json`, `key=value`, the agent-written SNI last and quoted) on a refusal-only `access_log`, with `egress.js` closing a refusal with `s.done(403)` instead of a bare `s.done()`; read at teardown by `GatewayLogs::read_since` on the proxy container with a parser beside `census_of`; one raw JSONL per proxy, keyed by allowlist digest; `inspect` shows one job-level line, zero included. Best-effort: a failed read never invalidates a run, and the record stays out of `measured[]`, the cell digest and `classify_end` (I5, I7). About 6 files, with no `codes.toml`, schema or wire change | Only a listed name misused reaches the proxy (a wrong or missing SNI on a listed port, or a name resolving to loopback or link-local); an unlisted name fails DNS in the agent, an unlisted port is reset, a literal IP has no route, so no record ever means "no attempt". One proxy serves every cell of an allowlist concurrently and the agent IP is not stored, so the record is per job, not per run. Untested: the `$status` njs sets, the nginx text of a wrong-SNI close (it may need `error_log`), Docker Desktop vs Linux. Study: 2026-11-17, deferred by Eliott | An eval that must count or explain denied hosts |
| Gateway image tag as a content key | `SIDECAR_TAG` (`candler-gateway:latest`) replaced by a content key, with the product building the image | The tag is not a content key and the product never builds it | A product path that builds or pulls the gateway image |
| Parallel container e2e (D4) | Run the container end-to-end tests in parallel | Shorter CI | A per-test analysis of sweep scope shows no overlap |
| `env` across cells | A factor over the experiment's `env` table, so one job varies an environment variable | Today `env` has one source, the `[env]` table, and `resolve` refuses it as a factor | An experiment that needs two values of one variable in one job: a user running two jobs only to change a variable, or a request for a factor over `env` |

### Experiments and analysis

| Item | What it is | Why it might be needed | Trigger |
|:--|:--|:--|:--|
| `without_skill` parity fixture | A parity fixture with the skill removed | Checks the skill-comparison path against golden | An eval that compares with and without a skill |
| `deadline` counts per arm | `analyze` reports `deadline` ends per arm beside `instrument_error` | A deadline that falls unevenly on arms looks like a treatment effect | A comparison where the arms' deadline counts differ |
| Event kinds beyond the first set | New kinds in the event log | A harness fact the first set cannot carry | A driver or surface that needs one |
| Slot count and store root defaults | Better defaults for both | The first values were chosen before real use | Dogfooding shows a default that users override |
| `snapshots[]` and `inputs[]` | Needs the registry refuses today (unimplemented) | An eval that declares them | The first eval that declares one |
| Two counts, a regrade gap and double grading | `show` without `--rates` and `inspect` count every current record; `--pending` does not regrade a run after its suite entry's params change; two concurrent evaluations can grade one run twice | One count per fact, and a regrade that follows params | A user-visible mismatch in a report, or a double-graded run seen in a store |
| One sealing step for importers (B4) | An importer whose trace reader fails seals the run invalid, as raw ingest does | One integrity rule for every import | Eliott's ruling; no external user depends on today's behaviour |
| One `Comparable` diff (B10) | One diff for the comparability verdict | Fewer copies | A change to the shape of recorded deviations |
| fsync budget and streaming import (B6, B8) | A bounded fsync cost and an import that streams | Crash guards cost time, and a large import peaks in memory | A measured cost or memory peak that hurts |
| `as_bytes`, refusal codes, shared outcome vectors (C5, C9, C10–C12) | Small consistency work | Fewer drifting copies | The next change that touches one of them |
| Paired designs | McNemar for designs that pair runs | Runs are unpaired today (§Analysis statistics) | A design that pairs replicates |
| Declared margin | A margin declared in the experiment, read with TOST | "No difference" is never stated today | An experimenter who needs equivalence |
| Remaining digest copies | Jobs and isolation still hand-roll digests (`controls.rs`, `runtime/session.rs`, `runtime/launch.rs`, `image.rs`); with `Digest::of_bytes` in use, `import::digest_of` and its re-export go too | One digest constructor | The next change to one of them |
| Dead public API | `supervise::platform::parse_proc_stat` has no user outside its module | Less surface | The next change to the module |
| Declared-versus-census check | The run compares the cell's declared MCP servers and tools with the census the harness reports at start, and flags a run whose box lacks one | A box can differ from its files and only a census read shows it | A run on the tip, or a model-free test, whose census differs from the cell's declared servers or tools after `1e6dc91a` (an earlier defect predates that fix and is not counted). A start-command check before each job's first run is built; this row is the run-time comparison, which also catches a server that starts but does not answer MCP |
| Bind-mount probe on the store root | A resolve step that mounts the store root into a throwaway container and refuses with the Docker error named | A store on a path the Docker host cannot share fails every run late | A second bind-mount failure of a run or control. Naming the Docker cause in `jobs.session_controls_failed` waits with it |
| Docker lock and `candler gc` | A lock the call holds around image builds, and a verb that lists, with a dry run, then removes a store's own images, containers and networks | Concurrent builds of one tag, and env images that pile up per store | Two concurrent resolves or runs that fail or build twice on one tag. (Deciding the `isolation.image` content identity row unblocks `gc` but is a decision, not evidence.) |
| Reported model and errata | Record the model the endpoint reports as a `provenance.*` value, only as the stream or gateway gives it; an errata file of commit ranges known to give invalid runs, with a `check` | A run's validity depends on a Candler commit and the alias hides which model answered | (a) a captured live stream or gateway log of a real run that carries a model field; (b) a second defect after `1e6dc91a` that invalidates stored runs and that the recorded commit does not already let `compare` refuse |
| Check a plug-in and a suite without a job | Expose `check_suite` and `describe` as one operation | Fewer wasted job starts for plug-in authors | A plug-in author (or the HTN lane) loses a job start to a fault `check_suite` would have reported, shown in a report |
| Glossary page | One page of the terms the contract pages use, each entry quoting its owner's doc comment | A consumer reads cell, arm, stratum or block in the wrong sense, or the MCP server needs an undefined term | A recorded misreading by a consumer agent, or the MCP planning names the term. "Stratum" means a block; the comparability sense is "comparability class" |
| Token sums in reports | `analyze` and `inspect <job>` sum tokens beside cost | `run.usage` is the harness's own shape, so sums differ by harness | A second harness whose usage shape the first sum cannot read, or a report that needs tokens |
| Merge of the dependency-code twins | Retire `suite.dependency_*` or `evaluation.dependency_*` into one | One fault at two stages | An MCP client matches on one and not the other |

### Tests, CI and the harness trait

| Item | What it is | Why it might be needed | Trigger |
|:--|:--|:--|:--|
| Shared test-support crate (D5) | One crate for test helpers used by several crates | The helpers are copied across crates | A third crate that needs the same helper |
| One Python environment per test run, timing tests (D6, D7) | One shared environment, and the flaky timing tests root-caused | Time and flakiness | A flaky run in CI |
| Clippy rules instead of source scanners, one `scripts/check.py`, test roles (D9–D11) | Policy changes for the suite | One place for the checks | The next change to the suite's layout |
| Rest of the harness trait work (C4) | The parts of C4 that C1 did not need | A third harness | A third harness |

### Stability

| Item | What it is | Why it might be needed | Trigger |
|:--|:--|:--|:--|
| Stability review toward 1.0 | A review of the wire schemas, harness traits and evaluator protocol for what is stable | A `1.0.0` that stands behind its contracts | Enough dogfooding to know what is stable |

## Implementation

The milestones, their order, exit gates and scope are in the meta-roadmap
[`__roadmap__/candler-v1/`](../__roadmap__/candler-v1/README.md). Each milestone is planned in
detail by its own session, as its own campaign under `__roadmap__/`.

HTN lane: HTN Phase 4.5 reads its own catalog snapshot; Phase 7 writes its Tier C logic as library
functions; after M2a the checker library becomes the plug-in and `eval.json` becomes a suite file
(no templates); Phase 8 waits for M5. The reasoning is in
`/Users/hacker/Documents/src/External/PCfVW/mcp-python-ingestion/__reports__/candler_core/02-findings_lane_overlap_v0.md`.
