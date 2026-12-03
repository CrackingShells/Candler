# planner_cli: leaf report (v0)

---
type: findings
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
---

Branch `feat/reference-planner`. Commits: `1b846a04` and `213aa3e2` (architecture report and the go), `934d7c3e` (code, steps 2 and 3), this report.

## Gates

| Gate | Evidence |
|:--|:--|
| 1 once per process, equal pins refused | `guard_reference_plan::cells_that_share_a_reference_share_one_extraction` (4 cells, 3 distinct references: `Arc::ptr_eq` of `PinStore::held` for the shared skill, 3 distinct extractions); `two_levels_with_one_pin_are_refused`. Both were red before the planner swapped tables for pins (`cell value for `instructions` cannot be used: ... did not match any variant of untagged enum InstructionText`, the raw table). The supervisor pins again and refuses a moved tree: `PlanError::Changed` through `plan::differ` (see Deviations) |
| 2 staging from the layout, collision | `guard_config_check::a_reference_laid_out_over_a_rendered_file_is_refused`; bite shown: with the check off the run fails with `cannot write a workspace file: File exists` and not the refusal's words. `skill_files`, `CellRun.treatment_source` and the `git archive` are removed |
| 3 `--set` | `preflight::tests::a_set_reference_and_a_file_reference_read_one_directory`; red with the routing removed (`left: "shared"`), green with it; `guard_reference_pin::the_set_route_and_the_file_route_give_one_pin` now reads its `--set` value through `relative_to(cwd)` as `request_settings` does. `config.cwd` join and `reference::absolute` deleted (and the two shim calls) |
| 4 R1 | `guard_reference_plan::a_reference_no_harness_lays_out_is_refused` (red: plan accepted; green: `config.reference_not_laid_out`), `another_harnesss_instruction_reference_stays_unused`, `a_tree_of_the_other_kind_is_refused` (a directory at the instruction file, a file at a skill directory) |
| 5 factor-level instruction references run | `guard_cli_run::instruction_references_as_factor_levels_run_as_two_cells`: two cells sealed through the binary, each manifest holds its file's digest and no written source, beside `[treatment]` |
| 6 old form | `guard_cli_run`, `guard_cli_refusal`, `guard_golden_design`: 32 pass, no test of theirs changed except that `guard_job_orchestrate` t3 lost its `treatment_source` assertions (the field is gone) |
| 7 commands | `cargo nextest run -p candler-core -E 'test(/runner::\|jobs::\|guard_run_plan\|guard_job_orchestrate/)'` 23 pass; the CLI filter 32 pass; wider filter (`guard_reference`, `guard_config_check`, `guard_treatment`, `guard_resolve`, `guard_image`, `guard_controls`, `guard_egress`, `guard_session`, `guard_job_runtime`, `guard_ground`) 81 pass; clippy `-D warnings` on both crates and `cargo check --workspace --tests` clean; contract pages re-blessed (`config.reference_not_laid_out` appended under `[runner]`) |

## Reused, added

