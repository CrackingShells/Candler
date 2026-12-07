# A plug-in is only an evaluator

## Context
M5a (R06 D4) let a plug-in manifest declare `[agent_environments.<env>]`: cell values and agent inputs that an experiment selects with the setting `isolation.build.plugin = "<plugin>/<env>"`. The preflight step `plugin_environment@1` loads it as a derived layer below the experiment file. Around that layer the core keeps machinery for this one case: list appending for `isolation.build.{requirements,prune}`, refusals for a pair taken from one layer, a second input group, an egress union, a ground-truth walk over the plug-in's inputs and a `who` label. It puts what the agent works on into the evaluator's manifest, against the box border. HTN P4 on v0.20.0 measured the cost ([R01](../../__reports__/plugin-evaluator-only/00-architecture_removal_plan_v0.md) §Evidence): the plug-in's Dockerfile and context are dropped without a word when the experiment names its own, and the one spec that ran used the plug-in for values and inputs an experiment can already declare (`[[inputs]]`, `mcp.servers.*`, `isolation.build.*`, `isolation.egress`).
Eliott decided (2026-12-04, plan "plug-in is only an evaluator"):
- A plug-in manifest declares an evaluator and nothing about the agent's box. The experiment file is the only source of the agent's environment.
- The manifest moves to `plugin-manifest/2`; a `/1` manifest is refused for its version before any field is read, and every remaining `/1` writer in the repository changes.
- The removal lands first. HTN migrates its box into its experiments before it bumps its Candler pin past the removal release; coordination with HTN goes through Eliott only.
- One standalone campaign. The done roadmaps that name the old design (M5a, M5b, the R06 isolation surface) stay as they were written when they closed; this campaign is the record of what replaces it.
- `lock_bytes`'s duplicate source-name check runs for every experiment, not only when a plug-in contributes a source.
- No named refusal for the retired setting: `isolation.build.plugin` falls to the generic unknown-path refusals, and the two freed codes are `lifted` in `codes.toml`, never deleted.
**Expand, then contract.** Depth 1 moves the two container guards (`i8_canary_never_reaches_the_agent`, and the live-MCP guard) onto the experiment-side path while the old path still exists, so the proof never lapses. Depth 2 removes the execution-side layer, depth 3 the manifest types and the setting, depth 4 is one read-only review of the whole branch.
**Boundaries.** R01 §Boundaries holds the inventory, the "goes" rows and the "stays" rows, each checked with colgrep at b0942a30. Each leaf copies its own rows. Removing a "stays" row is over-removal; a "goes" name left with a hit is under-removal. Both are defects of the same weight.
**Order and ownership.** Depth gives the order. Siblings share no file; the coordinator checks that claim again before dispatching each depth, and a conflict moves a leaf one level deeper.
| Depth | Leaf | Files it owns |
|:--|:--|:--|
| 1 | `design_amendment` | `__design__/architecture.md` |
| 1 | `container_guards` | `crates/candler/tests/it/guard_cli_e2e/i8_e2e.rs`, `crates/candler-core/tests/it/guard_container_e2e/plugin_env_e2e.rs` (renamed `mcp_tools_e2e.rs`) and its `#[path]`/`mod` lines in `guard_container_e2e.rs`, the fixture `crates/candler/tests/fixtures/plugins/i8-env/` (deleted), one new `experiment.toml` inside `crates/candler-core/tests/fixtures/plugins/agent-env/` |
| 2 | `layer/derived_layer` | `crates/candler-core/src/**`, `crates/candler/src/commands/{run,preflight}.rs`, the core and CLI tests and fixtures that spell the derived layer (the `agent-env` fixture moved to `crates/candler-core/tests/fixtures/mcp-tools/`), `crates/candler-core/tests/oracle/vectors/field_paths.toml`, the lift of `isolation.plugin_environment_missing`, the regenerated `docs/contract/{configuration-paths,index}.md` |
| 3 | `layer/manifest/manifest_contract` | `crates/candler-schemas/**`, every file that still holds `plugin-manifest/1` after depth 2 (`examples/colgrep-md-sections/kit/plugins/*/` manifests among them), the lift of `plugin.environment_path_unsupported`, the regenerated `docs/contract/{plugin-manifest,index}.md` and any other page the schema change moves |
| 4 | `layer/manifest/review/adversarial_review` | nothing; read-only |
The coordinator owns the shared hunks: `docs/contract/codes.toml` outside the two lifts (no row is added, moved or deleted), the `mod` lines of `tests/it/main.rs` and `tests/it/support/mod.rs` whenever two leaves of one depth would touch them (`derived_layer`, alone at its depth, deletes its own two), and the expected list in `.github/workflows/container-e2e.yml`, which it edits in the merge of `container_guards`. The `agent-env` fixture is read by both depths: `container_guards` adds the experiment file beside the plug-in manifest so nothing is copied and nothing breaks at depth 1, and `derived_layer` deletes the manifest and moves what is left.
**Branches and builds.** The campaign branch is `feat/plugin-evaluator-only`, cut from `origin/main` (b0942a30 or later), in the worktree `/Users/hacker/Documents/tmp/claude-worktrees/Candler/plugin-evaluator-only`. Each leaf has its own branch, named in its leaf file, in its own worktree made by `python3 scripts/worktree.py add <path> <branch> --base feat/plugin-evaluator-only` and removed at its merge with `git worktree remove <path>`, then `git branch -d <branch>` from the campaign worktree. Every build uses that worktree's own `target/` directory: `scripts/worktree.py` refuses a shared `CARGO_TARGET_DIR`, because workspace members of different worktrees write the same artifact names; the target goes with the worktree. `RUSTC_WRAPPER=sccache` is fine; never export `TMPDIR` around it. At most three builds run at once, and `df -h /System/Volumes/Data` is checked before each depth. Local `cargo` and `uv`; no conda or mamba environment. Docker: remove what you built by exact id, never prune or stop the daemon, and put Docker scratch roots under `$HOME`.
**Conventions.** Each leaf that writes a test loads the `designing-tests` skill first. A guard is seen red, on the base or under its named Bite, before it passes, and carries a `Guards: / Oracle: / Bite:` doc comment. Rust follows Grit and the `rust-conventions` skill, and a `rust-conventions-reviewer` pass reads the Rust each leaf wrote. Source files say what is: no comment, doc comment or `$comment` mentions the removed design, a roadmap or a plan. Generated files are regenerated, never hand-edited: schemas with `CANDLER_BLESS_SCHEMAS=1 cargo nextest run -p candler-schemas drift`, contract pages with `CANDLER_BLESS_CONTRACT=1 cargo nextest run -p candler -E 'test(/^contract_pages::/)'`, each then rerun without the variable. A leaf runs only its owning tests (`cargo nextest run -p <crate> --no-tests=fail -E '<filter>'`), `cargo check --workspace --all-targets` after a public-type change, and `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` before its merge; the full suite runs once, in CI on the pull request. Leaf reports go to `__reports__/plugin-evaluator-only/leaves/<leaf>_v0.md`, verifier reports to `__reports__/plugin-evaluator-only/reviews/<leaf>_v0.md`.
**Execution model.** The main thread is the coordinator. It dispatches one implementer per leaf in BFS order, adjudicates, owns the branches and integrates; it writes no feature code. Every subagent runs Claude Sonnet 5, with `model: "sonnet"` passed on each Agent call. A brief names the leaf file, the leaf's worktree, its own scratch subdirectory (cleaned by that agent on finish; never the shared scratchpad), colgrep-only code reading (`index_build` on the worktree path first, then `paths` scoped to it, because the default index points at the stale main checkout), the leaf's Consistency Checks as its only test runs, and the full scope boundary instead of a call cap. Every brief opens with the "You are not alone" section of the Gotchas, in substance. The coordinator never verifies its own dispatches: a verifier (`spec-verifier`, Sonnet) reviews each leaf in one pass and shows what it attacked: the leaf's own attack targets, over-removal and under-removal against the boundary rows, accretion, leftovers and naive shapes. Its findings go back to the implementer that holds the context (`SendMessage`), never to a new agent. Each verified leaf branch is rebased onto `feat/plugin-evaluator-only` and merged with `git merge --no-ff -F <msgfile>`, subject `merge(<scope>): land <leaf>`; the merge is confirmed by reading `git log`. After each depth, the coordinator reads the depth's merged diff against the ownership table, the boundary rows and the gates, and records the result in the Progress table before dispatching the next depth.
**Version effect.** `candler-schemas` takes one `feat(schemas)!` in `manifest_contract`, in a commit that touches only that crate (CONTRIBUTING.md §Versioning); the compile migration it forces is the next commit in the same leaf. `candler-core` loses public items (`plugin_egress`, `unite_egress`, `resolve_input_groups`, `PluginEnvironmentRefusal`, `ResolveError::PluginEnvironment`, the `steps::plugin_environment` module) and changes `GroundTruth::from_inputs`, so `derived_layer` commits it as `refactor(isolation)!` with a `BREAKING CHANGE` footer whose body states the migration path. Every other commit of the campaign uses scope `isolation` (CONTRIBUTING.md §Scopes; `core` is not a scope). With a breaking change, the pull request takes the Reviewed-PR lane: Eliott's go, in the session that names the PR, is the approval. The PR is titled `merge(isolation): make a plug-in only an evaluator` and its body follows CONTRIBUTING.md §Branches and integration.

