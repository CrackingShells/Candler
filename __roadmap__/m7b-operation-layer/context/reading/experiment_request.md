# Experiment request

**Goal**: An experiment file and its overrides are read and checked once, in the core, for every verb
**Estimate**: Sonnet, $5 with its review, cap $10. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [x] `../caller_context.md` is `done`
- [x] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` `guard_cli_run`, `guard_cli_refusal` and `guard_analyze` pass with their files unedited: each verb keeps its refusal, and the first problem reported stays the first
- ✅ `[static]` One reader of an experiment file and one `--set` parser; `preflight.rs` is gone
- ✅ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ✅ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ✅ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ✅ `[static]` It sits in its fixed home: the reader and its checks in `candler_core::experiment`; `parse_field` in the binary. `ops/` holds no logic, and no general-purpose module appears
- ✅ `[static]` The next agent can build on it: `resolve_operation`, `job_launch` and `ingest_and_experiments` call the reader and the request settings; what they need is there, and the report names what to call
**References**: [Campaign](../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Experiment file](../../../../__design__/architecture.md) — tables, paths and references; [Architecture §Refusals](../../../../__design__/architecture.md) — file and pointer of a refusal

## Step 1: One reader
**Goal**: The four readers are one.
**Implementation Logic**:
`run`, `resolve`, `analyze` and `ls` read through one function of `experiment`; each caller maps its error to the refusal it gives today. The two `parse_field` become one, in the binary.
**Deliverables**: `crates/candler-core/src/experiment/mod.rs` (the reader), `crates/candler/src/commands/mod.rs` (`parse_field`)
**Consistency Checks**: `! git grep -nE 'fn read_experiment' -- crates/candler/src && test $(git grep -hE 'fn parse_field' -- crates/candler/src | wc -l) -eq 1` (expected: PASS)
**Commit**: `refactor(experiment): read an experiment file in one place`

## Step 2: Move the field checks
**Goal**: Factor, key, path and environment checks run in the core in today's order.
**Implementation Logic**:
`check_factors`, `check_request_key`, `check_known`, `check_file_paths`, `check_set_paths`, `check_env_source` and their pointer helper move, order included.
**Deliverables**: `crates/candler-core/src/experiment` (the checks)
**Consistency Checks**: `! git grep -nE 'fn check_(factors|request_key|known|file_paths|set_paths|env_source)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_cli_refusal::/)'` (expected: PASS)
**Commit**: `refactor(experiment): check the fields of a request in the core`

## Step 3: Move the request settings and the harness
**Goal**: `preflight.rs` is gone.
**Implementation Logic**:
`request_settings`, `requested_harness`, `compose_resolver` and `Foreground` move with the three unit tests.
**Deliverables**: `crates/candler-core/src/experiment` (`request_settings`, `requested_harness`)
**Consistency Checks**: `test ! -e crates/candler/src/commands/preflight.rs && RUSTC_WRAPPER=sccache cargo nextest run -p candler-core -E 'test(/env_has_one_source|env_is_a_value_only|a_set_reference_and_a_file_reference/)'` (expected: PASS)
**Commit**: `refactor(experiment): compose a request in the core`
