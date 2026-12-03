# Inventory

**Goal**: One checklist names every site in Candler, its plug-in interface and the consumer `htn-eval-clean` that produces or consumes the old treatment form or the path-only factor record, each with the leaf that ticks it, so no code path is missed (critical)
**Estimate**: Sonnet, $2, cap $4. At the cap, stop, commit the rows found, and list the families not yet swept in the leaf report. No build.
**Branch**: `reports/treatment-inventory`, worktree from `feat/treatment-record`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds
**Success Gates**:
- ⬜ `__reports__/treatment-record/inventory.md` has one row per site: file, symbol, what it does with the old form, the family it belongs to, the owning leaf, and an empty tick column. Every one of the nine families of the campaign README's Context has rows, and so do the plug-in manifest fragments, `docs/contract/`, test fixtures and oracles, `python/candler-evaluator`, and the six consumer files of `htn-eval-clean`
- ⬜ Every file that the broad sweep lists on `df2fbd27` is either in a row or listed under "unrelated" with a reason: `{ git grep -liE 'treatment|varying_paths|SkillTree' -- crates python docs; git grep -liw factors -- crates python docs; } | sort -u | while read f; do grep -qF "$f" __reports__/treatment-record/inventory.md || echo "$f"; done` prints nothing
- ⬜ Each row's owner is a leaf whose file set (campaign README, Order and ownership) contains that file; a row that no leaf owns is reported to the coordinator as a spec defect, not assigned by the implementer
**References**: [R02](../../__reports__/analysis-factors/00-findings_factor_ownership_v0.md) — the six readers that rebuild ownership; the campaign README's Context and Order and ownership — the families and file owners
**Reuses**: the three read-only inventories done during planning (about 250 sites in 70 source files, 60 test, fixture and oracle files, 6 consumer files) as a starting list, re-checked, not copied
**Removes**: nothing; the inventory itself is deleted by `integration`
**Verifier**: none; merged on the implementer's report, and the coordinator spot-checks five rows against the code

Scope boundary: read only, apart from the one report file. The consumer is read at `/Users/hacker/Documents/tmp/claude-worktrees/mcp-python-ingestion/htn-eval-clean` and never written.

## Step 1: Sweep and record
**Goal**: Every site is a row with an owner.
**Implementation Logic**:
Build the colgrep index on the worktree path, then search with `paths` scoped to it and no `limit`, one family at a time. The families are:
- the experiment file and `request.treatment`;
- `source` path rewriting (`resolve/layers.rs`, `resolve/preflight.rs`);
- pinning (`resolve/steps/identity.rs`, `treatment_identity@1`);
- the typed root (`Comparable`, `RESERVED_ROOTS`, `check_sources`, `group_key`, `files_digest`);
- layout (`SkillTree`, `HarnessDriver::skills` and each of its impls, including test fakes);
- the `treatment:` build-context prefix (`TREATMENT_SOURCE_PREFIX`, in `image.rs` and plug-in fragments);
- ground truth (`treatment_exposures`);
- planner and orchestrator (`treatment_levels`, `level_of_cell`, `fresh_cells`, `session.rs::level_of`, `cells_of`, the `control` cell);
- comparison, analysis and import (`TREATMENT_EXPLAINED`, both `tracks_treatment`, `declared_covers`, `treatment_explains`, `level_of`, `factors_between`, `check_factors`, `treatment_key`, `varying_paths`, the rules' `[treatment]` block, `commands/analyze.rs`).

Add the contract pages and `codes.toml` rows, the fixtures and oracles that spell the old form, the Python helper (confirm it does not read `factors` or the typed root), and the consumer files. Use plain grep only inside one file already found. Then run the broad sweep of the second gate, and list each file that is not a row under "unrelated", with a reason (for example, the word "treatment" in prose about the design-of-experiments meaning).
**Deliverables**: `__reports__/treatment-record/inventory.md` (rows by family, the unrelated list, the sweep command and its file count)
**Consistency Checks**: the broad sweep of the second gate prints nothing (expected: PASS)
**Commit**: `reports(schemas): list every producer and consumer of the treatment form`
