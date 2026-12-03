# Treatment record guards: leaf report (v0)

Date: 2026-12-03

---
type: findings
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
decision-required: G4 and G5 reasons differ from the plan's table (below)
---

## Rows on `df2fbd27`

Each e2e row is about 9 to 11 s (one `candler run` of the fake world, four sealed runs, two `analyze` calls). Red rows carry `#[ignore = "red until treatment-record readers"]`.

| Row | Test | Base message (both verbs unless stated) | Bite |
|:--|:--|:--|:--|
| G1 | `guard_analyze::factor_shapes::g1_a_skill_factor_is_analysed_by_its_tags` | plain `analyze` passes; `--experiment`: `analysis.experiment_disagrees` | read factors with `varying_paths` in the cross-check |
| G2 | `g2_a_table_level_is_one_factor_in_both_verbs` | both: `analysis.factor_broader_than_variation` | keep the prefix refusal |
| G3 | `g3_a_factor_below_a_held_table_is_compared` | plain: 0 comparisons, `pairs_not_one_factor 1`; `--experiment`: `analysis.experiment_disagrees` | factor read as folded root |
| G4 | `g4_a_fixed_leaf_beside_a_factor_key_is_held` | `candler run` accepts; both `analyze`: `analysis.factor_broader_than_variation` | refuse a fixed leaf under the factor path |
| G5 | `g5_two_factors_block_each_other` | both: `analysis.factor_broader_than_variation` (not `not_one_factor`) | a factor's path excludes the other from blocks |
| G7 | `g7_a_study_without_a_skill_is_compared` | `candler run`: `manifest.field_unset`, "execution record field is missing (`treatment` was not set)" | require `[treatment]` at parse |
| C1 | `confirm_c1_instruction_texts_with_a_skill_are_compared` | green | n/a |
| C2 | `confirm_c2_model_id_levels_are_compared` | green | n/a |
| G6 | `guard_comparability::a_key_beside_the_declared_one_that_differs_is_refused` | green | scratch edit of `covers` to `declared.iter().zip(path.iter()).all(|(d, p)| d == p)` (accept a path above a declared one): the row fails with "a differing `b` is not owned...: Comparable"; reverted |
| G6 twin | `arms_differing_only_at_the_declared_key_are_comparable` | `Refused([FieldPath { text: "prompt.values" }])`; ignored | refuse a table whose declared key differs |

## Deviations

| Item | Deviation | Reason |
|:--|:--|:--|
| G6 file | in `crates/candler-core/tests/it/guard_comparability.rs`, not `compare.rs` | `compare.rs` has no test module; `read_arm` already builds arms (agreed with the coordinator) |
| endpoint stub | no row passes `--set model.endpoint` | no verb here needs an answering endpoint; the world's file fixes it |
| G5 second factor | `model.effort`, not `model.endpoint` | a job's gateway needs a job-level endpoint (`jobs.gateway_not_serving`, `model_endpoint_unset`, job ends failed); `--set model.endpoint=...` supplies it but overrides the factor, so only 2 of 4 runs seal. `model.effort` is the same shape (a second factor below `model`) |
| G5 reason | `factor_broader_than_variation`, not the plan's `not_one_factor` | the prefix refusal fires first, as in G2 |
| G4 stage | red at `analyze`, not at `run` | `run` accepts the file |
| helpers | `factors`, `no_treatment`, `ran`, `analysed_as_declared`, each with at least two callers | `World` holds none of them; the reference's `observe` was inlined (one caller) |

## Open for the coordinator
G5 and G2 now fail for one reason, so G5 adds the second-factor shape only after G2's reader is fixed. If a `not_one_factor` red is wanted, a different second factor is needed; this leaf found none that runs.
