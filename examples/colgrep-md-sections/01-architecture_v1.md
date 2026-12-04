# Architecture: the colgrep markdown-sections study (v1)

## Executive summary

**The study.** It asks whether indexing markdown by heading section changes how Claude Code agents
that use colgrep read a pooled document collection, what that costs, and whether they still answer
correctly. The approved plan is revision 4 at
`~/.claude/plans/system-reminder-you-are-operating-glowing-storm.md`. This report fixes where each
piece of the study lives before any implementer starts. It covers:

- what already exists and is reused;
- one home for every piece of state and code;
- the schemas between leaves;
- the efficiency choices made up front;
- what stays in the study and what is only written down for Candler.

**What v1 changes.** v1 replaces [`00-architecture_v0.md`](00-architecture_v0.md). It applies a
verifier's review, which read the Candler code at df2fbd27. One v0 fact was wrong: `candler show`
prints status counts only. Five design defects followed from it. The changes are listed in
[§Changes from v0](#changes-from-v0).

**The arms.**

| Arm (level name) | Build | Source |
|---|---|---|
| `colgrep-base` | stock 1.8.5 | lightonai/next-plaid c6c091d |
| `colgrep-with-md-matches` | fork `1.8.5+cs.1` | CrackingShells/next-plaid `install/markdown-sections`, 7f1e855 |

**Where the plan meets Candler's real surface and has to change.** Each place was found in the
contracts (`docs/contract/*.md`, `docs/statistics.md`) and the code at `main` df2fbd27:

| # | Plan said | Candler's surface | Decision |
|---|---|---|---|
| A1 | An evidence file, `read_events.jsonl`, per run | An evaluator cannot attach a file it wrote. Evidence is `{ref?, note?}` only, and scratch is removed after each request | One evidence entry per read event: `ref = event:<session>#<seq>` of the tool call, and `note` = a compact JSON row (S2) |
| A2 | Tool calls and their output read from the trace | The trace's `tool_result` holds only `is_error`, `denied`, `exit` and `raw_ref {stream, frame}`. `tool_call.argv` exists only for Bash (`harness-claude-code/src/parse.rs:414`). Read's path, offset and limit, and all output text, are in `raw` (`agent_stream.jsonl.gz`) | The plug-in reads `trace` and `raw`. It takes call inputs from the `tool_use` frame and output from the `raw_ref` frame |
| A3 | One plug-in holding a probabilistic and a deterministic evaluator | The `describe` kind (probabilistic or deterministic) is per plug-in | Two plug-ins, `tool_roles` and `reads`, each a thin entry over one shared study package |
| A4 | `analyze` tests counts as weighted outcomes; otherwise the battery reads `--table runs` | `analyze` uses status and weight only, and ignores `value`. A weight needs num ≤ den, and a pass needs num = den, so a count cannot be a weight. `show` prints only status counts per evaluator (`commands/show.rs:88-111`). `inspect <run>` prints every outcome's value, weight, evidence and request (`commands/inspect.rs:197-298`) | The battery joins `analyze --table runs` with one `candler inspect <run>` per run. Counts are tested only by the battery |
| A5 | The RiVault key reaches the classifier | The evaluator inherits the whole `candler evaluate` environment, with no allowlist. Only the store-root variable is filtered out (`crates/candler-core/src/evaluation/engine/mod.rs:531-552`) | The key is exported only in the shell that runs `candler evaluate`. The missing allowlist is a dogfooding finding |
| A6 | Plug-ins run with the helper's environment (diet shape) | `environment.kind = "none"` gives only the helper's locked packages. `environment.kind = "uv"` takes a `project` and a `lock` (`docs/contract/plugin-manifest.md:25-27`) | One study uv project, `kit/colgrep_study/`, that depends on `python/candler-evaluator`, with a lock. Both plug-in manifests point at it |
| A7 | Plug-ins read `kit/` files from disk | The experiment's `inputs[]` with `audience = "evaluators"` deliver files by digest as `context.inputs`, and their digests enter `context_digest`. `needs.metadata` delivers a factor value | The questions, the manifest and the line index are evaluator inputs. The question id comes through `needs.metadata` on `prompt.values.question` |
| A8 | The classifier cache sits under the store | The store root is hidden from evaluators (A5's one exclusion). Evaluator slots run in parallel (`engine/run.rs`) | The cache directory is named by a variable exported in the evaluate shell, `COLGREP_STUDY_CACHE`, outside the store. Its files are named by sha256 and written with an atomic rename. Classifier requests are capped by a 4-slot file-lock semaphore that holds across processes |

## Current state

```mermaid
flowchart LR
  subgraph Candler["Candler at df2fbd27 (reused unchanged)"]
    EXP[experiment.toml<br/>experiment/1] --> RES[resolve / run]
    RES --> STORE[(store:<br/>sealed runs, trace,<br/>raw stream)]
    STORE --> EVAL[evaluate<br/>JSON-RPC plug-ins]
    EVAL --> OUT[(outcome records)]
    OUT --> SHOW[show: status counts only]
    OUT --> INS[inspect run: values, weights, evidence]
    OUT --> AN[analyze: status + weight only;<br/>--table runs: measured.*]
  end
  HELPER[python/candler-evaluator 0.2.0<br/>KINDS, read_trace] -.used by.-> EVAL
  DIET[__reports__/diet/audit<br/>plugin + suite + treatment precedent] -.pattern.-> EXP
```

**Nothing in Candler does these today:**
- count the file reads in a Claude Code run;
- test a count difference clustered by a block factor;
- test non-inferiority with a margin.

## Proposed state

```mermaid
flowchart TB
  subgraph pool["corpus_questions (L1)"]
    MAN[pool manifest S4<br/>+ line-hash index]:::home
    Q[questions + gold S1]:::home
  end
  subgraph bins["build_binaries (L1)"]
    B1[colgrep 1.8.5]:::home
    B2[colgrep 1.8.5+cs.1]:::home
    IDX[per-arm index of the pool]:::home
  end
  subgraph kit["experiment_kit (L2) at __reports__/colgrep-md-sections/kit/"]
    TR[treatment repo:<br/>2 tags, Dockerfile, SKILL.md]
    HK[hook files from<br/>colgrep --install-claude-code]
    ET[experiment.toml + suite.toml<br/>inputs: S1, S4 for evaluators]
    subgraph pkg["uv project colgrep_study (one home)"]
      TRX[trace_calls: inputs + outputs]:::home
      ROLE[roles: tree-sitter-bash + table]:::home
      ALN[align: output to pool lines]:::home
      GRD[answer grading]:::home
    end
    P1[plug-in tool_roles<br/>probabilistic, always pass]
    P2[plug-in reads + success<br/>deterministic given labels]
  end
  subgraph bat["battery_known_truth (L1)"]
    EST[estimators]:::home
    SIM[known-truth simulator]:::home
    FIG[figures]:::home
  end
  MAN & Q -- evaluator inputs --> ET
  B1 & B2 & IDX --> TR
  P1 -- prior[]: one label per call --> P2
  P1 --> TRX & ROLE
  P2 --> TRX & ALN & GRD
  P2 --> OUT[(outcome records)]
  OUT -- inspect per run + runs table --> EXPT[export: study-contract dataset S5]
  EXPT --> EST
  SIM -- same S5 shape --> EST
  EST --> FIG
  classDef home fill:#eef,stroke:#447
```

A blue node is the only place that computes its state. Everything else reads it.

## What exists and is reused

| Need | Reused as is | Path | Not rebuilt |
|---|---|---|---|
| Evaluator protocol (describe, evaluate, outcome notifications) | Candler's Python evaluator helper | `python/candler-evaluator` (contract `docs/contract/evaluator-helper.md`) | No JSON-RPC code in the study |
| Plug-in launch with the helper and the study's dependencies | `environment.kind = "uv"` over one study project that depends on the helper. The diet `plugin.toml` gives the command shape | `docs/contract/plugin-manifest.md`; `__reports__/diet/audit/plugins/audit_file/plugin.toml` | No custom launcher |
| Typed trace records | `candler_evaluator.read_trace(context.trace)` | helper | No trace parser of our own |
| Files for evaluators, and the question id | `inputs[]` with `audience = "evaluators"`; `needs.metadata` | `docs/contract/experiment-file.md`, `suite-file.md` | No paths into `kit/` from a plug-in |
| Per-run outcome values for the battery | `candler inspect <run>` JSON (`render_run`) | `crates/candler/src/commands/inspect.rs` | No reader of the store's outcome files |
| Experiment, suite and treatment layout | The diet audit kit | `__reports__/diet/audit/{experiment.toml,suite_file.toml,treatment/,commands.sh}` | — |
| Claude Code experiment over a gateway | The M2b smoke experiment | `__reports__/m2b-execution-parity/smoke_v2/experiment.toml` | — |
| Custom image | `isolation.build.dockerfile` + `isolation.build.context = "treatment:<path>"` over Candler's base images | `resolve/steps/image.rs:251-284`, `assets/docker/` | No `docker build` by hand outside Candler |
| Cell order shuffled per replicate round | Candler's runner | `crates/candler-core/src/runner/order.rs` | No study randomiser |
| Known gotchas (cache G4, skills G5, `/private/tmp` G6, store root G9, isolation G15) | The inventory | `__reports__/m7-mcp-server/00-inventory_gotchas_v0.md` | — |
| Classifier call and key lookup | The RiVault library and its pick-one script | `~/.claude/skills/using-rivault/scripts/{rivault.py,rv_jev.py}` | No HTTP client and no key handling of our own |
| Bash parsing | `tree-sitter` + `tree-sitter-bash` (PyPI, a maintained grammar) | — | No hand-written tokenizer |
| LateOn token offsets (deep vs shallow) | The model's own `tokenizer.json`, through the `tokenizers` package | HF `lightonai/LateOn-Code-edge` | No approximate token count |
| Study data contract | `study_contract.py check` | designing-tests `scripts/study_contract.py` | No validator of our own |
| Hook files | `colgrep --install-claude-code --hook-mode colgrep`, run once in a scratch HOME | the stock binary | Hook text is never written by hand |
| Search inside repos while building | colgrep MCP `search` | — | No recursive grep |

An implementer who finds a better existing piece reports it to the coordinator before using it.
They do not write a parallel one.

## One home per piece

| State or code | Home (leaf → path) | Computed by | Read by |
|---|---|---|---|
| Pool files, sha256 manifest, per-file line list and line hashes | `corpus_questions` → `kit/pool/manifest.json` + `kit/pool/lines.sqlite` | `build_pool` | `align` (as an evaluator input), gold check, uniqueness screen |
| Questions, strata and gold | `corpus_questions` → `kit/questions.toml` (S1) | `corpus_questions` | experiment factor levels, `grade` (as an evaluator input), simulator strata |
| The two binaries: sha256, `--version`, unit counts | `build_binaries` → `kit/treatment/docker/{base,md}/` + `kit/binaries.json` | `build_binaries` | Dockerfile, the report |
| Per-arm index of the pool | built inside each image by its own binary, at image build | a Dockerfile step | the agent |
| Calls of one run: inputs and output text | `colgrep_study.trace_calls` | one function over `trace` + `raw` | both plug-ins |
| Role table and the producing-stage walk | `colgrep_study.roles` | one module, with its guards beside it | `tool_roles` only |
| The role of every call | `roles.labels` evidence: one note per call, whatever its source | `tool_roles` (table first, classifier for the residue) | `reads`, through `prior[]` only |
| Classifier label cache | `$COLGREP_STUDY_CACHE/<sha256>.json` | `tool_roles` | `tool_roles` on re-evaluation |
| Output-to-pool alignment, coverage and `asked_range` | `colgrep_study.align` | one module over the line-hash index | `reads` |
| Answer readout | `colgrep_study.grade` | one function | `reads` (the success outcomes) |
| Export of outcomes to the study dataset | `battery_known_truth` → `battery/export.py` | one function over `analyze --table runs` + `inspect <run>` | estimators |
| Derived measures (`file_reads`, `whole_md_reads`, `md_chars_read`, `read_tool_reads`, role-source shares, …) | `battery/estimators.py::derive` | one function | estimators, figures |
| Estimators (bootstrap, permutation, NI, gatekeeping, pattern table) | `battery_known_truth` → `battery/estimators.py` | one module | the known-truth run and the real run, unchanged |
| Simulator | `battery_known_truth` → `battery/simulate.py` | one module | the known-truth run only |
| Figures | `battery_known_truth` → `battery/figures.py` | one module | both runs |
| Frictions with Candler | `__reports__/colgrep-md-sections/dogfood-log.md` | every leaf appends | the dogfooding report |
| Changes to the plan after it was fixed | `analysis-plan.md`, its evolution log | the coordinator | all |

**Three rules follow from this table:**
- The battery never parses a trace, and the plug-ins never compute an interval.
- Only `corpus_questions` reads pool sources. Everything else reads the manifest and the line
  index, and the plug-ins receive them as evaluator inputs.
- `reads` learns roles only from `prior[]`. It never imports `colgrep_study.roles`.

## Interfaces (written once, coded against)

A change to any schema goes through the coordinator, and every leaf that reads it is told.

### S1 question key (`kit/questions.toml`)

```toml
[[question]]
id = "paper-deep-01"          # <source>-<depth|code>-<nn>; the factor level and the join key
source = "paper"              # paper | report | code
stratum = "deep_md"           # deep_md | shallow_md | code_answer
prompt = "..."                # the user prompt the agent receives
answer_variants = ["..."]     # normalised: casefold, strip, collapse whitespace
answer_tokens_start = 2310    # LateOn token offset of the passage start in its file
[[question.gold]]
path = "paper/foo.md"         # pool-relative
lines = "412-430"
```

The id reaches `reads` through `needs.metadata` on `prompt.values.question`. An unset path is
refused as `evaluation.metadata_missing`.

### S2 read-event evidence note (one per event, on the `reads.events` outcome)

```json
{"call":"event:<session>#<seq>","tool":"bash","stage":"sed","role":"read",
 "src":"table","path":"report/x.md","kind":"md","lines":40,"chars":2311,
 "coverage":0.18,"extent":"partial","asked":"120-160"}
```

- `src` is `table`, `classifier` or `unparsed`. `kind` is `md`, `code` or `other`.
- `asked` is `null` when the call stated no range.
- The note is compact JSON. The evidence is the trace back to the call (`ref`) plus the row
  (`note`). The contract sets no cap on the number of entries; the only limit is 8 MiB per frame.

### S3 outcome names (suite expectations; the battery reads these and nothing else)

| Expectation id | Plug-in | Role | Status | Value kind | Weight |
|---|---|---|---|---|---|
| `roles.labels` | tool_roles | descriptive | always `pass` | `counts` by role (`read`, `search`, `list`, `write`, `other`, `unparsed`) | — |
| `success.answer_correct` | reads | gate | pass / fail | — | — |
| `success.located_file` | reads | gate | pass / fail | — | — |
| `success.file_f1` | reads | quality | `pass` only when F1 = 1 | `fraction` | `{2TP, 2TP+FP+FN}` |
| `success.line_jaccard` | reads | quality | `pass` only when the ranges match exactly | `fraction` | `{∩, ∪}` |
| `reads.events` | reads | descriptive | `pass` | `counts` (12 keys: `<read_tool\|bash>.<md\|code\|other>.<whole\|partial>`) | — |
| `reads.shown_chars` | reads | descriptive | `pass` | `counts` (`<read\|search\|list>.<md\|code\|other>`) | — |
| `reads.search_calls` | reads | descriptive | `pass` | `counts` by tool key | — |

- **Not outcomes.** `tokens`, `turns` and `wall_ms` come from `measured.run.*` in
  `analyze --table runs`, so they are not stored twice.
- **Where the role-source shares come from.** The role-source counts are not a separate outcome.
  The battery derives them from the `src` field of the `roles.labels` notes.
- **How the labels travel.** One note per call on `roles.labels`:
  `{"call": "...", "role": "...", "stage": "...", "src": "table|classifier|unparsed", "cache": "<sha256>|null"}`.
  `reads` declares `depends_on = ["roles.labels"]` and receives them in `prior[].evidence[]`.
- **Why `roles.labels` always passes.** The engine writes `blocked` for every outcome whose
  dependency ended without a pass (`engine/write.rs:88`). A classifier outage would otherwise block
  the success gates. A classifier failure on a call is recorded as `unparsed`.
- **Reading the quality weights.** A partial F1 or Jaccard is a `fail` that carries its weight. The
  battery reads `weight.num / weight.den`, never the status.
- **The instruments must be committed.** A gate or quality outcome that names a dirty instrument is
  refused (`outcome.instrument_dirty`). The kit is committed before every `candler evaluate`.

### S4 pool manifest (`kit/pool/manifest.json`)

```json
{"snapshot":{"paper":"<sha256 of list>","report":"df2fbd27","code":"cbc51b1"},
 "files":[{"path":"report/x.md","source":"report","kind":"md","sha256":"…",
           "lines":812,"nonblank":690,"chars":40122,"lateon_tokens":10233}]}
```

`lines.sqlite` has two tables:
- `line(path, n, hash, text)`;
- `distinct(hash, path, n)`, for lines of at least 20 characters that are unique in the pool.

The manifest, `lines.sqlite` and `questions.toml` are declared as evaluator `inputs[]` by paths
relative to the experiment file, because `experiment.absolute_path` refuses absolute paths.

### S5 study-contract dataset (the battery's only input)

- **Grain:** one row per run.
- **Sources:**
  - `analyze --table runs`: run key, `comparable.*` factors, integrity, `measured.*`;
  - one `inspect <run>` per run: the newest request per (evaluator, expectation).
- **Columns:**
  - `question` (the unit), then `stratum`, `source`, `model`, `arm`, `replicate`, `integrity`;
  - every S3 count key, flattened;
  - the gate statuses and the quality weights;
  - the role-source counts, taken from the `roles.labels` notes;
  - the `measured.run` fields.
- **Manifest:** `unit = "question"`.
- **Shared shape:** the simulator writes the same columns, and `study_contract.py compare` must
  report the two manifests swappable.

## Key flows

### Per-run evaluation

```mermaid
sequenceDiagram
  participant C as candler evaluate
  participant R as tool_roles
  participant RV as RiVault classifier
  participant D as reads
  C->>R: evaluate(context: trace, raw)
  R->>R: trace_calls (inputs from tool_use frames) → roles table walk
  R->>RV: residue only, ≤ 4 in flight across processes, cached by sha256
  R-->>C: roles.labels (pass; one note per call)
  C->>D: evaluate(context: trace, raw, inputs, metadata.question, prior=[roles.labels])
  D->>D: trace_calls → align (line index) → count read events
  D->>D: grade answer.json against the S1 entry
  D-->>C: success.* + reads.* (S3), evidence S2
```

### Analysis

```mermaid
flowchart LR
  RUNS[analyze --table runs JSON] --> X
  INS[inspect run JSON × N runs,<br/>≤ 4 processes] --> X[battery/export.py:<br/>newest request per expectation → S5]
  X --> CHK[study_contract.py check → RESULT=OK]
  CHK --> E[derive → estimators: cluster bootstrap BCa,<br/>stratified permutation, NI, gatekeeping]
  E --> P[pattern table + 4 figures]
  AN[analyze CMH on gates, Holm] --> XC[cross-check table]
  E --> XC
```

## Efficiency choices made up front

| Hot spot | Naive version (refused) | Chosen | Budget |
|---|---|---|---|
| Matching output lines to pool files | Rescan every pool file per call | Hash each output line once, look it up in `lines.sqlite` (indexed), and walk candidate runs in order | ≤ 50 ms per call on the full pool |
| Opening the line index | Load per call | Open once per evaluate request, read-only | — |
| Bash parsing | A regex tokenizer per tool | One tree-sitter parse per command | — |
| Classifier | One request per call, unbounded | Residue only. A 4-slot file-lock semaphore across evaluator processes, with backoff on 429. One cache file per sha256 under `$COLGREP_STUDY_CACHE`, written by atomic rename | The share of calls is reported per arm |
| Export | Parse the store's files by hand | One `inspect` per run, ≤ 4 processes; the probe measures the time per call | 720 calls, minutes |
| Bootstrap | A Python loop over B × questions | Index arrays drawn once (B × 24), sums by `numpy` `bincount` per arm | Real battery < 30 s; 2,000 sims × 6 scenarios < 30 min on 4 cores |
| Simulations | One process per scenario, each rebuilding the battery | One process pool of ≤ 4, with the battery imported once | ≤ 4 cores, because the machine is shared |
| Rust builds | A target directory per agent | One Candler build in one target dir (`colgrep-study-target`), because `scripts/worktree.py` refuses a set `CARGO_TARGET_DIR`. The Docker builds of colgrep run one after the other on one cache volume | One target dir and one volume, both removed at close |
| Image size | Pool and index copied per cell | Pool and index baked into each arm's image once and reused by every cell | 2 images |

## What stays study-local, and what goes upstream

- **Study-local.** Everything lives under `__reports__/colgrep-md-sections/`, as in the diet
  precedent:
  - `kit/`: pool, questions, treatment, the uv project, plug-ins, experiment and suite;
  - `battery/`;
  - the reports.
- **Never patched by a study leaf.** A gap in Candler is written in `dogfood-log.md` with its path
  and line. This covers A4–A8 and any new gap. It becomes a Candler change only with Eliott's yes,
  as its own roadmap.
- **The stale comment** in the diet kit, which says the treatment factor is refused, goes to the
  dogfood log. It is not edited here.

## Alternatives considered

| Alternative | Why not |
|---|---|
| Post-process traces outside Candler | It leaves the counts outside the store with no evidence trail, and it tests nothing of Candler's evaluator path. Dogfooding is one of the two deliverables |
| One probabilistic plug-in for everything | The kind is per plug-in. Calling the alignment and the grading probabilistic would misstate them. The classifier part is replayable from its cache, so `reads` is deterministic given its `prior[]` labels |
| Classifier for every call | It is non-deterministic where a table is exact. It costs calls and makes every read depend on a model that can be swapped |
| Counting reads from the command, not the output | It cannot tell `cat f \| grep x` from `cat f`, nor a truncated `Read` from a whole one |
| `reads` imports `roles` itself, with no `depends_on` | It avoids the blocked cascade. But the label would then be computed in two places, and the classifier call would move into a deterministic plug-in. "Always pass" removes the cascade instead |
| Encode counts as weights so that `analyze` tests them | A pass needs num = den. Any count would be a `fail` with a weight, which misstates the outcome |
| Battery in R, or a GLMM as primary | A second language and toolchain for one script. A GLMM gives a conditional rate ratio, not the ratio of means the claim is about. It stays as a sensitivity analysis |
| Patch `show` or `analyze` | Out of scope for a study. Eliott decides Candler changes |

## Risks and mitigations

| Risk | Probe or leaf | Mitigation |
|---|---|---|
| P1: `request.treatment` as a factor is refused at resolve, or its TOML syntax is unknown | `probe_candler` | Fallback: one image with both builds, and a `SessionStart` hook level of identical shape that links the arm's binary and index |
| P2: `prior[]` does not carry evidence | closed by the contract | `prior[].evidence[]` is in `evaluator-protocol.md` |
| P3: a count as a weight | closed by the contract | Not possible (see Alternatives). Counts are tested only by the battery |
| P4: the `inspect` JSON lacks a field the battery needs, or is too slow per call | `probe_candler` | Fall back to reading the store's outcome files per `outcome-record.md`, behind the same reader function |
| P5: the `raw` frame does not hold the tool result text, or the Read inputs, for Bash or Read | `probe_candler` | Stop and report. Without output text the reads cannot be counted |
| P6: the RiVault cache returns copies | `probe_cache` | The `no-cache` body field, a header, or a nonce hook. If none works, stop and ask |
| P7: the prebuilt index is unreachable under a fresh HOME | `build_binaries` + `probe_candler` | A data-dir override; otherwise the identical hook copies the index into HOME, and the copy is timed |
| P8: a model cannot complete a tool loop | `probe_candler` | The model is dropped and reported, never replaced |
| P9: duplicated helpers across leaves | every verifier; integration review | A colgrep near-duplicate search over the merged tree at each level |
| P10: the key leaks through the evaluator environment (A5) | `experiment_kit` verifier | Exported only in the evaluate shell. The plug-ins read it through `rivault.load_config()` and never log it |
| P11: the `uv` environment kind, evaluator inputs or `needs.metadata` behave unlike the docs | `probe_candler` | Each answer is recorded with its refusal code. A change to S3 or S5 goes through the next architecture version |
| P12: a dirty kit turns the gates into `not_measured` | `experiment_kit`, `dry_run` | Commit before every `evaluate`. The dry run checks that the gates carry a status |

## Roadmap recommendation

The roadmap at `__roadmap__/colgrep_md_sections/` stands as approved, with these assignments:

- `corpus_questions` owns S1 and S4.
- `battery_known_truth` owns S5, `export.py`, `derive`, the estimators, the simulator and the
  figures. It codes `export.py` against S3 and against the runs table and `inspect` JSON as the
  probe reports them.
- `experiment_kit` owns the uv project, both plug-ins, the treatment, and the experiment and suite
  files. It codes against S1–S4 and A6–A8.
- `probe_candler` answers P1, P4, P5, P8 and P11, and the A5 check. It writes each answer into
  `dogfood-log.md` and its own leaf report.
- `probe_cache` answers P6.
- `build_binaries` answers the index-location half of P7.

**Ordering.** The L1 leaves code against S1–S5 as written here. If a probe answer changes a schema,
the coordinator writes the next version of this report before L2 starts.

## Changes from v0

| Review finding | Change in v1 |
|---|---|
| F1: `show` has no values or run keys | A4 and S5 now use the runs table joined with `inspect` per run. The Analysis flow and the homes row changed. P4 was recast |
| F2: the helper environment cannot hold tree-sitter, tokenizers or numpy | A6: one uv project with a lock, used by both manifests |
| F3: the store root is hidden from evaluators, and slots run in parallel | A8: `COLGREP_STUDY_CACHE`, atomic writes, a semaphore across processes |
| F4: the plan rebuilt evaluator inputs | A7: `inputs[]` for S1 and S4, and `needs.metadata` for the question id |
| F5: a dependency that does not pass blocks the gates | `roles.labels` always passes, and failures count as `unparsed` |
| F6: role labels had two homes | One note per call on `roles.labels`. `reads.role_source` removed; the battery derives the shares |
| Smaller points | A2 covers the call inputs. P2 and P3 were closed by the contract. The quality outcomes `pass` only at 1. The instruments are committed before `evaluate`. The A3 rationale was restated |
