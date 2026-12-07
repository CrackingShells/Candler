# Adversarial review

**Goal**: One read-only pass over the integrated campaign branch finds every under-removal, over-removal, accretion, leftover and broken gate before the pull request, with each finding pointing at a file and line (critical: the last check before the removal reaches `main` and HTN)
**Estimate**: Sonnet, $2, cap $4. At the cap, stop and report what was checked and what was not.
**Branch**: none; reads `feat/plugin-evaluator-only` in the campaign worktree at the SHA the coordinator names
**Pre-conditions**:
- [ ] `[cmd]` `git -C /Users/hacker/Documents/tmp/claude-worktrees/Candler/plugin-evaluator-only log --oneline -1` prints the SHA the brief names, with every depth 1–3 leaf merged
**Success Gates**:
- ⬜ The review report holds the whole boundary table of R01 §Boundaries, rerun on the integrated branch with colgrep and `git grep`: each "goes" row with zero hits (outside the lifted `codes.toml` rows, `index.md`'s lifted rows, CHANGELOGs, recorded reports and roadmaps), each "stays" row still present, with file:line
- ⬜ The campaign README's no-trace sweep and its `plugin-manifest/1` sweep are run and their output quoted
- ⬜ Every finding names a file and line, the rule it breaks (a boundary row, a gate, the "You are not alone" points, Grit), and its weight (blocking or not); a clean dimension says what was checked
- ⬜ The reviewer changed no file in the tree, and its scratch subdirectory is deleted
**References**: [R01](../../../../../__reports__/plugin-evaluator-only/00-architecture_removal_plan_v0.md) — the inventory and the boundary table; the campaign README — the gates and the Gotchas; the four leaf reports under `__reports__/plugin-evaluator-only/leaves/` and their verifier reports under `reviews/`
**Reuses**: the leaves' own Step 1 tables, as the starting list; the campaign's sweeps
**Removes**: nothing
**Verifier**: none; this leaf is the review. The coordinator adjudicates each finding and sends it to the implementer that holds the context.

Scope boundary: read-only. No edit, no commit in the tree; the only file written is the review report, which the coordinator commits. Tests may be run to check a claim, from the campaign worktree's own `target/`, with no blessing variable set.

## Step 1: Rerun the boundaries
**Goal**: Every row of the boundary table is checked on the integrated branch.
**Implementation Logic**:
Build the colgrep index on the campaign worktree. With `paths` scoped to it, search for every name of every "goes" row and every item of every "stays" row. Run the README's two sweeps. Put each result in the report's table, with the hits that remain and why each is allowed. A "goes" name with a hit in code is under-removal. A "stays" row that is missing or weakened is over-removal. Both are blocking.
**Deliverables**: `__reports__/plugin-evaluator-only/reviews/adversarial_review_v0.md` (the boundary table)
**Consistency Checks**: every row of R01 §Boundaries has a line in the table (expected: PASS)
**Commit**: `reports(isolation): rerun the plug-in removal's boundaries`

## Step 2: Attack the diff
**Goal**: The whole campaign diff is read for what the gates cannot see.
**Implementation Logic**:
Read `git diff origin/main...feat/plugin-evaluator-only` whole. Attack it on six points.
- **Accretion:** a helper that duplicates an existing one (a second egress settle, a second input walk, a second path table, a test support module that copies `seam.rs`), or a wrapper that only forwards.
- **Naive shapes:** an `Option` that is always `None`, a parameter always passed empty, a loop over one group.
- **Leftovers:** dead code, `#[expect(dead_code)]`, commented-out code, debug output, fixtures or tests nothing reads, scratch files.
- **History in source:** a comment or doc that mentions the removed design, a roadmap or a plan.
- **Contract:** a `codes.toml` change other than the two `lifted` keys; a generated file that differs from its generator's output (rerun the drift and contract-page checks without blessing); the `feat(schemas)!` commit touching another crate.
- **Proof:** each container guard's Bite, with the red quoted in its leaf report; DIGEST and GOLDEN unchanged.

Add each finding to the report with file, line, rule and weight.
**Deliverables**: `__reports__/plugin-evaluator-only/reviews/adversarial_review_v0.md` (the findings, and what each clean dimension checked)
**Consistency Checks**: `cargo nextest run -p candler-schemas --no-tests=fail -E 'test(/drift/)' && cargo nextest run -p candler --no-tests=fail -E 'test(/^contract_pages::/)'` (expected: PASS)
**Commit**: `reports(isolation): review the plug-in removal`
