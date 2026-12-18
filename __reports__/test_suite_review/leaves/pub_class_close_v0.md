# Leaf report: close of the second interlude (v0)

Branch `test/pub-classification`, tip after the pilot merge `f3e54c2d`. Roadmap
`__roadmap__/test-suite-interlude-2/`. Design [R05](../05-architecture_pub_classification_v0.md).

## Spend, measured from the transcripts

Measured with the rates of `__reports__/agent-token-costs/scripts/spend.py`, per transcript. The
coordinator's thread is split at the start of execution, and the pilot's at the joint-2 message.

| Who | Model | Estimate | Measured | Ratio |
|---|---|---:|---:|---:|
| Planning (coordinator, plan + R05 + roadmap) | Opus | — | $6.16 | — |
| Foundation implementer | Sonnet | $6 | $1.05 | 0.18 |
| Pilot implementer, joint 1 (classification table) | Sonnet | $12 (both joints) | $1.08 | — |
| Pilot implementer, joint 2 (code and guards) | Sonnet | | $3.19 | — |
| Pilot implementer, whole leaf | Sonnet | $12 | $4.27 | 0.36 |
| Pilot verifier | Sonnet | $2 | $1.10 | 0.55 |
| Coordination during execution (to this report) | Opus | $6 | $2.43 | 0.41 |
| **Execution total** | | **$26 + close $3** | **≈ $8.9** | **≈ 0.31** |

Every leaf came in under its estimate. The plan's estimates were sized on the first attempt's
projection, which counted every caller. A design table first, then code, cost about a third of
that.

## Cost per row and per guard (pilot)

| Measure | Count | Cost | Per unit |
|---|---:|---:|---:|
| Rows classified (joint 1: re-derive with the compiler, decide, write the table) | 45 | $1.08 | $0.024 / row |
| Guards moved or rewritten, each seen red (joint 2; 56 tip tests = 30 moved + 25 G8/G9 unchanged + 1 lib) | 30 (22 route A, 8 route B) | $3.19 | $0.11 / guard |
| Items narrowed or deleted (joint 2, same spend) | 27 internal + 4 forced + 2 deleted | | |
| Rows deferred by a ruling (D1, `Report` opaque) | 15 | $0 now | the cost moves to the later campaign |
| Verification (one pass, 16 mutants) | 1 leaf | $1.10 | ≈ 25 % of the implementer |

Route A and route B cannot be told apart in the transcript, since one agent wrote both in one joint.
What the report shows: route B guards needed an independent hand value each and a record-level
oracle. Two mutations did not turn a route B guard red at first (a refusal written in two places,
a mutant on a path the test does not run), and the implementer found both itself. Route A was a
move with an import change.

Fixed costs, which do not grow with rows: the two joints (one table to adjudicate, one doubt for the
maintainer), one verifier pass, one seam check and merge by the coordinator.

**What made it cheap.** The compiler served as the oracle: narrow every item of the group to
`pub(crate)` and run `cargo check --workspace --all-targets`, twice. The first pass gives the
non-test users. The second gives the test-only rows, the C4 facts (`private_interfaces`) and the
dead items (`dead_code`). The stale inventory column (R05 G8) did not matter.

## The later campaign's shape

What is left: 462 core rows in 13 groups, the 16 harness and driver rows, and the `Report`
opacity deferred by D1 (25 guards, about 1,900 lines, rewritten through the `AnalysisReport` record).

- **Leaf size.** One Sonnet leaf classified 45 rows and moved 30 guards for $4.3. A leaf of 60 to
  90 rows in groups without Docker fits a $8 estimate (cap $12). Groups whose guards need Docker get
  half that.
- **Order.** Pure groups first, where route A dominates and the method above transfers as is:
  `resolve` (47), `store` (28), `import` (20), `frames` (11), `tree` (11), `manifest` (6),
  `experiment` (4), `trace` (2), then `evaluation` (40). Then the process groups `supervise` (47)
  and `jobs` (52), then `runner` (65). `isolation` (129) comes last.
- **`isolation` needs a pilot of its own.** The analysis pilot ran no Docker. In `isolation`, route
  B means a container run. The first interlude's `run_in` guard needed a 300-line port, and its
  inventory column is stale for `isolation` (R05 G8). The foundation showed that one Docker guard
  moves cheaply once `test_support` exists. Pilot `isolation::container` (43 rows) alone, and size
  the rest of `isolation` from it.
- **Harness and drivers (16 rows).** One small leaf. candler-harness's unit tests cannot use
  `candler-test-driver` either (the same cycle rule), so it needs its own `cfg(test)` support
  module on the T4 pattern if a guard moves in.
- **`Report` opacity (D1).** One leaf, run with or just before M7b, because the analyze operation
  reshapes the same seam. Rewriting the 25 guards twice is the cost to avoid.
- **Per leaf, unchanged from this round:** the two joints, a doubt to the maintainer only when the
  criterion does not decide it, one verifier pass told what to attack, route B guards asserting on
  the record or another consumer-visible output, never on a field due to become private.
- **Projection.** About 462 rows at $0.02 to classify and about 0.7 guards per row at $0.11 each,
  plus 25 % verification and the fixed costs per leaf. That comes to roughly $50 to $70 for the
  core over 7 or 8 leaves. `isolation` is the uncertain term until its pilot measures it.

## Surfaced decisions, for their owner (unchanged from R05)

1. **The trace-context guard runs in no CI job.** `jobs::orchestrate::controls::tests::trace_context_first_event_…`
   is `#[ignore]` (it needs Docker) and in no filter of `.config/nextest.toml` or
   `.config/e2e-guards.txt`. The foundation ran it by hand: green, red under a `census_context`
   mutation, green again. Adding it to the filters is the contract owner's call. One new fact: the
   plan's suggested mutation (`min_by_key` → `max_by_key`) does not bite this guard; `frame + 1`
   does. `guard_trace_context_start` guards the `min`.
2. **Production `EnvironmentStep` syncs into a half-built environment.** When `ready` is absent,
   `uv sync --frozen` runs into the existing `.venv` as is. This is a product decision for the
   owner of evaluation preflight. No leaf learned anything new about it.

## Noted for the later campaign (out of this round's scope)

- `blocking::{unit_block_keys, holm_families, REPLICATES, LEVEL}` and `analysis::z_two_sided` are
  `pub` with no user outside the crate (the unused list). `z_two_sided`'s doc now names the private
  `ALPHA`.
- `struct Silent` is still written in `src/supervise/git.rs` and `src/runner/references.rs` (unit
  tests), and could take `test_support::events::Silent`. `ControlWorld` in
  `tests/it/guard_container_e2e/controls_e2e.rs` repeats most of the unit `World`.
- The leaf template's convention 6 (a target dir per leaf) and the shared dir of both interludes
  disagree. With leaves in sequence, one dir plus `cargo clean -p` at each new worktree worked.

## Verification of the round

- Full `cargo nextest run --workspace` on the tip (`c0beb955` plus this report): 836 passed, 31 skipped (the `#[ignore]` Docker guards), 0 failed, 80 s.
- `dirtree-rdm validate`: passes on every README and leaf of the campaign.
- Not run here: CI (Gates and container-e2e). Nothing is pushed until the maintainer says so.
