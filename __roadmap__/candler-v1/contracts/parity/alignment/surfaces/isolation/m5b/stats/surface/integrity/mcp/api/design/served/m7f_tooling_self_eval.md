# M7f Tooling self-evaluation

**Goal**: Candler can grade an agent's journey through Candler's own tooling, as the feedback channel of the slice cycles.
**Pre-conditions**:
- [ ] `../m7d_agent_first_design.md` is `done`
- [ ] Reminder `candler-M7f` read
**Success Gates**:
- ⬜ A dev-only plug-in and experiment, not shipped; the image holds the installed `candler`
- ⬜ The agent is Claude Code (the reference harness), or OpenCode on RiVault Reasoning-Medium with 64k output
- ⬜ Two arms, plugin and bare; the prompt is a person's words
- ⬜ The evaluator grades the artifacts outside the boundary, and its ground truth is seen refused at `resolve`
- ⬜ Per arm: success, steps, tokens and cost, and whether the skill triggered
- ⬜ Driving needs nested runs, which isolation forbids, so its check is host-side, set up as in P7
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order; [P7 findings](../../../../../../../../../../../../../../../__reports__/diet/05-findings_dogfooding_pass_v0.md) — the host-side setup

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7f-tooling-self-eval/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: the dev-only plug-in and experiment, both arms, both harnesses, and the host-side driving check. It validates M7d's design as each slice is built; it stages no failure. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7f-tooling-self-eval/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7f-tooling-self-eval/` (expected: PASS)
**Commit**: `rdm(mcp): plan the m7f-tooling-self-eval milestone`

## Step 2: Build and land

**Goal**: The campaign is executed and lands on `main`.
**Implementation Logic**:
Execute the campaign on `feat/m7f-tooling-self-eval`, then land it on `main` with one `--no-ff` merge. The Success Gates above must pass on `main` after the merge. If a design decision changed, `__design__/architecture.md` changes in the same merge.
**Deliverables**: the dev-only plug-in and experiment; the host-side driving check; one graded job per arm
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(mcp): add the tooling self-evaluation`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7f-tooling-self-eval/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7f` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7f-tooling-self-eval/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/design/served/` (expected: PASS)
**Commit**: `reports(mcp): close the m7f-tooling-self-eval milestone`
