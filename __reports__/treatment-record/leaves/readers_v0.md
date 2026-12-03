# readers: the verdict and the analysis readers on the treatment record

Leaf `record/readers`, branch `feat/record-readers`. Commits: 27b9520f (`leaf_values`, schemas only), 1b6dac2b (verdict), e752cbf0 (readers, `--experiment`, codes, guards). The verdict commit and the readers commit build together: `report.rs` moves with `class_verdict`.

## Gates

| Gate | Evidence |
|---|---|
| G6 and its twin | red on the base (`arms_differing_only_at_the_declared_key_are_comparable`), green; the leaf table also green |
| G1 to G5, G7 | reference form, un-ignored, green through both verbs |
| G10 | written; a `run-manifest/1` store is refused with the schema-tag message (see findings for its code) |
| Golden | `guard_golden_design` 4 rows green, unchanged: 6 version comparisons by model, 3 model comparisons by version, same signs |
| Scoped runs | `analysis::`, `manifest::compare`, `guard_comparability`, `guard_analysis_report`, `guard_census_gateway`: 33 of 34, the one red below; `guard_analyze`, `guard_golden_design`, `contract_pages`: all green; clippy `--workspace --all-targets -D warnings` and `cargo check --workspace --all-targets` clean |
| Ignores | `git grep 'red until treatment-record readers' -- crates` prints nothing |

## Deleted

`declared_covers`, `covers`, `compare` (now private `differing_leaves`), `REFERENCE_ROOTS`, `reference_explains`, `reference_explained`, the `declared` parameter of `class_verdict`, `ArmView::claimed_factors`, `manifest::factors_of`, `report.rs::treatment_key` (replaced by `pin_key`, which keys a reference level on tag, commit, digest), `ReportError::FactorBroaderThanVariation`, `experiment_factors`, the `pending` machinery of `guard_comparability` and `a_differing_reference_factor_explains_locks_image_and_inputs` (its rows now run in the table). The spec's `treatment_explains`, `TREATMENT_EXPLAINED` and `tracks_treatment` were already gone.

## Added

`leaf_values` (schemas, one caller: the verdict), `same_declaration` (pub, shared by the verdict and `check_factors`), `ReportError::TreatmentRecordsDisagree` (`analysis.treatment_records_disagree`), a `detail` field on `ExperimentDisagrees`. Lifted: `analysis.factor_broader_than_variation`. Contract pages re-blessed.

## Changed tests (forced by signatures)

`guard_analysis_report.rs`: `a2_a_wrong_experiment_is_refused` (file records, and a mixed class replaces the broad-record case), `c6_a_reference_store_with_new_locks_and_image_is_comparable` (un-ignored, gains a `ref:` entry); `guard_census_gateway.rs`: the `class_verdict` call; `verdicts.json`: `t5_*` rows lose `pending` and gain a `ref:` entry, C18 now asserts that arms recording different factors are malformed (an arm's own record is the declaration now, so the old "never trusted" premise no longer exists), and the rows' `declared` factor owns the leaves of its arm at or below it in the test harness; `guard_analyze.rs`: `manifest` helper untouched, `analysed_as_declared` takes the count of diagonal pairs.

## After the coordinator's ruling

- Input entries are leaves `inputs.<kind>` in the verdict, matched against `owns` by whole path like a value leaf (`an_owned_input_entry_is_matched_like_a_value_leaf`); an unowned one is still refused as `inputs`. The mini-corpus row is green on the writers tip, where the import owns those entries.
- `same_declaration` is `pub(crate)`.
- G10 still asserts the message, not the code: the store's `Parse` error holds only text, so the typed schema-tag error is lost before `analyze`. Mapping it needs `Store::read_manifest` (`crates/candler-core/src/store/mod.rs`, `StoreError::Parse`) to carry its source; stopped there, outside this leaf.
- For the verifier: C18's new premise (arms recording different factors are malformed) and G5's correction (two diagonal pairs) are deliberate.

## Fixes after the verifier

- `REFERENCE_EXPLAINED` was kept under the name `BUILT_FROM_REFERENCE`: it lists the typed roots a reference's build derives (locks, image, inputs), accepted only once the `owns` gate holds. It says which derived paths a reference explains, never who owns a leaf.
- `--experiment` (`written_by`, now `same_level`) reports a disagreement when exactly one side holds a value, when exactly one side of a reference names a tag, and when the file states a commit the store does not match; one unit test covers the cases. A reference compared by tag alone, with no commit stated by the file, stays under Not covered.
- G10 asserts that the message names the manifest's path.

## Findings

- G5's row was wrong as written: a 2 by 2 has two diagonal pairs that differ in both factors, so `pairs_not_one_factor` is 2, not 0. The row now says so.
- The refusal of a `run-manifest/1` store prints `candler.internal`, not `format.schema_tag_mismatch`: the store reader's error is not mapped to its code in `analyze`. G10 asserts the message. Outside this leaf's scope.
- `varying_paths` stays in schemas (the import still calls it); its reader-side caller is gone.

## Not covered

- A `ref:` entry that sits only in a plug-in fragment does not explain `environments`; that comparison is refused (the safe direction).
- `--experiment` compares reference leaves by tag only, never by digest or commit.
