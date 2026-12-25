# Resolve operation

**Goal**: `resolve` returns `resolution-report/1`, from the core, with the values or the failures
**Estimate**: Sonnet, $3 with its review, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [ ] `../experiment_request.md` and `../../../operation_contract.md` are `done`
- [ ] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` `resolve` prints `resolution-report/1`; on the base the document has no tag. It still exits 2 on failures, and `--format text` prints what it printed
- ⬜ `[run]` `guard_cli_observe` passes, only its assertions on the untagged document edited
- ⬜ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ⬜ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ⬜ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ⬜ `[static]` It sits in its fixed home: the strings in `ops/resolve.rs`; plugin-directory failures beside `resolve::config`; the failures document in the record. `ops/` holds no logic, and no general-purpose module appears
- ⬜ `[static]` The next agent can build on it: `job_launch`, by the same agent, reuses the way a request becomes a resolution; what they need is there, and the report names what to call
**References**: [Campaign](../../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Operation API](../../../../../__design__/architecture.md) — preflight and value sources; [CONTRIBUTING §Bumps](../../../../../CONTRIBUTING.md) — the `!` and its migration text

## Step 1: Name the verb that failed
**Goal**: A failure of `resolve` says `resolve`.
**Implementation Logic**:
`foreground` and `json_of` take the verb from their caller; today both say `run`, so `resolve` reports that `run` failed.
**Deliverables**: `crates/candler-core/src/resolve/foreground.rs`, `crates/candler-core/src/experiment/request.rs`
**Consistency Checks**: `! git grep -nE 'failed\("run"' -- crates/candler-core/src/resolve crates/candler-core/src/experiment` (expected: PASS)
**Commit**: `fix(resolve): name resolve in its own failures`

## Step 2: Move the operation
**Goal**: Values and failures come from the core; the output is still today's.
**Implementation Logic**:
The binary's own failure type goes; the record's `ResolutionFailure` replaces it. `render_failures`, `plugin_dir_failures` and the run of the resolver move; text rendering stays. `resolve` returns an `Outcome`. The first problem reported today stays the first.
**Deliverables**: `crates/candler-core/src/ops/resolve.rs` (`resolve`)
**Consistency Checks**: `! git grep -nE 'fn (plugin_dir_failures|render_failures)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_cli_observe::o1_/)'` (expected: PASS)
**Commit**: `refactor(resolve): resolve a request in the core`

## Step 3: Print the record
**Goal**: The document says what it is.
**Implementation Logic**:
The verb prints `resolution-report/1`. The body states the migration: the same values under the record, or `--format text`.
**Deliverables**: `crates/candler/src/commands/resolve.rs`, `crates/candler/tests/it/guard_op_parity.rs` (`resolve_prints_the_record_of_the_operation`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::resolve/)'` (expected: PASS)
**Commit**: `feat(cli)!: print resolution-report/1 from resolve`
