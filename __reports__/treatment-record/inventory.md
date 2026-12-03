# Inventory of the treatment form and the path-only factor record

Transient: the campaign's last leaf (`integration`) deletes this file with every row ticked in its last committed version. Base `df2fbd27` (the worktree was cut from `feat/treatment-record`, which is that commit plus the roadmap).

**Old forms listed.** The `[treatment]` skill checkout (`TreatmentSpec`, `request.treatment`), the typed root `treatment` (`TreatmentRef` in `Comparable`), the `treatment:` build-context entry (`TREATMENT_SOURCE_PREFIX`), `treatment_identity@1`, `SkillTree` / `HarnessDriver::skills`, and the path-only factor record (`RunManifest.factors: Vec<FieldPath>`, `varying_paths`, and every reader that rebuilds ownership from paths).

**How to read a row.** `Owner` is the leaf whose file set (campaign README, "Order and ownership") contains the file. `A -> B` means two leaves touch the file at different symbols or depths (A first). `UNOWNED` means no leaf's file set contains the file; those rows are repeated in "Spec defects: unowned files" and no owner is assigned. Line numbers are on `df2fbd27`. Tick column is `[ ]` until the owner migrates the row.

Leaves: `design_amendment`, `guards`, `reference_schemas` (schema), `reference_resolver`, `driver_layouts`, `planner_cli`, `import_rules`, `manifest_v2`, `writers`, `readers`, `integration`.

