# A plug-in is only an evaluator — Architecture Analysis (v0)

Date: 2026-12-04

## Executive Summary

- **Problem.** M5a (R06 D4) let a plug-in manifest declare `[agent_environments.<env>]`: cell values and agent inputs that an experiment selects with `isolation.build.plugin = "<plugin>/<env>"`. The core carries machinery for that one case: a preflight step that loads a derived layer, list appending for `isolation.build.{requirements,prune}`, refusals for a pair taken from one layer, a second input group, an egress union, a ground-truth walk over the plug-in's inputs, and a `who` label. It puts what the agent works on into the evaluator's manifest, against the box border ("run-time software, MCP servers included, belongs in the image build"). HTN P4 on v0.20.0 measured the cost: the plug-in's Dockerfile and context are dropped without a word when the experiment names its own, and the only spec that ran used the plug-in for values and inputs an experiment can already declare.
- **Proposed change.** A plug-in manifest declares an evaluator and nothing about the agent's box. The experiment file is the only source of the agent's environment: `[[inputs]]`, `mcp.servers.*`, `isolation.build.{requirements,lock,dockerfile,context,prune}` and `isolation.egress` already exist there. The manifest format moves to `plugin-manifest/2`.
- **Non-goals.** No change to the evaluator's own uv environment (`PluginEnvironment`, `EnvironmentKey`), to the generic derived layer of `Layered`, to `ValueSource::Derived`, or to the reader of experiment inputs beyond folding its second group into it. No retired-setting refusal for `isolation.build.plugin`: the generic unknown-path refusal answers it.
- **Biggest risks.** Removing too much (generic machinery that the plug-in step happens to use) or too little (a consumer the inventory missed). Losing the two container guards that prove I8 and live MCP tools, which today run only through a plug-in environment.
- **Validation.** Both container guards rewritten onto the experiment-side path and seen red under their Bite before the old path is removed; every "goes" name has no hit on the tip; every "stays" row is still there; a copy of HTN P4 spec C, declared experiment-side with a `/2` manifest, resolves and runs under a scripted agent.

## Evidence

HTN P4, `htn-eval-clean/__reports__/htn_eval_clean/04-findings_layered_box_v0.md` (2026-12-02, Candler v0.20.0; the worktree `/Users/hacker/Documents/tmp/claude-worktrees/mcp-python-ingestion/htn-eval-clean`, read-only), with its evidence under `p4_evidence/`:

| Spec | Outcome | Evidence file |
|:--|:--|:--|
| A. plug-in `isolation.build.dockerfile`+`.context`, experiment `isolation.build.dockerfile`+`.context` | `resolve` exit 0, no refusal; the job fails `jobs.server_exited_at_start`: the plug-in's layer was never built | `run-twolayer.refusal.json`, `run-twolayer.events.jsonl`, `build-layers.txt` |
| B. a wheel under `isolation.build.requirements` | `resolve.preflight_failed`: the wheel is read as a requirements file | `resolve-wheel.refusal.json` |
| C. servers as agent inputs, `mcp>=1.18,<2` as requirement, the experiment's Dockerfile layer | runs; four typed `mcp.*` servers live | `experiment-inputs-variant.toml`, `inspect.json`, `box-mcp.json`, `box-binding.txt` |

Spec C still selected the plug-in environment for its values. Nothing in the experiment needed it: every value and input it carried has an experiment-side path. The experiment-side form has not been measured on its own; the campaign's depth-1 guards measure it.

## Current State

```mermaid
graph LR
  M[plugin.toml<br/>agent_environments.env] -->|isolation.build.plugin| S[plugin_environment@1]
  S -->|Derived layer| L[Layered values]
  S -->|second input group| I[resolve_input_groups]
  S -->|plugin_egress| E[unite_egress in plan.rs]
  S -->|fragment_of| IMG[image: pair_split, lock_split,<br/>plug-in-first prune/requirements]
  S -->|fragment_of| PIN[reference_pin entries]
  S -->|from_plugin, who| GT[ground_truth]
  X[experiment.toml] --> L
  X --> I
```

## Inventory (checked in the worktree at b0942a30)

