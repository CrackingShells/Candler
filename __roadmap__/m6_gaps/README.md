# M6 gaps before M7

## Context
Closing M6.5 and M6d left three gaps on `main` (v0.19.0, `ad74ff94`). Each is judged against the README's purpose paragraph, quoted verbatim: "A domain-agnostic core for evaluating LLM-based agents. Candler has two equal halves behind one operation API: **Execution:** run agents under controlled conditions (experiment matrix, runners, isolation, per-run tool census, provenance). **Evaluation:** grade traces and artifacts, fresh or already on disk, through pluggable evaluators that emit one outcome record format. A library, a lean CLI and an MCP server are thin surfaces over that API. Domain science (for example the HTN-creator evaluation) plugs in as evaluators, suite specs and fixtures. The core names no domain."
- **O1** ([observation round 05 §O1](../../__reports__/agent_config/05-observation_level2_out_of_scope_v0.md)): the ignored guard `opencode_real_binary_is_interrupted_by_the_stop_script` has failed with `no collect` since `8d88cb50`, and no CI job runs it. It serves "run agents under controlled conditions": stopping a real OpenCode run is proven only on the real binary.
- **O11** ([observation round 06 §O11](../../__reports__/agent_config/06-observation_level3_out_of_scope_v0.md)): a job-start refusal ends as `job.ended {"reason":"failed"}` plus a line in `supervisor.log`, so its code reaches no consumer. It serves "one operation API … thin surfaces over that API": the code must sit in the job's own state, which the library, the CLI and later the MCP server read alike.
- **Batched needs** ([notice 04](../../__reports__/run-context/04-notice_batching_needs_v0.md)): one request per evaluator and stage carries the union of its entries' needs, so a kind's `I4Key` digest changes when another kind joins the suite, and a part missing for one kind refuses all of them. It serves "grade traces and artifacts, fresh or already on disk … one outcome record format". The approved choice is Idea A, narrowed: split by the needs of each dependency component, not of each entry.
- None of the three adds a domain name to the core. They are fixed here, before M7 ([`m7_mcp_server.md`](../candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/m7_mcp_server.md), blocked by A14), because M7's `jobs` and `show` ops read what O11 decides.
- **Order and ownership.** Depth gives the order. Level 1 holds the three build leaves in parallel, and they share no file:
  - `opencode_stop_guard.md`: `crates/candler-harness-opencode/tests/it/guard_opencode_driver.rs` (the guard leaves it), `crates/candler-core/tests/it/guard_container_e2e.rs` and `guard_container_e2e/opencode_stop_e2e.rs`, and `.github/workflows/container-e2e.yml`, which only this leaf edits (it also adds `guard_harness_check_refuses`, which passes on the base);
  - `job_refusal_record.md`: `crates/candler-core/src/jobs/**`, `crates/candler-core/tests/it/guard_config_check.rs`, `crates/candler-core/tests/it/guard_server_check.rs` (added at joint 1), `crates/candler/tests/it/guard_cli_e2e/agent_config_e2e.rs`, the `refusal: None` migrations its `fix(jobs)!` forces in test support and in the CLI, and `__design__/architecture.md` (the sentence near line 400 on `refusal.json`);
  - `needs_batches.md`: `crates/candler-core/src/evaluation/**`, `crates/candler-core/tests/it/guard_engine.rs` and `guard_run_context.rs`, the engine fixtures under `crates/candler-core/tests/fixtures/engine/`, and `docs/contract/evaluator-protocol.md`.
