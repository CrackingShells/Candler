# Integration

**Goal**: The campaign closes clean: no ignore, confirm or inventory left, the golden guards give the same numbers, the full gates pass once, the contract pages show no drift, htn-eval-clean runs on the new form, and the campaign branch is ready for one PR (critical)
**Estimate**: Sonnet, $4.50, cap $7.50, plus one golden corpus run. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the leaf worktree's own `target/`, removed with the worktree at its merge.
**Branch**: `chore/treatment-integration`, worktree from `feat/treatment-record` after depth 6 merged; the consumer migration on its own branch in htn-eval-clean
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds, and `feat/record-writers` and `feat/record-readers` are merged into `feat/treatment-record`
- [ ] `[cmd]` `df -h /System/Volumes/Data` shows at least 30 GiB free before the full gates
- [ ] `[nl]` the coordinator's integration gate for depth 6 is recorded in the campaign README's trail (amended there: no leaf ticked the inventory, so this leaf ticks it)
- [ ] `[nl]` the path of the golden corpus for `CANDLER_GOLDEN_CORPUS` is known (the 240-run htn-creator-eval 0.4.2 suite)
**Success Gates**:
- ⬜ `git grep -n 'confirm_\|red until treatment-record' -- crates python` prints nothing; C1 and C2 are deleted; every inventory row is ticked against the tip, each with the symbol or line that shows it migrated or gone, and `__reports__/treatment-record/inventory.md` is deleted in a commit whose parent holds every row ticked; a row that cannot be ticked goes to the coordinator
- ⬜ G10: a `run-manifest/1` store is refused through the binary with `format.schema_tag_mismatch` and a message naming its path; the schema tag error reaches `analyze` typed, not as text
- ⬜ The retired-names sweep of the campaign README prints nothing
- ⬜ `guard_golden_design` passes, and `CANDLER_GOLDEN_CORPUS=<corpus> cargo nextest run -p candler --run-ignored only -E 'test(/^guard_analyze_golden::/)'` passes once with the same numbers as on `df2fbd27`; only labels move to `skills.htn-creator`
- ⬜ The contract pages show no drift: `cargo nextest run -p candler -E 'test(/^contract_pages::/)'` passes without blessing, since each leaf regenerated the pages its change touched
- ⬜ `cargo nextest run --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --check` pass once, here
- ⬜ htn-eval-clean, on its own branch: `phase6-run2/experiment.toml`, `candler-plugin.toml`, `.claude/skills/htn-creator-workspace/candler-plugin/import/htn-results-rules.toml` (its `[treatment]` block moves to a `[[reference]]` row at `skills.htn-creator`), `tests/test_guard_agent_environment.py` and the two comments are in the reference form, and `uv run pytest` there passes against the campaign's binary; its roadmap and report text is marked stale, not rewritten
- ⬜ The campaign branch is rebased onto `origin/main`; the PR description is drafted (title `merge(schemas): configure agents by reference, record treatments`, body from outside, naming no one) and the PR is opened only on Eliott's go
**References**: the campaign README (Success Gates and Gotchas); every leaf report under `__reports__/treatment-record/leaves/`; CONTRIBUTING.md §Branches and integration; the consumer at `/Users/hacker/Documents/tmp/claude-worktrees/mcp-python-ingestion/htn-eval-clean`
**Reuses**: the existing contract-page and schema bless switches; the golden guards as they are; the consumer's own tests
**Removes**: C1 and C2; the inventory; any ignore left by mistake (reported to the leaf that owns it, not fixed silently); the text-only path by which the store hands a schema tag error to `analyze`
**Verifier**: none: CI on the PR and the consumer's run are the evidence; the coordinator reads the leaf report

