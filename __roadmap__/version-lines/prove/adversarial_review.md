# Adversarial review

**Goal**: One agent that wrote none of it tries to break the whole change (P0)
**Estimate**: sonnet, $3, cap $6. Read-only: it reports, the author fixes.
**Pre-conditions**:
- [x] `[cmd]` `git diff 77c68616...claude/version-rules-f69b28 --stat` shows both level 1 leaves
**Success Gates**:
- ✅ `[nl]` Each target below has a verdict with its evidence
**References**: [R02](../../../CONTRIBUTING.md) — the rules the change claims

## Step 1: Attack the change
**Goal**: Find what the leaves' own tests cannot see.
**Implementation Logic**:
Try to construct, for each target, a history or a state that breaks it:
1. a fix in some crate that never reaches `cargo install --locked candler`;
2. a releasing commit the script misses, or an error that reads as "nothing to release";
3. a crate published against a sibling on crates.io that lacks the code it needs;
4. a tag that already exists for a version not yet published;
5. a session-control record reused by code that did not write it;
6. a document, comment, CI step or contract page that still states an old rule;
7. a guard that stays green when the code it guards is reverted.
**Deliverables**: findings in the agent's report, folded by the coordinator into `__reports__/version-lines/02-findings_review_v0.md`
**Consistency Checks**: `test -s __reports__/version-lines/02-findings_review_v0.md` (expected: PASS)
**Commit**: `reports(release): record the review of the version rules`