- `review/` (level 2) holds one adversarial review each of `job_refusal_record` and `needs_batches`, read on their leaf branches before they merge. `opencode_stop_guard` is test and CI only, so it has no review leaf and merges at level 1 once the lead has read its Docker logs. `review/close/` (level 3) holds the close-out, which alone writes under `__reports__/m6_gaps/` outside `leaves/` and `reviews/`, and updates the three source reports.
- **Branches and builds.** The integration branch is `fix/m6-gaps`, cut from `origin/main` at `ad74ff94`. The leaf branches are `test/opencode-stop-guard`, `fix/job-refusal-record` and `fix/needs-batches`, each in its own worktree made by `python3 scripts/worktree.py add <path> <branch>` from the `fix/m6-gaps` tip and removed at its merge. Every build sets `CARGO_TARGET_DIR=/Users/hacker/Documents/tmp/claude-worktrees/Candler/m6-gaps-target/<leaf>` and `RUSTC_WRAPPER=sccache` in its own environment, one dir per leaf, because a dir shared between worktrees reuses another checkout's test binaries. Never export `TMPDIR` around a sccache cargo command. At most three builds run at once, each leaf's dir is removed at its merge, and `df -h /System/Volumes/Data` is checked before each level. Docker is used by `opencode_stop_guard`, by `job_refusal_record`'s G6 run and by the close-out; each removes what it built by id, with scratch roots under `$HOME`. Nothing is pruned and Docker is never stopped.
- **Conventions.** Each leaf loads the `designing-tests` skill before it writes a test. Guards come first and are seen red, on the base or under their named bite, before they pass; each carries a `Guards: / Oracle: / Bite:` doc comment. Test names that start with `confirm_` are build-step checks, deleted before their leaf merges or rewritten to guard standard. Leaf reports go to `__reports__/m6_gaps/leaves/<leaf>_v0.md`, review reports to `__reports__/m6_gaps/reviews/<leaf>_v0.md`, and the knowledge-transfer report to `__reports__/m6_gaps/`.
- **Execution model.** The lead coordinates and does not implement. Every subagent runs on Claude Sonnet 5, with `model: "sonnet"` passed explicitly on each Agent call. A brief names the leaf's worktree, its own scratch subdirectory, its target dir, colgrep-only code reading, the whole-workspace gate, the Docker rules, cleanup on finish, and a full scope boundary instead of a call cap. Verification follows risk: the lead reads `opencode_stop_guard`'s Docker logs; `job_refusal_record` and `needs_batches` each get one cold adversarial review, one pass. The lead talks with a running leaf at its joints (after the fails-on-the-base run, and before the docs step). Each leaf branch is rebased onto `fix/m6-gaps`, then merged with `git merge --no-ff`; long commit and merge messages are written to a file and passed with `-F`. The lead runs the whole suite after each merge. The integration pull request follows CONTRIBUTING.md §Branches and integration.
- **Version effect.** `JobOutcome` (`crates/candler-core/src/jobs/model.rs`) is a public struct without `non_exhaustive`, so adding its `refusal` field breaks construction outside the crate: the commit is `fix(jobs)!` and its body gives the migration (`refusal: None`). At `0.y` the core goes from 0.19.0 to 0.20.0 once; `needs_batches`' `fix(evaluation)` lands in the same release. Amendment A1's `fix(evaluation)!` (`needs_refusal_code`) changes the public `EvaluateReport::failed_requests` and rides the same 0.20.0. `schemas@` and `candler-evaluator@` do not change. `docs/contract/codes.toml` does not change either (its rows hold no reason text), and there is no jobs contract page.

## Reference Documents
- [R01 Observation round 05](../../__reports__/agent_config/05-observation_level2_out_of_scope_v0.md) — §O1, the broken stop-script guard, and §Process lessons on shared build dirs
- [R02 Observation round 06](../../__reports__/agent_config/06-observation_level3_out_of_scope_v0.md) — §O11, the job-start refusal code that reaches no consumer
- [R03 Notice 04](../../__reports__/run-context/04-notice_batching_needs_v0.md) — the reuse-miss and over-refusal effects, and Ideas A and B
- [R04 M7 MCP server](../candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/m7_mcp_server.md) — the `jobs` and `show` ops that will read the refusal record
- [R05 Architecture](../../__design__/architecture.md) — the sentence near line 400 on `report.json` and `refusal.json`
- [R06 Evaluator protocol](../../docs/contract/evaluator-protocol.md) — the Notes bullet on request kinds sharing context and digest

