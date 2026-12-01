# M7d Agent-first design

**Goal**: Eliott has approved a design, reasoned from measured facts, of what LLM agents need to use all of Candler.
**Pre-conditions**:
- [ ] `../m7b_operation_layer.md` is `done`
- [ ] `../m7c_p7_doc_frictions.md` is `done`
- [ ] Reminder `candler-M7d` read
**Success Gates**:
- ⬜ Substrate findings, measured on the published binary and M7b's records, for every verb and op: the records it returns and their size in tokens; which ids it returns and which calls take them (the composition graph); its refusals and what each leaves the caller able to do next; the facts a caller needs that only a page states
- ⬜ An MCP feature matrix for Claude Code and OpenCode (tools, `structuredContent`, resources and templates, prompts, progress, elicitation, output-size limits, how skills load and trigger), each row checked against the hosts' documentation through Context7 and one probe call
- ⬜ Only existing real evidence is used (the P7 transcripts, the HTN lane reports); nothing is staged
- ⬜ An architecture report gives, for each journey (authoring, analysis, driving, evaluate, compare, import), the shortest path that composes and the tools, resources and prompts it needs; the docs-server shape; which skills exist and which words in a person's request trigger each; the slice order; a risk register; and it re-questions the round-02 ruling "no refusal remedy hints"
- ⬜ Eliott approves the architecture report after its discussion rounds, each a report round under `__reports__/m7-mcp-server/`
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order; [colgrep-mcp reports](/Users/hacker/Documents/src/CrackingShells/colgrep-mcp/__reports__/colgrep_mcp/) — the method: substrate findings, feature matrix, architecture v0 to v1, end-to-end validation

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7d-agent-first-design/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: a study, not code: findings on the substrate and the hosts, then an architecture report revised in discussion rounds with Eliott until he approves it. Low in tokens and heavy in thought and discussion; expect several rounds. Its campaign lists the findings reports and the rounds, with a round cap Eliott can lift. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7d-agent-first-design/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7d-agent-first-design/` (expected: PASS)
**Commit**: `rdm(mcp): plan the m7d-agent-first-design milestone`

## Step 2: Findings and design rounds

**Goal**: The substrate findings, the feature matrix and an architecture report exist, and Eliott has approved the report.
**Implementation Logic**:
Run the campaign. Each discussion round is a report round under `__reports__/m7-mcp-server/`. The approved design's durable decisions (the MCP surface, the skills, the docs server) go to `__design__/architecture.md` in the merge that closes this step.
**Deliverables**: the findings reports and the approved architecture report under `__reports__/m7-mcp-server/`; the MCP surface section of `__design__/architecture.md`
**Consistency Checks**: `ls __reports__/m7-mcp-server/*-architecture_agent_toolkit_v*.md` (expected: PASS)
**Commit**: `merge(mcp): land the approved agent-first design`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7d-agent-first-design/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7d` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7d-agent-first-design/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/design/` (expected: PASS)
**Commit**: `reports(mcp): close the m7d-agent-first-design milestone`
