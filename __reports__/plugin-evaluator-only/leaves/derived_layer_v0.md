# Derived layer: boundaries, driver coverage and shapes (v0)

Leaf: `__roadmap__/plugin-evaluator-only/layer/derived_layer.md`. Branch `refactor/plugin-evaluator-only-layer`,
base `feat/plugin-evaluator-only` at bd8dc9ac. Every hit below comes from colgrep over the worktree's
`crates/candler-core/{src,tests}`, `crates/candler/src/commands` and `crates/candler-harness-opencode/tests`.

## Boundary table (before any edit)

| Hit | file:line | Goes / stays | Row |
|:--|:--|:--|:--|
| `Fragment`, `FragmentError`, `PluginEnvironmentStep`, `PluginEnvironmentRefusal`, `plugin_egress`, `unite_egress`, `STEP_NAME`, `STEP_BASE` | `resolve/steps/plugin_environment.rs` whole file | goes | step module |
| `mod plugin_environment`, `use ...PluginEnvironmentStep`, `register_m2b_steps` plug-in lines and its doc sentence | `resolve/steps/mod.rs` l.9, l.17, l.37, l.55, l.67 | goes | registration |
| `ResolveError::PluginEnvironment`, `step_refusal` branch | `resolve/preflight.rs` l.225, l.430-435 | goes | refusal wiring |
| refusal table, `resolve_error_path`, `catalog`, `resolve_answer` arms | `resolve/refusal.rs` l.16, 46, 192-194, 251, 278, 306 | goes | refusal wiring |
| `[PathRow; 49]`, `isolation.build.plugin` row, import | `resolve/paths.rs` l.13, 154, 350 | goes | setting row |
| `fragment_of`, `from_plugin`, `pair_split`, `lock_split`, pair arm of `extension_of`, `fragment` of `prune_of`, `requirement_entries`, `lock_bytes`; `use plugin_environment` | `resolve/steps/image.rs` l.20, 154-161, 174-184, 252-257, 320-347, 349-397 | goes | image |
| `fragment_of` call in `entries` | `resolve/steps/reference_pin.rs` l.106-119 | goes | pin |
| `from_plugin`, `input_exposures`, `place_of_input`, `who` label, `own_kinds` parameter, `use plugin_environment`, module doc lines 6-8 | `resolve/steps/ground_truth.rs` l.6-8, 26, 103-125, 220-231, 266-270, 290-326, 392 | goes | ground truth |
| `resolve_input_groups` | `experiment/inputs.rs` l.104-173 | goes (folded) | inputs |
| `selected_fragment`, plug-in group of `declare_inputs`, `own_kinds`, imports | `candler/src/commands/run.rs` l.22, 36, 172-177, 195-222 | goes | CLI |
| `plugin_egress`/`unite_egress` import and call | `runner/plan.rs` l.40, 833-837 | goes | egress |
| `isolation.plugin_environment_missing` | `docs/contract/codes.toml` l.1926 | lift | code |
| `guard_plugin_environment.rs`, `support/plugin_env.rs`, their `mod` lines; `wrapped_cases`, `build_plugin` row, `guard_ground_truth_refusal`, `guard_ref_context`; `values` comment | `tests/it/...`, `guard_opencode_driver.rs` l.59-61 | goes / edited | tests |
| `isolation.build.plugin` row | `tests/oracle/vectors/field_paths.toml` | goes | oracle row |
| `PluginEnvironment`, `EnvironmentStep::for_plugin`, `evaluate_in`, `process_of`, `RegistryError`, `EvaluateSpec`, `EvalRig`, `BUILT_FROM_REFERENCE` | `evaluation/**`, `jobs/model.rs`, `manifest/compare.rs`, `tests/it/support/job_evaluate.rs`, `guard_engine.rs` | stays | evaluator's environment |
| `ValueSource::Derived`, `Layered::derive`, `StepReport::derive_from`, `DerivedTwice`, `render_source`, `resolve_inputs` and its refusals, `ref:` checks, `GroundTruth` over inputs and build context | `resolve/layers.rs`, `preflight.rs`, `candler/src/commands/resolve.rs`, `inputs.rs`, `reference_pin.rs`, `ground_truth.rs` | stays | generic / experiment-side |

Hits no row covers: none. Two consequences of a goes row that the table does not name, both inside the
same files (reported, not defects): `ground_truth.rs::walk_files(path, screen)` is called with
`screen = false` only by `input_exposures`, so after the removal it is always `true` and the parameter goes;
`inputs.rs::check_targets` takes `&[&ExperimentInput]` only to serve the group walk and takes
`&[ExperimentInput]` after it.