## Goal
Every job kind that ends on a refusal leaves that refusal's code in `jobs/<id>/refusal.json`; a kind's stored outcome and its refusal depend only on the needs of its own request; and the OpenCode stop-script guard runs in CI and passes on the real binary.

## Pre-conditions
- [x] `[nl]` The maintainer approved the plan "close three M6 gaps before M7" (2026-12-01), with narrowed Idea A for batching
- [x] `[nl]` The maintainer approved the campaign's spend cap below before the first dispatch (go to lead the roadmap as written, 2026-12-01)
- [x] `[cmd]` `git merge-base --is-ancestor ad74ff94 fix/m6-gaps` succeeds
- [x] `[cmd]` Before dispatching a leaf, the lead runs, in its worktree and with its environment, `cargo metadata --format-version 1 --no-deps | jq -r '.workspace_root, .target_directory'`, and it prints that worktree and that leaf's target dir
- [x] `[cmd]` `docker info` succeeds, and `df -h /System/Volumes/Data` shows at least 20 GiB free

## Success Gates
- ✅ Every leaf is `done`, and each build leaf's report records every guard it owns seen red (on the base or under its named bite) and then green, with the failing message
- ✅ `git grep -n confirm_ -- crates python` prints nothing on the `fix/m6-gaps` tip
- ✅ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass on the tip
- ⬜ `container-e2e` on the integration pull request lists `opencode_real_binary_is_interrupted_by_the_stop_script` and `guard_harness_check_refuses` as PASS
- ✅ A run job refused at job start leaves `jobs/<id>/refusal.json`, a `refusal/1` record that names its code, side and pointer, for each of `experiment.harness_rejected_input`, `jobs.config_check_failed` and `jobs.server_exited_at_start` (the code a server that exits at start raises; `jobs.server_check_failed` goes through the same `ServerCheckError` path and needs no row of its own)
- ✅ For a plug-in with an artifacts- or manifest-only kind A and a trace kind B, on a run with no trace A is graded and B carries `evaluation.run_part_missing`; on a run with a trace, A's context digest is the same for suite {A} and suite {A, B}
- ✅ Each review report answers both of its lenses with evidence, and each finding is fixed on the leaf branch or recorded as an observation with its reason before that leaf merges
- ⬜ The pull request `merge(api): close three M6 gaps before M7` is opened only after the maintainer's go; after it merges, the CI release cuts 0.20.0
- ✅ Spend is measured from transcripts per leaf, and no leaf passed its cap without stopping. Leaf estimates add to $10.6 and caps to $21.2, and amendment A1's to $2.6 and $5.2; with the lead's $4–7, the campaign stays within the cap the maintainer approves

## Gotchas
- The two reviewed leaves stay on their branches until their review is answered; a finding is fixed on the leaf branch by the same builder, then the leaf merges.
- `needs_batches` changes the context digest of outcomes stored from mixed batches, so those miss reuse once. The commit body says so; it is not a regression.
- `cargo nextest run --workspace` does not run ignored guards. Docker guards run with `--run-ignored only`.
- A timing guard from observation rounds 05 (O10) and 06 (O15) that fails in a full run under load is rerun alone before it is called a regression, and the leaf report records both runs.

## Status
```mermaid
graph TD
    opencode_stop_guard[OpenCode stop guard]:::done
    job_refusal_record[Job refusal record]:::done
    needs_batches[Needs batches]:::done
    needs_refusal_code[Needs refusal code]:::done
    review[Review]:::done
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `opencode_stop_guard.md` | 📄 Leaf Task | ✅ Done |
| `job_refusal_record.md` | 📄 Leaf Task | ✅ Done |
| `needs_batches.md` | 📄 Leaf Task | ✅ Done |
| `needs_refusal_code.md` | 📄 Leaf Task | ✅ Done |
| `review/` | 📁 Directory | ✅ Done |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A1 | 2026-12-01 | [gap report](../../__reports__/m6_gaps/01-gap_refusal_code_v0.md) | [ "needs_refusal_code", "review_needs_refusal_code" ] | The approved gate's refusal code was narrowed away at a joint; carry it into the evaluate report |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
