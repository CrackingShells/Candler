# M7i Slice 3: plan, run and monitor

**Goal**: Asked in plain words, an agent designs, costs, starts and watches a job within a spending ceiling set in Candler's own configuration.
**Pre-conditions**:
- [ ] `../m7h_slice_analysis.md` is `done`
- [ ] Reminder `candler-M7i` read
- [ ] The attack list read: `__reports__/m7-mcp-server/03-findings_m7_replan_v0.md` §Attack list
**Success Gates**:
- ⬜ The spending ceiling is enforced in the core op, so every consumer is refused alike: `~/.config/candler/config.toml` sets it, and `candler.toml` may lower it but never raise it
- ⬜ A worst-case plan, gateway retry included, is checked per job and across every unfinished job; with a ceiling set, a job whose worst case cannot be computed is refused
- ⬜ Invariant I13 is reworded in `__design__/architecture.md` from a budget on the MCP surface to the ceiling in the core op
- ⬜ An adversarial leaf attacks the ceiling and I8 through every tool, the CLI and the library, covering at least attacks K1 to K8 of the source report, and each attack's result is recorded
- ⬜ The driving tools and skill, cycled with M7f's host-side check, until the journey completes or the round cap is reached and Eliott rules
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7i-slice-driving/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: first the ceiling (two leaves, then the adversarial review), then the driving tools and skill, cycled; the round cap is set here. The ceiling lands before any driving tool can start a job. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7i-slice-driving/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7i-slice-driving/` (expected: PASS)
**Commit**: `rdm(mcp): plan the m7i-slice-driving milestone`

## Step 2: Land the spending ceiling

**Goal**: The ceiling holds in the core op, attacked and reviewed.
**Implementation Logic**:
Implement the ceiling and the worst-case plan in `candler-core`, reword I13, then run the adversarial leaf over K1 to K8 of the source report. Land on `main` with one `--no-ff` merge of `feat/m7i-ceiling` before the driving tools are built.
**Deliverables**: the ceiling and the worst-case plan in `candler-core`; the configuration keys in `config.toml` and `candler.toml`; I13 reworded; the adversarial leaf's report
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(budgets): enforce the spending ceiling in the core`

## Step 3: Cycle and land

**Goal**: The slice closes and lands on `main`.
**Implementation Logic**:
Each round: build or revise, check with M7f, read the failures, decide; each round is a report round under `__reports__/m7i-slice-driving/`. The slice closes when the plugin arm completes its journey offline on both harnesses from a person's words, or when the round cap is reached and Eliott decides whether to go on. Rounds may run through `umbod`. Land on `main` with one `--no-ff` merge of `feat/m7i-slice-driving`.
**Deliverables**: the driving MCP tools and resources; the driving skill; the round reports
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(mcp): land the plan, run and monitor slice`

## Step 4: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7i-slice-driving/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7i` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7i-slice-driving/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/design/served/authoring/after/driving/` (expected: PASS)
**Commit**: `reports(mcp): close the m7i-slice-driving milestone`
