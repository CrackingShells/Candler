# Driver layouts: leaf report (v0)

---
type: findings
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
---

## Commits (branch `feat/driver-layouts`, in order)

| Subject | Touches |
|:--|:--|
| `reports(api): lay out references by driver` | the architecture report |
| `feat(schemas)!: let an instruction value be a pinned reference` | `Instructions` values are `InstructionText`; `instructions.schema.json` blessed; Python models unchanged (they carry no instructions type; `gen_models.py` left the tree clean) |
| `feat(api): render only inline instruction text` | `agent_config::inline`, the two `render_instructions`, one reader test |
| `feat(api): say where each driver lays out a reference` | `layout.rs`, `Target`, `HarnessDriver::layout`, `names_another_harness`, both drivers, tests |
| `docs(api): add the layout method to the driver contract page` | `docs/contract/driver-traits.md`, one row |
| `reports(api): close the driver layouts` | this report |

## Gates

| Gate | Evidence |
|:--|:--|
| 1 default from `skills()` | `guard_agent_config::the_default_layout_is_the_skill_tree_of_skills` on the fake `DocumentDriver`; no fake changed; the doc names `manifest_v2` and the planner as caller |
| 2 rows | `guard_layout::both_drivers_lay_out_the_same_paths_in_their_own_places` (12 paths through both drivers: skills, both instruction kinds, another harness's text, hooks, MCP, a bare root, `skills.a.b`) |
| 3 `collect()` | claude-code `a_laid_out_tree_and_file_are_not_collected` (through the existing glob matcher, `b23` refactored onto the shared `collected` helper); opencode `opencode_collect_leaves_out_what_it_lays_out` (glob-level). Bite shown: removing the layout's exclusions from claude-code's `collect` fails the test on the root `CLAUDE.md`. The whole `.claude/**` / `.opencode/**` exclusion is unchanged |
| 4 `InstructionText`, `names_another_harness` | `a_pinned_instruction_is_read_and_has_no_inline_text`; the agreement test covers `names_another_harness` for both ids and for paths no driver lays out |
| 5 collision at staging | **not met, see Findings 2** |
| 6 agreement | gate 2's test |
| 7 commands | 62 tests pass in the three crates; clippy `-D warnings --all-targets` clean on them and `candler-schemas`; `cargo check --workspace --tests` clean; contract pages regenerated (one row added) |

## Decisions carried out

- **Rows, not logic, in the drivers.** `HarnessLayout` (candler-harness) holds `target(path)` and `workspace_exclusions()`; each driver builds one from constants it already had (`GLOBAL_FILE`, `WORKSPACE_FILE`, `INSTRUCTION_FILE`, `state_subpath`) plus one new `SKILLS_DIR` each, which `skills()` also reads. The opencode global path is built by one new `prepare::config_path`, which `config_file` now uses too.
- **Instruction references.** The driver renders inline text only; a pin renders nothing and `has_global` and the missing-harness check still see it. The runner places the extraction (depth 4). A cell holding both forms for one target cannot arise at one path; the overlap of a whole `instructions.global` with `instructions.global.<h>` was **not** tested here (the schemas guard is that crate's).
- **Another harness's text.** `layout` stays `Option<Target>`; `agent_config::names_another_harness(path, own_id)` is the one rule `planner_cli` applies.
- **A deeper path is no skill's.** `skills.a.b` answers `None` (the first draft returned `.claude/skills/a.b`; the agreement test caught it).

## Findings

1. **The spec's gate 3 premise was wrong** (accepted at the go): both drivers excluded the whole config directory, not a skill list. Skill directory exclusion therefore duplicates `.claude/**` and is kept only so the layout alone guarantees "never comes back".
2. **Gate 5 is unmet.** `stage_cell`'s collision refusal compares skill files with rendered files by path and has no test, and building a `Runtime` with a supervisor and a git archive is a core fixture, outside this leaf's boundary. It is called today through `skill_files` only; the layout feeds it at depth 4. Needed: a core test at depth 4 that stages one laid-out skill against a rendered file at the same path.
3. **Bisect gaps.** `feat(schemas)!` alone does not compile downstream (its consumers are the next commit, as the coordinator ordered). `feat(api): render only inline instruction text` fails clippy on a `match` that the next commit simplifies to an `if let`.
4. **Red first was not shown for the layout tests** (they cannot compile before the API); the mutation above is the bite evidence.
5. The `Cargo.lock` gains the dev-dependency of `candler-harness-opencode` on `candler-harness-claude-code`, which the agreement test needs.

## For `manifest_v2`: the 14 fakes of `skills()`

`candler-harness` tests: `Sessioned`, `Silent`, `Keeps`, `Patched` (`conformance_shapes.rs`); `DocumentDriver`, `LinesDriver`, `OpenShapedDriver` (`support/mod.rs`). `candler-core` tests: `QuietDriver`, `ObservingDriver` (`support/job_orchestrate.rs`), `WiringDriver` (`support/wiring.rs`), `Driver` (`support/session_rig.rs`), `Collecting` (`guard_declared_inputs.rs`), `Checking` (delegates; `guard_config_check.rs`), `FakeHarness` (`guard_harness_facts.rs`). Production callers of `skills()`: `skill_files` in `runner/exec/mod.rs` (twice), and the resolver's shim.

## Reused, added

Reused: `FileRoot`, `RelPath`, `plain_segment`, `HARNESS_IDS`, `INSTRUCTIONS_GLOBAL`, the drivers' instruction constants, `discovery::exclusion_patterns`. Added: `Target`, `HarnessLayout` and `layout::skill_name` (shared by the default and the rows), `HarnessDriver::layout`, `InstructionText`, `agent_config::{inline, names_another_harness}`, `SkillTree::target_dir`, `prepare::config_path`. Public items with no caller outside tests until depth 4: `layout`, `names_another_harness`, `HarnessLayout::target` (its callers are the drivers' `layout`).
