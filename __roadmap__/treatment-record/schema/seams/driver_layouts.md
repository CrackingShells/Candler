# Driver layouts

**Goal**: Each harness driver says where a reference is laid out (`HarnessDriver::layout`), `collect()` excludes what was laid out, and `SkillTree` becomes a default derived from the layout while the old interface keeps compiling (critical)
**Estimate**: Sonnet, $4, cap $8. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `feat/driver-layouts`, worktree from `feat/treatment-record` after depth 2 merged
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/reference-schemas` is merged into `feat/treatment-record`
- [ ] `[cmd]` in the worktree, `cargo metadata --format-version 1 --no-deps | jq -r .target_directory` prints `<worktree>/target`
- [ ] `[nl]` the coordinator's integration gate for depth 2 is recorded in the campaign README's trail
**Success Gates**:
- ⬜ `HarnessDriver::layout(path) -> Option<Target>` exists, with a default implementation derived from `skills()` so every existing fake driver compiles unchanged; its doc comment names `manifest_v2` as the leaf that removes `skills()` and `SkillTree`
- ⬜ The claude-code driver maps `skills.<name>` to `.claude/skills/<name>/` and `instructions.global.claude-code` to its instruction file; the opencode driver maps `skills.<name>` to `.opencode/skills/<name>/` and `instructions.global.opencode` to its file; `instructions.workspace` maps to the workspace instruction file in both; every other path returns `None` (hooks, MCP server trees and agent plug-ins included, D10)
- ⬜ `collect()` keeps excluding each harness's whole configuration directory and takes every other exclusion from the layout's targets (the instruction files), so a laid-out tree or file never comes back as agent output; a test per driver shows it
- ⬜ `Instructions` values become `InstructionText::{Inline, Pinned}` (untagged, so a string still parses as inline text), in a commit that touches only `crates/candler-schemas/`, followed by the harness render sites in the next commit; `agent_config::names_another_harness` tells a path naming another harness from a path no driver lays out, its doc naming its `planner_cli` caller
- ⬜ No laid-out target is one of Candler's observation hook files or a file the driver renders; the staging test of the existing collision refusal moved to `planner_cli`, which owns `stage_cell` (the test needs a core `Runtime`)
- ⬜ The two drivers agree: one table-driven test runs the same reference paths through both and checks each answer
- ⬜ `cargo nextest run -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode`, `cargo clippy` on the three crates with `--all-targets -- -D warnings`, and `cargo check --workspace` pass
**References**: the campaign README's Context and Gotchas; `__reports__/treatment-record/leaves/reference_schemas_v0.md`; code: `crates/candler-harness/src/skills.rs` (`SkillTree`), `crates/candler-harness/src/driver.rs` (`HarnessDriver`, `collect`), the `driver.rs` of `candler-harness-claude-code` and `candler-harness-opencode`, `crates/candler-core/src/runner/exec/mod.rs` (`stage_cell`'s collision refusal, read only)
**Reuses**: `SkillTree`'s existing per-harness directory names, which become the layout's skill rows; `collect()`'s existing exclusion mechanism (for claude-code, `discovery::exclusion_patterns` today), fed from the layout; the existing `stage_cell` collision refusal; the driver crates' test fixtures
**Removes**: the per-harness skill directory constants that the layout now holds; the skill-directory literals that `collect()`'s exclusions repeat (its whole-directory exclusion stays). `skills()` and `SkillTree` stay until `manifest_v2`.
**Verifier**: `spec-verifier`, one pass. Attack: a laid-out tree not excluded by `collect()`; a collision with Candler's hooks or a rendered file not refused; the two drivers disagreeing; a layout that maps a path D10 keeps out; and accretion (a duplicated helper, a second way to do one thing, a dead path, a leftover shim with no named owner, a naive slow path)

Scope boundary: `crates/candler-harness/`, `crates/candler-harness-claude-code/`, `crates/candler-harness-opencode/`. No core changes: the runner starts calling `layout` in `planner_cli`.

## Step 1: Architecture report and the coordinator's go
**Goal**: The shape of the change is agreed before code.
**Implementation Logic**:
Read `HarnessDriver`, `SkillTree`, `collect()` and both drivers through colgrep, and list every implementation of `skills()` (the drivers and the test fakes in core and harness support). Write an architecture report sized to this leaf covering:
- the `layout` signature and `Target` (directory or file), with a small diagram;
- the default derived from `skills()`, and the list of fakes that `manifest_v2` will migrate;
- how `collect()` reads the layout;
- what it reuses, what it deletes, and the alternatives it rejected (for example a layout table in core).

Send it to the coordinator and wait for the go; the coordinator reads it against `reference_resolver`'s report at the same depth.
**Deliverables**: `__reports__/treatment-record/leaves/driver_layouts_architecture_v0.md`
**Consistency Checks**: the coordinator's go is recorded at the end of the report (expected: PASS)
**Commit**: `reports(api): lay out references by driver`

## Step 2: The layout, both drivers and collect()
**Goal**: Each driver answers where a reference goes, and nothing laid out returns as output.
**Implementation Logic**:
Load the `designing-tests` skill. Write the agreement test and the `collect()` tests first and see them red. Add `layout` with its default from `skills()`. Override it in both drivers with the rows of gate 2. Feed `collect()`'s exclusions from the layout. Check the collision refusal with one laid-out skill against an observation hook path.
**Deliverables**: `HarnessDriver::layout` and `Target` in `candler-harness/src/driver.rs`; the overrides in both driver crates; `collect()`; their tests
**Consistency Checks**: `cargo nextest run -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode` (expected: PASS)
**Commit**: `feat(api): say where each driver lays out a reference`

## Step 3: Clean and report
**Goal**: The diff holds only what the leaf needs.
**Implementation Logic**:
Review `git diff feat/treatment-record...HEAD`. Remove any `confirm_` test, unused helper, debug output, `allow(dead_code)` or new `pub` item with no caller outside tests (`layout` is called by the runner at depth 4; say so in its doc comment). Write the leaf report: tests red then green, the fakes left for `manifest_v2`, what was reused, any helper added with its reason.
**Deliverables**: `__reports__/treatment-record/leaves/driver_layouts_v0.md`
**Consistency Checks**: `cargo clippy -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode --all-targets -- -D warnings` and `cargo check --workspace` (expected: PASS)
**Commit**: `reports(api): close the driver layouts`
