# Manifest v2

**Goal**: The one break of the campaign: `candler-schemas` retires the old treatment forms and adds `Plan.footprints`, `Cell { values, levels }`, `ExperimentFile::treatment_of` and the `run-manifest/2` record `treatment: [{factor, owns, level}]`; the next commit moves every crate onto it, deletes the expand-phase shims, removes `skills()` and `SkillTree`, and refuses the old form with a code that shows the new one (critical)
**Estimate**: Sonnet, $5, cap $10. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/manifest-v2`, worktree from `feat/treatment-record` after depth 4 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/reference-planner` and `feat/reference-import` are merged into `feat/treatment-record`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[nl]` the coordinator's integration gate for depth 4 is recorded in the campaign README's trail, and the inventory's rows for depths 2 to 4 are ticked
**Success Gates**:
- ⬜ `ExperimentFile::build` keeps `Plan.footprints` (one sorted set per declared factor, as `footprint` computes them); `cells()` yields `Cell { values, levels }`; `ExperimentFile::treatment_of(cell)` returns `[{factor, owns, level}]`, where `level` holds the cell's resolved values at the owned leaves (a reference level is its pin, never its `source`)
- ⬜ For the three broken shapes of R01 (`model {id, effort}` levels, a fixed `model.effort` under a `model {id}` factor, a factor at `prompt.values.a` under a held table), unit tests in `candler-schemas` show `treatment_of` gives the footprint the plan's table states, not a prefix of the factor path
- ⬜ `RunManifest` carries `treatment` in place of `factors`, outside the cell digest (`NUISANCE_PATHS`), under the tag `run-manifest/2`; the typed root `treatment` is gone from `Comparable` and `RESERVED_ROOTS`; a `run-manifest/1` record is refused with `format.schema_tag_mismatch`, whose message says to re-import or rerun
- ⬜ `TreatmentRef`, `TreatmentSpec`, `REQUEST_TREATMENT`, `TREATMENT_SOURCE_PREFIX`, the `treatment:` grammar, `treatment_identity@1`, `SkillTree` and `HarnessDriver::skills()` are gone; the retired-names sweep of the campaign README prints nothing
- ⬜ An old `[treatment]` table or a `request.treatment` value is refused with a dedicated code (proposed `config.treatment_form_retired`) whose message shows the equivalent reference at `skills.<name>`; a guard row shows it through the binary
- ⬜ The schemas commit touches only `crates/candler-schemas/` and carries `feat(schemas)!` with a BREAKING CHANGE footer holding a before/after experiment file and the Rust API changes of the campaign (`TABLE_VALUED_PATHS` left the public API; `Instructions` values became `InstructionText`); the schemas are regenerated and drift passes without the bless variable
- ⬜ With the `[treatment]` requirement gone from `ExperimentFile::build` and `ComparableBuilder::build`, an experiment file whose only factor is an `instructions.global.claude-code` reference, with no skill, plans, stages and runs through the binary (the run half of G7, moved here from `planner_cli`; the analysis half and the un-ignore stay with `readers`)
- ⬜ `cargo check --workspace --all-targets`, `cargo nextest run -p candler-schemas`, `cargo nextest run -p candler-core -E 'test(/resolve::|runner::|jobs::|import::|guard_resolve|guard_treatment_|guard_import_mini|guard_run_plan/)'`, `cargo nextest run -p candler -E 'test(/^guard_cli_run::|^guard_cli_refusal::|^guard_ingest::|^guard_golden_design::/)'`, the three harness crates' tests, and `cargo clippy --workspace --all-targets -- -D warnings` pass; the rows still owned by `readers` stay ignored
**References**: the campaign README's Context, Gotchas and Success Gates (the retired-names sweep); `__reports__/treatment-record/inventory.md`; the depth 2 to 4 leaf reports; CONTRIBUTING.md §Versioning and §Commit messages; code: `crates/candler-schemas/src/execution.rs` (`build`, `cells`, `footprint`, `leaves_of`, `RESERVED_ROOTS`, `varying_paths`), the run manifest and `Comparable` types in `candler-schemas`, `crates/candler-harness/src/{skills,driver}.rs`, every `impl HarnessDriver` listed in `driver_layouts_v0.md`
**Reuses**: `footprint` and `leaves_of` as they are (the plan keeps what they return, nothing recomputes it); `check_overlaps`; `ReferencePin` from `reference_schemas`; `HarnessDriver::layout` (every fake moves to it); the existing `format.schema_tag_mismatch` refusal; the refusal catalogue for the new code
**Removes**: the retired names of gate 4; the planner's per-treatment-level code only where the typed root's removal leaves it dead or uncompilable (re-keying the planner on `Cell.levels` stays with `writers`); `runner/references.rs::pin_reference` and `resolve/legacy.rs::reference_at`, two readers of a `Reference` from its wire form, folded into one `Reference` constructor in `candler-schemas` when `legacy.rs` goes; the preflight translation of `[treatment]` and `request.treatment` (from `reference_resolver`); the import rules' `[treatment]` translation (from `import_rules`); the `jobs.treatment_unset` row is lifted in `codes.toml`. Left on purpose, each with its owner: a record accessor that gives readers today's factor paths from `treatment` (owned and deleted by `readers`); the import's provisional record, one factor per varying path (replaced by `writers`); `varying_paths` while the accessor still calls it (removed by `readers`)
**Verifier**: `spec-verifier`, one pass. Attack: any retired name left, in code, tests, fixtures or docs outside the sweep's exclusions; a digest field changed beyond the typed root (a check run once against the old vectors shows every new comparable body equals the old one with its `treatment` key removed and, where it held a skill, that skill's reference added at `skills.<name>`; nothing else moves, the leaves the reference owns included); the schema tag and the version bump; a shim deleted without its guards moving to the new form; a `treatment_of` caller that recomputes a footprint; and accretion (a duplicated helper, a second way to do one thing, a dead path, a leftover shim with no named owner, a naive slow path)

Scope boundary: commit 2 touches only `crates/candler-schemas/`. Commits 3 and 4 touch what the break forces to compile and pass, anywhere, and nothing else: the readers' logic (`manifest/compare.rs`, `analysis/**`, `commands/analyze.rs`) changes only through the accessor.

## Step 1: Architecture report and the coordinator's go
**Goal**: The break and its migration are agreed before code.
**Implementation Logic**:
Read `build`, `cells`, the run manifest, `Comparable` and every caller of the retired names through colgrep, and the inventory. Write an architecture report sized to this leaf covering:
- the new types and the record, with a diagram from `build` to `treatment_of` to the manifest;
- the before/after experiment file the footer will carry;
- the migration list by crate, with each fake driver;
- each shim deleted and each one left, with its owner;
- the alternatives it rejected (for example keeping `factors` beside `treatment`).

Send it to the coordinator and wait for the go.
**Deliverables**: `__reports__/treatment-record/leaves/manifest_v2_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(schemas): plan the record's schema break`

## Step 2: The break in candler-schemas
**Goal**: The schemas crate holds the new record and none of the old forms.
**Implementation Logic**:
Load the `designing-tests` skill. Write the unit tests of gate 2 first and see them red. Keep `footprints` in `Plan`; yield `Cell { values, levels }`; add `treatment_of`. Replace `factors` with `treatment` and bump the tag to `run-manifest/2`. Remove the typed root and the old forms; recognise a `[treatment]` table or `request.treatment` value only to return the specific error the core maps to the new code. Regenerate the schemas. Write the BREAKING CHANGE footer with the before/after file; it also says that `candler_schemas::execution::TABLE_VALUED_PATHS` left the public API (depth 2 renamed it `HELD_WHOLE_PATHS`, crate-private; `takes_reference` is the public question).
**Deliverables**: `Plan.footprints`, `Cell`, `ExperimentFile::treatment_of`, the `treatment` record, the retired-form error; regenerated schema files
**Consistency Checks**: `cargo nextest run -p candler-schemas` and `cargo nextest run -p candler-schemas drift` without the bless variable (expected: PASS)
**Commit**: `feat(schemas)!: record what each run receives as its treatment`

## Step 3: Move every crate onto the record
**Goal**: The workspace compiles on the new schemas with no shim left but the named ones.
**Implementation Logic**:
Write the native writer's call: the manifest's `treatment` comes from `treatment_of`. Write the import's provisional record and the readers' accessor, each with a doc comment naming its owner. Delete both translation shims, `resolve/legacy.rs` among them. Remove `skills()` and `SkillTree`, and move every fake driver to `layout`. Map the retired-form error to `config.treatment_form_retired` with a message that shows the reference form; lift `jobs.treatment_unset`. Add the guard row of gate 5.
**Deliverables**: the native writer in `runner/`; the accessor; the provisional import record; the harness crates and every fake; the code rows; the gate 5 row
**Consistency Checks**: `cargo check --workspace --all-targets` (expected: PASS)
**Commit**: `refactor(api)!: build every crate on the treatment record`

## Step 4: Move the fixtures and sweep the old names
**Goal**: Tests and fixtures speak the reference form, and no retired name is left.
**Implementation Logic**:
Rewrite every fixture and test file the inventory lists for the old form into the reference form, keeping each test's question. This includes the import oracle: `gen_vectors.py`'s legacy rules move to `[[reference]]` and `tests/oracle/vectors/cell_digest.toml` is regenerated, read by `guard_import_mini` and `guard_seams`. Run the retired-names sweep from the campaign README and fix what it prints. Run the scoped suites of gate 7.
**Deliverables**: the migrated fixtures and tests; the inventory's rows for this leaf ticked
**Consistency Checks**: the retired-names sweep prints nothing, and the suites of gate 7 pass (expected: PASS)
**Commit**: `test(api): write every fixture in the reference form`

## Step 5: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test, unused helper, debug output, `allow(dead_code)` or new `pub` item with no caller outside tests. Write the leaf report: guards red then green; the shims deleted and the ones left, each with its owner; the digest check; any helper added, with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/manifest_v2_v0.md`
**Consistency Checks**: `cargo clippy --workspace --all-targets -- -D warnings` (expected: PASS)
**Commit**: `reports(schemas): close the record's schema break`
