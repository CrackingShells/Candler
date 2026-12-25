# Ingest and experiments

**Goal**: A library caller ingests traces or a results folder, and lists experiment files with their stored runs
**Estimate**: Sonnet, $3 with its review, cap $6. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [ ] `../experiment_request.md` and `../stored_results.md` are `done`
- [ ] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` `guard_ingest`, `guard_cli_refusal` and the `o2_ls_` guards pass with their files unedited, the `import` alias included
- ⬜ `[run]` The JSON of `ingest` and `ls` equals the operation's record
- ⬜ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ⬜ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ⬜ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ⬜ `[static]` It sits in its fixed home: the rules file in `candler_core::import::rules`; the walk and run matching in `experiment`. `ops/` holds no logic, and no general-purpose module appears
- ⬜ `[static]` The next agent can build on it: `api_boundary` finds no reader of a rules file or of the store in the binary; what they need is there, and the report names what to call
**References**: [Campaign](../../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §CLI surface over the jobs](../../../../../__design__/architecture.md) — `ingest` and `ls`; [Architecture §Operation API](../../../../../__design__/architecture.md) — `ingest` runs in the caller

## Step 1: Move the rules file
**Goal**: Rules are parsed and refused in the core.
**Implementation Logic**:
`RulesFile`, its sections, `load_rules` and `rules_from` move beside the import rules, refusals included.
**Deliverables**: `crates/candler-core/src/import/rules.rs`
**Consistency Checks**: `! git grep -nE 'struct RulesFile|fn load_rules' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_ingest::i1_a_rules_file/)'` (expected: PASS)
**Commit**: `refactor(importer): read the rules file in the core`

## Step 2: Move ingest
**Goal**: Both input shapes go through one operation.
**Implementation Logic**:
`check_reader`, `run_folders` and `run_traces` move; the hidden `import` alias stays in the binary.
**Deliverables**: `crates/candler-core/src/ops/ingest.rs` (`ingest`), `crates/candler/tests/it/guard_op_parity.rs`
**Consistency Checks**: `! git grep -nE 'fn (check_reader|run_folders|run_traces)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_(ingest|op_parity)::i/)'` (expected: PASS)
**Commit**: `refactor(importer): ingest from the core`

## Step 3: Move the experiment listing
**Goal**: `ls` prints the list the core built.
**Implementation Logic**:
`list_roots`, `walk`, `stored_runs`, `matching_runs` and `list_files` move; `ls` still never scans the working directory. Line text stays.
**Deliverables**: `crates/candler-core/src/ops/list_experiments.rs` (`list_experiments`), `crates/candler/tests/it/guard_op_parity.rs`
**Consistency Checks**: `! git grep -nE 'fn (list_roots|stored_runs|matching_runs|list_files)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_op_parity::ls/)'` (expected: PASS)
**Commit**: `refactor(api): list the experiments from the core`
