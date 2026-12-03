# readers: architecture

Leaf `record/readers`, branch `feat/record-readers`. Pre-implementation report; no feature code exists yet.

## Model

Every reader asks the same two questions of a run's `treatment: [{factor, owns, level}]` and of nothing else: which leaves does each factor own, and which level does the run hold. Ownership is read, never derived from a path prefix.

```
                 RunManifest.treatment  (factor, owns, level)
                           |
     +---------------------+-----------------------+----------------------+
     |                     |                       |                      |
 class_verdict         level_of /             check_factors          analyze --experiment
 (compare.rs)       factors_between           (report.rs)            (analyze.rs)
 owns + level        level (one value)     {factor,owns} agree?      treatment_of(cell) vs
 + held leaves       + differing factors   -> treatment_records_     stored records
                     + level order D6        disagree                 -> experiment_disagrees
```

## The verdict over owns

`class_verdict` loses its `declared: &[FieldPath]` argument. Each `ArmView` holds its record (replacing `claimed_factors`), and the verdict takes `{factor, owns}` from the arms, refusing as `Malformed` arms that disagree on them (the one predicate `same_declaration`, shared with `check_factors`).

1. **Differing leaves.** `compare` still finds the paths where two cells differ. Each such path is expanded with `leaves_of` on both arms' held values into leaf paths with the value at each, and a leaf differs when the values differ or one side holds none. Typed roots (`harness.*`, `snapshots`, `inputs`, `environments`) stay one leaf each, as `flatten` makes them.
2. **Owned.** A differing leaf is accepted when it equals (whole path, no prefix) an entry of `owns` of a declared factor whose recorded `level` differs between the two arms. Otherwise it is refused, named by the leaf (`prompt.values.b`, not `prompt.values`).
3. **Kept rules, over owns.**
   - `isolation.image`, `inputs` and `environments` are accepted when an owned leaf that `takes_reference` differs and some `ref:` entry in either arm's held `isolation.build.context` or `isolation.build.requirements` names it (`RefEntry.config_path`). This is `REFERENCE_EXPLAINED` without `REFERENCE_ROOTS` and `reference_explains`.
   - `census.init_tools` is accepted when an owned leaf whose first segment is `tools` or `mcp` differs (`TOOL_FACTOR_ROOTS` stays; it is a statement about what changes the tool list, not about ownership).
   `tools_unexplained` and `residual` share one `differing_leaves(first, other)`.

G6 and its twin follow: `{a:1,b:2}` against `{a:2,b:3}` with only `a` owned differs at `a` (owned) and `b` (not): refused at `prompt.values.b`; with only `a` differing it is comparable.

## The analysis readers

| Reader | Today | From the record |
|---|---|---|
| `blocking.rs::level_of(view, factor)` | the value at the factor's path | the entry named `factor`: its single `level` value when it owns one leaf at its own path; else an object nested by each owned leaf's path relative to the factor (`model` owning `model.id`: `{"id": "a"}`); `null` when it records none; a tag-only reference is `{tag}` |
| `report.rs::factors_between` | factors that cover a differing path | factors whose recorded level differs between the two runs |
| `report.rs::recorded_factors` | union of `factors_of` | the `{factor, owns}` of the class, read from its first run |
| `report.rs::check_factors` | prefix check, then set equality with the file | records of one class agree on `{factor, owns}`, else `analysis.treatment_records_disagree`; then the `--experiment` comparison |
| `report.rs::level_order` | `treatment_key` `(name, tag, commit)` | a reference pin orders by tag, then commit, then digest (D6); scalars by value as before; `treatment_key` goes |

`analysis.factor_broader_than_variation` cannot arise once ownership is read: `ReportError::FactorBroaderThanVariation` goes and its row in `codes.toml` is appended `lifted = "A factor owns leaves, not a path prefix; a recorded factor can no longer be broader than the variation it names."`. Contract pages are re-blessed.

## analyze --experiment

