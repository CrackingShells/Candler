# Leaf report: probe_candler (v0)

Leaf: `__roadmap__/colgrep_md_sections/probe_candler.md`. Date 2026-12-03. Candler is `main`
df2fbd27, reported by the binary as `candler 0.20.0` (harness `claude-code` 2.1.311, reader
`claude-code-stream-json@0.4.0`, helper `candler-evaluator@0.2.0`). Every path below that starts
`<study-dir>/probe/` is the throwaway kit; the store is
`<study-dir>/probe-store/`.

## Schema impact

Read this first. Each row is a change to the architecture report (v1) that the coordinator must write
into v2 before `assemble/`. Rows 1 to 4 change a schema or a mechanism; rows 5 to 8 are corrections of fact.

| # | Architecture says | Candler does | Change for the kit and the battery |
|---|---|---|---|
| 1 | A2 / D11: Read's path, offset and limit are only in `raw` (`tool_use` frame); only Bash has `argv` | **Every** tool's input is in `trace.jsonl` at `event.ext.input` (`read_trace`: `rec.event.ext["input"]`). Bash also `kind.argv[0]` (one string) | `trace_calls` takes call inputs from the trace (`ext.input.file_path/offset/limit`, `ext.input.command`). `raw` is needed only for output text. Pair a call and its result by `span` |
| 2 | A7: `needs.metadata` on `prompt.values.question` | Exact manifest value paths only: `"prompt.values"`, delivered as `context.metadata["prompt.values"] == {"question": "<id>"}`. The leaf path is refused `evaluation.metadata_missing` | `reads` declares `needs.metadata = ["prompt.values"]` and reads `["prompt.values"]["question"]`. S1's "reaches `reads` through `needs.metadata` on `prompt.values.question`" becomes that. Keep the question id in `prompt.values.question` (as a factor) |
| 3 | A6 / S4: `inputs[]` paths and "evaluators receive them" | Evaluator inputs arrive as directories `<scratch>/workspace/inputs/<kind>/` (absolute `path`), one per `kind`, files keep their names, `at` ignored. A single file is still a directory | One `kind` per evaluator file group (`manifest`, `lines`, `questions`) or one directory `kind = "study"` holding all three; the plug-in opens `Path(ref["path"]) / "manifest.json"`. `lines.sqlite` is opened read-only in that scratch directory (copied per request: measure its size) |
| 4 | A6: uv plug-in, `kit/colgrep_study/` project with both manifests pointing at it | `project` must be a **subdirectory** of the plug-in dir (not `.`); `lock` a file relative to the plug-in dir; the command runs in the **project** directory; the lock must be made in that directory | Each of the two plug-in directories holds an `env/` (its own `pyproject.toml` + `uv.lock` depending on the shared study package by path), which is the tested route (the probe used exactly this shape with the helper as the path dependency). A symlink from `env/` to a shared project was not tested; both set `PYTHONPATH` to find their entry module. A single shared `kit/colgrep_study/` cannot be named by two manifests as `project` unless it is the subdirectory of each (`project = "../colgrep_study"` has a `..` segment and is refused by the same rule, so use two thin `env/` projects) |
| 5 | S5 / Analysis flow: `analyze --table runs` JSON | JSON is the default record, key `runs` (rows have `run, cell, integrity, comparable, measured`); `--table runs` is CSV only; there is no `--format json` | `battery/export.py` reads `candler analyze --evaluator <name@ver>` (JSON) `["runs"]` |
| 6 | S5 `arm` column | The treatment is in neither `analyze` `runs[]` nor `inspect` | Source of `arm`: `manifest.json` `comparable.treatment.tag` (store path `<store>/runs/<run>/manifest.json`), or `analyze` `comparisons[].levels` with `a`/`b`, or `isolation.image`. Recommended: `manifest.json`, because it is explicit; a plug-in can also copy it into a note through `needs.manifest` |
| 7 | A5/D10: the store root is hidden from evaluators | Only `CANDLER_STORE_ROOT` is stripped; `CANDLER_STORE` is visible. The key variable is visible exactly when the evaluate shell exports it (confirmed with and without) | Keep A5 and A8 as designed; correct the reason in D10. The kit must not rely on the store being hidden |
| 8 | `inspect` JSON paths | `outcomes[]` lists every request's records, grouped by expectation, newest request first; `weight` present only when given; values `{"kind":"counts","counts":{…}}`, `{"kind":"fraction","num","den"}`; measures are flat dotted keys under `measured` | Export takes the first record per (`evaluator`, `expectation`). `inspect` costs 0.02 to 0.03 s, so 720 calls are not a budget item |

