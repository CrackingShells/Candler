# Container guards

**Goal**: `i8_canary_never_reaches_the_agent` and the live-MCP guard prove I8 and a live MCP server on the experiment-side path, with no plug-in environment in either, each seen red under its Bite, while the old layer still exists (critical: these are the only consumer-path proofs of the box, and the removal at depth 2 must not land without them)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit the guard that passes with its Bite seen, and list the rest in the leaf report. Each Docker run of these guards takes minutes; run each with its filter, never the whole container suite.
**Branch**: `test/plugin-evaluator-only-guards`, worktree from `feat/plugin-evaluator-only`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/plugin-evaluator-only HEAD` succeeds
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[cmd]` `docker info` answers, and the harness base image the live guard names is present or buildable
**Success Gates**:
- ⬜ `i8_e2e.rs` copies no plug-in, writes no `[plugins]` section and passes no `--set isolation.build.plugin`; its agent files are the experiment's own `servers` input from `support/seam.rs::declare_inputs`, and the seeker's positive control reads a file of that input instead of `notes.txt`
- ⬜ `plugin_env_e2e.rs` is renamed `mcp_tools_e2e.rs`, its test `experiment_environment_serves_live_mcp_tools`, its label `candler.test=mcp_tools`; it imports nothing from `resolve::steps::plugin_environment` nor `support::plugin_env`, builds its extension from the resolved experiment values `isolation.build.dockerfile` and `isolation.build.context`, and resolves its inputs with `resolve_inputs` from the experiment's own `[[inputs]]`
- ⬜ `crates/candler-core/tests/fixtures/plugins/agent-env/experiment.toml` declares the values the old `[agent_environments.tiny]` held, and the two inputs (`mcp_server`, `agent`, at `env`; the `evaluator` directory, audience `evaluators`); the fixture's directory is named by one constant in `mcp_tools_e2e.rs`, so depth 2 moves it by changing one line
- ⬜ `crates/candler/tests/fixtures/plugins/i8-env/` is deleted, and nothing reads it
- ⬜ Each guard was seen red under each clause of its Bite, and the leaf report quotes the failing assertion of each; then `cargo nextest run -p candler --run-ignored only -E 'test(i8_canary_never_reaches_the_agent)'` and `cargo nextest run -p candler-core --run-ignored only -E 'test(experiment_environment_serves_live_mcp_tools)'` list each test as passed
- ⬜ `guard_plugin_environment.rs` and `support/plugin_env.rs` are unchanged and still pass (they go at depth 2), and `cargo clippy -p candler -p candler-core --all-targets -- -D warnings` passes
- ⬜ Every image, container and network the runs made is removed by exact id; `docker ps -a --filter label=candler.test=mcp_tools -q` prints nothing after the runs
**References**: [R01 §Boundaries](../../__reports__/plugin-evaluator-only/00-architecture_removal_plan_v0.md) — the container-guard rows; R01 §Evidence — HTN P4 spec C, the case these guards stand for; `crates/candler/tests/it/support/seam.rs` — the input trees and the canary; `.github/workflows/container-e2e.yml` l.75, l.84 — the expected list the coordinator edits at the merge
**Reuses**: `support/seam.rs` (`declare_inputs`, `servers_tree`, `truth_tree`, `CANARY_BYTES`, `CANARY_NAME`, `occurrences`); the existing `Cleanup`, `docker`, `frames_text` and chain-building code of the live guard; `experiment::inputs::resolve_inputs`; an existing resolver route for an experiment file, chosen in Step 1 among `support/harness_facts.rs::comparables`, `support/experiment_resolution.rs` and the production `candler_core` path the CLI takes; the `agent-env` fixture's `agent/`, `docker/` and `evaluator/` files, unchanged
**Removes**: the plug-in copy, `[plugins]` and `--set` of `i8_e2e.rs`; `fragment()`, `value_of()` and the `resolve_input_groups` call of the live guard; the `i8-env` fixture
**Verifier**: `spec-verifier` (Sonnet), one pass. Attack targets: does each Bite really go red (the verifier applies one clause per guard on a scratch copy and reruns it); does the live guard build its extension in this run, or does it pass on an image a cached tag already holds; does the I8 positive control match a file the agent really has; did a helper appear that duplicates `seam.rs` or the live guard's own code; is any old-path import, constant or comment left

