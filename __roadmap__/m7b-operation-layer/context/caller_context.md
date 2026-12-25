# Caller context

**Goal**: What a caller supplies reaches the core through one value, and `inspect` is the first whole operation the later ones copy in shape
**Estimate**: Sonnet, $5 with its review, cap $10. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [ ] `../operation_contract.md` is `done`
- [ ] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` `guard_inspect`, `guard_registry` and `guard_cli_surface` pass with their files unedited
- ⬜ `[run]` The record `inspect` prints equals the one the operation returns on the same store; that parity test does not compile on the base
- ⬜ `[static]` `common.rs` holds only `StderrSink`
- ⬜ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ⬜ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ⬜ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ⬜ `[static]` It sits in its fixed home: `Context` and `Outcome` in `ops`; the outcome selection beside `evaluation::selection::select`; the evaluator lookup beside `analysis::report::choose_evaluator`; the sink that discards beside `EventSink`; the store and configuration lookups with `resolve::config` and `store`. `ops/` holds no logic, and no general-purpose module appears
- ⬜ `[static]` The next agent can build on it: every operation takes a `Context`; `Outcome` serves `list_jobs`, `kill`, `resolve` and `evaluate`; the parity file gains one test per verb; what they need is there, and the report names what to call
**References**: [Campaign](../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Operation API](../../../__design__/architecture.md) — resolution order and the store root; [Architecture §What a crate exposes](../../../__design__/architecture.md) — clause C4 for the types a signature names

## Step 1: Hand over the drivers
**Goal**: The core holds the registry type; the binary lists the two drivers.
**Implementation Logic**:
`Registry` of `drivers.rs` moves with its methods as `Harnesses`, since the core already has a `Registry`. It moves beside the driver traits' use in the core, not into `ops`.
**Deliverables**: `crates/candler-core/src` (`Harnesses`), `crates/candler/src/drivers.rs` (the list)
**Consistency Checks**: `! git grep -nE 'pub struct Registry' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_registry::/)'` (expected: PASS)
**Commit**: `refactor(api): let the caller hand its harness drivers to the core`

## Step 2: Introduce Context and Outcome
**Goal**: One value carries what the caller supplies, and a record can come with a failure.
**Implementation Logic**:
`Context`: working directory, explicit store path, `Harnesses`, the executable that answers `supervise --job <id>`, `EvalInfra`, event sink. Its docs say that the core also reads the process environment for Docker, configuration, gateway and git. `Outcome<T>`: a record and an optional `OpError`. The two `Silent` sinks of the binary and `NullSink` of `controls.rs` become one type beside `EventSink`.
**Deliverables**: `crates/candler-core/src/ops/context.rs` (`Context`, `Outcome`), `crates/candler-core/src/supervise/mod.rs` (the sink)
**Consistency Checks**: `! git grep -nE 'struct (Silent|NullSink)' -- crates/candler/src crates/candler-core/src/jobs` (expected: PASS)
**Commit**: `refactor(api): carry what a caller supplies in one value`

## Step 3: Move the shared lookups
**Goal**: Store, configuration, selection and evaluator lookups have one home each.
**Implementation Logic**:
Each function of `common.rs` goes to the home the campaign table fixes. No `common` module appears in the core.
**Deliverables**: `crates/candler-core/src/evaluation/selection/select.rs`, `crates/candler-core/src/analysis/report.rs`, `crates/candler-core/src/ops/context.rs`, `crates/candler/src/commands/common.rs` (`StderrSink`)
**Consistency Checks**: `! git grep -nE 'fn (load_config|plain_resolver|store_root|open_store|read_selection|evaluator_of)' -- crates/candler/src` (expected: PASS)
**Commit**: `refactor(api): give each shared lookup of the verbs its home`

## Step 4: Move inspect
**Goal**: `inspect` is parse, call, print.
**Implementation Logic**:
Target lookup, the run and job records and the transcript lines move; text rendering stays. The transcript returns raw lines, since it is no record. Start `guard_op_parity.rs`: the CLI's JSON equals the operation's record, ids and times normalised. Do not improve how `inspect <job>` finds its runs: measure it for the follow-up list.
**Deliverables**: `crates/candler-core/src/ops/inspect.rs` (`inspect`, `transcript`), `crates/candler/tests/it/guard_op_parity.rs` (`inspect_prints_the_record_of_the_operation`)
**Consistency Checks**: `! git grep -nE 'fn (render_run|render_job|resolve_target)' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_(op_parity|inspect)::/)'` (expected: PASS)
**Commit**: `refactor(api): build what inspect prints in the core`
