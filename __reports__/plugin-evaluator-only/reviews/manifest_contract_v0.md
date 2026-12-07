# manifest_contract: review v0

**Verdict:** PASS, one pass by `spec-verifier` (Sonnet) on `feat/plugin-manifest-2` at 3c050f13, with three nits. One went back to the implementer: the spec C run had never loaded its `/2` manifest. The rerun landed as 24e04269. The other two are recorded below.

## Coordinator go applied at Step 1
- **Version first.** A private `ManifestHead { schema: ManifestSchemaTag }` is read first in `PluginManifest::from_toml_str`, through the existing `read_toml`/`manifest_error`. It has no `deny_unknown_fields` and no `JsonSchema`, so it publishes no shape.
- **Why it was needed.** On the base, a manifest with a wrong tag and an unknown key was refused for the field, never for its version. Without this, a `/1` manifest that still held `[agent_environments]` would have met `plugin.unknown_field`.
- **The accepted side effect.** A manifest with no `schema` and an unknown key now reports the missing `schema` first. No test expectation changed code or pointer because of it. The `pointers.toml` vector that used `/2` as its wrong tag now uses `/3`, with the same code and pointer.
- **What stays as recorded.**
  - The audit fixtures under `__reports__/diet/audit/plugins/*` keep `/1`.
  - `examples/colgrep-md-sections/leaves/probe_candler_v0.md` is unchanged.

## What the verifier attacked
| Target | Result |
|:--|:--|
| `codes.toml` | one added `lifted` line, for `plugin.environment_path_unsupported`; no code deleted |
| Generated files | the schemas `drift` filter 6/6 and `contract_pages::` 7/7, both without bless; `schema/README.md` is hand-kept, one cell changed |
| Refusals | a `/2` manifest with the table gives `plugin.unknown_field` at `/agent_environments`; `/1` and `/3` give `plugin.manifest_invalid` at `/schema`, naming `plugin-manifest/2`; the guards have a positive `/2` control |
| c2 guard | `seen.contains(code) != lifted`: a lifted row has no emitting variant, every other row still needs one; this is stricter, not weaker |
| Evaluator environment, `evaluation_path` | untouched; only the one arm is gone |
| `feat(schemas)!` 8681390b | `crates/candler-schemas/` and `docs/` only, with a `BREAKING CHANGE:` footer stating the migration |
| `/1` writers | no live writer is left; the only hits are recorded history |
| "Stays" rows | `ValueSource::Derived`, `derived_from`, `impl Eq for JsonValue` and `derived_source_carries_an_optional_location` all remain |
| Accretion and leftovers | none |

## Consumer path (after the rerun)
A copy of HTN P4 spec C has its box declared in `experiment.toml`, its plug-in at `/2` and evaluator-only, and is selected by a suite through `[plugins] dirs`. On the tip build:
- `resolve` exit 0;
- `run` completed 1/1;
- `evaluate` `{"pass":1}`;
- `inspect` shows the outcome of `p4-box@0.1.0`.

With only the manifest changed:
- at `/1`, `evaluate` is refused as `plugin.manifest_invalid` at `/schema`;
- at `/2` with `[agent_environments.web]`, it is refused as `plugin.unknown_field` at `/agent_environments`.

The substitutes are named in the leaf report:
- stdlib stand-ins for the four MCP servers;
- a three-line Dockerfile;
- a 12-line evaluator in place of `p4_probe.py`;
- the scripted fake model;
- a `curl` shim for the host-side gateway check.

So this proves the experiment-side route and the `/2` CLI path. It does not prove HTN's own servers.

## Recorded, not changed
- **Spec defect in the gate.** It says `index.md` lists the code as lifted. The generator places it in `docs/contract/plugin-manifest.md` (l.46), which is the right page.
- **Note for depth 4.** `crates/candler-schemas/tests/it/guard_wire_shapes.rs` must name `agent_environments` to prove its refusal, so the campaign's no-trace sweep excludes that file.

## Integration
The branch was based on the campaign tip, so no rebase was needed. It merged as 1ec46d63, 26 files, all within the leaf's ownership.
