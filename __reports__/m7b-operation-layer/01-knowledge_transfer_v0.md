# M7b, one operation layer: knowledge transfer

**For:** whoever builds the MCP server (M7c, M7d) or uses `candler-core` as a library.
**State:** the work is on `refactor/m7b-operation-layer`. It is not on `main` until its pull request merges.

## What there is now

Every verb of the `candler` binary calls one function of `candler_core::ops`. The binary parses
arguments, calls the operation, and prints the record it returns. The CLI, the coming MCP server and
a library user therefore get the same behaviour, records and refusals.

```mermaid
graph LR
  CLI[candler binary] --> OPS[candler_core::ops]
  MCP[MCP server, later] -.-> OPS
  LIB[library user] --> OPS
  OPS --> HOMES[jobs, experiment, evaluation, analysis, import, store]
  OPS --> REC[candler-schemas records]
```

- An operation takes a `Context` (directory, store, harness drivers) and a request, and returns a
  tagged record or an `OpError`. It never reads the process's own directory. Docker, the gateway,
  git and the configuration files still read the process environment.
- A file of `ops/` only strings calls together. The logic lives with its subject (`jobs`, ...).
- `guard_api_only` fails when the binary reaches past the operations. `guard_op_parity` holds each
  verb's output equal to its operation's record, and its refusals alike.
- The binary's source lost about 3,650 lines net. The core gained about 5,200, documentation and
  examples included.

## What changed for a user

| Verb | Before | Now |
|---|---|---|
| `run` | the bare job id | `job-started/1`; the id is in `job`. `--format text` prints the bare id |
| `resolve` | an untagged record over several lines | `resolution-report/1` on one line |
| `kill` | text lines | `kill-report/1`; `--format text` keeps the lines |
| `evaluate` | an untagged record | `evaluate-report/1`; `--format text` keeps the old form |

For a user of the library, the steps of an operation are private now: the docker driver, the image
service, the job host, the run planner, the reference and pin code, and the plug-in registry. The
crate exposed 410 items and exposes about 224. What stays public is what an operation takes or
returns, the documented entry points and the extension points.

One use is lost. A program with its own harness driver can no longer supply its own base image: the
driver has to name an image that `candler-core` ships. Before, it could build the image service
itself. The architecture document expects such a driver to be contributed or built in.

## Evidence

| Check | Result |
|---|---|
| Whole suite | 904 passed, 31 skipped |
| Every real-Docker guard that runs on macOS (25) | 25 of 25 |
| Golden guards on the 240-run corpus | 15 of 15 |
| Old binary (`934bc9c2`) against new, `ingest` of the corpus | same output, same 8,210 files |
| Old against new, the read verbs on a real store and on the corpus | identical output, exit codes and store |
| Old against new, `diff` with 478 changed verdicts and an equivalence file | identical |
| Every verb with a record, by hand, against its published schema | valid, but for `analyze` (below) |
| Installed from the packages, one job on Docker | passed |

`inspect <job>` reads every manifest of the store. It takes about 45 ms with 240 runs, against 10 ms
with one, so it grows by roughly 0.15 ms per run. An index is not worth it at this size.

## What went well

- **Behaviours pinned first.** Level 0 only wrote tests of what the verbs did. Each later leaf moved
  code under them.
- **A design note before code.** Each implementer sent signatures and homes first. Wrong homes were
  corrected in a message, before anything was built.
- **The same reader after levels 2, 3 and 4.** It found what no leaf review could see: a supervisor
  that started in its caller's process directory.
- **Two binaries on one store.** Comparing old and new output on real data covers what no one
  thought to write a test for, for almost no cost.

## What cost more than it should

- **A comparison that did not test what it claimed.** The synthetic verdict changes first flipped
  nothing, and the first equivalence rule listed no rows. Both runs said "identical". Read the counts
  of such a check, not only its verdict.
- **The list of tests that use a hidden item was too short.** The report on the public surface named
  three; about ten did. Search the tests for each item before estimating a leaf that hides it.
- **A released code was nearly removed.** Hiding the image service deleted the row of a code nothing
  raised. The table of codes is append-only, and only the review noticed: no test compares it with
  the last release.
- **CI's own steps were run late.** A dead documentation link in a test crate sat on the branch from
  level 1 to the end, because each level documented only the crates it changed. Run the steps of
  `ci.yml` as they are written once per level.
- **The lead's own session** is about two fifths of the spend.

## Spend

| Level | Predicted, USD | Actual, USD |
|---|---|---|
| 0, pin what the verbs do | 14.2 | 10.9 |
| 1, the context and the refusals | 6.2 | 4.3 |
| 2, the reading verbs | 15.7 | 14.2 |
| 3, stop and start a job | 18.1 | 15.0 |
| 4, evaluate | 6.0 | 4.3 |
| 5, hold the boundary | 5.2 | 3.0 |
| 6, hide the steps | 9.0 | 9.5 |

The table leaves out the readings across levels and the agents no prediction named.

Total, with the lead: about $127 of a limit raised from $120 to $150.

## Follow-ups

**For the contract work (M7c).**
- The published schemas drop `null` from nullable fields: `analyze` prints `omitted: null` where
  `analysis-report` asks for a string, and `experiment-list` has the same fault in `store`. Both are
  on `main` already. The four records added here are not affected.
- A run whose store is given through `Context::store` records no explicit `store.root`; `resolve`
  records one.
- `ps` and `inspect` word the state `starting` differently after a launch that failed early, and a
  job directory without a record is `unreadable` for `ps` but `starting` for `kill`.

**For library users.** A way for a driver to bring its own base image, if someone needs one: a field of
`Context`, or an operation.

**Behaviour to settle.**
- `wait` never returns for a job that died before its `job.started` event.
- If starting a supervisor times out, the child is left running.
- A crashing plug-in yields `not_measured` rather than an error.
- A raw import with a driver that has no reader is refused in the words of a rules file.

**Tests and tooling.**
- No test checks that a code of the last release is still in `docs/contract/codes.toml`.
- This milestone added 48 tests and removed none. 12 of them were mainly useful while the logic
  moved; the count per release and where to cull are in
  [the test count report](../test_suite_review/06-findings_test_count_by_version_v0.md).
- CI runs no doctests, so the examples of the operations are checked only by hand.
- `guard_api_only` cannot see a store read directly, a record under an import alias, or JSON built
  with `format!`.
- No test holds the order of the early refusals (file, configuration, store, settings, inputs,
  driver), nor the 24 s bound on ending an evaluation.
- `guard_cli_kill` leaves temporary directories. `with_capture` in `test_support` is unused.
- `RecoverError::Unavailable` and `JobViewError::Unavailable` are never raised. They stay because a
  test compares the errors with the table of the completed `m3-lean-cli` roadmap.
- A few tests hold real deadlines and fail on a very busy machine: three `wiring_stop_*` tests, and
  `every_failure_path_of_an_evaluator_is_accounted_for`, whose script has 2 s to answer. Each passed
  when the machine was quiet.

**Code still in the wrong home.** `ops/evaluate.rs` (`completed`, `job_failure`, `runs_of_job`)
belongs in `jobs`; `find` in `ops/inspect.rs` and `traces` in `ops/ingest.rs` are logic too.

## For the MCP server

Start from the module documentation of `candler_core::ops`. Each operation has a compiled example.
Operations do their work on the thread that polls them: run large imports and analyses with
`spawn_blocking`. A server that starts jobs is their parent; `ps`, `wait` and `kill` collect the ones
that ended, so it needs no reaper of its own.
