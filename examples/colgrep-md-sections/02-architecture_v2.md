# Architecture: the colgrep markdown-sections study (v2)

## Executive summary

**What v2 is.** v2 replaces [`01-architecture_v1.md`](01-architecture_v1.md) as the reference that
`assemble/experiment_kit` and every later leaf code against. The five L1 leaves are done, and each
answered something v1 had to assume. v2 writes their answers into the schemas.

**What v2 does not repeat.** These v1 sections stand unchanged, and v2 points to them:
- §What exists and is reused;
- §Efficiency choices made up front;
- §What stays study-local;
- §Alternatives considered.

v2 restates in full every section a leaf codes against: the adjustments table, the homes, S1–S5,
the flows and the risks. An implementer therefore reads v2, and not v1 plus a diff.

**The arms** are unchanged:
- `colgrep-base` is stock 1.8.5 (lightonai/next-plaid c6c091d);
- `colgrep-with-md-matches` is fork `1.8.5+cs.1` (CrackingShells/next-plaid
  `install/markdown-sections`, 7f1e855).

**What the L1 leaves changed, in one line each:**

| Leaf | What it settled | Where it lands |
|---|---|---|
| `probe_candler` | Where call inputs, raw output, metadata, evaluator inputs and the arm really are; how a uv plug-in must be laid out | A2, A6, A7, S3, S5, flows |
| `probe_cache` | RiVault copies identical Claude Code requests. A `SessionStart` nonce hook is the only control Claude Code can carry | K1, P6 closed |
| `build_binaries` | A read-only index fails, so the index is copied into a writable data dir at start. The index must sit at the same absolute path. ORT and the encoder are baked into the image | K2, P7 closed |
| `corpus_questions` | 24 questions, 690 pool files, and a grading rule hardened over three verifier rounds | S1 v2, S4, K3 |
| `battery_known_truth` | BCa on 24 clusters over-rejects under H0, so a replacement interval is chosen on known truth before any data | §Battery interval |

## Where the plan meets Candler's real surface (A1–A8, revised)

The rows marked **revised** changed because of `probe_candler`. Each correction cites its section
of [`leaves/probe_candler_v0.md`](leaves/probe_candler_v0.md) §Schema impact (rows 1–8).

| # | Candler's surface (verified at df2fbd27, `candler 0.20.0`) | Decision |
|---|---|---|
| A1 | An evaluator cannot attach a file. Evidence is `{ref?, note?}`, and scratch is removed after each request | One evidence entry per read event: `ref = event:<session>#<seq>`, with `note` = the S2 row. `rec.session.root` gives the session |
| A2 **revised** | Every tool's input is in `trace.jsonl` at `event.ext.input` (Read: `file_path`, `offset`, `limit`; Bash: `command`). Output text exists only in `raw/stdout.jsonl.gz`, where the frame `n` of a `raw_ref` is line `n + 1`. Read output is `N<TAB>text`, and its `tool_use_result.file` holds `startLine`, `numLines` and `totalLines` | `trace_calls` takes inputs from the trace and output from `raw`, and pairs a call with its result by `span`. v1 named `agent_stream.jsonl.gz`, which is wrong |
| A3 | The `describe` kind is per plug-in | Two plug-ins, `tool_roles` (probabilistic) and `reads` (deterministic), over one shared study package |
| A4 | `analyze` tests only status and weight. `inspect <run>` prints every outcome's value, weight, evidence and request in 0.02–0.03 s | The battery joins the `analyze` runs with one `inspect` per run. Counts are tested only by the battery |
| A5 | Only `CANDLER_STORE_ROOT` is stripped from the evaluator environment. `CANDLER_STORE` and the key variable are visible exactly when the evaluate shell exports them | The key is exported only in the evaluate shell. The kit never relies on the store being hidden. The missing allowlist is in the dogfood log |
| A6 **revised** | A uv plug-in's `project` must be a subdirectory of the plug-in dir (a `..` segment is refused). The `lock` is relative to the plug-in dir, and the command runs in the **project** dir, contrary to `plugin-manifest.md:63` | Each plug-in dir holds a thin `env/` uv project with its own `pyproject.toml` and `uv.lock`, depending by path on the shared `kit/colgrep_study/` package. The entry module is found through `PYTHONPATH=..`. This is the shape the probe ran. A symlinked `env/` is untested and not used |
| A7 **revised** | `needs.metadata` takes exact manifest value paths only: `"prompt.values"` arrives as `{"question": "<id>"}`, and `"prompt.values.question"` is refused (`evaluation.metadata_missing`). Evaluator inputs arrive as directories `<workspace>/inputs/<kind>/`, one per `kind`, with file names kept | `reads` declares `needs.metadata = ["prompt.values"]` and reads `["prompt.values"]["question"]`. One input `kind = "study"` holds `manifest.json`, `lines.sqlite` and `questions.toml`; the plug-in opens `Path(ref["path"]) / <name>` |
| A8 | The evaluator slots run in parallel | The classifier cache is under `$COLGREP_STUDY_CACHE`, outside the store. Files are named by sha256 and written with an atomic rename, and a 4-slot file-lock semaphore holds across processes |