## Reference Documents
- [R01 Removal plan](../../__reports__/plugin-evaluator-only/00-architecture_removal_plan_v0.md) — the inventory, the boundaries (goes and stays), the HTN P4 evidence, Eliott's rulings, the version effect
- [R02 HTN P4 findings](/Users/hacker/Documents/tmp/claude-worktrees/mcp-python-ingestion/htn-eval-clean/__reports__/htn_eval_clean/04-findings_layered_box_v0.md) — the layered box measured on v0.20.0; specs A, B and C; read-only
- [R03 Architecture](../../__design__/architecture.md) — the box border (l.137), the class table row (l.645), egress (l.655), §Plug-ins (l.986–1040), §Residuals (l.1519)
- [R04 Codes registry](../../docs/contract/codes.toml) — the lifted rule and its precedent `jobs.treatment_unset`
- [R05 Leaf template](../leaf_template.md) — the leaf conventions this campaign follows
- [R06 Isolation surface](../candler-v1/contracts/parity/alignment/surfaces/isolation/README.md) — the done gates that name the old design; read-only, never edited

## Goal
A plug-in manifest (`plugin-manifest/2`) declares an evaluator only, the experiment file is the one source of the agent's environment, and the I8 and live-MCP container guards pass on that path.

## Pre-conditions
- [x] `[nl]` Eliott approved the plan "plug-in is only an evaluator" (2026-12-04), with rulings 1–4 (R01 §Rulings)
- [ ] `[cmd]` `git -C /Users/hacker/Documents/tmp/claude-worktrees/Candler/plugin-evaluator-only merge-base --is-ancestor b0942a30 feat/plugin-evaluator-only` succeeds
- [ ] `[cmd]` Before dispatching a leaf, the coordinator runs, in its worktree, `cargo metadata --format-version 1 --no-deps | jq -r '.workspace_root, .target_directory'`, and it prints that worktree and `<that worktree>/target`
- [ ] `[cmd]` `df -h /System/Volumes/Data` shows at least 30 GiB free before each depth
- [ ] `[cmd]` `docker info` answers before `container_guards` is dispatched

