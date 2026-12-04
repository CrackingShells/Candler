# Writers

**Goal**: Every writer of the record writes it from the plan: the planner reads `Cell.levels` instead of rebuilding levels from values, the import writes one record per varying leaf with reference factors owning the leaves that map one to one onto them, and a forced resume keeps the stored record (critical)
**Estimate**: Sonnet, $3, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/record-writers`, worktree from `feat/treatment-record` after depth 5 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/manifest-v2` is merged into `feat/treatment-record`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[nl]` the coordinator's integration gate for depth 5 is recorded in the campaign README's trail
**Success Gates**:
- ⬜ A two-factor experiment (reference levels by `model.id` levels) is planned, run and recorded end to end through the binary, each run's `treatment` naming its levels (replaces `kt_two_levels_end_to_end`, deleted by `manifest_v2`)
- ⬜ The planner and the session read a cell's levels from `Cell.levels`; `level_of_cell`, `treatment_levels`, the `fresh_cells` rebuild, and `session.rs`'s `level_of` and `cells_of` are gone, and the plans they produced are unchanged (the existing `runner::` and `guard_run_plan` tests pass without edits to their expectations)
- ⬜ An imported run records one factor per varying leaf; a reference factor also owns the value leaves that map one to one onto it (for example `resolved_skill_version` beside `skills.htn-creator`), using `maps_one_to_one` moved here from `manifest/compare.rs`; the import's provisional record from `manifest_v2` is gone
- ⬜ A record written by the import and a record written by a native run of the same design agree on `{factor, owns}` for the reference factor: one test builds both and compares them
- ⬜ A forced resume keeps the record stored in the run, never recomputes it from an edited experiment file; a test edits the file between the two invocations and shows the stored record unchanged
- ⬜ A factor-level reference is resolved with its cell, so every reader of the resolution sees it as it sees a fixed one: its `sources[]` entry in the run manifest names the reference's own source (not `experiment_file`); a `ref:` build entry naming it builds from that level's pinned extraction (today it is refused with "the cell holds none"); and `JobSpec.references`, the planner's bridge for factor-level pins, folds into `Cell.levels` and the cell's `sources[]` and is gone. One test per reader shows a factor-level reference read as a fixed one is (`planner_cli_v0.md`, Not covered). The resolver's `reference_pin@1` finds references with `runner/references.rs::references_in`, moved to `resolve/reference.rs`, so it also sees a member of a whole `instructions.global` table; today its walk stops at `takes_reference(path)` and the two walks disagree (depth 4 gate)
- ⬜ `cargo nextest run -p candler-core -E 'test(/runner::|jobs::|import::|guard_run_plan|guard_import_mini/)'`, `cargo nextest run -p candler -E 'test(/^guard_ingest::|^guard_cli_run::/)'`, and `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` pass
**References**: the campaign README's Context and Gotchas; `__reports__/treatment-record/leaves/manifest_v2_v0.md`; code: `crates/candler-core/src/runner/plan.rs` (`level_of_cell`, `treatment_levels`, `fresh_cells`), `runner/session.rs` (`level_of`, `cells_of`), `crates/candler-core/src/import/manifest.rs` (the provisional record, `tracks_treatment`), `crates/candler-core/src/manifest/compare.rs` (`maps_one_to_one`, read and moved)
**Reuses**: `Cell.levels` and `treatment_of` from `candler-schemas` (no level is rebuilt from values); `maps_one_to_one` as it is, moved to the import writer; the existing resume path in the runner
**Removes**: `JobSpec.references`; `level_of_cell`, `treatment_levels`, the `fresh_cells` rebuild, `session.rs::level_of` and `cells_of`; the import's provisional record; `import/manifest.rs::tracks_treatment`; `maps_one_to_one` in `manifest/compare.rs` (moved, not copied) (corrected at the depth 6 gate: all but `JobSpec.references` and the provisional record were already gone at the base, and `session.rs::cells_of` stays because it builds `CellRun`)
**Verifier**: `spec-verifier`, one pass. Attack: a record that disagrees with the experiment file; an imported pin claiming a commit it does not have; a level recomputed from values anywhere in the runner; a forced resume that rewrites the record; `maps_one_to_one` left in both places; and accretion (a duplicated helper, a second way to do one thing, a dead path, a leftover shim with no named owner, a naive slow path)

Scope boundary: `crates/candler-core/src/{runner,jobs,import}/**`, the `ref:` entry lookup in `resolve/steps/image.rs` and the resolver's per-cell entry point (no other depth 6 leaf touches `resolve/`), the move of `maps_one_to_one` out of `manifest/compare.rs` (that function only; `readers` owns the rest of the file and works on it at the same depth, so the coordinator merges `writers` first and `readers` rebases), their guard files.

## Step 1: Architecture report and the coordinator's go
**Goal**: The shape of the change is agreed before code.
**Implementation Logic**:
Read the planner's level code, the session, the import writer and `maps_one_to_one` through colgrep. Write an architecture report sized to this leaf covering where each writer takes the record from, with a diagram; the import's per-leaf rule and where `maps_one_to_one` lands; the resume rule; what it reuses, what it deletes, and the alternatives it rejected. Send it to the coordinator and wait for the go; the coordinator reads it against `readers`' report at the same depth.
**Deliverables**: `__reports__/treatment-record/leaves/writers_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(runner): write the record from the plan`

## Step 2: The planner by level index, and the resume rule
**Goal**: The native path reads levels from the plan and keeps a stored record.
**Implementation Logic**:
Load the `designing-tests` skill. Write the resume guard first and see it red. Replace the level rebuilds with `Cell.levels` and delete them. Keep the stored record on a forced resume.
**Deliverables**: `runner/plan.rs`, `runner/session.rs`; the resume guard
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/runner::|jobs::|guard_run_plan/)'` (expected: PASS)
**Commit**: `refactor(runner): take each cell's levels from the plan`

## Step 3: The import's per-leaf record
**Goal**: Imported runs carry the same record as native ones.
**Implementation Logic**:
Write the guards of gates 2 and 3 first and see them red. Move `maps_one_to_one` to the import writer. Record one factor per varying leaf, and let a reference factor own the leaves that map one to one onto it. Delete the provisional record and `tracks_treatment`.
**Deliverables**: `import/manifest.rs`; `maps_one_to_one` moved; the guards
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/import::|guard_import_mini/)'` and `cargo nextest run -p candler -E 'test(/^guard_ingest::|^guard_cli_run::/)'` (expected: PASS)
**Commit**: `feat(importer): record one factor per varying leaf`

## Step 4: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test, unused helper, debug output, `allow(dead_code)` or new `pub` item with no caller outside tests. Write the leaf report: guards red then green, what was reused, what was deleted, any helper added with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/writers_v0.md`
**Consistency Checks**: `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` and `cargo check --workspace` (expected: PASS)
**Commit**: `reports(runner): close the record writers`
