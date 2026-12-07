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

Spec defect noted by the verifier: the gate says `index.md` lists `plugin.environment_path_unsupported` as lifted; the generator places it in `plugin-manifest.md` (l.46), which is correct.

## Step 1: where a `/1` manifest is refused today, and the version check

Probe on the base (a throwaway test, deleted): a manifest with `schema = "plugin-manifest/0"` (a wrong tag) and a later unknown table `[bogus]`, and another with `bogus.x = 1` written before `schema`. Both were refused as `ManifestUnknownField` at `/bogus`, never for the version. The derive of a struct with `deny_unknown_fields` meets the unknown key before the tag's error is surfaced.

Consequence once the field is gone and the tag is `/2`: a `/1` manifest that still holds `[agent_environments]` would be refused as `plugin.unknown_field` at `/agent_environments`, not for its version. A `/1` manifest without it is refused for its version at `/schema` (the tag's own message names the expected `plugin-manifest/2`).

Design (R01 §Rulings 1 covers it): in `PluginManifest::from_toml_str`, read first a private head `struct ManifestHead { schema: ManifestSchemaTag }` (no `deny_unknown_fields`, no `JsonSchema`, so no published shape) through the existing `read_toml` and `manifest_error`; then read the full `RawPluginManifest` as today. No second tag, no second error path; the tag type does the check. Cost: the text is parsed twice, a few microseconds on a manifest. One side effect: a document that has no `schema` and also an unknown key now reports the missing `schema` first (still a refusal under `plugin.toml_invalid`'s family; no newly accepted or newly refused input).

## Step 4: the consumer path (HTN P4 spec C, experiment-side)

Spec C is `experiment-inputs-variant.toml` with `candler-plugin.toml`'s evaluator kept and its `[agent_environments]` moved out. Built from this branch's tip (`cargo build -p candler`, `target/debug/candler`), run from a project directory whose `candler.toml` holds `[plugins] dirs = ["../plugin/p4_box"]`. HTN's files were copied to a scratch directory, never edited in place. First attempt (rerun after the verifier's nit): the earlier run never loaded the plug-in; this one does, through `candler evaluate`.

Declared experiment-side, below the experiment's directory:

| Was in the plug-in manifest | Now in `experiment.toml` |
|:--|:--|
| `inputs` (5 server files, `at = "p4_servers"`) | 5 `[[inputs]]`, kinds `p4_servers___init__`, `p4_servers_{movement,liquid,module,gripper}_server` |
| `mcp.servers.<k>.{type,name,command,args}`, 4 servers | the same 16 keys in `[fixed]` |
| `isolation.build.{dockerfile,context,requirements}` | the same keys in `[fixed]`, relative to the experiment: `servers.Dockerfile`, `ctx`, `["servers.in"]` (`mcp>=1.18.0,<2`) |
| (`isolation.egress`) | `["pypi.org:443", "files.pythonhosted.org:443"]` |
| `isolation.build.plugin` | removed (the key no longer exists) |
| plug-in manifest | `plugin-manifest/2` with `name = "p4-box"`, `version`, `command`, `[protocol]`, `[environment]` (uv project `probe`) only |

The evaluator is selected the way a Candler suite selects one: `suite.toml` holds one gate expectation, `kind = "p4"`, `[expectations.evaluator] name = "p4-box", range = "^0.1"`.

Substitutes (what HTN's evidence does not hold, kept minimal):
- The four server files are stdlib stand-ins that answer `initialize` and `tools/list`; HTN's `p4_servers` are not in the evidence.
- The treatment layer (`htn-creator` source, `skill-scripts.Dockerfile`, its `pyproject.toml`) is replaced by a three-line `ARG BASE` / `FROM ${BASE}` / `COPY . /opt/box-context` Dockerfile over a one-file `ctx/`; the treatment `pyproject.toml` requirement is dropped. `mcp>=1.18.0,<2` is kept and was compiled over the network.
- HTN's `p4_probe.py` (its evaluator, which needs the `p4-servers` instrument and a lock not in the evidence) is replaced by a 12-line evaluator on the repository's own `candler-evaluator` helper: kind `p4`, returns `pass`. The manifest keeps HTN's name `p4-box`, its `probe` project and `probe/uv.lock`; the lock was made with `uv lock` against `python/candler-evaluator` as an editable path dependency.
- `RiVault/Reasoning-Small` is replaced by the repository's scripted fake model (`assets/docker/fakemodel`, model `h1`, one shell call then `done`) in a local container. On this macOS host the host-side gateway check could not trust the fake's CA and the fake wants an `x-api-key` header, so the scratch `PATH` held a `curl` shim adding `--cacert` and that header. The endpoint is the host's LAN address (not recorded). The store lives under `$HOME` because Docker Desktop refused the control mounts below `/private/tmp`.

Outputs, from the tip:

| Command | Output |
|:--|:--|
| `candler resolve experiment.toml` | exit 0, the 25 values of the first rerun (no `isolation.build.plugin`, no refusal) |
| `candler run experiment.toml` | job `01a24e92-a27d-7627-b995-e78f69efb37e`; `candler ps`: `"state":"ended (completed)"`, `"progress":"1/1"` |
| `candler evaluate suite.toml` (plug-in loaded from `plugins.dirs`, `/2`) | exit 0, `{"counts":{"pass":1},"failed_requests":[],"outcome_files":[".../outcomes/<run>/p4-box@0.1.0/<request>.jsonl"],...}` |
| `candler show` | `{"schema":"show-counts/1","counts":{"p4-box@0.1.0":{"pass":1}}}` |
| `candler inspect <run>`, `outcomes` | `[{"evaluator": "p4-box@0.1.0", "expectation": "p4.ran", "role": "gate", "status": "pass", "evidence": [{"note": "p4 stand-in evaluator ran"}], "request": "01a24e92-fe61-731b-adc5-e4e4c7b209fa"}]` |

The same scratch setup with only the manifest changed, `candler evaluate suite.toml`, exit 2 each:

| Manifest | Refusal (`refusal/1`) |
|:--|:--|
| `schema = "plugin-manifest/1"` | `"code":"plugin.manifest_invalid","side":"plugin","path":"/schema"`; message: `the plug-in manifest …/plugin.toml is not valid: document is not readable (TOML parse error at line 1, column 10 … schema tag differs from `plugin-manifest/2` (got "plugin-manifest/1"))` |
| `/2` plus `[agent_environments.web]` (`values = {}`, `inputs = []`) | `"code":"plugin.unknown_field","side":"plugin","path":"/agent_environments"`; message: `plug-in manifest holds a field it does not know (TOML parse error at line 15, column 2 … unknown field `agent_environments`, expected one of `schema`, `name`, `version`, `protocol`, `command`, `environment`)` |

Cleanup: the fake-model container removed by id; the images this run built, `sha256:f9f7b153f204` (`candler-ext`), `sha256:32062342b030` (`candler-env`, tag `…b2154f95…`) and `sha256:39be355959d2` (`candler-fakemodel:pe-manifest`), removed by id; the store under `$HOME` and the scratch directory deleted. The `candler-ext:51bc08ae…` image was already on the machine and is left.

## Step 5: the finished branch

Rerun of the Step 1 searches on the tip:

| Search | Result |
|:--|:--|
| `git grep -n 'plugin-manifest/1' -- crates docs examples/colgrep-md-sections/kit ':!docs/contract/codes.toml' ':!**/CHANGELOG.md'` | nothing |
| goes-names over `crates` | only the two new guards of `guard_wire_shapes.rs` (the `/2` manifest with the removed table must name it) and the const they use; no type, field, variant, const or row remains. The campaign README's no-trace sweep must exclude `guard_wire_shapes.rs` for this reason (note for the depth-4 review) |
| `examples/colgrep-md-sections/leaves/probe_candler_v0.md` | unchanged |
| `git show --stat 8681390b` | only `crates/candler-schemas/` and `docs/` |
| `docs/contract/codes.toml` | one added line, the `lifted` key of `plugin.environment_path_unsupported` |

Commits: dc7ea99e (report), 8681390b (`feat(schemas)!`), 97b1e108 (fixtures), c874d8e5 (kit and consumer path), and the closing report commit.

Guards seen red on the base (before any source edit): `a_manifest_of_another_version_is_refused_for_its_version_first` (the base accepted a `/1` manifest, with or without the table) and `a_manifest_declares_no_agent_environment` (the base answered `plugin.manifest_invalid` for the tag, not `plugin.unknown_field`). Both green on the tip.

Tests run: `cargo nextest run -p candler-schemas` (193 passed); the schemas `drift` run with and without `CANDLER_BLESS_SCHEMAS=1`; the contract pages run with and without `CANDLER_BLESS_CONTRACT=1` (7 passed); Step 3's filter on `candler-core` and `candler` (70 passed). `cargo check --workspace --all-targets`, `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` pass.

Changed refusals (already refused inputs): none. The `pointers.toml` "wrong schema tag" manifest vector held `plugin-manifest/2` as its wrong tag; it now holds `plugin-manifest/3`, with the same code and pointer (`/schema`).

Other changes worth a reader's eye:
- `guard_refusal.rs::c2` treated every `codes.toml` row as a live variant; it now requires a `lifted` row to have no variant and any other row to have one.
- `schema/README.md` is a hand-kept table (no generator writes it, as its history shows); its one cell was edited by hand to `/2`.
- A manifest with no `schema` and an unknown key now reports the missing `schema` first (accepted by the coordinator).
- The three removed wire-shape tests also read the five core fixtures; the core's own registry and engine tests read those fixtures.

Reviewer pass (`rust-conventions-reviewer`, Sonnet): no blocking finding; two nits (a doc line on `AGENT_ENVIRONMENT` and on `manifest_text`), both fixed.

Coordinator go (2026-12-07): boundary table as found; version read first through a private `ManifestHead { schema: ManifestSchemaTag }` read by the existing `read_toml`/`manifest_error`, no `deny_unknown_fields`, no `JsonSchema`; `__reports__/diet/audit/plugins/*` left as recorded fixtures; `guard_ground_truth_refusal.rs` holds no `/1` writer.