## Success Gates
- ⬜ Every leaf is `done`, and each leaf report carries its Step 1 boundary table and the same searches rerun on its finished branch
- ⬜ `i8_canary_never_reaches_the_agent` and `experiment_environment_serves_live_mcp_tools` pass locally under Docker and in CI's `container-e2e` on the pull request, each seen red under its Bite; the CI expected list names the new test and no longer names `plugin_environment_serves_live_mcp_tools`
- ⬜ The no-trace sweep prints nothing on the tip: `git grep -n -w -E 'agent_environments|isolation\.build\.plugin|plugin_environment|ISOLATION_BUILD_PLUGIN|AgentEnvironment|AgentInput|RawAgentInput|with_agent_environments|EnvironmentPathUnsupported|PluginEnvironmentStep|PluginEnvironmentRefusal|unite_egress|plugin_egress|resolve_input_groups|selected_fragment|fragment_of|from_plugin|pair_split|lock_split|own_kinds|input_exposures|i8-env|agent-env|plugin_env' -- crates docs/contract python ':!docs/contract/codes.toml' ':!docs/contract/index.md' ':!**/CHANGELOG.md'`, and in `docs/contract/index.md` the two freed codes appear on their lifted rows only
- ⬜ `git grep -n 'plugin-manifest/1' -- crates docs examples/colgrep-md-sections/kit ':!docs/contract/codes.toml' ':!**/CHANGELOG.md'` prints nothing, a `/1` manifest is refused for its version, and a `/2` manifest with `[agent_environments]` is refused as `plugin.unknown_field`
- ⬜ `docs/contract/index.md` lists `plugin.environment_path_unsupported` and `isolation.plugin_environment_missing` as lifted, each with the sentence that says what holds now, and `guard_refusal_codes` passes
- ⬜ Every "stays" row of R01 §Boundaries is still there on the tip, checked by the review leaf with colgrep
- ⬜ A copy of HTN P4 spec C, declared experiment-side with a `/2` manifest, passes `candler resolve` and a scripted-agent `candler run` built from the tip
- ⬜ DIGEST and GOLDEN are unchanged on the tip: `guard_golden_design` and the digest oracle vectors pass without regeneration
- ⬜ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass on the tip; `cargo nextest run --workspace` passes once, in CI on the pull request
- ⬜ Exactly one release-triggering schemas commit, `feat(schemas)!`, touches `crates/candler-schemas/` only
- ⬜ `dirtree-rdm validate` is clean on this campaign, and no done roadmap outside it is touched on the branch
- ⬜ The pull request is opened only after Eliott's go

