# Adversarial review of the plug-in removal, v0

**Branch:** `feat/plugin-evaluator-only` at cef02cb5 (precondition checked: `git log --oneline -1` prints it). Diff: `git diff origin/main...feat/plugin-evaluator-only`, 80 files, +1631 / -2616.
**Verdict:** PASS with no blocking finding. Six non-blocking findings (N1-N6), none a boundary or gate break. Every "goes" row has zero hits in code; every "stays" row is present.

## Boundary table (R01 §Boundaries, rerun on cef02cb5)

Method: colgrep (`index_build` on `crates/` and `docs/contract/` of the campaign worktree, searches scoped to it) plus `git grep` for line numbers.

### Goes, beyond the inventory

| Row | Check | Result |
|:--|:--|:--|
| `EvaluationError` hand count 14 -> 13 | `crates/candler-schemas/tests/it/guard_refusal.rs:186` reads `("EvaluationError", 13)` | gone, PASS |
| `CONFIGURATION_PATHS` `[PathRow; 49]` -> 48 | `crates/candler-core/src/resolve/paths.rs:154` is `[PathRow; 47]`: the plug-in row and the `isolation.build` `Kind::Below` row are both deleted (ruling 2, not a defect); import and `ISOLATION_BUILD` const gone | PASS (ruled) |
| `ISOLATION_BUILD_PLUGIN` const and const assert | `git grep ISOLATION_BUILD_PLUGIN -- crates`: no hit; `crates/candler-schemas/src/execution/paths.rs` diff removes both | PASS |
| Field-path oracle row | `crates/candler-core/tests/oracle/vectors/field_paths.toml` row removed; `isolation.egress` source text reworded (l.107-110) | PASS |
| Field-class vector | `crates/candler-schemas/tests/vectors/field_classes.toml` `agent_environments` row removed | PASS |
| Catalogue wiring | `resolve/refusal.rs` (use, table, `resolve_error_path`, `wrapper_table!`, `catalog()` array 9 -> 8, `resolve_answer`) and `preflight.rs` (variant, `step_refusal` branch) all removed; clippy `-D warnings` over the workspace is clean, so no arm is left | PASS |

### Goes, inventory rows

| Row | Result |
|:--|:--|
| Manifest declaration (`AgentEnvironment`, `AgentInput`, `RawAgentInput`, `with_agent_environments`, field of `RawPluginManifest`, `EnvironmentPathUnsupported` and its `evaluation_path` arm and `refusal_table!` row) | no hit in `crates/` outside the allowed guards (sweep 1 below). `evaluation_path` stays at `crates/candler-schemas/src/refusal_impls.rs:224` |
| Setting path `isolation.build.plugin` | only in `guard_cli_refusal.rs:947-963` (ruling 2) |
| Derived layer (`plugin_environment.rs`, `Fragment`, `PluginEnvironmentStep`, `PluginEnvironmentRefusal`, `plugin_egress`, `unite_egress`, `steps/mod.rs`, `preflight.rs`, `refusal.rs`) | file deleted (433 lines); no hit |
| Image (`fragment_of`, `from_plugin`, `pair_split`, `lock_split`, pair branch of `extension_of`, plug-in-first appending) | gone from `crates/candler-core/src/resolve/steps/image.rs`; `extension_of` at l.223 has the single `(Some, Some)` arm; `prune_of`/`requirement_entries(ctx)` dedupe through `deduped` |
| Pin | `reference_pin.rs:107` `entries` calls `requirement_entries(ctx)` |
| Ground truth (`from_plugin`, `input_exposures`, `who`, `own_kinds`) | gone; `GroundTruth::from_inputs(inputs)` at `ground_truth.rs:~104-121`, `agent: files_of(&|input| !input.evaluator)` (l.120) |
| Inputs (`resolve_input_groups`) | folded into `resolve_inputs` (`crates/candler-core/src/experiment/inputs.rs:96`) |
| CLI (`selected_fragment`, `declare_inputs`, `own_kinds`) | gone; `commands/run.rs:171` calls `resolve_inputs(&store, file.inputs(), experiment_dir)` |
| Egress | `runner/plan.rs:832` is `egress::settle(at(ISOLATION_EGRESS), at(ISOLATION_NETWORK))` |
| Codes | `docs/contract/codes.toml:423-427` and `:1927-1931` hold `lifted` keys and nothing else changed (diff is +2 lines) |
| Generated | `crates/candler-schemas/schema/plugin-manifest.schema.json`, `docs/contract/{plugin-manifest,configuration-paths,index}.md` regenerated; drift and contract-page checks pass (below) |
| Tests | `guard_plugin_environment.rs`, `support/plugin_env.rs`, `agent-env/plugin.toml`, `i8-env/` all deleted; rows removed in `guard_wire_shapes`, `guard_refusal_codes::wrapped_cases`, `guard_settings_out_of_cell`, `field_classes.toml`, `field_paths.toml`, `guard_ground_truth_refusal`, `guard_ref_context`; `guard_opencode_driver.rs:61` comment reworded (see N5) |
| Container guards | rewritten, not deleted: `mcp_tools_e2e.rs::experiment_environment_serves_live_mcp_tools`, `i8_e2e.rs::i8_canary_never_reaches_the_agent`; CI list `.github/workflows/container-e2e.yml:84` names the new test and no longer the old one |
| Design | `__design__/architecture.md`: setting row (l.~645), egress (l.~651), manifest table (l.~993), §Plug-in agent environments, §Residuals and the two Future-features rows rewritten or deleted; no `fragment` / `plug-in environment` (agent sense) left. Remaining "plug-in environment" hits in the design (l.219, l.1159, l.1599) are the evaluator's own environment, which stays |

