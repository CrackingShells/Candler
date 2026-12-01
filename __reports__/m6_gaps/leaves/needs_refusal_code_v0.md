# Needs refusal code — Leaf report (v0)

Leaf: `__roadmap__/m6_gaps/needs_refusal_code.md`. Branch `fix/needs-refusal-code`. Status: step 1 done.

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
