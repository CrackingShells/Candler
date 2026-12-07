# Derived layer

**Goal**: The execution side reads the agent's box from the experiment file alone: the `plugin_environment@1` step, its refusals, the plug-in branches of the image, pin, ground-truth, input and egress code and the CLI's plug-in group are gone, each surviving function takes the single-layer path directly, and `lock_bytes` refuses two requirement sources of one file name for every experiment (critical: the removal itself, and the change that sets what every later caller sees)
**Estimate**: Sonnet, $8, cap $16. At the cap, stop at the last commit that compiles and passes its owning tests, and list the rest in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `refactor/plugin-evaluator-only-layer`, worktree from `feat/plugin-evaluator-only` after depth 1 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> log --oneline feat/plugin-evaluator-only | head` shows the merges of `design_amendment` and `container_guards`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ `crates/candler-core/src/resolve/steps/plugin_environment.rs` is deleted, and `git grep -n -w -E 'plugin_environment|PluginEnvironmentStep|PluginEnvironmentRefusal|Fragment|FragmentError|plugin_egress|unite_egress|resolve_input_groups|fragment_of|from_plugin|pair_split|lock_split|input_exposures|selected_fragment|own_kinds|ISOLATION_BUILD_PLUGIN' -- crates/candler-core crates/candler crates/candler-harness-opencode` prints nothing (`ISOLATION_BUILD_PLUGIN` stays defined in `candler-schemas` until depth 3, and nothing outside that crate names it)
- ⬜ `CONFIGURATION_PATHS` is `[PathRow; 48]` and holds no `isolation.build.plugin` row; `crates/candler-core/tests/oracle/vectors/field_paths.toml` holds no row for it; `--set isolation.build.plugin=x/y` and a `[fixed]` entry for it are refused by the generic unknown-path refusal, shown by one row of `guard_settings_out_of_cell` (the `build_plugin` row, rewritten to expect that refusal)
- ⬜ `image.rs`'s `lock_bytes`, `prune_of`, `requirement_entries` and `extension_of` take no fragment and read the experiment's values only; `reference_pin.rs::entries` calls `requirement_entries(ctx)`; `GroundTruth::from_inputs(inputs)` takes the inputs alone, and the ground-truth wording still names "the experiment's build context"
- ⬜ A guard shows that two requirement sources with one file name are refused in an experiment with no plug-in: red on the campaign base, green at the leaf's tip
- ⬜ `runner/plan.rs` settles the egress with `egress::settle` on the cell's value alone, and the evaluator `EnvironmentRef` code (l.1237–1271 at b0942a30) is unchanged
- ⬜ `experiment/inputs.rs` has one public reader, `resolve_inputs`, with its `..`/absolute refusal unchanged; `commands/run.rs` calls it once with the experiment file's inputs and directory
- ⬜ `isolation.plugin_environment_missing` carries a `lifted` key in `docs/contract/codes.toml` and nothing else in that file changed; `docs/contract/configuration-paths.md` and `index.md` are regenerated, and `index.md` lists the code as lifted
- ⬜ `guard_plugin_environment.rs`, its `mod` line, `support/plugin_env.rs` and its `mod` line are deleted; the `agent-env` fixture's `plugin.toml` is deleted and the directory moved to `crates/candler-core/tests/fixtures/mcp-tools/`, and `experiment_environment_serves_live_mcp_tools` passes from there under Docker
- ⬜ Every "stays" row below is still there, rechecked on the finished branch with colgrep
- ⬜ DIGEST and GOLDEN unchanged: `cargo nextest run -p candler-core --no-tests=fail -E 'test(/guard_golden_design|digest/)'` passes without regeneration
- ⬜ `cargo check --workspace --all-targets`, `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass
**References**: [R01 §Inventory and §Boundaries](../../../__reports__/plugin-evaluator-only/00-architecture_removal_plan_v0.md) — every row this leaf takes; R01 §Rulings 4 — the `lock_bytes` change; `docs/contract/codes.toml` l.1–30 — the lifted rule, precedent `jobs.treatment_unset`; CONTRIBUTING.md §Versioning — the breaking commit and its migration body
**Reuses**: `egress::settle`; `experiment::inputs::resolve_inputs`; the generic unknown-path refusal (`commands/preflight.rs::check_set_paths` → `check_known`); the existing guards of the image step, the reference pin, ground truth and settings out of cell (rows are edited or deleted, never copied into a new file); the contract-page generator
**Removes**: every "goes" row below
**Verifier**: `spec-verifier` (Sonnet), one pass. Attack targets: a code path that still reads a plug-in value; a surviving `Option`, parameter or loop that only served the plug-in layer; the ground-truth walk no longer covering the experiment's inputs or build context; an egress result that differs from the cell's own settled value; `reference_pin` hashing different entries for a single-layer experiment; the `lock_bytes` guard not red on the base; a `codes.toml` change other than the one `lifted` key; a hand-edited contract page; a "stays" row removed; coverage of `mcp.servers.*` reaching the driver lost with `a_plugins_mcp_servers_reach_*`

