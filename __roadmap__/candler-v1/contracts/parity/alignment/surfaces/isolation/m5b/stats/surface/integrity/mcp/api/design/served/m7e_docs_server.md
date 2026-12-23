# M7e Docs MCP server

**Goal**: An offline agent can list, read and search every contract page and guide through a read-only docs MCP server.
**Pre-conditions**:
- [ ] `../m7d_agent_first_design.md` is `done`
- [ ] Reminder `candler-M7e` read
**Success Gates**:
- ⬜ The contract pages and a guide ship as package data in the published crate, and a drift test keeps them equal to `docs/`
- ⬜ A read-only server, started from the `candler` binary, offers section list, read and search in the shape M7d sets
- ⬜ It answers with the network off, from a binary installed from the packaged tarballs
**References**: [R01 §Operation API, §Contracts & Invariants](../../../../../../../../../../../../../../../__design__/architecture.md) — the ops, records and invariants every consumer relies on; [the M7 re-plan](../../../../../../../../../../../../../../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — evidence, decisions and order; [the docs-server pattern](/Users/hacker/Documents/src/External/rikenlbc/lbc-llm-agents/plugins/banyan/server/banyan_mcp/docs_server.py) — `list_doc_sections`, `read_doc_section`, `search_docs`, guide and index as package data

## Step 1: Plan the milestone

**Goal**: The campaign `__roadmap__/m7e-docs-server/` exists and Eliott has approved it.
**Implementation Logic**:
In plan mode, with `managing-roadmaps`, author the campaign. Scope: the packaged pages and guide, their drift test, and the read-only server. It follows the `<cluster>-docs` pattern of `rikenlbc/lbc-llm-agents`, in the shape M7d sets. The plan also decides whether the server is an optional cargo feature of `candler`: M7a left every part of the binary built in, because none brought a dependency of its own (decision E5 of `__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md`), and the server may. The gates above are where the plan starts; it may refine them with Eliott's approval. The execution model is in the Gotchas of `__roadmap__/candler-v1/…/integrity/mcp/README.md`.
**Deliverables**: `__roadmap__/m7e-docs-server/README.md` and its leaves
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7e-docs-server/` (expected: PASS)
**Commit**: `rdm(mcp): plan the m7e-docs-server milestone`

## Step 2: Build and land

**Goal**: The campaign is executed and lands on `main`.
**Implementation Logic**:
Execute the campaign on `feat/m7e-docs-server`, then land it on `main` with one `--no-ff` merge. The Success Gates above must pass on `main` after the merge. If a design decision changed, `__design__/architecture.md` changes in the same merge.
**Deliverables**: the packaged pages and guide; the drift test; the docs server subcommand
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS)
**Commit**: `merge(mcp): serve the contract pages offline`

## Step 3: Close out

**Goal**: The milestone is recorded.
**Implementation Logic**:
Write a knowledge-transfer report under `__reports__/m7e-docs-server/`. Mark this leaf `done` with `dirtree-rdm update`. Propose the reminder reconciliation to Eliott: `candler-M7e` complete. Apply only on his yes, through `sw_write.py`.
**Deliverables**: `__reports__/m7e-docs-server/` knowledge-transfer report; this leaf's status in its parent `README.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/design/served/` (expected: PASS)
**Commit**: `reports(mcp): close the m7e-docs-server milestone`