## Driver coverage of `mcp.servers.<name>.*`

`a_plugins_mcp_servers_reach_{claude_code,opencode}` resolved a plug-in's `[mcp.servers.tools]` into dotted
leaves `mcp.servers.tools.command`, `.args`, then planned the driver. Bite: reading `mcp` by exact path.

- Claude Code: `a_server_name_renders_the_server_under_it` and `the_mcp_file_holds_the_keys_claude_code_documents`
  build the cell from `mcp.servers.<key>.<field>` leaves directly (`cell.push(... "mcp.servers.a.command")`),
  so a driver that read `mcp` by exact path would write no server and both go red. Covered.
- OpenCode: `opencode_prepare_writes_the_provider_mcp_codemode_and_gateway_names` and
  `opencode_a_server_name_renders_the_server_under_it` pass an `mcp` table, but their helper `values()`
  flattens it into `mcp.servers.<key>.<field>` leaves (`flatten("mcp.servers", ..)`, l.59-93) before the
  driver sees it, so the driver receives dotted leaves and the same Bite applies. Covered.
- The production step from an experiment's `[mcp.servers.x]` TOML to those leaves is exercised by
  `experiment_environment_serves_live_mcp_tools` (Docker).

Verdict: no coverage is lost; no spec defect. The comment at `guard_opencode_driver.rs` l.59-61 names the
deleted file and is rewritten in Step 4.

## Shapes

- `lock_bytes(ctx, images, pins)`: the lock-file branch reads the file (the `lock_split` refusal is gone: it
  only fired for a plug-in lock against an experiment list); the list branch loops `requirement_entries(ctx)`,
  `source_of`, and refuses a repeated `source.name` unconditionally (Step 2 does this alone first).
- `prune_of(ctx)`: reads the experiment's `isolation.build.prune` (`written_prune` folded in) and drops
  repeated entries. `requirement_entries(ctx)`: reads `isolation.build.requirements` (`requirements` folded in)
  and drops repeated entries. `appended(first, then)` becomes `deduped(entries)`, kept because
  `appended(Vec::new(), list)` already collapses an experiment's repeated entry today, and removing it would
  change what a repeated line does (behaviour change otherwise).
- `extension_of(ctx, pins)`: three arms, `(Some, Some)`, `(None, None)`, half-set error; it keeps `text_at`,
  `context_dir`.
- `reference_pin::entries(ctx)`: context plus `requirement_entries(ctx)?`, as now minus the fragment.
- `GroundTruth::from_inputs(inputs)`: `files` = evaluator-only inputs, `agent` = every other input; it keeps
  `TruthFile` and the digest-of-bytes comparison. `context_exposures` keeps one label, "the experiment's
  build context".
- `resolve_inputs(store, inputs, experiment_dir)`: the body of `resolve_input_groups` over one slice; the
  duplicate-kind check looks at `inputs[..index]`, `walk` and its `..`/absolute refusal are untouched.
- `plan.rs`: `egress::settle(at(paths::ISOLATION_EGRESS), at(paths::ISOLATION_NETWORK))?`.
- `run.rs`: `declare_inputs` is deleted (it would only forward), `run` calls
  `resolve_inputs(&store, file.inputs(), experiment_dir.as_path()).map_err(CliError::refused_by)?` once;
  `GroundTruth::from_inputs(declared.files.as_slice())`.

## The `lock_bytes` guard

Joins `tests/it/guard_image.rs`, next to `image_step_refuses_malformed_names_before_docker`, reusing
`image_step_refusal` (its helper writes `req.txt` and fixes the requirement list; it gains a second source
`sub/req.txt` and takes the list from `values` when `values` names it). Experiment: no plug-in,
`isolation.build.requirements = ["req.txt", "sub/req.txt"]`, two files of one name. Oracle: written by hand from
the compiler's rule (each source is read under its file name), the refusal text names `req.txt`, and the
PATH-fake docker log is empty (nothing compiled). Positive control: two sources of distinct names reach docker.
Bite: put `fragment.is_some() &&` back (it is red on the base because the step compiles the lock instead).

## Commits

- ea820789 reports: Step 1.
- 03b67b0b, 319d88ce fix: the `lock_bytes` guard, then the unconditional name check.
- 520c9e0b refactor(isolation)!: the layer removal.
- 643fdd73 test: the live MCP fixture moves to `mcp-tools`.
- f0c51605 reports: this report.
- the commit after it, test: the `isolation.egress` oracle row no longer names a plug-in environment.

