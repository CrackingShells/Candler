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

## Step 4: the consumer path (HTN P4 spec C, experiment-side)

Spec C is `experiment-inputs-variant.toml` with `candler-plugin.toml`'s evaluator kept and its `[agent_environments]` moved out. Built from this branch's tip (`cargo build -p candler`, `target/debug/candler`). Copied to a scratch directory, never edited in place.

Declared experiment-side, below the experiment's directory:

| Was in the plug-in manifest | Now in `experiment.toml` |
|:--|:--|
| `inputs` (5 server files, `at = "p4_servers"`) | 5 `[[inputs]]`, kinds `p4_servers___init__`, `p4_servers_{movement,liquid,module,gripper}_server` |
| `mcp.servers.<k>.{type,name,command,args}`, 4 servers | the same 16 keys in `[fixed]` |
| `isolation.build.{dockerfile,context,requirements}` | the same keys in `[fixed]`, relative to the experiment: `servers.Dockerfile`, `ctx`, `["servers.in"]` (`mcp>=1.18.0,<2`) |
| (`isolation.egress`) | `["pypi.org:443", "files.pythonhosted.org:443"]` |
| `isolation.build.plugin` | removed (the key no longer exists) |
| plug-in manifest | `schema = "plugin-manifest/2"`, `name`, `version`, `command`, `[protocol]`, `[environment]` only |

Substitutes (what HTN's evidence does not hold, kept minimal):
- The four server files are stdlib stand-ins that answer `initialize` and `tools/list`; HTN's `p4_servers` are not in the evidence.
- The treatment layer (`htn-creator` source, `skill-scripts.Dockerfile`, its `pyproject.toml`) is replaced by a three-line `ARG BASE` / `FROM ${BASE}` / `COPY . /opt/box-context` Dockerfile over a one-file `ctx/`, and the treatment `pyproject.toml` requirement is dropped; `mcp>=1.18.0,<2` is kept and was compiled over the network.
- `RiVault/Reasoning-Small` is replaced by the repository's scripted fake model (`assets/docker/fakemodel`, model `h1`, one shell call then `done`), started from a local container. On this macOS host the host-side gateway check could not trust the fake's CA and the fake wants an `x-api-key` header, so the scratch `PATH` held a `curl` shim adding `--cacert` and that header. The endpoint is the host's LAN address (redacted below as `<lan-ip>`).
- The plug-in manifest was not loaded by a command here (no `evaluate` ran); `plugin-manifest/2` reading is covered by the schemas guards and the core registry fixtures.

`candler resolve experiment.toml`: exit 0, 25 values: `harness`, `inputs`, `isolation.egress`, `isolation.env_lock`, `isolation.image`, the 16 `mcp.servers.*` keys, `model.endpoint` (`https://<lan-ip>:<port>`), `model.id`, `permission_mode`, `prompt.template`. No `isolation.build.plugin`, no refusal.

`candler run experiment.toml`: printed the job id `01a24e8a-af33-709f-b6f8-c54130d9df18`; `candler ps`: `state "ended (completed)"`, `progress "1/1"`, `failed false`; the job's events hold `run.started`, `run.ended`, `job.ended`, `completed`, 3 containers created and destroyed, no start-check failure. `candler inspect <run>`: `integrity` valid, and an `mcp` block showing the four servers (`mcp.servers.<k>.args = ["-m", "p4_servers.<k>"]`, `name`, `command`, `codemode`).

Cleanup: the fake-model container removed by id; images `sha256:5d1f87d08124` (`candler-ext`), `sha256:116bf4f51f3c` (`candler-env`, tag `…b2154f95…`) and `candler-fakemodel:pe-manifest` (`ee12bbb434b1`) removed. One `candler-ext:51bc08ae…` (`c609a0e52efe`) was already on the machine and is not mine to delete.
