# Close out

**Goal**: The next milestone starts from what this one learned
**Estimate**: coordinator, $3, cap $6. At the cap, stop and report.
**Pre-conditions**:
- [ ] `[cmd]` The campaign's gates pass on `main`
**Success Gates**:
- ⬜ `[static]` A knowledge-transfer report says what M7b inherits, what was spent against the estimate, and what is left as follow-up
- ⬜ `[cmd]` `m7a_publishable_crates` reads `done` in the meta-roadmap
- ⬜ `[cmd]` No worktree, target dir, branch, container or image of the campaign is left on the machine
**References**: [R02](../../../../../../../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md) — the decisions to judge in hindsight; [the campaign](../../../../../../README.md) — its gates

## Step 1: Record and close
**Goal**: The campaign is closed in the repository.
**Implementation Logic**:
Write the report with the `writing-reports` skill. Update the statuses with `dirtree-rdm`. This branch touches only roadmaps and reports, so it may go to `main` directly on the maintainer's go. Propose the `candler-M7a` reminder's completion and change it only on a yes. List the follow-ups known at the start: plug-ins installed from a package index cannot name their graders' version (`helper.instrument_install_unrecorded`).
**Deliverables**: `__reports__/m7a-publishable-crates/03-knowledge_transfer_v0.md` and `README.md`; the statuses of this campaign and of `m7a_publishable_crates.md`
**Consistency Checks**: `bash ~/.claude/plugins/cache/cracking-shells/managing-roadmaps/1.3.0/skills/managing-roadmaps/scripts/dirtree-rdm.sh validate __roadmap__/m7a-publishable-crates/` (expected: PASS)
**Commit**: `reports(release): close the m7a-publishable-crates milestone`
