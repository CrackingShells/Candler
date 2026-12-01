# Review: needs batches (v0)

Branch `fix/needs-batches` against `fix/m6-gaps`. Verdict: mergeable; no blocking finding. All runs are mine, in the builder's target dir; the branch holds no code change from me.

## Validity

| Question | Answer | Evidence |
|---|---|---|
| A kind's digest is the same whatever other kinds share its evaluator and stage | Yes, when the others have other needs. | `a_kinds_reuse_key_ignores_the_kinds_beside_it` passes on the tip; red on the base with `A1's context digest under suite {A} and under suite {A, B}` (guard_engine.rs:677). Kinds that have equal needs still share a digest by design. |
| Dependent entries of one evaluator still go in one request with their prior | Yes. | `plan.rs` keys per dependency component (`union_needs` over `members`); `dependencies_and_applies_to_decide_what_is_sent` passes on the tip and `suite_dependencies` sends 1 request on both branches. Its dependents (`echo`) declare other needs than `ok`/`fail`. |
| Prior outcomes served across stages | Unchanged, not newly guarded. | `stages()`, `send`, `attempt` are untouched in the diff; the split only subdivides a stage; 774/774 tests pass. No test is new for this and none needed. |
| Both new cases red under the old key | Yes. | Restored `plan.rs` from `fix/m6-gaps`: `a_kinds_refusal_ignores_the_kinds_beside_it` fails (`on a run with no trace A1 is graded and B1 is not; failed requests: [... stores no trace]`, guard_engine.rs:637) and `a_kinds_reuse_key_...` fails (:677); the other 11 `guard_engine` tests pass. |
| Extended dependency guard red under "every entry by its own needs" | Yes. | Temporary per-entry key: `dependencies_and_applies_to_decide_what_is_sent` red with `F2 depends on F1, which has no outcome because its request failed`. `e1_engine_emits_one_outcome_event_per_committed_record` also goes red, a second witness the leaf did not name. |

## Develop

- Scope boundary kept: `run.rs` (`send`, `attempt`, stages) is not in the diff; no schema, wire or contract-type change. Doc and fixture edits only beside `plan.rs`.
- Spend: given by the lead, $4.02 against $2.5 estimate and $5 cap, 1.6x the estimate, under the cap. The diff is 48 lines of `plan.rs`, a fixture kind pair and two tests; the overrun is more than the change explains, but I have no transcript to say why. Not a code finding.
- `suite_needs_alone`/`_beside` and two kinds are the only fixture growth; reasonable.

## Leave

- Confined to `plan()`'s grouping key plus a 10-line `needs_key`. No per-entry digest or refusal machinery (Idea B). PASS.
- Cost of the key: `union_needs` once per component, one `serde_json` value and sort per component; negligible next to a process spawn.
- `confirm_`: `git grep -n confirm_ -- crates python` prints nothing; no `plan()` unit test added. PASS.
- Docs at source: `evaluator-protocol.md` Notes bullet (stamp `v@0.19.0`), `assemble.rs` doc comment, `__design__/architecture.md` paragraph. The architecture edit is the one other statement of the union rule, so it is at its source. `git merge-tree --write-tree fix/m6-gaps fix/needs-batches` exits clean (tree 65ca726c); the job_refusal_record leaf edited another paragraph. PASS.
- Commit body of 837e3ba9 states that outcomes from today's mixed batches miss reuse once, and that no existing test needed changing. PASS.

## Consume and scale

Requests per run on the engine fixtures (temporary `eprintln` of `report.request_ids.len()` in `grade_within`, reverted; processes equal requests, one per request):

| Suite (entries; kinds) | Base | Tip |
|---|---|---|
| suite_order (4; echo + 3 ok) | 1 | 2 |
| suite_needs_beside (2; reads_manifest, reads_trace) | 1 | 2 (traceless run: 1 graded, 1 refused) |
| suite_dependencies (5; echo, ok, fail, one component chain) | 1 | 1 |
| suite_batching (3; two evaluators) | 2 | 2 |
| suite_echo, deadlines, counter | 3, 1, 1 | 3, 1, 1 |

The largest mixed fixture, `suite_order`, doubles from 1 to 2 requests/processes; every other fixture is unchanged.

Golden suite (htn-creator-eval 0.4.2): the eval spec (13 evals, 43 expectations) carries no needs, they live in the plug-in's kinds. No Candler suite spec of it is on this machine (the Candler suite files are the engine fixtures, a registry fixture and `__reports__/diet/audit`). Inference: the m2a plan for the HTN plug-in (`__roadmap__/m2a-evaluation-parity/components/assembly/htn_plugin.md`) says all its kinds declare the same needs, `artifacts outputs/**` and `metadata plan.prompt_domain_name`. If that holds in 0.4.2, there is one needs set per evaluator and stage, so no extra request. This is an inference from a plan, not a count of the plug-in.

Growth: requests per evaluator and stage = number of distinct needs sets among its components, between 1 and the number of components; worst case is one process per kind (all kinds with pairwise different needs). It costs nothing when kinds share needs, and each extra process buys a digest and a refusal that no other kind can change.

## Findings

| # | Sev | Finding | Smallest fix | Blocking |
|---|---|---|---|---|
| F1 | Low | `needs_key` uses `serde_json::to_value(needs).unwrap_or_default()`; a serialisation failure becomes `Null`, so every component keys equal and the old one-request grouping returns silently (plan.rs, `needs_key`). It cannot fail for this plain struct today. | Use `expect` as the codebase does for infallible serialisation, or key by a sorted tuple of the fields without JSON. | No |
| F2 | Low | The refusal reaches a consumer as text in `EvaluateReport.failed_requests`, not as `evaluation.run_part_missing` (agreed out of scope). A consumer that wants to tell a missing part from a plug-in crash must match the string `stores no trace`; the new guard pins that string. | A later leaf carries the code in `Fault` and the report; then the guard asserts the code. | No |
| F3 | Low | Digest stability across suites rests on `assemble` ordering artifacts and metadata canonically when two components with equal needs sets list them in another order (`needs_key` sorts, `union_needs` keeps insertion order). `assemble` collects into `BTreeMap`s, so it likely holds, but no test varies list order. | Add a case with the same needs in two orders to the reuse guard, or sort in `union_needs`. | No |
| F4 | Info | A refused first batch of an evaluator also loses the `not_applicable` records it would publish (leaf O2, existing behaviour, now narrower). | None now. | No |
| F5 | Info | Spend $4.02 vs $2.5 estimate. | Brief tighter for a leaf this size. | No |
| F6 | Info | A one-line wrap overrun in the `independent_entries_of_one_evaluator_share_one_request` doc comment (guard_engine.rs, longer than 100 columns); `cargo fmt --check` passes, so it is a comment only. | Rewrap. | No |

## Runs

- `cargo nextest run --workspace --no-fail-fast` on the tip: 774 passed, 35 skipped, 0 failed (186 s). No timing guard failed, so none was rerun.
- `guard_engine` binary on the tip: 13 of 13; on the base `plan.rs`: 11 of 13, the two new guards red; on the per-entry key: 2 red.

## Open

- Not read: the plug-in source of htn-creator-eval 0.4.2 (its needs), so the golden count is an inference.
- Not run: fmt, clippy, doc (the builder reports them green; the workspace test run is mine).