Scope boundary: `crates/candler-core/src/**`, `crates/candler/src/commands/{run,preflight}.rs`, the core, CLI and `candler-harness-opencode` tests and fixtures that spell the layer, `field_paths.toml`, the one lift in `codes.toml`, and the regenerated `configuration-paths.md` and `index.md`. Not `crates/candler-schemas/**`: the manifest types, `ISOLATION_BUILD_PLUGIN`, `EnvironmentPathUnsupported` and their schemas go at depth 3. No other refusal code changes, no digest moves, no recorded shape changes; if one would, report and stop.

Boundary rows, goes (from R01 §Inventory and §Boundaries; lines at b0942a30):
| Row | Where | Change |
|:--|:--|:--|
| The step module | `resolve/steps/plugin_environment.rs` (`Fragment`, `FragmentError`, `PluginEnvironmentStep`, `PluginEnvironmentRefusal`, `plugin_egress`, `unite_egress`, `STEP_NAME`, `STEP_BASE`, `CHECK_MISSING`) | deleted, with the two `ValueSource::Derived { step, .. } if step.name() == STEP_BASE` matches that import it (`image.rs` l.327, `ground_truth.rs` l.227, inside `from_plugin`) |
| Its registration | `resolve/steps/mod.rs` (mod, use, `register_m2b_steps`) | the plug-in lines go |
| Its refusal wiring | `resolve/preflight.rs` l.225 `ResolveError::PluginEnvironment`, l.430–435 branch; `resolve/refusal.rs` l.16, l.46, l.192–194, l.251, l.278, l.306 | deleted; the exhaustive matches show any arm left |
| Setting row | `resolve/paths.rs` l.13 import, l.154 `[PathRow; 49]`, l.350 row | `[PathRow; 48]`, row and import gone |
| Image | `steps/image.rs`: `fragment_of`, `from_plugin`, `pair_split`, `lock_split`, the pair branch of `extension_of`, plug-in-first appending in `prune_of` and `requirement_entries`, the `fragment` parameter of `lock_bytes` | the experiment's values only |
| Pin | `steps/reference_pin.rs::entries` | `requirement_entries(ctx)` |
| Ground truth | `steps/ground_truth.rs`: `from_plugin`, `input_exposures`, the `who` label, `own_kinds` | `GroundTruth::from_inputs(inputs)` |
| Inputs | `experiment/inputs.rs::resolve_input_groups` | folded into `resolve_inputs` |
| CLI | `commands/run.rs`: `selected_fragment`, the plug-in group of `declare_inputs`, `own_kinds` | `resolve_inputs(store, file.inputs(), experiment_dir)`; `GroundTruth::from_inputs(&declared.files)` |
| Egress | `runner/plan.rs` l.40 import, l.833–837 | `egress::settle(at(paths::ISOLATION_EGRESS), at(paths::ISOLATION_NETWORK))` |
| Code | `codes.toml` l.1926 `isolation.plugin_environment_missing` | `lifted`, never deleted |
| Tests | `tests/it/guard_plugin_environment.rs` and `mod` line `tests/it/main.rs:38`; `tests/it/support/plugin_env.rs` and `pub mod plugin_env;` `support/mod.rs:18`; `guard_refusal_codes::wrapped_cases` l.726–732; `guard_settings_out_of_cell` `build_plugin` row l.251–253; `guard_ground_truth_refusal`; `guard_ref_context`; `candler-harness-opencode/tests/it/guard_opencode_driver.rs` l.61 comment | deleted or edited to the single-layer form |
| Oracle row | `tests/oracle/vectors/field_paths.toml` l.153–155 | deleted (hand-written, never generated) |
| Fixture | `tests/fixtures/plugins/agent-env/plugin.toml` | deleted; the directory moves to `tests/fixtures/mcp-tools/`, and the one constant in `mcp_tools_e2e.rs` follows |

