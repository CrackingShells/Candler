# M6 gaps before M7: knowledge transfer (v0)

Date: 2026-12-01. Campaign `__roadmap__/m6_gaps/`, integration branch `fix/m6-gaps` (cut from `ad74ff94`, v0.19.0), tip `4579cebb` after amendment A1.

## Executive summary

Three gaps that M6.5 and M6d left on `main` are closed on `fix/m6-gaps`. Each is judged against the README purpose paragraph. Amendment A1 then carried the needs refusal's code into the evaluate report, which the first close had left as text.

```mermaid
graph LR
    O1[O1: stop-script guard broken, run by nobody] --> L1[opencode_stop_guard]
    O11[O11: job-start refusal code reaches no consumer] --> L2[job_refusal_record]
    N04[Notice 04: a kind's digest and refusal depend on its batch] --> L3[needs_batches]
    L1 --> M1[e1a5769f]
    L2 --> M2[022db6fd]
    L3 --> M3[e4ee9cc6]
    M3 --> A1[A1: needs_refusal_code]
    A1 --> M4[4579cebb]
    M1 --> T[tip 4579cebb]
    M2 --> T
    M4 --> T
```

| Gap | Serves (README) | Closed by | Merge |
|---|---|---|---|
| O1, `opencode_real_binary_is_interrupted_by_the_stop_script` failed with `no collect` since `8d88cb50` and no CI job ran it | run agents under controlled conditions | the guard moved to the container selection and selects the export spec by variant | `e1a5769f` |
| O11, a run job's refusal ended as `job.ended {"reason":"failed"}` plus a `supervisor.log` line | one operation API, thin surfaces | every job kind writes `jobs/<id>/refusal.json` through one `end_job` | `022db6fd` |
| Notice 04, a kind's stored outcome and refusal depended on the kinds sent beside it | evaluation through pluggable evaluators | `plan()` keys a request by the needs of its own dependency component (Idea A, narrowed) | `e4ee9cc6` |
| A1, the needs refusal reached the evaluate report as text only | one operation API, thin surfaces | each failed request holds its `refusal/1` record, built by the one builder `refusal.json` uses | `4579cebb` |

