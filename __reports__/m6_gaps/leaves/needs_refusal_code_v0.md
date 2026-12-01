# Needs refusal code — Leaf report (v0)

Leaf: `__roadmap__/m6_gaps/needs_refusal_code.md`. Branch `fix/needs-refusal-code`. Status: steps 1 to 4 done.

## Probe: where does the one record builder go, and does every path hold its typed error?

- `jobs` is `cfg(unix)`, `evaluation` is not, so `evaluation::engine` cannot import `jobs::runtime::refusal::record_of`. The builder moves beside `crate::refusal::find` and `jobs/runtime/refusal.rs` calls it from there. Only those two modules change.
- Paths that fail a request, by what the `Fault` is made from:
  - typed at the fault: `Client::evaluate` (`ClientError`), `write::commit` (its error), `write::not_applicable`, `OutcomeError` (`fail` closure in `run_batch`);
  - typed but stringified before the fault: `send`'s blocking closure turns `assemble` and `materialise` errors, and the two `create_dir_all` errors, into `String` inside the closure. This is the path of `evaluation.run_part_missing`. The closure returns the `Fault` instead, built there from the typed error;
  - no typed error, only a message: the cancel paths, a bad marker, a missing evaluator description, a dependency whose request failed, a client answer for the wrong id, `empty_digest` (returns `String`), the blocking-task join error. These carry the fallback record `candler.internal` with their message.
- Decision: go on.

## Guard red on the base

`a_kinds_refusal_ignores_the_kinds_beside_it` now reads `to_document()["failed_requests"][0]["refusal"]["code"]` against the hand literal `evaluation.run_part_missing`. Red on the base, verbatim:

`assertion `left == right` failed: B1's failure carries the code of its refusal: {"counts":{"pass":1},"failed_requests":[{"reason":"run 8f82869f4eb3438f27acf835f43e91f2a3c35a303264305ba58de1732a64d38d-r6-a2 stores no `trace`","request":"01a230c1-66ab-76cc-967c-865cdc8b5e88"}], ...}  left: Null  right: "evaluation.run_part_missing"`

## Fix (step 2)

- `record_of` moved to `crate::refusal`, beside `find`, with `fallback(message)` for a failure that holds no coded error. The three callers in `jobs` import it from there; `jobs/runtime/refusal.rs` keeps `write_refusal` and `end_job`. One builder.
- `EvaluateReport::failed_requests` is `Vec<FailedRequest>`, `#[non_exhaustive]`, with `request` and `refusal`. There is no `reason` field: the text is the record's `message`. `to_document()` writes `{request, refusal}`.
- `Fault` holds the record. `send`'s blocking closure returns a `Fault` built from the typed `assemble` and `materialise` errors, so `evaluation.run_part_missing` reaches the report. `Fault` boxes the record (`Box<RefusalRecord>`) because `clippy::result_large_err` fires at 152 bytes on every `Result<_, Fault>`.
- Green on the tip: `a_kinds_refusal_ignores_the_kinds_beside_it` asserts the code from `EvaluateReport` (`failed.refusal.code()`) and from `to_document()`.

## Callers migrated

- `guard_engine::a_kinds_refusal_ignores_the_kinds_beside_it`: `.1` became `.refusal.message()`.
- `commands/evaluate.rs::print_report` and the CLI guards (`e1_`, `e4_`, `guard_cli`, `guard_cli_surface`, `guard_input_seam`, `guard_run_evaluate`, `graded_trace_e2e`) read `failed_requests` as a JSON array by emptiness or length only; they needed no change and pass.
- `jobs/orchestrate/mod.rs`, `jobs/runtime/{evaluate,session}.rs`: import `record_of` from `crate::refusal`.

## No guard for the fallback

The record is not optional by type, so a failure with no record cannot exist. No existing guard asserts a message-only failure (the dependency guard names "F2 depends on F1 ..." only in its Bite comment), so none was extended. A typed path that wrongly falls back is what the main guard and its bite catch.

## Docs (step 3)

Doc comments of `EvaluateReport::to_document`, `FailedRequest`, `record_of` and `fallback`; the paragraph of `__design__/architecture.md` on `report.json`. That paragraph named no report keys before; it now says each failed request holds the id and the record. No contract page lists the report keys, so none changed; `contract_pages::` passes without the bless variable.

## Bite (step 4), on a scratch branch since deleted

Building the `assemble` fault as `Fault::new(error.to_string())` again turns the guard red: `assertion `left == right` failed: B1's failure carries the code of its refusal: FailedRequest { ... refusal: RefusalRecord { ... code: RefusalCode("candler.internal"), side: Candler, ... message: "run 8f82...d38d-r6-a2 stores no `trace`" ...  left: "candler.internal"  right: "evaluation.run_part_missing"`.

## Observations

Failure paths that carry the fallback `candler.internal` (no coded error behind them), and whether a consumer would plausibly branch on each:

| Path | Branch plausible? |
|---|---|
| cancelled request (client or engine) | Yes: it is a user act, not a fault; a caller may want to tell it from a failure |
| no evaluator slot could be taken | Yes: capacity, a caller may retry |
| `create_dir_all` of scratch or records directory | No: environment fault |
| dependency has no outcome because its request failed | Yes: it is a consequence of another failed request, and a caller may fold it into that one |
| client answered the wrong expectation id | No: a plug-in bug |
| `empty_digest` cannot build the empty context | No: internal |
| bad evaluation marker | No: internal |
| blocking task join error | No: internal |

Giving any of them a code is a later decision and outside this leaf; `codes.toml` is unchanged.

## Gate on the final tree

`cargo fmt --check`, `cargo clippy -q --workspace --all-targets -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc -q --workspace --no-deps` print nothing. `cargo nextest run --workspace --no-fail-fast`: 774 run, 774 passed (6 slow), 35 skipped; the same count passed once before the docs commit and once after it, with no `guard_wiring` timing failure, so no rerun was needed. `git grep -n confirm_ -- crates python` prints nothing; no `confirm_` test was written.
