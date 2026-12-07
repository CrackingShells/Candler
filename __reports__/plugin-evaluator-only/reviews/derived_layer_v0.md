# derived_layer: review v0

**Verdict:** PASS, one pass by `spec-verifier` (Sonnet) on `refactor/plugin-evaluator-only-layer` at f0c51605, with two nits. One nit (the `isolation.egress` row of the hand-written `field_paths.toml` oracle still naming a plug-in environment) went back to the implementer and landed as 9e74553e. The other is a placement the coordinator had ruled, so it stands.

## Coordinator rulings
- **Step 1 go:** the shapes as listed. `walk_files` loses its `screen` parameter, and `check_targets` takes `&[ExperimentInput]`. `declare_inputs` is deleted. The dedup of the requirements and prune lists is kept as `deduped` and runs before the duplicate source-name check, so an identical entry listed twice is still accepted. `lock_split` and `pair_split` refused through the generic `failed(...)`, so their removal changes no code.
- **Spec defect, Step 3:** the leaf claimed that `isolation.build.plugin` would fall to the generic unknown-path refusal once its row was gone. It would not: the `isolation.build` row (`Kind::Below`, setting) made every key below it a known setting, so the base accepted and ignored any unread key there. The ruling is that a key below `isolation.build` is known only when a row names it. The implementer deleted that row, so `CONFIGURATION_PATHS` is `[PathRow; 47]`, not the leaf's 48. It was the only setting-class `Below` row, so no other root is newly refused, and the five build keys keep their own `Leaf`/`Setting` rows. No refusal code or variant was added.
- **Guard placement:** the refusal guard is `guard_cli_refusal::r3_an_experiment_cannot_set_a_path_no_class_knows` (`--set` and `[fixed]`, `experiment.unknown_path`). The leaf's `guard_settings_out_of_cell` row was deleted instead of rewritten, because that core guard cannot show a CLI refusal.

## Newly refused inputs
1. Two requirement entries whose sources share a file name, for every experiment (ruling 4 of the plan). The guard is `guard_image::two_requirement_sources_of_one_file_name_are_refused`, red at 03b67b0b and green at 319d88ce.
2. Any key below `isolation.build` that no configuration-path row names, `isolation.build.plugin` among them (coordinator ruling of 2026-12-07). It was red before the fix (`--set` exited 0) and is green after it.

## What the verifier attacked
| Target | Result |
|:--|:--|
| Readers of the deleted `isolation.build` row | `names_a_setting`, `is_setting`, `reaches` and `covers` read the table only; the five build keys stay settings, outside the cell digest; `reaches("isolation.build")` holds as an ancestor |
| `[isolation.build]` table in an experiment file | accepted by reasoning (an ancestor of named leaves); no test uses that header |
| Plug-in read, or an `Option`/parameter that is always empty | none; the gate `git grep` is empty |
| Ground truth | the experiment's inputs and build context are still walked; the I8 wording is intact |
| Egress | one `egress::settle` on the cell's own value |
| `reference_pin` | the same entries as before (`appended(vec![], …)` became `deduped`) |
| `codes.toml` | one added `lifted` line |
| Contract pages | `contract_pages::` 7/7 without bless |
| "Stays" rows | untouched |
| `mcp.servers.*` driver guards | 4/4 pass |
| DIGEST and GOLDEN | no stored file in the diff; their guards pass |
| Breaking footer | 520c9e0b names the removed public items and the unknown-key refusal |

## Integration
The branch was based on the campaign tip, so no rebase was needed. The merge is 31ce4aaf, 35 files, all within the leaf's ownership. The live guard `experiment_environment_serves_live_mcp_tools` passed under Docker from `tests/fixtures/mcp-tools`, as the implementer ran it.
