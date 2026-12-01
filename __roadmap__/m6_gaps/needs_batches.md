# Needs batches

**Goal**: The engine sends one request per stage, evaluator and canonical needs set of a dependency component, so a kind's context digest and its refusal depend only on the needs of its own request, and entries that depend on each other within one evaluator still share a request (notice 04, Idea A narrowed)
**Estimate**: Sonnet, $2.5, cap $5. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor fix/m6-gaps HEAD` succeeds
**Success Gates**:
- ⬜ The probe's answer is recorded: whether `run_batch`, the stage loop or the `Interleaved` check assumes one batch per evaluator and stage; if it does, the leaf stopped and reported before step 2
- ⬜ A new guard, "a kind's result does not depend on the kinds sent beside it", holds two cases through the engine with the test plug-in fixture: on a run sealed with no trace, kind A (artifacts or manifest only) is graded and only kind B's (trace) request fails, with the missing-part refusal text (`run <key> stores no `trace``), since `EvaluateReport.failed_requests` holds text only (amendment A1, `needs_refusal_code`, carries the code); on a run with a trace, A's stamped `context_digest` is equal for suite {A} and suite {A, B}. Both cases are red on the base, with the messages in the leaf report
- ⬜ `guard_engine::dependencies_and_applies_to_decide_what_is_sent` is extended so its dependent entries declare different needs; it passes on the base and the tip, and goes red under the bite "split every entry by its own needs"
- ⬜ Every existing test that asserted one request per evaluator and stage is changed on purpose and named in the fix commit's body, which also says that outcomes stored from mixed batches miss reuse once
- ⬜ No unit test of `plan()`'s grouping remains, and no per-entry digest or refusal machinery (Idea B) was added
- ⬜ The Notes bullet of `docs/contract/evaluator-protocol.md` that says a request's kinds share context and digest is rewritten at its source with a new stamp, the page's Notes stay within 120 words, and the page is regenerated; the doc comment of `evaluation/context/assemble.rs` that states the union rule, and the "what a plug-in is served" wording found by colgrep, say the same
- ⬜ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass
**References**: [R03](../../__reports__/run-context/04-notice_batching_needs_v0.md) — the two effects and Ideas A and B; the narrowing (by component, not by entry) is the campaign's. Code:
- `crates/candler-core/src/evaluation/engine/plan.rs`: `plan` (groups components by `(stage, evaluator)` in a `BTreeMap<(usize, &Name), Vec<usize>>`), `stages` (works per component), `Batch`;
- `crates/candler-core/src/evaluation/engine/run.rs`: `send` (one context from `union_needs` of the batch, its digest stamped on every record; an `assemble` error faults the whole batch), `attempt`, `run_batch`, the stage loop and the `Interleaved` refusal;
- `crates/candler-core/src/evaluation/selection/select.rs`: the `I4Key`; `crates/candler-core/src/evaluation/context/assemble.rs`;
- `crates/candler-core/tests/it/guard_engine.rs`: `dependencies_and_applies_to_decide_what_is_sent` (with `dependency_verdicts`, fixtures `suite_dependencies.toml`/`.json`, `plugin.toml`/`plugin_bare.toml`), `the_persisted_context_digest_is_the_digest_of_what_the_plugin_received`, `rig_of`; `crates/candler-core/tests/it/guard_run_context.rs`: `needs_parts_refused_when_the_run_cannot_serve_them` (`mini_store`, `seal_with_inputs`, `needs_declaring`); kinds in `crates/candler-core/tests/fixtures/engine/kinds/engine_fixture.py`;
- [R06](../../docs/contract/evaluator-protocol.md) — the Notes bullet; CONTRIBUTING.md §Contract pages for the stamp and the regeneration command.

Scope boundary: stages, `send` and `attempt` do not change; no wire or schema change.

## Step 1: Probe and guards on the base
**Goal**: Know whether the engine assumes one batch per evaluator and stage, and see the new guard red on the base.
**Implementation Logic**:
Probe. Question: does `run_batch`, the stage loop or the `Interleaved` check assume one batch per `(evaluator, stage)`, for example by keying prior outcomes or a refusal on that pair? Read them with colgrep. Decision: if not, go on. If so, stop and tell the lead what assumes it: the leaf would grow past its estimate.

Write the new guard next to `the_persisted_context_digest_is_the_digest_of_what_the_plugin_received` in `guard_engine.rs`, or next to `needs_parts_refused_when_the_run_cannot_serve_them` in `guard_run_context.rs`, whichever file's helpers can seal a run without a trace and read a stored record's digest; add a kind to `engine_fixture.py` only if no existing kind has the needs the cases call for. Its expected values are written by hand: the code A should carry, and A's digest from suite {A} as the oracle for suite {A, B}. Extend `dependencies_and_applies_to_decide_what_is_sent` so its dependent entries declare different needs. Run both on the base; record the new guard's two failing messages and the extended guard passing.
**Deliverables**: the new guard in `guard_engine.rs` or `guard_run_context.rs`; the extended `dependencies_and_applies_to_decide_what_is_sent` and its fixtures; `__reports__/m6_gaps/leaves/needs_batches_v0.md` (probe answer, base messages)
**Consistency Checks**: the new guard on the base (expected: FAIL)
**Commit**: `test(evaluation): state that a kind's result ignores the kinds beside it`

