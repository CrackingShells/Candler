# Architecture: the colgrep markdown-sections study

## Executive summary

**The study.** It asks whether indexing markdown by heading section changes how Claude Code agents
that use colgrep read a pooled document collection, what that costs, and whether they still answer
correctly. The approved plan is at `~/.claude/plans/system-reminder-you-are-operating-glowing-storm.md`
(revision 4). This report fixes where each piece of the study lives before any implementer starts.
It covers:

- what already exists and is reused;
- one home for every piece of state and code;
- the schemas between leaves;
- the efficiency choices made up front;
- what stays in the study and what is only written down for Candler.

**The arms.**

| Arm (level name) | Build | Source |
|---|---|---|
| `colgrep-base` | stock 1.8.5 | lightonai/next-plaid c6c091d |
| `colgrep-with-md-matches` | fork `1.8.5+cs.1` | CrackingShells/next-plaid `install/markdown-sections`, 7f1e855 |

**Five places where the plan meets Candler's real surface and has to change.** Each was found by
reading the contracts at `main` df2fbd27 (`docs/contract/*.md`, `docs/statistics.md`):

| # | Plan said | Candler's surface | Decision |
|---|---|---|---|
| A1 | Evidence file `read_events.jsonl` per run | An evaluator cannot attach a file it wrote; evidence is `{ref?, note?}` only, and scratch is removed after each request | One evidence entry per read event: `ref = event:<session>#<seq>` of the tool call, `note` = a compact JSON row (schema S2) |
| A2 | Tool output read from the trace | The trace's `tool_result` holds only `is_error`, `denied`, `exit` and `raw_ref {stream, frame}`; the text is in `raw` (`agent_stream.jsonl.gz`, stream-json) | The plug-in needs `trace` and `raw`, and follows `raw_ref` to the frame |
| A3 | One plug-in with a probabilistic and a deterministic evaluator | The `describe` kind (probabilistic or deterministic) is per plug-in | Two plug-ins, `tool_roles` and `reads`, each a thin entry over one shared study package |
| A4 | `analyze` tests counts as weighted outcomes, else the battery reads `--table runs` | `analyze` uses only status and weight and ignores `value`; `--table runs` has no per-outcome values; a weight must have num ≤ den and fit its status | The battery reads `candler show --evaluator <name@version>` JSON for outcome values. The count-as-weight encoding is a probe, not an assumption |
| A5 | The RiVault key reaches the classifier | The evaluator inherits the whole `candler evaluate` environment, with no allowlist (`crates/candler-core/src/evaluation/engine/mod.rs:531-552`) | The key is exported only in the shell that runs `candler evaluate`. The missing allowlist is a dogfooding finding |

## Current state

```mermaid
flowchart LR
  subgraph Candler["Candler at df2fbd27 (reused unchanged)"]
    EXP[experiment.toml<br/>experiment/1] --> RES[resolve / run]
    RES --> STORE[(store:<br/>sealed runs, trace,<br/>raw stream)]
    STORE --> EVAL[evaluate<br/>JSON-RPC plug-ins]
    EVAL --> OUT[(outcome records)]
    OUT --> SHOW[show: outcomes JSON]
    OUT --> AN[analyze: status + weight only]
  end
  HELPER[python/candler-evaluator 0.2.0<br/>KINDS, read_trace] -.used by.-> EVAL
  DIET[__reports__/diet/audit<br/>plugin + suite + treatment precedent] -.pattern.-> EXP
```

