# Leaf report: assemble/dry_run/full (v0)

Leaf `__roadmap__/colgrep_md_sections/assemble/dry_run/full/full_run.md`, branch `study/colgrep-md-sections`, 2026-12-03 to 04.
Candler `0.20.0` (the study build, `colgrep-study-target/release/candler`), harness Claude Code 2.1.311. Eliott's go-ahead is in the
evolution log (43b23afe).

## Run

| Item | Value |
|---|---|
| Kit commit | `43b23afec3fd05e59059b4c58e54c8ce156af310` (clean; recorded in `store-full.kit_commit` beside the store) |
| Experiment | `kit/experiment.toml`, digest `sha256:cbbb990c…`, 48 questions × 5 models × 2 arms = 480 cells, 3 replicates, 1,440 runs |
| Settings | `max_parallel` 4, per-run wall 900 s, 40 turns, `budget.wall_s` 57,600 |
| Job | `01a23c44-ce56-7776-b589-ae2b21a25329`, store `<study-dir>/store-full` (4.3 GB) |
| Wall time | 2026-12-03 14:18:14Z to 21:01:47Z: **6 h 43 m** (the dry run expected 7.6 to 8.8 h) |
| Ended | `job.ended` reason `completed`; `candler inspect` state `ended (completed)` |
| Interruptions | none. One false start before the job: the 0.10.0 debug binary refused the file and left a default store under `kit/.candler/`, removed by path before the launch. Retries were Candler's own (below) |

