# Manifest contract

**Goal**: A plug-in manifest is `plugin-manifest/2` and declares an evaluator only: the manifest's agent-environment types, the setting `isolation.build.plugin` and the refusal `EnvironmentPathUnsupported` are gone from `candler-schemas`, a `/1` manifest is refused for its version, every writer in the repository writes `/2`, and the freed code is lifted (critical: the wire contract plug-in authors and HTN read)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop at the last commit that passes its owning tests, and list the rest in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/plugin-manifest-2`, worktree from `feat/plugin-evaluator-only` after depth 2 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> log --oneline feat/plugin-evaluator-only | head` shows the merge of `derived_layer`
- [ ] `[cmd]` `git -C <worktree> grep -n -w -E 'agent_environments|with_agent_environments|ISOLATION_BUILD_PLUGIN' -- crates ':!crates/candler-schemas'` prints nothing
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
**Success Gates**:
- ⬜ `crates/candler-schemas/src/evaluation.rs` holds no `AgentEnvironment`, `AgentInput`, `RawAgentInput`, `agent_environments`, `with_agent_environments` nor `EnvironmentPathUnsupported`; the evaluator's `PluginEnvironment` and `strict_environment` are unchanged; `PLUGIN_MANIFEST_SCHEMA` is `"plugin-manifest/2"`
- ⬜ `refusal_impls.rs::evaluation_path` keeps every arm but the `EnvironmentPathUnsupported` one, and the `refusal_table!` of `EvaluationError` loses only that row; `guard_refusal.rs` counts `("EvaluationError", 13)`
- ⬜ `execution/paths.rs` holds no `ISOLATION_BUILD_PLUGIN` and no const assert for it; `tests/vectors/field_classes.toml` holds no `agent_environments` row; the three `agent_environments_*` tests of `guard_wire_shapes.rs` are deleted
- ⬜ A guard shows a `plugin-manifest/1` manifest refused for its version, at `/schema`, with the message naming `plugin-manifest/2`, including a `/1` manifest that also holds `[agent_environments]`; another shows a `/2` manifest with `[agent_environments]` refused as `plugin.unknown_field`. Each was seen red on the base
- ⬜ `CANDLER_BLESS_SCHEMAS=1 cargo nextest run -p candler-schemas drift`, then the same without the variable, passes; the schemas are regenerated, never hand-edited
- ⬜ Exactly one commit of this leaf is release-triggering for the schemas line: `feat(schemas)!`, touching `crates/candler-schemas/` and no other crate, with a `BREAKING CHANGE:` footer that states the migration path
- ⬜ `plugin.environment_path_unsupported` carries a `lifted` key in `docs/contract/codes.toml` and nothing else in that file changed; `docs/contract/plugin-manifest.md` and `index.md` are regenerated, and `index.md` lists the code as lifted
- ⬜ `git grep -n 'plugin-manifest/1' -- crates docs examples/colgrep-md-sections/kit ':!docs/contract/codes.toml' ':!**/CHANGELOG.md'` prints nothing; `examples/colgrep-md-sections/leaves/probe_candler_v0.md` is unchanged (a recorded report)
- ⬜ A copy of HTN P4 spec C, declared experiment-side with a `/2` manifest, passes `candler resolve` and a scripted-agent `candler run` built from the leaf's tip; the leaf report holds both outputs
- ⬜ `cargo check --workspace --all-targets`, `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass
**References**: [R01 §Inventory, §Boundaries and §Rulings 1](../../../../__reports__/plugin-evaluator-only/00-architecture_removal_plan_v0.md) — the rows and the version ruling; R02 §Spec C and its evidence under `htn-eval-clean/__reports__/htn_eval_clean/p4_evidence/` (`experiment.toml`, `candler-plugin.toml`, `Dockerfile`, `requirements.in`), read-only; `docs/contract/codes.toml` l.1–30 — the lifted rule; CONTRIBUTING.md §Versioning — the schemas release check
**Reuses**: `schema_tag!` and `ManifestSchemaTag`; `read_toml` and `manifest_error`; the existing `guard_wire_shapes` and `guard_refusal` modules for the new rows; the refusal vectors of `tests/vectors/refusals/pointers.toml`; the schema and contract-page generators
**Removes**: every "goes" row below
**Verifier**: `spec-verifier` (Sonnet), one pass. Attack targets: a deleted code or a `codes.toml` change other than the one `lifted` key; a schema or contract page edited by hand (rerun the generators and diff); a `[agent_environments]` manifest refused under any code other than `plugin.unknown_field`; a `/1` manifest refused for a field instead of its version; the evaluator's `PluginEnvironment` touched; `evaluation_path` losing a generic arm; the `feat(schemas)!` commit touching another crate; a `/1` writer left anywhere the gate's `git grep` does not reach (python, scripts, workflows)

Scope boundary: `crates/candler-schemas/**`; every file under `crates/` and `examples/colgrep-md-sections/kit/` that still writes `plugin-manifest/1` after depth 2; the one lift in `codes.toml`; the regenerated contract pages. Recorded reports, roadmaps and CHANGELOGs keep the text they hold. HTN's own files are read-only: copy spec C into your scratch subdirectory, never edit it in place.

Boundary rows, goes (lines at b0942a30):
| Row | Where | Change |
|:--|:--|:--|
| Manifest types | `evaluation.rs`: `AgentEnvironment`, `AgentInput`, `RawAgentInput` (l.589–), `PluginManifest::{agent_environments, with_agent_environments}`, the field in `RawPluginManifest` and `PluginManifest` | deleted; `[agent_environments]` then fails as `plugin.unknown_field` |
| Refusal | `EvaluationError::EnvironmentPathUnsupported`; its arm in `refusal_impls.rs::evaluation_path`; its `refusal_table!` row; the `from_toml_str` doc sentence | deleted; `evaluation_path` itself stays |
| Version | `PLUGIN_MANIFEST_SCHEMA` l.38; the two "`plugin-manifest/1`" doc lines l.403, l.453 | `"plugin-manifest/2"` |
| Setting const | `execution/paths.rs:84` `ISOLATION_BUILD_PLUGIN`, `:178` const assert | deleted |
| Variant count | `tests/it/guard_refusal.rs:186` `("EvaluationError", 14)` | 13 |
| Field class | `tests/vectors/field_classes.toml:16` `"agent_environments" = "optional"` | deleted |
| Wire-shape tests | `guard_wire_shapes.rs`: `agent_environments_are_optional_and_read_when_set`, `agent_environments_refuse_unknown_keys_and_audiences`, `agent_environments_refuse_a_value_path_outside_the_allowed_set` | deleted |
| Code | `codes.toml` l.423 `plugin.environment_path_unsupported` | `lifted`, never deleted |
| Generated | `schema/plugin-manifest.schema.json`, `schema/README.md`, `docs/contract/{plugin-manifest,index}.md` | regenerated |
| `/1` writers in `candler-schemas` | `src/evaluation.rs`, `tests/it/{guard_evaluator_protocol,guard_refusal,guard_wire_shapes}.rs`, `tests/vectors/refusals/pointers.toml` | `/2` |
| `/1` writers elsewhere | `crates/candler-core/tests/fixtures/engine/{plugin,plugin_bare,plugin_pool,plugin_second}.toml`, `crates/candler-core/tests/fixtures/registry/plugin/plugin.toml`, `crates/candler-core/tests/it/guard_ground_truth_refusal.rs`, `crates/candler/tests/fixtures/plugins/{graded-trace,needs-inputs}/plugin.toml`, `crates/candler/tests/it/{guard_cli_evaluate,guard_cli_refusal,guard_run_evaluate}.rs`, `examples/colgrep-md-sections/kit/plugins/{reads,tool_roles}/plugin.toml` | `/2` |

Boundary rows, stays:
| Kept | Where | Why |
|:--|:--|:--|
| The evaluator's environment | `PluginEnvironment`, `strict_environment`, the manifest's `[environment]` | the evaluator's own uv environment |
| `evaluation_path` and its other arms | `refusal_impls.rs` l.216–239 | the generic pointer of `EvaluationError` |
| `ValueSource::Derived`, `derived`, `derived_from`, `impl Eq for JsonValue` | `values.rs:37–92`, `:139` | generic wire shapes and a correct impl |
| `guard_wire_shapes::derived_source_carries_an_optional_location` | `guard_wire_shapes.rs` | holds the generic `Derived` shape |
| The recorded example report | `examples/colgrep-md-sections/leaves/probe_candler_v0.md` | a record keeps what it recorded |

## Step 1: Recheck the boundaries and design the version check
**Goal**: Every row is confirmed on the campaign branch, and it is shown where a `/1` manifest is refused today and what a `/1` manifest with `[agent_environments]` meets first.
**Implementation Logic**:
Load the `designing-tests` and `rust-conventions` skills. Build the colgrep index on your worktree. With `paths` scoped to your worktree, search for every name of the "goes" rows and every item of the "stays" rows, and run `git grep -n 'plugin-manifest/1'` over the whole tree, `python/`, `scripts/` and `.github/` included. Record each hit in a table at the top of your scratch notes: hit, file:line, goes or stays, and the row it matches. A hit no row covers is a spec defect: report it before you edit.
Read `from_toml_str`, `read_toml`, `manifest_error` and `schema_tag!`. Then write, as a probe in your scratch, a `/1` manifest that also holds `[agent_environments]`, and state which refusal it meets once the field is gone and the tag is `/2`. If it would meet `plugin.unknown_field` before its version, design the smallest change that reads `schema` first through the existing tag type, with no second parser. The ruling covers this change (R01 §Rulings 1). Send the table and the design to the coordinator, and wait for the go.
**Deliverables**: `__reports__/plugin-evaluator-only/leaves/manifest_contract_v0.md` (the boundary table, the version-check finding and design)
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(isolation): recheck the manifest contract's boundaries`

## Step 2: The schemas crate at `plugin-manifest/2`
**Goal**: `candler-schemas` reads and publishes the evaluator-only manifest, in one release-triggering commit that touches no other crate.
**Implementation Logic**:
Write the two guards first, in `guard_wire_shapes.rs` or `guard_refusal.rs` beside their kin: a `/1` manifest refused for its version, with and without `[agent_environments]`, and a `/2` manifest with `[agent_environments]` refused as `plugin.unknown_field`. See them red on the base, then make the change: delete the types, the field, the variant, its arm and its row, the setting const and its assert; set `PLUGIN_MANIFEST_SCHEMA` to `/2`; apply the Step 1 design if it was needed. Update the crate's own `/1` writers, the variant count, `field_classes.toml` and `pointers.toml`, and delete the three wire-shape tests. Regenerate the schemas with the bless run, then rerun without it. In the same commit, append `lifted = "…"` to `plugin.environment_path_unsupported`, with one sentence that says what holds now: a manifest declares no agent environment, and `[agent_environments]` is an unknown field. Then regenerate the contract pages (`CANDLER_BLESS_CONTRACT=1 cargo nextest run -p candler -E 'test(/^contract_pages::/)'`, then without the variable). Both live under `docs/`, which the schemas release check allows. The commit is `feat(schemas)!`. Its `BREAKING CHANGE:` footer states the migration: set `schema = "plugin-manifest/2"`, and move any `[agent_environments]` into the experiment file as `[[inputs]]`, `mcp.servers.*`, `isolation.build.*` and `isolation.egress`.
**Deliverables**: `crates/candler-schemas/src/{evaluation,refusal_impls}.rs`, `crates/candler-schemas/src/execution/paths.rs`, `crates/candler-schemas/schema/{plugin-manifest.schema.json,README.md}`, `crates/candler-schemas/tests/it/{guard_wire_shapes,guard_refusal,guard_evaluator_protocol}.rs`, `crates/candler-schemas/tests/vectors/{field_classes.toml,refusals/pointers.toml}`, `docs/contract/codes.toml` (one `lifted` key), regenerated `docs/contract/{plugin-manifest,index}.md`
**Consistency Checks**: `cargo nextest run -p candler-schemas --no-tests=fail && cargo check --workspace --all-targets` (expected: PASS)
**Commit**: `feat(schemas)!: make a plug-in manifest declare an evaluator only`

## Step 3: Every fixture and test at `/2`
**Goal**: Every fixture and inline manifest outside `candler-schemas` writes `/2`, and the owning tests pass.
**Implementation Logic**:
Change the schema line of each `/1` writer the rows list under `crates/candler-core` and `crates/candler`, and of any other one Step 1 found. Change nothing else in those files. Run the owning tests of each file you touched.
**Deliverables**: the `crates/candler-core` and `crates/candler` files of the "`/1` writers elsewhere" row
**Consistency Checks**: `cargo nextest run -p candler-core -p candler --no-tests=fail -E 'test(/engine|registry|guard_ground_truth_refusal|guard_cli_evaluate|guard_cli_refusal|guard_run_evaluate|contract_pages|guard_refusal_codes/)'` (expected: PASS)
**Commit**: `test(isolation): write plugin-manifest/2 in every fixture`

## Step 4: The example kit, and the consumer path
**Goal**: The runnable example writes `/2`, and HTN's spec C runs experiment-side on the tip.
**Implementation Logic**:
Change the schema line of the two kit manifests of `examples/colgrep-md-sections/kit/plugins/`. Leave the example's recorded leaves as they are. Then copy HTN P4 spec C's files from its evidence directory into your scratch subdirectory. Declare its box in the experiment file: its MCP server's files as `[[inputs]]` below the experiment's directory, `mcp.servers.*`, `isolation.build.{dockerfile,context,requirements}` and `isolation.egress`. Its plug-in manifest keeps only the evaluator, at `/2`. Run `candler resolve` and a scripted-agent `candler run` with the binary built from your tip, and put both outputs in the leaf report. Remove what Docker built by exact id.
**Deliverables**: `examples/colgrep-md-sections/kit/plugins/{reads,tool_roles}/plugin.toml`; the consumer-path outputs in `__reports__/plugin-evaluator-only/leaves/manifest_contract_v0.md`
**Consistency Checks**: `git grep -n 'plugin-manifest/1' -- crates docs examples/colgrep-md-sections/kit ':!docs/contract/codes.toml' ':!**/CHANGELOG.md'` prints nothing (expected: PASS)
**Commit**: `docs(isolation): write plugin-manifest/2 in the example kit`

## Step 5: Clean the diff and finish the report
**Goal**: The branch holds the contract change and nothing a failed attempt left, with every row rechecked.
**Implementation Logic**:
Reread `git diff feat/plugin-evaluator-only...HEAD` whole. Delete dead code, unused imports, commented-out code, debug output, stray files and leftover probes. Have a `rust-conventions-reviewer` pass read the Rust you wrote, and fix what it finds. Rerun the Step 1 searches on the finished branch and add them to the report beside the first table. Check with `git show --stat` that the `feat(schemas)!` commit touches no crate but `candler-schemas`. Run `cargo fmt --check` and clippy.
**Deliverables**: `__reports__/plugin-evaluator-only/leaves/manifest_contract_v0.md` (the rerun table, the guards' red, the tests run, the reviewer's findings and their fixes)
**Consistency Checks**: `cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings` (expected: PASS)
**Commit**: `reports(isolation): report the plugin-manifest/2 contract`