**What nothing in Candler does today.**
- Count the file reads in a Claude Code run.
- Test a count difference clustered by a block factor.
- Test non-inferiority with a margin.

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
    ET[experiment.toml + suite.toml]
    subgraph pkg["study package colgrep_study (one home)"]
      TRX[trace_calls: calls + outputs]:::home
      ROLE[roles: tree-sitter-bash + table]:::home
      ALN[align: output to pool lines]:::home
      GRD[answer grading]:::home
    end
    P1[plug-in tool_roles<br/>probabilistic]
    P2[plug-in reads + success<br/>deterministic]
  end
  subgraph bat["battery_known_truth (L1)"]
    EST[estimators]:::home
    SIM[known-truth simulator]:::home
    FIG[figures]:::home
  end
  MAN --> ALN
  Q --> GRD
  B1 & B2 & IDX --> TR
  P1 -- prior[] labels --> P2
  P1 --> TRX & ROLE
  P2 --> TRX & ALN & GRD
  P2 --> OUT[(outcome records)]
  OUT -- candler show JSON --> EXPT[export: study-contract dataset S5]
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
| Plug-in launch with the helper | The diet `plugin.toml` command shape (`kind = "none"`, `env PYTHONPATH=… uv run --frozen --project …/candler-evaluator python -m candler_evaluator <module>`) | `__reports__/diet/audit/plugins/audit_file/plugin.toml` | No custom launcher |
| Typed trace records | `candler_evaluator.read_trace(context.trace)` | helper | No trace parser of our own |
| Experiment, suite, treatment layout | The diet audit kit | `__reports__/diet/audit/{experiment.toml,suite_file.toml,treatment/,commands.sh}` | — |
| Claude Code experiment over a gateway | The M2b smoke experiment | `__reports__/m2b-execution-parity/smoke_v2/experiment.toml` | — |
| Custom image | `isolation.build.dockerfile` + `isolation.build.context = "treatment:<path>"` over Candler's base images | `resolve/steps/image.rs:251-284`, `assets/docker/` | No hand-built `docker build` outside Candler |
| Cell order shuffled per replicate round | Candler's runner | `crates/candler-core/src/runner/order.rs` | No study randomiser |
| Known gotchas (cache G4, skills G5, `/private/tmp` G6, store root G9, isolation G15) | Inventory | `__reports__/m7-mcp-server/00-inventory_gotchas_v0.md` | — |
| Classifier call, key lookup | RiVault library and the pick-one script | `~/.claude/skills/using-rivault/scripts/{rivault.py,rv_jev.py}` | No HTTP client and no key handling of our own |
| Bash parsing | `tree-sitter` + `tree-sitter-bash` (PyPI, maintained grammar) | — | No hand-written tokenizer |
| LateOn tokenizer offsets (deep vs shallow) | The model's own `tokenizer.json` through the `tokenizers` package | HF `lightonai/LateOn-Code-edge` | No approximate token count |
| Study data contract | `study_contract.py check` | designing-tests `scripts/study_contract.py` | No validator of our own |
| Hook files | `colgrep --install-claude-code --hook-mode colgrep`, run once in a scratch HOME | the stock binary | Hook text is never hand-written |
| Search inside repos while building | colgrep MCP `search` | — | No recursive grep |

An implementer who finds a better existing piece reports it to the coordinator before using it.
They do not write a parallel one.

## One home per piece

| State or code | Home (leaf → path) | Computed by | Read by |
|---|---|---|---|
| Pool files, sha256 manifest, per-file line list and line hashes | `corpus_questions` → `kit/pool/manifest.json` + `kit/pool/lines.sqlite` | `build_pool` | `align`, gold check, uniqueness screen |
| Questions, strata, gold | `corpus_questions` → `kit/questions.toml` (S1) | `corpus_questions` | experiment factor levels, `grade`, simulator strata |
| The two binaries, their sha256, `--version`, unit counts | `build_binaries` → `kit/treatment/docker/{base,md}/` + `kit/binaries.json` | `build_binaries` | Dockerfile, the report |
| Per-arm index of the pool | built inside each image by its own binary at image build | Dockerfile step | the agent |
| Calls and their output text from one run | `colgrep_study.trace_calls` | one function over `trace` + `raw` | both plug-ins |
| Role table and the producing-stage walk | `colgrep_study.roles` | one module, guards beside it | `tool_roles` |
| Output-to-pool alignment, coverage, `asked_range` | `colgrep_study.align` | one module over the line-hash index | `reads` |
| Answer readout | `colgrep_study.grade` | one function | `reads` (success kinds) |
| Classifier labels for the residue | `tool_roles` outcome evidence | `rv_jev.py` pick-one, cached by sha256 of its input | `reads` through `prior[]` |
| Export of outcomes to the study dataset | `battery_known_truth` → `battery/export.py` | one function over `candler show` JSON + `analyze --table runs` | estimators |
| Estimators (bootstrap, permutation, NI, gatekeeping, pattern table) | `battery_known_truth` → `battery/estimators.py` | one module | known-truth run and real run, unchanged |
| Simulator | `battery_known_truth` → `battery/simulate.py` | one module | known-truth run only |
| Figures | `battery_known_truth` → `battery/figures.py` | one module | both runs |
| Frictions with Candler | `__reports__/colgrep-md-sections/dogfood-log.md` | every leaf appends | dogfooding report |
| Plan changes after it was fixed | `analysis-plan.md`, its evolution log | coordinator | all |

**Two rules follow from this table.**
- The battery never parses a trace. The plug-ins never compute an interval.
- Only `corpus_questions` reads pool file contents. The others read the manifest and the line index.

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