Gates on the tip, run after the last merge: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` (774 run, 774 passed, 35 skipped, 179.3 s after the A1 merge `4579cebb`; 774/774 at the first close and 772/772 after each earlier merge) and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass. `git grep -n confirm_ -- crates python` prints nothing. The container selection (below) passed 28 of 28 at the first close; after A1, which moved the record builder G6 reads through, `guard_harness_check_refuses` was rerun alone and passed (25.2 s), and the contract pages pass without the bless variable. The `container-e2e` gate on the integration pull request is still open, because the pull request is not opened.

## Gap 1: the OpenCode stop-script guard (O1)

Leaf report: [opencode_stop_guard_v0](leaves/opencode_stop_guard_v0.md).

| Commit | What |
|---|---|
| `1beaf676` | records the guard on the base |
| `e4a895a5` | runs the guard on an image it builds; the guard moves to `guard_container_e2e/opencode_stop_e2e.rs` |
| `f78e2723` | CI's expected list names the stop guard and `guard_harness_check_refuses` |

- **Cause.** The guard took `collect(..).first()`. Since `8d88cb50` the first spec is the `**/*` file spec, so it failed before Docker started (`Error: "no collect"`; without the image variable, `NotPresent`).
- **Probe.** Question: with only the export spec found by variant, does the guard pass, or did the decoy `serve`, the export argv or the stop script drift too? Answer: it passes (7.5 s) on the real `opencode` 2.2.7 image. Only the spec selection had drifted, so the driver is not wrong and the leaf moved the guard.
- **Move.** The guard selects the `CollectSpec::Exec` variant. The image builder of `version_probe_e2e.rs` became a shared `build_base_image` / `BuiltImage`, so CI's second build of `base-opencode` is a cache hit. `BuiltImage` removes its image by id in `Drop`, and only when the tag did not exist before. `CANDLER_OPENCODE_IMAGE` is gone.
- **Bite.** `crates/candler-harness-opencode/src/stop.py` made to exit at once: the guard goes red after 37 s with `subprocess.TimeoutExpired ... timed out after 30 seconds`, then fails the container exit assertion. The first bite run leaked an image because the explicit removal sat after the assertion; that moved into `Drop`.
- **Cost in CI.** About 10 s on top of `version_probe_e2e` (2.5 s cache-hit build plus 5 s of container time). A cold runner pays the image install once, as the probe guard does today.
- **Container selection, run locally on the tip.** `cargo nextest run -p candler-core -p candler --test it -E 'test(/^guard_container_e2e::/) | test(/^guard_cli_e2e::/)' --run-ignored only --no-fail-fast`: 28 run, 28 passed, 442.4 s. It included `opencode_real_binary_is_interrupted_by_the_stop_script` (8.5 s) and `guard_harness_check_refuses` (20.5 s). The Docker images and containers were the same before and after. The one change was Docker's default `bridge` network, which the daemon recreated; the campaign did not make it.

## Gap 2: the job refusal record (O11)

Leaf report: [job_refusal_record_v0](leaves/job_refusal_record_v0.md). Review: [job_refusal_record_v0](reviews/job_refusal_record_v0.md).

| Commit | What |
|---|---|
| `e5e63253` | test: G6 reads a job-start refusal from `jobs/<id>/refusal.json` |
| `9559a28f` | refactor: `record_of`, `write_refusal`, `REFUSAL_FILE`, `end_job` move to `jobs/runtime/refusal.rs`, shared by run and evaluate jobs |
| `b94889ef` | `fix(jobs)!`: `JobOutcome` gains `refusal: Option<RefusalRecord>`; `refused` takes the typed error |
| `4b01ba3d` | docs: `architecture.md` says every job kind leaves its refusal record |
| `a0ec5880` | fix, from review F2: a run job whose setup failed now writes its record |

`job.ended` gains no field, no `schemas@` file changed and the `supervisor.log` line stays. The record is a file only, so state is not stored twice.

Guards, red then green:

| Guard | Red | Bite or base |
|---|---|---|
| G6 `guard_harness_check_refuses` (Docker, ignored) | `refusal record None, sealed 0`, on `claude-code` and `opencode` | on the base, and again with no record passed to `end_job` |
| `harness_finding_refuses_the_job_before_any_run` | `left: "candler.internal"; right: "experiment.harness_rejected_input"` | `refused` handed a string error |
| `finding_on_stderr_with_a_failing_exit_refuses_as_a_finding` | same bite, same left value | same |
| `a_check_that_did_not_run_or_printed_nothing_is_refused` (5 rows) | `left: "candler.internal"; right: "jobs.config_check_failed"` | same |
| `guard_server_check::server_that_exits_refuses_the_job_with_its_stderr` | `left: "candler.internal"; right: "jobs.server_exited_at_start"` | same |

The string-error bite turned 4 of the 8 selected tests red; the other four do not read a refusal. The review reran it and got the same 4 of 4. A successful run leaves no `refusal.json` (G6's valid-payload rows assert it) and a killed job leaves none (a temporary `confirm_` assertion passed and was deleted).

**Probe-like deviation.** The campaign gate named `jobs.server_check_failed` for the server row. The existing test reaches the path where a declared server exits at start, which raises `jobs.server_exited_at_start`. `jobs.server_check_failed` goes through the same `ServerCheckError`, `refused` and `record_of` path and would catch no bug the existing row misses. The gate was amended (`c77c1e01`).

**Review findings.**

| # | Finding | What became of it |
|---|---|---|
| F1 | Dropping the record in `session::run` is caught only by G6 (ignored, Docker). | Not fixed. G6 runs in `container-e2e` on every pull request that touches `crates/`. Kept as an observation (row 7 below). |
| F2 | `session::run` wrote no record when setup failed, yet `architecture.md` said every job kind leaves one. | Fixed in `a0ec5880`. No test reaches that arm and a new fake was ruled out, so the shared `end_job` path covers it. |
| F3 | A refused job that is then killed ends `killed` and keeps its record. | Not changed. It is accurate history. |
| F4 | The leaf gate's grep for `fn refusal_of` also matches an unrelated function in `crates/candler/src/commands/refusal.rs`. | Not changed. The gate text over-matched. |

## Gap 3: needs batches (notice 04)

Leaf report: [needs_batches_v0](leaves/needs_batches_v0.md). Review: [needs_batches_v0](reviews/needs_batches_v0.md).

| Commit | What |
|---|---|
| `771760e8` | test: a kind's refusal and reuse key ignore the kinds beside it |
| `e44f4c31` | `fix(evaluation)`: `plan()` splits an evaluator's stage by its kinds' needs |
| `b64b880e` | docs: `evaluator-protocol.md` Notes, `assemble` doc comment, `architecture.md` |
| `22ed7d5c` | refactor, from review F1, F3, F6: `NeedsKey` is a typed value |

**Probe.** Question: does the engine assume one batch per (evaluator, stage)? Answer: no. `run_plan` groups consecutive batches by stage and never keys by evaluator; `run_batch` and `attempt` take one `Batch`; `Interleaved` is raised per dependency component. The only tie to the evaluator is `na_left`, which publishes a not-applicable entry from the first batch of its evaluator, whichever batch that is. The leaf went on.

**Change.** Idea A, narrowed: a request is keyed by `(stage, evaluator, needs)`, where the needs are the union over one dependency component. Kinds with equal needs share a request and a digest. Dependent entries stay in one request with their prior. Nothing else in the engine changed, and no schema, wire or contract type moved. Outcomes stored from today's mixed batches miss reuse once; the commit body says so.

Guards, red then green:

| Guard | Red on the base | Bite |
|---|---|---|
| `a_kinds_refusal_ignores_the_kinds_beside_it` | `on a run with no trace A1 is graded and B1 is not; failed requests: [... stores no trace]`, left `[]`, right `["A1"]` | restoring the `(stage, evaluator)` key |
| `a_kinds_reuse_key_ignores_the_kinds_beside_it` | `A1's context digest under suite {A} and under suite {A, B}`: `sha256:5ac2394f...` against `sha256:5b92ae6d...` | same |
| `dependencies_and_applies_to_decide_what_is_sent` | passes on the base; red with `F2 depends on F1, which has no outcome because its request failed` | keying every entry by its own needs (the review also saw `e1_engine_emits_one_outcome_event_per_committed_record` go red) |

At the leaf's second joint the refusal guard was set to assert the text `stores no trace`, and the campaign gate was narrowed to match (`6c3f34f3`). The reason given, that the report document lay outside the campaign, was wrong: the document is under `evaluation/**`, which the leaf owned. Amendment A1 restored the gate and carried the code (below).

**Requests per run** (review measurement, engine fixtures):

| Suite | Base | Tip |
|---|---|---|
| suite_order (echo + 3 ok) | 1 | 2 |
| suite_needs_beside (two kinds, other needs) | 1 | 2 (traceless run: 1 graded, 1 refused) |
| suite_dependencies, suite_batching, suite_echo, deadlines, counter | 1, 2, 3, 1, 1 | unchanged |

Growth: requests per evaluator and stage equal the number of distinct needs sets among its components, from 1 up to the number of components. It costs nothing when kinds share needs. For the golden suite (htn-creator-eval 0.4.2) the review inferred one needs set per evaluator and stage from the m2a plan, so no extra request. That is an inference from a plan, not a count of the plug-in.

**Review findings.**

| # | Finding | What became of it |
|---|---|---|
| F1 | `needs_key` used `to_value(...).unwrap_or_default()`, so a serialisation failure would silently restore the old grouping. | Fixed in `22ed7d5c`: a typed `NeedsKey` that cannot fail. |
| F2 | The refusal reaches a consumer as text in `failed_requests`, not as `evaluation.run_part_missing`. | Fixed by amendment A1 (`4579cebb`). |
| F3 | Digest stability across suites relied on the order of needs lists. | Fixed in `22ed7d5c`: the key is equal for equal needs whatever the list order. No test varies the order; the digest already sorted artifacts, snapshots and inputs and held metadata in a map, so list order never reached it. |
| F4 | A refused first batch of an evaluator also loses the not-applicable records it would publish. | Observation (row 13 below). |
| F5 | Spend 1.6x the estimate. | A process lesson (below). |
| F6 | A comment line over 100 columns in `guard_engine.rs`. | Fixed in `22ed7d5c`. |

## Amendment A1: the needs refusal code

Gap report: [01-gap_refusal_code_v0](01-gap_refusal_code_v0.md). Leaf report: [needs_refusal_code_v0](leaves/needs_refusal_code_v0.md). Review: [needs_refusal_code_v0](reviews/needs_refusal_code_v0.md).

| Commit | What |
|---|---|
| `12135ec4` | test: B's failure carries `evaluation.run_part_missing`, in `EvaluateReport` and in `to_document()` |
| `531b0811` | `fix(evaluation)!`: a failed request is a `FailedRequest` of its id and its `refusal/1` record |
| `ea7ac2eb` | docs: `EvaluateReport`, `to_document`, `crate::refusal`, `architecture.md` |

**Probe.** `jobs` builds on Unix only and `evaluation` does not, so the engine could not call `jobs::runtime::refusal::record_of`. The builder moved beside `crate::refusal::find`, and the three job callers import it from there: one builder for `refusal.json` and for the report. The `assemble` path lost its type inside `send`'s blocking closure, which turned the error into a string; the closure now returns a `Fault` built from the typed error.

**Change.** `failed_requests` is `Vec<FailedRequest>`, a `#[non_exhaustive]` struct of `request` and `refusal`. The document writes `{request, refusal}` and no longer `reason`: on every path the record's `message` is that text, so a second copy would be state to reconcile (decided at joint 1). Paths that hold no coded error carry the fallback `candler.internal`. `Fault` boxes its record, because `clippy::result_large_err` asks for it.

| Guard | Red on the base | Bite |
|---|---|---|
| `a_kinds_refusal_ignores_the_kinds_beside_it` | `B1's failure carries the code of its refusal: {...}` left `Null`, right `"evaluation.run_part_missing"` | the blocking closure's fault built as `Fault::new(error.to_string())` again: left `"candler.internal"`; the review reran it with the same result |

**Review findings.** None blocks.

| # | Finding | What became of it |
|---|---|---|
| F1 | No test reaches the `candler.internal` fallback of a failed request. | Not fixed: `fallback` returns a constant, and a typed path falling back is what the guard's bite catches (joint 1 decision). Observation 17. |
| F2 | `jobs::runtime::refusal::record_of` moved with no re-export. | No external users; the `!` commit body states the move. |
| F3 | The new `architecture.md` lines pass 100 columns. | Observation 18; the file already has 269 such lines. |
| F4 | `empty_digest` and the join error still turn their errors into text. | They held no typed error on the base either. Observation 16. |

## Version effect

`JobOutcome` is a public struct without `non_exhaustive`, so the `refusal` field breaks construction outside the crate. That is why `b94889ef` is `fix(jobs)!`; its body gives the migration (`refusal: None`). At `0.y` the core goes from 0.19.0 to 0.20.0 once, and the `fix(evaluation)` change lands in the same release. Amendment A1's `531b0811` is `fix(evaluation)!`: `EvaluateReport::failed_requests` changes type, and its body gives the migration (`.1` becomes `.refusal.message()`, the document's `reason` becomes `refusal.message`). It rides on the same 0.20.0. There is no `schemas@` release and no `candler-evaluator@` release, and `docs/contract/codes.toml` is unchanged. The CI release cuts 0.20.0 only after the pull request merges.

## Spend

Measured from transcripts, counting each message id once. Sonnet rates are $2, $10, $4 and $0.1 per MTok for input, output, cache write and cache read; Opus rates are $4, $20, $8 and $0.2.

| Agent | Calls | Spend | Estimate | Cap |
|---|---|---|---|---|
| opencode_stop_guard builder | 47 | $1.35 | $1.5 | $3 |
| job_refusal_record builder | 78 | $3.06 | $3 | $6 |
| review_job_refusal | 35 | $0.91 | $0.8 | $1.6 |
| needs_batches builder | 73 | $4.99 | $2.5 | $5 |
| review_needs_batches | 20 | $0.61 | $0.8 | $1.6 |
| close_out writer | 12 | $0.73 | $2 | $4 |
| needs_refusal_code builder (A1) | 39 | $1.32 | $2 | $4 |
| review_needs_refusal_code (A1) | 15 | $0.50 | $0.6 | $1.2 |
| Lead coordination (Opus), at close | 108 | $7.28 | $4 to $7 | |
| Lead coordination of A1 (Opus), measured before its last commit | 45 | $3.59 | | |
| Lead planning and roadmap authoring (Opus), before the cap was set | 84 | $8.50 | not in the cap | |
| Total within the cap (leaves, reviews, close-out, lead coordination, A1) | 472 | $24.34 | $17.2 to $20.2 | $30.4 to $33.4 |
| Total with planning | 556 | $32.84 | | |

The leaf and review reports quote earlier figures given to their authors ($2.19 for the job refusal builder, $4.02 for the needs builder). The table above replaces them. A1 cost $5.41 in all, of which $3.59 was the lead's: the reopened gate, the gap report, the hand-written roadmap lines, two joints and this update.

## Process lessons

1. **A builder that stays in one long session gets expensive.** The needs_batches builder reached its cap without passing it, at $4.99 against $2.5 estimated. The change is 48 lines of `plan.rs`, a fixture kind pair and two tests, so the diff does not explain the overrun. Three causes:
   - Its context, about 155k tokens per call, which every later call re-reads.
   - Two joint reports that it wrote as text and never handed back. It sat idle about an hour each time while the lead waited.
   - The fix round after review.

   What to change: a brief names the hand-back call for a joint report, and a leaf this size ends and restarts with a short brief rather than carrying its whole context into the fix round.
2. **Name the evidence the gate can produce, and never narrow an approved gate alone.** Two gates were wrong about the code, both found by the builder while writing the guard. The server row named a code the path never raises, and rewording it to the code the path does raise (`c77c1e01`) kept its promise. The needs refusal named a code the engine dropped; rewording that gate to the text (`6c3f34f3`) narrowed what the maintainer approved, on an ownership claim the leaf's own file list contradicted. The maintainer reversed it, and amendment A1 carried the code. A gate sentence should be checked against the call path before dispatch; a joint that would narrow one goes to the maintainer.
3. **Cleanup by `Drop`, not by a call after the assertions.** A guard that panics before an explicit removal leaks the image it built. The first bite run of the stop guard did exactly that.
4. **A guard only Docker can run is a weak net for the shared write path.** Review F1 of the job refusal leaf shows it: the workspace gate stays green when `session::run` drops the record.
5. **Timing guards fail under load and pass alone.** Three different ones failed once in a full run during this campaign (rows 9 to 11 below). Each was rerun alone before it was called a regression.

## Observations

Every observation the leaf and review reports name, with a place to start. "Urgency" is the author's call.

| # | Observation | Where | Urgency |
|---|---|---|---|
| 1 | `guard_harness_check_refuses` lives in `crates/candler`, not `candler-core`; the other guards in CI's expected list were not audited. | `crates/candler/tests/it/guard_cli_e2e/agent_config_e2e.rs`; `.github/workflows/container-e2e.yml` | low |
| 2 | A guard that removes an image by an explicit call after its assertions leaks on a panic. The stop guard and `version_probe_e2e` now use `BuiltImage::drop`; other Docker guards were not audited. | `crates/candler-core/tests/it/guard_container_e2e/` | low |
| 3 | `run_job` has four refusal paths with no guard: plan, cells, gate_controls and session open. Only the three job-start classes are guarded. | `crates/candler-core/src/jobs/orchestrate/mod.rs` | low |
| 4 | The leaf gate's `git grep 'fn refusal_of'` also matches `refusal_of(&CliError)`, an unrelated function. | `crates/candler/src/commands/refusal.rs:416` | info |
| 5 | A refused job that is killed in the same window ends `killed` and keeps its record. | `crates/candler-core/src/jobs/runtime/session.rs` | info |
| 6 | The `Err` arm of `session::run` that `a0ec5880` fixed is reached by no test; it is covered by the shared `end_job` path only. | `crates/candler-core/src/jobs/runtime/session.rs` | low |
| 7 | Dropping the record in `session::run` is caught only by G6 (ignored, Docker). A non-Docker test in `support/job_runtime.rs` would catch it sooner. | `crates/candler-core/tests/it/support/job_runtime.rs` | low |
| 8 | A job's refusal is now in `refusal.json`; M7's `jobs` and `show` ops can read it as `commands/evaluate.rs:105` already does. | `crates/candler-core/src/jobs/runtime/refusal.rs` | feeds M7 |
| 9 | Timing guard `a_pre_stop_command_leaves_nothing_in_its_group` failed once in a full run (`the command wrote a pid: ... No such file or directory`), passed alone in 0.9 s. | `crates/candler-core/tests/it/guard_supervise.rs` | low |
| 10 | Timing guard `a_deadline_beats_an_answer_that_is_already_waiting` failed once in a full run, passed alone. | `crates/candler-core/tests/it/guard_protocol_client.rs` | low |
| 11 | Timing guard `wiring_stop_execs_in_the_container_with_the_observed_id` failed once (136.7 s, `children/container-000000000000.json did not appear`), passed alone in 91.9 s. It took 92 s in another full run while other builds shared the machine. | `crates/candler-core/tests/it/guard_wiring.rs` | low |
| 12 | Closed by amendment A1: each failed request carries its `refusal/1` record, and the guard asserts `evaluation.run_part_missing`. | `crates/candler-core/src/evaluation/engine/` | closed |
| 13 | A refused request leaves no file, so the not-applicable records its batch would publish are lost too. With split batches this now loses fewer records than before. | `crates/candler-core/src/evaluation/engine/` | low |
| 14 | The golden suite's request count is inferred from the m2a plan (one needs set per evaluator and stage), not counted on the htn-creator-eval 0.4.2 plug-in. | `__roadmap__/m2a-evaluation-parity/components/assembly/htn_plugin.md` | low |
| 15 | Docker's default `bridge` network was recreated by the daemon during the container run. The campaign did not make it. | Docker daemon | info |
| 16 | Failed requests with no coded error carry `candler.internal`: cancel, no slot, a failed dependency, a wrong expectation id, a bad marker, an undescribed evaluator, `empty_digest`, a join error. A consumer would plausibly branch on cancel, no slot and a failed dependency; giving those codes means new rows in `codes.toml`. | `crates/candler-core/src/evaluation/engine/run.rs` | low (feeds M7 `show`) |
| 17 | No test reaches the `candler.internal` fallback of a failed request (A1 review F1). A wrong-id stub evaluator would. | `crates/candler-core/tests/it/guard_engine.rs` | low |
| 18 | The `report.json` sentence of `architecture.md` passes 100 columns, as 269 other lines of the file do. | `__design__/architecture.md:402` | info |
| 19 | `dirtree-rdm` 0.1.0 `add` puts the Nodes row after the table's blank line in a README whose Amendment Log is empty, then rejects its own write; A1's Mermaid and Nodes lines were written by hand and validated. `scripts/worktree.py add` cuts from `origin/main` unless given `--base`. | managing-roadmaps plug-in; `scripts/worktree.py` | low |

## Artifacts to preserve

- [Leaf reports](leaves/) and [review reports](reviews/): the red messages and bites quoted above.
- [Notice 04](../run-context/04-notice_batching_needs_v0.md), now accepted; [observation round 05](../agent_config/05-observation_level2_out_of_scope_v0.md) and [round 06](../agent_config/06-observation_level3_out_of_scope_v0.md), whose O1 and O11 this campaign closes.
- The guards: `opencode_stop_e2e.rs`, `guard_config_check.rs`, `guard_server_check.rs`, `guard_engine.rs` and the engine fixtures `suite_needs_alone.toml` and `suite_needs_beside.toml`.

## Open questions

- When does the `container-e2e` gate on the integration pull request list the two named guards as PASS? It is open until the pull request is opened.
- Should cancel, no slot and a failed dependency get codes of their own (row 16)? It decides whether M7's `show` can tell them from an internal fault without matching text.

## Pull request text

Title:

```text
merge(api): close three M6 gaps before M7
```

Body:

```markdown
## Why

Closing M6.5 and M6d left three gaps on `main`. Each one makes a promise of the README untrue on its own terms.

- A guard that proves a real OpenCode run can be stopped had failed since `8d88cb50`, and no CI job ran it.
- A run job refused at its start ended as `job.ended {"reason":"failed"}` and a line in `supervisor.log`. The code of the refusal reached no place a library, CLI or MCP consumer reads.
- An evaluator's stage was sent as one request. A kind's stored outcome and its refusal therefore depended on the other kinds sent with it.

## What changes

- The OpenCode stop-script guard selects the export spec by variant, builds its own image and runs in the `container-e2e` job. The list of expected guards names it and `guard_harness_check_refuses`.
- Every job kind ends through one `end_job` and leaves its refusal in `jobs/<id>/refusal.json` (`refusal/1`: code, side, pointer). `job.ended` gains no field. `JobOutcome` gains `refusal: Option<RefusalRecord>`, so code that builds one writes `refusal: None`. That is the `fix(jobs)!` commit, and the core goes from 0.19.0 to 0.20.0. A run job whose setup failed now also leaves its record.
- An evaluator's stage is split by the needs of its dependency components. Kinds with equal needs still share a request and a digest. A kind's context digest no longer changes when a kind with other needs joins the suite, and a run that lacks a trace refuses only the kinds that need one. The `fix(evaluation)` commit lands in the same release.
- A refused evaluation request carries its `refusal/1` record in `EvaluateReport` and in the printed report, built by the same function as `refusal.json`: on a run with no trace, the trace kind fails with `evaluation.run_part_missing`. `failed_requests` becomes `Vec<FailedRequest>` (`request`, `refusal`) and the document drops `reason`, whose text is the record's `message`. That is a second `fix(evaluation)!` commit, in the same 0.20.0. There is no `schemas@` or `candler-evaluator@` release.

## Hard parts

- The server refusal row names `jobs.server_exited_at_start`, the code a server that exits at start raises (`jobs.server_check_failed` takes the same path).
- The engine dropped a refused request's code where the typed error became a string, in `send`. The record builder had to move out of `jobs`, which builds on Unix only, so evaluation could call it; there is still one builder.
- Outcomes stored from today's mixed batches miss reuse once. The commit body says so.
- A mixed suite sends more requests: the largest engine fixture goes from 1 to 2 per run. The count equals the number of distinct needs sets among an evaluator's components. The plug-in of the golden suite is expected to declare one set per evaluator and stage; that is inferred from a plan, not counted.
- Each guard was seen red before it passed, on the base or under a named bite. The review reruns of those bites gave the same results.

## Not covered

- Failed requests that hold no coded error (cancel, no slot, a failed dependency, a wrong id) carry `candler.internal`. No test reaches that fallback.
- Dropping the record in `session::run` is caught by the Docker guard only, which `container-e2e` runs on this pull request.
- Four refusal paths of `run_job` (plan, cells, gate_controls, session open) have no guard of their own.
- Per-entry digests and refusals in one request (Idea B of the notice) are not built.

## Observations

Nineteen observations, each with its location, are in `__reports__/m6_gaps/00-knowledge_transfer_v0.md`. The ones that matter next:

- Cancel, no slot and a failed dependency carry `candler.internal`; codes of their own would let M7's `show` tell them apart.
- M7's `jobs` and `show` can read `refusal.json`.
- Three timing guards (`guard_supervise`, `guard_protocol_client`, `guard_wiring`) fail once under load and pass alone.

Gates on the tip: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` (774 passed, 35 skipped) and `cargo doc` with warnings denied pass. The container selection passed 28 of 28 locally, including both named guards, and `guard_harness_check_refuses` passed again after the last change. Nobody is being waited on; the pull request can merge once CI is green.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
```
