# Writers: leaf report (v0)

---
type: findings
topic: treatment-record
date: 2026-12-04
version: v0
prior-version: none
---

Branch `feat/record-writers`. Commits: e0016481 (architecture), 4dfdeca8 (resume), ef6148f9 (import). The leaf stopped at its spend cap with the resolver work not started.

## Commits

e0016481 architecture; 4dfdeca8 resume; ef6148f9 import; 5b879930 one walk (`references_in`, `replace_in` to `resolve/reference.rs`, `reference_pin@1` uses them); 314bec37 one resolution per reference-level tuple; 8be8defc two-factor gate.

## Gates

| Gate | Evidence |
|:--|:--|
| Forced resume keeps the stored record | `guard_run_plan::a_forced_resume_keeps_the_stored_record`, red (`["model"]`) then green |
| Import: one factor per varying leaf, reference owns its leaves | `guard_import_mini::a_reference_factor_owns_the_leaves_that_map_onto_it_as_a_native_one_does`; `maps_one_to_one` restored once, in `import/manifest.rs` |
| Native and import agree | native `owns` is a subset of the import's: the legacy leaves exist only in an imported cell |
| One walk | `guard_reference_pin::a_member_of_a_whole_instructions_table_is_pinned` |
| Factor-level reference read as a fixed one | `a_factor_level_reference_has_its_own_source` (`sources[]` names each level's source); `a_ref_entry_builds_from_a_factor_level_reference` (the lock is asked for each level's file) |
| One extraction per pin across tuples | `guard_reference_plan::cells_that_share_a_reference_share_one_extraction` (a fixed skill shared by the two tuples of the texts factor: `Arc::ptr_eq`, three extractions) |
| Old spec refused | `guard_job_orchestrate::t3_a_spec_with_one_resolution_is_refused`; key list in `t3_spec_has_no_levels_key` |
| Two-factor end to end | `guard_cli_run::a_reference_factor_crossed_with_models_is_recorded_level_by_level`: four sealed runs, four distinct pairs of levels |
| Scoped runs | core 156 and CLI 105 pass; `cargo check --workspace --all-targets` and clippy `-D warnings` clean |

## Deleted

`JobSpec.references`, `JobSpec.resolution`, `ReferencePins`, `pin_references`, `refuse_ground_truth` (the resolver's `ground_truth@1` now scans every tuple's pins), `Levels::pinned` over written tables, the provisional import record.

## Added, with reason

`Resolved`/`Tuple`, `resolve_each` (one per-tuple entry point for `run`, `resolve` and the guards), `repin` over resolutions, `PlanOutcome.resolutions` (a cell's resolution by index). `FileValues::relative_to` reads the members of a whole `instructions.global` table.

## Left

Item 5 is done: the import's reference factor also owns each `inputs.<kind>` leaf whose list of that kind's entries maps one to one onto its levels (mini corpus: `inputs.script`, `inputs.skill`; the server inputs do not vary). The path rule mirrors `manifest/compare.rs::flatten` (readers owns it), in a comment.

## Not covered

`candler resolve` prints only the first tuple's values (the settings are the same under every tuple). `report.rs::treatment_key` is for readers.

A leaf the import rule's `resolved` key names is owned by its reference without the `maps_one_to_one` test: that is by rule.