### S2 read-event evidence note (one per event, on the `reads.events` outcome)

```json
{"call":"event:<session>#<seq>","tool":"bash","stage":"sed","role":"read",
 "src":"table","path":"report/x.md","kind":"md","lines":40,"chars":2311,
 "coverage":0.18,"extent":"partial","asked":"120-160"}
```

- `src` is `table`, `classifier` or `unparsed`. `kind` is `md`, `code` or `other`. `asked` is
  `null` when the call stated no range.
- The note is compact JSON, so the evidence is the trace back to the call (`ref`) and the row
  (`note`).

### S3 outcome names (suite expectations; the battery reads these and nothing else)

| Expectation id | Plug-in | Role | Value kind | Weight |
|---|---|---|---|---|
| `roles.labels` | tool_roles | descriptive | `counts` by role source | — |
| `success.answer_correct` | reads | gate | — | — |
| `success.located_file` | reads | gate | — | — |
| `success.file_f1` | reads | quality | `fraction` | `{2TP, 2TP+FP+FN}` |
| `success.line_jaccard` | reads | quality | `fraction` | `{∩, ∪}` |
| `reads.events` | reads | descriptive | `counts` (12 keys: `<read_tool\|bash>.<md\|code\|other>.<whole\|partial>`) | probe P3 |
| `reads.shown_chars` | reads | descriptive | `counts` (`<read\|search\|list>.<md\|code\|other>`) | — |
| `reads.search_calls` | reads | descriptive | `counts` by tool key | — |
| `reads.role_source` | reads | descriptive | `counts` (`table`, `classifier`, `unparsed`) | — |

- `tokens`, `turns` and `wall_ms` are not outcomes. They come from `measured.run.*` in
  `analyze --table runs`, so they are not stored twice.
- The classifier labels travel on the evidence notes of `roles.labels`:
  `{"call": "...", "role": "...", "stage": "...", "cache": "<sha256>"}`.
- `reads` declares `depends_on = ["roles.labels"]`, so it receives them in `prior[]`.

### S4 pool manifest (`kit/pool/manifest.json`)

```json
{"snapshot":{"paper":"<sha256 of list>","report":"df2fbd27","code":"cbc51b1"},
 "files":[{"path":"report/x.md","source":"report","kind":"md","sha256":"…",
           "lines":812,"nonblank":690,"chars":40122,"lateon_tokens":10233}]}
```

`lines.sqlite` has two tables:
- `line(path, n, hash, text)`
- `distinct(hash, path, n)`, for lines of at least 20 characters that are unique in the pool.

### S5 study-contract dataset (the battery's only input)

- **Grain:** one row per run.
- **Columns:**
  - `question`, the unit
  - `stratum`, `source`, `model`, `arm`, `replicate`, `integrity`
  - every S3 count key, flattened
  - the `measured.run` fields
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
  R->>R: trace_calls → roles.table (tree-sitter-bash walk)
  R->>RV: residue calls only, batched, cached by sha256
  R-->>C: roles.labels (counts; one note per labelled call)
  C->>D: evaluate(context, prior=[roles.labels])
  D->>D: trace_calls → align (line-hash index) → count read events
  D->>D: grade answer.json against S1
  D-->>C: success.* + reads.* (S3), evidence S2
```

### Analysis

```mermaid
flowchart LR
  OUT[(outcomes)] --> S[candler show --evaluator reads@v JSON]
  RUNS[analyze --table runs] --> X
  S --> X[battery/export.py → S5 + manifest]
  X --> CHK[study_contract.py check → RESULT=OK]
  CHK --> E[estimators: cluster bootstrap BCa,<br/>stratified permutation, NI, gatekeeping]
  E --> P[pattern table + 4 figures]
  AN[analyze CMH / permutation, Holm] --> XC[cross-check table]
  E --> XC