### Stays

| Kept | Where on the tip | Result |
|:--|:--|:--|
| `Layered::derive` | `crates/candler-core/src/resolve/layers.rs:332` | present |
| `ValueSource::Derived`, `derived`, `derived_from` | `crates/candler-schemas/src/values.rs:53, 79, 87` | present |
| `StepReport::derive_from` | `crates/candler-core/src/resolve/preflight.rs:82` | present |
| `ResolveError::DerivedTwice` and `[internal]` row | `preflight.rs:209, 357`, `refusal.rs:231`, `docs/contract/codes.toml:1400` | present |
| `render_source` | `crates/candler/src/commands/resolve.rs:82` | present |
| `impl Eq for JsonValue` | `values.rs:140` | present |
| Evaluator's `PluginEnvironment`, `strict_environment`, `EnvironmentKey`, `RegistryError`, `registry/` | `evaluation.rs:318, 370`; `candler-core/src/evaluation/registry/environment.rs:44` | present |
| `resolve_inputs` and its `..`/absolute refusal | `experiment/inputs.rs:96, 220-223` | present |
| `ref:` entry checks in `reference_pin` | `reference_pin.rs:32-42, 107`; guard `guard_reference_pin.rs:237` (`a_url_source_and_an_absent_reference_are_refused`) | present |
| `GroundTruth` check of the experiment's inputs and build context | `ground_truth.rs:119-120, 239` | present |
| Driver guards for `mcp.servers.*` | `guard_claude_code_driver.rs:277-377` (dotted `mcp.servers.<key>.<field>` leaves); `guard_opencode_driver.rs:61-66, 529` (flattens `mcp` to `mcp.servers.<key>` leaves); `candler-harness/tests/it/guard_mcp_names.rs:56` | present |
| `plugins.dirs` (evaluator directories) | `paths.rs:460`, `layers.rs:258-275`, `config.rs:201` | present; surfaced by `candler resolve` (`guard_cli_observe.rs:451`), so not an orphan |

## Sweeps (README Success Gates)

### No-trace sweep, on the tip

```
git grep -n -w -E 'agent_environments|isolation\.build\.plugin|plugin_environment|ISOLATION_BUILD_PLUGIN|AgentEnvironment|AgentInput|RawAgentInput|with_agent_environments|EnvironmentPathUnsupported|PluginEnvironmentStep|PluginEnvironmentRefusal|unite_egress|plugin_egress|resolve_input_groups|selected_fragment|fragment_of|from_plugin|pair_split|lock_split|own_kinds|input_exposures|i8-env|agent-env|plugin_env' -- crates docs/contract python ':!docs/contract/codes.toml' ':!docs/contract/index.md' ':!**/CHANGELOG.md'
```