## F1. The experiment file and `request.treatment`

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F1.1 | crates/candler-schemas/src/execution.rs | `TreatmentRef` 551-575, `TreatmentSpec` 589-660 (`reference()`, `From<TreatmentRef>`) | The two types of the skill checkout: `{name, tag?, commit?}` and `{.., source?}` | reference_schemas (add reference type) -> manifest_v2 (remove) | [ ] |
| F1.2 | crates/candler-schemas/src/execution.rs | `RawExperimentFile.treatment` 1194-1197, `ExperimentFile.treatment` 1268, `ExperimentFile::new` 1294 (`impl Into<TreatmentSpec>`), the optional-treatment constructor 1308-1328 (`MissingField{treatment}` unless a factor is `request.treatment`), accessor `treatment()` 1496, `TryFrom` 1215-1250 | The experiment file's `[treatment]` table and the rule that either it or a `request.treatment` factor must exist | reference_schemas -> manifest_v2 | [ ] |
| F1.3 | crates/candler-schemas/src/execution.rs | `ExperimentFile::build` 1314-1380, `footprint` 1567, `check_overlaps` 1578, `Plan` 1147, `cells()` 1522, `leaves_of` 685 | Computes one footprint per owner and keeps only `Plan{fixed, levels, caps}`; `cells()` drops level indices. The producer of the lost ownership | reference_schemas | [ ] |
| F1.4 | crates/candler-schemas/src/execution/paths.rs | `REQUEST_TREATMENT` 46, `TREATMENT` 137, asserts 168, 199 | Names the setting and the typed root | reference_schemas -> manifest_v2 | [ ] |
| F1.5 | crates/candler-schemas/schema/experiment.schema.json | `TreatmentSpec` def 197, `treatment` property; `PerRunCaps` text 164 ("a treatment condition", design-of-experiments sense, keep) | Generated JSON schema of the experiment file | reference_schemas -> manifest_v2 | [ ] |
| F1.6 | crates/candler/src/commands/preflight.rs | `check_factors` 145-240 (treatment table level fields via `TREATMENT_FIELDS`), `input_for_level` 273-283, `request_settings` 293-340 (`file.treatment()` becomes `request.treatment`, `--set request.treatment`), `RETIRED_TREATMENT_SOURCE` 33-34, 248-250, test text 440 | Turns the file's `[treatment]` and a factor of `request.treatment` into the setting the resolver reads | planner_cli | [ ] |
| F1.7 | crates/candler/src/commands/resolve.rs | imports 28, 35; `treatment_levels` call 275; `check_factors` 240; test labels `treatment:lock` 350-369 (a provenance label, not the prefix) | One resolution per treatment level | planner_cli | [ ] |
| F1.8 | crates/candler/src/commands/run.rs | imports 37, 46; `treatment_levels` 180; `check_factors` 163; doc 13 | Same, for `run` | planner_cli | [ ] |
| F1.9 | crates/candler/src/commands/refusal.rs | `RETIRED_TREATMENT_SOURCE` error 24, `config.retired_setting` row 238-240 | Message points to `[treatment] source` | planner_cli | [ ] |
| F1.10 | README.md | lines 20, 31, 65-66 | Prose: "the treatment under test", "treatment repository". The one README line is `design_amendment`'s; other lines use the new meaning | design_amendment | [ ] |
| F1.11 | __design__/architecture.md | §Treatment (near 262), class table (610-626), §Run manifest (1157-1210), I6-I8 (1591-1623) | The design text that states the old form (outside the sweep's three trees) | design_amendment | [ ] |

## F2. `source` path rewriting

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F2.1 | crates/candler-core/src/resolve/layers.rs | `relative_to` 62-95 (the branch for `request.treatment` calls `treatment_source_under` 72-73; the `treatment:` skip 80-92), `treatment_source_under` 430-440, imports 21-22 | Makes a treatment's `source` absolute against the file's directory; leaves `treatment:` entries as written | reference_resolver | [ ] |
| F2.2 | crates/candler-core/src/resolve/preflight.rs | whole file | Checked: no treatment site (the spec names it; rewriting lives in `layers.rs`). No row to tick | reference_resolver | [ ] |
| F2.3 | crates/candler-core/src/resolve/paths.rs | request-key row `REQUEST_TREATMENT` 255-259, typed-root row `TREATMENT` 458-462, prefix row 479-483, imports 18-20, `NO_PATH` skills text 108-109, comment 561, `AgentSetting::Skills` arm 600 | The registry of paths: `request.treatment` as a request key, `treatment` as a typed root, `treatment:` as a prefix, skills as "no configuration path" | reference_resolver | [ ] |
| F2.4 | crates/candler/src/commands/preflight.rs | `input_for_level` 273-283 | A level's `source` relative to the experiment file or the working directory | planner_cli | [ ] |

## F3. Pinning

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F3.1 | crates/candler-core/src/resolve/steps/identity.rs | `TreatmentIdentityStep` 141-221 (`treatment_identity@1` 155, marker 37), `skill_tree_refusal` 228-255 (`skill_tree@1` 212), checkout-subtree helpers 287-410 (`RecordDir::temp("treatment-tree")` 400), `HarnessIdentityStep` (same file, no change) | Derives the typed root `treatment` from `request.treatment`: resolves tag to commit, checks the skill tree exists at the commit, extracts trees | reference_resolver | [ ] |
| F3.2 | crates/candler-core/src/resolve/steps/mod.rs | `Services.skills: SkillTree` 36-37, registration 63-68, doc 1, 25, 41 | Registers the step, passes the layout | reference_resolver | [ ] |
| F3.3 | crates/candler-core/src/resolve/steps/image.rs | `read_value(TREATMENT / REQUEST_TREATMENT)` 302-316, `TreatmentRef`/`TreatmentSpec` imports 14, doc 76 | Reads the pinned commit and the source to extract build inputs | reference_resolver | [ ] |
| F3.4 | crates/candler-core/src/runner/plan.rs | `check_facts` 1108-1143 (stored `treatment()` against the fresh `treatment` value), `reference_of` 494-503 | Compares the stored tag-to-commit pin on resume | planner_cli | [ ] |
| F3.5 | crates/candler-core/src/runner/exec/mod.rs | `skill_files` 317-356 (`comparable.treatment()`, `commit.is_none()`, `cell.treatment_source`) | Archives the pinned tree per cell at run time (the per-cell re-archive the design removes) | planner_cli | [ ] |
| F3.6 | crates/candler-core/src/runner/exec/cell.rs | `CellRun.treatment_source` 31-33, 59, 68 | Carries the checkout path to execution | planner_cli | [ ] |

## F4. The typed root `treatment` (`Comparable`, `RESERVED_ROOTS`, `check_sources`, `group_key`, `files_digest`)

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F4.1 | crates/candler-schemas/src/execution.rs | `RESERVED_ROOTS` 1926, `ComparableBody` 1936-1945, `RawComparable` 1982-2030, `Comparable` 2033 (+`builder`, `assemble`, accessor `treatment()` 2242), reserved-root check 2136, `ComparableBuilder` 2301-2405 (`treatment` setter 2327, wire key 2362, `MissingField` 2398), JSON-schema `$comment` 2660, `under_typed_root` 2752, `check_sources` 2766 (`("treatment", true)` 2798) | The typed root: hashed into the cell digest, required, with a source entry | manifest_v2 | [ ] |
| F4.2 | crates/candler-schemas/schema/run-manifest.schema.json | `comparable.treatment` 35-37, `TreatmentRef` def, text 5 | Generated schema of the cell | manifest_v2 | [ ] |
| F4.3 | crates/candler-core/src/manifest/compare.rs | `TYPED_ROOTS` 52-54, 121, `part_json` map `("treatment", ..)` 277, doc 5, 257 | The comparison treats `treatment` as a whole-root part | readers | [ ] |
| F4.4 | crates/candler-core/src/jobs/orchestrate/session.rs | `TYPED_ROOTS` 53, 486 (`TREATMENT` import 49) | Typed roots excluded from values when a cell is rebuilt | planner_cli | [ ] |
| F4.5 | crates/candler-core/src/jobs/orchestrate/config.rs | `files_digest` 131-162, `group_key` 315-328 (`serde_json::to_string(comparable.treatment())` hashed into the config-check group) | The start check runs once per (image, files, inputs, command, environment, treatment) | planner_cli | [ ] |
| F4.6 | crates/candler-core/src/jobs/orchestrate/controls.rs | control cell 915-930 (`"treatment": {"name": "control"}`, `paths.extend(["harness","treatment"])`) | The control's hand-built `Comparable` and sources | planner_cli | [ ] |
| F4.7 | crates/candler-core/src/runner/plan.rs | `check_roots` 1076-1100, `check_facts` 1126-1143 (typed-root compare), `reference_of` 494 | Resume check of the stored typed root | planner_cli | [ ] |
| F4.8 | crates/candler-core/src/import/raw.rs | `UNRECORDED` treatment 42-45, cell 443-460 (`TreatmentRef::new`), source entry 475, 495 | Raw runs get a `treatment` named `unrecorded` | import_rules | [ ] |
| F4.9 | crates/candler-core/src/import/manifest.rs | `TreatmentRef` 8, build 292-344 (`builder.treatment(treatment_ref)`), source entry 669-717 | Imported cells get the typed root from the rules' treatment pointer | import_rules | [ ] |
| F4.10 | crates/candler-core/src/analysis/blocking.rs | `level_of` 151-160 (`REQUEST_TREATMENT | TREATMENT` return `comparable.treatment()`), imports 7 | Reads a treatment level from the typed root, not from `values` | readers | [ ] |
| F4.11 | crates/candler-core/src/analysis/report.rs | `factors_between` 615-625 (prefix `treatment` for `request.treatment`), imports 17 | Maps the factor `request.treatment` to the typed root by prefix | readers | [ ] |
| F4.12 | crates/candler-core/src/isolation/image.rs | `files_digest` 807 | Name match only: digest of build-context files, not the config-check key. No change (listed because the name is in the family brief) | none | [ ] |

## F5. Layout (`SkillTree`, `HarnessDriver::skills`, every impl)

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F5.1 | crates/candler-harness/src/skills.rs | `SkillTree` 36, `new` 43, `subtree` 72, `archive_command` 84, `files` 127, `unpack` 162, `TREATMENT` const 15 (32 sites) | The layout type: source root, target root, git archive, unpack | driver_layouts | [ ] |
| F5.2 | crates/candler-harness/src/driver.rs | `use SkillTree` 13, `HarnessDriver::skills` 264-265 | The trait method | driver_layouts | [ ] |
| F5.3 | crates/candler-harness/src/lib.rs | `pub mod skills` 23, doc 11 | The module | driver_layouts | [ ] |
| F5.4 | crates/candler-harness/src/spec.rs | `AgentSetting::Skills` 739-740, 782 ("The skills of the treatment") | The setting with no configuration path | driver_layouts | [ ] |
| F5.5 | crates/candler-harness-claude-code/src/driver.rs | `use SkillTree` 11, `fn skills` 184-185, `AgentSetting::Skills` answer 256, `collect()` exclusions 458-466 (`discovery::exclusion_patterns`) | Real impl; the exclusion list should come from the same layout | driver_layouts | [ ] |
| F5.6 | crates/candler-harness-opencode/src/driver.rs | `use SkillTree` 12, `fn skills` 176-179 (`.claude/skills` to `.opencode/skills`), `collect()` exclusions 436-444 (`.opencode/**`) | Real impl and its exclusions | driver_layouts | [ ] |
| F5.7 | crates/candler-harness-opencode/src/prepare.rs | `AgentSetting::Skills` answer 166 | Mapped answer "project skill directory" | driver_layouts | [ ] |
| F5.8 | crates/candler-core/src/resolve/steps/ground_truth.rs | `use SkillTree` 21, field 152, `new` 163, step body 379 | Takes the layout from `Services` | reference_resolver | [ ] |
| F5.9 | crates/candler-core/src/runner/exec/mod.rs | `rt.driver.skills()` 335, 356; reserved-file collision 166-181 | Per-cell archive and layout use | planner_cli | [ ] |
| F5.10 | crates/candler/src/commands/preflight.rs | `skills: driver.skills()` 423, services doc 88-97 | Builds `Services` from the driver | planner_cli | [ ] |
| F5.11 | crates/candler/src/commands/supervise.rs | doc 185 only ("the driver and skill layout") | Comment; `run_job` passes the driver, no `SkillTree` | planner_cli (reword if wanted) | [ ] |
| F5.12 | Test fakes implementing `HarnessDriver::skills` (14): crates/candler-core/tests/it/guard_config_check.rs (`Checking`, delegates `self.inner.skills()` 137), crates/candler-core/tests/it/guard_declared_inputs.rs (`Collecting` 559), crates/candler-core/tests/it/guard_harness_facts.rs (`FakeHarness` 112), crates/candler-core/tests/it/support/job_orchestrate.rs (`QuietDriver` 352, `ObservingDriver` 469), crates/candler-core/tests/it/support/session_rig.rs (`Driver` 244), crates/candler-core/tests/it/support/wiring.rs (`WiringDriver` 130), crates/candler-harness/tests/it/conformance_shapes.rs (`Patched` 537, `Keeps` 718, `Silent` 1194, `Sessioned` 1309), crates/candler-harness/tests/it/support/mod.rs (`LinesDriver` 240, `DocumentDriver` 509, `OpenShapedDriver` 864) | Each returns `SkillTree::new(".claude/skills", ".claude/skills")` | crates/candler-harness/** rows: driver_layouts. The five crates/candler-core/tests/it rows: UNOWNED (see defects) | [ ] |
| F5.13 | Test callers of `skills()` / `SkillTree`: crates/candler-harness-claude-code/tests/it/conformance.rs 533, crates/candler-harness-claude-code/tests/it/guard_claude_code_driver.rs 284, crates/candler-harness-opencode/tests/it/guard_opencode_driver.rs 1054 (each also builds a `TreatmentRef` for `archive_command`) | Unit checks of the archive/unpack | driver_layouts | [ ] |
| F5.14 | crates/candler-core/tests/it/guard_ground_truth_refusal.rs 25, 158; crates/candler-core/tests/it/guard_treatment_context.rs 30, 224; crates/candler-core/tests/it/guard_treatment_source.rs 16 | `SkillTree::new` passed to the steps | reference_resolver | [ ] |
| F5.15 | docs/contract/driver-traits.md | line 5 (`SkillTree`), 37 (`HarnessDriver::skills`) row | Generated + hand text of the trait contract | integration | [ ] |

## F6. The `treatment:` build-context prefix

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F6.1 | crates/candler-schemas/src/execution/paths.rs | `TREATMENT_SOURCE_PREFIX` 92-97 | The constant | reference_schemas -> manifest_v2 | [ ] |
| F6.2 | crates/candler-core/src/resolve/layers.rs | 80-92 | Leaves `treatment:` text unrebased | reference_resolver | [ ] |
| F6.3 | crates/candler-core/src/resolve/steps/image.rs | `treatment_entry` 253-314 (strip prefix, pinned commit, source), `read requirement source` 414-440, tree lifetime comments 114 | Resolves `isolation.build.context` and `.requirements` entries from the treatment's pinned tree | reference_resolver | [ ] |
| F6.4 | crates/candler-core/src/resolve/steps/plugin_environment.rs | filter 311-320 | Skips `treatment:` sources when reading a plug-in environment's requirements | reference_resolver | [ ] |
| F6.5 | crates/candler-core/src/resolve/steps/ground_truth.rs | 235 (reads the tree of a `treatment:` context) | Same tree as ground truth | reference_resolver | [ ] |
| F6.6 | Plug-in manifest fragments and experiment layers that spell `treatment:` in tests: crates/candler-core/tests/it/guard_resolve.rs 336, 369; crates/candler-core/tests/it/guard_plugin_environment.rs 121, 381; crates/candler-core/tests/it/guard_treatment_context.rs 2-3, 98-114, 202; crates/candler-core/tests/it/guard_image.rs 538-607 (two treatment levels, one lock) | The only fragments in Candler itself; no plug-in manifest file in the repo carries the prefix | reference_resolver | [ ] |
| F6.7 | crates/candler-schemas/schema/plugin-manifest.schema.json | line 60 (the `Name` description "a treatment") | Generated text; no `treatment:` structure in the manifest schema. The prefix is a string inside `values` | reference_schemas | [ ] |
| F6.8 | docs/contract/configuration-paths.md | 33 (`request.treatment`), 62 (`treatment`), 65 (`treatment:`), 80 (`config.retired_setting`) | The paths table (generated from `paths.rs`) | integration | [ ] |
| F6.9 | Consumer (see C): candler-plugin.toml 22-31, skill-scripts.Dockerfile 8, test_guard_agent_environment.py 61 | A plug-in fragment `treatment:.../pyproject.toml` requirement | integration | [ ] |

## F7. Ground truth

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F7.1 | crates/candler-core/src/resolve/steps/ground_truth.rs | `treatment_exposures` 299-360 (reads `REQUEST_TREATMENT` and typed `TREATMENT`, archives the tree with `SkillTree`, names "the treatment's skill tree"), called 396; module doc 9 | Adds the files of the treatment's skill tree to the exposure set | reference_resolver | [ ] |
| F7.2 | crates/candler-core/src/resolve/refusal.rs | text 203 (`isolation.ground_truth_exposed`: "or the treatment's skill tree") | Refusal message | reference_resolver | [ ] |
| F7.3 | docs/contract/index.md | 153 (the same row) | Generated catalogue row | integration | [ ] |
| F7.4 | crates/candler-core/tests/it/guard_ground_truth_refusal.rs | 5, 53-69, 148-158, 178 | Derives the pinned treatment, plants evaluator bytes in the skill tree | reference_resolver | [ ] |
| F7.5 | crates/candler-core/tests/it/guard_server_check.rs | `[[factors]]` + `[treatment]` file 35, comment 142 ("a file of the treatment's skill tree") | Start-check guard | UNOWNED | [ ] |

## F8. Planner and orchestrator (`treatment_levels`, `level_of_cell`, `fresh_cells`, `session.rs::level_of`, `cells_of`, the control cell)

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F8.1 | crates/candler-core/src/runner/plan.rs | `TREATMENT_FIELDS` 435, `treatment_levels` 440, `is_treatment_leaf` 465, `level_of_cell` 472, `reference_of` 494, `equal_levels` 505, `unresolved_level` 518, `FreshCell` 528, `TREATMENT_FACTOR` 546, `setting_of_factor` 551-570, `Levels` 367, `fresh_cells` 628-690 (declared levels, `is_treatment_leaf`), `plan_runs` 1238-1253, `experiment_of`/`check_cells` 154-177 (52 sites) | The one setting a factor may vary: `request.treatment`; one resolution per level; two levels that pin to one reference are refused | planner_cli | [ ] |
| F8.2 | crates/candler-core/src/jobs/model.rs | `JobSpec.resolution` / `levels` 24-47, `level_resolutions` 50 | One resolution per treatment level | planner_cli | [ ] |
| F8.3 | crates/candler-core/src/jobs/orchestrate/session.rs | `OrchestrateError::Treatment` 76-78, `treatment_of` 278-290 (`request.treatment` -> `TreatmentSpec`), `level_of` 525-548 (matches the cell's typed `treatment`), `cells_of` 555-600 (builds `CellRun` with `factors` and `treatment_source`), imports 15, 49 | Finds each cell's level and checkout | planner_cli -> writers (`factors` field) | [ ] |
| F8.4 | crates/candler-core/src/jobs/refusal.rs | `Treatment` arms 50, 235-238 (`jobs.treatment_unset`), 434 | Refusal for an unset treatment | planner_cli | [ ] |
| F8.5 | crates/candler-core/src/runner/exec/mod.rs | `builder.factor(factor.clone())` 125 (writes `RunManifest.factors`) | The record writer | writers | [ ] |
| F8.6 | crates/candler-core/src/runner/exec/cell.rs | `CellRun.factors` (the field that `cells_of` fills; the field is declared as the `factors` parameter of `CellRun::new`) | Carries the path list into the manifest | writers | [ ] |
| F8.7 | crates/candler-core/tests/it/guard_run_plan.rs | 379, 404, 882-987 (`treatment_file`, T3 one-treatment resolution) | Plan guards; also builds typed root JSON | planner_cli (by name, "their guards"; see defects) | [ ] |
| F8.8 | crates/candler-core/tests/it/guard_job_orchestrate.rs | 372-436 | Orchestration of treatment levels | planner_cli (by name) | [ ] |
| F8.9 | crates/candler-core/tests/it/guard_run_exec.rs | 305-313 | Hand-built cell with typed root | planner_cli (by name) | [ ] |
| F8.10 | crates/candler-core/tests/it/support/run_plan.rs, crates/candler-core/tests/it/support/job_orchestrate.rs (also F5.12), crates/candler-core/tests/it/support/session_rig.rs (also F5.12), crates/candler-core/tests/it/support/harness_facts.rs, crates/candler-core/tests/it/support/wiring.rs (F5.12 only) | Fakes and rigs spelling `[treatment]`, `request.treatment`, the typed root | UNOWNED | [ ] |

## F9. Comparison, analysis and import (`TREATMENT_EXPLAINED`, `tracks_treatment` x2, `declared_covers`, `treatment_explains`, `level_of`, `factors_between`, `check_factors`, `treatment_key`, `varying_paths`, the rules' `[treatment]`, `analyze.rs`)

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| F9.1 | crates/candler-schemas/src/execution.rs | `varying_paths` 1808-1845 (the only function that computes a manifest's `factors`), `RunManifest.factors` 2818-2825, accessor 2871, `RawRunManifest.factors` 2655, 2702, 2723, `RunManifestBuilder.factor` 2957-3110 | The path-only factor record | manifest_v2 | [ ] |
| F9.1b | crates/candler-schemas/src/execution.rs, crates/candler-schemas/schema/README.md | `RUN_MANIFEST_SCHEMA = "run-manifest/1"` 42 and the two doc lines 2648, 2814; schema README table 40; `const` in run-manifest.schema.json 733-734 | The version marker that becomes `run-manifest/2`; 17 hand-built manifest documents in tests carry `"schema": "run-manifest/1"` (the files of T6, T7, T10, T11, and crates/candler-schemas/tests/it/guard_cell_digest.rs 505, crates/candler-schemas/tests/it/guard_execution_wire.rs 164, 359) | manifest_v2 | [ ] |
| F9.2 | crates/candler-schemas/schema/run-manifest.schema.json | `factors` 698, `required` 761 | Generated schema of the record | manifest_v2 | [ ] |
| F9.3 | crates/candler-core/src/manifest/compare.rs | `TREATMENT_EXPLAINED` 49, `ArmView.claimed_factors` 90/173/192, `declared_covers` 342-352, `treatment_explained` 370, `treatment_explains` 381-390, `maps_one_to_one` 517-533, `tracks_treatment` 539-565, refusal retain 584-618; cfg(test) module (the guards leaf's G6 rows) | I7 rebuilt from paths with the `request.treatment` -> `treatment` prefix rule | guards (cfg(test) module) -> readers | [ ] |
| F9.4 | crates/candler-core/src/analysis/report.rs | `factors_between` 615, `recorded_factors` 899-905, `check_factors` 926-960, `level_rank` 970, `treatment_key` 982, `level_order` 992, comparison loop 1010-1103, imports 17 | Reads declared factors from `manifest.factors()`, levels from `blocking::level_of`, orders treatment levels by `(name, tag, commit)` | readers | [ ] |
| F9.5 | crates/candler-core/src/analysis/blocking.rs | `level_of` 156 (also F4.10), `blocks_of` 173-200 | Level of a run per factor | readers | [ ] |
| F9.6 | crates/candler-core/src/analysis/record.rs | `levels` 50-53, uses 188, 201, 217 | Passes `Comparison.levels` through to the report record | readers | [ ] |
| F9.7 | crates/candler-core/src/analysis/summary.rs | `levels` 18, 47 | Holds `(Value, Value)` levels | readers | [ ] |
| F9.8 | crates/candler-core/src/analysis/refusal.rs | rows 109 (`analysis.experiment_disagrees`), 115 (`analysis.factor_broader_than_variation`) | Refusals that exist because factors are paths | readers | [ ] |
| F9.9 | crates/candler-schemas/src/analysis.rs, crates/candler-schemas/schema/analysis-report.schema.json | `Comparison.levels` 368-369, 410-411; schema 302, 383, 623 | The report carries `(Value, Value)` levels; the plan changes it to record level maps | reference_schemas -> manifest_v2 | [ ] |
| F9.10 | crates/candler/src/commands/analyze.rs | `varying_paths(experiment.cells())` 151 (the experiment-file factor list), import 15, `check_factors(runs, file_factors)` 117, `pairs_not_one_factor` row 355 | Verb that compares manifests' recorded factors with the file's | readers | [ ] |
| F9.11 | crates/candler-core/src/import/manifest.rs | `CellModel.treatment` 121, `tracks_treatment` 191-208, declared-factor substitution of `request.treatment` 210-232, `varying_paths(&lists)` 662, `declared_factors` call 662, `builder.factor` 696, treatment pointer 292-310, 344 | Importer files the skill version under `request.treatment` and records path factors | import_rules -> writers | [ ] |
| F9.12 | crates/candler-core/src/import/rules.rs | `TreatmentRule` 29-45, `ImportRules.treatment` 102, builder 134-162, 227, validation 251-271, doc 121, 219 | The rules file's `[treatment]` (pointer, resolved key) | import_rules | [ ] |
| F9.13 | crates/candler/src/commands/ingest.rs | `TreatmentSection` 51, 66-70, `TreatmentRule::new` 142-144, import 11 | Parses `[treatment]` of an import rules file | import_rules | [ ] |
| F9.14 | crates/candler-core/tests/it/guard_import_mini.rs, crates/candler/tests/it/guard_ingest.rs | `TreatmentRule` 28, `it_two_versions_declare_treatment` 887, `.factors()` 868, 1097; stored typed root 229-250 | Importer guards | import_rules | [ ] |
| F9.15 | crates/candler/tests/it/guard_analyze.rs | typed root in hand-built manifests 89, 119; `[treatment]` file 334 | The depth 1 rows G1-G7, G10, R1, R2 and the readers' migration | guards -> readers | [ ] |
| F9.16 | crates/candler-core/tests/it/support/legacy_rules.rs, crates/candler/tests/fixtures/cli/mini-corpus-rules.toml | `TreatmentRule::new` 65; `[treatment]` 11 | Import rules of the mini corpus | UNOWNED | [ ] |

## Plug-in interface (evaluation)

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| E1 | crates/candler-schemas/src/evaluation.rs | `needs.manifest` doc 1346 ("The manifest holds the factors and provenance of the run"), `context_start` doc 1341 ("which may be the treatment under test", design-of-experiments sense, keep) | The evaluator is served the run manifest as `context.manifest`; its shape changes (`factors` -> `treatment`) and the wire description names it | reference_schemas (text) -> manifest_v2 (shape) | [ ] |
| E2 | crates/candler-schemas/schema/evaluator-describe-result.schema.json, crates/candler-schemas/schema/evaluator-message.schema.json | descriptions 195, 550 (generated from E1); `Name` text 148, 497 | Generated schema text | reference_schemas | [ ] |
| E3 | crates/candler-schemas/schema/evaluator-evaluate-params.schema.json, crates/candler-schemas/schema/evaluator-request-side.schema.json, crates/candler-schemas/schema/normalised-trace.schema.json, crates/candler-schemas/schema/suite.schema.json | `Name` description only ("a treatment") | Generated from `primitives.rs:1071` | reference_schemas | [ ] |
| E4 | crates/candler-schemas/src/primitives.rs | `Name` description 1071 ("a harness, a reader, a plug-in or a treatment") | Wording of the shared `Name` type; fans out to 8 schema files and 5 Python models | reference_schemas | [ ] |
| E5 | python/candler-evaluator/src/candler_evaluator/_models/evaluator_describe_result.py, python/candler-evaluator/src/candler_evaluator/_models/evaluator_evaluate_params.py, python/candler-evaluator/src/candler_evaluator/_models/evaluator_message.py, python/candler-evaluator/src/candler_evaluator/_models/evaluator_request_side.py, python/candler-evaluator/src/candler_evaluator/_models/normalised_trace.py | Generated model descriptions that copy E2-E4 text (82, 126; 82; 143, 200; 101; 167) | Python mirrors of the Rust description text | UNOWNED (README says the helper models do not change; a reworded `Name` or `needs.manifest` description drifts them) | [ ] |

The helper's behaviour does not read `factors`, the typed root or any treatment (see "Python helper" below).

## Contract pages and `codes.toml`

| # | File | Symbol / line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| D1 | docs/contract/experiment-file.md | 5 (surface text), 33-35 (`factors`), 48-52 (`treatment`, `.commit`, `.name`, `.source`, `.tag`), 86 and 93 (`experiment.path_overlap`, `experiment.setting_as_factor`) | Generated Fields table + refusals | integration | [ ] |
| D2 | docs/contract/configuration-paths.md | see F6.8 | | integration | [ ] |
| D3 | docs/contract/driver-traits.md | see F5.15 | | integration | [ ] |
| D4 | docs/contract/harness-capabilities.md | 79 (one `claude doctor` check per image, files, inputs, command, environment, treatment) | Hand text naming the `group_key` (F4.5) | integration | [ ] |
| D5 | docs/contract/index.md | 62 (`analysis.experiment_disagrees`), 87 (`config.retired_setting`), 153 (`isolation.ground_truth_exposed`), 193 (`jobs.treatment_unset`) | Generated catalogue rows | integration | [ ] |
| D6 | docs/contract/codes.toml | `[jobs."jobs.treatment_unset"]` 950 (lift: keep the row, mark lifted); `analysis.factor_broader_than_variation` (lift; row has no "treatment" word, found through `analysis/refusal.rs:115`); new codes are appended | Append-only code registry | integration | [ ] |
| D7 | crates/candler/tests/it/support/contract_pages/pages.rs | `surface` text 72 (copy of the experiment-file surface sentence) | The generator's text for the experiment-file page; the page guard fails when it and the schema disagree | UNOWNED | [ ] |
| D8 | crates/candler/tests/it/contract_pages.rs (and its `support/contract_pages/*` renderers) | compares the generated pages with `docs/contract/`; `CANDLER_BLESS_CONTRACT=1` writes them | Goes red at any depth that changes a schema, a refusal row or a driver trait, while the pages belong to depth 7 | UNOWNED | [ ] |

## Test fixtures and oracle files that spell the old form

| # | File | What it spells | Owner | Tick |
|:--|:--|:--|:--|:--|
| T1 | crates/candler-schemas/tests/it/guard_cell_digest.rs, crates/candler-schemas/tests/it/guard_execution_wire.rs, crates/candler-schemas/tests/it/guard_experiment_file.rs, crates/candler-schemas/tests/it/guard_refusal.rs | `TreatmentRef`/`TreatmentSpec`, `[treatment]` TOML, `varying_paths`, `RunManifest` builder with factors, field-class rows | reference_schemas -> manifest_v2 | [ ] |
| T2 | crates/candler-schemas/tests/vectors/experiment/cont_train.toml, crates/candler-schemas/tests/vectors/experiment/legacy_cells.toml, crates/candler-schemas/tests/vectors/experiment/translate_run_config.py, crates/candler-schemas/tests/vectors/field_classes.toml, crates/candler-schemas/tests/vectors/manifest/hashed_paths.toml, crates/candler-schemas/tests/vectors/refusals/pointers.toml | `[treatment]` tables (21 sites), `treatment.*` field classes, `comparable.treatment` hashed path, refusal pointer `/treatment` | reference_schemas -> manifest_v2 | [ ] |
| T3 | crates/candler-harness-claude-code/tests/it/conformance.rs, crates/candler-harness-claude-code/tests/it/guard_claude_code_driver.rs, crates/candler-harness-opencode/tests/it/guard_opencode_driver.rs, crates/candler-harness/tests/it/conformance_shapes.rs, crates/candler-harness/tests/it/support/mod.rs | see F5.12, F5.13 | driver_layouts | [ ] |
| T4 | crates/candler-core/tests/it/guard_resolve.rs, crates/candler-core/tests/it/guard_image.rs, crates/candler-core/tests/it/guard_plugin_environment.rs, crates/candler-core/tests/it/guard_treatment_context.rs, crates/candler-core/tests/it/guard_treatment_source.rs (the two `guard_treatment_*` modules are declared in crates/candler-core/tests/it/main.rs 66-67) | `[treatment]` TOML, `request.treatment`, typed root derivation, `treatment:` entries, `TreatmentIdentityStep` | reference_resolver (main.rs: UNOWNED) | [ ] |
| T5 | crates/candler-core/tests/it/guard_run_plan.rs, crates/candler-core/tests/it/guard_job_orchestrate.rs, crates/candler-core/tests/it/guard_run_exec.rs, crates/candler/tests/it/guard_cli_run.rs (39 sites: `[treatment] source`, `request.treatment_source`, `--set request.treatment`), crates/candler/tests/it/guard_cli_observe.rs (3 `request.treatment` factor levels), crates/candler/tests/it/guard_cli_refusal.rs (the retired `request.treatment_source`) | Old form through the planner and the verbs | planner_cli (by name only; see defects) | [ ] |
| T6 | crates/candler-core/tests/it/guard_agent_config.rs, crates/candler-core/tests/it/guard_controls.rs, crates/candler-core/tests/it/guard_egress_proxy.rs, crates/candler-core/tests/it/guard_egress_setting.rs, crates/candler-core/tests/it/guard_known_truth.rs, crates/candler-core/tests/it/guard_resolve_surface.rs, crates/candler-core/tests/it/guard_seams.rs, crates/candler-core/tests/it/guard_session.rs, crates/candler-core/tests/it/guard_settings_out_of_cell.rs, crates/candler-core/tests/it/guard_store.rs | `[treatment]` TOML (guard_agent_config 31, guard_egress_setting 419, guard_session 268/557/623, guard_settings_out_of_cell 128), `request.treatment` fp, hand-built typed root `{"name":"t"}` and its source entry, `[[factors]]` | UNOWNED | [ ] |
| T7 | crates/candler-core/tests/it/guard_analysis_report.rs, crates/candler-core/tests/it/guard_analysis_summary.rs (`spec.factors` 37, built by the helper of guard_analysis_report), crates/candler-core/tests/it/guard_comparability.rs, crates/candler-core/tests/fixtures/comparability/verdicts.json | Manifests built from JSON with typed `treatment` (91 sites in the verdict rows), `request.treatment` as the declared factor, `check_factors` (guard_analysis_report 988-1011), `declared_covers` | UNOWNED (the cfg(test) module of compare.rs is the `guards` leaf's; these files are not) | [ ] |
| T8 | crates/candler-core/tests/fixtures/harness_baseline/comparable/cont_train.json, crates/candler-core/tests/fixtures/harness_baseline/comparable/run_plan_experiment.json, crates/candler-core/tests/fixtures/harness_baseline/comparable/settings_experiment.json, crates/candler-core/tests/fixtures/harness_baseline/comparable/smoke_v2.json | Recorded `comparable` JSON with the typed `treatment` root | UNOWNED | [ ] |
| T9 | crates/candler-core/tests/oracle/vectors/cell_digest.toml, crates/candler-core/tests/oracle/vectors/context_digest.toml, crates/candler-core/tests/oracle/vectors/context_digest_runs.toml, crates/candler-core/tests/oracle/vectors/context_digest_served.toml, crates/candler-core/tests/oracle/vectors/request_id.toml, crates/candler-core/tests/oracle/vectors/suite_entry_digest.toml, crates/candler-core/tests/oracle/vectors/field_paths.toml, crates/candler-core/tests/oracle/vectors/gen_vectors.py | Digest vectors over a `comparable` that holds the typed `treatment` root (`{name, tag}`); `field_paths.toml` rows `request.treatment` 62 and `treatment` 173-175; the generator is the oracle | UNOWNED | [ ] |
| T10 | crates/candler/tests/it/guard_golden_design.rs, crates/candler/tests/it/guard_analyze_golden.rs, crates/candler/tests/fixtures/golden_design/experiment.toml, crates/candler/tests/oracle/gen_oracle.py, crates/candler/tests/oracle/golden_design/design.toml, crates/candler/tests/oracle/golden_design/expected.toml, crates/candler/tests/oracle/golden_design/second_engine.py | Factor `request.treatment` (24 rows in `expected.toml`; labels move to `skills.htn-creator`), `[treatment]` in the fixture, `.treatment()` typed root in the manifests; `guard_analyze_golden` needs `CANDLER_GOLDEN_CORPUS` | UNOWNED | [ ] |
| T11 | crates/candler/tests/it/guard_cli.rs, crates/candler/tests/it/guard_cli_surface.rs, crates/candler/tests/it/guard_cli_kill_live.rs, crates/candler/tests/it/guard_inspect.rs, crates/candler/tests/it/support/cli_run.rs | Hand-built manifests with typed root; `[treatment]` in the `World` experiment (cli_run.rs 303, helper methods 405-414 that edit its `source` line) | UNOWNED | [ ] |
| T12 | crates/candler/tests/fixtures/observe/ls/elsewhere/c.toml, crates/candler/tests/fixtures/observe/ls/experiments/a.toml, crates/candler/tests/fixtures/observe/ls/experiments/sub/b.toml, crates/candler/tests/fixtures/observe/ls/other/d.toml, crates/candler/tests/fixtures/observe/ls/work/e.toml | Experiment files with `[treatment]` (line 18) listed by `ls` | UNOWNED | [ ] |
| T14 | crates/candler/tests/it/guard_cli_e2e/agent_config_e2e.rs | End-to-end run with `[[factors]] path = "instructions.workspace"` (69): a table-free reference-like factor whose manifest carries `factors`; a control that must keep passing | UNOWNED | [ ] |
| T13 | crates/candler-core/tests/it/main.rs | `mod guard_treatment_context; mod guard_treatment_source;` 66-67 | UNOWNED | [ ] |

## Python helper (`python/candler-evaluator`): does it read `factors` or the typed root?

No. Evidence: `git grep -nE 'factors|"treatment"|comparable' -- python` finds only generated description strings under `src/candler_evaluator/_models/` (rows E5) and `README.md:36` ("may be the treatment under test", prose). The only code that touches the manifest is `src/candler_evaluator/plugin.py` 112-145: `RunContext.manifest` is a `ServedFile(path, abs, sha256)`, built by `ServedFile.from_wire`; nothing parses `manifest.json`. `tests/test_guard_context.py` 55-94 and 284-298 check only the served-file triple and the `needs.manifest` boolean. A kind that opens `manifest.json` itself reads `factors` or `comparable.treatment`, but none of those is in this repo; the consumer's evaluator kinds were checked (below) and none reads them either.

## Consumer `htn-eval-clean` (read at `/Users/hacker/Documents/tmp/claude-worktrees/mcp-python-ingestion/htn-eval-clean`, branch `integration/htn-eval-clean`, never written)

The plan's six files are confirmed, with the lines below. `git grep` over the whole tree (outside `__reports__/`, `__roadmap__/`, changelogs) for `[treatment]`, `treatment:`, `request.treatment`, `treatment_source`, `[[factors]]`, `factors`, `varying_paths`, `SkillTree`, `run-manifest`, `.treatment` found no other site. No Python in the consumer reads `manifest.json`, `comparable` or `factors`; its "comparable" and "treatment" hits in `htn_creator_eval/` are prose in another sense.

| # | File (relative to `.claude/skills/htn-creator-workspace/`) | Line | What it does with the old form | Owner | Tick |
|:--|:--|:--|:--|:--|:--|
| C1 | candler-experiments/phase6-run2/experiment.toml | 7-8 (comment), 22 (`"isolation.build.context" = "treatment:.claude/skills/htn-creator/scripts"`), 26-31 (`[[factors]] path = "request.treatment"`, two table levels with `source`), 43-47 (`[treatment]` base table and its comment) | The experiment file: the skill factor, the base treatment, the `treatment:` build context | integration | [ ] |
| C2 | candler-plugin.toml | 22-27 (comments), 31 (`"treatment:.claude/skills/htn-creator/scripts/pyproject.toml"` in `isolation.build.requirements`) | A plug-in fragment value with the prefix | integration | [ ] |
| C3 | candler-plugin/import/htn-results-rules.toml | 11-13 (`[treatment] pointer = "/plan/skill_version"`, `resolved = "resolved_skill_version"`) | Import rules `[treatment]` | integration | [ ] |
| C4 | candler-plugin/tests/test_guard_agent_environment.py | 4, 20 (docstring/comment), 60-61 (asserts `f"treatment:{SKILL_PYPROJECT}"` in the requirements), 86 (test name) | Guard that pins the prefix | integration | [ ] |
| C5 | candler-plugin/agent-environments/skill-scripts.Dockerfile | 1-8 (comments: "treatment's scripts package", "`treatment:` pyproject requirement") | Comment text | integration | [ ] |
| C6 | infrastructure/tests/test_skill_requirements.py | 5 (docstring: `treatment:.claude/skills/htn-creator/scripts/requirements.txt`) | Docstring | integration | [ ] |

Not rows: the copies of the same plug-in under `__reports__/htn_eval_clean/p0_evidence/candler-plugin.toml` and `p4_evidence/candler-plugin.toml` are stale evidence (README: consumer report text is marked stale, not rewritten). The `candler-evaluator` pin and the vendored outcome-record schema do not change.

## Unrelated (listed by the broad sweep; no row)

| File | Reason |
|:--|:--|
| crates/candler-core/CHANGELOG.md, crates/candler-harness/CHANGELOG.md, crates/candler-harness-claude-code/CHANGELOG.md, crates/candler-schemas/CHANGELOG.md, crates/candler/CHANGELOG.md | Release history written by release tooling; the retired-names sweep excludes `**/CHANGELOG.md`. The `manifest_v2` BREAKING CHANGE adds the before/after text through the release |
| crates/candler-core/src/isolation/layout.rs | Line 65, a comment about "any treatment's own `v<n>` contract line" in a sandbox-contract note: prose, no symbol; reword when touched |
| python/candler-evaluator/README.md | Line 36: "may be the treatment under test", prose in the design-of-experiments sense (the same words as E1's `context_start` doc) |
| crates/candler-core/src/runner/refusal.rs (30, 99), crates/candler-schemas/src/refusal_impls.rs (138) | The experiment file's own `factors` array (pointer and message of `experiment.setting_as_factor` and `experiment.path_overlap`); the array stays. Not in the sweep (the gate's `\bfactors\b` does not match here, see below) |
| crates/candler-core/tests/fixtures/README.md (29), crates/candler-core/tests/fixtures/mini-corpus/README.md (9), crates/candler-core/tests/oracle/select_mini.py (19) | Prose that says a cell makes the manifest's `factors` non-empty; reword when `writers` changes the record. Not in the sweep. UNOWNED, comment-level only |
| crates/candler-core/src/isolation/image.rs | Named in F4.12 only for `files_digest`; the file itself has no old-form site (it is not in the sweep) |

Every other file the sweep lists is in a row above. `crates/candler-schemas/schema/experiment.schema.json:164` and `crates/candler-schemas/src/execution.rs:374` ("a treatment condition" for `PerRunCaps`) are design-of-experiments prose inside rows F1.1 and F1.5.

## Spec defects: unowned files

No leaf's file set in the campaign README contains the files below. They are not assigned here. "Hint" says which leaf's source the test pins, so the coordinator can decide quickly.

1. **Core and CLI test files with no owner** (T6-T13, F5.12 core fakes, F7.5, F8.10, F9.16, D7, D8). The README gives `planner_cli` "their guards" and `readers` only `guard_analyze.rs`, so I took "their guards" to mean the guards named after the planner's own sources and listed those three (`guard_run_plan`, `guard_job_orchestrate`, `guard_run_exec`, plus `guard_cli_run`, `guard_cli_observe`, `guard_cli_refusal`) as `planner_cli (by name only)`. That reading is a guess; please confirm or fix. The rest are unowned:
   - crates/candler-core/tests/it/guard_agent_config.rs, guard_controls.rs, guard_egress_proxy.rs, guard_egress_setting.rs, guard_known_truth.rs, guard_resolve_surface.rs, guard_seams.rs, guard_session.rs (hint: planner_cli), guard_settings_out_of_cell.rs (hint: planner_cli, resolver), guard_store.rs, guard_server_check.rs, and main.rs (66-67, hint: reference_resolver, which renames `guard_treatment_*`).
   - crates/candler-core/tests/it/guard_analysis_report.rs, guard_comparability.rs, fixtures/comparability/verdicts.json (hint: readers).
   - crates/candler/tests/it/guard_cli_e2e/agent_config_e2e.rs (T14), crates/candler-core/tests/it/guard_analysis_summary.rs (T7), and prose-only mentions in crates/candler-core/tests/fixtures/README.md, crates/candler-core/tests/fixtures/mini-corpus/README.md and crates/candler-core/tests/oracle/select_mini.py.
   - crates/candler-core/tests/it/support/{run_plan,job_orchestrate,session_rig,harness_facts,wiring,legacy_rules}.rs (hints: planner_cli; legacy_rules: import_rules).
   - crates/candler-core/tests/fixtures/harness_baseline/comparable/*.json (4), crates/candler-core/tests/oracle/vectors/* (8): the typed root is inside hashed digests; hint: manifest_v2.
   - crates/candler/tests/it/guard_golden_design.rs, guard_analyze_golden.rs and the golden fixture and oracle files (README says only their labels move; hint: readers or integration), guard_cli.rs, guard_cli_surface.rs, guard_cli_kill_live.rs, guard_inspect.rs, support/cli_run.rs, fixtures/observe/ls/* (5), fixtures/cli/mini-corpus-rules.toml (hint: import_rules).
2. **`HarnessDriver::skills` fakes in `candler-core` tests (5 files, 6 impls) are outside `driver_layouts`' `crates/candler-harness*/**`.** If `driver_layouts` (depth 3) replaces `skills()` with `layout`, the `candler-core` test crate stops compiling at depth 3. The only leaf that can edit them is `manifest_v2` ("compile migration anywhere", depth 5). Either the expand phase keeps `skills()` beside `layout`, or a leaf at depth 3 must own those files.
3. **The contract pages guard runs from depth 2.** `crates/candler/tests/it/contract_pages.rs` compares generated pages with `docs/contract/` (bless with `CANDLER_BLESS_CONTRACT=1`); the pages belong to `integration` at depth 7, and no leaf owns the test or its `support/contract_pages/` generators (D7, D8). Any depth that changes a schema, a refusal row or a driver trait turns this guard red until the pages are blessed. The plan's schema-versioning section names the bless command but assigns no leaf.
4. **`python/candler-evaluator/**` has no owner**, yet E4 and E1 reword text that is copied into five Python models (a reworded `Name` description reaches all five). The README says the helper models do not change; that holds only if `primitives.rs:1071` and `evaluation.rs:1346` keep their wording.
5. **`docs/contract/codes.toml` lift rows** (`jobs.treatment_unset` is lifted by `planner_cli` at the code, `analysis.factor_broader_than_variation` by `readers`) are edited by `integration` at depth 7, but `docs/contract/codes.toml` is guarded by the refusal-table tests in `candler-core` (`*/refusal.rs` files cite it). Confirm the guard tolerates a lifted code in the code and a live row in the registry until depth 7.

## The sweep

Command, run on `df2fbd27` content (this worktree is that commit plus roadmap and report files):

```
git grep -liE 'treatment|varying_paths|\bfactors\b|SkillTree' -- crates python docs | while read f; do grep -qF "$f" __reports__/treatment-record/inventory.md || echo "$f"; done
```

Files the sweep lists: 150. 143 are in rows above and 7 are under "Unrelated" (five changelogs, `isolation/layout.rs`, the evaluator README). The gate command prints nothing.

**The gate's `\bfactors\b` does not work in this shell's `git grep -E`.** `git grep -liE '\bfactors\b' -- crates` prints nothing (exit 1), although `factors` is in many files. So the gate command lists exactly the files that match `treatment|varying_paths|SkillTree`. I re-ran it with the word boundary spelled `(^|[^[:alnum:]_])factors([^[:alnum:]_]|$)` (plus `varying_paths`, `.factor(`, `check_factors`, `claimed_factors`, `recorded_factors`): it adds 7 files, now all in rows or under "Unrelated". The coordinator's own copy of the gate should use that spelling, or `-w`.

Beyond the sweep (it searches three trees and a word list), rows also cover `README.md` and `__design__/architecture.md` (outside the trees), `skills()` fakes that never say "treatment", `HarnessDriver` impls, `analysis/refusal.rs`, `Comparison.levels`, the `run-manifest/1` marker sites, and the six consumer files.
