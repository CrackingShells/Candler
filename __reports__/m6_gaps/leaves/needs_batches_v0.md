# Needs batches — Leaf report (v0)

Leaf: `__roadmap__/m6_gaps/needs_batches.md`. Branch `fix/needs-batches`. Status: step 1 done.

## Probe: does the engine assume one batch per (evaluator, stage)?

No. `run_plan` walks `plan.batches` in stage order and groups consecutive batches of one stage; it never keys by evaluator. `run_batch` and `attempt` take one `Batch` and read `finished` (keyed by `ExpectationId`) and `na_ids`. The `Interleaved` refusal is raised by `stages()` per dependency component. The one pairing with the evaluator is `na_left`: a not-applicable entry is published by the first batch of its evaluator in the run, whichever batch that is, so several batches of one evaluator and stage are safe. Decision: go on.

## Guard 1: a kind's result ignores the kinds beside it

Two tests in `crates/candler-core/tests/it/guard_engine.rs`, with kinds `reads_manifest` (A1) and `reads_trace` (B1) added to `engine_fixture.py` and the suites `suite_needs_alone.toml` and `suite_needs_beside.toml`; the traceless run is sealed with `seal_with_inputs` (now `pub(crate)` in `guard_run_context.rs`).

The engine reports a refused request as a failed request with the error text (`run <key> stores no `trace``), not as a record carrying `evaluation.run_part_missing`: the code is lost between `assemble` and `Fault`. The refusal case therefore asserts on that text.

Red on the base, verbatim:

- `a_kinds_refusal_ignores_the_kinds_beside_it`: `assertion `left == right` failed: on a run with no trace A1 is graded and B1 is not; failed requests: [(RequestId { text: "01a23037-7680-7771-a494-e25be65edb6d" }, "run 8f82869f4eb3438f27acf835f43e91f2a3c35a303264305ba58de1732a64d38d-r6-a2 stores no `trace`")]  left: []  right: ["A1"]`
- `a_kinds_reuse_key_ignores_the_kinds_beside_it`: `assertion `left == right` failed: A1's context digest under suite {A} and under suite {A, B}  left: "sha256:5ac2394fac9c78d746ddf53336f8c43a14de1209d4dcc75bc6d4395f6d8c9ed8"  right: "sha256:5b92ae6d3d70ba1a6724da88da03ae843d419b65c6790c73bc9c3b021cbee530"`

## Guard 2: `dependencies_and_applies_to_decide_what_is_sent`

On the base it passes (PASS, 5.8 s). Its dependents already declare other needs than their dependencies (`echo` reads artifacts and metadata; `ok` and `fail` read nothing), so no fixture change was needed; its doc comment now says so and names its bite.