`experiment_factors` becomes `experiment_treatments`: `experiment.cells()` through `file.treatment_of(cell)`, one record list per cell. `check_factors` compares them with the class's stored records: (1) the `{factor, owns}` lists are equal; (2) every distinct stored record equals some file cell's record at every owned leaf that is not a reference; at a reference leaf only `tag` is compared, and only when both sides carry one (the file holds `{source, path?, tag?}`, the store a pin, an import `{tag}`). A difference is `analysis.experiment_disagrees`, naming both factor sets as today. Resolved levels (digest, commit) are never compared: `analyze` runs no resolver.

## Level order

Unchanged for every existing comparison: scalars and tables as now. A level is a reference when it is an object whose keys lie within `ReferencePin`'s fields and which holds `tag`, `commit` or `digest`; it ranks 4 (as `treatment` did) and orders by `(tag, commit, digest)`. A tag-only `{tag}` orders by tag. The golden tags `v0.2.3 < 0.2.6`-style orders are by the same tag text as before, so the 6 and 3 comparisons keep their signs.

## Reuses, deletes, rejects

- **Reuses:** `leaves_of`, `compare`, `TreatmentEntry`, `treatment_of`, `takes_reference`, `RefEntry`, `ReportError`'s refusal table, `level_order`'s structure.
- **Deletes:** `declared_covers`, `covers`, `REFERENCE_EXPLAINED`, `REFERENCE_ROOTS`, `reference_explains`, `reference_explained`, the `declared` parameter, `claimed_factors`, `manifest::factors_of`, `varying_paths` (schemas, with its schema test and its import caller moving to writers), `treatment_key`, `FactorBroaderThanVariation`, and the 8 ignores. The 2 non-`confirm_` rows of `guard_comparability` that spell `declared` are rewritten with records.
- **New:** one predicate `same_declaration`, `differing_leaves`, and `treatment_records_disagree`. Nothing else is `pub`.
- **Rejected:** (a) keep `declared` as a caller argument: the caller would build it from the same records, a second source of truth. (b) Decide "level differs" from held values only: it makes "whose levels differ" a tautology, and a record that does not match its values would pass. (c) Compare resolved levels in `--experiment`: needs the resolver, which `analyze` never runs.

## Findings and questions for the go

1. **Spec defect (small).** `treatment_explains`, `TREATMENT_EXPLAINED` and `tracks_treatment` are already gone from `compare.rs` (manifest_v2 removed them); only `declared_covers`, `covers` and the bridge remain. Nothing to build on a false premise; the Removes list is shorter.
2. **`leaves_of` is private in `candler-schemas`**, and so is `value_at_leaf`. The verdict needs both (differing leaves with their values). I need one additive `pub` function there, `leaf_values(values: &[ResolvedValue])` returning each leaf with its value, built from those two, with one schemas-only `feat(schemas)` commit before the readers commit. The spec scopes schemas to the `varying_paths` removal. May I? Otherwise I would reimplement the table-root logic in core, which is the path logic this leaf deletes.
3. **A `ref:` entry in a plug-in fragment is invisible to a manifest.** The manifest holds `isolation.build.context` and `requirements`, not the fragment's requirements. A reference read only through a fragment's requirements will not explain `environments`; it is refused. This is sound but narrower than the resolver; widening it needs the entry recorded in the manifest, a schema change. I propose to accept the narrower rule and say so in the leaf report.
4. **Import-shape dependency.** `guard_comparability::imported_class_of_the_mini_corpus_is_comparable` and the mini-corpus rows read the provisional import record (`skills.<name>` `{tag}` with `resolved_skill_version`). Written against the record type they hold, but sequence them after `writers` merges if the import record's `owns`/`level` move.
5. **Test churn outside the named files.** `check_factors`, `class_verdict` and `Spec.factors` change shape, so `guard_analysis_report.rs` (core), `guard_census_gateway.rs`, `verdicts.json` (rows get arm records instead of a `declared` list) and the helper `manifest` in `guard_analyze.rs` change with them. The row `c6_a_reference_store_with_new_locks_and_image_is_comparable` carries the ignore marker too and is mine.
6. **Budget.** Estimated $5 to $6 against the $8 cap; the schemas addition and the fixture rewrite are the risk.

## Go

Awaiting the coordinator's go.
