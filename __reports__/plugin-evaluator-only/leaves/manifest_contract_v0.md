# Leaf report: manifest_contract (v0)

## Step 1: boundary table (campaign branch, 36d39e84)

Searches: colgrep over `crates/candler-schemas`, plus `git grep` of the "goes" names and of `plugin-manifest/1` over the whole tree (`python/`, `scripts/`, `.github/` included).

| Hit | file:line | goes / stays | Row |
|:--|:--|:--|:--|
| `AgentEnvironment`, `AgentInput`, `RawAgentInput`, `agent_environments`, `with_agent_environments`, `environment_path_allowed` use | `candler-schemas/src/evaluation.rs` l.432-679 | goes | Manifest types |
| `EnvironmentPathUnsupported` variant | `evaluation.rs:139`, doc l.499, l.527 | goes | Refusal |
| its arm and table row | `refusal_impls.rs:227`, `:285` | goes | Refusal |
| `ISOLATION_BUILD_PLUGIN` and its assert | `execution/paths.rs:84`, `:178` | goes | Setting const |
| `"agent_environments" = "optional"` | `tests/vectors/field_classes.toml:16` | goes | Field class |
| three `agent_environments_*` tests | `guard_wire_shapes.rs:109-231` | goes | Wire-shape tests |
| `plugin.environment_path_unsupported` | `docs/contract/codes.toml:423` | `lifted` | Code |
| `PLUGIN_MANIFEST_SCHEMA`, two doc lines | `evaluation.rs:38`, `:403`, `:453` | goes (`/2`) | Version |
| generated schema and contract pages | `schema/plugin-manifest.schema.json`, `schema/README.md`, `docs/contract/{plugin-manifest,index}.md` | regenerated | Generated |
| `/1` writers in the crate | `evaluation.rs`, `guard_evaluator_protocol.rs:170,182`, `guard_refusal.rs:309,749,764`, `guard_wire_shapes.rs:95`, `pointers.toml` (10 vectors) | `/2` | `/1` writers in schemas |
| `/1` writers elsewhere | core fixtures `engine/{plugin,plugin_bare,plugin_pool,plugin_second}.toml`, `registry/plugin/plugin.toml`; `candler/tests/fixtures/plugins/{graded-trace,needs-inputs}/plugin.toml`; `guard_cli_evaluate.rs:608`, `guard_cli_refusal.rs:133,335,375`, `guard_run_evaluate.rs:70`; kit `plugins/{reads,tool_roles}/plugin.toml` | `/2` | `/1` writers elsewhere |
| `guard_ground_truth_refusal.rs` named by the row | holds no `plugin-manifest/1` | row names a file with nothing to change | spec nit |
| `examples/colgrep-md-sections/leaves/probe_candler_v0.md:303` | recorded report | stays | Recorded example report |
| `__reports__/diet/audit/plugins/{audit_file,audit_second}/plugin.toml` | recorded audit fixtures, read only by `__reports__/diet/audit/commands.sh` | stays (recorded; outside the leaf scope and the gate's paths) | not in the rows; reported, not a defect |
| other `__reports__`, `__roadmap__` hits | recorded or planning text | stays | scope boundary |
| `python/`, `scripts/`, `.github/` | no `plugin-manifest` hit | none | none |
| `ValueSource::Derived`, `evaluation_path` other arms, `PluginEnvironment`, `strict_environment` | unchanged | stays | Stays rows |

No hit lacks a row. No spec defect.

## Step 1: where a `/1` manifest is refused today, and the version check

Probe on the base (a throwaway test, deleted): a manifest with `schema = "plugin-manifest/0"` (a wrong tag) and a later unknown table `[bogus]`, and another with `bogus.x = 1` written before `schema`. Both were refused as `ManifestUnknownField` at `/bogus`, never for the version. The derive of a struct with `deny_unknown_fields` meets the unknown key before the tag's error is surfaced.

Consequence once the field is gone and the tag is `/2`: a `/1` manifest that still holds `[agent_environments]` would be refused as `plugin.unknown_field` at `/agent_environments`, not for its version. A `/1` manifest without it is refused for its version at `/schema` (the tag's own message names the expected `plugin-manifest/2`).

Design (R01 §Rulings 1 covers it): in `PluginManifest::from_toml_str`, read first a private head `struct ManifestHead { schema: ManifestSchemaTag }` (no `deny_unknown_fields`, no `JsonSchema`, so no published shape) through the existing `read_toml` and `manifest_error`; then read the full `RawPluginManifest` as today. No second tag, no second error path; the tag type does the check. Cost: the text is parsed twice, a few microseconds on a manifest. One side effect: a document that has no `schema` and also an unknown key now reports the missing `schema` first (still a refusal under `plugin.toml_invalid`'s family; no newly accepted or newly refused input).
