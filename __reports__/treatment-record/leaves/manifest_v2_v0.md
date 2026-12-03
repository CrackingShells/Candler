# manifest_v2: the record's schema break

Leaf `manifest_v2`, branch `feat/manifest-v2`. Commits: 8232143d (schemas), 0957510e (every crate builds on the record), b82a366d (fixtures in the reference form).

## What changed

`run-manifest/2` holds `treatment: [{factor, owns, level}]` where `factors` stood; the typed root `treatment` is gone from the cell. The record sits outside the cell digest. The retired forms (`[treatment]` table, `request.treatment`, `treatment:` build entry) are refused with `config.treatment_form_retired`; the message shows the reference at `skills.<name>`.

## Gates

| Gate | Evidence |
|---|---|
| Schemas, drift, contract pages | `cargo nextest run -p candler-schemas` green |
| Workspace | `cargo nextest run --workspace`: 809 run; two reds after the sweep, both fixed in b82a366d |
| Clippy, fmt | `cargo clippy --workspace --all-targets -- -D warnings` clean |
| Digest unchanged | Old digest = body plus `treatment`, new = body only, both by python `rfc8785`; the old one matches the pinned literal. `guard_golden_design` keeps its numbers (S3). |

## Deleted tests

- harness: `conformance_claude_skills_layout`, `opencode_skills_land_in_the_project_skill_directory`, `b22_skill_tree_is_the_tag`.
- core: all four of `guard_treatment_source`; `guard_resolve::treatment_factor_needs_no_default`; in `guard_run_plan` the `t3_*` level tests and the "tag moved" row; in `guard_job_orchestrate` `t3_each_cell_runs_its_own_treatment` and `t3_one_level_job_unchanged`; `guard_known_truth::kt_two_levels_end_to_end`; two in `guard_comparability`; the resolved-key row of `guard_import_mini`.
- cli: `treatment_source_is_required_by_a_name_alone`, `t3_cli_stray_treatment_leaf_is_refused`, the fixed-reference moved-tag duplicate, the `plan` parent-factor sub-case of `a2_a_wrong_experiment_is_refused_through_the_binary`.

## Ignored, red until treatment-record readers

`guard_comparability::imported_class_of_the_mini_corpus_is_comparable`, `guard_comparability::pending_rows_wait_for_the_readers`, `guard_analysis_report::c6_a_reference_store_with_new_locks_and_image_is_comparable`, and the `guard_analyze` factor-shape tests (already ignored at base or marked).

## Findings

- Imported cells gain `skills.<name>` `{tag}` and keep `resolved_skill_version` (restored: `[[reference]]` takes an optional `resolved` key; the leaf stays beside the reference until `writers` makes the factor own it).
- The `skill_tree@1` question (does the pinned commit hold the path?) is answered by `guard_reference_pin::a_path_absent_at_the_pinned_commit_is_refused`.
- `JobSpec` has no tag; an old spec is refused through its `ExperimentFile` treatment key.
- For writers: `JobSpec.levels`, `level_resolutions`, `treatment_levels`, `input_for_level`, `session::level_of`, `treatment_key` in `report.rs` are dead or provisional.
- `guard_refusal_codes` r1 was red at base (missing delegate cases); fixed.
- `field_paths.toml` still has a `treatment` typed-root row naming `TreatmentRef`.
- `live_context_runs.toml` manifest hashes regenerated with `gen_live_context.py --store` (only hashes and their digests moved).
- Step-2 schema tests read out-of-crate files (oracle vectors, `codes.toml`).

## Digest gate (transient, against the vectors at `feat/treatment-record`)

Each new comparable body equals the old one with `treatment` removed and, where a skill was held, `skills.<name>` added with the old tag and commit; nothing else moves (`bare-skill` held a name only, so no reference).

```
htn-creator-v0.2.3 cell   treatment ['skills.htn-creator'] OK
htn-creator-0.2.6 cell    treatment ['skills.htn-creator'] OK
synthetic_cell            treatment ['skills.htn-creator'] OK
invented-1                treatment [] OK
invented-2                treatment ['skills.skill-b'] OK
invented-3                treatment ['skills.skill-c'] OK
invented-4                treatment ['skills.skill-b'] OK
```

## Retired-names sweep (README command, amended regex)

Output: empty.
