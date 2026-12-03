# Analysis factors — Findings: what main does with each factor shape (v0)

Date: 2026-12-03

---
type: findings
topic: analysis-factors
date: 2026-12-03
version: v0
prior-version: none
key-metric: factor shapes analysed as the file declares them, both verbs: 2 of 5 (prior: N/A, delta: N/A)
decision-required: none
---

## Headline Result

metric: factor shapes that plain `analyze` and `analyze --experiment` both compare as declared
value: 2 of 5 (`instructions.global` table levels, `model.id` scalar levels)
unit: shapes
prior: N/A (first run)
direction: new

Observed on `main` at `df2fbd27` (Candler v0.20.0), with no source change. Every cell below comes from a run of the real binary on the fake docker world (`crates/candler/tests/it/support/cli_run.rs::World`). The probe was a throwaway test and is not kept.

## Results Tables

### How each shape was run
Each run used two levels and `replicates = 2`, so four sealed runs per shape. The steps were:
1. `candler resolve`, then `candler run`.
2. One `E1` outcome per run, written through `OutcomeWriter`.
3. `candler analyze`, then `candler analyze --experiment <same file>`.

Shape (i) uses two tagged commits (`v1` and `v2`) of one local skills repository.

### P1: shape by verb
| # | factor in the file | manifests' `factors` | comparable paths that differ | plain `analyze` | `analyze --experiment` |
|:--|:--|:--|:--|:--|:--|
| i | `request.treatment`, table levels `{name, tag = v1 \| v2, source}` | `["request.treatment"]` | `treatment` (`tag`, and the `commit` resolved from it) | 1 comparison, levels = the two typed treatments | refused `analysis.experiment_disagrees`: "declares `request.treatment.tag`", record has `request.treatment` |
| ii | `model`, levels `{id=a, effort=low}`, `{id=b, effort=high}` | `["model"]` | `values:model.id`, `values:model.effort` | refused `analysis.factor_broader_than_variation` | refused, same code (the prefix refusal runs first) |
| iii | `prompt.values.a`, scalar levels `x`, `y` | `["prompt.values.a"]` | `values:prompt.values` (`{a:x}` vs `{a:y}`, one folded value) | exit 0, **0 comparisons**, `pairs_not_one_factor = 1` (silent drop) | refused `analysis.experiment_disagrees`: "declares `prompt.values`" |
| iv | `instructions.global`, table levels | `["instructions.global"]` | `values:instructions.global` (whole table) | 1 comparison | accepted, same comparison |
| v | `model.id`, scalar levels (control) | `["model.id"]` | `values:model.id` | 1 comparison | accepted, same comparison |

`resolve` and `run` accepted every shape and sealed all four runs.

### P2: can Candler's own run path make a two-treatment-level store?
| Question | Answer | Evidence |
|:--|:--|:--|
| From two real tags, with no resolution patched by hand? | **Yes, through the binary** | The cells' `comparable.treatment` was `{demo, v1, 8377da53…}` and `{demo, v2, 7e1f5415…}`, with `factors = ["request.treatment"]` |
| At core integration scope? | **No** | The loop that resolves each treatment level from its tag lives in the binary: `crates/candler/src/commands/run.rs` 180-286 (`treatment_levels`, `plan_runs`, `levels`). Core tests build each level's `Resolution` by hand (`guard_known_truth.rs` 539-562). A core guard would therefore test a composition the test wrote, not the run path |

## Observations

| Signal | Baseline / Expected | Observed [source] | Interpretation |
|:--|:--|:--|:--|
| (i) `--experiment` | agrees with the run that wrote the store | refuses [probe run] | The CLI recomputes the factors with `varying_paths` (leaf paths), while the run recorded the declared path. This is the htn-creator-eval P2 bug |
| (ii) table level at an ordinary path | one factor, two levels (design A:263 uses this exact example) | refused by both verbs [probe run] | The design's own example cannot be compared at all |
| (iii) factor below a folded table root | one comparison | silently dropped, or refused naming a path the file never declared [probe run] | Two verbs give two different wrong answers |
| (iv) whole table-valued root | one comparison | one comparison [probe run] | It works because the declared path, the differing path and the level all coincide |
| Fake-agent integrity | valid runs | every run sealed `invalid(reader_error)` [probe run] | The fake agent writes no harness stream. The probe set `integrity = {"kind":"valid"}` in each sealed manifest, which is outside the cell digest. Any guard on this world must do the same |

## Contradictions & Surprises
- Shape (i) has "differ only in `tag`" true of the file, but the cells also differ in `commit`, because the commit is resolved from the tag.
- `resolve` needs a model endpoint that answers, and `run` does not. The probe passed a stub that answers 200 to `resolve` only, through `--set model.endpoint=…`.

## Steering Questions
- [now] A guard of the redesign needs one row for each of shapes i, ii and iii, which are distinct equivalence classes. Shapes iv and v behave as the control.
- [now] The guard runs through the binary with `World`, because P2 rules out core scope unless the per-level resolution loop moves into core.
- [later] Should the per-level treatment resolution loop move from `commands/run.rs` into core? Every consumer is meant to go through candler-core operations, and today no surface other than the CLI can reuse this loop.

## Pointers
- `crates/candler/tests/it/support/cli_run.rs` (`World`, `tag_new_commit`, `launch`, `sealed_runs`)
- `crates/candler/tests/it/guard_cli_observe.rs::o1_resolve_accepts_an_experiment_with_two_treatment_levels`
- `crates/candler/src/commands/run.rs` 180-286
- `crates/candler-core/tests/it/guard_known_truth.rs` 539-562
- [00-findings_factor_ownership_v0.md](00-findings_factor_ownership_v0.md): why each shape breaks
- Cost: 7-12 s per shape end to end