Unchanged: S2 notes as evidence (any number of entries, `ref` of the form `event:<session>#<seq>`; use
`rec.session.root`), S3 outcome names, the `roles.labels` always-pass rule, and the 2-level treatment
factor (`request.treatment` table levels; P1 closed). P5, P8 closed; P4 closed (fast, fields present);
the per-arm file layout that results from D21 is a kit decision: **only files in the tagged
`docker/` context vary by arm; the Dockerfile cannot.**

## Success Gates

| Gate | Result | Evidence |
|---|---|---|
| Treatment factor resolves and plans 2 cells | met | `candler ls experiment.toml` -> `"cells":2`; TOML in §Treatment factor; D20 |
| One sealed Claude Code run per study model, tool loop done or recorded unable | met (5 of 5) | §Models; each run has Bash, Read and an answer file; real names beside aliases |
| Bash and Read `tool_result` -> `raw` frame text; call inputs; usage fields | met | §Trace and raw, §Usage |
| `inspect` JSON: value, weight, evidence, request, `measured.*`; paths; time; several requests | met | §inspect output shape (0.02 s per call) |
| uv plug-in admitted and runs; `inputs[]` file; question id through `needs.metadata`; key variable seen | met, with corrections | §uv environment, §Evaluator inputs and metadata (the id through `prompt.values`), §Evaluator environment |

## Reused

- Candler's own binary, the diet `__reports__/diet/audit/` experiment/plug-in/suite shapes, the M2b
  smoke experiment for the gateway settings, `python/candler-evaluator` (`read_trace`, the kind
  protocol), `assets/docker/env/Dockerfile` for the `BASE` argument, the `using-rivault` scripts for
  the model map and health. No helper code was written for the report; the probe plug-in was a
  throwaway of 55 lines and is deleted.

## Footprint

- Wall: build 1 min 10 s; the probe runs 3 to 8 s each; about 15 `evaluate`/`analyze` calls of 0.5 to 1.5 s.
- RiVault: 10 sealed runs of 4 to 5 turns (about 12 k input and 0.4 k output tokens each by the
  harness's count), at most 2 in flight. Spend estimate: well under the $6 estimate.
- **Still exists:**
  - the probe kit `<study-dir>/probe/` (`experiment.toml`,
    `experiment_models.toml`, `experiment_eval.toml`, the `treatment/` repo with tags `arm-a` and
    `arm-b`, `inputs/`): kept until study close, since `experiment_kit` may reuse it;
  - `probe-store/` and `probe-state/` (below), and the study target dir.
  - `scratch/probe_candler/` (build log, evaluate and inspect JSON, the plug-in backups) was deleted: nothing in
    this report cites those files, and the throwaway plug-in is gone with its backups.
- **Spend:** about $0.6 by Claude Code's own cost figures (sum over the 10 runs; approximate, and RiVault
  tokens are near-free), against the $6 estimate and $12 cap.
- Disk now: study target dir 607 MB (kept for later leaves); `probe-store` 15 MB and `probe-state`
  7.4 MB (uv environment; kept until the coordinator has read this report). The two images this leaf
  built (`candler-ext:947b86d0…`, `candler-ext:6a081be2…`, 725 MB each, shared layers) are removed. No
  container of this leaf remains. The base and env images pre-existed or belong to other leaves and are
  untouched.
- **Lock slip.** The first `candler resolve` built the extension images before I took the docker-build
  lock, and my first lock attempt failed because another leaf held it, after which a chained `rmdir`
  removed that leaf's lock directory. I re-created the directory within seconds; it was gone again when I
  next looked (its owner released it). A leaf building images in that window could have started a build
  alongside the holder's. No `docker build` of mine ran during that gap beyond the cached run start.
- Not probed: Read of a long file (truncation of `content`), Read without `offset`/`limit`, a
  missing `.claude/skills/<name>` (G5), cache behaviour of replicates (G4, `probe_cache`),
  instrument identity rules of the helper (`INSTRUMENTS`).

## Verifier

Left to the coordinator, from this leaf, this report and the diff.

## Build

| Item | Value |
|---|---|
| Package | `candler` (`crates/candler`), toolchain 1.99.0 from `rust-toolchain.toml` |
| Command | `CARGO_TARGET_DIR=<worktrees>/Candler/colgrep-study-target RUSTC_WRAPPER=sccache cargo build --release -j 4 -p candler` |
| Binary | `<worktrees>/Candler/colgrep-study-target/release/candler` |
| Time, size | 1 min 10 s with a warm sccache; target dir 607 MB |
| Run environment | `CANDLER_STORE=<probe-store>`, `XDG_STATE_HOME=<state dir OUTSIDE the store>` (see D28), the key variable `RIVAULT_LLM_INFERENCE` exported (name only; never printed) |

## Treatment factor

