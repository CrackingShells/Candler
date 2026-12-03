# Planner and CLI

**Goal**: The planner pins each distinct reference once, stages every reference from its driver layout, refuses a reference with no layout, and the CLI run, resolve, preflight and refusal paths carry references end to end while the old form still runs through the shim (critical)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/reference-planner`, worktree from `feat/treatment-record` after depth 3 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/reference-resolver` and `feat/driver-layouts` are merged into `feat/treatment-record`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[nl]` the coordinator's integration gate for depth 3 is recorded in the campaign README's trail
**Success Gates**:
- ⬜ A plan whose cells share a reference pins and extracts it once per process (a test shows `PinStore::held(pin)` is the same `Arc` across the cells that share it, by `Arc::ptr_eq`, and counts one extraction per distinct reference; the detached supervisor pins again into its own store and checks each digest against the recorded pin through `runner/plan.rs::check_facts`); two levels with an equal pin are refused, as two treatment levels with an equal pin are today
- ⬜ Staging lays out each reference from `HarnessDriver::layout`, reading the resolver's extraction; `skill_files` and `CellRun.treatment_source` no longer archive a tree themselves; a test stages one laid-out skill against a rendered file at the same path and sees `stage_cell`'s collision refusal (none exists today)
- ⬜ `--set` reference values go through `FileValues::relative_to(cwd)`, as `request_settings` does for `request.treatment`, and the `config.cwd` join in `reference_pin@1` is deleted; a test shows a `--set` reference and a file reference at the same directory give one pin
- ⬜ R1: a reference at a path with no layout is refused at planning with `config.reference_not_laid_out`, in the `refuse_unanswered` pattern, except a path that `names_another_harness` says belongs to another harness, which stays unused as today; a directory reference at a target the layout makes a file is refused at planning too; R1 is written here (it cannot be written on the base), seen red, then green
- ⬜ An experiment file with `instructions.global.claude-code` references as factor levels plans, stages them at the instruction-file layout and runs through the binary, beside the `[treatment]` table `ExperimentFile::build` still requires; the no-skill run half of G7 goes green in `manifest_v2`, which removes that requirement, and the analysis half stays with `readers`
- ⬜ The old `[treatment]` form still runs end to end through the shim: `guard_cli_run`, `guard_cli_refusal` and `guard_golden_design` pass unchanged
- ⬜ `cargo nextest run -p candler-core -E 'test(/runner::|jobs::|guard_run_plan|guard_job_orchestrate/)'`, `cargo nextest run -p candler -E 'test(/^guard_cli_run::|^guard_cli_refusal::|^guard_golden_design::/)'`, and `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` pass; the new code is appended to `docs/contract/codes.toml`
**References**: the campaign README's Context and Gotchas; the depth 3 leaf reports `reference_resolver_v0.md` and `driver_layouts_v0.md`; code: `crates/candler-core/src/runner/plan.rs` (`treatment_levels`, `fresh_cells`, `check_facts`), `runner/exec/mod.rs` (`skill_files`, `treatment_source`, `stage_cell`), `runner/session.rs`, `jobs/orchestrate/config.rs` (`group_key`, `files_digest`), `resolve/paths.rs` (`refuse_unanswered`), `crates/candler/src/commands/{preflight,run,resolve,refusal}.rs`
**Reuses**: `reference_pin@1` and its single extraction; `HarnessDriver::layout`; `resolve/paths.rs::refuse_unanswered` for R1; `stage_cell`'s collision refusal; `runner/plan.rs::check_facts` for a moved tag on replay; the existing equal-pin refusal, generalised from treatment levels to references
**Removes**: the per-cell skill archive in `skill_files`; the treatment-only resolution loop in the planner, replaced by one pin per distinct reference. `level_of_cell`, `treatment_levels` and the `fresh_cells` rebuild stay until `writers` replaces them with `Cell.levels`.
**Verifier**: `spec-verifier`, one pass. Attack: a reference path silently ignored; a level resolved twice or two levels sharing a pin; the old form no longer translated during the expand phase; a stage step that re-archives a tree; `group_key` or `files_digest` reading the typed treatment where the pin in the values already says it; and accretion (a duplicated helper, a second way to do one thing, a dead path, a leftover shim with no named owner, a naive slow path)

Scope boundary: `crates/candler-core/src/runner/**`, `crates/candler-core/src/jobs/**`, `crates/candler/src/commands/{preflight,run,resolve,refusal}.rs`, their guard files, and `docs/contract/codes.toml`. No import, analysis or comparison changes.

## Step 1: Architecture report and the coordinator's go
**Goal**: The shape of the change is agreed before code.
**Implementation Logic**:
Read the planner, the orchestrator config and the staging code through colgrep, and the depth 3 reports. Write an architecture report sized to this leaf covering:
- where distinct references are collected and pinned once, with a diagram from plan to staging;
- how staging reads the layout and the extraction;
- where R1 is raised;
- how `group_key` and `files_digest` read pins from values;
- what it reuses, what it deletes, and the alternatives it rejected.

Send it to the coordinator and wait for the go; the coordinator reads it against `import_rules`' report at the same depth.
**Deliverables**: `__reports__/treatment-record/leaves/planner_cli_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(runner): plan and stage references`

## Step 2: One pin per reference, and the layout refusal
**Goal**: The planner pins once and refuses what it cannot lay out.
**Implementation Logic**:
Load the `designing-tests` skill. Write the guards of gates 1 and 3 first and see them red. Collect the distinct references of the plan, pin each once, and share the result with every cell. Generalise the equal-pin refusal. Raise `config.reference_not_laid_out` in the `refuse_unanswered` pattern when `layout` returns `None`. Move `group_key` and `files_digest` to the pins in the values. R1 is written before the refusal and seen red.
**Deliverables**: `runner/plan.rs`, `jobs/orchestrate/config.rs`; the code row; R1
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/runner::|jobs::|guard_run_plan|guard_job_orchestrate/)'` (expected: PASS)
**Commit**: `feat(runner): pin each distinct reference once`

## Step 3: Staging from the layout, and the CLI end to end
**Goal**: A no-skill study runs through the binary, and the old form still does.
**Implementation Logic**:
Write the run half of G7 first and see it red. Stage each reference from `layout` and the extraction; drop the per-cell archive in `skill_files`. Carry references through `preflight`, `run`, `resolve` and `refusal`. Run the old-form guards unchanged.
**Deliverables**: `runner/exec/mod.rs`; the CLI commands; the G7 run row
**Consistency Checks**: `cargo nextest run -p candler -E 'test(/^guard_cli_run::|^guard_cli_refusal::|^guard_golden_design::/)'` (expected: PASS)
**Commit**: `feat(runner): stage every reference from its driver layout`

## Step 4: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test, unused helper, debug output, `allow(dead_code)` or new `pub` item with no caller outside tests. Write the leaf report: guards red then green, with messages; what was reused; what `writers` still has to replace; any helper added, with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/planner_cli_v0.md`
**Consistency Checks**: `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` and `cargo check --workspace` (expected: PASS)
**Commit**: `reports(runner): close the planner and CLI`