| Concept | Owning code | After removal |
|:--|:--|:--|
| Manifest declaration | `candler-schemas/src/evaluation.rs`: `AgentEnvironment`, `AgentInput`, `RawAgentInput`, `PluginManifest::{agent_environments, with_agent_environments}`, the field of `RawPluginManifest`, `EvaluationError::EnvironmentPathUnsupported` with its arm in `refusal_impls.rs::evaluation_path` and its `refusal_table!` row (the function itself is generic and stays) | deleted; `[agent_environments]` then fails as `plugin.unknown_field` |
| Setting path | `candler-schemas/src/execution/paths.rs::ISOLATION_BUILD_PLUGIN` and its const assert; `candler-core/src/resolve/paths.rs::CONFIGURATION_PATHS` | deleted; `--set isolation.build.plugin` and `[fixed]` fall to the generic unknown-path refusals |
| Derived layer | `resolve/steps/plugin_environment.rs` (`Fragment`, `PluginEnvironmentStep`, `PluginEnvironmentRefusal`, `plugin_egress`, `unite_egress`), `steps/mod.rs`, `preflight.rs` (`ResolveError::PluginEnvironment`), `refusal.rs` | deleted |
| Image | `steps/image.rs`: `fragment_of`, `from_plugin`, `pair_split`, `lock_split`, the pair branch of `extension_of`, plug-in-first appending in `prune_of` and `requirement_entries` | the experiment's values only |
| Pin | `steps/reference_pin.rs::entries` calls `requirement_entries(ctx, fragment_of(ctx).as_ref())` | `requirement_entries(ctx)` |
| Ground truth | `steps/ground_truth.rs`: `from_plugin`, `input_exposures`, the `who` label; `GroundTruth::from_inputs(inputs, own_kinds)` | `from_inputs(inputs)` |
| Inputs | `experiment/inputs.rs::resolve_input_groups` (one non-test caller, `candler/src/commands/run.rs`) | folded into `resolve_inputs` |
| CLI | `commands/run.rs`: `selected_fragment`, `declare_inputs` with the plug-in group, `own_kinds` | `resolve_inputs(store, file.inputs(), experiment_dir)` |
| Egress | `runner/plan.rs` import (l.40) and `unite_egress(plugin_egress(..), ..)` (l.833–837) | `egress::settle(at(ISOLATION_EGRESS), at(ISOLATION_NETWORK))` |
| Codes | `docs/contract/codes.toml`: `plugin.environment_path_unsupported` (l.423), `isolation.plugin_environment_missing` (l.1926) | `lifted`, never deleted (precedent `jobs.treatment_unset`, l.969) |
| Generated | `crates/candler-schemas/schema/*`, `docs/contract/{plugin-manifest,configuration-paths,index}.md` | regenerated |
| Tests | `candler-core/tests/it/guard_plugin_environment.rs` and its `mod` line, `support/plugin_env.rs`, `tests/fixtures/plugins/agent-env/`, `candler/tests/fixtures/plugins/i8-env/`; rows in `guard_wire_shapes`, `guard_refusal_codes::wrapped_cases`, `guard_settings_out_of_cell`, `field_classes.toml`, `field_paths.toml`, `guard_ground_truth_refusal`, `guard_ref_context`, a comment in `guard_opencode_driver` | deleted or edited |
| Container guards | `guard_container_e2e/plugin_env_e2e.rs::plugin_environment_serves_live_mcp_tools`; `guard_cli_e2e/i8_e2e.rs::i8_canary_never_reaches_the_agent`; the CI list in `.github/workflows/container-e2e.yml` (l.75, l.84) | rewritten onto the experiment-side path, not deleted |
| Design | `__design__/architecture.md` l.137, l.645, l.996, l.~1005, § Plug-in agent environments (l.1012–1040) | rewritten to describe what is |

No other surface (MCP server, `resolve` command, Python helper, README, `examples/` apart from two kit manifests) reads plug-in environments.

## Boundaries

### Goes, beyond the inventory

| Consumer | Where | Change |
|:--|:--|:--|
| Hand count of `EvaluationError` variants | `candler-schemas/tests/it/guard_refusal.rs:186` `("EvaluationError", 14)` | 13 |
| Configuration path table length | `candler-core/src/resolve/paths.rs:154` `[PathRow; 49]`, row l.350, import l.13 | `[PathRow; 48]` |
| Setting const and const assert | `candler-schemas/src/execution/paths.rs:84`, `:178` | deleted |
| Field-path oracle row | `candler-core/tests/oracle/vectors/field_paths.toml:153–155` (hand-written) | deleted |
| Field-class vector | `candler-schemas/tests/vectors/field_classes.toml:16` | deleted |
| Catalogue wiring | `resolve/refusal.rs` l.16, 46, 192–194, 251, 278, 306; `preflight.rs` l.225, 430–435 | deleted; exhaustive matches show any arm left over |

### Stays

