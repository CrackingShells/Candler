# Operation contract

**Goal**: The four missing records exist on the schemas line, and `candler-core` owns the one error and the refusals every surface answers with
**Estimate**: Sonnet, $6 with its review, cap $12. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the lead removes it at the merge.
**Pre-conditions**:
- [x] `[cmd]` `git merge-base --is-ancestor refactor/m7b-operation-layer HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` The four records have a generated schema file each, and every schema file that existed is unchanged (`git diff --stat` in the report)
- ✅ `[run]` `guard_cli_refusal` and `guard_cli_surface` pass with their files unedited: same codes, texts, file and pointer
- ✅ `[static]` `docs/contract/codes.toml` keeps every code and text; only the section and `enum` of the 15 moved rows, the names that follow the rename to `OpError`, and one row for its failed-job variant differ
- ✅ `[static]` The binary's `refusal.rs` imports no verb, and no downcast finds a failed job
- ✅ `[static]` Nothing is duplicated: for each new item in the diff, the report gives the search that shows no equivalent existed
- ✅ `[static]` Nothing is left over: the old items are gone, with no forwarding wrapper, unused item or type of one trivial use, and each commit is a finished step with no fix-up of an earlier one
- ✅ `[static]` Nothing got slower: no added pass over the store, the log or the process table, and no new blocking call in async code
- ✅ `[static]` It sits in its fixed home: `ops::OpError` and the operations' refusals in `candler_core::ops`; the catalogue stays the one in `candler_core::refusal`. `ops/` holds no logic, and no general-purpose module appears
- ✅ `[static]` The next agent can build on it: every later leaf returns `OpError`; `resolve_operation`, `job_stopping`, `job_launch` and `evaluate_operation` fill the four records; what they need is there, and the report names what to call
**References**: [Campaign](README.md) — the homes table, the text every implementer is told, the common step contract; [Architecture §Refusals](../../__design__/architecture.md) — code, side, path and the registry; [CONTRIBUTING §Schema line](../../CONTRIBUTING.md) — a releasing schemas commit touches no other crate

## Step 1: Add the four records
**Goal**: A consumer can parse what `run`, `kill`, `resolve` and `evaluate` answer.
**Implementation Logic**:
In the shape of the records in `listing.rs` (tag, constructor, doc comments). `JobStarted`: the job id. `KillReport`: one row per job, with its outcome or why it was not stopped. `ResolutionReport`: the values or the failures, as today's untagged documents hold them. `EvaluateReport`: today's fields plus the job id. Read what the four verbs print today before fixing a field. Extend the root table of the schema README and the design's list of the `schemas@` line. Output records have no contract page, as `job-list/1` has none.
**Deliverables**: `crates/candler-schemas/src/listing.rs` (`JobStarted`, `KillReport`, `ResolutionReport`, `EvaluateReport`), `crates/candler-schemas/schema/{job-started,kill-report,resolution-report,evaluate-report}.schema.json`, the schema `README.md`, `__design__/architecture.md`
**Consistency Checks**: `RUSTC_WRAPPER=sccache cargo nextest run -p candler-schemas && test -f crates/candler-schemas/schema/kill-report.schema.json` (expected: PASS)
**Commit**: `feat(schemas): give run, kill, resolve and evaluate a record`

## Step 2: Untie the refusals from the verbs
**Goal**: `refusal.rs` can move without a verb.
**Implementation Logic**:
The accepted-forms text (`FORMS`, in `inspect.rs`) and the failed job's refusal (`JobRefusal`, in `evaluate.rs`) move beside the refusals. No text changes.
**Deliverables**: `crates/candler/src/commands/refusal.rs` (`FORMS`, `JobRefusal`)
**Consistency Checks**: `! git grep -nE 'super::(inspect|evaluate)|commands::(inspect|evaluate)' -- crates/candler/src/commands/refusal.rs` (expected: PASS)
**Commit**: `refactor(api): keep the refusals free of the verbs`

## Step 3: Move the error
**Goal**: One error serves every operation.
**Implementation Logic**:
`CliError` and `Carried` move whole and become `ops::OpError`: same variants, texts and `refusal/1` record. A failed job is a variant, not a downcast. The five local `failed` wrappers go; callers use `OpError::failed`. The binary keeps the exit code and the rendering. Library docs of the module start here.
**Deliverables**: `crates/candler-core/src/ops/mod.rs`, `crates/candler-core/src/ops/error.rs` (`OpError`, `Carried`), `crates/candler-core/src/lib.rs`
**Consistency Checks**: `! git grep -nE 'enum CliError|fn failed(_here)?\(' -- crates/candler/src` (expected: PASS)
**Commit**: `refactor(api): let the core own the one error of the operations`

## Step 4: Move the refusals
**Goal**: The core's catalogue answers for every operation.
**Implementation Logic**:
The 15 refusals that are not about the command line move with the field-path helpers and `FieldLocation`. `KillNotConfirmed` and `UsageInvalid` stay in the binary with a two-row table, and `contract_pages/refusals.rs` keeps reading it. Regenerate the contract pages.
**Deliverables**: `crates/candler-core/src/ops/refusal.rs`, `crates/candler/src/commands/refusal.rs` (two variants), `docs/contract/codes.toml`
**Consistency Checks**: `! git grep -nE 'enum FieldLocation|fn unknown_path_pointer' -- crates/candler/src && RUSTC_WRAPPER=sccache cargo nextest run -p candler -E 'test(/^(guard_cli_refusal|contract_pages)::/)'` (expected: PASS)
**Commit**: `refactor(api): let the core own the refusals of the operations`
