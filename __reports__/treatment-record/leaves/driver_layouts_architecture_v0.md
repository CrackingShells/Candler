# Driver layouts: architecture (v0)

---
type: architecture
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
---

Leaf `driver_layouts`, depth 3, branch `feat/driver-layouts`. Scope: the three harness crates. Read through colgrep on the worktree; `stage_cell` read only.

## What the code holds today

| Piece | Where | Fact |
|:--|:--|:--|
| `SkillTree` | `candler-harness/src/skills.rs` | `{source_root, target_root}`: where skills sit in the treatment repository, where the harness reads them. Also holds the archive command and tar reader, which the resolver replaces at depth 4. |
| `skills()` | trait, required | Two real drivers: claude-code `(.claude/skills, .claude/skills)`, opencode `(.claude/skills, .opencode/skills)`. Production callers: `skill_files` in `runner/exec/mod.rs` (twice). |
| Fakes of `skills()` | tests only | 14, all `(.claude/skills, .claude/skills)` except `Checking`, which delegates. Harness crate: `Sessioned`, `Silent`, `Keeps`, `Patched` (`conformance_shapes.rs`); `DocumentDriver`, `LinesDriver`, `OpenShapedDriver` (`support/mod.rs`). Core: `QuietDriver`, `ObservingDriver` (`support/job_orchestrate.rs`); `WiringDriver` (`support/wiring.rs`); `Driver` (`support/session_rig.rs`); `Collecting` (`guard_declared_inputs.rs`); `Checking` (`guard_config_check.rs`); `FakeHarness` (`guard_harness_facts.rs`). `manifest_v2` migrates all of them when it removes `skills()`. |
| `collect()` exclusions | each driver | claude-code: `discovery::EXCLUDED_DIRS = [".claude"]` as `.claude/**` and `**/.claude/**`. opencode: `.opencode/**` and `**/.opencode/**`, inline. Both are the **whole harness config directory**, not a skill list. |
| Instruction files | `prepare.rs` of each crate | Global text is written **into the agent's home** (`FileRoot::Home`): claude-code `.claude/CLAUDE.md`; opencode `<XDG_CONFIG_HOME state subpath>/opencode/AGENTS.md`. Workspace text is `plan.workspace_files` (read-only mount), named by `workspace_instruction_file()`: `CLAUDE.md`, `AGENTS.md`. |
| `stage_cell` collision | `runner/exec/mod.rs` | Refuses a skill file whose path equals a `prepared.files` path (string compare, root ignored). Skill files are workspace-rooted. |
| `agent_config::instructions` | `candler-harness/src/agent_config.rs` | Deserialises `instructions` into `Instructions{global: BTreeMap<String,String>, workspace: Option<String>}`; a table where a string is expected is refused as `InvalidValue`. Also refuses a key outside `HARNESS_IDS` and a global table with no entry for the cell's own harness (`MissingValue`). |

## Findings against the spec

1. **Gate 3 and "Removes" rest on a premise the code does not hold.** Neither driver has a hand-written *skill* exclusion. Both exclude the whole config directory, because Candler also writes `.claude/hooks/*`, settings and (opencode) plugins there. Skills under `.claude/skills/` and `.opencode/skills/` are therefore already excluded. Narrowing the exclusion to the laid-out targets would return the hook and settings files as agent output. Proposal below keeps the directory exclusion and adds the layout-derived globs; what is removed is the duplicate literals, not a skill list.
2. **Goal and gate 1 point opposite ways.** The goal says `SkillTree` becomes a default derived from the layout; gate 1 says `layout` has a default derived from `skills()`. Fakes implement only `skills()`, so gate 1's direction is the one that compiles. I follow gate 1 for the trait default. The two real drivers override `layout`, and their `skills()` takes its `target_root` from the layout's constant (one literal per directory, not two).
3. **`collect(workspace, observed)` sees no cell**, so it cannot ask `layout(path)` for each reference the cell holds, and `skills.<name>` is an open set. The exclusion must come from the layout's *rows* (a pattern), not from probing paths.
4. **Global instruction files are home-rooted.** `Target` must carry a root, or `instructions.global.<h>` would be staged into the workspace. `FileRoot` already exists in `spec.rs` and is reused.