Scope boundary: test deletions, the inventory, a contract page re-bless only if drift is found, the consumer's branch, and (amended at the depth 6 gate) the store's read of a manifest in `crates/candler-core/src/store/` with the smallest public way for `candler-schemas` to hand back its schema tag error, in its own `candler-schemas` commit. The leaf report carries the campaign's not-covered list: `candler resolve` prints the first tuple's values only; a `ref:` entry found only in a plug-in fragment explains nothing; a reference with no commit is compared by tag; a rule's `resolved` leaf is owned by the rule alone. A failure that needs production code goes back to the leaf that owns the file, through the coordinator.

## Step 1: Close the transient tests
**Goal**: Nothing written only for the campaign is left.
**Implementation Logic**:
Delete C1 and C2. Run the two `git grep` checks of gates 1 and 3; anything they print goes to the coordinator with the owning leaf's name. Tick each inventory row against the tip: read its file at the named symbols (colgrep `search` scoped to the worktree) and write beside it the symbol or line that shows the site migrated or gone; a row that cannot be ticked goes to the coordinator with its owner. Then delete the inventory in its own commit.
**Deliverables**: C1 and C2 removed; the inventory ticked, then deleted
**Consistency Checks**: `git grep -n 'confirm_\|red until treatment-record' -- crates python` and the retired-names sweep print nothing (expected: PASS)
**Commit**: `test(analysis): drop the campaign's confirm rows and inventory`

## Step 2: Refuse an old store with its code
**Goal**: G10 is refused with `format.schema_tag_mismatch`, not only with its message.
**Implementation Logic**:
`Store::read_manifest` turns every parse error into `StoreError::Parse { detail: String }`, so the schemas crate's `SchemaTagError` (`pub(crate)`, raised inside deserialisation) is lost as text. Read the manifest's `schema` field before the full parse, through one public check in `candler-schemas` that returns the tag error typed, and carry it in the store's existing `StoreError::Format` arm, whose refusal already answers with the wrapped error's code. No new error variant unless the existing arms cannot hold it; no code match on message text. Extend G10 to assert the code.
**Deliverables**: the public tag check; `read_manifest` returning the typed error; G10 asserting the code and the path
**Consistency Checks**: `cargo nextest run -p candler-schemas`; `cargo nextest run -p candler-core -E 'test(/store::/)'`; `cargo nextest run -p candler -E 'test(/^guard_analyze::/)'` (expected: PASS)
**Commits**: `feat(schemas): hand back a document's schema tag error`; `fix(store): refuse an old manifest with its schema tag code`

## Step 3: Golden guards, contract pages and the full gates
**Goal**: The campaign holds on the whole workspace and on the golden corpus.
**Implementation Logic**:
Run `guard_golden_design`, then the golden corpus once in the background, and compare its numbers with those quoted in `guards_v0.md` for the base. Check that the contract pages show no drift; if they do, find the leaf that missed its bless and re-bless here. Run the full workspace gates once.
**Deliverables**: the numbers in the leaf report; a re-blessed page only if drift was found
**Consistency Checks**: the gates 4 to 6 commands (expected: PASS)
**Commit**: `reports(analysis): confirm the golden numbers on the treatment record`

## Step 4: Migrate the consumer, report and hand over
**Goal**: The first external consumer runs on the new form, and the campaign is ready for its PR.
**Implementation Logic**:
In htn-eval-clean, on a branch of its own and under its own commit rules, rewrite the files of gate 6 into the reference form and the import rules into `[[reference]]`. Build the campaign's binary, run `uv run pytest`, and mark its roadmap and report text that names the old form as stale. Write the leaf report: what was deleted, the golden numbers, the gates, the consumer branch and its run, and the spend per leaf measured from the transcripts. Rebase the campaign branch onto `origin/main` and draft the PR description. Wait for Eliott's go before opening the PR.
**Deliverables**: the consumer branch; `__reports__/treatment-record/leaves/integration_v0.md`; the PR description in the coordinator's scratch subdirectory
**Consistency Checks**: `uv run pytest` in htn-eval-clean against the campaign's binary, and `git merge-base --is-ancestor origin/main feat/treatment-record` succeeds (expected: PASS)
**Commit**: `reports(schemas): close the configuration-by-reference campaign`
