# Needs batches — Leaf report (v0)

Leaf: `__roadmap__/m6_gaps/needs_batches.md`. Branch `fix/needs-batches`. Status: steps 1 to 4 done.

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

## Fix (step 2)

`plan()` keys a batch by `(stage, evaluator, needs_key)`, where `needs_key` is the set-equal text of `union_needs` over one dependency component, computed once per component. Nothing else changed. No existing test had to change (their kinds have equal needs or one component); the batching guard's doc comment and message now say the needs are equal. Outcomes stored from mixed batches miss reuse once.

Green on the tip: `a_kinds_refusal_ignores_the_kinds_beside_it`, `a_kinds_reuse_key_ignores_the_kinds_beside_it`, `dependencies_and_applies_to_decide_what_is_sent`, `independent_entries_of_one_evaluator_share_one_request` (13 of 13 `guard_engine` tests pass).

## Docs (step 3)

The Notes bullet of `docs/contract/evaluator-protocol.md` is now "Kinds with equal needs share request and digest; a part the run lacks refuses only them." with stamp `v@0.19.0`; the Notes stay at 120 words (the old bullet was 16 words; a longer one that also named dependencies broke the limit, so the dependency rule is in the other two places). The doc comment of `assemble` and `__design__/architecture.md` (the paragraph under "Evaluator protocol", outside the leaf's file list, the one other statement of the union rule) say the same. The page regenerated with no other change; `contract_pages::` passes without the bless variable.

## Bites (step 4), on a scratch branch since deleted

- Restoring the `(stage, evaluator)` key: both new guards red with the same messages as on the base (A1 absent with `stores no `trace``; digests `sha256:5ac2394f…` against `sha256:5b92ae6d…`). The dependency guard and the batching guard stay green.
- Keying every entry by its own needs: `dependencies_and_applies_to_decide_what_is_sent` red with `[(RequestId {...}, "F2 depends on F1, which has no outcome because its request failed")]` at `guard_engine.rs:384`. The new guards stay green.

## Observations

- O1. `evaluation.run_part_missing` is dropped at `send`'s `Fault::new(error.to_string())` in `crates/candler-core/src/evaluation/engine/run.rs`, so `EvaluateReport.failed_requests` holds text only. Carrying the code would change the report document, which this campaign does not own. The refusal guard asserts the text.
- O2. A refused request leaves no file, so the not_applicable records that the batch would have published also go missing (existing behaviour: the first batch of an evaluator publishes them). With split batches, a refusal of that first batch now loses them where before it lost them together with everything; not changed.
- O3. Timing guard (O15 family): `guard_wiring::wiring_stop_execs_in_the_container_with_the_observed_id` failed in the first whole-workspace run (136.7 s, `children/container-000000000000.json did not appear`) and passed alone (91.9 s).

- O4. Spend: $4.99 over 73 calls against a $2.5 estimate and a $5 cap, measured by the lead from the transcript. The overrun came from a context of about 155k tokens per call, kept alive through two joint reports that were written as text and not handed back, and from the fix round.

## Review round

The review (`__reports__/m6_gaps/reviews/needs_batches_v0.md`) found nothing blocking. F1 (`needs_key` fell back to `Null` on a serialisation error), F3 (needs listed in another order) and F6 (a doc comment past 100 columns) are answered in `22ed7d5c`. The key is now a typed `NeedsKey` of flags and `BTreeSet`s, with no fallback. List order reaches neither the key nor the stamped digest, because `context_digest` sorts its parts, so no test was added. F2 and F4 are O1 and O2 above, and F5 is O4. The review also found a second test that fails when every entry is keyed by its own needs: `e1_engine_emits_one_outcome_event_per_committed_record`.

## Gate on the final tree

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass. `cargo nextest run --workspace`: 774 passed, 0 failed (190.6 s; the wiring guard of O3 passed in this run). `git grep -n confirm_ -- crates python` prints nothing.