## Decisions

### 1. `layout` and `Target`

```
 FieldPath ──► HarnessDriver::layout(&self, &FieldPath) -> Option<Target>
                      │ default: skills.<name> only, from skills()
                      │ real drivers: rows of HarnessLayout (below)
                      ▼
   Target::Dir  { root: FileRoot, dir:  RelPath }   skills.<name>
   Target::File { root: FileRoot, path: RelPath }   instructions.global.<own id> (Home)
                                                    instructions.workspace      (Workspace)
```

`Target` is `#[non_exhaustive]`, in `candler-harness`, reusing `FileRoot` and `RelPath`. The doc of `layout` names `manifest_v2` as the leaf that removes `skills()` and `SkillTree`, and names the runner's staging in `planner_cli` (depth 4) as its caller.

**One table per driver, shared type.** A small `HarnessLayout` in `candler-harness` (`skills_dir`, `global`: own id plus home file, `workspace_file`) holds the rows and has two readers: `target(path)` and `workspace_exclusions()`. Each driver builds one `const`-like value; its `layout` calls `target`, its `collect` calls `workspace_exclusions`. The two drivers cannot disagree on the mapping logic, only on their rows, and the agreement test checks the rows. The rows reuse the driver's existing constants: claude-code `prepare::GLOBAL_FILE` and `WORKSPACE_FILE`, opencode `INSTRUCTION_FILE` and `state_subpath("XDG_CONFIG_HOME")`, and `workspace_instruction_file()`. Skill names are validated as one plain segment (`plain_segment`, as `SkillTree::name` does today). Hooks, MCP and plug-ins answer `None`.

**Default from `skills()`**: `skills.<name>` becomes `Dir{Workspace, <target_root>/<name>}`, via one small accessor on `SkillTree`; every other path `None`. No fake changes.

### 2. `collect()`

`CollectSpec`s become: `**/*`, then the config-directory exclusion that exists today (`EXCLUDED_DIRS`, unchanged), then `HarnessLayout::workspace_exclusions()`: a `<skills_dir>/**` glob and the workspace instruction file, for every workspace-rooted row. Home-rooted rows add nothing (collect walks the workspace). `discovery::exclusion_patterns` is the only existing builder of these globs; it takes the layout globs as an input rather than gaining a sibling, and opencode's inline pair moves into the same shape. The tests per driver put a laid-out tree and the instruction file in a workspace and show neither is collected, and show a hook file in the config directory still is not.

### 3. Open point 1: instruction references

- **Who renders what.** The driver renders inline text exactly as today. A referenced file is **not rendered**; the runner places the resolver's extraction at the layout's `Target::File` (global: home root, via `prepared.files`; workspace: read-only mount, via `workspace_files`, the same path the inline text takes). Rejected: the reader replacing the reference with text. The reader is a pure function of the cell and has no extraction; it would make the extraction a second source of truth and force UTF-8 on a file whose digest the pin guards.
- **`Instructions` changes.** The cell holds a **pin** at that path, a table `{path, digest, commit?, tag?}`, not a string. Each value becomes `enum InstructionText { Inline(String), Pinned(ReferencePin) }` (`#[serde(untagged)]`), for `global`'s values and `workspace`. This is a **schemas-only commit** in `crates/candler-schemas/src/agent_config.rs` with the bless (`CANDLER_BLESS_SCHEMAS=1 cargo nextest run -p candler-schemas drift`, then plain), placed first. Its rendering sites in the two harness crates change in the same commit so the workspace compiles at every commit: they match `Inline(text)` as before and render nothing for `Pinned`. `has_global` and the `MissingValue` check stay true for a pinned entry, so the `user` setting source is still switched on for a pinned global file.
- **Both an inline text and a referenced file for one target.** Not reachable at one path: a value is a string or a table. In `instructions.global = {claude-code = "text", ...}` each key holds one value. A fixed `instructions.global.claude-code` together with the whole table `instructions.global` overlaps and is refused by the schemas' existing overlap rule; step 2 adds a test that shows it, or reports it as a gap to the coordinator if it does not. Two *cells* differing in the form (a factor with one inline level and one referenced level) are two cells, each with one value.
- **Depth 4 duty**: the runner refuses a pinned instruction whose extraction is a directory.
- **Question for the coordinator**: does any reader see a cell before `reference_pin@1`, holding the raw reference with `source`? I assume not (the cell holds the pin); if yes, the enum needs a third variant for `Reference` or the planner pins first.