**P1 is answered: `request.treatment` is a factor, with table levels.** The level syntax is an
inline table whose keys are the four treatment fields (`TREATMENT_FIELDS` in
`crates/candler-core/src/runner/plan.rs:435`: `name`, `tag`, `commit`, `source`). `candler resolve`
and `candler ls <file>` both accept it; `ls` reports `"cells": 2`.

```toml
# probe/experiment.toml (the TOML that works; trimmed of the long prompt)
schema = "experiment/1"
replicates = 1
secrets = ["RIVAULT_LLM_INFERENCE"]

[fixed]
permission_mode = "bypassPermissions"
"model.endpoint" = "https://<llm-endpoint>"      # no /v1
"model.token_secret" = "RIVAULT_LLM_INFERENCE"
"isolation.build.dockerfile" = "treatment/docker/Dockerfile"        # host path, relative to THIS file
"isolation.build.context" = "treatment:docker"                      # `docker/` of the pinned tag
"prompt.template" = "First run `cat /opt/probe/marker.txt` with the Bash tool. Then use the Read tool on /opt/probe/lines.txt with offset 3 and limit 2. ..."

[[factors]]
path = "model.id"
levels = ["RiVault/Reasoning-Small"]

[[factors]]
path = "request.treatment"
levels = [
  { name = "probe-skill", tag = "arm-a", source = "treatment" },
  { name = "probe-skill", tag = "arm-b", source = "treatment" },
]

[budget.per_run]
wall_s = 600
turns = 20
[budget]
max_parallel = 2
[harness]
name = "claude-code"
```

The treatment repo is `probe/treatment/` (own `git init`, branch `main`, two tags `arm-a`, `arm-b`
that differ in `docker/marker.txt`), with `.claude/skills/probe-skill/SKILL.md` (G5) and
`docker/Dockerfile`:

```dockerfile
ARG BASE
FROM ${BASE}
COPY marker.txt lines.txt /opt/probe/
```

Observed facts:

- **Two images from one Dockerfile.** The two cells got different `isolation.image` ids
  (`sha256:d4f397f1…` for `arm-a`, `sha256:e94e139f…` for `arm-b`); the agent in `arm-b` read `ARM-B`
  and the one in `arm-a` read `ARM-A`. So the build context is taken from the pinned tag and the
  treatment is a real factor.
- **Only the context varies by tag.** `isolation.build.dockerfile` resolves to a host path
  (`<experiment dir>/treatment/docker/Dockerfile`) and is read from the working tree, not from the
  tag. The Dockerfile is therefore the same for both arms; anything that must differ by arm
  (colgrep binary, its index) must be a file in the `docker/` context at each tag.
- **`candler resolve` prints one cell** (the first: `arm-a`), and it builds the image as a side
  effect (`isolation.image` is an image id). The two-cell plan is visible in `candler ls <file>`
  (`cells`) and in the job.
- **A table level may carry only treatment fields.** Adding `"prompt.values.arm" = "base"` to a
  level is refused: `experiment.setting_as_factor`, path `/factors/1/path`, "the setting
  request.treatment.prompt.values.arm cannot be a factor; write it in [fixed]".
- **The base image is named by the `BASE` build argument**, as in `assets/docker/env/Dockerfile`; the
  extension layer is built `FROM` the env image.
- Docker: the first `resolve` built the two small extension layers (about 50 MB over cached
  base/env images) before I took the docker-build lock (one lock slip, see §Footprint).

## Models

`python3 ~/.claude/skills/using-rivault/scripts/rv_models.py` on 2026-12-03 maps the study's five
models as below. All five completed the tool loop (Bash `cat`, Read with `offset 3`/`limit 2`,
the answer file written) with `ended_by = completed`, exit 0, integrity `valid`. **No model is
dropped (P8 closed).** Runs on the `arm-a` image, 2 at a time (`max_parallel = 2`).

Mapping read on 2026-12-03 14:40 JST (`rv_models.py` makes no chat request); raw alias lines:

```
RiVault/Agentic-Medium                     deepseek-ai/DeepSeek-V4-Flash              chat                    1M  none   none,low,max
RiVault/Instruction-Medium                 nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B chat                    1M  none   -
RiVault/Instruction-Small                  google/gemma-4-26B-A4B-it                  chat                  256k  -      -
RiVault/Reasoning-Large                    XiaomiMiMo/MiMo-V2.6-Pro-RL                chat                    1M  -      low,high,max
RiVault/Reasoning-Medium                   deepseek-ai/DeepSeek-V4-Flash              chat                    1M  high   none,low,max
RiVault/Reasoning-Small                    Qwen/Qwen3.8-27B                           chat                  256k  -      none,low,xhigh
```

