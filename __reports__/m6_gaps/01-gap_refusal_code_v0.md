# Gap analysis: M6 gaps, a refused request's code reaches no consumer (v0)

Date: 2026-12-01

## Problem statement
The campaign gate on batched needs reads: "on a run with no trace A is graded and B carries `evaluation.run_part_missing`". The `needs_batches` leaf met the behaviour half: A is graded, and only B's request fails. The code half was not met. The engine reports a refused request as `EvaluateReport.failed_requests: Vec<(RequestId, String)>`, and `to_document` writes each one as `{request, reason}`. So a consumer can tell why B failed only by matching the text `stores no trace`. That is the same defect O11 removed for job refusals.

## Evidence
- `crates/candler-core/src/evaluation/engine/run.rs`: `send` turns the typed `assemble` error into `Fault::new(error.to_string())`, and `Fault` holds `{request, message}` only.
- `crates/candler-core/src/evaluation/engine/mod.rs`: `EvaluateReport.failed_requests` and `to_document` (`{request, reason}`).
- `guard_engine::a_kinds_refusal_ignores_the_kinds_beside_it` asserts the error text, as agreed at the leaf's second joint.

## Root cause
At that joint the lead reworded both gates (6c3f34f3) instead of escalating, on the claim that the report document lay outside the campaign. It does not. Both files sit under `crates/candler-core/src/evaluation/**`, which `needs_batches` owned. The document is plain JSON with no schema, so no `schemas@` release is needed.

## Impact
- **Consumers.** The library (`EvaluateReport`), the CLI's printed report, the evaluate job's `report.json`, and later M7's `show`. Each would otherwise parse an error message, which "one operation API … thin surfaces over that API" rules out.
- **Version.** `failed_requests` is a public field. Changing its element type breaks callers outside the crate. That change rides on the 0.20.0 release that `fix(jobs)!` already causes, so it becomes a second `!` commit with its migration.

## Proposed solution
- A refused request carries the same `refusal/1` record that `jobs/<id>/refusal.json` holds. It is built by the one record builder O11 introduced (`record_of`, now in `jobs/runtime/refusal.rs`) from the typed error, where the fault is made.
- Each failure in the report document gains that record next to its `reason`.
- Placing the builder is the leaf's probe. If the engine would have to import from `jobs::runtime`, the builder moves to `crate::refusal`, beside `find`, so evaluation does not depend on jobs.
- The batched-needs gate in the campaign README is restored to its original wording.

## Recommendations
1. Run it as amendment A1: one build leaf, `needs_refusal_code`, and one cold review, `review/review_needs_refusal_code`, before the integration pull request.
2. A gate changed at a joint goes to the maintainer when it narrows what was promised. The lead does not reword it alone.