### 4. Open point 2: another harness's instructions

Proposal: **`layout` stays `Option<Target>` (gate 2 as written); a free function in `agent_config`, `names_another_harness(path, own_id) -> bool`, says "this is `instructions.global.<k>` with `k` in `HARNESS_IDS` and `k != own_id`"**. It sits beside `listed` and `HARNESS_IDS`, which already hold that knowledge. `planner_cli` applies one rule:

```
takes_reference(path)
  └─ layout(path) is Some          → lay it out
  └─ names_another_harness(path)   → unused, accepted
  └─ otherwise                     → config.reference_not_laid_out
```

Why not a richer return: it would make each driver say "foreign" for the other ids, a second place that knows the harness list, and the default derived from `skills()` for the fakes would need it too. The cost is one `pub` function with its caller in `planner_cli` (depth 4, named in its doc). A key outside `HARNESS_IDS` is not "another harness": the reader refuses it, so the rule refuses it as not laid out.

## What it reuses, deletes, adds

| | Items |
|:--|:--|
| Reuses | `FileRoot`, `RelPath`, `plain_segment`, `HARNESS_IDS`, `takes_reference` (no list copied), `EXCLUDED_DIRS`, `exclusion_patterns`, the drivers' existing instruction constants, `workspace_instruction_file()`, `stage_cell`'s collision refusal unchanged |
| Deletes | the second literal of each driver's skill directory (kept once, read by `layout` and `skills()`); opencode's inline exclusion pair |
| Adds | `Target`, `HarnessLayout`, `HarnessDriver::layout`, `InstructionText`, `agent_config::names_another_harness`, a `SkillTree` accessor |
| Rejected | a layout table in core (second owner of paths the drivers own, `SkillTree` was already per driver); narrowing `collect()` to laid-out targets (finding 1); a richer `layout` return (point 2); the reader inlining extracted text (point 1) |

## Gates and tests (step 2, written red first)

One table-driven agreement test over both drivers (`skills.x`, `skills.a-b`, `skills.a/b`, `instructions.workspace`, `instructions.global.<own>`, `.<other>`, `hooks.claude-code`, `mcp-server...`); `collect()` per driver (tree, instruction file, hook file); collision test: a laid-out skill file against a rendered file at the same path is refused by the existing check. Note that the check ignores the root and that a skill directory cannot reach `.claude/hooks/`, so the test uses a rendered file placed under the skill directory. A `docs(api)` commit regenerates the contract pages, or this leaf says they are unchanged.

## Risks

| Risk | Mitigation |
|:--|:--|
| Untagged `InstructionText` makes a malformed pin read as "not a string" | the reader's `serde_path_to_error` message names the path; a test pins the message |
| Workspace instruction file is excluded from `collect()` and was not before | a test shows today's behaviour first; report if it changes what is returned |
| `skills()` and `layout` drift apart in the real drivers | both read one constant per driver; agreement test checks `skills().target` against `layout` |

## Coordinator's go

Given 2026-12-03. Rulings: the whole config-directory exclusion stays and `collect()` takes only the other exclusions from the layout; gate 1's direction (default from `skills()`) wins; `InstructionText` lands in two commits (schemas first, `feat(schemas)!`, then the render sites); `names_another_harness` is accepted as a pub function beside `HARNESS_IDS`; the runner places pinned files at depth 4, and the driver renders inline text only.
