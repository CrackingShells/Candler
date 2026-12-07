# Design amendment

**Goal**: `__design__/architecture.md` describes a plug-in as an evaluator only and the experiment file as the one source of the agent's box, with no sentence left that describes plug-in agent environments (critical: every later leaf and HTN's migration read the design)
**Estimate**: Sonnet, $2, cap $4. At the cap, stop, commit what reads correctly, and list the rest in the leaf report. No build.
**Branch**: `docs/plugin-evaluator-only-design`, worktree from `feat/plugin-evaluator-only`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/plugin-evaluator-only HEAD` succeeds
**Success Gates**:
- ⬜ The box border paragraph (l.137 at b0942a30) states the rule without an exception: run-time software, MCP servers included, belongs in the image build the experiment declares
- ⬜ The class table (l.645) has no `isolation.build.plugin` row, and the egress sentence (l.655) no longer says "whether the experiment or a plug-in environment wrote it"
- ⬜ The `ref:` sentence (l.345) no longer says "and in a plug-in fragment alike"; §Plug-ins (l.986–1040) has no §Plug-in agent environments, and its l.1005 sentence no longer names "the plug-in environment it selects"
- ⬜ §Residuals (l.1519–1525) no longer holds the plug-in environment's domain dependencies or `lock_split`
- ⬜ The evaluator's own environment (`[environment]`, l.219 and l.1192) is untouched, and `git diff feat/plugin-evaluator-only...HEAD --stat` lists `__design__/architecture.md` only
- ⬜ `git grep -n -i -E 'agent.environment|isolation\.build\.plugin|plugin environment|plugin fragment|lock_split' -- __design__` prints only lines about the evaluator's own environment, each named in the leaf report
**References**: [R01 §Boundaries](../../__reports__/plugin-evaluator-only/00-architecture_removal_plan_v0.md) — what goes and what stays; [R03](../../__design__/architecture.md) — the lines named in the gates; CONTRIBUTING.md — how the design document is written (it says what is, with no history)
**Reuses**: the existing wording of the box border and of §Plug-ins; the design's own rule for the experiment's `isolation.build.*`, `[[inputs]]`, `mcp.servers.*` and `isolation.egress`
**Removes**: §Plug-in agent environments; the `isolation.build.plugin` row; every clause that names a plug-in environment, a plug-in fragment or `lock_split`
**Verifier**: `spec-verifier` (Sonnet), one pass. Attack targets: a sentence about the plug-in environment left in a section the gates do not name; a sentence about the evaluator's own environment removed with it; history wording ("formerly", "no longer", "was removed") written into the design; a rule changed beyond the removal (the box border must not gain new requirements)

Scope boundary: `__design__/architecture.md` only. No code, no test, no contract page, no roadmap file. The design says what is: it gains no note about the removal and no link to this campaign.

Boundary rows (from R01 §Boundaries):
| Row | Where (b0942a30) | Goes or stays |
|:--|:--|:--|
| Box border exception for plug-in environments | l.137 | goes |
| `ref:` valid "in a plug-in fragment alike" | l.345 | the clause goes, the `ref:` rule stays |
| `isolation.build.plugin` class row | l.645 | goes |
| "whether the experiment or a plug-in environment wrote it" | l.655 | the clause goes, the egress rule stays |
| "and by the plug-in environment it selects" | l.1005 | the clause goes |
| §Plug-in agent environments, with its `lock_bytes` inconsistency sentence | l.1012–1040 | goes |
| Residuals: plug-in environment domain deps, `lock_split` | l.1519–1525 | goes |
| The evaluator's own `[environment]` | l.219, l.1192 | stays |

## Step 1: Recheck the boundaries
**Goal**: The leaf's line list is confirmed against the design document as it stands on the campaign branch, before any edit.
**Implementation Logic**:
Build the colgrep index on your worktree. Search `__design__/architecture.md`, with `paths` scoped to your worktree, for each concept of the boundary rows: plug-in agent environment, `isolation.build.plugin`, plug-in fragment, `lock_split`, the derived layer of a plug-in, and the evaluator's own environment. Record every hit in a table at the top of your scratch notes: hit, line, goes or stays, and the row it matches. A hit that no row covers is a spec defect. Report it to the coordinator before you edit, and do not build on it.
**Deliverables**: the boundary table in your scratch notes, copied into `__reports__/plugin-evaluator-only/leaves/design_amendment_v0.md`
**Consistency Checks**: every hit maps to a row, or the coordinator has ruled on it (expected: PASS)
**Commit**: `reports(isolation): recheck the design lines the plug-in removal touches`

## Step 2: Rewrite the design
**Goal**: The design describes the single-source box and nothing of the removed layer.
**Implementation Logic**:
Edit the lines of the "goes" rows. Where a section loses a clause, rewrite the sentence so it reads whole, rather than deleting words around it. The box border paragraph states its rule without the exception. §Plug-ins ends with what a plug-in declares: the evaluator, its `[environment]`, its suite and kinds. Leave every "stays" row as it reads. Then reread the whole of §Plug-ins and the box border section, and run the gate's `git grep`. Finish the leaf report: the Step 1 table, the same searches rerun on the finished branch, and each remaining `git grep` hit with the reason it stays.
**Deliverables**: `__design__/architecture.md`; `__reports__/plugin-evaluator-only/leaves/design_amendment_v0.md`
**Consistency Checks**: every line `git grep -n -i -E 'agent.environment|isolation\.build\.plugin|plugin fragment|lock_split' -- __design__` prints is about the evaluator's own environment and is listed in the report (expected: PASS)
**Commit**: `docs(design): make a plug-in only an evaluator`
