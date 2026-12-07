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

## Coordinator go (Step 1)

Coordinator go (2026-12-07): resolver route = production Resolver over FileValues::new(file.fixed()).relative_to(dir), inline in the guard, no preflight step; I8 control = servers `nested/deep/b.txt`

## Boundary table rerun on the finished branch

The same searches over `crates/candler/tests` and `crates/candler-core/tests`:

| Name | Hits left | Verdict |
|:--|:--|:--|
| `i8-env`, `notes.txt`, `candler.test=plugin_environment`, `plugin_environment_serves_live_mcp_tools` | none | gone |
| `Fragment`, `resolve_input_groups`, `support::plugin_env` | none in the two guards | gone from the guards |
| `isolation.build.plugin`, `plugin_env`, `agent-env`, `resolve_experiment`, `agent_env_dir`, `SELECTOR` | `guard_plugin_environment.rs`, `support/plugin_env.rs`, `agent-env/plugin.toml` | stay; depth 2 deletes them |
| `agent-env` | one line: the `FIXTURE` constant of `mcp_tools_e2e.rs` | the one line depth 2 changes when it moves the directory |

## Bite, each clause seen red (each run on a scratch edit, reverted, tree clean afterwards)

I8 (`i8_canary_never_reaches_the_agent`):
- Audience filter flipped in `experiment/inputs.rs` (`InputAudience::Agent | InputAudience::Evaluators`): "the canary `canary-name-5b1e0d97c3a6` is in the agent's inspect (env, mounts, labels)".
- Canary pushed into the agent's `container.env` in `compose_container`: "the canary `canary-bytes-7f3a9c41e2d8` is in the agent's inspect (env, mounts, labels)".
- Ground-truth step disabled and the canary bytes copied into `servers` as `copy.txt`: "the start seeker found files: [\"seeker:start:file:/work/srv/copy.txt\"]". The control, which runs before, passed in that run.
- Control: the assertion is that the seeker's `seeker:control:file:` lines are exactly one, ending in `/nested/deep/b.txt`; the green run passes it, so no other file of the agent holds "bravo".

Live MCP (`experiment_environment_serves_live_mcp_tools`):
- Extension left out (`extension: None`): "the image the container runs was built by this test, not found in docker before it". The image is then one docker already held, which is what the new in-run assertion catches before the server could fail on its import.
- Inputs not mounted: "the client failed: ... python: can't open file '/work/env/client.py': [Errno 2] No such file or directory" (exit code 2).
- `candler-harness/src/mcp.rs` reading `mcp` instead of `mcp.servers`: "the driver plans the cell: InvalidValue { path: ... mcp.servers.servers.tools ... unknown field `tools`".
- Evaluator input declared `audience = "agent"`: "the evaluator-only input is declared and resolved" (left 0, right 1), which fires before the canary check.

## Passing runs

- `cargo nextest run -p candler --run-ignored only -E 'test(i8_canary_never_reaches_the_agent)'`: PASS, 106.6 s (final tree).
- `cargo nextest run -p candler-core --run-ignored only -E 'test(experiment_environment_serves_live_mcp_tools)'`: PASS, 2.2 s (docker's layer cache; the in-run assertion shows the image id was not in docker before the test).
- `cargo clippy -p candler -p candler-core --all-targets -- -D warnings`: clean.
- `cargo nextest run -p candler-core --no-tests=fail -E 'test(/^guard_plugin_environment::/)'`: 12 passed; `guard_plugin_environment.rs` and `support/plugin_env.rs` untouched.

## Docker

No image, container or network was left by the runs: the tests' own cleanup removed what they made, `docker ps -a --filter label=candler.test=mcp_tools -q` prints nothing, and every image in `docker images` predates the session. I removed no id by hand.

## CI names

`experiment_environment_serves_live_mcp_tools` replaces `plugin_environment_serves_live_mcp_tools` (container-e2e.yml l.84); `i8_canary_never_reaches_the_agent` is unchanged (l.75).

## Notes

- Removing `candler.toml` from the I8 world moves the store to `world.store()` (the state home); the test reads it there.
- The rust-conventions reviewer's remaining findings (TRAIT_OBJECT, `let _ = pass`, redundant match arm, `frames_text`) are in code carried over unchanged from `plugin_env_e2e.rs`; I left them to keep the rename diff small.
