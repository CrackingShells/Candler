# Writers: leaf report (v0)

---
type: findings
topic: treatment-record
date: 2026-12-04
version: v0
prior-version: none
---

Branch `feat/record-writers`. Commits: e0016481 (architecture), 4dfdeca8 (resume), ef6148f9 (import). The leaf stopped at its spend cap with the resolver work not started.

## Gates

| Gate | State | Evidence |
|:--|:--|:--|
| Forced resume keeps the stored record | done | `guard_run_plan::a_forced_resume_keeps_the_stored_record`: red (`["model"]` against `["model.id"]`), green after `Stored.treatment` |
| Import: one factor per varying leaf, reference owns its leaves | done | `guard_import_mini::a_reference_factor_owns_the_leaves_that_map_onto_it_as_a_native_one_does`; `it_two_versions_record_each_varying_path` now lists `plan.model`, `skills.htn-creator`; `maps_one_to_one` restored from `7cf87dcb^` into `import/manifest.rs`, once |
| Import and native agree | partly | native `{skills.htn-creator}` is a subset of the import's owns; equality cannot hold, the legacy leaves (`plan.skill_version`, `provenance.skill_version`, `resolved_skill_version`) exist only in an imported cell |
| Two-factor end to end; levels from `Cell.levels`; factor-level reference resolved with its cell | not done | see below |
| Scoped runs | pass | `runner::|jobs::|guard_run_plan` 15; `import::|guard_import_mini` 26; `guard_ingest::|guard_cli_run::` 31; clippy `-D warnings` on core and schemas clean |

Deleted: `provisional_record`; the `tracks_treatment`/`maps_one_to_one` names were already gone from `compare.rs`.

## `varying_paths` and held tables

The importer descends every object of `experiment.json` (`leaves`), so an imported cell holds flat leaves and no held-whole table; a factor is always at the leaf. An array is one leaf at its path. No test added for a table that cannot occur. The doc of `varying_paths` now names the import as its owner.

## Left, with the design in the architecture report

The per-tuple resolver call (F3): `Levels` as one resolution per reference-level tuple, `JobSpec.resolution` to `resolutions` (old spec refused, with its test), `JobSpec.references` and the `runner/references.rs` pre-pass deleted, `references_in` moved to `resolve/reference.rs`, `sources[]` and `ref:` for a factor-level reference, and the two-factor binary gate. `report.rs::treatment_key` is for readers.
