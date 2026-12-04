---
type: findings
topic: colgrep-md-sections
date: 2026-12-04
version: v1
prior-version: 04-findings_v0.md
key-metric: Q1 file-read ratio 0.958 (90 % CI 0.895–1.025, equivalent); Q2 answer-correct RD +2.6 pp (95 % CI +0.6 to +4.7, superior)
decision-required: whether to propose markdown sections upstream to lightonai/next-plaid, and on what claim
---

# Markdown sections in colgrep: findings of the full run

**Changes from v0.** v0 said the runs had no hook. They had colgrep's own Claude Code hooks, as LightOn ran them, plus the cache-nonce hook, identical in both arms; what was left out is a steering sentence and any extra reminder hook. The Headline Result and the comparison with LightOn are corrected, and the store pointer names the archive. No number changes.

**Verdict.** The pattern row is **`success_benefit`**, with the modifier **`mechanism_unexplained`**.
- With markdown indexed by heading section, agents answer correctly more often: +2.6 percentage points, superior at 95 %.
- They read files about as often as with stock 1.8.5: the 90 % interval lies inside the equivalence band [0.85, 1/0.85].
- They read whole markdown files less often (0.786) and see fewer markdown characters (0.863). Both are descriptive.
- **Eliott's observation, "fewer whole-file reads", is confirmed for whole markdown files only, not for reads overall.**
- The success gain does not sit where the mechanism predicts (deep markdown passages). It comes from fewer runs that hit the 40-turn cap.

![Figure 1: forest of ratios with SESOI bands](leaves/full_run_fig1.png)

## Headline Result

| Key | Value |
|---|---|
| Arms | `colgrep-base`: stock 1.8.5 (lightonai/next-plaid c6c091d), one `markdown/document` unit per file. `colgrep-with-md-matches`: fork `1.8.5+cs.1` (CrackingShells/next-plaid `install/markdown-sections` 7f1e855), `markdown/section` units |
| Runs | 1,440 runs of record: 48 questions × 5 models × 2 arms × 3 replicates. 1,439 are valid; one base replicate has no valid run |
| Harness | Claude Code 2.1.311 under Candler 0.20.0. 40-turn cap, 900 s wall per run; colgrep's own `--install-claude-code --hook-mode colgrep` hooks and the cache-nonce hook in both arms, no steering sentence and no extra reminder hook. A capped run without an answer scores 0, as in LightOn's paper |
| Models | Qwen/Qwen3.8-27B, google/gemma-4-26B-A4B-it, deepseek-ai/DeepSeek-V4-Flash, nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B, XiaomiMiMo/MiMo-V2.6-Pro-RL (on RiVault) |
| Q1 file reads (co-primary) | ratio **0.958**, 90 % [0.895, 1.025]: **equivalent** (SESOI 0.85) |
| Q2 answer correct (co-primary) | RD **+2.6 pp**, 90 % [+0.9, +4.4], 95 % [+0.6, +4.7]: **non-inferior and superior** (margin −5 pp) |
| Where the gain comes from | Capped at 40 turns: 64 base runs, 42 md runs (RD −3.1 pp [−5.8, −0.4]). Correct when not capped: 97.6 % base, 97.5 % md |
| Robustness | Same decision under all four interval methods, with the wall kills scored as failures, and in the NB GLMM |
| Wall time of the run | 6 h 43 m (job 01a23c44-ce56-7776-b589-ae2b21a25329) |

## Results Tables

### Estimands of the plan

Ratios are md sections over base, and RDs are md minus base. Intervals are jackknife-t over the 48 question clusters, with B = 10,000 (source: `leaves/full_run_real.json`).