## Kit requirements the L1 leaves added (K1–K4)

These are binding on `experiment_kit`. Each states what must be identical in both arms, because
identity across arms is the exchangeability argument.

| # | Requirement | Source |
|---|---|---|
| K1 | **Cache control.** The `SessionStart` nonce hook in `kit/cache/experiment.fragment.toml` goes into `[fixed]`. All Claude Code hooks (the nonce hook and colgrep's `--install-claude-code` hooks) are merged into one `hooks.claude-code` settings-and-files table, because a second table is refused as `experiment.path_overlap`. The grader and the reads counter ignore the `run-nonce:` context, which sits in the session start and not in tool output. The dry run checks the hook on the pinned 2.1.311; the probe ran the host's 2.1.316 | [`leaves/probe_cache_v0.md`](leaves/probe_cache_v0.md) |
| K2 | **Index and runtime.** Each arm's index is built at `/srv/corpus`, the path the runs use. The image bakes the index, and a start step copies it into a writable `COLGREP_DATA_DIR` (`<dir>/indices`, with `config.json` read from the parent), in 31 ms (base) and 64 ms (md). ORT 1.23.0 (`libonnxruntime.so`, from the `colgrep-study-hf` volume) and the LateOn-Code-edge encoder are baked in, with `ORT_DYLIB_PATH` set, so nothing is downloaded at run time. Only files under the tagged `docker/` context vary by arm; the Dockerfile cannot | [`leaves/build_binaries_v0.md`](leaves/build_binaries_v0.md); `probe_candler` §Schema impact |
| K3 | **Answer prompt.** The prompt tells the agent to write the value alone, with its unit if any, in `answer`. The text is identical in both arms. The S1 rule grades the first stated value, so this sentence is part of the instrument | `corpus_questions` round 2 |
| K4 | **Model record.** Candler stores aliases only, so the output of `rv_models.py` (its date and the five alias lines) is saved beside the dry run and beside the full run. The reports name each model by its real name | `probe_candler` verifier |

**Unit counts.** `kit/binaries.json` counts the units on a provisional pool of 588 files. The kit
re-counts them on the real 690-file pool and drops the `"pool": "provisional"` mark.

**Open for Eliott and for the report.** The fork's `--json` output gives a section hit `line = 1`
and `end_line` = the file length, while its text output gives the true span. It is not yet known
which form agents see through the hooks. The dry run records it. This bears on how a section hit
looks to the agent, not on the counting, which works from output text.

## One home per piece (revised rows only; the rest stand as in v1)

| State or code | Home | Change from v1 |
|---|---|---|
| Pool files, manifest, line index | `kit/pool/{manifest.json,lines.sqlite,files/}`, built by `kit/pool/build_pool.py` | `lines.sqlite` (30 MB) and `files/` (8 MB) are git-ignored and kept |
| Line hashing | `build_pool.split_lines` and `build_pool.line_hash` (the first 16 hex characters of the sha256 of the right-stripped line) | `align` imports them, and recomputes no hash of its own. The table is `"distinct"`, quoted in SQL |
| Grading rule | `kit/check_questions.py`: `answer_matches()`, `hedged()`, `normalise()` | `colgrep_study.grade` imports these. One rule, no copy |
| Uv environments | `kit/plugins/<name>/env/` ×2, both depending by path on `kit/colgrep_study/` | Replaces v1's single project named by both manifests (A6) |
| Arm of a run | `<store>/runs/<run>/manifest.json`, `comparable.treatment.tag` | New: neither `analyze` nor `inspect` carries the arm |
| Model mapping | `rv_models.py` output saved beside each run batch | New (K4) |
| Cache control | `kit/cache/experiment.fragment.toml`, merged into the one hooks table | New (K1) |
| Battery interval | `battery/estimators.py`, chosen by the rule in §Battery interval | Replaces v1's BCa as the primary |

## Interfaces (written once, coded against)

A change to any schema goes through the coordinator, and every leaf that reads it is told.

### S1 question key, v2 (`kit/questions.toml`)

```toml
[[question]]
id = "paper-deep-01"          # <source>-<deep|shallow|code>-<nn>: factor level and join key
source = "paper"              # paper | report | code
stratum = "deep_md"           # deep_md | shallow_md | code_answer
prompt = "..."                # the question; the kit appends the K3 answer sentence
answer_variants = ["10.4"]    # the key; its kind (number, hex, date, word) sets the rule
answer_tokens_start = 7373    # LateOn token offset of the passage start
anchors = ["haiku", "v2h"]    # terms that locate the passage, for the duplicate scan
[[question.gold]]             # a LIST: every accepted (path, range); report-deep-06 has 8
path = "paper/....md"
lines = "665-666"
[[question.excluded]]         # optional: a key-bearing line shown not to answer
path = "..."
lines = "..."
reason = "..."
```

**The grading rule.** `answer_matches(answer, variants)` takes the first value in the answer of the
key's kind:
- **Number.** A token of digits, dots and commas not glued to a letter or a digit.
  - A token with two or more dots is a version string and is skipped.
  - A comma is a thousands separator only before exactly 3 digits.
  - A hyphenated identifier that starts with a letter (`claude-haiku-4-5`) is blanked first, so
    a model name is not read as a number.
  - The value is compared at the key's precision, so `85.4` matches `85`. A unit tail is allowed.
    There is no unit conversion.
- **Hex.** The first hex token at least as long as the key, with the key as its prefix (a
  longer hash of the same commit matches).
- **Date.** The first textual or ISO date, read as YYYY-MM-DD; "Sept" is accepted. Numeric
  slash dates are refused as ambiguous.
- **Word.** Word-boundary containment after `normalise` (casefold, strip, collapse whitespace).

`hedged()` flags an answer that states a second, different value of the same kind. It is stored
as a descriptive outcome and never changes the grade. The v1 field `distractors` is gone.

**The screens `check_questions.py` runs.** All of them pass on the 24 questions, with 0 failures:
- every gold range exists and holds the key;
- **paraphrase:** no 4-word window of the prompt appears in the pool;
- **rare words:** a prompt word of at least 3 characters found on at most 6 pool lines, or an
  adjacent non-stopword pair found on at most 3 lines, must lie on a gold line;
- **duplicate scan:** every key-bearing line in an anchor's scope is gold or excluded. The scope
  is the anchor's markdown section, capped at ±100 lines, or ±10 lines in code;
- **depth purity:** every deep gold range starts past token 2,048;
- **code stratum:** no `.md` gold.

**Memorisation screen.** Each of the 5 models answered the 24 questions with no tools, through a
cache-busted request, and got 0 of 120 right.

### S2 read-event evidence note (unchanged)

```json
{"call":"event:<session>#<seq>","tool":"bash","stage":"sed","role":"read",
 "src":"table","path":"report/x.md","kind":"md","lines":40,"chars":2311,
 "coverage":0.18,"extent":"partial","asked":"120-160"}
```

### S3 outcome names (revised: one outcome added)

The v1 table stands, with one row added:

| Expectation id | Plug-in | Role | Status | Value kind |
|---|---|---|---|---|
| `success.hedged` | reads | descriptive | always `pass` | `counts` `{hedged: 0 \| 1}` |

The values are the record shapes `inspect` prints: `{"kind":"counts","counts":{…}}` and
`{"kind":"fraction","num":…,"den":…}`. `weight` is present only when it was given.

### S4 pool manifest (unchanged schema, real numbers)

690 files across `paper`, `report` and `code`. The shape is as in v1. The three files reach the
evaluators as the one input `kind = "study"` (A7).

### S5 study-contract dataset (revised sources)

- **Grain:** one row per run. **Manifest:** `unit = "question"`.
- **Runs.** `candler analyze --evaluator <name@ver>` with its default JSON record, key `runs`, whose
  rows hold `run`, `cell`, `integrity`, `comparable` and `measured`. There is no `--format json`,
  and `--table runs` is CSV only.
- **Outcomes.** One `candler inspect <run>` per run. `outcomes[]` lists every request's records,
  newest request first, so the export takes the first record per (`evaluator`, `expectation`).
- **Arm.** `comparable.treatment.tag` from `<store>/runs/<run>/manifest.json`.
- **One experiment per store.** `analyze --experiment` is refused when one evaluator graded runs
  of several experiments. The dry run and the full run therefore use separate stores.
- **Columns** as in v1, plus `hedged`.

## Key flows (revised)

### Per-run evaluation

```mermaid
sequenceDiagram
  participant C as candler evaluate
  participant R as tool_roles
  participant RV as RiVault classifier
  participant D as reads
  C->>R: evaluate(trace.jsonl, raw/stdout.jsonl.gz)
  R->>R: trace_calls: inputs from event.ext.input,<br/>output from raw frame n+1, paired by span
  R->>RV: residue only, ≤ 4 in flight across processes, cached by sha256
  R-->>C: roles.labels (pass; one note per call)
  C->>D: evaluate(trace, raw, inputs/study/, metadata["prompt.values"], prior=[roles.labels])
  D->>D: trace_calls → align (build_pool hashes, lines.sqlite) → read events
  D->>D: grade answer.json with check_questions.answer_matches
  D-->>C: success.* + reads.* (S3), evidence S2
```

### Analysis

```mermaid
flowchart LR
  RUNS["analyze --evaluator … JSON: runs[]"] --> X
  MAN["runs/&lt;run&gt;/manifest.json: treatment.tag"] --> X
  INS["inspect &lt;run&gt; × N, ≤ 4 processes:<br/>first record per expectation"] --> X[battery/export.py → S5]
  X --> CHK[study_contract.py check → RESULT=OK]
  CHK --> E[derive → estimators: the chosen interval,<br/>gatekeeping, pattern row]
  E --> P[pattern table + 4 figures]
  AN[analyze CMH on gates, Holm] --> XC[cross-check table]
  E --> XC
```

## Battery interval

**Why v1's choice falls.** The plan named BCa on the log ratio as LightOn's interval. On known
truth with 24 question clusters it over-rejects under H0:
- the H0 rejection rates are Q1 8.5 %, Q3 10.3 %, Q4 11.2 % and Q5 8.4 %;
- coverage is 87–93 %, and 81 % for Q6.

The df = 23 geometric-mean t holds the rate but misses 93 % coverage in two scenarios, and it does
not estimate a ratio of means.

**The rule, fixed before any run.** The primary interval is the first of these candidates that
passes both gates for every one of Q1–Q5, under H0 and under each SESOI:
1. jackknife-t on the log ratio of arm means (on the RD for Q2 and Q6; one-sided 90 % for NI), with
   df = n_q − 1;
2. a studentised cluster bootstrap-t, with a delta-method SE per replicate.

The two gates are:
- the 95 % Monte Carlo interval of the H0 rate contains 0.05;
- coverage is at least 93 %.

Q6 has df = 3 and is judged separately, as a safety signal. If no candidate passes, the best one is
reported and the study stops for Eliott. The geometric-mean t stays as a sensitivity analysis, and
BCa is reported labelled "LightOn's interval".

**Decided at the dry-run gate, by Eliott:**
- **Gatekeeping:** Q3 is tested only if Q1 ∧ Q2-NI rejected, then Q4, then Q5. This is the
  coordinator's reading of the plan.
- **The permutation p:** it is anti-conservative (15–26 % under H0), so it is labelled a sharp-null
  p and used only as a description.

**Result (merged 067754d2).** Neither candidate passed both gates, so the primary is
**jackknife-t**, the better of the two. bt missed three coverage cells, jt one. The numbers are
from 2,000 simulations under H0 at 24 questions, with 95 % MC intervals, in
[`leaves/battery_known_truth_v0.md`](leaves/battery_known_truth_v0.md):

| | Q1 | Q3 | Q4 | Q5 | Q2 | Q6 |
|---|---|---|---|---|---|---|
| Raw H0 rejection, % | 5.9 [4.9, 7.0] | 6.6 [5.6, 7.8] | 6.0 [5.1, 7.2] | 6.1 [5.1, 7.2] | — | — |
| H0 coverage, % | 94.1 | 93.4 | 94.0 | 93.9 | 94.3 | 97.0 |
| MDE at 80 % power, 24 q | 0.794 | 0.803 | 0.811 | 0.755 | NI: +4.1 pp | not reached |
| MDE at 80 % power, 36 q | 0.838 | 0.818 | 0.821 | 0.801 | NI: +2.3 pp | not reached |

- **Coverage over H0 and every SESOI scenario** is 92.8–95.9 %. The one cell below 93 % is Q3
  under `sesoi_q4`.
- **Power at the SESOI** (`sesoi_all`):
  - Q1 has 60 % power, and the benefit conjunction 24 %.
  - Gated, Q3–Q5 almost never run (Q3 9.7 %).
  - Under H0, the gated Q3–Q5 rates are below 0.1 %.
- **Reading the NI MDE.** It is the true RD at which non-inferiority at −5 pp is shown with 80 %
  power. At a true RD of 0, about 59 % of datasets read "inconclusive on safety".

These are the decisions for Eliott at the dry-run gate (P13, P14).

## Risks and mitigations (revised)

| Risk | Status |
|---|---|
| P1 treatment factor | **closed**: `request.treatment` resolves to 2 cells |
| P2 `prior[]` evidence, P3 count as weight | closed in v1 |
| P4 `inspect` fields and speed | **closed**: every field is present, at 0.02–0.03 s per call |
| P5 tool-result text | **closed**: the text is in `raw/stdout.jsonl.gz` (A2) |
| P6 RiVault cache | **closed**: the nonce hook (K1). The dry run re-checks it on 2.1.311 |
| P7 read-only index | **closed**: the index is copied into a writable data dir (K2) |
| P8 a model's tool loop | **closed**: all 5 completed one |
| P9 duplicated helpers | open: checked at every integration review. v2 names one home each for line hashing and grading |
| P10 the key leaking (A5) | open: checked by the `experiment_kit` verifier |
| P11 uv, inputs, metadata | **closed with corrections** (A6, A7) |
| P12 a dirty kit | open: commit before every `evaluate` |
| P13 BCa under-coverage | new: §Battery interval |
| P14 Q2 NI power | new: Q2-NI at −5 pp is the bottleneck (SE about 3.1 pp). The power of the conjunction at its SESOI is low. The lever is 36 questions, Eliott's call at the dry-run gate |
| P15 section-hit spans in `--json` | new, open: which output agents see is recorded in the dry run |

## Changes from v1

| Source | Change in v2 |
|---|---|
| `probe_candler` rows 1, 3, 4 | A2: inputs from the trace and output from `raw/stdout.jsonl.gz`. A6: a thin `env/` per plug-in. A7: `inputs/<kind>/` directories |
| `probe_candler` row 2 | A7 and S1: `needs.metadata = ["prompt.values"]` |
| `probe_candler` rows 5, 6, 8 | S5: the `analyze` JSON default, the arm from the run manifest, the first record per expectation, one experiment per store |
| `probe_candler` row 7 | A5: the reason corrected; the decision is unchanged |
| `probe_cache` | K1; P6 closed |
| `build_binaries` | K2; P7 closed; the unit counts are re-read on the real pool |
| `corpus_questions` | S1 v2 (the grading rule, `anchors`, `excluded`; `distractors` dropped); K3; one home each for hashing and grading; `success.hedged` in S3 |
| `battery_known_truth` | §Battery interval replaces BCa as the primary; P13 and P14 |
| Roadmap text | `probe_candler` Step 2 names `agent_stream.jsonl.gz`. The roadmap is not edited, and v2 is the correction of record |
