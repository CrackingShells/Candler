# M7c P7 doc frictions

**Goal**: The four contract gaps the P7 dogfooding pass found and left open are closed at their source.
**Pre-conditions**:
- [ ] `../m7a_publishable_crates.md` is `done`
- [ ] Reminder `candler-M7c` read
- [ ] P7's classified table read: `__reports__/diet/05-findings_dogfooding_pass_v0.md`
**Success Gates**:
- ⬜ Row 1: a contract page says where the stored catalog lives
- ⬜ Row 3: `treatment` in `docs/contract/experiment-file.md` matches what `resolve` accepts (optional only where a missing `source` is not refused)
- ⬜ Row 4: `docs/contract/configuration-paths.md` says `model.endpoint` omits `/v1`
- ⬜ Row 5: the outcome record's `evaluator` field states its `name@version` form, and a wrong form is refused if the page says that is intended
- ⬜ Each fix is made at its source (the generator or the code), so the contract-page drift tests still pass
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order; [P7 findings](../../../../../../../../../../../../../__reports__/diet/05-findings_dogfooding_pass_v0.md) — the classified table

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7c-p7-doc-frictions/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: the four rows only, one leaf, fixed where the pages are generated or in the code that disagrees with them. It may run in parallel with M7b; if a fix touches a record M7b is moving, the two plans agree who owns it. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7c-p7-doc-frictions/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7c-p7-doc-frictions/` (expected: PASS)
**Commit**: `rdm(mcp): plan the m7c-p7-doc-frictions milestone`

## Step 2: Build and land

**Goal**: The campaign is executed and lands on `main`.
**Implementation Logic**:
Execute the campaign on `feat/m7c-p7-doc-frictions`, then land it on `main` with one `--no-ff` merge. The Success Gates above must pass on `main` after the merge. If a design decision changed, `__design__/architecture.md` changes in the same merge.
**Deliverables**: the corrected generators or code, and the regenerated pages under `docs/contract/`
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(mcp): close the four P7 contract gaps`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7c-p7-doc-frictions/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7c` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7c-p7-doc-frictions/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/` (expected: PASS)
**Commit**: `reports(mcp): close the m7c-p7-doc-frictions milestone`