| Q | Estimand | Role | SESOI or margin | Estimate | 90 % CI | 95 % CI | Reading |
|---|---|---|---|---|---|---|---|
| Q1 | File reads, ratio | co-primary | 0.85 | 0.958 | 0.895 – 1.025 | 0.883 – 1.039 | equivalent |
| Q2 | Answer correct, RD | co-primary | NI −5 pp | +2.6 pp | +0.9 – +4.4 | +0.6 – +4.7 | non-inferior and superior |
| Q3 | Tokens in + out, ratio | descriptive | 0.90 | 0.977 | 0.932 – 1.024 | 0.924 – 1.033 | inside the band |
| Q4 | md characters read, ratio | descriptive | 0.90 | 0.863 | 0.778 – 0.957 | 0.762 – 0.977 | below 1; reaches past 0.90 |
| Q5 | Whole-md reads, ratio | descriptive | 0.90 | 0.786 | 0.706 – 0.875 | 0.691 – 0.894 | wholly below 0.90 |
| Q6 | Answer correct on code answers, RD (8 q) | safety signal | NI −10 pp | +7.5 pp | +2.5 – +12.5 | +1.2 – +13.8 | no displacement |
| Q7 | Q1 ratio, deep md over the controls | pattern | none | 0.997 | 0.872 – 1.140 | 0.849 – 1.171 | no differential effect |

Stratified within-block permutation p-values (10,000 permutations): file reads 0.22, tokens 0.39, md characters read 0.009, whole-md reads 0.0001.

![Figure 2: success risk difference with the margin](leaves/full_run_fig2.png)

### Interval methods and sensitivity analyses

