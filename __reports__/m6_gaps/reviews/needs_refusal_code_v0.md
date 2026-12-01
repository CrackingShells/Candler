# Review: needs refusal code (v0)

Branch `fix/needs-refusal-code` against `fix/m6-gaps` (fcba6ebe, 2efdd604, 2eec0b00, a4e7efb6). Verdict: mergeable; no blocking finding. All runs are mine, in the builder's target dir; the branch holds no code change from me. I read the builder's report only after answering the questions.

## Validity

| Question | Answer | Evidence |
|---|---|---|
| Every path that fails a request carries a record | Yes. A typed error carries its code; an untyped one carries the fallback `candler.internal` with its message. | Every `Fault` is made by `Fault::new` (fallback) or `Fault::of` (`record_of`), and `Fault` holds no text field now (run.rs `Fault`). `Fault::of` is used for: assemble and materialise (`send`), the client error (`send`), the publish error (`publish`), the outcome error (`attempt`'s `fail`), `write::not_applicable` (`core_only`). `Fault::new` is used only where the source was already text on the base: cancel, missing evaluator, missing dependency, wrong expectation id, marker, directory creation, `empty_digest`, the blocking join error. |
| A path that had a typed error loses it | No. | Diff: each place that did `error.to_string()` now calls `Fault::of(&error)`; none goes the other way. The strings left were strings on the base. The blocking closure now returns `Fault`, so `assemble`'s `ContextError` keeps its code. |
| One builder, same record in `EvaluateReport`, `to_document()` and `refusal.json` | Yes. | `crate::refusal::record_of` is the only builder (moved from `jobs::runtime::refusal`); `fallback` is its fallback arm, shared with `Fault::new`. `end_job`/`write_refusal` and `orchestrate`, `session`, `evaluate` import it from there. `to_document()` serialises `FailedRequest.refusal` as is, so report and document cannot differ. `refusal.json` is written for a job an error ended; a request failure is in `report.json` of a job that completed, so the two files are different events from one builder, not two copies. |
| Guard goes red under its bite | Yes. | Scratch branch, `assemble` fault in `send` back to `Fault::new(error.to_string())`: `a_kinds_refusal_ignores_the_kinds_beside_it` panics at guard_engine.rs:652: `assertion left == right failed: B1's failure carries the code of its refusal: ... code: RefusalCode("candler.internal") ... left: "candler.internal" right: "evaluation.run_part_missing"`. Scratch branch deleted, worktree clean. |
| Print and consumers | `print_report` is untouched and needs no change. | It prints the `report.json` document and counts `failed_requests` by array length (commands/evaluate.rs:289); the CLI guards only compare `failed_requests` to `[]`. No in-workspace reader of the old `reason` key or of `.0`/`.1` is left (`git grep` over crates, python, docs). |

## Develop

- Scope boundary kept. Touched: `evaluation/engine/{mod,run}.rs`, `refusal.rs`, `jobs/runtime/refusal.rs` (builder removed), one-line import edits in `jobs/orchestrate/mod.rs`, `jobs/runtime/{evaluate,session}.rs` (the consequence of the move), the guard and `__design__/architecture.md`. No batching, stage, wire or schema change.
- Spend, measured from the transcript (39 distinct `message.id`; input 84, output 24,561, cache write 153,647, cache read 4,594,348): **$1.32** against the $2 estimate (66 %), under the $4 cap.

## Leave

- One builder, no copy in `jobs` (the `jobs` module keeps `write_refusal`, `end_job` and the file name only). PASS.
- Evaluation depends on jobs as before (`jobs::slots`, already imported on the base); this change adds no edge, and the builder moved the other way, out of `jobs`. PASS.
- State stored twice: no. `reason` is gone; the text is `refusal.message`, the only copy. PASS.
- Docs at source: the `EvaluateReport`/`FailedRequest`/`to_document` doc comments and one paragraph of `architecture.md`; no contract page lists the report keys. PASS.
- `Box<RefusalRecord>` in `Fault`: justified. The record holds a code, side, two optional strings, a message and a causes vector, so it would push `Result<_, Fault>` over clippy's large-error size. `settle` unboxes once. A simpler shape (a record in a `Result` with `Arc`) gains nothing.

## Consume

- Library: `FailedRequest.refusal.code()`; document and `report.json`: `failed_requests[i].refusal.code`; the printed report is the same document. No text parsing anywhere. PASS.
- `#[non_exhaustive]` on `FailedRequest` with public fields: outside callers can read both fields and match with `..`; they cannot build one, which no caller needs. PASS.
- `!` commit body gives the migration (`.0` to `.request`, `.1` to `.refusal.message()`, code `.refusal.code()`, `reason` key gone, `record_of` path moved). Enough for a caller outside the workspace; see F2 for the one piece missing.

## Findings

| # | Sev | Finding | Smallest fix | Blocking |
|---|---|---|---|---|
| F1 | Low | No test reaches the fallback arm for a request failure (run.rs `Fault::new` paths: cancel, missing dependency, wrong expectation id). The gate allows the report to say none is needed, but the fallback is the contract for every untyped failure, and a later change to `Fault::new` would go unseen. | One guard on a stub evaluator answering the wrong expectation id: assert code `candler.internal` and the message. | No |
| F2 | Low | The commit migration names `record_of`'s new path but `record_of` is also still reachable as `jobs::runtime::refusal::record_of` only if re-exported; it is not, so an outside caller of the old path breaks with no deprecation. Per the no-external-users rule this is acceptable, and the `!` body states it. | None. | No |
| F3 | Info | Four sentences of `architecture.md` line 402-405 now run past 100 columns by a few characters (comment-level only). | Rewrap. | No |
| F4 | Info | `empty_digest` and `blocking` still turn their errors into `String` before the `Fault`; they hold no code on the base either, so no regression. | None. | No |

## Runs

- `cargo nextest run --workspace --no-fail-fast` on the tip: **774 tests run: 774 passed (6 slow), 35 skipped** (180 s).
- Bite: the one guard red with the message above; switched back and deleted `scratch/bite-review`.

## Open

- Not run: fmt, clippy, doc, contract-page test (the builder reports them green; the workspace test run is mine).