Output (7 hits, all allowed):

```
crates/candler-schemas/tests/it/guard_wire_shapes.rs:104:const AGENT_ENVIRONMENT: &str = "\n[agent_environments.web]\nvalues = {}\ninputs = []\n";
crates/candler-schemas/tests/it/guard_wire_shapes.rs:111:/// Guards: R01 §Rulings 1 — ... a `/1` manifest that still holds `[agent_environments]` ...
crates/candler-schemas/tests/it/guard_wire_shapes.rs:142:/// Guards: R01 §Inventory — ... `[agent_environments]` is an unknown field of a `/2` manifest ...
crates/candler-schemas/tests/it/guard_wire_shapes.rs:149:    .expect_err("agent_environments is removed");
crates/candler-schemas/tests/it/guard_wire_shapes.rs:151:    assert_eq!(error.path().as_deref(), Some("/agent_environments"));
crates/candler/tests/it/guard_cli_refusal.rs:947: /// Guards: an experiment that sets `snapshots` or `isolation.build.plugin` ...
crates/candler/tests/it/guard_cli_refusal.rs:954 / :961-963 (Bite text and the `isolation.build.plugin` rows)
docs/contract/plugin-manifest.md:46: | `plugin.environment_path_unsupported` | Lifted, no refusal emits it: ... `[agent_environments]` is an unknown field. | - | plugin |
```

Accounted for by rulings 2 and 4 (guards that name the retired key on purpose) and by ruling 5 (generated lifted row). The README's sweep command does not exclude `docs/contract/plugin-manifest.md` or the two guard files, so it does not print nothing as its gate says: see N6.

### `plugin-manifest/1` sweep

```
git grep -n 'plugin-manifest/1' -- crates docs examples/colgrep-md-sections/kit ':!docs/contract/codes.toml' ':!**/CHANGELOG.md'
```

Output: empty. A whole-tree grep (excluding `__reports__`, `__roadmap__`, CHANGELOGs) finds only `examples/colgrep-md-sections/leaves/probe_candler_v0.md:303` (allowed). `guard_wire_shapes.rs:99-101` builds the `/1` text from `PREVIOUS_VERSION`, so the literal never appears.

### `docs/contract/index.md` lifted rows

`docs/contract/index.md:171` holds `isolation.plugin_environment_missing` as "Lifted, no refusal emits it: ...". `plugin.environment_path_unsupported` is not in `index.md` (the generator puts it on its page, `plugin-manifest.md:46`); see N6. `docs/contract/codes.toml` has exactly two added lines, both `lifted` keys (`git diff origin/main...HEAD --stat -- docs/contract/codes.toml`: `2 ++`).

## Attack on the diff

### Findings (all non-blocking)

**N1. Source cites the removal plan.** `crates/candler-schemas/tests/it/guard_wire_shapes.rs:111` (`R01 §Rulings 1`) and `:142` (`R01 §Inventory`), and `crates/candler-core/tests/it/guard_image.rs:482` (`R01 §Rulings 4`). In this code base `R01` names `__design__/architecture.md` (e.g. `guard_image.rs:268` `R01 §Agent environment and secrets`); these three section names exist only in the campaign's plan report. Breaks the README convention "no comment ... mentions ... a plan". Fix: cite what the guard proves (the manifest version rule; the duplicate-source-name rule) without the report section. Non-blocking: no code effect.

**N2. Test text narrates the removed design.** `guard_wire_shapes.rs:100` ("The version of the manifest that declared agent environments"), `:103` ("The table the previous manifest version declared and this one no longer knows"), `guard_cli_refusal.rs:947-950` ("a plug-in is no execution-side environment: the agent's box comes from the experiment file"). The guards need the retired names (ruling 4) but their prose can say what holds now ("`/1` is refused", "a key no row names is refused") and drop the history. Non-blocking.

