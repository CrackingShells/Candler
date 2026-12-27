# M7b One operation layer

**Goal**: Every consumer of Candler (the CLI, an MCP server, a library user) goes through `candler-core`'s API: each record a verb prints is built by a core op.
**Pre-conditions**:
- [ ] `../m7a_publishable_crates.md` is `done`
- [ ] Reminder `candler-M7b` read
**Success Gates**:
- ⬜ Each data verb prints a `candler-schemas` record built by a `candler-core` op; the producers now in the binary (`render_run`, `render_job` in `crates/candler/src/commands/inspect.rs` and their siblings) move into the core
- ⬜ `resolve`, `run`, `kill`, `ingest` and `evaluate` each return a record
- ⬜ A guard fails when `crates/candler/src/` builds a record or reaches the store except through the API, and is seen red under a bite on a scratch branch
- ⬜ Each op is documented as a library call
- ⬜ M7a's packaged build stays green, and `run` uses the Docker build contexts where M7a put them, in `candler-core` (seam review at this milestone's close)
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7b-operation-layer/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: one record per data verb, its producer in `candler-core`, the missing records, the API-only guard, and the library documentation of each op. This is M6b's D1, which the verdicts recorded but the code did not complete. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7b-operation-layer/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7b-operation-layer/` (expected: PASS)
**Commit**: `rdm(api): plan the m7b-operation-layer milestone`

## Step 2: Build and land

**Goal**: The campaign is executed and lands on `main`.
**Implementation Logic**:
Execute the campaign on `refactor/m7b-operation-layer`, then land it on `main` through a reviewed pull request, merged with a merge commit. The Success Gates above must pass on `main` after the merge. If a design decision changed, `__design__/architecture.md` changes in the same merge.
**Deliverables**: the moved producers and the new records in `candler-core` and `candler-schemas`; the API-only guard; each op's library documentation
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(api): route every consumer through the core API`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7b-operation-layer/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7b` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7b-operation-layer/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/` (expected: PASS)
**Commit**: `reports(api): close the m7b-operation-layer milestone`