| Analysis | Q1 (95 %) | Q2 (95 %) | Verdict changes? |
|---|---|---|---|
| jackknife-t (primary) | 0.883 – 1.039 | +0.6 – +4.7 pp | — |
| bootstrap-t | 0.884 – 1.039 | +0.8 – +5.0 pp | no |
| BCa | 0.890 – 1.041 | +0.8 – +4.9 pp | no |
| t over question log ratios | 0.890 – 1.035 | +0.6 – +4.7 pp | no |
| 7 wall-killed attempts scored as failures | — | +0.7 – +4.8 pp (est. +2.8); Q6 +8.3 pp [+2.6, +14.1] | no |
| NB GLMM, question random intercept, model fixed | 0.958 [0.899, 1.024] | — | no |
| `Read`-tool reads only (LightOn's measure) | 0.932 [0.835, 1.040] | — | no |

### Descriptive measures (outside the family, none is a claim)

| Measure | Estimate [95 %] |
|---|---|
| Turns, ratio | 0.953 [0.916, 0.992] |
| Wall time, ratio | 1.027 [0.927, 1.137] |
| Search calls, ratio | 0.926 [0.872, 0.982] |
| Cache-aware tokens, ratio | 0.969 [0.913, 1.028] |
| `located_file`, RD | +0.3 pp [−1.4, +2.0] |
| `file_f1`, RD | +0.020 [+0.001, +0.040] |
| `line_jaccard`, RD | −0.007 [−0.034, +0.020] |
| Capped at 40 turns, RD | −3.1 pp [−5.8, −0.4] |
| Answer correct, RD: deep md (28 q) / shallow md (12 q) / code answers (8 q) | +1.9 [−0.8, +4.6] / +1.1 [−2.9, +5.1] / +7.5 [+1.2, +13.8] pp |
| Whole-md reads, ratio: deep / shallow / code | 0.757 [0.630, 0.909] / 0.832 [0.663, 1.043] / 0.888 [0.636, 1.239] |
| File reads, ratio: deep / shallow / code | 0.956 [0.846, 1.082] / 0.905 [0.728, 1.126] / 1.005 [0.901, 1.119] |

![Figure 3: per-stratum and per-model forests](leaves/full_run_fig3.png)

### Per model: answer correct

| Model | base | md | capped base | capped md |
|---|---|---|---|---|
| Qwen/Qwen3.8-27B | 85.4 % | 90.3 % | 24 | 15 |
| google/gemma-4-26B-A4B-it | 81.8 % | 86.1 % | 19 | 10 |
| deepseek-ai/DeepSeek-V4-Flash | 88.9 % | 94.4 % | 18 | 11 |
| nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B | 95.1 % | 93.8 % | 2 | 6 |
| XiaomiMiMo/MiMo-V2.6-Pro-RL | 99.3 % | 98.6 % | 1 | 0 |

### Per-arm accounting

| | base (1.8.5) | md (1.8.5+cs.1) |
|---|---|---|
| Attempts / runs of record / valid | 725 / 720 / 719 | 722 / 720 / 720 |
| Terminations: submitted / capped with answer / capped, fallback scored 0 / no answer | 654 / 10 / 54 / 1 | 675 / 6 / 36 / 3 |
| Correct when submitted | 97.7 % | 97.9 % |
| Invalid attempts (7 wall kills on gemma, 1 gateway fault) | 6 | 2 |
| Calls labelled by the RiVault classifier (residue of the role table) | 179 (≈1.1 %) | 177 (≈1.2 %) |
| Claude Code's own cost estimate (not a bill) | $366 | $357 |

### Cross-check: Candler's own `analyze`

The cross-check is bare `candler analyze --evaluator reads@0.1.0` over the 240 model × question blocks. The arms are `comparable`, with no causes. Candler tests only pass/fail and weighted outcomes, so it can check only the success measures.

| Measure | Candler | Battery (48 question clusters) | Agree? |
|---|---|---|---|
| `answer_correct` | 648/719 vs 667/720; CMH OR 1.80 [1.10, 2.96]; Holm p 0.038, reject | RD +2.6 pp [+0.6, +4.7], superior | yes |
| `located_file` | 692/719 vs 694/720; OR 1.14 [0.56, 2.34]; Holm p 0.71 | RD +0.3 pp [−1.4, +2.0] | yes, both null |
| `file_f1` | diff +0.027 [+0.012, +0.045]; Holm p 0.043, reject | RD +0.020 [+0.001, +0.040] | yes |
| `line_jaccard` | diff −0.019 [−0.046, −0.002]; p 0.21, not rejected | RD −0.007 [−0.034, +0.020] | yes on the test; Candler's pooled-ratio interval reads "effect" (D59) |

## Observations

| Signal | Baseline/Expected | Observed [source] | Interpretation |
|---|---|---|---|
| Unit counts | Base 403 md units (one per file) + 1,119 code units; fork 4,206 md sections + the same 1,119 code units [build_binaries_v0.md] | 10.4 sections per md file; code units identical per (language, unit type) | The arms differ only in how markdown is cut. This is the mechanism under test |
| Whole-md reads | Plan: fewer whole reads, most in deep md, where base cannot embed the passage | 0.786 overall; 0.757 deep, 0.832 shallow, 0.888 code [full_run_real.json `by_stratum`] | Consistent with the mechanism: a section hit points the agent at the passage, so it reads a range instead of the file |
| File reads overall | Plan: below 0.85 if sections replace reads | 0.958, equivalent; `Read` tool alone 0.932 | Agents still open files. Sections change how much they read, not whether |
| Success | Plan: non-inferior | +2.6 pp, superior; equal success among uncapped runs | The gain is fewer runs that end without an answer at 40 turns, mostly on the three weaker models |
| Displacement (Q6) | Risk: 10× more md units could crowd code out of results | +7.5 pp on code-answer questions | No displacement seen; if anything the opposite |
| Q7 mechanism | Larger read effect in deep md | 0.997 [0.849, 1.171] | The overall read ratio does not differ by stratum: hence `mechanism_unexplained` |
| Turns and search calls | — | 0.953 and 0.926 | Md runs converge a little faster, in line with fewer caps |

## Charts

- Figure 1, ratio forest with SESOI bands: [`leaves/full_run_fig1.png`](leaves/full_run_fig1.png).
- Figure 2, success RD with the margin: [`leaves/full_run_fig2.png`](leaves/full_run_fig2.png).
- Figure 3, per-stratum and per-model forests: [`leaves/full_run_fig3.png`](leaves/full_run_fig3.png).
- Figure 4, paired dot plot per question: [`leaves/full_run_fig4.png`](leaves/full_run_fig4.png).

The same four figures were rendered first on the H0 and SESOI simulations (`leaves/h0_fig*.png`, `leaves/sesoi_all_fig*.png`).

## Comparison with LightOn's published results

| | LightOn (HF post, Claude Code benchmark) | This study |
|---|---|---|
| Compared | colgrep against no colgrep | Two colgrep builds that differ only in markdown units |
| Agent | Claude Code with Sonnet, colgrep offered through `--install-claude-code` hooks | Claude Code 2.1.311 on 5 RiVault models; colgrep's own `--install-claude-code --hook-mode colgrep` hooks and the cache-nonce hook in both arms, no steering sentence and no extra reminder hook |
| Questions | 52 questions on code repositories, × 3 runs | 48 questions on a mixed pool (papers, reports, code; 690 files, 88,594 lines), × 3 runs × 5 models |
| Grading | Opus judge: correct, partial, incorrect | Keyed automatic readout, blind to the arm |
| Interval | 95 % bootstrap over questions, runs averaged first | Jackknife-t over question clusters, paired, models as blocks (chosen by the known-truth run) |
| Headline | Tokens saved 24.6 % [16, 32] | Tokens 0.977 [0.924, 1.033]: no token effect between the builds |

The two studies answer different questions. LightOn measured the value of colgrep itself; this study measures one change to how colgrep cuts markdown, with colgrep present in both arms. A token effect of LightOn's size is not expected here, and none was seen.

## Contradictions & Surprises

1. **The success gain is real but indirect.** Among uncapped runs the arms are equal. Md runs hit the 40-turn cap less often, so fewer runs end without an answer. Under a higher cap, or with no cap, the gain could shrink.
2. **Q7 is flat.** The read ratio is no smaller in deep markdown than in the controls, although whole-md reads fall most there (0.757). Sections seem to change how agents read rather than how often.
3. **Nemotron and MiMo do not gain.** Both are slightly lower with sections (Nemotron −1.4 pp, MiMo −0.7 pp), and Nemotron caps more with sections (6 against 2). The gain sits with Qwen, gemma and DeepSeek.
4. **Seven runs were killed by the 900 s wall, all on gemma** (5 base, 2 md). Candler sealed them as gateway errors and retried them (dogfood D56). Scoring them as failures does not change the verdict.
5. **Candler's `line_jaccard` record shows "effect" without rejecting.** Its pooled-ratio interval excludes zero while its permutation p is 0.21; the battery's per-run mean is null (dogfood D59).

## Steering Questions

1. [now] Propose markdown sections upstream to lightonai/next-plaid, with the claim "better success under a turn budget, fewer whole-file markdown reads, no harm to code search"? Nothing is sent without Eliott's yes.
2. [next run] Re-run with no turn cap, or a cap of 80, to see whether the success gain survives when runs are not cut off?
3. [next run] Test the mechanism directly: the effect on whole-md reads is clear, but Q7 is flat. Would a design that measures the characters read per answer passage settle it?
4. [later] Add a no-colgrep arm, to place both builds against LightOn's 24.6 % token saving on this pool?
5. [later] Look at why Nemotron caps more with sections (6 against 2): a model-specific search habit, or noise at these counts?

## Pointers

- Leaf record of the full run: [`leaves/full_run_v0.md`](leaves/full_run_v0.md). Battery output: [`leaves/full_run_real.json`](leaves/full_run_real.json).
- Driver: `battery/full_run.py`; export `battery/full/full_run.csv`; estimators `battery/estimators.py`.
- Plan and evolution log: [`analysis-plan.md`](analysis-plan.md). The wall-kill sensitivity and the descriptive rows were added after the data and are logged there.
- Stores and evaluations: compressed in `<study-dir>/archive/` (restore steps in its README); `store-full` is no longer on disk.
- Candler in use: [`04-findings_dogfooding_v0.md`](04-findings_dogfooding_v0.md) and [`dogfood-log.md`](dogfood-log.md).
- Earlier rounds: [`03-gap_more_questions_v0.md`](03-gap_more_questions_v0.md) (48 questions, co-primary Q1/Q2), [`02-architecture_v2.md`](02-architecture_v2.md).
