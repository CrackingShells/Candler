# Needs refusal code

**Goal**: A request the engine refuses carries its `refusal/1` record, with its code, side and pointer, in `EvaluateReport` and in the report document, so that on a run with no trace kind B carries `evaluation.run_part_missing` and no consumer parses error text (amendment A1)
**Estimate**: Sonnet, $2, cap $4. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use `CARGO_TARGET_DIR=/Users/hacker/Documents/tmp/claude-worktrees/Candler/m6-gaps-target/needs_refusal_code`; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor fix/m6-gaps HEAD` succeeds
**Success Gates**:
- ⬜ The probe's answer is recorded: where the one record builder lives so that the engine can call it without `evaluation` importing from `jobs`, and whether a refused request can reach `Fault` with its typed error intact on every path that fails a request
- ⬜ `guard_engine::a_kinds_refusal_ignores_the_kinds_beside_it` asserts that only B's request fails and that its failure carries a record with code `evaluation.run_part_missing`, in `EvaluateReport` and in `to_document()`; it is red on the base with the message in the leaf report, and green on the tip
- ⬜ Every failed request carries a record: one whose error holds no code carries the fallback `candler.internal` with its message, never no record; a guard that exists for a failure with no code is extended to say so, or the leaf report names why none is needed
- ⬜ `EvaluateReport` and `to_document()` hold one producer for the record: the builder `jobs/<id>/refusal.json` uses, moved if the probe says so, with no second builder; a failure holds its request id and its record only, its text being the record's `message`, so no reason text is stored beside it
- ⬜ The fix commit is `fix(evaluation)!` and its body gives the migration of the public `failed_requests` field; every caller in the workspace is migrated, and `guard_cli_evaluate`'s `e1_`/`e4_` guards and `print_report` read the new shape
- ⬜ The doc comment of `EvaluateReport` and of `to_document`, `__design__/architecture.md` where it states the report's keys, and any contract page that lists them say the same, each at its one source
- ⬜ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass, and `git grep -n confirm_ -- crates python` prints nothing
**References**: [the gap report](../../__reports__/m6_gaps/01-gap_refusal_code_v0.md) — the problem, its evidence and the proposed solution. Code:
- `crates/candler-core/src/evaluation/engine/run.rs`: `Fault` (`request`, `message`), `Fault::new`, `send` (where `assemble`'s typed error becomes `Fault::new(error.to_string())`), every other place a `Fault` is made;
- `crates/candler-core/src/evaluation/engine/mod.rs`: `EvaluateReport::failed_requests`, `to_document`, `evaluate_reporting`;
- `crates/candler-core/src/jobs/runtime/refusal.rs`: `record_of`, `write_refusal`, `end_job`; `crates/candler-core/src/refusal.rs` (or its module): `find`; `crates/candler-schemas/src/refusal.rs`: `RefusalRecord`;
- `crates/candler/src/commands/evaluate.rs`: `print_report`; `crates/candler/tests/it/guard_cli_evaluate.rs`: `e1_evaluate_prints_the_job_id_on_stderr_and_the_report_on_stdout`, `e4_evaluate_with_no_plugin_option_grades_exactly_the_runs_just_run`;
- `crates/candler-core/tests/it/guard_engine.rs`: `a_kinds_refusal_ignores_the_kinds_beside_it`, `rig_of`; fixtures `suite_needs_alone.toml`, `suite_needs_beside.toml`.

Scope boundary: no change to batching, stages, `send`'s context or the wire; no `schemas@` change (the record type exists and the report document has no schema). Owned: `crates/candler-core/src/evaluation/**`, `crates/candler-core/src/refusal*` and `crates/candler-core/src/jobs/runtime/refusal.rs` only if the builder moves, `crates/candler/src/commands/evaluate.rs`, the tests that build or read `failed_requests`, and the docs named in the gates.

## Step 1: Probe and guard on the base
**Goal**: Know where the builder goes, and see the guard red on the base.
**Implementation Logic**:
Probe. Questions: can `evaluation::engine` call `jobs::runtime::refusal::record_of` without making evaluation depend on jobs, or does the builder belong beside `crate::refusal::find`? Does every path that fails a request (`send`'s assemble error, a client error, a cancel or a timeout, a bad reply) still hold its typed error where the `Fault` is made? Read them with colgrep. Decision: if the builder can sit beside `find` and every path holds its error, go on; if a path has already lost its type, it carries the fallback record and the report names it; if the move would touch more than the two refusal modules, stop and tell the lead.

Strengthen `a_kinds_refusal_ignores_the_kinds_beside_it`: B's failure carries a record whose code is `evaluation.run_part_missing`, read from `EvaluateReport` and from `to_document()`. The expected code is written by hand. Run it on the base and record the failing message (the base cannot compile against a field that does not exist; write the assertion against `to_document()`'s JSON so the base build runs and fails on the missing key).
**Deliverables**: `crates/candler-core/tests/it/guard_engine.rs` (`a_kinds_refusal_ignores_the_kinds_beside_it`); `__reports__/m6_gaps/leaves/needs_refusal_code_v0.md` (probe answer, base message)
**Consistency Checks**: the guard on the base (expected: FAIL)
**Commit**: `test(evaluation): state that a refused request carries its code`

## Step 2: Carry the record
**Goal**: The guard passes on the tip, with one record builder.
**Implementation Logic**:
Move the builder if the probe says so, with `jobs/runtime/refusal.rs` calling it from its new place. `Fault` keeps the record built from the typed error where the fault is made; a fault with no typed error gets the fallback record. `EvaluateReport::failed_requests` carries, for each failure, a `#[non_exhaustive]` `FailedRequest` of the request id and the record; `to_document()` writes `{request, refusal}`, and the old `reason` text is the record's `message` (decided at joint 1: a second copy of the text would be state a consumer must reconcile). Migrate every caller: `print_report`, the CLI guards, test support. The commit body names the migration of the public field.
**Deliverables**: `crates/candler-core/src/evaluation/engine/{run.rs,mod.rs}`; the builder's module; `crates/candler/src/commands/evaluate.rs`; the migrated tests
**Consistency Checks**: the guard of step 1, then `cargo nextest run --workspace` (expected: PASS)
**Commit**: `fix(evaluation)!: carry a refused request's code in the report`

## Step 3: Say what a failure carries
**Goal**: The docs say a failed request carries its refusal record.
**Implementation Logic**:
Update the doc comments of `EvaluateReport` and `to_document`, the sentence of `__design__/architecture.md` that names the report's keys, and any contract page that lists them, each at its source; regenerate a contract page only if one changed, with the command in CONTRIBUTING.md §Contract pages.
**Deliverables**: the doc comments; `__design__/architecture.md`; any contract page found by colgrep
**Consistency Checks**: `cargo nextest run -p candler -E 'test(/^contract_pages::/)'` without the bless variable (expected: PASS)
**Commit**: `docs(evaluation): say a failed request carries its refusal`

## Step 4: Bite and verify
**Goal**: The guard goes red under its bite, and nothing is left behind.
**Implementation Logic**:
On a scratch branch, build every fault's record as the fallback (drop the typed error) and see the guard go red; record the message. Delete every `confirm_` test. Write the leaf report: probe answer, base message, bite message, the callers migrated.
**Deliverables**: `__reports__/m6_gaps/leaves/needs_refusal_code_v0.md` (complete)
**Consistency Checks**: `git grep -n confirm_ -- crates python` prints nothing (expected: PASS)
**Commit**: `reports(evaluation): close the needs refusal code`
