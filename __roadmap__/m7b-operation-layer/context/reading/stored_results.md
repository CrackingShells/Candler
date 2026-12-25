# Stored results

**Goal**: `show`, `rates`, `diff` and `analyze` are operations a library caller runs on a store
**Estimate**: Sonnet, $3 with its review, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [x] `../caller_context.md` is `done`
- [x] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` `guard_cli`, `guard_analyze`, `guard_analyze_golden` and `guard_cli_surface` pass with their files unedited
- ✅ `[run]` For each of the four, the verb's JSON equals the operation's record; `diff` still exits 1 on a change
- ✅ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ✅ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ✅ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ✅ `[static]` It sits in its fixed home: record building beside `evaluation::selection` and `analysis::report`; CSV, TOML and text in the binary. `ops/` holds no logic, and no general-purpose module appears
- ✅ `[static]` The next agent can build on it: `ingest_and_experiments` follows the same shape; `api_boundary` finds no builder of these records in the binary; what they need is there, and the report names what to call
**References**: [Campaign](../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Operation API](../../../../__design__/architecture.md) — `analyze`, `show` and `diff`; [Architecture §Analysis statistics](../../../../__design__/architecture.md) — what the report holds

## Step 1: Move show and rates
**Goal**: `show` and its rates are built in the core.
**Implementation Logic**:
The two records come from the core; JSON, TOML and text stay as they are.
**Deliverables**: `crates/candler-core/src/ops/show.rs` (`show`, `rates`), `crates/candler/tests/it/guard_op_parity.rs`
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::(show|rates)/)'` (expected: PASS)
**Commit**: `refactor(analysis): build what show prints in the core`

## Step 2: Move diff
**Goal**: The record and the equivalence file are handled in the core.
**Implementation Logic**:
`record_of` and the equivalence file move; the binary keeps the exit 1 on a change.
**Deliverables**: `crates/candler-core/src/ops/diff.rs` (`diff`), `crates/candler/tests/it/guard_op_parity.rs`
**Consistency Checks**: `! git grep -nE 'fn record_of' -- crates/candler/src/commands/diff.rs && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::diff/)'` (expected: PASS)
**Commit**: `refactor(analysis): build what diff prints in the core`

## Step 3: Move analyze
**Goal**: The analysis report is built in the core.
**Implementation Logic**:
Loading the runs, the experiment's treatments and the report move; CSV and text rendering stay. The experiment file is read by today's reader; `experiment_request` replaces it, and the lead settles that at the merge.
**Deliverables**: `crates/candler-core/src/ops/analyze.rs` (`analyze`), `crates/candler/tests/it/guard_op_parity.rs`
**Consistency Checks**: `! git grep -nE 'fn experiment_treatments' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::analyze/)'` (expected: PASS)
**Commit**: `refactor(analysis): build what analyze prints in the core`
