# M7g Slice 1: plug-in authoring

**Goal**: Asked in plain words, an agent authors a working plug-in and suite through the plugin's tools and one skill.
**Pre-conditions**:
- [ ] `../m7e_docs_server.md` is `done`
- [ ] `../m7f_tooling_self_eval.md` is `done`
- [ ] Reminder `candler-M7g` read
**Success Gates**:
- ⬜ The `candler mcp` tools and resources M7d names for this journey, each over an M7b op, with MCP output equal to CLI JSON
- ⬜ One skill for the journey, self-contained (no doc links)
- ⬜ The plugin spec through `spawning-agent-plugins`, with its drift check, holding both servers
- ⬜ The plugin arm of M7f completes the journey offline on both harnesses, or the round cap is reached and Eliott rules
- ⬜ One I8 review pass on the slice's tools, and one review against M7d's design at its close
- ⬜ A Nest marketplace entry PR, in that other repository, opened only with Eliott's go
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7g-slice-authoring/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: the slice's tools, resources and skill, the plugin spec, its cycles and the round cap (set here), and the Nest entry. This skill is the one source of truth for authoring a plug-in. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7g-slice-authoring/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7g-slice-authoring/` (expected: PASS)
**Commit**: `rdm(mcp): plan the m7g-slice-authoring milestone`

## Step 2: Cycle and land

**Goal**: The slice closes and lands on `main`.
**Implementation Logic**:
Each round: build or revise, check with M7f, read the failures, decide; each round is a report round under `__reports__/m7g-slice-authoring/`. The slice closes when the plugin arm completes its journey offline on both harnesses from a person's words, or when the round cap is reached and Eliott decides whether to go on. Rounds may run through `umbod`. Land on `main` with one `--no-ff` merge of `feat/m7g-slice-authoring`.
**Deliverables**: the slice's MCP tools and resources; its skill; the plugin spec and its drift check; the round reports
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(mcp): land the plug-in authoring slice`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7g-slice-authoring/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7g` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7g-slice-authoring/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/design/served/authoring/` (expected: PASS)
**Commit**: `reports(mcp): close the m7g-slice-authoring milestone`