| Kept | Where | Why |
|:--|:--|:--|
| `Layered`'s derived layer, `Layered::derive`, `resolve` | `resolve/layers.rs` | every deriving step writes through it |
| `ValueSource::Derived{step, from}`, `derived`, `derived_from` | `candler-schemas/src/values.rs:37–92` | a run-manifest wire shape |
| `StepReport::derive_from` | `resolve/preflight.rs:79–87` | generic step API |
| `ResolveError::DerivedTwice` and its `[internal]` row | `preflight.rs`, `codes.toml:1399` | generic wiring fault |
| `render_source` | `candler/src/commands/resolve.rs:326` | prints every source kind |
| `impl Eq for JsonValue` | `values.rs:139` | a correct impl on a public type; dropping it breaks for nothing |
| The evaluator's `PluginEnvironment`, `strict_environment`, `EnvironmentKey`, `RegistryError`, `registry/manifest.rs` | `candler-schemas/src/evaluation.rs`, `evaluation/registry/` | the evaluator's own environment |
| `resolve_inputs` and its `..`/absolute refusal | `experiment/inputs.rs:88–102`, `:241` | the one reader of experiment inputs |
| `ref:` entry checks in `reference_pin` | `steps/reference_pin.rs` | covered by `guard_reference_pin::a_url_source_and_an_absent_reference_are_refused` |
| `GroundTruth`'s check of the experiment's inputs and build context | `steps/ground_truth.rs` | I8 on the experiment-side path |
| Driver guards for `mcp.servers.*` | `guard_claude_code_driver.rs`, `guard_opencode_driver.rs` | must cover dotted `mcp.servers.<name>` leaves before `a_plugins_mcp_servers_reach_{claude_code,opencode}` go |

Two claims of an earlier draft did not survive: no `[internal]` row names `FragmentError`, and `guard_resolve_surface.rs` holds no `(20, 19, 5)` class count.

A limit the HTN migration depends on: an experiment input's `path` may not be absolute or hold `..` (`experiment/inputs.rs::walk`, l.241), so the agent's files sit below the experiment file's directory. The plug-in environment escaped this by resolving against the plug-in's directory.

## Target State

```mermaid
graph LR
  X[experiment.toml<br/>inputs, mcp.servers, isolation.build.*, egress] --> L[Layered values]
  X --> I[resolve_inputs]
  L --> IMG[image]
  L --> PIN[reference_pin]
  L --> E[egress::settle per cell]
  I --> GT[ground_truth]
  L --> GT
  M[plugin.toml /2] --> EV[evaluator only]
```

## Rulings (Eliott, 2026-12-04)

1. **Bump to `plugin-manifest/2`.** `PLUGIN_MANIFEST_SCHEMA` (`candler-schemas/src/evaluation.rs:38`) becomes `"plugin-manifest/2"`; a `/1` manifest is refused for its version before any field is read, with a guard. Every remaining `plugin-manifest/1` writer changes (26 files at b0942a30, counted with `git grep -c 'plugin-manifest/1' -- . ':(exclude)__roadmap__' ':(exclude)__reports__'`), the `examples/colgrep-md-sections/kit/plugins/{reads,tool_roles}` manifests among them; that example's recorded report text stays.
2. **The removal lands first; HTN migrates before it bumps its pin past it.** HTN pins v0.21.0, so nothing breaks there until it moves. Its `candler-plugin.toml` holds `[agent_environments.bio-opentrons]`, `candler-experiments/phase6-run2/experiment.toml` sets `isolation.build.plugin`, and `__roadmap__/htn-eval-clean/next/next/plugin_box.md` (⬜) builds on the removed design and should be redrafted. Coordination goes through Eliott only.
3. **A standalone campaign plus amendment A15.** `__roadmap__/plugin-evaluator-only/` holds the work; A15 in `candler-v1/contracts/parity/alignment/surfaces/isolation/README.md` sweeps the gates that name the old design.
4. **`lock_bytes`'s duplicate source-name check runs for every experiment.** Two requirement sources with one file name collide in `/lock-src` even with one layer. The newly refused input gets a guard, seen red on the base.

Decided in the plan without a question: no named refusal for the retired setting. The generic unknown-path refusal applies, and the lifted code's sentence says what holds now.

## Version Effect

- `candler-schemas`: one `feat(schemas)!` commit touching only that crate (0.x minor bump), then the compile migration in the next commit of the same leaf.
- `candler-core`: loses public items (`plugin_egress`, `unite_egress`, `resolve_input_groups`, `PluginEnvironmentRefusal`, `ResolveError::PluginEnvironment`) and changes `GroundTruth::from_inputs`; a breaking bump.
- With a `BREAKING CHANGE`, the pull request takes the Reviewed-PR lane.

## Risk Register

| Risk | Mitigation |
|:--|:--|
| Over-removal of generic machinery | the Stays table in every leaf; Step 0 colgrep recheck; the review leaf reruns it on the integrated branch |
| Under-removal (a consumer missed) | the no-trace `git grep`; exhaustive matches; a hit no row covers is a spec defect reported before code |
| The container guards lose their proof | rewritten at depth 1, seen red under their Bite, before the old path goes |
| A moved digest | no existing cell used the plug-in layer; DIGEST and GOLDEN unchanged, a move is a defect |
| Accretion while collapsing | the "You are not alone" section in every brief; verifiers attack duplicated helpers, always-`None` options, one-group loops |

## Observation, out of scope

The input and fragment producers live in the CLI binary (`commands/run.rs`), not behind a `candler-core` op. That belongs to the API-boundary work.