**N3. `feat(schemas)!` commit 8681390b touches `docs/contract/{codes.toml,index.md,plugin-manifest.md}`.** README gate says it "touches `crates/candler-schemas/` only"; CONTRIBUTING §Versioning says "no other crate". The three files are not a crate, so release-plz is unaffected, but the gate text is broken literally. Either amend the gate wording or accept as ruled; the contract-page checks could not pass in a schemas-only commit. Non-blocking.

**N4. Unrelated reformat inside a reports commit.** `crates/candler-core/tests/it/guard_refusal_codes.rs` (`ConfigCheckError::Driver(DriverError::HarnessRejectedInput {...})`, about l.1078-1087) is re-indented by commit f0c51605 (`reports(isolation): report the derived layer's removal`). Pure fmt churn that belongs in no leaf and rides in a commit type that should hold no Rust. `cargo fmt --check` passes on the tip. Non-blocking.

**N5. Stale claim in a comment.** `crates/candler-harness-opencode/tests/it/guard_opencode_driver.rs:61` now says the production resolution of `mcp` is "exercised by `experiment_environment_serves_live_mcp_tools`", which runs the Claude Code driver in `candler-core`; the OpenCode driver's guard has no production-resolution exercise. Say what the leaves do (`mcp.servers.<key>.<field>`) without the cross-reference. Non-blocking.

**N6. README gate wording.** (a) The no-trace gate says "prints nothing", but its command also matches the three allowed places above (`guard_wire_shapes.rs`, `guard_cli_refusal.rs`, `plugin-manifest.md:46`); README Gotchas does not list the first two files. (b) The gate "`docs/contract/index.md` lists `plugin.environment_path_unsupported` ... as lifted" cannot hold: that code is on `plugin-manifest.md` (the manifest_contract review already found this). Update the README text before the pull request description quotes it. Non-blocking.

Also noted, not findings: `ManifestHead` (`crates/candler-schemas/src/evaluation.rs:~487`) reads the TOML twice and exists only for error precedence; ruled (4), the cost is one extra parse of a small file. The two `lifted` sentences differ in case (`codes.toml:427` starts "A plug-in", `:1931` starts "an experiment's"); the precedent (`jobs.treatment_unset`, l.970) starts with a capital, so `:1931` is the odd one. Cosmetic.

### Clean dimensions, with what was checked

- **Accretion.** No second input walk, egress settle or path table: `egress::settle` is the only settle (`plan.rs:832`), `resolve_inputs` the only input reader, `CONFIGURATION_PATHS` the only path table. `deduped` (`image.rs:~152`) replaces `appended` instead of sitting beside it; `prune_of` and `requirement_entries` each fold the former `written_*`/`requirements` helper (no forwarding wrapper left). No new test support module: the live guard reads its fixture directly, and `i8_e2e.rs` reuses `seam::servers_tree` and `world.store()` (both pre-existing; `support/seam.rs` is untouched).
- **Naive shapes.** No `Option` always `None`: `GroundTruth::from_inputs` has no `own_kinds`; `check_targets` takes `&[ExperimentInput]`; `lock_bytes(&ctx, &images, &pins)` has no `fragment`. No loop over one group in `resolve_inputs`. `guard_ground_truth_refusal.rs::resolve(tree, truth, own_layer)` passes `own_layer` true and false across rows, so it is not constant.
- **Leftovers.** No `#[expect(dead_code)]`, commented-out code or debug output in the diff; `git ls-files --others` is empty; no stray fixture (the `mcp-tools` fixture is read by `mcp_tools_e2e.rs`, the deleted `agent-env` and `i8-env` are gone); `cargo clippy --workspace --all-targets -- -D warnings` passes; `cargo fmt --check` passes.
- **History in source.** Non-test source (`crates/*/src`, `docs/contract`, schema JSON) has no removed-design narration; findings are limited to test text (N1, N2, N5). Design edits describe what is.
- **Contract.** `codes.toml` diff is the two `lifted` lines only; schema drift and contract pages pass without a bless variable (below); `plugin-manifest.schema.json`, `schema/README.md` and the three contract pages equal their generators' output; the `feat(schemas)!` commit's `crates/` files are all in `candler-schemas` (the `docs/contract` files are N3); `git diff --name-only` shows no done roadmap outside the campaign touched.
- **Proof.** Container guards' Bites are quoted red in `__reports__/plugin-evaluator-only/leaves/container_guards_v0.md:56-70` and confirmed in `reviews/container_guards_v0.md:12`; the code of both guards matches the Bites (audience filter and `compose_container` in I8; extension left out is caught by the new fresh-image assertion; the `mcp` vs `mcp.servers` driver read; the `audience = "agent"` assertion). The I8 control now asserts exactly one seeker hit, ending `/nested/deep/b.txt`. DIGEST and GOLDEN: no file named `cell_digest`, `golden` or a digest vector changed (`field_paths.toml` is a hand-written path table, not a digest vector); `guard_golden_design` passes.
- **Duplicate source names (ruling 1).** `image.rs:308` checks every experiment; `guard_image.rs:482-517` shows the two-file-name refusal before any docker call and the identical-twice acceptance.
- **Manifest head (ruling 4).** `guard_wire_shapes.rs:111-140` covers `/1`, `/1` plus the removed table, and `/3` plus the removed table, each refused at `/schema`; `:142-152` covers `/2` plus the removed table as `plugin.unknown_field` at `/agent_environments`.