Scope boundary: test code and fixtures only, in the files the campaign README gives this leaf. No production code. Do not touch `guard_plugin_environment.rs`, `support/plugin_env.rs`, `support/mod.rs`, `tests/it/main.rs`, the `agent-env` fixture's `plugin.toml`, or the CI workflow; the coordinator edits the CI expected list in this leaf's merge, from the test names your report gives.

Boundary rows (from R01 §Boundaries):
| Row | Where (b0942a30) | Goes or stays |
|:--|:--|:--|
| Plug-in copy, `candler.toml` `[plugins]`, `notes.txt` control | `i8_e2e.rs` l.346–358, l.441–448 | goes; the control reads a `servers` file |
| `--set isolation.build.plugin=i8-env/plain` | `i8_e2e.rs` l.380 | goes |
| I8 Bite clause "the canary in the plug-in's agent input" | `i8_e2e.rs` l.248–251 | becomes "the canary in the experiment's agent input `servers`" |
| `--set isolation.build.lock=env.lock`, the `[gateway] upstream_ca` setting, the fake model | `i8_e2e.rs` | stays |
| `Fragment`, `fragment()`, `value_of()`, `resolve_input_groups`, `support::plugin_env` imports | `plugin_env_e2e.rs` l.18, l.37, l.54, l.196–213, l.382 | goes |
| The chain build (harness base, env layer, extension), the mounts, the driver's `.mcp.json`, the canary check, `Cleanup` | `plugin_env_e2e.rs` | stays, fed from the experiment's values |
| `#[path]`/`mod plugin_env_e2e` | `guard_container_e2e.rs` l.29–30 | renamed `mcp_tools_e2e` |
| `i8-env` fixture | `crates/candler/tests/fixtures/plugins/i8-env/` | goes |
| `agent-env` fixture files | `crates/candler-core/tests/fixtures/plugins/agent-env/` | stays at depth 1, gains `experiment.toml`; depth 2 deletes `plugin.toml` and moves the directory |

## Step 1: Recheck the boundaries and choose the resolver route
**Goal**: The leaf's rows are confirmed on the campaign branch, and the route by which the live guard turns an experiment file into cell values is chosen from code that exists.
**Implementation Logic**:
Load the `designing-tests` skill. Build the colgrep index on your worktree. With `paths` scoped to your worktree, search for every name of the rows: `i8-env`, `agent-env`, `isolation.build.plugin`, `plugin_env`, `Fragment`, `resolve_input_groups`, `notes.txt`, `plugin_environment_serves_live_mcp_tools`, and `candler.test=plugin_environment`. Record every hit in a table at the top of your scratch notes: hit, file:line, goes or stays, and the row it matches. A hit outside your files that would break once you change yours is a spec defect.
Then read the candidate routes for the live guard's values: `support/harness_facts.rs::comparables`, `support/experiment_resolution.rs`, and the path `candler run` takes from an `ExperimentFile` to a `Resolution`. Choose the one that resolves an experiment file through the production resolver with the least new code. A new support module is a defect if one of these already does the job. Report the table and the chosen route to the coordinator, and wait for the go.
**Deliverables**: `__reports__/plugin-evaluator-only/leaves/container_guards_v0.md` (the boundary table and the chosen route)
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(isolation): recheck the container guards' boundaries`

