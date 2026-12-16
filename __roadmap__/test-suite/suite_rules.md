# Suite rules

**Goal**: `AGENTS.md` states, in one short §Tests, the rules this campaign enforces, so every later agent writes tests the same way without reading the review (high: every other leaf's brief points at it)
**Estimate**: coordinator, no dispatch; under an hour.
**Branch**: `docs/test-suite-rules`, worktree from `test/test-suite`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor test/test-suite HEAD` succeeds
**Success Gates**:
- ⬜ `AGENTS.md` has a §Tests between §Source files say what is and §Checks. It states each rule below in one or two sentences and names the test, tool or home that holds it where one exists.
- ⬜ §Checks points at §Tests for which tests to run, and no longer implies that `cargo nextest run --workspace` runs on every step
- ⬜ Nothing in §Tests restates a rule `CONTRIBUTING.md`, the leaf template or the `designing-tests` skill already states; it links to them instead
**References**: [R03 §Suite rules](../../__reports__/test_suite_review/02-architecture_consolidation_plan_v0.md) — the rule list; `AGENTS.md` §What sane work means — the one-producer rule this section points at

Scope boundary: `AGENTS.md` only.

## Step 1: Write §Tests
**Goal**: The rules are where every agent reads first.
**Implementation Logic**:
State these rules, each with what holds it:
- A test is a guard with `Guards:`, `Oracle:` and `Bite:` lines, seen red under its Bite before it passes; a confirm is deleted when its guard passes; a probe's answer is recorded, not kept as a test (the `designing-tests` skill).
- No assertion on elapsed time and no sleep used as synchronisation: a guard asserts an event or an ordering, or drives an injected clock (`CloseRule`, `Scheduler::with_clock`). Hang deadlines (`candler_testkit::until`, at least 30 s) and the product's own bounded waits are not oracles.
- Stored state comes from Candler's producers: `candler_core::testing` builds it over `RunManifest::builder`, `RunWriter` and `seal_run`.
- Search the support homes before writing a helper: the crate's `tests/it/support/`, `candler_core::testing` (feature `test-support`), `candler-testkit` (std only). A helper that exists twice is a defect.
- A re-exec entry is not a test and says so in its doc comment.
- Run the tests that own the code you touch, `cargo check --workspace --all-targets` after a public-type change; CI runs the whole suite.
Keep it short: one sentence per rule where possible.
**Deliverables**: `AGENTS.md` (§Tests; one line in §Checks)
**Consistency Checks**: `grep -n '^## Tests' AGENTS.md` (expected: PASS)
**Commit**: `docs(test-suite): state the suite's rules in AGENTS.md`