## What was run

All from the campaign worktree's own `target/`, no bless variable, no `CARGO_TARGET_DIR`, no Docker.

| Command | Result |
|:--|:--|
| `cargo nextest run -p candler-schemas --no-tests=fail -E 'test(/drift/)'` | 6 passed |
| `cargo nextest run -p candler --no-tests=fail -E 'test(/^contract_pages::/)'` | 7 passed |
| `cargo nextest run -p candler-schemas -E 'test(/guard_wire_shapes\|guard_refusal::/)'` | 15 passed |
| `cargo nextest run -p candler-core -E 'test(/guard_image::\|guard_ground_truth_refusal\|guard_refusal_codes\|guard_reference_pin\|guard_settings_out_of_cell\|guard_ref_context\|guard_declared_inputs/)'` | 42 passed |
| `cargo nextest run -p candler -E 'test(/r3_an_experiment\|guard_golden_design\|guard_refusal_codes/)'` | 5 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

Not run: the full suite, Docker guards, rustdoc, `dirtree-rdm validate`. `git status --short` after the run shows only this report, untracked. No scratch directory was created.

## Coordinator adjudication (2026-12-07)
| Finding | Ruling | Action |
|:--|:--|:--|
| N1: plan citations in test docs | should-fix: a source file states what holds and cites no plan | back to the depth-2 implementer (`guard_image.rs`) and the depth-3 implementer (`guard_wire_shapes.rs`), on fix branches |
| N2: test prose narrating the removed design | should-fix, same rule | same implementers (`guard_cli_refusal.rs`, `guard_wire_shapes.rs`) |
| N3: the `feat(schemas)!` gate wording ("`crates/candler-schemas/` only") versus a commit that also touches `docs/` | accepted: the leaf's Step 2 itself places the lift and the regenerated pages in that commit, and CONTRIBUTING's check reads "no other crate"; the release tooling is unaffected | none; recorded here |
| N4: an unrelated rustfmt re-indent of `guard_refusal_codes.rs` inside the `reports` commit f0c51605 | accepted: harmless, and history is never rewritten | none; recorded here |
| N5: the `guard_opencode_driver.rs:61` comment's claim about the container guard | should-fix: a comment claims only what a test backs | back to the depth-2 implementer |
| N6: the no-trace sweep prints 7 allowed hits; the `index.md` gate is unreachable | accepted: the hits are the two guards that must name the removed field or path, and the generated lifted row; the lifted code lives in `plugin-manifest.md`, as the generator places it (also in `reviews/manifest_contract_v0.md`) | none; the final gates run the sweep with those exclusions |