## Step 2: Group by needs
**Goal**: Both guards pass on the tip, with the change confined to `plan()`'s grouping key.
**Implementation Logic**:
In `plan()`, key a batch by `(stage, evaluator, needs)`, where `needs` is `union_needs` over the component's members in a canonical order, computed once per component, so components with equal needs share a request. Entries that depend on each other in one evaluator are one component, so they stay in one request with their union, which is what serves the dependent its prior. Stages stay as they are: components of one evaluator do not depend on each other, so splitting a stage by needs orders nothing new. `send` and `attempt` do not change. Update every existing test that asserted one request per evaluator and stage. Any `plan()` unit test written while building is a `confirm_` and is deleted before step 4 ends.

The commit body names each changed test, and says that outcomes stored from today's mixed batches miss reuse once because their digest changes; every record valid before stays valid.
**Deliverables**: `crates/candler-core/src/evaluation/engine/plan.rs` (`plan`, the batch key); the changed tests
**Consistency Checks**: both guards of step 1, then `cargo nextest run --workspace` (expected: PASS)
**Commit**: `fix(evaluation): split an evaluator's stage by its kinds' needs`

## Step 3: Say what a request serves
**Goal**: The contract and the docs say a kind is served the needs of its own request.
**Implementation Logic**:
Rewrite the Notes bullet of `docs/contract/evaluator-protocol.md` ("Context and digest cover the request's kinds together; a part the run lacks refuses the request.") so that a request holds the kinds of one evaluator and stage that need the same parts, with entries that depend on each other kept together; context and digest cover that request, and a missing part refuses only its kinds. Keep the page's Notes within 120 words, give the bullet a new stamp, and regenerate the page with `CANDLER_BLESS_CONTRACT=1 cargo nextest run -p candler -E 'test(/^contract_pages::/)'`. Bring the doc comment of `evaluation/context/assemble.rs` and the "what a plug-in is served" wording into line, each at its one source.
**Deliverables**: `docs/contract/evaluator-protocol.md`; `crates/candler-core/src/evaluation/context/assemble.rs` (doc comment); the served-parts wording at its source
**Consistency Checks**: `cargo nextest run -p candler -E 'test(/^contract_pages::/)'` without the bless variable (expected: PASS)
**Commit**: `docs(evaluator-protocol): serve each kind the needs of its own request`

## Step 4: Bite and verify
**Goal**: Each guard goes red under its bite, and nothing is left behind.
**Implementation Logic**:
On a scratch branch, restore the `(stage, evaluator)` key and see both cases of the new guard go red; then key every entry by its own needs and see the extended dependency guard go red. Record each message. Delete every `confirm_` test. Write the leaf report: probe answer, base messages, bite messages, the tests changed on purpose.
**Deliverables**: `__reports__/m6_gaps/leaves/needs_batches_v0.md` (complete)
**Consistency Checks**: `git grep -n confirm_ -- crates python` prints nothing (expected: PASS)
**Commit**: `reports(evaluation): close the needs batches`