Boundary rows, stays:
| Kept | Where | Why |
|:--|:--|:--|
| The derived layer of `Layered`, `Layered::derive`, `resolve` | `resolve/layers.rs` | generic: every step that derives a value writes through it |
| `ValueSource::Derived`, `derived`, `derived_from` | `candler-schemas/src/values.rs:37–92` | a wire shape of the run manifest |
| `StepReport::derive_from` | `resolve/preflight.rs:79–87` | generic step API |
| `ResolveError::DerivedTwice` and its `[internal]` row | `preflight.rs`, `codes.toml:1399` | generic wiring fault |
| `render_source`, `o1_the_source_printer_names_all_eight_kinds` | `candler/src/commands/resolve.rs:326` | prints every source kind |
| `impl Eq for JsonValue` | `values.rs:139` | a correct impl on a public type |
| `resolve_inputs` and its `..`/absolute refusal | `experiment/inputs.rs:88–102`, `:241` | the one reader of experiment inputs; no rule is loosened |
| `ref:` entry checks | `steps/reference_pin.rs` (`CHECK_ABSENT`, `run`); `guard_reference_pin::a_url_source_and_an_absent_reference_are_refused` | experiment-side coverage |
| `GroundTruth`'s check of the experiment's inputs and build context | `steps/ground_truth.rs` | I8 on the experiment-side path |
| Driver guards for `mcp.servers.*` | `guard_claude_code_driver.rs` (`the_mcp_file_holds_the_keys_claude_code_documents`, `a_server_name_renders_the_server_under_it`), `guard_opencode_driver.rs::opencode_prepare_writes_the_provider_mcp_codemode_and_gateway_names` | they keep the coverage `a_plugins_mcp_servers_reach_*` gave, once Step 1 confirms it |
| The evaluator's environment | `PluginEnvironment`, `strict_environment`, `EnvironmentKey`, `RegistryError`; `evaluation/registry/{environment,manifest}.rs`; `runner/plan.rs` l.1237–1271 | the evaluator's own uv environment |

## Step 1: Recheck the boundaries and the driver coverage
**Goal**: Every row is confirmed on the campaign branch, the coverage `a_plugins_mcp_servers_reach_*` gives is shown to be held by the driver guards, and the shape of each surviving function is agreed before any edit.
**Implementation Logic**:
Load the `designing-tests` and `rust-conventions` skills. Build the colgrep index on your worktree. With `paths` scoped to your worktree, search for every name of the "goes" rows and every item of the "stays" rows. Record each hit in a table at the top of your scratch notes: hit, file:line, goes or stays, and the row it matches. A hit no row covers is a spec defect: report it before you edit.
Read `a_plugins_mcp_servers_reach_claude_code` and `a_plugins_mcp_servers_reach_opencode`, then the three driver guards in the "stays" table. State whether those guards cover a cell whose servers sit at dotted `mcp.servers.<name>` leaves. If they do not, report a spec defect; do not drop the coverage.
Write the shape of each surviving function in a few lines: `lock_bytes`, `prune_of`, `requirement_entries`, `extension_of`, `entries`, `GroundTruth::from_inputs`, `resolve_inputs`, the egress call in `plan.rs`, `declare_inputs` in `run.rs`. Name the existing helper each one keeps using, and give the design of the `lock_bytes` guard: which existing image-step test module it joins, its experiment, its oracle and its Bite. Send the table and the shapes to the coordinator, and wait for the go.
**Deliverables**: `__reports__/plugin-evaluator-only/leaves/derived_layer_v0.md` (the boundary table, the driver-coverage finding, the shapes)
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(isolation): recheck the derived layer's boundaries`

