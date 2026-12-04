# Analysis plan: markdown sections in colgrep

This is the living analysis plan of the study. It holds the design that the battery
(`battery/estimators.py`) runs, on simulated data and then on the real data. It changes only
through the evolution log at the end.

- **Architecture:** [`01-architecture_v1.md`](01-architecture_v1.md).
- **Approved planning record:** revision 4 of the coordinator's plan, approved by Eliott on
  2026-12-03.

## Research question and hypotheses

**Research question.** Does section-level markdown indexing (fork `1.8.5+cs.1`, level
`colgrep-with-md-matches`) change how Claude Code agents with colgrep read a mixed document pool,
what it costs, and whether they answer correctly, compared with stock 1.8.5 (`colgrep-base`)?

**Eliott's expectation.** Fewer whole-file reads with sections. It has been observed, never
measured.

| Q | Estimand (with-md-matches vs base) | H0 | H1 | Sides, and why | SESOI or margin | Role |
|---|---|---|---|---|---|---|
| Q1 reads | Ratio of mean `file_reads` per run | ratio = 1 | ratio ≠ 1 | Two-sided: more reads would be harm, and is reported as such | 0.85 | primary |
| Q2 success | Risk difference in `answer_correct`, the mean over blocks | RD ≤ −5 pp | RD > −5 pp | One-sided non-inferiority; plus a two-sided superiority check | −5 pp | primary |
| Q3 tokens | Ratio of mean input + output tokens | = 1 | ≠ 1 | Two-sided | 0.90 | secondary, gated |
| Q4 md volume | Ratio of mean `md_chars_read` | = 1 | ≠ 1 | Two-sided | 0.90 | secondary, gated |
| Q5 whole-md reads | Ratio of mean `whole_md_reads` | = 1 | ≠ 1 | Two-sided | 0.90 | secondary, gated |
| Q6 displacement | RD in `answer_correct` on code-answer questions | RD ≤ −10 pp | RD > −10 pp | Non-inferiority | −10 pp | safety signal, MDE reported |
| Q7 mechanism | The Q1 ratio in deep md over the Q1 ratio in the negative controls | — | — | Two-sided, shown with its CI | none | pre-specified pattern |

**Derived measures.** All are computed in the battery from the stored primitives (architecture
S3), never stored twice:

