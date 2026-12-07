# Container guards: leaf report

## Boundary table (Step 1, on the campaign branch)

Searches: `i8-env`, `agent-env`, `isolation.build.plugin`, `plugin_env`, `Fragment`,
`resolve_input_groups`, `notes.txt`, `plugin_environment_serves_live_mcp_tools`,
`candler.test=plugin_environment`, scoped to `crates/candler/tests` and `crates/candler-core/tests`,
plus the CI list in `.github/workflows/container-e2e.yml`.

| Hit | Where | Goes or stays | Row |
|:--|:--|:--|:--|
| plug-in copy, `candler.toml` `[plugins]`, `notes.txt` control | `crates/candler/tests/it/guard_cli_e2e/i8_e2e.rs` l.346-359, l.440-449 | goes | plug-in copy / control |
| `--set isolation.build.plugin=i8-env/plain` | `i8_e2e.rs` l.380 | goes | `--set` row |
| Bite clause "the plug-in's agent input", module doc "plug-in agent environment" | `i8_e2e.rs` l.8-9, l.248-251 | reworded | Bite clause row |
| `isolation.build.lock=env.lock`, `[gateway] upstream_ca`, fake model | `i8_e2e.rs` | stays | stays row |
| `i8-env` fixture (`plugin.toml`, `agent/notes.txt`) | `crates/candler/tests/fixtures/plugins/i8-env/` | goes | fixture row; only `i8_e2e.rs` reads it |
| `Fragment` import, `fragment()`, `value_of()`, `resolve_input_groups` call | `crates/candler-core/tests/it/guard_container_e2e/plugin_env_e2e.rs` l.18, 37, 196-212, 382 | goes | Fragment row |
| `support::plugin_env::{SELECTOR, agent_env_dir, resolve_experiment}` import | `plugin_env_e2e.rs` l.54, l.416 | goes (from this file) | Fragment row |
| chain build, mounts, driver `.mcp.json`, canary check, `Cleanup` | `plugin_env_e2e.rs` | stays | chain row |
| `TEST_LABEL = candler.test=plugin_environment`, `.with("candler.test", "plugin_environment")` | `plugin_env_e2e.rs` l.58, l.441 | renamed `mcp_tools` | rename row |
| `#[path]`/`mod plugin_env_e2e` | `guard_container_e2e.rs` l.29-30 | renamed | `#[path]` row |
| `plugin_environment_serves_live_mcp_tools` in the CI list | `.github/workflows/container-e2e.yml` l.84 | coordinator edits at merge | n/a |
| `agent-env` fixture (`plugin.toml`, `agent/`, `docker/`, `evaluator/`) | `crates/candler-core/tests/fixtures/plugins/agent-env/` | stays, gains `experiment.toml` | fixture row |
| `support/plugin_env.rs`, `guard_plugin_environment.rs` (many `agent-env`/`isolation.build.plugin` hits) | `crates/candler-core/tests/it/` | stays; depth 2 | not mine |

No hit is covered by no row. No reader of `i8-env` exists beyond `i8_e2e.rs`, so deleting the
fixture breaks nothing.

## Resolver route

Chosen: the production `Resolver` with the experiment file's own values as the file layer
(`FileValues::new(file.fixed()).relative_to(dir)`, `Resolver::new(config).resolve(...)`, no step),
which is the body `support/harness_facts.rs::comparables` already uses between its steps, and
what `support/plugin_env.rs::resolve_experiment` does minus the plug-in step.
Rejected: `comparables` (it plans cells over a fake image service and returns `comparable` JSON,
not the `Resolution` whose `values` the Claude Code driver plans from); `support/experiment_resolution.rs`
(a one-line doc, no helper); `resolve_experiment` (it is the old route and dies at depth 2); the
CLI path (secrets and gateway steps, a whole job). No support module is added: the ten lines live
in the guard.