- Reused: `PinStore`, `Pinned::root`, `ReferenceRefusal` (one new constructor, `not_local`, which the step now uses too, so a URL has one message), `FileValues::relative_to`, `HarnessDriver::layout`, `names_another_harness`, `stage_cell`'s collision refusal, `BuildContext::walk` and `skip_git` for the tree walk, `plan::differ` for the deviation, `equal_levels`' pattern.
- Added with a reason: `runner::references` (`pin_references`, `ReferencePins`, `repin`, `extraction_of`, `references_in`, `replace_in`: one place the cells' references are found and pinned; `instructions.global` is held whole in a cell, so the members of that table are references too and `references_in` is the one reader of that fact); `PlanError::{Reference, Pin, ReferenceNotLaidOut}`; `Runtime.pins`; `JobSpec.references`; `Levels::with_references`; `reference_files` in `exec` (no routine read an extraction into `PreparedFile`s).

## Deviations from the spec and the rulings

1. **Steps 2 and 3 are one commit.** The planner, the job spec and the stager are one compile unit (the resolver leaf did the same).
2. **`JobSpec.references` exists**, against the preference to derive from `levels`. Reason: the planner reads the cells, which hold every reference (fixed or a factor level) as the written table and override the resolution's value at that path, so a `[fixed]` reference was never pinned in a cell either; a resolution cannot carry the several levels of one factor, as `sources[]` has one entry per path. The retired `[treatment]` pin, which only a resolution holds, is derived from `levels` and `sources[]` as ruled (`ReferencePins::held`); that part goes with the shim.
3. **`check_facts` is not extended.** The supervisor's check reuses `plan::differ`, the helper `check_facts` is built from, and `PlanError::Changed`, and it refuses regardless of `--force` (a runner must not stage a tree other than the pinned one). A replayed cell whose stored pin is no longer held is read at the stored commit (`extraction_of`), as the archive did; `check_facts` still reports a moved tag through the typed treatment, which the shim keeps until `manifest_v2`.
4. **`group_key` drops the typed-treatment string.** The shim's pin at `skills.<name>` carries what it added for any treatment that stages a skill; a treatment with no pin stages nothing, so cells that differed only in that name now share a check group, and the check reads the same files. `manifest_v2` removes the typed root.
5. **`stage_cell` lost its `scratch` argument** (it held the archive); it kept `cell`, which the stager reads for the source of a pin it must read again.
6. **R1 returns `PlanError`, not `DriverError`** (the type is in `candler-harness`), as the coordinator ruled.
7. A reference at a path the harness lays out nowhere is unreachable with the two real drivers (any registered other harness is exempt, an unregistered key is refused by `agent_config::instructions` first), so the layout-`None` guard uses the stand-in `QuietDriver`, whose default layout lays out skills only.

## What `writers` and `manifest_v2` still replace

- `writers`: `treatment_levels`, `level_of_cell`, `Levels` as one resolution per treatment level and the `fresh_cells` rebuild, which `Cell.levels` replaces; `JobSpec.levels`.
- `manifest_v2`: the typed `treatment` root and `[treatment]` (the file still requires it, so the no-skill half of G7 stays red), the shim (`legacy.rs`, `TreatmentIdentityStep`, `ReferencePins::held`'s resolution half, the ground truth's fallback pin), `skills()` and its 14 fakes; `request.treatment` in `request_settings` and `input_for_level`.
- Not covered, with the owner:
  - `JobSpec.references` folds into `Cell.levels` and `sources[]` (writers).
  - A factor-level pin's `sources[]` entry says `experiment_file`, not the reference's source (writers).
  - A `ref:` build entry that names a factor-level reference is refused with a misleading "the cell holds none" (writers, once levels go through the resolver).
  - `runner::references::pin_reference` duplicates `legacy.rs::reference_at` (manifest_v2, as a `Reference` constructor in `candler-schemas` when `legacy.rs` goes).
  - `exec/mod.rs::is_executable` is a third copy of the `0o111` check: the other two are `gather.rs` (inline) and `import/read.rs` (private, import_rules' scope); left, noted.
  - `candler resolve` declares no input, so its ground truth is empty and it scans nothing after `pin_references`; only `run` does.
- Hand-offs seen: the `CANDLER_RUN=skill-archive` marker check in `guard_cli_run` now checks `reference-pin`, and was seen to find a planted process.

## Verifier round 1 (fixes)

| Point | Fix |
|:--|:--|
| 1 ground truth | `GroundTruth::exposures_in` is the one scan (the step uses it too); `ReferencePins::refuse_ground_truth` after `pin_references` in `run`; guards `a_level_holding_an_evaluator_only_input_is_refused` and `guard_ground_truth_cli::run_refuses_a_factor_level_that_holds_the_ground_truth` (red with the call removed). New `PlanError::GroundTruth` delegates to the existing code |
| 2 moved tag | `answers` masks pins when matching cells, `check_facts` compares the pins at reference paths (`check_pins`); guard `a_moved_tag_of_a_fixed_reference_is_refused_on_resume` (red without `check_pins`) |
| 3 silent ignore | `refuse_unlaid` refuses a non-reference where the layout is a directory, with `config.reference_not_laid_out`; guard row for a text, a number and a list |
| 4 whole-table factor | `refuse_equal_references` reads the references in each level's value; guard red on the old code |
| 5 | staging guard `each_cell_is_staged_with_its_own_instruction_file` (red with the layout lookup off); supervisor refusal `a_tree_that_moved_since_the_plan_is_refused_by_the_supervisor` (red with the comparison off) |
| 6 | marker is `reference-pin` |
| 7 | `pin_of` and `repin` crate-private; `held` skips a resolver pin the file's references already gave (test red on the old dedupe) |