## Step 2: Refuse two requirement sources of one file name
**Goal**: The duplicate source-name check of `lock_bytes` runs for every experiment, shown by a guard first seen red.
**Implementation Logic**:
In the image step's existing test module, write the guard Step 1 designed: an experiment with no plug-in whose `isolation.build.requirements` names two sources with one file name is refused by the image step, with the message that names the duplicate. Run it on the base and record the red. Then drop the `fragment.is_some() &&` condition. This is the ruled behaviour change (R01 §Rulings 4) and nothing else changes in this commit. The commit body states the newly refused input.
**Deliverables**: `crates/candler-core/src/resolve/steps/image.rs` (`lock_bytes`, and the guard in its test module or the image step's existing test file)
**Consistency Checks**: `cargo nextest run -p candler-core --no-tests=fail -E 'test(/image/)'` (expected: PASS)
**Commit**: `fix(isolation): refuse two requirement sources of one file name`

## Step 3: Remove the layer
**Goal**: No execution-side code reads a plug-in environment, and the workspace compiles and passes its owning tests in one commit.
**Implementation Logic**:
Delete the step module and every "goes" row of the production code. Collapse each surviving function to the single-layer shape agreed in Step 1: no `Option` for a layer that no longer exists, no group loop over one group, no parameter always passed empty, no wrapper that only forwards. Fold `resolve_input_groups` into `resolve_inputs`, and keep its rules. Shrink `CONFIGURATION_PATHS` to 48. In the same commit, delete or rewrite every test that the removal stops compiling or passing: delete `guard_plugin_environment.rs`, `support/plugin_env.rs` and their `mod` lines; edit `wrapped_cases`, the `build_plugin` row, `guard_ground_truth_refusal`, `guard_ref_context` and the `field_paths.toml` row. Append `lifted = "…"` to `isolation.plugin_environment_missing`, with one sentence that says what holds now (an experiment's box comes from its own file; `isolation.build.plugin` is not a setting). Then regenerate the contract pages with `CANDLER_BLESS_CONTRACT=1 cargo nextest run -p candler -E 'test(/^contract_pages::/)'` and rerun without the variable. The commit is `refactor(isolation)!`. Its `BREAKING CHANGE:` footer names the public items removed and the `GroundTruth::from_inputs` signature, and states the migration path: declare the box in the experiment file.
**Deliverables**: deleted `crates/candler-core/src/resolve/steps/plugin_environment.rs`, `crates/candler-core/tests/it/guard_plugin_environment.rs`, `crates/candler-core/tests/it/support/plugin_env.rs`; edited `resolve/steps/{mod,image,reference_pin,ground_truth}.rs`, `resolve/{preflight,refusal,paths}.rs`, `experiment/inputs.rs` (`resolve_inputs`), `runner/plan.rs`, `crates/candler/src/commands/run.rs` (`declare_inputs`), `tests/it/{main.rs,support/mod.rs,guard_refusal_codes.rs,guard_settings_out_of_cell.rs,guard_ground_truth_refusal.rs,guard_ref_context.rs}`, `tests/oracle/vectors/field_paths.toml`, `docs/contract/codes.toml` (one `lifted` key), regenerated `docs/contract/{configuration-paths,index}.md`
**Consistency Checks**: `cargo check --workspace --all-targets && cargo nextest run -p candler-core -p candler --no-tests=fail -E 'test(/guard_refusal_codes|guard_settings_out_of_cell|guard_ground_truth|guard_ref_context|guard_reference_pin|image|inputs|plan|egress|contract_pages|field_paths|guard_golden_design|digest/)'` (expected: PASS)
**Commit**: `refactor(isolation)!: read the agent's box from the experiment file alone`

## Step 4: Move the fixture and clean the edges
**Goal**: The live guard's fixture holds only what an experiment declares, under a name that says so, and the last comments that named the layer are rewritten.
**Implementation Logic**:
Delete `tests/fixtures/plugins/agent-env/plugin.toml`, and `git mv` the directory to `tests/fixtures/mcp-tools/`. Change the one constant in `mcp_tools_e2e.rs`. Rewrite the `guard_opencode_driver.rs` comment at l.61 so it names the guard that holds the case now. Run the live guard under Docker from the new path, and remove what it built by id.
**Deliverables**: `crates/candler-core/tests/fixtures/mcp-tools/` (moved; `experiment.toml`, `agent/`, `docker/`, `evaluator/`); `crates/candler-core/tests/it/guard_container_e2e/mcp_tools_e2e.rs` (the fixture constant); `crates/candler-harness-opencode/tests/it/guard_opencode_driver.rs` (the comment)
**Consistency Checks**: `cargo nextest run -p candler-core --run-ignored only -E 'test(experiment_environment_serves_live_mcp_tools)'` (expected: PASS)
**Commit**: `test(isolation): name the live MCP fixture for what it holds`

## Step 5: Clean the diff and finish the report
**Goal**: The branch holds the removal and nothing a failed attempt left, with every row rechecked.
**Implementation Logic**:
Reread `git diff feat/plugin-evaluator-only...HEAD` whole. Delete dead code, unused imports, `#[expect(dead_code)]`, commented-out code, debug output and stray files. Have a `rust-conventions-reviewer` pass read the Rust you wrote, and fix what it finds. Rerun the Step 1 searches on the finished branch and add them to the report beside the first table: each removed name has zero hits outside `crates/candler-schemas`, `codes.toml` and the regenerated `index.md` row, and each "stays" row is still there. Run `cargo fmt --check` and clippy.
**Deliverables**: `__reports__/plugin-evaluator-only/leaves/derived_layer_v0.md` (the rerun table, the `lock_bytes` red, the tests run, the reviewer's findings and their fixes)
**Consistency Checks**: `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings` (expected: PASS)
**Commit**: `reports(isolation): report the derived layer's removal`
