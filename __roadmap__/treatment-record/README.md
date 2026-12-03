# Configuration by reference, and the treatment record

## Context
A run manifest records only the paths of an experiment's factors (`RunManifest.factors: Vec<FieldPath>`), so six analysis readers rebuild ownership and levels from those paths with prefix rules. Three of the five factor shapes probed on `main` break ([R01](../../__reports__/analysis-factors/00-findings_probe_factor_shapes_v0.md)): a skill factor under `--experiment`, a table-valued factor such as `model {id, effort}`, and a factor below a held table such as `prompt.values.a`. The experiment file already computes the true answer and throws it away: `ExperimentFile::build` (`crates/candler-schemas/src/execution.rs`) computes one footprint per owner (`footprint`, `leaves_of`), refuses overlaps (`check_overlaps`), and keeps only `Plan { fixed, levels, caps }`; `cells()` then drops the level indices.
The word "treatment" has meant two things since the first design: the skill checkout (`[treatment]`, the typed root `treatment`, `request.treatment`) and the design-of-experiments condition (I7). The skill checkout is special-cased in nine places, from the experiment file to the importer ([R02](../../__reports__/analysis-factors/00-findings_factor_ownership_v0.md)). Eliott decided (2026-12-03, plan "configuration by reference, and the treatment record"):
- "Treatment" takes the design-of-experiments meaning: what a run receives under the design, its level of each declared factor. The manifest field that records it is `treatment`.
- Skills, hooks, MCP servers, agent plug-ins and AGENTS.md are configured alike, by reference, at the configuration paths the harness driver can lay out. Studies with no skill at all are in scope.
- Pins (content digest, commit, tag) carry reproducibility. Remote git sources are a separate feature, filed in `__reports__/remote_reference_sources/` on the branch `reports/remote-reference-sources`. This campaign accepts local sources only and keeps one seam for that feature: the resolver gives every reader a local git directory.
- No code path in Candler or in its evaluation plug-in interface that produces or consumes the old form may be missed.
- One campaign, expand then contract. Test catalogues are transient: they serve the work and are deleted at integration.
The design, in short (`design_amendment` writes it into the architecture document in full):
- **Reference form**: a plain table `{source, path?, tag?, commit?}` at a configuration path that takes a reference (`skills.<name>`, `instructions.global.<harness>`, `instructions.workspace`). A reference is one leaf for `leaves_of` and `footprint`. `ref:<config path>/<subpath>` replaces `treatment:<path>` in `isolation.build.context` and `isolation.build.requirements`, in experiment files and plug-in fragments alike.
- **One resolver, one pin**: `reference_pin@1` replaces `treatment_identity@1`. It gets the local git directory of each reference's source, resolves `tag`/`commit`, extracts `path` once per distinct reference per plan, and puts the pin `{path, digest, commit?, tag?}` in the cell values; `source` goes to `sources[]`, outside the digest.
- **Layout by the driver**: `HarnessDriver::layout` replaces `SkillTree`. A reference at a path with no layout is refused, and `collect()` derives its exclusions from the same layout.
- **Ownership computed once**: `Plan.footprints`, `Cell { values, levels }`, and `ExperimentFile::treatment_of(cell)` as the single producer.
- **The record**: `run-manifest/2` replaces `factors` with `treatment: [{factor, owns, level}]`. I7 is restated over `owns`, and every analysis reader reads the record instead of deriving it from paths.
**Order and ownership.** Depth gives the order. Siblings share no file; the coordinator checks that claim again before dispatching each depth, and a conflict moves a leaf one level deeper.
| Depth | Leaves | Files they own |
|:--|:--|:--|
| 1 | `design_amendment` | `__design__/architecture.md`, `README.md` (one line) |
| 1 | `inventory` | `__reports__/treatment-record/inventory.md` (transient) |
| 1 | `guards` | `crates/candler/tests/it/guard_analyze.rs`, `crates/candler-core/tests/it/guard_comparability.rs` (G6 and its twin; `compare.rs` has no test module) |
| 2 | `schema/reference_schemas` | `crates/candler-schemas/**` |
| 3 | `seams/reference_resolver` | `crates/candler-core/src/resolve/**`, `crates/candler-core/src/tree.rs`, `crates/candler-core/tests/it/guard_{resolve,image,ground_truth_refusal,plugin_environment,treatment_context,treatment_source}.rs` |
| 3 | `seams/driver_layouts` | `crates/candler-harness*/**` |
| 4 | `consumers/planner_cli` | `crates/candler-core/src/{runner,jobs}/**`, `crates/candler/src/commands/{preflight,run,resolve,refusal}.rs`, their guards |
| 4 | `consumers/import_rules` | `crates/candler-core/src/import/**`, `crates/candler/src/commands/ingest.rs`, `guard_import_mini.rs`, `guard_ingest.rs` |
| 5 | `contract/manifest_v2` | `crates/candler-schemas/**`, then the compile migration it forces anywhere |
| 6 | `record/writers` | `crates/candler-core/src/{runner,jobs,import}/**` |
| 6 | `record/readers` | `crates/candler-core/src/{manifest,analysis}/**`, `crates/candler/src/commands/analyze.rs`, `guard_analyze.rs`, `guard_comparability.rs` |
| 7 | `close/integration` | the confirms and the inventory (deleted), a no-drift check of the contract pages, the consumer `htn-eval-clean` |
**Branches and builds.** The campaign branch is `feat/treatment-record`, cut from `origin/main` at `df2fbd27`, in the worktree `/Users/hacker/Documents/tmp/claude-worktrees/Candler/treatment-record`. Each leaf has its own branch, named in its leaf file, in its own worktree made by `python3 scripts/worktree.py add <path> <branch> --base feat/treatment-record` and removed at its merge with `git worktree remove <path>`, then `git branch -d <branch>` from the campaign worktree (`scripts/worktree.py remove` refuses a branch that is not yet in `origin/main`). Every build uses that worktree's own `target/` directory: `scripts/worktree.py` refuses a shared `CARGO_TARGET_DIR`, because workspace members of different worktrees write the same artifact names and a build there links a sibling's code. Measured on the campaign worktree: `cargo metadata --format-version 1 --no-deps | jq -r '.workspace_root, .target_directory'` prints the worktree and `<worktree>/target`. At most three builds run at once, and `df -h /System/Volumes/Data` is checked before each depth. Python runs through local `uv` (`uv run` in `python/candler-evaluator`, the oracle scripts and the consumer); there is no conda or mamba environment for these.
**Conventions.** Each leaf that writes a test loads the `designing-tests` skill first. Guards are seen red, on the base or under their named bite, before they pass, and each carries a `Guards: / Oracle: / Bite:` doc comment. A row written red at depth 1 is committed `#[ignore = "red until treatment-record readers"]`; the leaf that turns it green rewrites it in reference syntax and removes the ignore. Tests whose names start with `confirm_` are build-step checks, deleted before their leaf merges, except C1 and C2, which integration deletes. Leaf reports go to `__reports__/treatment-record/leaves/<leaf>_v0.md`, architecture reports to `__reports__/treatment-record/leaves/<leaf>_architecture_v0.md`, verifier reports to `__reports__/treatment-record/reviews/<leaf>_v0.md`. **Files beside the table** (rulings of the depth 1 gate): a test, fixture or oracle belongs to the leaf whose behaviour change makes it change; in the expand phase an old-form test stays unchanged, and `manifest_v2` rewrites every one that spells the old form (digest oracle vectors, `harness_baseline` and golden-design fixtures included), as well as every `HarnessDriver::skills` test fake. Every leaf that changes a committed schema file, a harness trait, the driver registry or `codes.toml` regenerates the affected `docs/contract/` pages in its own branch (`CANDLER_BLESS_CONTRACT=1 cargo nextest run -p candler -E 'test(/^contract_pages::/)'`, then the same without the variable) and owns `contract_pages.rs` and its generators when its record needs a new page section; on a sibling conflict in generated pages the coordinator re-blesses after the rebase. The generated Python models in `python/candler-evaluator` are regenerated, with the command in its README, by the leaf that changes their source schema; nothing else in that package changes.
**Execution model.** The main thread is the coordinator. It dispatches one implementer per leaf in BFS order, adjudicates, owns the branches and integrates; it writes no feature code, and does a few-line mechanical fix itself only when that costs less than briefing a cold agent. Every subagent runs Claude Sonnet 5, with `model: "sonnet"` passed on each Agent call. A brief names the leaf's worktree, its own scratch subdirectory, colgrep-only code reading (`index_build` on the worktree path first, then `paths` scoped to it, because the default index points at the main checkout), the leaf's Consistency Checks as the only test runs, cleanup on finish, and a full scope boundary instead of a call cap. Every brief says: report a spec defect as a finding; do not build on a false premise. Follow-ups go to the agent that holds the context (`SendMessage`). The coordinator never verifies its own dispatches: a verifier (`spec-verifier`, Sonnet) reviews each leaf the leaf file names, one pass, and must show what it attacked. Each verified leaf branch is rebased onto `feat/treatment-record`, re-verified after any conflict, and merged with `git merge --no-ff -F <msgfile>` (written with the Write tool in the coordinator's scratch subdirectory); the merge is confirmed by reading `git log`. At the end, the campaign branch is rebased onto `origin/main` and opened as one pull request titled `merge(schemas): configure agents by reference, record treatments`, following CONTRIBUTING.md §Branches and integration, with a body written from outside that names no one.
**Version effect.** The experiment file, the run manifest, the plug-in manifest fragment, the import rules and the analysis report all change shape, so `candler-schemas` goes from 0.15 to 0.16 once, in `manifest_v2`'s `feat(schemas)!`. Before that, the depth 2 schema additions are additive `feat(schemas)`. Each schemas commit touches only `crates/candler-schemas/` (CONTRIBUTING.md §Versioning), so the compile migration a break forces is the next commit in the same leaf. The core's public API loses `request.treatment` and `TreatmentRef`, so the core takes one breaking bump at the release that carries this campaign. `docs/contract/codes.toml` is append-only: new codes are appended, and lifted codes keep their rows, marked lifted. The evaluator protocol schemas and the outcome record do not change shape, except that a `FieldPath` segment admits `-` from depth 2 (so `skills.htn-creator` is a path), a loosening; the generated Python models change only by regeneration, when a leaf changes a schema they carry.
**Depth gates.** Depth 1 (2026-12-03): `inventory` and `guards` merged on their reports. The coordinator spot-checked five inventory rows against the code (all right) and reran G2 (red, `analysis.factor_broader_than_variation`). New symbols: none public; the guard helpers (`factors`, `no_treatment`, `ran`, `analysed_as_declared`) are local to `guard_analyze.rs::factor_shapes`, each with at least two callers, and none overlaps `World`. Deviations accepted: G6 lives in `guard_comparability.rs`, reusing `read_arm`/`manifest_doc`; G5's second factor is `model.effort` (an endpoint factor cannot run in `World`), red for `factor_broader_than_variation`; G7 is red at `run` with `manifest.field_unset` (`treatment` not set). The inventory's spec defects became the "Files beside the table" rulings in Conventions, and its gate now uses `git grep -w` for `factors`. `design_amendment` merged after Eliott's go (2026-12-03, "Go"), which opens depth 2.

## Reference Documents
- [R01 Probe of factor shapes](../../__reports__/analysis-factors/00-findings_probe_factor_shapes_v0.md) — five factor shapes through the binary on `main`; three break
- [R02 Factor ownership](../../__reports__/analysis-factors/00-findings_factor_ownership_v0.md) — owner, factor, level, block, verdict and treatment as the file defines them; the six readers that rebuild ownership; why the path-based fix was scrapped
- [R03 Factor record options](../../__reports__/analysis-factors/00-open_question_factor_record_v0.md) — options A to D; C+ chosen, D ruled out (`JobSpecFile` is version-locked; imports and moved stores have no spec)
- [R04 Treatment term](../../__reports__/analysis-factors/00-open_question_treatment_term_v0.md) — the two meanings, settled in favour of the design-of-experiments one
- [R05 Architecture](../../__design__/architecture.md) — §Treatment (near line 262), the class table (610–626), §Run manifest (1157–1210), invariants I6–I8 (1591–1623)
- [R06 Remote reference sources](../../__reports__/remote_reference_sources/00-architecture_v0.md) — on the local branch `reports/remote-reference-sources`, not on this one: the feature that plugs into the resolver seam; out of scope here
- [R07 Contract pages](../../docs/contract/index.md) — `experiment-file.md`, `configuration-paths.md`, `plugin-manifest.md`, `driver-traits.md`, `codes.toml`
- [R08 Leaf template](../leaf_template.md) — the leaf conventions this campaign follows

## Goal
Every piece of agent configuration under study is a reference at its configuration path, pinned by content and laid out by the harness driver; each run manifest records its treatment as `{factor, owns, level}`; and I7 and every analysis verb read that record, so all five probed factor shapes and a study with no skill are written, run and compared correctly.

## Pre-conditions
- [x] `[nl]` Eliott approved the plan "configuration by reference, and the treatment record" (2026-12-03), with decisions D1 to D13 and §Sustainability
- [x] `[nl]` Eliott approved a spend cap of $100 for the campaign (2026-12-03). Leaf estimates add to $44 and caps to $88; eight verifier passes at about $1.5 each and the coordinator's $10–15 bring the estimate to about $70
- [x] `[cmd]` `git -C /Users/hacker/Documents/tmp/claude-worktrees/Candler/treatment-record merge-base --is-ancestor df2fbd27 feat/treatment-record` succeeds
- [ ] `[cmd]` Before dispatching a leaf, the coordinator runs, in its worktree, `cargo metadata --format-version 1 --no-deps | jq -r '.workspace_root, .target_directory'`, and it prints that worktree and `<that worktree>/target`
- [ ] `[cmd]` `df -h /System/Volumes/Data` shows at least 30 GiB free before each depth (three worktree builds of several GB each, plus the consumer)

## Success Gates
- ⬜ Every leaf is `done`, and each leaf report records every guard it owns seen red (on the base or under its named bite) and then green, with the failing message
- ⬜ On the tip, G1 to G7 and G10 pass through the binary (`cargo nextest run -p candler -E 'test(/^guard_analyze::/)'`), each of them red on `df2fbd27` for the reason the `guards` leaf report records; R1 and R2 pass
- ⬜ `guard_golden_design` and `guard_analyze_golden` (run once with `CANDLER_GOLDEN_CORPUS` set, `--run-ignored only`) pass on the tip with the same numbers as on `df2fbd27`; only their labels move to `skills.htn-creator`
- ⬜ The retired-names sweep prints nothing on the tip: `git grep -nE 'TreatmentRef|TreatmentSpec|REQUEST_TREATMENT|TREATMENT_SOURCE_PREFIX|treatment_identity|SkillTree|treatment:' -- crates python docs ':!docs/contract/codes.toml' ':!**/CHANGELOG.md'`
- ⬜ `git grep -n 'confirm_\|red until treatment-record' -- crates python` prints nothing, and `__reports__/treatment-record/inventory.md` is deleted with every row ticked in its last committed version
- ⬜ An old `[treatment]` section or `request.treatment` is refused with a code whose message gives the reference form; the BREAKING CHANGE footer and the changelog carry a before/after experiment file
- ⬜ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass on the tip, once, in `integration`; CI is green on the pull request
- ⬜ `htn-eval-clean` is migrated on its own branch, and its own guards (`uv run pytest` there) pass against the binary built from the tip
- ⬜ Each depth's integration gate is recorded in the Progress table before the next depth is dispatched, with its consolidation findings and how each was answered
- ⬜ Spend is measured from transcripts per leaf, no leaf passed its cap without stopping, and the campaign stays within the cap Eliott approved
- ⬜ The pull request is opened only after Eliott's go

## Gotchas
**You are not alone.** The change is well scoped but semantically large: every external consumer rewrites its experiment file, and many internal readers change how they run. A drift, an accretion or a naive solution here spreads to every leaf downstream and to every consumer. Agents left alone tend to write their own helpers instead of reusing what exists, to leave the remains of failed attempts, and to land the first slow or accreting shape that passes. Each brief says so in prose, and these rules hold in every leaf:
- **Every leaf says what it reuses and what it removes.** Its Reuses field names the existing code it builds on, and its Removes field names the old symbols and paths it deletes. A new helper that overlaps an existing one is either justified in the leaf report or not written.
- **One architecture report per implementer, before code.** The implementer reads the code that owns the concept, then writes a writing-reports architecture report sized to its leaf at `__reports__/treatment-record/leaves/<leaf>_architecture_v0.md`. It covers where the change goes (with a small diagram), the existing code it reuses, what it replaces and deletes, the contracts it touches and the alternatives it rejected. The implementer sends it and waits for the coordinator's go. The coordinator answers by redirecting, or by pointing at another leaf's report that already does the same thing. This is a joint, not a review pass, and the report is committed with the leaf.
- **The diff is cleaned before every commit.** The implementer reviews its own `git diff <base>...HEAD` and removes abandoned attempts, unused helpers, debug output, any `allow(dead_code)`, and any new `pub` item with no caller outside tests. The expand-phase shims have named owners, which delete them: the translation of `[treatment]` and `request.treatment` belongs to `manifest_v2`, and the record accessor that keeps readers compiling belongs to `readers`.
- **The efficient shape is fixed now.** Each distinct reference is pinned and extracted once per plan, and every cell and reader (image, ground truth, staging) shares that one extraction. A reader never re-archives a tree, and no step runs once per cell when it can run once per pin.
- **Every verifier attacks accretion within its leaf**: a duplicated helper, a second way to do one thing, a dead path, a leftover shim, a naive slow path. It still makes one pass.
- **The coordinator's integration gate works across implementers.** After each depth merges and before the next is dispatched, the coordinator lists the new public symbols and helpers every leaf of that depth added, and reads them against each other and against the leaves already merged. It asks three questions: can helpers from different leaves be consolidated into one; did each leaf reuse the same existing code paths instead of building its own; does each new symbol have a reason and a caller. A finding goes back to the implementer that holds the context, or becomes a small consolidation commit the coordinator makes itself. The gate also checks the seam: the pin comes from the resolver, is laid out by the driver, recorded by the writer and read by the evaluator. Verifiers ask the first two questions too, but only within their leaf.
- **The break is gentle for consumers.** After `manifest_v2`, an old `[treatment]` or `request.treatment` is refused with a code whose message gives the reference form, and the BREAKING CHANGE footer and the changelog carry a before/after experiment file.
- **No line-count gate.** The measure is how the work is developed, what it leaves in the code, and how it is consumed.
Other traps:
- During the expand phase (depths 2 to 4), the old `[treatment]` input is translated at preflight into a reference at `skills.<name>`, and the typed root `treatment` is derived from that reference, so the existing guards stay green. A leaf that breaks an existing guard in that phase has broken the expand contract; it does not edit the guard.
- `cargo nextest run --workspace` does not run ignored tests. The depth 1 rows run with `--run-ignored only`, and the golden corpus guard needs `CANDLER_GOLDEN_CORPUS`.
- Old stores are not migrated (D7): `run-manifest/1` is refused with `format.schema_tag_mismatch`, and the message gives the way out (re-import, or rerun).
- An imported reference has a tag but no commit and no digest. That is the import's stated limit, not a defect.
- The consumer's roadmap and report text that names `[treatment]` is marked stale, not rewritten.
- A timing guard that fails in a full run under load is rerun alone before it is called a regression, and the leaf report records both runs.

## Status
```mermaid
graph TD
    design_amendment[Design amendment]:::done
    inventory[Inventory]:::done
    guards[Guards]:::done
    schema[Schema]:::inprogress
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
| `inventory.md` | 📄 Leaf Task | ✅ Done |
| `guards.md` | 📄 Leaf Task | ✅ Done |
| `schema/` | 📁 Directory | 🔄 In Progress |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