```

## Efficiency choices made up front

| Hot spot | Naive version (refused) | Chosen | Budget |
|---|---|---|---|
| Matching output lines to pool files | Rescan every pool file per call | Hash each output line once, look it up in `lines.sqlite` (indexed), and walk candidate runs in order | ≤ 50 ms per call on the full pool |
| Opening the line index | Load per call | Open once per evaluate request, read-only | — |
| Bash parsing | A regex tokenizer per tool | One tree-sitter parse per command | — |
| Classifier | One request per call, unbounded | Residue only; batched; ≤ 4 in flight with backoff on 429; cached on disk by sha256 under the store's scratch-free cache directory, named in the kit | Share of calls reported per arm |
| Bootstrap | Python loop over B × questions | Index arrays drawn once (B × 24), sums by `numpy` `bincount` per arm | Real battery < 30 s; 2,000 sims × 6 scenarios < 30 min on 4 cores |
| Simulations | One process per scenario, each rebuilding the battery | One process pool of ≤ 4, battery imported once | ≤ 4 cores, the machine is shared |
| Rust builds | A target directory per agent | One shared `CARGO_TARGET_DIR`; Docker builds of colgrep run one after the other on one cache volume | One cache volume, removed at close |
| Image size | Pool and index copied per cell | Pool and index baked into the arm's image once and reused by every cell | 2 images |

## What stays study-local, and what goes upstream

- **Study-local.** Everything lives under `__reports__/colgrep-md-sections/`, following the diet
  precedent:
  - `kit/`: pool, questions, treatment, plug-ins, package, experiment and suite
  - `battery/`
  - the reports
- **Never patched by a study leaf.** A gap in Candler (A4, A5, or any new one) is written in
  `dogfood-log.md` with its path and line. It becomes a Candler change only with Eliott's yes,
  as its own roadmap.
- **The stale comment** in the diet kit, which says the treatment factor is refused, goes to the
  dogfood log. It is not edited here.

## Alternatives considered

| Alternative | Why not |
|---|---|
| Post-process traces outside Candler | Leaves counts outside the store with no evidence trail, and tests nothing of Candler's evaluator path. Dogfooding is one of the two deliverables |
| One plug-in, everything probabilistic | Marks deterministic counts as probabilistic and makes success gates unusable: a probability is refused on gate and quality outcomes |
| Classifier for every call | Non-deterministic where a table is exact. It costs calls and makes the reads depend on a model that could be swapped |
| Counting reads from the command, not the output | Cannot tell `cat f \| grep x` from `cat f`, nor a truncated `Read` from a whole one |
| Battery in R, or a GLMM as primary | A second language and toolchain for one script. A GLMM gives a conditional rate ratio, not the ratio of means the claim is about. It stays as sensitivity |
| Patch `analyze` to test counts | Out of scope for a study, and Eliott decides Candler changes |

## Risks and mitigations

| Risk | Probe or leaf | Mitigation |
|---|---|---|
| P1: `request.treatment` as a factor is refused at resolve, or its TOML syntax is unknown | `probe_candler` | Fallback: one image with both builds, and an identical-shape `SessionStart` hook level that links the arm's binary and index |
| P2: `prior[]` does not carry evidence notes | `probe_candler` | One probabilistic plug-in; success gates move to a third, deterministic plug-in |
| P3: a count cannot be a weight (num ≤ den, weight must fit status) | `probe_candler` | Counts stay `counts` values. The battery is their only test, and the gap goes to the dogfood log |
| P4: `candler show` JSON lacks the value or the run key | `probe_candler` | `inspect` reads records per run (`inspect.rs::records_of`). Otherwise the store's outcome files are read per `outcome-record.md` |
| P5: the `raw` frame does not hold the tool result text for Bash or Read | `probe_candler` | Stop and report. Without output text the read count cannot be done |
| P6: RiVault cache returns copies | `probe_cache` | `no-cache` body field, header, or nonce hook. If none works, stop and ask |
| P7: prebuilt index unreachable under a fresh HOME | `build_binaries` + `probe_candler` | Data-dir override, else the identical hook copies the index into HOME, timed |
| P8: a model cannot complete a tool loop | `probe_candler` | Dropped and reported, never replaced |
| P9: duplicated helpers across leaves | every verifier; integration review | colgrep near-duplicate search over the merged tree at each level |
| P10: the key leaks through the evaluator environment (A5) | `experiment_kit` verifier | Exported only in the evaluate shell. The plug-ins read it through `rivault.load_config()` and never log it |

## Roadmap recommendation

The roadmap at `__roadmap__/colgrep_md_sections/` stands as approved, with these assignments from
this report:

- `corpus_questions` owns S1 and S4.
- `battery_known_truth` owns S5, `export.py`, the estimators, the simulator and the figures. It
  codes `export.py` against S3 and the `candler show` JSON as the probe reports it.
- `experiment_kit` owns the package, both plug-ins, the treatment and the experiment and suite
  files, and codes against S1–S4.
- `probe_candler` answers P1–P5 and P7–P8, and writes each answer into `dogfood-log.md` and its
  own leaf report.
- `probe_cache` answers P6.
- `build_binaries` answers P7's index-location half.

**Ordering.** L1 leaves code against S1–S5 as written here. If a probe answer changes a schema,
the coordinator amends this report (`v1`) before L2 starts.
