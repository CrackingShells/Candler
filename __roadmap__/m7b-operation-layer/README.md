# M7b operation layer

## Context
The campaign of milestone M7b ([spec](../candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/api/m7b_operation_layer.md)). Every consumer of Candler must go through `candler-core`'s API, and today it cannot: reading a request, starting, stopping and following a job, and building most records happen in `crates/candler/src/`; four verbs have no record; and the binary already holds the same logic several times. M7d (the MCP server) wraps the operations built here and returns the same records and refusals.
- **It is a refactor.** `run`, `kill`, `resolve` and `evaluate` change their output, and one defect is fixed (a long-lived caller keeps a dead supervisor). Everything else behaves as before: exit codes, refusal codes and texts, and the id `evaluate` prints on stderr.
- **Order.** Depth gives it: a piece moves only after everything it calls. Related leaves form a chain, so that what one implementer learned reaches the one who reuses it. A: `operation_contract`, `caller_context`, `api_boundary`, `public_surface`. B: `pinned_behaviours`, `job_reading`, `job_stopping`, `evaluate_operation`. C: `experiment_request`, `resolve_operation`, `job_launch`. D: `stored_results`, `ingest_and_experiments`.
- **Starting point.** `origin/main` at `934bc9c2`, where the suites of the crate `candler` give 180 passed and 8 ignored. The facts below come from reading that commit.

## Reference Documents
- [R01 Architecture](../../__design__/architecture.md) — §Operation API, §What a crate exposes, §Refusals: the operations, which items may be `pub`, and how a refusal answers
- [R02 M7 re-plan](../../__reports__/m7-mcp-server/03-findings_m7_replan_v0.md) — why the operation layer comes before the MCP server
- [R03 CONTRIBUTING](../../CONTRIBUTING.md) — commit types, the `schemas` commit rule, what a breaking change states
- [R04 Leaf template](../leaf_template.md) — the conventions every leaf here follows

## Goal
Each verb is "parse arguments, call the core, print the record", and a library user can do whatever the CLI does.

## Pre-conditions
- [x] `[nl]` The maintainer approved the plan (2026-12-26)
- [x] `[cmd]` `git merge-base --is-ancestor 934bc9c2 refactor/m7b-operation-layer` succeeds
- [ ] `[cmd]` `df -h /System/Volumes/Data` shows at least 40 GiB free before each level, and `docker info` succeeds before level 3

## Success Gates
- ⬜ Each data verb prints a `candler-schemas` record built by an operation of `candler_core::ops`, and a parity test per verb holds it
- ⬜ `resolve`, `run`, `kill`, `ingest` and `evaluate` each return a record
- ⬜ `guard_api_only` fails when the binary builds a record or reaches the core outside the API, and was seen red under a bypass of each kind on a scratch branch
- ⬜ Each operation is documented as a library call
- ⬜ The packaged build stays green, and `run` uses the Docker build contexts in `candler-core`
- ⬜ Each row of the homes table below has exactly one implementation, shown by a search per row