Models, alias → real name (`rv_models.py`, re-read at launch, saved as `rv_models_2026-12-03_full.txt`, identical to the dry run's):

| Alias | Real model |
|---|---|
| `RiVault/Reasoning-Small` | Qwen/Qwen3.8-27B |
| `RiVault/Instruction-Small` | google/gemma-4-26B-A4B-it |
| `RiVault/Agentic-Medium` | deepseek-ai/DeepSeek-V4-Flash |
| `RiVault/Instruction-Medium` | nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B |
| `RiVault/Reasoning-Large` | XiaomiMiMo/MiMo-V2.6-Pro-RL |

### Accounting per arm

Read from every `runs/*/manifest.json` (1,447 attempts). The final attempt of each (cell, replicate) is the run of record.

| Arm | Attempts | Runs of record | Valid | Completed | Capped at 40 turns | Invalid, no valid attempt |
|---|---|---|---|---|---|---|
| colgrep-base (1.8.5) | 725 | 720 | 719 | 655 | 64 | 1 |
| colgrep-with-md-matches (1.8.5+cs.1) | 722 | 720 | 720 | 678 | 42 | 0 |
| total | 1,447 | 1,440 | 1,439 | 1,333 | 106 | 1 |

`candler ls experiment.toml` gives `480 0`: the run count of `ls` is not the store's runs of this file, as D28 already
records; the count above is from the manifests.

Capped at 40 turns, per model (runs of record). Capped runs are an outcome, scored by the fallback of LightOn's paper; the
termination categories come with evaluation (§Evaluate).

| Model | base | md |
|---|---|---|
| Qwen/Qwen3.8-27B | 24 | 15 |
| google/gemma-4-26B-A4B-it | 19 | 10 |
| deepseek-ai/DeepSeek-V4-Flash | 18 | 11 |
| nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B | 2 | 6 |
| XiaomiMiMo/MiMo-V2.6-Pro-RL | 1 | 0 |

### Invalid attempts

Eight attempts are sealed `invalid (gateway)`, `run.ended_by = gateway_error`. Candler retries a gateway end once, on the
first attempt only (`runner/exec/ends.rs` `gateway_retry`), so seven were retried and one replicate has no valid run.

| Question | Model | Rep | Arm | Attempt | Duration | Exit | What it was |
|---|---|---|---|---|---|---|---|
| code-code-02 | gemma-4-26B-A4B-it | 3 | base | a1 | 900.5 s | 143 | wall kill |
| report-deep-08 | gemma-4-26B-A4B-it | 2 | base | a1 | 900.5 s | 143 | wall kill |
| code-shallow-01 | gemma-4-26B-A4B-it | 2 | base | a1 | 900.6 s | 143 | wall kill |
| paper-deep-03 | gemma-4-26B-A4B-it | 3 | base | a1 | 900.7 s | 143 | wall kill |
| paper-deep-03 | gemma-4-26B-A4B-it | 3 | base | a2 | 900.4 s | 143 | wall kill, **not retried: the missing run** |
| code-shallow-04 | DeepSeek-V4-Flash | 1 | base | a1 | 73.3 s | 1 | gateway fault (41 turns of usage recorded) |
| code-deep-02 | gemma-4-26B-A4B-it | 3 | md | a1 | 900.5 s | 143 | wall kill |
| code-shallow-01 | gemma-4-26B-A4B-it | 2 | md | a1 | 900.5 s | 143 | wall kill |

**Seven of the eight are not gateway failures.** They are runs killed by the 900 s per-run wall (SIGTERM, exit 143), all on
gemma-4-26B-A4B-it, 5 attempts in base and 2 in md. The one opened (`paper-deep-03` r3 a1) made 22 model requests, 18 tool calls,
no failed request in the gateway census, then streamed thinking tokens one at a time (58,000 trace lines) until the wall. It
has no result line, so no token total; Candler's rule "trace with 0 tokens → gateway" (`classify_end`, rule 7) fires before the
wall expiry is qualified as `cap: wall`. Dogfood D56.

What this does to the comparison: a retry replaces a slow run by a fresh one, so the slowest runs are censored, and the censoring is
not neutral if one arm stalls more often. It is small here (5 against 2 attempts, one model). The analysis therefore adds a
sensitivity row: the seven wall kills counted as failed runs (answer incorrect, no file located) in place of their retries, beside
the primary analysis of the runs of record. This is an addition to the plan and goes in the evolution log with §Evaluate.

Apart from the wall kills, the longest run took 877 s (completed) and the longest capped run 740 s, so the 900 s wall bound on
gemma only.

The missing run (`paper-deep-03`, gemma-4-26B-A4B-it, r3, base) leaves its block with 2 base and 3 md runs. The battery keeps
the block: the risk differences take each arm's mean over the valid replicates of a block (`question_rd`), and the ratios each
arm's mean over the valid runs of a question (`question_sums`).

## Evaluate

`kit/commands.sh evaluate --runs '*'` at kit commit `43b23afe` (clean). `CANDLER_STORE`, `COLGREP_STUDY_CACHE` (`…/cache-full`),
`SSL_CERT_FILE` and `XDG_STATE_HOME` (`…/state`) were exported in that shell only, and the key variables were never printed.
2026-12-03 21:08:47Z to 21:14:26Z, **5 m 39 s** for 1,447 attempts. The stamp is the last line of `store-full.evaluations.jsonl`.
The line before it is from a first call, which was refused because the plug-in environment was stale (D58).

- **Outcome statuses:** 13,173 pass and 1,297 fail. `failed_requests` is empty, so every classifier request was answered.
- **Role sources** (valid runs): table 15,734 and classifier 179 in base; table 14,964 and classifier 177 in md. That puts the classifier at about 1.1 % of calls in each arm. No call was left `unparsed`, so the read counts rest on the deterministic table.
- **Terminations** (runs of record, valid):

| Termination | base runs | base correct | md runs | md correct |
|---|---|---|---|---|
| submitted | 654 | 97.7 % | 675 | 97.9 % |
| capped_submitted | 10 | 90 % | 6 | 100 % |
| capped_fallback (scored 0, as in LightOn's harness) | 54 | 0 | 36 | 0 |
| other_no_answer | 1 | 0 | 3 | 0 |

- **Cost:** Claude Code's own estimate is $366 (base) and $357 (md). It is not a bill, because RiVault tokens are near free.

**Export.** `battery/export.py --store … --evaluator reads@0.1.0` took 3 m 0 s and wrote 1,440 rows, one per run of record, with real model names. Integrity: 1,439 valid and 1 invalid (the missing replicate). A copy is committed as `battery/full/full_run.csv`.

**Contract checks:**
- `study_contract.py check battery/out/real.manifest.json` (origin `real`): `RESULT=OK`, 1,440 rows against 45 variables.
- `compare` against the simulation manifest: `RESULT=SWAPPABLE`. The battery therefore runs unchanged on the real data.

## Cross-check: Candler's own analysis

Bare `candler analyze --evaluator reads@0.1.0` (2 m 50 s, 29.6 MB of JSON) compares `request.treatment` within the 240 model × question blocks, with the two arms comparable (`comparability_class` `comparable`, no causes). Candler omits the count outcomes as `descriptive`, as known, so it can cross-check only the success measures:

| Measure | Candler (arms, 240 blocks) | Battery (48 question clusters) | Agree? |
|---|---|---|---|
| `answer_correct` | 648/719 vs 667/720; CMH OR 1.80 [1.10, 2.96]; Holm p 0.038, **reject** | RD +2.6 pp [+0.6, +4.7], superior | yes: same direction, both exclude no effect |
| `located_file` | 692/719 vs 694/720; OR 1.14 [0.56, 2.34]; Holm p 0.71 | RD +0.3 pp [−1.4, +2.0] | yes: neither shows an effect |
| `file_f1` | diff +0.027 [+0.012, +0.045]; Holm p 0.043, **reject** | RD +0.020 [+0.001, +0.040] | yes |
| `line_jaccard` | diff −0.019 [−0.046, −0.002]; p 0.21, not rejected | RD −0.007 [−0.034, +0.020] | yes on the test; see the note below |

**Note on the `line_jaccard` record.** Candler's interval excludes zero (`interval_reading` `effect`), yet its permutation test does not reject (p 0.21). Its estimate is a pooled ratio (Σ cited∩gold / Σ cited∪gold), so it weights runs that cite many lines. The battery's estimate is a mean over blocks of per-run scores, and its interval contains zero. The two estimands differ. One record that shows both "effect" and "not rejected" is a reading trap, recorded as D59. It does not touch Q1 or Q2.

## Battery on the full run

`battery/full_run.py` runs the frozen `estimators.run_battery` (B = 10,000, seed 0, primary interval jackknife-t) and `figures.render_all` on the export, then adds the sensitivity and descriptive rows below. To reproduce, run from `battery/`:

```
uv run --extra glmm python full_run.py full/full_run.csv out --glmm
```

It takes 17 s, of which the battery and figures take 0.4 s and the NB GLMM the rest. The result is committed as `leaves/full_run_real.json` and the figures as `leaves/full_run_fig{1..4}.png`. Ratios are md sections over base; RDs are md minus base.

| Estimand | Role | Estimate | 90 % interval | 95 % interval | Reading |
|---|---|---|---|---|---|
| Q1 file reads | co-primary | 0.958 | 0.895 – 1.025 | 0.883 – 1.039 | **equivalent**: the 90 % CI lies inside [0.85, 1/0.85] |
| Q2 answer correct, RD | co-primary | +2.6 pp | +0.9 – +4.4 | +0.6 – +4.7 | **non-inferior and superior**: the 90 % LB is above −5 pp and the 95 % LB above 0 |
| Q3 tokens (in + out) | descriptive | 0.977 | 0.932 – 1.024 | 0.924 – 1.033 | inside the 0.90 band |
| Q4 md characters read | descriptive | 0.863 | 0.778 – 0.957 | 0.762 – 0.977 | below 1; reaches past the 0.90 line |
| Q5 whole-md reads | descriptive | 0.786 | 0.706 – 0.875 | 0.691 – 0.894 | wholly below 0.90 |
| Q6 answer correct on code answers, RD (8 questions) | descriptive safety | +7.5 pp | +2.5 – +12.5 | +1.2 – +13.8 | no displacement; the 90 % LB is above −10 pp |
| Q7 Q1 ratio in deep md over the controls | pattern | 0.997 | 0.872 – 1.140 | 0.849 – 1.171 | no differential effect |

**Pattern row: `success_benefit`, with modifier `mechanism_unexplained`.** Success improves, reads do not change, and the improvement is not concentrated where the mechanism predicts (deep md). The decision is the same under all four interval methods, which give these 95 % intervals:

| Method | Q1 | Q2 |
|---|---|---|
| jackknife-t | 0.883 – 1.039 | +0.6 – +4.7 pp |
| bootstrap-t | 0.884 – 1.039 | +0.8 – +5.0 pp |
| BCa | 0.890 – 1.041 | +0.8 – +4.9 pp |
| t | 0.890 – 1.035 | +0.6 – +4.7 pp |

**Stratified permutation p-values** (within-block, 10,000 permutations): file reads 0.22, tokens 0.39, md characters read 0.009, whole-md reads 0.0001.

**Sensitivity analyses:**

| Analysis | Result | Changes the verdict? |
|---|---|---|
| Wall kills as failures: the 7 wall-killed attempts, in 6 rows, are scored as failed runs in place of their retries (planned in §Run) | Q2 +2.8 pp [+0.7, +4.8]; Q6 +8.3 pp [+2.6, +14.1]; pattern `success_benefit` | no |
| NB GLMM on file reads (random intercept for question, fixed model; bambi 0.22.0, 4 × 1,000 draws) | conditional rate ratio 0.958 [0.899, 1.024] | no: same estimate as Q1 |
| Read-tool reads only (LightOn's file-read measure) | 0.932 [0.835, 1.040] | no |

**Descriptive, outside the family.** These rows were added after the data, so none is a claim.

| Measure | Estimate [95 %] |
|---|---|
| Turns, ratio | 0.953 [0.916, 0.992] |
| Wall time, ratio | 1.027 [0.927, 1.137] |
| Search calls, ratio | 0.926 [0.872, 0.982] |
| Cache-aware tokens, ratio | 0.969 [0.913, 1.028] |
| `located_file`, RD | +0.3 pp [−1.4, +2.0] |
| `file_f1`, RD | +0.020 [+0.001, +0.040] |
| `line_jaccard`, RD | −0.007 [−0.034, +0.020] |
| **Capped at 40 turns, RD** | **−3.1 pp [−5.8, −0.4]** |
| Answer correct when not capped | base 97.6 %, md 97.5 % |
| Answer correct, RD, deep md (28 q) | +1.9 pp [−0.8, +4.6] |
| Answer correct, RD, shallow md (12 q) | +1.1 pp [−2.9, +5.1] |
| Answer correct, RD, code answers (8 q) | +7.5 pp [+1.2, +13.8] |
| Whole-md reads, ratio, deep md / shallow md / code answers | 0.757 [0.630, 0.909] / 0.832 [0.663, 1.043] / 0.888 [0.636, 1.239] |
| File reads, ratio, deep md / shallow md / code answers | 0.956 [0.846, 1.082] / 0.905 [0.728, 1.126] / 1.005 [0.901, 1.119] |

**Where the success difference comes from.** Among runs that were not capped, the two arms answer correctly equally often (97.6 % and 97.5 %). The +2.6 pp therefore comes from md runs hitting the 40-turn cap less often: 42 against 64, an RD of −3.1 pp. A capped run without an answer file scores zero, so fewer capped runs means a higher success rate. By model, the gain sits with the three models that hit the cap most:

| Model | base correct | md correct |
|---|---|---|
| Qwen/Qwen3.8-27B | 85.4 % | 90.3 % |
| google/gemma-4-26B-A4B-it | 81.8 % | 86.1 % |
| deepseek-ai/DeepSeek-V4-Flash | 88.9 % | 94.4 % |
| nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B | 95.1 % | 93.8 % |
| XiaomiMiMo/MiMo-V2.6-Pro-RL | 99.3 % | 98.6 % |

Two fixes went into `battery/figures.py`, both cosmetic; no estimate changed:
- Figure 2 now takes the number of code-answer questions from the data. It had kept the 24-question default ("4 clusters, df = 3"); the run has 8 clusters, df = 7.
- Figure 3 has no clipped title and no stray "2 × 10⁰" tick.

The battery's 37 tests pass.

## Footprint

| Item | Size or time |
|---|---|
| Store `store-full/` | 4.3 GB |
| `cache-full/` (classifier labels) | 1.4 MB |
| `full-analyze.json` | 29.6 MB |
| `battery/.venv` | 376 MB with the `glmm` extra (205 MB before) |
| Evaluate | 5 m 39 s |
| Analyze | 2 m 50 s |
| Export | 3 m 0 s |
| Battery and figures | 0.4 s |
| NB GLMM | about 15 s |

No container is left from the run (`docker ps -a` lists only three ArangoDB containers that are months old and not ours). Everything under `<study-dir>/` stays until Eliott has read the reports.
