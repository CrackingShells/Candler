# Leaf report: close of the pub classification campaign (v0)

Branch `test/pub-classification`, never pushed. Roadmap `__roadmap__/pub-classification/`. The
criterion: `__design__/architecture.md` §Workspace "What a crate exposes". The interlude that
wrote it and the projection this campaign is judged against: [pub_class_close_v0](pub_class_close_v0.md).

## Verdict

Done, pending Eliott's push. Every test-only `pub` row of candler-core and the harness crates
has a verdict, a clause and a guard route in its leaf report. Every real-Docker guard of
candler-core lives in a lib `<module>::tests::e2e` module. The CI files list and run them
(amendment A3). All gates pass on the tip (below).

## Spend, measured from the transcripts

All figures come from `__reports__/agent-token-costs/scripts/spend.py`, one transcript per agent.
The coordinator row is the whole Opus thread: planning, the adjudications, every merge, the rigs
rulings and this close. Leaves re-sized by an amendment show their amended estimate, with the
original in brackets.

| Leaf | Estimate | Implementer | Verifier | Total | Ratio |
|---|---:|---:|---:|---:|---:|
| inputs | $5 | $7.04 | — | $7.04 | 1.41 |
| data | $6 | $4.97 | — | $4.97 | 0.83 |
| isolation_container (pilot) | $9 | $4.40 | $0.55 | $4.95 | 0.55 |
| evaluation_harness | $5 | $7.72 + $0.40 red runs | — | $8.12 | 1.62 |
| supervise | $7 | $3.72 | $0.77 | $4.49 | 0.64 |
| jobs | $7 | $5.15 | $0.82 | $5.97 | 0.85 |
| runner | $7 | $4.21 | $0.59 | $4.80 | 0.69 |
| isolation_gateway | $6 ($9) | $2.59 | $0.40 | $2.99 | 0.50 |
| isolation_model_image | $6 ($9) | $2.93 | $0.42 | $3.35 | 0.56 |
| rigs (A1, then A2: three agents) | $30 ($9) | A $9.14, B $3.20, C $4.17 | $0.91 | $17.42 | 0.58 of A2 |
| core and harness README drift (close) | — | $0.63 | — | $0.63 | — |
| **Agents** | $88 + verifiers | **$60.27** | **$4.46** | **$64.75** | |
| Coordinator (Opus, whole thread) | $11 (coordination $8, close $3) | | | $32.73, plus this commit | 2.98 |
| **Campaign** | **$82 planned, $123 ceiling** | | | **$97.48** | **1.19 of plan, 0.79 of the ceiling** |

What drove the overrun:
- **The coordinator, about 3× its estimate.** It carried every adjudication, every merge with
  its conflict resolution, the rigs rulings and many status turns in one Opus thread. Its
  estimate assumed short joints. The pilot measure had already pointed at this (log, level 1).
- **The rigs.** A1 created this leaf once the pilot showed that 27 of 44 pilot rows were held by
  the `tests/it` job rigs. A2 then re-sized it to three agents when the rigs map found that the
  harness crates' tests reached up into candler-core. Together these replaced the three isolation
  leaves' original $18 of margin.
- **Two leaves over 1.5×.** `inputs` stopped twice "at cap" while far below it: it read
  usage-note tokens, which measure context size, as spend. `evaluation_harness` stopped at 1.54×,
  after joint 2 had to rebase onto `jobs`, which had moved the same engine guard.

## Cost per row

Rows are the inventory counts, re-derived per leaf with the compiler. The rigs leaf owned no
inventory rows of its own: it carried the rows that other leaves held for it.

| Group | Rows | Agent spend | Per row |
|---|---:|---:|---:|
| Leaves with no real-Docker guard (inputs, data, evaluation_harness) | 185 | $20.13 | $0.11 |
| Leaves with real-Docker guards, before the rigs (isolation_container, supervise, jobs, runner, isolation_gateway, isolation_model_image) | 293 | $26.55 | $0.09 |
| The same, with the rigs that finished their held rows | 293 | $43.97 | $0.15 |
| Whole campaign, agents only | 478 | $64.10 | $0.13 |

The interlude's pilot cost $0.024 per row for the table and $0.11 per moved guard. Its projection
for the core alone was $50–70.

## What the code shows

Counted over the product sources of each crate (`crates/<crate>/src`, without `tests.rs`, `tests/`
and `test_support/`) at `origin/main` `7b2b9a52` and at the tip. These numbers cover interlude 2
together with this campaign. A declaration is a `fn`, `struct`, `enum`, `trait`, `type`, `const`,
`static` or `mod` line. "Public" means plain `pub`, and "crate-private" means `pub(crate)` or
`pub(super)`.