## Gotchas
### One home per concept
Decided here so that no implementer has to invent one.
- **The core gets no `common`, `util` or `helpers` module.** A file under `ops/` only strings calls together; logic goes to the module that owns the concept. Items stay private to the crate unless an operation's signature needs them. A new home, a new public item or a change to this table goes through the lead.
| Concept | Exists today | Home after M7b |
|---|---|---|
| Read an experiment file | 4 readers: `run`, `resolve`, `analyze`, `ls` | one in `candler_core::experiment`; each caller keeps its own refusal |
| Count started and ended runs | 4 folds over the event log: `ps`, `watch`, `evaluate`, `jobs/lost.rs` | one incremental fold beside `JobEvents`, from `watch`'s `Progress` |
| List the jobs of a store | 3: `ps`, `kill`, `reap_lost_jobs` | one on the store layout, built on `store::visible_names` as `Store::runs` is; callers keep their own treatment of bad names |
| Wait for a job, recovering a lost one | 2 loops: `watch`, `evaluate` | one in `jobs`; `events` and `wait` are two uses of it |
| Word a job's state | `ps`, reused by `inspect` and `kill` | one in `jobs` |
| Start a supervisor | 2: `run`, `evaluate` | one beside `detach`; the environment policy is an argument |
| Collect an ended supervisor | `evaluate`; core has `reap_one` | `reap_one`, behind the identity check `kill` builds from `job.json` |
| Discard events | 3 types: `preflight`, `resolve`, `orchestrate/controls.rs` | one beside `EventSink` |
| Harness name of a job's resolution | 2 walks: `supervise.rs` and `jobs/orchestrate/controls.rs` | one function on `JobSpec`'s first resolution in `controls.rs`, returning the harness value; `supervise` takes its name from it |
| Wrap an error with its verb | 5 local `failed` functions | `OpError::failed`, called directly |
| Parse `--set` | 2 copies | one, in the CLI |
| Load the outcome selection | `common.rs` | beside `evaluation::selection::select` |
| Pick an evaluator | `common.rs` | beside `analysis::report::choose_evaluator` |
- **Reuse**, under `crates/candler-core/src/`: `JobEvents::tail` (`jobs/events.rs`), `lost::classify` (`jobs/lost.rs`), `recover_job_dir` (`jobs/runtime/session.rs`), `detach` (`jobs/runtime/detach.rs`), `mint_job_id` (`jobs/runtime/launch.rs`), `reap_one` (`jobs/runtime/reap.rs`), `visible_names` (`store/mod.rs`), `EventSink` (`supervise/mod.rs`), `select` (`evaluation/selection/select.rs`), `choose_evaluator` (`analysis/report.rs`).
- **Errors.** `ops` depends on the modules, not the reverse. A lower function returns its module's own error, or an `OpRefusal` when it only refuses, and the operation adds the verb. It returns `OpError` only when it mixes the two. No new error type for a move.
- **Cost stays what it is today.** An operation opens the store once and reads each file at most once; a follower reads only the new part of the log. A move adds no pass over the store or the log, and no cache.
### What moves, file by file
| File in `crates/candler/src/` | Moves to core | Stays in the CLI |
|---|---|---|
| `main.rs`, `commands/term.rs` | – | all |
| `drivers.rs` | the registry type and its methods, renamed `Harnesses` (core already has a `Registry`) | the list of two drivers |
| `commands/mod.rs` | `CliError`, `Carried` | output arguments, `write_record`, exit codes and their help |
| `common.rs` | store lookup, config and resolver loading, run selection, evaluator lookup | `StderrSink`, passed in as an `EventSink` |
| `preflight.rs` | all, with its 3 unit tests | – |
| `resolve.rs` | experiment reader, plugin-directory failures, failures document | arguments, `parse_field` (one copy), text |
| `run.rs` | declared inputs, sidecar build, job plan, environment allowlist, launch | arguments, printing |
| `evaluate.rs` | launch, polling and recovery, log tail, reading the report, a failed job's refusal | arguments, Ctrl-C, exit decision, id on stderr |
| `kill.rs` | target list, `stop_job`, per-job outcome | arguments, confirmation, text |
| `ps.rs` | row building, recovery wording, progress count | arguments, text |
| `watch.rs` | tail, follow and recover loop | arguments, printing, closed-pipe handling |
| `inspect.rs` | target lookup, run and job records, transcript reading | arguments, text |
| `ls.rs` | store walk and listing | arguments, line text |
| `ingest.rs` | rules file, reader check, run folders, traces | arguments, hidden `import` alias |
| `diff.rs`, `show.rs`, `analyze.rs` | loading runs, building the record | arguments, text, CSV and TOML, `diff`'s exit 1 |
| `supervise.rs` | control contexts, `orchestrate_here`, `run_job`, upstream CA lookup | hidden arguments, build identity (`build_infra.rs`) |
| `refusal.rs` | 15 of the 17 refusals, field-path helpers, record building | `KillNotConfirmed`, `UsageInvalid`, rendering |
### Behaviours the move must not break
1. **Dead supervisors.** The supervisor is a child of the process that started it. A long-lived caller would leave a zombie, and `kill` would wait its whole grace period. `kill`, `list_jobs` and `wait` collect it themselves, after checking the recorded pid and start time.
2. **Ctrl-C in `evaluate`.** Before the job exists it ends the command; afterwards it stops the job cleanly. The CLI installs its handler between `prepare` and `start`.
3. **One launch path** for `run` and `evaluate`, each with its own environment policy: the allowlist for `run`, the whole environment for `evaluate`.
4. **Refusal order in `run` and `resolve`.** The first problem reported today stays the first.
### What every implementer is told
> **You are not alone.** Others build on what you leave: the next agent in this roadmap, the MCP server after it, then everyone who reads or runs this code. Work that passes its tests but leaves a second helper, a dead branch or a slower loop is not finished; it moves the cost to them.
> 1. **Think before writing.** Read your leaf's rows of "One home per concept" and the code they name. Send the lead a short note: what you will reuse, what you will delete, which new items you need and why nothing existing serves. Write code after the answer.
> 2. **Search before each new function, type or constant**, with colgrep, by behaviour and not by name. Extend what exists if it fits.
> 3. **Move, don't copy.** The old code goes in the same commit. No wrapper that only forwards, no alias, no "for now".
> 4. **A failed attempt leaves nothing behind.** If an approach fails twice, drop it entirely and report what you learned. Never build a second approach on the remains of the first.
> 5. **If the roadmap is wrong, say so and stop.** Don't work around it.
> 6. **Leave the next agent a clear path:** what you added, where, and what they should call.
### The contract of a step
- **A `refactor` step.** Before: a test holds each behaviour being moved. After: the workspace compiles; the suites that own the behaviour pass with their files unedited; the concept exists once, in its fixed home, and every former copy is deleted in the same commit; the CLI's record equals the operation's.
- **A `feat(cli)!` step.** The new assertion fails before and passes after, `--format text` prints what it printed before, and the commit body states the migration.
- **A consistency check** that starts with `! git grep` fails on the base, where the old item still stands.
- **Growth in production lines is explained** in the leaf report. The count is a hint, never the gate.
### How the campaign runs
- **Roles.** The lead does not implement. Leaves go to `murmuration-software:implementer` agents, each leaf in its own worktree from `/leaf new m7b/<leaf> --base refactor/m7b-operation-layer`. One `murmuration-software:reviewer` judges each build leaf once. One further reviewer, the same each time, reads the merged diff after levels 2, 3 and 4 for what no single leaf shows; its last read is the closing review. What it finds is fixed by the agent that wrote it before the next level starts.
- **Along a chain**, an implementer goes on to the next leaf only while its context is small (about 150k tokens). Otherwise a fresh one starts from the predecessor's report and may message it. Measured at level 0: an agent ends a leaf with about 270k tokens in context, all read again at each call, so carrying it through a whole chain would cost about $50 more than fresh starts over the campaign.
- **Level 3** runs `resolve_operation` and then `job_launch` with one agent, so at most three agents and three builds run at once.
- **Shared machine.** Every cargo command sets `RUSTC_WRAPPER=sccache` and `CARGO_TARGET_DIR=<project>-worktrees/.targets/<slug>`, the directory `/leaf new` prints. The lead removes worktree, target and branch at the merge. Each agent works in its own scratch subdirectory and removes it. Docker is never pruned.
- **Tests.** During a leaf, the suites that own the touched code, and `cargo check --workspace --all-targets` after a public type changes. The merges of `job_stopping`, `job_launch` and `evaluate_operation` also run the ignored Docker guards of kill, run and evaluate. The full suite runs once, before the pull request.
- **Skills.** `rust-conventions` before any `.rs` edit, `designing-tests` before any test, `colgrep-mcp:colgrep-search` for any search of this repository.
- **Conflicts.** Parallel leaves share `mod` lines, `commands/mod.rs`, `guard_op_parity.rs` and the generated contract pages. The lead resolves them at each merge and regenerates the pages.
- **Contract pages.** Output records such as `job-list/1` have no page of their own; the four new ones have a schema file and a row in the schema README. The pages change only through the refusal rows and the generated versions.
- **Nothing is pushed**, no pull request opened and nothing merged to `main` without the maintainer's go.
- **Spend.** About $58 for the leaves with their reviews, $7 for the seam reader, $25 for coordination: about $90. The lead stops and reports at $120.
### Not in this campaign
Refusals that report `candler.internal` for want of a code (M7c); refusal texts that name CLI flags (M7d); the contents of existing records; how `inspect <job>` finds its runs, which reads every manifest and is measured for the follow-up list; the MCP server (M7d); the spending ceiling (M7i).

## Status
```mermaid
graph TD
    pinned_behaviours[Pinned behaviours]:::done
    operation_contract[Operation contract]:::done
    context[Context]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `pinned_behaviours.md` | 📄 Leaf Task | ✅ Done |
| `operation_contract.md` | 📄 Leaf Task | ✅ Done |
| `context/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
