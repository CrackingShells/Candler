# API boundary

**Goal**: The binary holds arguments, rendering and exit codes only, and a verb that bypasses the API fails a guard
**Estimate**: Sonnet, $5 with its review, cap $10. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [x] `../evaluate_operation.md` is `done`
- [x] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` `guard_api_only` passes, and one bypass of each kind (a core path outside the allowed list, a tagged record built in the binary, `json!`, an unused allowed entry) turns it red on a scratch branch; the report quotes each red
- ✅ `[run]` The same bad request gives the same `refusal/1` from the core and from the verb, file and pointer included
- ✅ `[run]` `cargo doc` with `-D warnings` shows each operation with its input, record, errors and a call
- ✅ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ✅ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ✅ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ✅ `[static]` It sits in its fixed home: the guard in `crates/candler/tests/it/guard_api_only.rs`, parsing with `syn` as `support/contract_pages/` does. `ops/` holds no logic, and no general-purpose module appears
- ✅ `[static]` The next agent can build on it: `public_surface` reads the guard's list of allowed types to know what stays `pub`; M7d builds on the documented operations; what they need is there, and the report names what to call
**References**: [Campaign](../../../../../README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Operation API](../../../../../../../__design__/architecture.md) — the table to bring up to date; [Architecture §Layer responsibilities](../../../../../../../__design__/architecture.md) — thin surfaces

## Step 1: Remove the leftovers
**Goal**: No verb does more than parse, call and print.
**Implementation Logic**:
Read each file of the binary against the campaign's boundary. What is left of moved code goes; nothing new is added to replace it.
**Deliverables**: `crates/candler/src/commands/`
**Consistency Checks**: `! git grep -nE 'json!\(' -- crates/candler/src/commands` (expected: PASS)
**Commit**: `refactor(cli): leave the verbs arguments and rendering only`

## Step 2: Guard the boundary
**Goal**: A later verb cannot bypass the API unseen.
**Implementation Logic**:
The guard rejects any `candler_core` path outside `ops`, `refusal` and an exact list of types that operation signatures name (an unused entry fails), a tagged record built in the binary except the `refusal/1` of a command line clap rejects, and `json!`. It cannot tell a direct read of the store from a legitimate file read; the closing review looks for that. Add the refusal parity test.
**Deliverables**: `crates/candler/tests/it/guard_api_only.rs`, `crates/candler/tests/it/guard_op_parity.rs` (`a_bad_request_is_refused_alike`)
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^guard_api_only::|a_bad_request_is_refused_alike/)'` (expected: PASS)
**Commit**: `test(cli): fail a verb that bypasses the API`

## Step 3: Describe the operations in the design
**Goal**: The design's tables say what is built.
**Implementation Logic**:
The operation table, the CLI table (`run`, `kill`, `resolve`, `evaluate`) and what a library user calls.
**Deliverables**: `__design__/architecture.md` (§Operation API, §CLI surface over the jobs)
**Consistency Checks**: `git grep -n 'job-started/1' -- __design__/architecture.md` (expected: PASS)
**Commit**: `docs(design): describe the operations every surface calls`

## Step 4: Document each operation as a call
**Goal**: A library user finds each operation with an example.
**Implementation Logic**:
The module docs of `ops` and each operation show a call that compiles; the READMEs of both crates point to them.
**Deliverables**: `crates/candler-core/src/ops/`, `crates/candler-core/README.md`, `crates/candler/README.md`
**Consistency Checks**: `RUSTC_WRAPPER=sccache RUSTDOCFLAGS='-D warnings' cargo doc -p candler-core -p candler --no-deps && git grep -n 'ops' -- crates/candler-core/README.md` (expected: PASS)
**Commit**: `docs(library): show a call for each operation`