## Rerun on the finished branch (tip 643fdd73 plus the review fixes)

- Gate grep (`plugin_environment|PluginEnvironmentStep|...|ISOLATION_BUILD_PLUGIN`) over `crates/candler-core`,
  `crates/candler`, `crates/candler-harness-opencode`: no hit. `isolation.build.plugin` outside `candler-schemas` is
  named only by `guard_cli_refusal` (the refusal guard). `CONFIGURATION_PATHS` is `[PathRow; 47]` (see below).
- Stays, still present and untouched by the diff: `Layered::derive` and `layers.rs`, `ValueSource::Derived`,
  `StepReport::derive_from`, `DerivedTwice` and its row, `render_source` and its test, `impl Eq for JsonValue`,
  `resolve_inputs` with its `..`/absolute refusal, `CHECK_ABSENT` and `a_url_source_and_an_absent_reference_are_refused`,
  `GroundTruth` over inputs and build context, the three driver guards, the evaluator's `PluginEnvironment`,
  `EnvironmentKey`, `RegistryError` and `plan.rs` l.1237-1271.

## Evidence

- `lock_bytes` guard `two_requirement_sources_of_one_file_name_are_refused`: red on the base (03b67b0b, before the
  fix): `two sources of one file name were accepted`; green at 319d88ce. An entry listed twice is still accepted:
  `requirement_entries` dedups (`deduped`) before `lock_bytes` compares source names, and the guard asserts it.
- Unknown-path guard `r3_an_experiment_cannot_set_a_path_no_class_knows` (`guard_cli_refusal.rs`, the `snapshots`
  guard with a second row): red with the `isolation.build` row still in the table (`--set isolation.build.plugin=x/y`
  exit 0, accepted and ignored), green once the row was removed.
- Tests run (all pass): the Step 3 filter (`guard_refusal_codes|guard_settings_out_of_cell|guard_ground_truth|
  guard_ref_context|guard_reference_pin|image|inputs|plan|egress|contract_pages|field_paths|guard_golden_design|digest`
  plus `r3_|guard_cli_refusal|guard_resolve`) 146/146; DIGEST and GOLDEN unchanged, no regeneration.
  `experiment_environment_serves_live_mcp_tools` passes under Docker from `tests/fixtures/mcp-tools` (PASS listed);
  the Docker daemon holds no container, network or image of this run, so nothing to remove.
- Contract pages regenerated with `CANDLER_BLESS_CONTRACT=1` and rerun without it (7/7). `codes.toml`: one `lifted`
  key on `isolation.plugin_environment_missing`. `configuration-paths.md`: two rows removed.
- `cargo check --workspace --all-targets`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- Reviewer (`rust-conventions-reviewer`, sonnet): no annotation or leftover-layer findings; three doc findings fixed
  (stale Bite/`fragment` wording of the new guard, two doc lines over 100 columns, fmt of the import list).

## Behaviour changes and deviations

- Newly refused (ruled `lock_bytes` check): two different requirement entries whose sources share a file name, for
  every experiment.
- Newly refused (coordinator ruling 2026-12-07): any key below `isolation.build` that no configuration-path row names,
  `isolation.build.plugin` among them. The base accepted and ignored these silently. Mechanism: the row
  `isolation.build` (`Kind::Below`, setting) is removed, so the rows are the list. It was the only `Kind::Below` row of
  a setting class (the other, `skills`, is a value), so no other root is affected. Consequence: the table has 47 rows,
  not the 48 the leaf names (the leaf's gate and `docs/contract/configuration-paths.md` follow the 47).
- The refusal guard sits in `crates/candler/tests/it/guard_cli_refusal.rs`, not `guard_settings_out_of_cell`: the
  unknown-path refusal lives in the CLI, and the core guard cannot show it. The `build_plugin` row of the core guard is
  deleted.
- Deleted beyond the table: `declare_inputs`, `ground_truth::walk_files`' `screen` parameter, `appended` (now `deduped`).
- Also removed with the layer: the `lock_split` and `pair_split` refusals (generic `failed(...)`, no code).

## Coordinator go

Coordinator go (2026-12-07): shapes as listed; `walk_files`' `screen` parameter and `check_targets`' `&[&ExperimentInput]` collapse as found; `declare_inputs` deleted; dedup of the requirements and prune lists kept.