| Measure | Computed as |
|---|---|
| `file_reads` | the sum of `reads.events` |
| `whole_md_reads` | the sum of `reads.events.*.md.whole` |
| `md_chars_read` | `reads.shown_chars.read.md` |
| `read_tool_reads` | the sum of `reads.events.read_tool.*` (LightOn's measure; a Q1 sensitivity analysis) |

**Descriptive measures,** outside the family, each reported with its interval:
- turns, wall time, search ops
- the cache-aware total, with weights 1 / 5 / 1.25 / 0.1 as price ratios
- `file_f1`, `line_jaccard`, `located_file`
- the per-source and per-model splits

## From the questions to the battery

- **Benefit** is Q1 (CI wholly below 0.85, or below 1 and reaching into the band) combined with
  Q2 (non-inferior). It is an intersection–union test, so it needs no correction, and power is
  sized for the conjunction.
- **Q3 → Q4 → Q5** form a fixed sequence. Each is tested only if the one before it rejected, so
  they spend no extra alpha.

**Pattern of outcomes:**

| Q2 success | Q1 reads (ratio CI) | Reading |
|---|---|---|
| Non-inferior (90 % LB > −5) | Wholly below 0.85 | **Benefit:** fewer reads at no loss |
| Non-inferior | Below 1, reaching into [0.85, 1) | Fewer reads, possibly below the SESOI: a small benefit |
| Non-inferior | 90 % CI inside [0.85, 1/0.85] | **Evidence against:** sections do not change reading |
| Non-inferior | Wholly above 1 | **Damage** on consumption |
| Superior (95 % LB > 0) | Any | Success benefit; reads read as in the rows above |
| Inferior (95 % UB < 0) | Any | **Damage** |
| Neither shown | Any | **Inconclusive** on safety; reads reported |
| Any | Spans 1 and a SESOI line | Reads **inconclusive** |

**Modifiers:**
- **Reads down but tokens up** (Q3 CI wholly above 1): reported as a trade-off.
- **Code-answer RD 95 % UB < 0:** the verdict becomes "benefit for docs, damage for code".
- **Overall benefit with no deep-md effect** (Q7): the mechanism is flagged as unexplained.

## Test choices, alternatives, fallbacks

| Q | Chosen | Alternatives ruled out | Fallback |
|---|---|---|---|
| Q1, Q3–Q5 | Paired cluster bootstrap over questions: resample questions with all their blocks and runs, B = 10,000, BCa on the log ratio of arm means. A stratified within-block permutation p-value is reported beside it | Wilcoxon signed-rank on block differences: tests location or symmetry, not a ratio of means, and the blocks share questions. t-test on log counts: zeros, and the geometric mean is not the cost estimand | t interval over question-level log ratios, df = 23 |
| Q2, Q6 | The same bootstrap on the risk difference: the 90 % LB against the margin for NI, the 95 % CI for superiority | CMH: an odds-ratio scale, no margin (kept as Candler's cross-check). Logistic GLMM: a conditional-OR scale, and separation in all-pass blocks | Question-level RD, t interval with df = 23 |
| Sensitivity | NB GLMM with a random effect for question and fixed effects for model: a conditional rate ratio | — | — |
| Cross-check | Candler `analyze`: Holm-adjusted CMH on the gates, and permutation + BCa on the weighted outcomes | — | Any disagreement with the battery is stated |

## Validity conditions and their evidence

| Condition | Protects | Evidence | Status |
|---|---|---|---|
| Questions are independent units | The cluster bootstrap's resampling unit | Argument: questions are drawn per stratum by fixed rules before data | argued |
| Exchangeability within a block | The permutation p and the pairing | Argument: the images differ only in the binary and its index, and the cell order is shuffled per replicate round (`runner/order.rs`). Check: the dry-run replicate pair differs once the cache is busted | pending dry run |
| Bootstrap coverage with 24 clusters | The interval's 95 % | Known-truth run: coverage ≥ 93 % in every scenario | pending |
| No ceiling collapse | Power on Q2 | Known-truth scenario at ceiling | pending |
| The counting is correct | Q1, Q4, Q5 | Guards seen failing under injected bugs. A 200-call blind sample: κ ≥ 0.8 for read vs not, extent agreement ≥ 95 % | pending dry run |

## Protocol and cohort

- **Unit and blocks:**
  - The unit is the question (24, fixed by stratum).
  - Blocks are model × question: 5 × 24 = 120.
  - Each block holds both arms × 3 replicates, which gives 720 runs.
- **Models:** 5 fixed blocks. The inference is conditional on these 5.
  - Qwen/Qwen3.8-27B
  - google/gemma-4-26B-A4B-it
  - deepseek-ai/DeepSeek-V4-Flash
  - nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B
  - XiaomiMiMo/MiMo-V2.6-Pro-RL
- **Strata:**

  | Source | Deep md | Shallow md | Answer in code |
  |---|---|---|---|
  | paper | 6 | 2 | – |
  | report | 6 | 2 | – |
  | code | 2 | 2 | 4 |

  - "Deep" means the passage starts past LateOn token 2,048.
  - Deep md is the positive control. Shallow md and code-answer questions are the negative
    controls.
- **Inclusion:**
  - a paraphrased prompt with no unique literal string;
  - a short keyed answer;
  - complete gold, versioned duplicates included.
- **Exclusion:** the memorisation screen (all 5 models fail with no tools, cache busted), the
  uniqueness screen and adversarial verification.
- **Randomisation:** Candler's per-round shuffle.
- **Blinding:** automatic readout, so blind by construction. The classifier never sees a colgrep
  call or the arm.
- **Caps:** 40 turns and 900 s, set as safety caps from the dry run. Capped runs are counted per
  arm, and a capped run with no answer is graded incorrect.

## Sample size, budget, assumptions

**n is fixed by the budget:** 720 runs overnight, `max_parallel` 4. The plan reports the MDE at
80 % power.

| Assumption | Value | Source | Agreed by |
|---|---|---|---|
| SESOIs and margins | as in the table above | Eliott | Eliott, 2026-12-03 |
| SE of a token ratio | about 4 points | LightOn HF post: 24.6 % [16, 32] at 52 questions × 3 runs | literature; to be replaced by the dry-run upper confidence limit |
| Per-question spread | — | dry run | pending |
| Attrition (invalid runs) | — | dry run | pending |

If the MDE exceeds a SESOI, the lever is more questions (24 → 36). Otherwise that question is
labelled exploratory. Eliott decides at the dry-run gate.

## Known-truth run

**Generator.** It is not the analysis model: lognormal–Poisson mixtures with zero inflation,
question effects and heavy tails, written in the S5 shape.

**Scenarios:**
- H0
- each SESOI
- an effect in one model only
- displacement on code questions only
- success at ceiling

**Size.** 2,000 simulations per scenario, which gives a Monte Carlo SE of about 0.5 points at 5 %.

**Read off:**
- the false-positive rate
- power, and from it the MDE
- coverage
- the frequency of each row of the pattern table

**Gate:**
- the false-positive rate is within Monte Carlo error of 5 %;
- coverage is at least 93 %;
- every dataset prints `RESULT=OK`.

## Study contract

- `battery/contract/manifest.json` and `battery/contract/dictionary.json`, with
  `unit = "question"`.
- Every dataset, simulated or real, passes
  `uv run <designing-tests>/scripts/study_contract.py check` before it is analysed.
- `compare` confirms the simulated and the real manifests are swappable.

## Planned figures

All four are first rendered on the H0 and SESOI simulations.

1. A forest of ratios (Q1, Q3–Q5, turns, wall time, search ops) with SESOI bands.
2. The success RD with the margin line.
3. Per-stratum and per-model forests.
4. A paired dot plot per question, showing every unit.

Every pre-specified outcome is shown, nulls included.

## Probes (exploratory, labelled wherever they appear)

| Probe | Decision it feeds |
|---|---|
| Dry-run variance per question | MDE; whether to widen to 36 questions |
| Per-source and per-model splits | none (descriptive) |
| Classifier share of calls per arm | whether the read count rests on the table |

## Evolution log

| Date | Stage | Change | Reason | Agreed by | Effect on claim |
|---|---|---|---|---|---|
| 2026-12-03 | before any data | SESOIs and margins fixed: Q1 0.85; Q2 NI −5 pp; Q3 0.90; Q4 0.90; Q5 0.90; Q6 NI −10 pp. Q4 and Q5 were proposed at 0.85 and set to 0.90 | Eliott judged a 10 % change in md volume and in whole-md reads worth detecting | Eliott | All of Q1–Q6 stay confirmatory |
| 2026-12-03 | before any data | located_file, file_f1 and line_jaccard restored to cited locations per the approved plan; the v1/v2 S3 drift to read-based paths found by the kit verifier | The plan grades the locations the agent cites against gold; the S3 text of v1/v2 had slid to the paths the agent read, which differ by arm (Q1 and Q5 count reads) | the kit verifier, ruled by the coordinator | None: no data existed, so no claim moved |
| 2026-12-03 | before any data | An unnamed file counts as shown only when 3 distinctive lines (unique in the pool) agree on one offset into it; kept rather than "3 consecutive lines" | Agents see cut outputs (`head`, `sed` ranges, truncation), so anchors are rarely consecutive; three lines at one offset are not a coincidence. Coverage is shown non-blank lines over the manifest's `nonblank` | the kit verifier, ruled by the coordinator | None: no data existed, so no claim moved |
| 2026-12-03 | dry run | Read counting, four rulings. (1) The κ gate is read on events (a pool-file read), the like-for-like comparison with the labeller's `is_read`; role κ stays descriptive and the 13 `answer.json` and non-pool reads are no rule change. (2) A redirect of fd 2 or to `/dev/null` no longer hides a pipeline stage from the role table (`grep x f 2>/dev/null \| head`, `cd d && cmd 2>&1 \| head`). (3) A formatter space after a line-number prefix (`printf "%d: %s"`) is consumed only when the index shows the lines then match; indented pool lines still align after `grep -n` and `cat -n`. (4) The `cat -A/-e/-t/-v/-E/-T` family is decoded exactly before alignment. `grep -l \| wc -l` is unchanged | The blind comparison of 200 calls found three undercounted read events and 73 of 81 classifier calls that the table could label | the coordinator, under the adjudication clause of the plan; to be shown to Eliott at the gate | Fixes A to C raise the read events of the dry slices (119 to 123 and 114 to 118) and cut the classified calls (92 to 11 of 782 and 57 to 11 of 830). No data of the study existed, so no claim moved |
| 2026-12-03 | dry run | The 40-turn cap stays. A run ends in one of four categories, taken from the answer file and Claude Code's own result subtype (`error_max_turns`): `submitted`, `capped_submitted`, `capped_fallback`, `other_no_answer`. For `capped_fallback` the pool files with at least one read event are the submission, as in the LightOn harness (arXiv 2610.05099, section Agent harness): `located_file` and `file_f1` are computed from them, `line_jaccard` cites no lines and scores zero, `answer_correct` fails | Eliott's decision of 2026-12-03: a capped run is an outcome of the arm, not a defect to size away, and the harness of the benchmark guarantees a scorable output | Eliott | Changes `located_file`, `file_f1` and `line_jaccard` for capped runs with no answer file only; `answer_correct` is unchanged (a capped run without an answer was already incorrect) |
| 2026-12-03 | dry run | The design moves to 48 questions (24 new ones, the same strata doubled). Q1 and Q2 are the co-primary claim. Q3, Q4 and Q5 become descriptive: estimates with intervals and no claim, so the gated sequence of Q3 to Q5 is no longer a claim. Q6 stays a descriptive safety signal. No SESOI and no estimator changes | The MDE table of the dry run (`leaves/dry_run_v0.md` §MDE and §Sweep over question counts): at 24 and 36 questions only Q1 comes near its SESOI, and Q3 to Q5 are not powered at 0.90 | Eliott | Q3 to Q5 can no longer be claimed; Q1 and Q2 are tested at 48 questions with the power the sweep reports. The new questions are written by a separate leaf |
| 2026-12-03 | before the full run | Go-ahead for the full run: 1,440 runs (48 questions × 5 models × 3 replicates × 2 arms), `budget.wall_s` 57,600, `max_parallel` 4, 40-turn cap. Shown before the yes: Q1 power 84–90 % at 0.85; Q2 NI power 64–69 % at RD 0; Q1 H0 rate 6.3 % under LightOn noise; joint Q1 and Q2 power not simulated; bare `analyze` instead of `--experiment`. The alias mapping, re-read before launch, is unchanged | The dry-run gate is passed and the 48 questions are merged (48f32ede) | Eliott | None: the design is as frozen; this records the yes the full-run leaf requires |
| 2026-12-04 | after the data, before reading the estimates | Wall-kill sensitivity added: the 7 attempts killed by the 900 s per-run wall (sealed `gateway`, retried by Candler, D56) are scored as failed runs (answer incorrect, no file located) in place of their retries, beside the primary analysis of the runs of record | A retry replaces a slow run by a fresh one, which censors the slowest runs, and need not be neutral between arms (5 base and 2 md attempts, all on google/gemma-4-26B-A4B-it) | the coordinator, recorded in the full-run leaf before the battery was run | None: the sensitivity reproduces the verdict (Q2 +2.8 pp [+0.7, +4.8], pattern `success_benefit`) |
| 2026-12-04 | after the data | Descriptive rows added, outside the family: `located_file`, `file_f1`, `line_jaccard` and the capped share as RDs; answer correct per stratum, per model and among uncapped runs; per-stratum ratios of reads, tokens and turns | To show where the Q2 difference comes from (fewer runs capped at 40 turns) and to cross-check Candler's weighted outcomes. With them, two figure fixes in `battery/figures.py`: Figure 2 takes the number of code-answer questions from the data (it printed the 24-question default, 4 clusters), and Figure 3 keeps its title and loses a stray log tick | the coordinator | None: labelled descriptive, no claim rests on them; no estimator changed |
