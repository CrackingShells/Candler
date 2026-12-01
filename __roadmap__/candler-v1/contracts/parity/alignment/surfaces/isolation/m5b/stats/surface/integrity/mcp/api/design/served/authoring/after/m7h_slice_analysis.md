# M7h Slice 2: analysis

**Goal**: Asked in plain words, an agent reads, compares and qualifies results through its own tools and skill.
**Pre-conditions**:
- [ ] `../m7g_slice_authoring.md` is `done`
- [ ] Reminder `candler-M7h` read
**Success Gates**:
- ⬜ The tools and resources M7d names for analysis, each over an M7b op, with MCP output equal to CLI JSON
- ⬜ One analysis skill, separate from the driving skill
- ⬜ The plugin arm of M7f completes the journey offline on both harnesses, or the round cap is reached and Eliott rules
- ⬜ One I8 review pass, and one review against M7d's design at its close
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7h-slice-analysis/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: the analysis journey's tools, resources and skill, added to slice 1's plugin, cycled; the round cap is set here. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7h-slice-analysis/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7h-slice-analysis/` (expected: PASS)
**Commit**: `rdm(mcp): plan the m7h-slice-analysis milestone`

## Step 2: Cycle and land

**Goal**: The slice closes and lands on `main`.
**Implementation Logic**:
Each round: build or revise, check with M7f, read the failures, decide; each round is a report round under `__reports__/m7h-slice-analysis/`. The slice closes when the plugin arm completes its journey offline on both harnesses from a person's words, or when the round cap is reached and Eliott decides whether to go on. Rounds may run through `umbod`. Land on `main` with one `--no-ff` merge of `feat/m7h-slice-analysis`.
**Deliverables**: the slice's MCP tools and resources; its skill; the round reports
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(mcp): land the analysis slice`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7h-slice-analysis/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7h` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7h-slice-analysis/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/design/served/authoring/after/` (expected: PASS)
**Commit**: `reports(mcp): close the m7h-slice-analysis milestone`