| Crate | Public, main | Public, tip | Crate-private, main | Crate-private, tip |
|---|---:|---:|---:|---:|
| candler-core | 1,362 | 713 | 224 | 834 |
| candler-harness | 166 | 157 | 2 | 10 |
| candler-harness-claude-code | 25 | 12 | 37 | 50 |
| candler-harness-opencode | 15 | 9 | 20 | 24 |
| candler, candler-schemas | unchanged | | | |

- **candler-core.** Its public declarations fell by 649. About 610 moved to crate-private, and
  about 40 left the product sources: the 23 dead items deleted under R-DEAD, plus test-only
  helpers that moved into tests.
- **The harness crates.** About 30 declarations went private.
- **The surface itself is smaller still.** These are declaration counts, not the reachable API.
  A `pub` item inside a private module counts as public here, so 713 is an upper bound on
  candler-core's API.
- **API rows.** The rows ruled API and documented (I5) number about 135, as the leaf tables give
  them. The tables differ in shape, so this figure is approximate. The leaf reports hold the
  row-by-row verdicts.

An earlier draft of this report gave "about 500" narrowed. It counted by kind and name, so
items sharing a name were counted once.

## Tests on the tip

| Run | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`, `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` | pass |
| `cargo nextest run --workspace` | 850 passed, 31 skipped |
| The e2e filter over `--lib --test it`, `--run-ignored only`, under the Docker lock | 25 passed in 286 s on Docker Desktop (b09 is Linux-only) |
| The Gates job's listing step, run locally | the filter in `nextest.toml` equals the file's; the listing differs from the file only by `b09_host_uid_sealable`, which is Linux-only |

Against the base `ef50f66e` (836 passed, 31 skipped), 14 more tests pass and the skipped count is the same. A moved guard keeps its count. The added tests are new lib guards: the `store::run` seal and attempt guards split from `guard_store`, the census test, the `collect_files` composition test under both real drivers, and the guards of `candler-test-std`'s start and lock readers. The leaves' filters ran on different bases, so the 14 are not attributed exactly to each leaf.

## The CI edit (A3)

Eliott lifted the rule that left the CI files to him, so the close made the edit in
`56653386`:
- **`.config/e2e-guards.txt`.** The filter is `test(/::tests::e2e::/) | (test(/^guard_cli_e2e::/) & !test(/^guard_cli_e2e::shim_refusals::/))`.
  It lists the 21 lib guards and the 5 `guard_cli_e2e` guards.
- **`.config/nextest.toml`.** The serial override repeats that filter. The b08/b09 parallel
  override still matches by `::container_run_e2e::`.
- **The workflows.** `ci.yml`'s listing step and `container-e2e.yml`'s run take `--lib --test it`.
  This brings the trace-context guards of the gateway and the controls back under CI.
- **The docs.** `CONTRIBUTING.md` and the `container-e2e.yml` header no longer name
  `guard_container_e2e`.
- **One side effect.** `jobs::runtime::tests::e2e::supervision_gates_e2e::supervisor_child` is a
  worker process re-run by name and is not ignored. It falls in the serial group in default runs.
  It is quick and runs alone there.

## Surfaced for their owners

None of these is a defect of this campaign. Each was found while classifying, and each needs a
decision this campaign did not own.

- **Never constructed or never read** (candidates for R-DEAD or for a consumer):
  - `PlanMode::Check`, `UserSpec::Host` and `GatewaySignal::ProbeFailed` are never constructed or
    produced.
  - `TraceFacts::FormatUnknown` appears only in tests.
  - `ExperimentLock::path` (API by R-AC's converse), `PlanOutcome.sealed` and the `MountSpec`
    observer are never read outside core.
  - `OutputSpec::File` and `Child::record` have no production caller.
- **Seams that only tests implement.** `JobHost`, and `DockerDriver`, which only core implements.
  `NetworkName` stays `pub` only because `DockerDriver` names it. If `DockerDriver` is not an
  extension point, both could go internal.
- **The Linux-only three.** `ZombieTick`, `become_subreaper` and `sweep_orphans` stay `pub`
  because their red run needs Linux. A Linux session can finish their classification.
- **Test support.**
  - `candler-test-driver`'s `Setup::collector` and `Case::{agent_wrote, harness_wrote}` serve only
    a stand-in collector in candler-harness's conformance tests.
  - `skill_repo` falls back to `temp_dir()`.
  - `candler-test-std::start::gone` reads every pid as gone against an unread start. This is now
    documented. One guard reads the start after the stop, which is correct there.
  - `test_support::scan::assert_clean` and `candler-test-std`'s `oracle::assert_clean` check the
    same thing at two input levels.
- **Out of scope by plan:** the `Report` opacity (D1, with M7b), and `EnvironmentStep`'s
  `uv sync`.

## History notes

- **Bisect with `--first-parent`.** The `evaluation_harness` commits `5faba0cb..7770c894` do not
  build one by one: folding them needed `git reset`, which was refused. Every merge commit builds.
- **`5b33c915`** (runner): its `BREAKING CHANGE:` footer misses the `StreamRead` and `gather`
  items it narrowed. The runner leaf report lists them.
- **`d994c731`** (rigs C) mixes a test move with a narrowing.

## PR body

Title: `merge(test-suite): keep only the API of each crate public`

**Why**

`candler-core` exposed several hundred items whose only users outside the crate were tests. A
consumer could not tell the operations it may rely on from the steps of how core carries them out,
and every such item froze an implementation detail into the public surface. This branch writes
the rule for what a crate exposes and applies it to every crate of the workspace.

**Changes**

- **The criterion** (`__design__/architecture.md` §Workspace "What a crate exposes"). An item is
  API when it is one of: an operation, or its input, result, record or error; a documented entry
  point; an extension point a consumer implements; or a type an API signature names. Everything
  else is internal. Tests are not consumers.
- **A crate-internal test-support module.** `candler-core` has a `cfg(test)` `test_support`
  module. Its files are one source for the lib's unit tests, the `it` test binary and
  `candler-test-core`.
- **Every test-only `pub` item classified,** about 480 rows across `candler-core`,
  `candler-harness` and the two drivers:
  - candler-core's public declarations fall from 1,362 to 713, and the harness crates lose about
    30;
  - 23 dead items are deleted;
  - each API item kept has a doc comment and a README row.
- **Guards follow the code.** A guard of an internal step now sits beside it, in a lib
  `tests.rs`. A guard of an operation drives it from `tests/`. Each moved guard was seen red once
  under the mutation it names, or shown by a normalised diff to be a verbatim move.
- **Real-Docker guards in the lib.** `candler-core`'s real-Docker guards moved from the `it`
  binary's `guard_container_e2e` into lib `<module>::tests::e2e` modules. The e2e filter, the
  nextest serial group, the Gates listing and the container-e2e run now cover the lib binary. That
  also brings the controls trace-context guard back under CI.
- **No upward test edges.** The three harness crates no longer dev-depend on `candler-core`. A
  test that needs two layers lives in the higher crate.
- **`Runtime` is opaque.** Its fields are private, and a `store()` accessor serves the
  `supervise` command.

**Hard parts**

- **The `tests/it` job rigs.** These are fixtures that built `Runtime`, slots, docker fakes and
  sealed runs by hand, and they held many items `pub`. They became lib test support, or they now
  write stored state the way a consumer does, through `RunWriter`.
- **One liveness probe.** Process liveness is judged by a start-time reader in `candler-test-std`
  that is independent of the supervisor's own. Previously the supervisor's reader served as its
  own oracle.
- **Concurrent Docker runs.** Parallel e2e runs race on shared image builds, so the serial group
  is required.

**Breaking changes**

Every narrowing commit names its items in a `BREAKING CHANGE:` footer. No item a consumer of an
operation needs was made private. Out-of-tree code that called core's internal steps directly
will not compile.

**Not covered**

- **The `Report` opacity.** It is ruled internal and deferred to the M7b work.
- **The three Linux-only supervisor items** (`ZombieTick`, `become_subreaper`, `sweep_orphans`)
  stay `pub`, because their red run needs Linux.
- **Bisect.** A short run of commits in the `evaluation_harness` leaf does not build one by one,
  so bisect with `--first-parent`. Every merge commit builds.
- **`b09_host_uid_sealable`** is Linux-only. It appears in the e2e list but runs only on the
  Linux engine.

**Observations**

- **Never constructed or never read:**
  - `PlanMode::Check`, `UserSpec::Host` and `GatewaySignal::ProbeFailed` are never constructed or
    produced.
  - `TraceFacts::FormatUnknown` appears only in tests.
  - `PlanOutcome.sealed` and `ExperimentLock::path` are never read outside core.
  - `OutputSpec::File` and `Child::record` have no production caller.
- **`JobHost` and `DockerDriver` are implemented only inside core.** If they are not extension
  points, they and `NetworkName` can go internal.
- **`candler-test-driver`'s `Setup::collector` and `Case::{agent_wrote, harness_wrote}`** serve
  only a stand-in collector.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