## Step 2: The I8 guard on experiment inputs
**Goal**: `i8_canary_never_reaches_the_agent` runs a real `candler run` whose agent files and canary come only from the experiment.
**Implementation Logic**:
Delete the plug-in copy, the `candler.toml` write and the `--set isolation.build.plugin` argument. `declare_inputs` already gives the agent the `servers` input and the evaluators the `truth` input with the canary. Point the seeker's positive control at a file of `servers_tree()` whose text is distinctive enough to match only itself. Rewrite the module doc and the `Guards: / Oracle: / Bite:` comment to say what the test now declares; the Bite's third clause becomes "disable the ground-truth step with the canary copied into the `servers` input". See each clause red on a scratch edit, record the assertion that fails, revert the edit, then run the guard green. Delete `crates/candler/tests/fixtures/plugins/i8-env/`.
**Deliverables**: `crates/candler/tests/it/guard_cli_e2e/i8_e2e.rs` (`i8_canary_never_reaches_the_agent`); the deleted `crates/candler/tests/fixtures/plugins/i8-env/`
**Consistency Checks**: `cargo nextest run -p candler --run-ignored only -E 'test(i8_canary_never_reaches_the_agent)'` (expected: PASS)
**Commit**: `test(isolation): prove I8 on the experiment's own inputs`

## Step 3: The live-MCP guard on experiment values
**Goal**: `experiment_environment_serves_live_mcp_tools` builds the chain and serves the MCP server from an experiment file.
**Implementation Logic**:
Write `experiment.toml` in the `agent-env` fixture: the four values of `[agent_environments.tiny.values]`, the `mcp_server` input (`path = "agent"`, `at = "env"`) and the `evaluator` input with audience `evaluators`, and whatever else the chosen route needs to resolve (model, prompt, permission mode, the values `resolve_experiment` set). Rename the file and its `mod` lines with `git mv`. Resolve the experiment through the route Step 1 chose. Take the extension's Dockerfile and context from the resolved values, and the inputs from `resolve_inputs` over the experiment's `[[inputs]]` against the fixture directory. Name that directory once, in one constant. Drop `fragment()`, `value_of()` and every old import. Keep the chain build, the mounts, the driver's `.mcp.json`, the canary check and `Cleanup` as they are, and rename the label. Rewrite the doc comment; the Bite stays four clauses: the extension left out, the inputs not mounted, the driver reading `mcp` instead of `mcp.servers`, and the evaluator input declared for the agent. See each red, then green.
**Deliverables**: `crates/candler-core/tests/it/guard_container_e2e/mcp_tools_e2e.rs` (`experiment_environment_serves_live_mcp_tools`, `TEST_LABEL`, the fixture-directory constant); `crates/candler-core/tests/it/guard_container_e2e.rs` (the renamed `#[path]`/`mod` lines); `crates/candler-core/tests/fixtures/plugins/agent-env/experiment.toml`
**Consistency Checks**: `cargo nextest run -p candler-core --run-ignored only -E 'test(experiment_environment_serves_live_mcp_tools)'` (expected: PASS)
**Commit**: `test(isolation): serve live MCP tools from an experiment's own box`

## Step 4: Clean the diff and finish the report
**Goal**: The branch holds only the two rewrites, the new fixture file and the deleted fixture, with every row rechecked.
**Implementation Logic**:
Reread `git diff feat/plugin-evaluator-only...HEAD`. Delete anything a failed attempt left: unused imports, helpers nothing calls, commented-out code, debug output, stray files. Rerun the Step 1 searches on the finished branch and add them to the report beside the first table. Run clippy and the old guards that still exist (`guard_plugin_environment`), to show they are untouched. List the Docker ids you removed. Give the two test names for the CI expected list: `experiment_environment_serves_live_mcp_tools` replaces `plugin_environment_serves_live_mcp_tools`, and the I8 name is unchanged.
**Deliverables**: `__reports__/plugin-evaluator-only/leaves/container_guards_v0.md` (the rerun table, each Bite's red assertion, the passing runs, the Docker ids removed, the CI names)
**Consistency Checks**: `cargo clippy -p candler -p candler-core --all-targets -- -D warnings && cargo nextest run -p candler-core --no-tests=fail -E 'test(/^guard_plugin_environment::/)'` (expected: PASS)
**Commit**: `reports(isolation): report the container guards on the experiment path`
