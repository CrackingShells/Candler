# battery_known_truth: the battery, its export and its known-truth run (v1)

Leaf of the colgrep markdown-sections study. Branch `study/battery_known_truth`. Tables are generated from
`battery/out/known_truth.json` by `known_truth.py --report`; the prose is mine. v1 replaces v0 (BCa primary).

## Headline

- **No candidate interval meets the recorded rule, so the work on the interval stops here and the best one is reported.**
  The best is the **jackknife-t** (`jt`, primary in the code). Under H0 at 24 questions (2,000 datasets) its raw Q1, Q3, Q4, Q5
  rejection rates are 5.9 [4.9, 7.0], 6.6 [5.6, 7.8], 6.0 [5.1, 7.2], 6.1 [5.1, 7.2] %: close to 5 %, but three intervals miss 0.05 by 0.1 to 0.6
  points. Its 95 % coverage is 92.8 to 95.9 % over H0 and the five SESOI scenarios, with one cell below 93 % (Q3 in `sesoi_q4`, 92.8 %).
  The studentised bootstrap-t is no better (6.0 [5.0, 7.1], 7.0, 6.5, 5.8 % and three coverages of 92.7 to 92.9 %), BCa (LightOn's interval) is
  clearly worse (8.5 to 11.2 % and coverage as low as 87.6 %), and the geometric-mean t (a different estimand) has the lowest rates but 90.8 % coverage on Q4.
- **Q2 non-inferiority at -5 pp is the limiting piece.** Non-inferiority is shown with 80 % power only at a true RD of about +4.1 pp (24 questions)
  or +2.3 pp (36 questions) with the success heterogeneity added; at a true RD of 0 the benefit conjunction (Q1 below 1 and Q2 non-inferior) has
  only 24 % power at the SESOI against 60 % for Q1 alone. About 59 % of H0 datasets read "inconclusive on safety".
- **Under serial gatekeeping (Q3 only after the benefit conjunction) Q3 to Q5 have almost no power** (gated Q3 power 9.7 % in `sesoi_all`), because the
  benefit conjunction rejects in a quarter of the datasets. The raw tests (each alone) have 41 / 40 / 23 % power at their SESOI.
- Q6 (code displacement) rests on 4 questions (df = 3): a descriptive safety signal; its NI test at the margin rejects 6.2 % with `jt`, and 80 % power is never reached at 24 or 36 questions.

## Interval choice

Rule, fixed and committed before the runs (commit 5348aac4): candidates in order, jackknife-t then studentised bootstrap-t; the primary is the first
that meets both gates for every one of Q1 to Q5 in H0 and each SESOI scenario at 2,000 simulations: the raw H0 rejection rate's Monte Carlo 95 % interval
contains 0.05, and the 95 % interval coverage is at least 93 %. Q6 is judged separately, "safety signal". If neither passes: report the best and stop.
The geometric-mean t stays as a sensitivity analysis; BCa stays beside the primary as LightOn's interval.

**Outcome: neither passes.** Best on coverage with rates as near as any candidate's: `jt` (3 raw rates 0.1 to 0.6 points outside the interval, 1 coverage at 92.8 %), against
`bt` (3 raw rates outside, 3 coverages at 92.7 to 92.9 %) and the geometric-mean `t` (1 rate outside but 3 coverages at 90.8 to 92.5 %, and a different estimand, so it is excluded by the rule). I did not fish further. `PRIMARY = "jt"` in `estimators.py`;
what the coordinator decides about the 0.1 to 0.6 point excess is a matter of tolerance, not of method. The delta-method SE* of `bt` and the jackknife SE of `jt` both
act on the question-level sums of arm means, so the target is the ratio of means, as the plan says.

### The rule applied (Q1 to Q5; H0 raw rates and coverage in H0 and each SESOI scenario)

| Method | meets both gates | raw H0 rates whose interval misses 0.05 | coverage below 93 % (scenario, test, %) |
|---|---|---|---|
| jt | no | raw_q3, raw_q4, raw_q5 | sesoi_q4 q3 92.8 |
| bt | no | q1_reject, raw_q3, raw_q4 | sesoi_q1 q4 92.8; sesoi_q4 q3 92.9; sesoi_q5 q4 92.7 |
| bca | no | q1_reject, raw_q3, raw_q4, raw_q5 | h0 q1 91.5; h0 q3 88.8; h0 q4 89.5; h0 q5 91.1; sesoi_q1 q3 89.7; sesoi_q1 q4 88.2; sesoi_q1 q5 91.5; sesoi_q3 q1 91.0; sesoi_q3 q3 90.5; sesoi_q3 q4 88.7; sesoi_q3 q5 91.5; sesoi_q4 q1 90.1; sesoi_q4 q3 88.8; sesoi_q4 q4 89.6; sesoi_q4 q5 91.3; sesoi_q5 q1 91.2; sesoi_q5 q3 90.8; sesoi_q5 q4 87.6; sesoi_q5 q5 92.6; sesoi_all q1 92.7; sesoi_all q3 89.3; sesoi_all q4 89.5; sesoi_all q5 91.7 |
| t | no | raw_q3 | sesoi_q4 q3 92.5; sesoi_q4 q4 90.8; sesoi_all q4 91.8 |

## Gates

| Gate | Status | Evidence |
|---|---|---|
| H0: each confirmatory test rejects at a rate whose interval contains 0.05, each interval covers at least 93 %, every dataset `RESULT=OK` | **Not met** by any candidate; best (`jt`) misses by 0.1 to 0.6 points on 3 raw rates and 0.2 points on one coverage. `RESULT=OK`: met, 42,000 of 42,000 (every dataset, in process) | §Rates |
| Power per SESOI scenario with MC interval; MDE at 80 % for Q1 to Q6 at 24 and 36; one-model, displacement and ceiling rows with shares | **Met** (Q6 and the gated Q3 to Q5 "not reached") | §Power and MDE, §Pattern rates |
| Three planted bugs each break a gate | **Met**, against the primary | §Bites |
| `export.py` turns the fixtures into an S5 dataset passing `check`, current record per expectation | **Met** | `RESULT=OK`; `tests/test_export.py` |
| The four figures render on H0 and one SESOI simulation; an inconclusive result reads as inconclusive in figure 1 | **Met** | §Figures |

## Changes made in this round, and spec points for the coordinator

1. **Gatekeeping (blocking, done).** `gatekeep` tests Q3 only if the benefit conjunction rejected, then Q4 only if Q3 rejected, then Q5: **the coordinator's reading of "secondary, gated",
   to be confirmed by Eliott.** The raw (alone) rejection is kept for calibration. Under H0 the sequence rates are tiny (see the H0 table: gated rates are not shown there, raw are; the
   power table shows gated). Guards: `test_q3_is_tested_only_when_the_benefit_conjunction_rejected`, `test_gatekeeping_tests_q4_only_after_q3_rejects`.
2. **Success heterogeneity (done).** The generator now has a question x arm effect (normal, sd 0.5 on the logit scale, assumed and conservative: sections help some questions and hurt others)
   and a model x arm effect (fixed, +0.3, -0.3, +0.2, -0.2, 0, assumed). The risk-difference truth integrates both (Gauss-Hermite), so Q2 and Q6 coverage no longer rests on near-binomial noise.
   The claim in v0 that "heavy-tailed question effects (t, 3 df)" cause the BCa failure is withdrawn: it was never shown; the BCa failure is shown (rate and coverage), its cause is not.
3. **Q6.** df = clusters - 1 = 3; labelled a descriptive safety signal in figure 2.
4. **Permutation p** is a sharp-null p (no question-by-arm variation) and descriptive only: it rejects 15.7 % (Q1) and 27.0 % (Q3) at 0.05 under H0.
5. **Retries.** `candler analyze` counts every valid attempt (each attempt is its own run; a retry follows only an invalid first attempt, `runner/exec/mod.rs`, and the analysis code has no replacement rule). `export` keeps a valid attempt if there is one, the highest attempt among valid ones; the newest request is the largest UUIDv7, whatever the list order.
6. **Reasons for the shared resampling.** `scipy.stats.bootstrap(..., paired=True, method="BCa")` does a cluster BCa for one estimand; the reason for `bca()` and the shared weights matrix is sharing one resample across every estimand (and the jackknife for the t methods). A guard (`test_bca_agrees_with_scipy_on_a_question_level_case`) compares them on a 24-question case within 0.03.
7. **S5 and roadmap:** unchanged from v0 (`search_calls` summed, arm from the manifest, no `--format json`).

## Reused

- `study_contract.py` (designing-tests) for `check` (in process through `main(["check", ...])`) and `compare`; `init` was not needed.
- `candler analyze` and `candler inspect` through readers in `export.py` (`read_runs`, `read_outcomes`, `read_arm`); **their shapes are those the probe measured on a real store (probe_candler report, Schema impact rows 5, 6, 8 and §inspect output shape), not inferred.** Not yet confirmed on a real store of this study.
- numpy, scipy, pandas, matplotlib. `scipy.stats.bootstrap` is used as the reference in one test, not in the battery (see item 6).
- NB GLMM: `bambi` 0.22 (PyMC 6), optional extra `glmm`: `statsmodels` has no mixed negative binomial (Poisson only, GEE is marginal), and the R routes need R, absent here. Bayesian (default priors), 95 % highest-density interval, sensitivity only; a test recovers a planted ratio of 0.6. Not run in the known-truth cells.

## Rates

Generator and parameters: `simulate.py`, each with its source beside it. The token ratio is calibrated to SE 0.059 at 24 questions (LightOn interval, SE 4 points at 52 questions x 3 runs, scaled by sqrt(52/24)); event and md-character families to the same by trial; md whole reads (a small count) sit higher.

### H0 (ratios 1, RD 0), 24 questions, 2,000 simulations; rate in %, Monte Carlo 95 % interval

| Test | jt | bt | bca | t |
|---|---|---|---|---|
| q1_reject | 5.9 [4.9, 7.0] | 6.0 [5.0, 7.1] | 8.5 [7.4, 9.8] | 5.4 [4.5, 6.5] |
| raw_q3 | 6.6 [5.6, 7.8] | 7.0 [5.9, 8.1] | 11.2 [9.9, 12.7] | 6.6 [5.5, 7.7] |
| raw_q4 | 6.0 [5.1, 7.2] | 6.5 [5.5, 7.6] | 10.5 [9.3, 12.0] | 4.6 [3.8, 5.6] |
| raw_q5 | 6.1 [5.1, 7.2] | 5.8 [4.9, 6.9] | 8.9 [7.7, 10.2] | 5.3 [4.4, 6.4] |
| benefit | 1.2 [0.8, 1.8] | 1.3 [0.9, 1.9] | 1.8 [1.3, 2.5] | 2.1 [1.5, 2.8] |
| q2_superior | 2.9 [2.3, 3.8] | 3.1 [2.5, 4.0] | 4.3 [3.5, 5.3] | 2.9 [2.3, 3.8] |
| q2_inferior | 2.7 [2.1, 3.5] | 3.2 [2.6, 4.1] | 3.9 [3.1, 4.8] | 2.7 [2.1, 3.5] |
| sharp-null permutation p < 0.05 (Q1 / Q3 / Q4 / Q5), descriptive | 15.7 [14.2, 17.4] / 27.0 [25.1, 29.0] / 7.2 [6.2, 8.5] / 9.5 [8.3, 10.9] | | | |

### RD on the margins (-5 pp overall, -10 pp on code answers), 24 questions: non-inferiority rejection, %

| Test | jt | bt | bca | t |
|---|---|---|---|---|
| q2_ni | 5.3 [4.4, 6.4] | 5.5 [4.6, 6.6] | 6.2 [5.2, 7.3] | 5.3 [4.4, 6.4] |
| q6_ni | 6.2 [5.2, 7.3] | 7.3 [6.2, 8.5] | 12.4 [11.1, 14.0] | 6.2 [5.2, 7.3] |

### 95 % interval coverage, %, jt, 24 questions

| Scenario | n | Q1 | Q3 | Q4 | Q5 | Q7 | Q2 | Q6 |
|---|---|---|---|---|---|---|---|---|
| h0 | 2000 | 94.1 | 93.4 | 94.0 | 93.9 | 95.4 | 94.3 | 97.0 |
| h0_margin | 2000 | 95.1 | 93.2 | 93.7 | 94.3 | 94.4 | 95.0 | 94.7 |
| sesoi_q1 | 2000 | 95.5 | 93.8 | 93.2 | 94.0 | 95.0 | 95.7 | 96.9 |
| sesoi_q3 | 2000 | 93.9 | 95.1 | 93.2 | 94.4 | 94.8 | 96.0 | 97.0 |
| sesoi_q4 | 2000 | 94.0 | 92.8 | 93.4 | 94.1 | 95.1 | 95.1 | 96.5 |
| sesoi_q5 | 2000 | 94.1 | 94.4 | 93.4 | 95.0 | 95.0 | 95.3 | 97.5 |
| sesoi_all | 2000 | 95.9 | 94.3 | 93.9 | 94.4 | 95.2 | 95.3 | 96.4 |
| uniform | 1000 | 92.8 | 94.5 | 93.7 | 93.8 | 94.1 | 93.2 | 97.5 |
| one_model | 1000 | 94.1 | 94.6 | 94.0 | 92.8 | 93.6 | 94.8 | 97.9 |
| displacement | 1000 | 96.7 | 94.9 | 94.4 | 95.2 | 95.2 | 96.3 | 93.6 |
| ceiling | 1000 | 95.2 | 94.3 | 93.7 | 94.5 | 94.1 | 94.9 | 99.9 |

### 95 % interval coverage, %, bt, 24 questions

| Scenario | n | Q1 | Q3 | Q4 | Q5 | Q7 | Q2 | Q6 |
|---|---|---|---|---|---|---|---|---|
| h0 | 2000 | 94.0 | 93.0 | 93.5 | 94.2 | 91.2 | 93.6 | 95.2 |
| h0_margin | 2000 | 95.2 | 92.8 | 92.8 | 94.6 | 90.1 | 93.8 | 91.9 |
| sesoi_q1 | 2000 | 95.5 | 93.0 | 92.8 | 94.4 | 90.8 | 95.0 | 95.0 |
| sesoi_q3 | 2000 | 94.0 | 94.8 | 93.4 | 94.2 | 90.5 | 95.1 | 93.9 |
| sesoi_q4 | 2000 | 93.9 | 92.9 | 93.7 | 94.4 | 91.1 | 94.0 | 93.0 |
| sesoi_q5 | 2000 | 94.5 | 94.0 | 92.7 | 95.2 | 90.9 | 94.8 | 95.5 |
| sesoi_all | 2000 | 95.2 | 94.2 | 93.7 | 94.2 | 90.6 | 94.1 | 95.0 |
| uniform | 1000 | 92.7 | 93.9 | 93.7 | 93.5 | 89.4 | 92.1 | 94.5 |
| one_model | 1000 | 94.0 | 94.0 | 94.6 | 93.0 | 89.1 | 94.3 | 95.5 |
| displacement | 1000 | 96.4 | 95.0 | 94.6 | 95.5 | 91.2 | 95.8 | 91.2 |
| ceiling | 1000 | 95.6 | 93.9 | 93.3 | 94.9 | 90.0 | 91.3 | 92.3 |

### 95 % interval coverage, %, bca, 24 questions

| Scenario | n | Q1 | Q3 | Q4 | Q5 | Q7 | Q2 | Q6 |
|---|---|---|---|---|---|---|---|---|
| h0 | 2000 | 91.5 | 88.8 | 89.5 | 91.1 | 91.2 | 91.8 | 82.2 |
| h0_margin | 2000 | 92.3 | 88.8 | 87.9 | 91.5 | 90.1 | 91.9 | 82.8 |
| sesoi_q1 | 2000 | 93.5 | 89.7 | 88.2 | 91.5 | 90.8 | 93.0 | 81.5 |
| sesoi_q3 | 2000 | 91.0 | 90.5 | 88.7 | 91.5 | 90.5 | 93.2 | 81.8 |
| sesoi_q4 | 2000 | 90.1 | 88.8 | 89.6 | 91.3 | 91.1 | 92.2 | 80.8 |
| sesoi_q5 | 2000 | 91.2 | 90.8 | 87.6 | 92.6 | 90.9 | 93.3 | 83.8 |
| sesoi_all | 2000 | 92.7 | 89.3 | 89.5 | 91.7 | 90.6 | 92.3 | 81.7 |
| uniform | 1000 | 90.3 | 90.4 | 88.9 | 91.2 | 89.4 | 90.5 | 81.2 |
| one_model | 1000 | 90.5 | 89.3 | 90.5 | 89.8 | 89.1 | 93.3 | 82.0 |
| displacement | 1000 | 94.2 | 90.9 | 90.1 | 93.1 | 91.2 | 93.7 | 81.7 |
| ceiling | 1000 | 93.2 | 90.2 | 88.9 | 92.2 | 90.0 | 88.6 | 96.7 |

### 95 % interval coverage, %, t, 24 questions

| Scenario | n | Q1 | Q3 | Q4 | Q5 | Q7 | Q2 | Q6 |
|---|---|---|---|---|---|---|---|---|
| h0 | 2000 | 94.6 | 93.5 | 95.4 | 94.7 | 91.2 | 94.3 | 97.0 |
| h0_margin | 2000 | 95.0 | 93.0 | 94.7 | 95.5 | 90.1 | 95.0 | 94.7 |
| sesoi_q1 | 2000 | 96.0 | 93.8 | 95.3 | 95.2 | 90.8 | 95.7 | 96.9 |
| sesoi_q3 | 2000 | 94.0 | 95.9 | 95.0 | 94.8 | 90.5 | 96.0 | 97.0 |
| sesoi_q4 | 2000 | 94.3 | 92.5 | 90.8 | 94.4 | 91.1 | 95.1 | 96.5 |
| sesoi_q5 | 2000 | 94.7 | 93.2 | 94.1 | 96.0 | 90.9 | 95.3 | 97.5 |
| sesoi_all | 2000 | 96.0 | 94.9 | 91.8 | 96.0 | 90.6 | 95.3 | 96.4 |
| uniform | 1000 | 92.8 | 93.8 | 95.2 | 95.0 | 89.4 | 93.2 | 97.5 |
| one_model | 1000 | 93.3 | 93.6 | 94.9 | 95.8 | 89.1 | 94.8 | 97.9 |
| displacement | 1000 | 97.7 | 94.3 | 94.5 | 95.4 | 91.2 | 96.3 | 93.6 |
| ceiling | 1000 | 96.7 | 92.3 | 93.7 | 95.8 | 90.0 | 94.9 | 99.9 |

### SE of the log ratio under H0, 24 questions (calibration check)

| Q1 | Q3 | Q4 | Q5 | Q7 |
|---|---|---|---|---|
| 0.063 | 0.061 | 0.061 | 0.083 | 0.126 |

The gated rates under H0 (Q3 only after the benefit conjunction) are below 0.1 %: the benefit conjunction rejects 1.2 % of H0 datasets with `jt`.

## Power and MDE

Primary interval `jt`. Q3 to Q5 "gated" use the serial rule; "raw" is the test alone.

### Power in the SESOI and pattern scenarios, 24 questions, %: jt [MC interval]

| Scenario | Q1 reject | benefit (Q1 below 1 and Q2 NI) | Q3 raw | Q4 raw | Q5 raw | Q3 gated | Q4 gated | Q5 gated |
|---|---|---|---|---|---|---|---|---|
| sesoi_q1 | 59.7 [57.5, 61.8] | 22.2 [20.4, 24.1] | 6.2 [5.2, 7.3] | 6.8 [5.7, 7.9] | 57.6 [55.5, 59.8] | 1.1 [0.7, 1.7] | 0.1 [0.0, 0.3] | 0.0 [0.0, 0.2] |
| sesoi_q3 | 6.1 [5.1, 7.2] | 1.8 [1.3, 2.5] | 43.4 [41.2, 45.5] | 6.8 [5.8, 8.0] | 5.6 [4.7, 6.7] | 0.8 [0.5, 1.3] | 0.1 [0.0, 0.3] | 0.1 [0.0, 0.3] |
| sesoi_q4 | 6.0 [5.1, 7.2] | 1.2 [0.8, 1.8] | 7.1 [6.1, 8.4] | 41.4 [39.3, 43.6] | 5.9 [4.9, 7.0] | 0.1 [0.0, 0.3] | 0.0 [0.0, 0.2] | 0.0 [0.0, 0.2] |
| sesoi_q5 | 11.6 [10.2, 13.0] | 4.2 [3.4, 5.2] | 5.6 [4.7, 6.7] | 6.6 [5.6, 7.8] | 24.4 [22.6, 26.3] | 0.4 [0.2, 0.8] | 0.1 [0.0, 0.3] | 0.0 [0.0, 0.2] |
| sesoi_all | 60.0 [57.8, 62.1] | 24.0 [22.2, 25.9] | 40.6 [38.5, 42.8] | 40.3 [38.2, 42.5] | 22.5 [20.7, 24.4] | 9.7 [8.4, 11.0] | 3.5 [2.8, 4.4] | 0.9 [0.6, 1.5] |
| uniform | 69.1 [66.2, 71.9] | 28.3 [25.6, 31.2] | 5.5 [4.2, 7.1] | 6.3 [5.0, 8.0] | 45.7 [42.6, 48.8] | 2.0 [1.3, 3.1] | 0.1 [0.0, 0.6] | 0.1 [0.0, 0.6] |
| one_model | 82.6 [80.1, 84.8] | 36.2 [33.3, 39.2] | 5.4 [4.2, 7.0] | 6.0 [4.7, 7.6] | 59.0 [55.9, 62.0] | 1.9 [1.2, 2.9] | 0.1 [0.0, 0.6] | 0.0 [0.0, 0.4] |
| displacement | 79.1 [76.5, 81.5] | 12.8 [10.9, 15.0] | 5.1 [3.9, 6.6] | 5.6 [4.3, 7.2] | 78.4 [75.7, 80.8] | 0.6 [0.3, 1.3] | 0.0 [0.0, 0.4] | 0.0 [0.0, 0.4] |
| ceiling | 78.5 [75.8, 80.9] | 66.3 [63.3, 69.2] | 5.7 [4.4, 7.3] | 6.3 [5.0, 8.0] | 80.1 [77.5, 82.5] | 3.6 [2.6, 4.9] | 0.1 [0.0, 0.6] | 0.1 [0.0, 0.6] |

### MDE at 80 % power, jt: ratio (closer to 1 is a smaller detectable effect); NI rows: the true RD at which non-inferiority is shown with 80 % power

| Questions | q1 | q3 raw | q3 gated | q4 raw | q4 gated | q5 raw | q5 gated | q2 NI | q6 NI |
|---|---|---|---|---|---|---|---|---|---|
| 24 | 0.794 | 0.803 | not reached | 0.811 | not reached | 0.755 | not reached | +4.1 pp | not reached |
| 36 | 0.838 | 0.818 | not reached | 0.821 | not reached | 0.801 | not reached | +2.3 pp | not reached |

### MDE at 80 % power, bca: ratio (closer to 1 is a smaller detectable effect); NI rows: the true RD at which non-inferiority is shown with 80 % power

| Questions | q1 | q3 raw | q3 gated | q4 raw | q4 gated | q5 raw | q5 gated | q2 NI | q6 NI |
|---|---|---|---|---|---|---|---|---|---|
| 24 | 0.811 | 0.807 | not reached | 0.816 | not reached | 0.770 | not reached | +3.8 pp | not reached |
| 36 | 0.848 | 0.821 | not reached | 0.827 | not reached | 0.804 | not reached | +2.1 pp | +4.6 pp |

"Not reached" means below 80 % over the simulated range (ratio 0.70; RD +5 pp). The gated Q3 to Q5 never reach 80 % because the benefit conjunction, at a true RD of 0 in the sweep, rejects about 40 % of the time. 1,000-simulation cells have Monte Carlo SE about 1.5 points on a power; an interpolated MDE is good to about 0.01 in ratio. If an MDE exceeds a SESOI the plan says: 36 questions or exploratory; at 36 questions Q1's MDE is 0.838 against a SESOI of 0.85, Q3 and Q4 about 0.82, Q5 0.80. Eliott decides at the dry-run gate.

## Pattern rates

### Pattern rows, 24 questions: expected row (from the truth) and the share of simulations that give it, % (jt / bca)

| Scenario | expected row | share primary | share bca | rows of the primary (count of N); modifiers |
|---|---|---|---|---|
| h0 | evidence_against | 20.3 [18.6, 22.2] | 24.0 [22.2, 25.9] | inconclusive_safety 1176, evidence_against 407, inconclusive_reads 263, success_benefit 57, damage_success 54, small_benefit 25, damage_reads 18; mechanism_unexplained 75, tokens_up 1 (N = 2000) |
| h0_margin | damage_success | 28.6 [26.7, 30.6] | 34.6 [32.6, 36.8] | inconclusive_safety 1322, damage_success 572, evidence_against 67, inconclusive_reads 34, damage_reads 4, small_benefit 1; tokens_up 1, mechanism_unexplained 1 (N = 2000) |
| sesoi_q1 | small_benefit | 21.3 [19.6, 23.2] | 26.3 [24.4, 28.3] | inconclusive_safety 1199, small_benefit 427, inconclusive_reads 269, damage_success 43, evidence_against 33, benefit 17, success_benefit 12; mechanism_unexplained 236, tokens_up 30, docs_benefit_code_damage 1 (N = 2000) |
| sesoi_all | small_benefit | 22.8 [21.0, 24.7] | 28.1 [26.1, 30.1] | inconclusive_safety 1127, small_benefit 456, inconclusive_reads 300, damage_success 56, benefit 24, evidence_against 23, success_benefit 14; mechanism_unexplained 263, docs_benefit_code_damage 2 (N = 2000) |
| uniform | small_benefit | 26.8 [24.1, 29.6] | 31.7 [28.9, 34.6] | inconclusive_safety 553, small_benefit 268, inconclusive_reads 95, damage_success 34, evidence_against 21, benefit 15, success_benefit 14; mechanism_unexplained 280, tokens_up 16 (N = 1000) |
| one_model | benefit | 4.8 [3.6, 6.3] | 6.6 [5.2, 8.3] | inconclusive_safety 547, small_benefit 314, inconclusive_reads 58, benefit 48, damage_success 25, success_benefit 4, evidence_against 4; mechanism_unexplained 339, tokens_up 25 (N = 1000) |
| displacement | damage_success | 7.7 [6.2, 9.5] | 12.4 [10.5, 14.6] | inconclusive_safety 764, small_benefit 113, damage_success 77, inconclusive_reads 29, benefit 15, success_benefit 2; docs_benefit_code_damage 12, mechanism_unexplained 27, tokens_up 20 (N = 1000) |
| ceiling | benefit | 10.0 [8.3, 12.0] | 12.2 [10.3, 14.4] | small_benefit 560, inconclusive_reads 175, inconclusive_safety 131, benefit 100, damage_success 27, evidence_against 4, success_benefit 3; tokens_up 18, mechanism_unexplained 141 (N = 1000) |

The expected row is the plan's reading of the true values with no sampling error. `displacement` is meant to read "benefit for docs, damage for code": the modifier `docs_benefit_code_damage` fires in 12 of 1,000 `jt` datasets; the expected row from the truth is "damage_success" because the overall RD of -2.5 pp is below 0, which only 7.7 % of datasets show.

## Footprint

One simulated dataset (720 rows, 43 columns): 0.078 s in one process with the in-process contract check, 0.030 s without it (battery with all four intervals at B = 10,000); peak memory of one worker 284 MB. The 35 cells took 17 min of wall time on 3 workers. The contract check ran in process on every dataset. The real battery on 720 runs takes about 0.05 s. Disk: `battery/out/` 2 MB; the venv (with the optional extra) is removed at close. Seeds come from a `SeedSequence` per cell and simulation, recorded in each check's manifest.

### Cells

| Cell | simulations | wall seconds (3 workers) |
|---|---|---|
| h0|n24|lighton | 2000 | 57 |
| h0_margin|n24|lighton | 2000 | 44 |
| sesoi_q1|n24|lighton | 2000 | 44 |
| sesoi_q3|n24|lighton | 2000 | 44 |
| sesoi_q4|n24|lighton | 2000 | 44 |
| sesoi_q5|n24|lighton | 2000 | 44 |
| sesoi_all|n24|lighton | 2000 | 44 |
| uniform|n24|lighton | 1000 | 22 |
| one_model|n24|lighton | 1000 | 23 |
| displacement|n24|lighton | 1000 | 23 |
| ceiling|n24|lighton | 1000 | 23 |
| sweep_r70|n24|lighton | 1000 | 22 |
| sweep_r75|n24|lighton | 1000 | 22 |
| sweep_r80|n24|lighton | 1000 | 22 |
| sweep_r85|n24|lighton | 1000 | 22 |
| sweep_r90|n24|lighton | 1000 | 22 |
| sweep_r95|n24|lighton | 1000 | 23 |
| sweep_rd+0|n24|lighton | 1000 | 22 |
| sweep_rd+2|n24|lighton | 1000 | 23 |
| sweep_rd+3|n24|lighton | 1000 | 23 |
| sweep_rd+5|n24|lighton | 1000 | 23 |
| sweep_rd-2|n24|lighton | 1000 | 23 |
| sweep_r70|n36|lighton | 1000 | 30 |
| sweep_r75|n36|lighton | 1000 | 30 |
| sweep_r80|n36|lighton | 1000 | 30 |
| sweep_r85|n36|lighton | 1000 | 30 |
| sweep_r90|n36|lighton | 1000 | 30 |
| sweep_r95|n36|lighton | 1000 | 30 |
| sweep_rd+0|n36|lighton | 1000 | 30 |
| sweep_rd+2|n36|lighton | 1000 | 30 |
| sweep_rd+3|n36|lighton | 1000 | 30 |
| sweep_rd+5|n36|lighton | 1000 | 30 |
| sweep_rd-2|n36|lighton | 1000 | 30 |
| h0|n36|lighton | 1000 | 30 |
| h0_margin|n36|lighton | 1000 | 30 |

Contract check, in process: 42000 of 42000 simulated datasets printed RESULT=OK.

## Figures

`battery/figures.py` renders from any S5 frame. Committed: `h0_fig1..4.png` and `sesoi_all_fig1..4.png` (seed 3 each) in this directory. Figure 1 takes its reading from `estimators.reads_state`, the pattern table's own rule: an interval spanning 1 and a SESOI line (or 1/SESOI) reads "inconclusive", "inside the SESOI band" only when the 90 % interval lies in [SESOI, 1/SESOI], and rows with no SESOI read "no SESOI: interval shown". Figure 2 labels Q6 "4 clusters, df = 3: descriptive safety signal" and draws it faded, with the primary's t interval.

![h0 figure 1](h0_fig1.png)
![h0 figure 2](h0_fig2.png)
![sesoi_all figure 1](sesoi_all_fig1.png)

## Bites

One bug at a time, on a scratch copy, against the **primary** (`jt`); 600 H0 simulations and pytest. Unbugged `jt` at 2,000 H0: Q1 rate 5.9 [4.9, 7.0], coverage 94.1 %, Q2 NI rate at RD 0 about 40 %, gated Q4 rejection 0.0 %.

| Planted bug (exact change) | Gate | Seen |
|---|---|---|
| Resample runs instead of questions: in `question_sums` `codes, names = pd.factorize(d["question"], sort=True)` becomes `pd.factorize(pd.Series(np.arange(len(d))), sort=True)`, and the ratio weights are drawn with `int((df["integrity"] == "valid").sum())` instead of the question count | H0 rate and coverage | Q1 rate 2.7 [1.6, 4.3] (was 5.9 [4.9, 7.0]: pass to fail), coverage 97.3 % (was 94.1), interval width 0.312 (was 0.259); 3 tests fail |
| NI bound from the 95 % interval: `q2["ci90"][0]` and `results["q6"]["ci90"][0]` become `ci95` | NI power | Q2 NI rate at RD 0: 26.7 [23.3, 30.3] (was 40.5 [36.6, 44.5]); `test_ni_reads_the_90_percent_lower_bound_not_the_95` fails |
| Q4 tested when Q3 did not reject: the three lines of the sequence become `d[name + "_tested"] = True`, `d[name + "_reject"] = raw`, `tested = True` | gatekeeping | Q4 rejection under H0: 6.3 [4.6, 8.6] (was 0.0 [0.0, 0.6]); 2 tests fail |

## Contract compare

`study_contract.py compare battery/contract/manifest.json <a simulated H0 manifest>`: `RESULT=SWAPPABLE` (the simulated dataset's own `check`: `RESULT=OK`, 720 rows).

## Verifier

An adversarial Sonnet verifier read 273dfd52..5bab8ead, and then the follow-up 5348aac4..09631d7c.
It worked observe-only, from git-archive copies. The coordinator adjudicated every finding.

| Question | First pass (5bab8ead) | After the follow-up |
|---|---|---|
| Could the simulation pass by construction? | PASS: the generator imports no estimator, and the truth is analytic. SHOULD-FIX: success had no question×arm or model×arm term | PASS: both terms are arm-varying. Its own Monte Carlo agrees with the truth (h0_margin −4.91 pp against −5.00) |
| Do the estimands match the plan? | PASS. SHOULD-FIX: the claim that scipy cannot do the BCa was false | PASS: jt is the leave-one-question-out jackknife, with t(n−1); NI reads the lower end of the two-sided 90 % interval |
| Is the gatekeeping right? | **BLOCKING**: Q3 was tested ungated | PASS: Q3 is tested only when Q1 ∧ Q2-NI reject, then Q4, then Q5, with guards |
| Are the reported results believable? | PASS: its own estimator found BCa rejecting 11.0 % under H0 at 300 simulations | PASS: its own jt gave 7.0 % rejection and 93.0 % coverage at 300 simulations, against the report's 5.9 % and 94.1 %, within one Monte Carlo SE |
| Does `export.py` keep the current record? | PASS (mutation-checked). SHOULD-FIX: it relied on list order, and an invalid retry could replace a valid run | PASS: it takes the largest request id, and a valid attempt beats an invalid one. Consistent with Candler's retry rule (a retry only after a gateway failure on attempt 1) |
| Do the bites break the gates? | SHOULD-FIX: bite 1 could not discriminate, since BCa already failed H0 | PASS: its own re-plant against jt gave Q1 4.3 % → 1.3 %, pass to fail. Only the rate gate breaks; coverage of 98.8 % still meets ≥ 93 % |
| Do the figures read inconclusive results as inconclusive? | SHOULD-FIX: the upper SESOI line was ignored | PASS: one rule (`reads_state`), checked on the re-rendered PNGs |
| Duplicates and leftovers? | SHOULD-FIX: unused argument, ARMS defined twice, stale report text | PASS. One vacuous test remained (`x != approx(x + 0.1)`) |

**The coordinator's adjudication.**
- **The vacuous test.** The coordinator replaced it. The new guard asserts that a zero mean RD
  needs a non-zero logit shift when the heterogeneity terms exist, and a zero shift once they are
  removed. A truth that ignores the terms (`0 * inter` in `_success_shift`) fails it, and was seen
  failing.
- **The interval rule's timing.** The rule was committed (5348aac4) before the jt and bt runs, but
  after the BCa results that prompted it. This is stated here and not hidden.
- **Taken to Eliott at the dry-run gate:**
  - jt's raw H0 rates of 5.9–6.6 %, which miss the 0.05 interval by 0.1–0.6 points;
  - the Q3 gating, which is the coordinator's reading of the plan;
  - the low power: benefit conjunction 24 % at the SESOI, and an NI MDE of +4.1 pp at 24 questions
    and +2.3 pp at 36.
- **The cell count.** 42,000 datasets is the 35-cell list in §Footprint. The first round's 72,000
  ran a different list. Both checked every dataset.

## Items of the coordinator's round-2 message

1 gatekeeping: done. 2 success heterogeneity: done; unsupported claim deleted. 3 bite 1 against the primary: done, diff recorded. 4 `figures.reading`: done, one rule, PNGs re-rendered. 5 pattern modifiers on `success_benefit`: done, guarded. 6 report hygiene: done, §Verifier left. 7 `bca` kept, reason corrected, scipy guard added. 8 `current_records` by request id with a disagreeing-order guard; retry rule stated (item 5 above). 9 unused `where` removed, `ARMS` defined once in `export.py`, `any_confirmatory` dropped. 10 `compare`: SWAPPABLE. 11 figure 2: annotated, faded, primary's t interval.

## Left over

- Whether 5.9 to 6.6 % raw rejection (jt) is acceptable, or a further interval is wanted (the rule says stop). Q3's gating to be confirmed by Eliott.
- The NB GLMM is not exercised on the cells; `export.py` is not run against a real store.
- Dogfood entries D32 to 3 in `dogfood-log.md`.