"5 of 5" counts models, not alias rows: DeepSeek-V4-Flash sits behind two aliases, so the six rows
below are five models.

| Alias used | Real model (live backing) | Wall ms | Turns | Calls | Answer file | Cost shown (Claude Code's own figure, not a bill) |
|---|---|---|---|---|---|---|
| `RiVault/Reasoning-Small` | Qwen/Qwen3.8-27B | 3039 | 4 | Bash 2, Read 1 | `ARM-A line three` | 0.0578 |
| `RiVault/Instruction-Small` | google/gemma-4-26B-A4B-it | 5321 | 4 | Bash 2, Read 1 | `ARM-A line three` | 0.0543 |
| `RiVault/Agentic-Medium` | deepseek-ai/DeepSeek-V4-Flash | 2762 | 4 | Bash 2, Read 1 | `ARM-A line three` | 0.0615 |
| `RiVault/Reasoning-Medium` | deepseek-ai/DeepSeek-V4-Flash (same backing) | 2763 | 4 | Bash 2, Read 1 | `ARM-A line three` | 0.0623 |
| `RiVault/Instruction-Medium` | nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B | 4238 | 4 | Bash 2, Read 1 | `ARM-A line three` | 0.1451 |
| `RiVault/Reasoning-Large` | XiaomiMiMo/MiMo-V2.6-Pro-RL | 7740 | 5 | Bash 2, Read 1, Write 1 | `ARM-A line three` | 0.0673 |

- The study's DeepSeek model has two aliases; both work. `rv_models.py` reports the proxy default
  effort `none` for `Agentic-Medium` and `high` for `Reasoning-Medium`; the probe sent no effort.
  The study must pick one alias and record it. (`RiVault/Agentic-Small` is Qwen3.6-35B-A3B, not the
  study's Qwen.)
- The `rv_models.py` output warns that three backings changed since 2026-10-28 (Instruction-Medium,
  Instruction-Small, Reasoning-Large). The mapping is a live value: the kit leaf should re-read it.
- The model id the harness records is the alias (`session.model = "RiVault/Reasoning-Small"`); the
  real name is not in the store. Reports map alias to real name from `rv_models.py`.
- The whole 5-run job took under 20 s wall; one run takes 3 to 8 s. The 2-cell factor job took 4 s.
- Replicate caching (G4) was not probed here; that is `probe_cache`.

## Trace and raw

Run store layout (`<store>/runs/<cell>-r<replicate>-a<attempt>/`): `manifest.json`, `trace.jsonl`,
`raw/{stdout,stderr,hooks,resolved,gateway_census}.jsonl.gz`, `workspace/outputs/answer.txt`,
`home/`, `tree.json`, `run.done`. **The raw stream is `raw/stdout.jsonl.gz`, not
`agent_stream.jsonl.gz`.**

**Where a call's inputs are (A2 is stale: every tool, not only Bash).** In `trace.jsonl` each
`tool_call` event carries the tool's input under `event.ext.input`:

```json
{"kind":"event","session":"04848f5e-…","event":{"seq":26,"at":"…",
 "kind":{"kind":"tool_call","name":"Read","origin":{"kind":"builtin"},"wrapped_calls":[]},
 "span":"chatcmpl-tool-bf20da7a6e34c13e","raw_ref":{"stream":"stdout","frame":24},
 "ext":{"input":{"file_path":"/opt/probe/lines.txt","limit":2,"offset":3},"message_id":"msg_e885…"}}}
{"kind":{"kind":"tool_call","name":"Bash","origin":{"kind":"builtin"},"argv":["cat /opt/probe/marker.txt"],"wrapped_calls":[]},
 "ext":{"input":{"command":"cat /opt/probe/marker.txt","description":"Read marker text file"}}}
{"kind":{"kind":"tool_call","name":"Write",…},"ext":{"input":{"content":"ARM-A line three\n","file_path":"/work/outputs/answer.txt"}}}
```

- Bash command: `event.kind.argv[0]` (the whole command line as one string, not split) and
  `event.ext.input.command`. Read: `event.ext.input.{file_path,offset,limit}` (`offset`/`limit` are
  absent when the model gave none; not probed with a whole-file Read). Write: `ext.input.{file_path,content}`.
- Through the helper: `candler_evaluator.read_trace(context.trace)` yields pydantic models; a tool
  call is `rec.event.kind.root` (`.kind == "tool_call"`, `.name`, `.argv`, a `MISSING`
  sentinel when absent), `rec.event.ext` is a plain dict (or `MISSING`), `rec.session` is a
  `RootModel` (use `rec.session.root`), `rec.event.seq` the sequence. Verified inside a plug-in on
  the uv environment: all four calls were read this way (see §Evaluator environment).
- The identical shape held for all five models (10 Read calls checked over the 10 runs, every one has
  `file_path`, `limit`, `offset`).
- The `tool_use` frame in raw holds the same input (`message.content[0].input`).

**Where a call's output text is (P5 closed: it resolves).** `tool_result.raw_ref = {stream, frame}`
points into `raw/<stream>.jsonl.gz`. **`frame` indexes the data frames: skip the header line, so
frame `n` is line `n+1` of the file** (line 0 is `{"kind":"header","schema":"raw-frames/1",…}`).
A frame is `{"kind":"frame","t_mono_ns":…,"data":{"kind":"text","text":"<one stream-json line>"}}`.
The text parses to the harness message:

```
Bash   tool_result raw_ref {stdout, 23}  ->  message.content[0] =
  {"tool_use_id":"chatcmpl-tool-934b…","type":"tool_result","content":"ARM-B","is_error":false}
  tool_use_result = {"stdout":"ARM-B","stderr":"","interrupted":false,"isImage":false,"noOutputExpected":false}
Read   tool_result raw_ref {stdout, 25}  ->  message.content[0].content = "3\tline three\n4\tline four"
  tool_use_result = {"type":"text","file":{"filePath":"/opt/probe/lines.txt",
      "content":"line three\nline four","numLines":2,"startLine":3,"totalLines":7}}
```

- Read's `content` is **numbered**: `<line number>\t<text>` per line (cat -n style, tab). An aligner
  must strip the prefix, or use `tool_use_result.file.content` (unnumbered) with `startLine`,
  `numLines`, `totalLines`. `totalLines` (7: the file has 6 lines plus the final newline, so Claude
  Code counts 7) is the whole file's size, which gives Read's coverage directly.
- Bash output is `content` (string; the model-visible text) and `tool_use_result.{stdout,stderr}`.
  A command with no output gives `"(Bash completed with no output)"`.
- The tool_result trace event holds only `is_error`, and `exit` for Bash; a Read result has no
  `exit`. The pairing key is `span` (= the `tool_use_id`), shared by the `tool_call` and its
  `tool_result` event.
- Raw frames of a run: 44 data frames for a 4-turn run. `trace.jsonl` 38 KB. No output truncation
  of long tool output was probed (the probe file is 6 lines).

## Usage

Per-message `usage` events are zero in these runs (`scope: "message"`, all fields 0). The totals are
the single `scope: "session_total"` event, last in the trace, and `measured.run.usage` in
`inspect`/`analyze`:

```json
{"kind":"usage","scope":"session_total","input_tokens":1153,"output_tokens":393,
 "cache_read_tokens":32768,"cache_creation_tokens":0,"cost_usd":0.0190256}
measured.run.usage = {"input_tokens":1153,"output_tokens":393,"cache_read_input_tokens":32768,
  "cache_creation_input_tokens":0,"cache_creation":{"ephemeral_1h_input_tokens":0,"ephemeral_5m_input_tokens":0},
  "iterations":[],"service_tier":"standard","speed":"standard","server_tool_use":{…}, …}
measured.run.{cost_usd, duration_ms, num_turns, ended_by, exit, tool_calls}
measured.run.tool_calls = {"Bash":2,"Read":1}      # Candler's own per-tool count
```

- The `ext` of the `session_total` event adds `duration_ms`, `duration_api_ms`, `ttft_ms`,
  `modelUsage`, `num_turns`, `stop_reason`, `permission_denials`.
- `cache_read_input_tokens` is large (13 k to 44 k) in every run and `cache_creation_input_tokens` is 0:
  those are the provider's prefix-cache fields as the gateway reports them, and `cost_usd` is Claude
  Code's own estimate (`costBasis: "unknown"`), so neither is a bill. Cost is not a study outcome.
- `measured.run.tool_calls` is a free per-tool count of all calls (Bash, Read, Write, …), but it does
  not tell a `cat` from a `grep`, nor what was read. It is a cross-check for the plug-in's count.

## uv environment

**A probe plug-in with `environment.kind = "uv"` is admitted and runs** (`describe` and `evaluate`
both answered; helper 0.2.0 on CPython 3.13, which uv picked although `requires-python = ">=3.12"`).
The layout and manifest that work:

```
plugins/probe_eval/
  plugin.toml
  probe_eval.py            # the module: NAME, VERSION, KINDS, KIND_SPECS
  env/pyproject.toml       # the uv project (a SUBDIRECTORY, see below)
  env/uv.lock              # made with `uv lock` run INSIDE env/
```

```toml
# plugin.toml
schema = "plugin-manifest/1"
name = "probe-eval"
version = "0.1.0"
command = ["env", "PYTHONPATH=..", "python", "-m", "candler_evaluator", "probe_eval"]
[protocol]
major = 1
minor = 0
[environment]
kind = "uv"
project = "env"            # a directory, relative to the plug-in dir
lock = "env/uv.lock"       # a file, relative to the plug-in dir
```

```toml
# env/pyproject.toml
[project]
name = "probe-eval-env"
version = "0.0.0"
requires-python = ">=3.12"
dependencies = ["candler-evaluator"]
[tool.uv]
package = false
[tool.uv.sources]
candler-evaluator = { path = "/abs/path/to/python/candler-evaluator" }
```

Traps hit, each with Candler's own words:

1. **`project` is a directory, and it cannot be `"."`.** `project = "pyproject.toml"` gives
   `resolve.preflight_failed`: "cannot read …/pyproject.toml/pyproject.toml for the environment
   digest: Not a directory". `project = "."` gives `plugin.manifest_invalid`, path `/environment`:
   "relative path contains a `.` or `..` segment". So the project is a subdirectory.
2. **The command's working directory is the project directory** (`<plugin dir>/env`), not the plug-in
   directory the docs state. `crates/candler-core/src/evaluation/engine/mod.rs:548`:
   `(plugin.dir.join(project.as_str()), env)`. `python -m candler_evaluator probe_eval` then fails
   with `ModuleNotFoundError: No module named 'probe_eval'`; `PYTHONPATH=..` fixes it. (Alternatively
   put the module inside `env/`.)
3. **A path dependency in `uv.lock` is stored relative to the project directory**, so `uv lock` must
   run in `env/`, at its final place. A lock made one directory higher gave "Distribution not
   found at: file:///…" at `uv sync --frozen`. The lock is replayed with `uv sync --frozen`
   (`resolve.preflight_failed`, side `environment` when it fails). The environment is built once per
   digest into `$XDG_STATE_HOME/candler/environments/<digest>/.venv` and reused.
4. The helper must be a dependency (path or git) of the project; `candler-evaluator`'s own
   `[dependency-groups]` dev entries show up in the lock, harmless.
5. `INSTRUMENTS` was not declared (the probe reports no instruments); the instrument-install rules
   in `evaluator-helper.md` were not probed.

Timing: the first `evaluate` that builds the environment is a few seconds; every later `evaluate` of
one run with one kind took 0.5 to 1.4 s wall including the process start.

## Evaluator inputs and metadata

Experiment side (the additions to the probe experiment):

```toml
[[factors]]
path = "prompt.values.question"
levels = ["probe-q-03"]
[[inputs]]
kind = "evalfile"
path = "inputs/evalfile"                    # a directory
at = "evalfile"
audience = "evaluators"
[[inputs]]
kind = "evalone"
path = "inputs/evalfile/probe_input.txt"    # a single file
at = "evalone.txt"
audience = "evaluators"
```

Plug-in side: `KIND_SPECS = {"probe": {"needs": {"trace": True, "raw": True, "manifest": True,
"inputs": ["evalfile", "evalone"], "metadata": ["prompt.values"], "artifacts": ["outputs/**"]}}}`.

What the plug-in received for run `21401df8…` (pasted from the stored evidence note):

```json
"inputs": [
 {"digest":"sha256:c4450f16…","kind":"evalfile",
  "path":"…/probe-state/candler/environments/work-<id>/<id>/workspace/inputs/evalfile"},
 {"digest":"sha256:c4450f16…","kind":"evalone",
  "path":"…/probe-state/candler/environments/work-<id>/<id>/workspace/inputs/evalone"}],
"input_sizes": {"evalfile":{"is_dir":true,"files":["probe_input.txt"],"is_file":false},
                "evalone":{"is_dir":true,"files":["probe_input.txt"],"is_file":false}},
"metadata": {"prompt.values": {"question": "probe-q-03"}},
"raw_streams": ["gateway_census","hooks","resolved","stderr","stdout"]
```

Answers:

- **Inputs are delivered as directories.** `context.inputs[i]` is `{kind, digest, path}`; `path` is an
  absolute directory `…/workspace/inputs/<kind>/`, **also for a single-file input**. The file keeps
  its source file name (`probe_input.txt`); the `at` value is not used for evaluators. The
  plug-in reads `Path(ref["path"]) / "<file name>"`. Both inputs shared one digest because they hold
  the same bytes. `context.root / ref["path"]` works too, because the path is absolute. The directory
  is scratch: it is removed after the request.
- **`needs.metadata` takes an exact path of the manifest's `comparable.values`.**
  `"prompt.values.question"` is refused: `evaluation.metadata_missing`, "metadata path
  `prompt.values.question` is not a value of the run manifest". The manifest stores the whole table
  as one value, so the path is `"prompt.values"` and the plug-in receives
  `context.metadata["prompt.values"] == {"question": "probe-q-03"}`. A run that lacks the path
  (every run of an experiment without `prompt.values`) fails its request with the same code,
  while other runs of the same call are graded.
- **The treatment is not reachable through `needs.metadata`** (`"treatment"` is a typed root, not a
  value: the request fails). It is reachable through `needs.manifest`:
  `json.loads(context.manifest.abs.read_text())["comparable"]["treatment"]` gave
  `{"commit":"cfd5cd65…","name":"probe-skill","tag":"arm-a"}`.
- `prior` was `[]` for a kind with no dependency (a list of outcome mappings otherwise; the
  `prior[].evidence[]` rule is settled by the contract and not probed).
- An evidence `ref` must match `event:<non-blank>#<int>` or `path:<run-relative>`; anything else
  turns the item into `not_measured`, cause `instrument_error`, with the pydantic message as the
  note. A `None` ref or a `None` note raises `OutcomeError: evidence members are non-empty strings`.
- A tool-call ref built from the helper's models worked as `event:{rec.session.root}#{ev.seq}` (a
  plain `str(rec.session)` gives `root='…'`, which still matches the pattern and so silently
  produces a wrong ref).
- The evaluator's `evaluation.workspace_unusable` refusal: "workspace … lies inside the store". It
  happens when `XDG_STATE_HOME` is inside `CANDLER_STORE`.
- Changing a `[fixed]` value into a one-level factor does not change the cell digest, so the job
  "started no run" and the old run, whose manifest lists no such factor, keeps being graded as
  before. A new level value is a new cell.

## Evaluator environment

A5 holds as the architecture says, with one correction. `env_names_seen` (names starting `RIVAULT`,
`COLGREP`, `CANDLER`, `XDG`) from the plug-in process:

| Evaluate shell | `RIVAULT_LLM_INFERENCE` | `COLGREP_STUDY_PROBE` (arbitrary test variable) |
|---|---|---|
| exported (normal) | seen (`key_var_set: true`) | seen |
| `env -u RIVAULT_LLM_INFERENCE -u COLGREP_STUDY_PROBE candler evaluate …` | not seen (`key_var_set: false`) | not seen |

- **The plug-in sees the key variable exactly when the evaluate shell exports it.** It also sees
  every other exported `RIVAULT_*` variable (`RIVAULT_API_URL`, `RIVAULT_BASE_URL`,
  `RIVAULT_{JEVLIKE,MBDG,OCR,STTTTS}_INFERENCE`), `CANDLER_STORE` and `XDG_STATE_HOME`, plus
  `CANDLER_RUN` which Candler sets. The environment is forwarded whole, and no manifest field
  declares which variables a plug-in needs (`engine/mod.rs:533-541`).
- **Correction to A5/D10:** the variable the engine strips is `CANDLER_STORE_ROOT`
  (`engine/mod.rs:210`, filter at `:541`), not `CANDLER_STORE`. With `CANDLER_STORE` exported, the
  evaluator **does** see the store path, so the claim "the store root is hidden from evaluators"
  holds only for `CANDLER_STORE_ROOT`. The A8 design (cache outside the store, named by
  `COLGREP_STUDY_CACHE`) is still right, but its stated reason weakens: a plug-in could write into
  the store. Keep the cache outside it anyway.
- The venv's `bin/` is first on `PATH` and `VIRTUAL_ENV` points at the environment directory; `PYTHONPATH`
  is not set by Candler.
- The key was not printed anywhere; only the boolean was recorded.

## inspect output shape

`candler inspect <run key or prefix of >= 6 characters, or job id>` prints one JSON record
(`schema: "inspect-run/1"`) and takes about 0.02 to 0.03 s per call (measured with `time`, 4 outcomes
in the run). 720 calls at 4 in parallel are seconds, not minutes (P4: fast enough).

Top-level keys: `schema, run, sealed, integrity, experiment, job, started_at, ended_at, mcp,
instructions, hooks, provenance, measured, outcomes`. Paths the battery reads:

| Need | Path |
|---|---|
| run key | `run` (`<cell hex>-r<replicate>-a<attempt>`) |
| integrity | `integrity.kind` (`"valid"`) |
| measures | `measured["run.cost_usd"]`, `measured["run.duration_ms"]`, `measured["run.num_turns"]`, `measured["run.tool_calls"]` (a dict), `measured["run.usage"]` (nested dict), `measured["run.ended_by"].kind`, `measured["run.exit"]` (keys are flat dotted strings under `measured`) |
| outcomes | `outcomes[]`, each `{evaluator, expectation, role, status, value?, weight?, evidence[], request}` |
| a count value | `value = {"kind":"counts","counts":{"calls":4,"inputs":2}}` |
| a fraction value | `value = {"kind":"fraction","num":1,"den":2}` |
| a weight | `weight = {"num":1,"den":2}`, present only when the plug-in gave one |
| evidence | `evidence[] = {"note": "...", "ref"?: "event:<session>#<seq>"}`, in the order the plug-in wrote them, notes returned verbatim |

Pasted (truncated) outcomes of run `21401df8…`, after four evaluate calls:

```json
{"evaluator":"probe-eval@0.1.0","expectation":"P1","role":"descriptive","status":"pass",
 "value":{"counts":{"calls":4,"inputs":2},"kind":"counts"},
 "evidence":[{"note":"probe {\"env_names_seen\": [\"CANDLER_RUN\", \"CANDLER_"},
             {"note":"second evidence entry","ref":"event:6a03e251-…#67"}],
 "request":"01a23a60-ff86-723a-9526-0aa1d7dd28de"}
… two more P1 records (requests 01a23a5f-25ab…, 01a23a5e-fda5…) …
{"evaluator":"probe-eval@0.1.0","expectation":"P3","role":"quality","status":"fail",
 "value":{"den":2,"kind":"fraction","num":1},"weight":{"den":2,"num":1},
 "evidence":[{"note":"partial"}],"request":"01a23a61-4af9-724f-8f6d-11663fe972ad"}
```

**Several requests of one expectation (P4).** Each `candler evaluate` of a run adds a request; every
request's records stay in the store. `inspect` lists **all of them**, grouped by expectation, and
within an expectation **newest request first** (here three `P1` records, requests `…a60`, `…a5f`,
`…a5e`, then the one `P3`). There is no timestamp on an outcome; the `request` id is a UUIDv7 (time
ordered). So "the newest request per (evaluator, expectation)" is the first record of each
(evaluator, expectation) pair in `outcomes[]`. The battery reads that first record.

`candler analyze` (the verb for run-level tables):

- **There is no `--format json`.** `--format` takes `text` or `csv`; JSON is the default record
  (`analysis-report/1`), `--table {arms,comparisons,summary,runs}` is read only with `--format csv`.
  The architecture's "`analyze --table runs` JSON" must read: the default JSON, key `runs`, or
  `--format csv --table runs`.
- JSON top-level keys: `schema, evaluator, alpha, i4_violations, arms, comparisons, families,
  pairs_not_one_factor, runs, summary`. `runs[]` rows: `{run, cell, integrity, comparable{…flat
  dotted keys…}, measured{…}}` (the CSV has `run, cell, integrity, comparable.<path>…,
  measured.<path>…`, nested values as JSON strings). One call over 10 runs took 0.02 s.
- **A run row has no outcome values and no treatment.** `comparable` holds `model.id`,
  `prompt.values` (an object, `{"question":"probe-q-03"}`), `isolation.image` (an id that differs
  between two arms whose docker context differs), `prompt.template`, `budget.*`, and so on. The
  treatment tag is in neither `runs[]` nor `inspect`. Three places hold it:
  `manifest.json` → `comparable.treatment` `{name, tag, commit}` in the store (an evaluator reads it
  through `needs.manifest`); `analyze` JSON `comparisons[]` (`{experiment, a, b, factor:
  "request.treatment", levels:[{commit,name,tag}, …]}`, where `a` and `b` are cell ids in the order of
  `levels`, for a two-arm pair); or `isolation.image`. The export needs one of them to fill the
  `arm` column of S5.
- **`analyze` reads every experiment the evaluator graded in the store.** With `--experiment
  <file>` it refuses when a graded experiment's recorded factors differ from the file's:
  `analysis.experiment_disagrees` "the experiment file declares request.treatment.tag and the
  manifests of experiment sha256:363c… record model.id, prompt.values.question". The probe store
  holds three experiments graded by one evaluator name, so I could not check the treatment-factor file
  with `--experiment`. The study store holds one experiment, so this does not bite, but the
  battery should not pass `--experiment` against a store it shares.
- `candler ls <experiment file>` lists **experiment files** with `cells` and `runs` counts
  (`{"kind":"experiment","cells":5,"runs":5}` for `experiment_models.toml`); it does not list runs.
  The roadmap check "`candler ls` lists one sealed run per model" is read as: `ls
  experiment_models.toml` gives `cells: 5, runs: 5`. Runs are listed by `candler analyze` (`runs[]`)
  or by the directory `<store>/runs/`. (`ls experiment.toml` gave `runs: 0` although it holds 2 sealed runs: unexplained. Untested hypothesis: the
  cell digest changed after the extension images were deleted, so the current plan no longer matches the stored
  runs' cells. Logged as D28.)
- `candler show` was not re-probed (D8 stands).