## Gotchas
**You are not alone.** Every implementer's and verifier's brief opens with this, in substance. Each output is the starting point of the colleagues downstream: the next depth's implementer, the reviewer, HTN's migration and every later reader of this code. What you leave, they carry.
- **Search before you write.** colgrep your worktree for an existing helper, test support module or fixture that already does the job, and reuse it (`support/seam.rs` already writes agent and evaluator input trees and holds the canary; `egress::settle` already settles a cell's allowlist; `resolve_inputs` already reads every experiment input). A parallel helper is a defect even when it works.
- **Think the integration through before you code.** This is a removal: the right result is usually less code. The surviving function takes the single-layer path directly. No `Option` kept for a layer that no longer exists, no loop over one group, no parameter always passed empty, no wrapper that only forwards.
- **Leave no trace of failed attempts.** Before you report, reread your whole `git diff <base>...HEAD` and delete dead code, unused imports, commented-out tries, `#[expect(dead_code)]`, debug output, fixtures and tests nothing reads, and stray files. Scratch work stays in your own scratch subdirectory, deleted when you finish.
- **Favour the sustainable, scalable, efficient shape over the first that compiles.** If the clean shape needs a change outside your leaf's files, report it; do not work around it.
- **Recheck your boundaries before any edit (Step 1 of every leaf).** For each identifier, path and code your leaf removes, and for each "stays" row your files touch, run colgrep with `paths` scoped to your worktree, and record the hits in a table at the top of your scratch notes: hit, file:line, goes or stays, the leaf row it matches. A hit no row covers is a spec defect: under-removal if it serves only the plug-in environment, an over-removal risk if the leaf would delete something generic. Report it to the coordinator before writing code. Your leaf report carries that table and the same searches rerun on your finished branch.
- **Report and stop on a spec defect or a behaviour change.** A wrong claim in the leaf, a consumer the inventory missed, a newly refused input other than the ruled `lock_bytes` check, a moved stored digest, a changed recorded shape, or a `codes.toml` change other than a lift: report it, and do not build on it.
- **Verifiers judge the diff against these points as much as against the gates.**
Other traps:
- `plugin_env_e2e.rs` and `i8_e2e.rs` are `#[ignore]`d and need Docker: run them with `--run-ignored only`, and a gate that names them requires the output to list them as passed, not skipped.
- An experiment input's `path` may not be absolute or hold `..` (`experiment/inputs.rs::walk`); the plug-in environment escaped this by resolving against the plug-in's directory. The rewritten guards keep their agent files below the experiment file's directory, as HTN will have to.
- The evaluator's own environment (`PluginEnvironment`, `strict_environment`, `EnvironmentKey`, `[environment]` of a manifest) is a different thing with a similar name. It stays whole.
- `ValueSource::Derived`, `Layered::derive` and `ResolveError::DerivedTwice` are generic and stay, though the plug-in step is a heavy user of them.
- A timing guard that fails in a full run under load is rerun alone before it is called a regression, and the leaf report records both runs.

## Status
```mermaid
graph TD
    design_amendment[Design amendment]:::done
    container_guards[Container guards]:::inprogress
    layer[Layer]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `design_amendment.md` | 📄 Leaf Task | ✅ Done |
| `container_guards.md` | 📄 Leaf Task | 🔄 In Progress |
| `layer/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
