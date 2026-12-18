# Test-only `pub` items classified by design — Architecture Analysis (v0)

Date: 2026-12-17

The second, small interlude. It acts on the open row of [R04](04-architecture_interlude_v0.md)
§Narrowing (I.3): the `pub` items whose only users outside their module are integration tests.
Checked against origin/main `7b2b9a52`, which holds the first interlude's merge (#95, `6e3e8cc4`).
It runs before campaign 2 ([R03](03-knowledge_transfer_campaign1_v0.md)), whose plan it does not
touch. Roadmap: `__roadmap__/test-suite-interlude-2/`.

## Executive Summary

- **Problem.** About 517 candler-core `pub` items, plus 16 in candler-harness and the two drivers,
  are used outside their module only by tests under `tests/`
  ([pub_inventory_v0](leaves/pub_inventory_v0.md)). Some are API that no consumer calls yet
  (`EffortLevel::from_text`). Others are steps of an operation that were made `pub` so a test could
  reach them (`holm_groups`). A first attempt narrowed by caller count, projected 10× its budget and
  was dropped from history ([interlude_close_v0](leaves/interlude_close_v0.md)).
- **Proposed change.**
  1. A written criterion that decides API or internal by design, against the README's consumers.
  2. One crate-internal test-support module in candler-core (`#[cfg(test)]`, `pub(crate)`), so a
     guard that moves beside the code does not bring its own copy of a helper.
  3. One pilot module group (`analysis`) classified and moved, to measure the real cost per row.
  4. A close leaf that shapes the later campaign from that measure.
- **Non-goals.** The other module groups and the 16 harness and driver rows. candler-schemas (the
  wire contract plugins pin). Unused `pub` items. The `candler` binary's own `pub` items. The
  operation layer itself (M7b, unmerged branch `rdm/m7-replan`). Campaign 2.
- **Biggest risks.** An item a consumer needs is made private. A moved guard stops biting. The
  pilot under-measures the Docker-heavy groups.
- **Validation.** The pilot's classification table is adjudicated before any code changes. One
  Sonnet verifier attacks the pilot. Every moved guard is seen red once. CI's test count is
  compared with main's.

## Verified facts (origin/main `7b2b9a52`)

| # | Fact | Where |
|---|---|---|
| G1 | The README's purpose paragraph names the consumers: "two equal halves behind one operation API … A library, a lean CLI and an MCP server are thin surfaces over that API." | `README.md` |
| G2 | architecture.md names the operations: `resolve`, `run`, `ingest`, `evaluate`, `analyze`, `jobs`/`events`/`cancel`, `show`/`inspect`, `diff`. The core README §Public modules names the module entry points (`Store`, `FrameReader`/`FrameWriter`, `normalise`, `import`, `Supervisor`, `Resolver`, …). | `__design__/architecture.md` §Operation API, `crates/candler-core/README.md` |
| G3 | There is no operation layer on main. The CLI reaches about 40 core module paths directly (`jobs::runtime`, `store`, `resolve::steps`, …). M7b plans it. | `crates/candler/src/`, branch `rdm/m7-replan` |
| G4 | A crate's own unit tests cannot use `candler-test-core` or `candler-test-driver`: Cargo would link a second candler-core (R04 I5). `candler-test-std` is fine. | AGENTS.md §Tests |
| G5 | `jobs/orchestrate/controls/tests.rs` (421 lines) holds its own Docker world: `docker()`, `image_id`, `random_job`, a silent `EventSink`, a `World` that removes its images on drop. These duplicate `tests/it/support/{gateway.rs,test_image.rs}`. | `crates/candler-core/src/jobs/orchestrate/controls/tests.rs` |
| G6 | The repo already shares test support by path: `tests/it/support/test_image.rs` is included by path from the core's and the binary's test crates, and so uses only the public surface of `candler_core`. | `crates/candler-core/tests/it/support/test_image.rs` |
| G7 | Rows per group (core): `analysis` 55, `runner::exec` 43, `isolation::container` 43, `isolation::gateway` 29, `jobs::orchestrate` 27, `supervise::spawn` 24, `resolve::steps` 24, `isolation::{model,image}` 20 each, `evaluation::client` 14, smaller groups after. By top module, `isolation` holds 129. | pub_inventory_v0 |
| G8 | The inventory was built at `f8c5d499`. Its test-user column is stale for `supervise`, `jobs::runtime` and `isolation`, and three rows need a manual re-check (`JobSession::close`, `Child::stop_handle`, `Child::wait`). | pub_inventory_v0 |
| G9 | The pilot's guards resolve on this tip: the lib binary holds 1 `analysis::` test; the `it` binary holds 27 `guard_stats*`, 25 `guard_analysis*` and 5 `guard_known_truth` tests. `analysis` guards built on `candler_test_core::fixtures::analysis`: `guard_analysis_report`, `guard_analysis_summary`, `guard_known_truth`, and the binary's `guard_analyze`. | `cargo nextest list -p candler-core` |
| G10 | The trace-context guard `jobs::orchestrate::controls::tests::trace_context_first_event_is_the_first_request_with_tools_on_both_harnesses` is `#[ignore]` (needs Docker) in the lib binary. It matches neither the serial filter of `.config/nextest.toml` nor the `# filter:` line of `.config/e2e-guards.txt`, which name only `it`-binary tests. No CI job runs it. | `.config/nextest.toml`, `.config/e2e-guards.txt` |
| G11 | `EnvironmentStep`'s `Job::run` returns when the `ready` marker exists; otherwise it runs `uv sync --frozen --project <dir>` with `UV_PROJECT_ENVIRONMENT=<digest>/.venv` into the directory as it is. The #95 fixture with that shape was changed to rebuild from an empty directory after CI's cache left a venv without `pyvenv.cfg`. | `crates/candler-core/src/evaluation/registry/environment.rs` (about lines 204–247) |

## Current State

```mermaid
graph LR
    subgraph core[candler-core src]
        API[documented entry points<br/>Store, Resolver, Supervisor…]
        STEP[operation steps made pub<br/>holm_groups, create_argv, EndInput…]
        CT[controls/tests.rs<br/>own Docker world]
    end
    subgraph tests[candler-core tests/it]
        SUP[support/gateway.rs, test_image.rs]
        G[guards]
    end
    TC[candler-test-core fixtures]
    CLI[candler CLI]
    CLI --> API
    CLI --> STEP
    G --> STEP
    G --> SUP
    G --> TC
    CT -. duplicates .-> SUP
```

## Proposed State

```mermaid
graph LR
    subgraph core[candler-core src]
        API[API: documented, pub]
        STEP[internal: private]
        TS[test_support/<br/>cfg test, pub crate]
        UT[tests.rs beside the code<br/>route A guards]
    end
    subgraph tests[candler-core tests/it]
        G[route B guards<br/>through API]
        SUP[support/]
    end
    TC[candler-test-core fixtures]
    UT --> STEP
    UT --> TS
    G --> API
    G --> SUP
    G --> TC
    SUP -. includes by path, if the probe holds .-> TS
```

## Key Flows

The pilot runs in two joints, so no code changes on an unadjudicated verdict.

```mermaid
sequenceDiagram
    participant I as Implementer (Sonnet)
    participant C as Coordinator
    participant E as Eliott
    participant V as Verifier (Sonnet)
    I->>I: re-derive the group's rows on the tip (compiler as oracle)
    I->>C: table: item, verdict, criterion clause, route
    C->>C: adjudicate each row against the criterion
    C->>E: genuine doubts only
    E-->>C: ruling
    C-->>I: adjudicated table
    I->>I: narrow, document, move guards; each guard seen red once
    I->>C: leaf report
    C->>V: attack (a) wrongly private, (b) lost Bite, (c) duplicated helper
    V-->>C: findings
```

## Contracts & Invariants

### The criterion (wording the foundation leaf writes into architecture.md §Workspace)

An item is **API** when a consumer the README names needs it to use candler-core: a library user
doing execution or evaluation, or a surface (the CLI today, the MCP server later). It is API when it
is one of:

| Clause | API item | Example |
|---|---|---|
| C1 | an operation, its input, its result or record, or its error | the `analyze` result |
| C2 | a module entry point the core README or architecture.md documents | `Store`, `Resolver` |
| C3 | an extension point a consumer implements | `EventSink` |
| C4 | a type that appears in the signature of an API item, so it stays nameable | `EffortLevel` (and its `from_text`) |

An item is **internal** when it is a step in how core carries out an operation: a statistics step
(`holm_groups`, `jackknife_acceleration`), an argv builder (`create_argv`), the input of a private
decision (`EndInput`), a constructor only the orchestrator wires.

Invariants:

- **I1.** Tests are not consumers. Neither a caller count nor test convenience decides a verdict.
- **I2.** The target is the design (ruling Q1): the operations, the documented entry points, the
  extension points and the types they name. Today's set of `pub` modules is not the target, so the
  verdicts survive M7b.
- **I3.** An internal item's guard takes route A (moves to a sibling `tests.rs`, reached by one
  `#[cfg(test)] mod tests;` line; the route for a private decision over facts) or route B (drives the
  operation or entry point that uses the item and stays in `tests/`). Route B wins wherever a consumer
  path exists, since AGENTS.md judges a change by a consumer's path.
- **I4.** A moved or rewritten guard keeps its `Guards:`, `Oracle:` and `Bite:` lines and is seen red
  once under its Bite.
- **I5.** A kept API item gets a doc comment saying what a consumer uses it for, and its module a row
  in the core README §Public modules if it has none.
- **I6.** A doubtful item goes to the coordinator, then to Eliott. It is never kept `pub` "to be safe".
- **I7.** Narrowing is breaking: each such commit carries a `BREAKING CHANGE:` footer, and the release
  is one minor bump of the core line.

### The test-support module

```text
crates/candler-core/src/lib.rs        #[cfg(test)] mod test_support;
crates/candler-core/src/test_support/ pub(crate) helpers that ≥ 2 moved guards need
```

- **T1.** Compiled only for tests. Nothing in it is reachable from a production build.
- **T2.** It holds only what more than one guard needs. Nothing speculative.
- **T3.** Core reads nothing outside its own package, so it stays publishable.
- **T4 (probe).** With `#[cfg(test)] extern crate self as candler_core;` at the crate root, a support
  file written against the `candler_core::` path compiles unchanged in-crate, included by path from
  `tests/it/support/`, and included by path from `candler-test-core`. Then one source serves all
  three. A file that needs a `pub(crate)` item stays in-crate only.
- **Error model.** If the probe fails to compile in any of the three places, the module stays
  in-crate only, and each remaining duplicate is named in the foundation's leaf report. No other
  scheme is invented in this round.

## Alternatives Considered

| Decision | Options | Chosen | Tradeoff accepted |
|---|---|---|---|
| What decides API | (a) caller count; (b) today's `pub` modules; (c) the design target | (c), ruling Q1 | Verdicts run ahead of M7b: some API items have no consumer call until the operation layer lands. |
| Guard of an internal item | (a) keep the item `pub` for the test; (b) route A only; (c) route B where a consumer path exists, else route A | (c) | Route B guards are slower and need more support; route A guards see one step, not the consumer's path. |
| Shared support for unit tests | (a) each `tests.rs` brings its own; (b) a `test-support` feature (removed by #95); (c) one `cfg(test)` module, single source by path if the probe holds | (c) | The by-path include is an unusual idiom, kept to one directory and stated in its module doc. |
| Pilot group | `analysis`, `runner::exec`, an `isolation` group | `analysis`, ruling Q2 | No Docker, both kinds of route A (pure statistics; guards on `fixtures::analysis`). It under-measures `isolation`; the close leaf says whether that needs its own pilot. |
| Scope of the round | all groups now; foundation + pilot + close | foundation + pilot + close | The later campaign waits one round, but is sized from a measure instead of a projection. |

## Risks & Mitigations

| Risk | Mitigation |
|---|---|
| An item a consumer needs is made private. | Table adjudicated before code; verifier attack (a); the CLI and the binary's tests compile in `cargo check --workspace --all-targets`. |
| A moved guard stops biting. | I4: each guard seen red once, recorded in the report; verifier attack (b). |
| Support helpers are duplicated again. | T2; verifier attack (c); the coordinator checks that the pilot's additions are shaped like the foundation's. |
| The extern-crate-self probe fails. | Fallback in the error model; the duplicates are named, not worked around. |
| The pilot under-measures Docker-heavy groups. | The close leaf states whether `isolation` needs its own pilot. |
| The inventory is stale. | The pilot re-derives its own rows on the tip, with the compiler as the oracle. The whole inventory is not re-run. |
| Spend overruns, as the first attempt did. | A leaf that passes 1.5× its estimate stops and reports. |

## Rulings (Eliott, 2026-12-17)

- **Q1.** The criterion measures against the design target (I2).
- **Q2.** The pilot is `analysis`: 55 test-only rows, plus 6 named in docs to confirm
  (`blocking::{Design,Stratum}`, `holm::rejected`, `newcombe::Difference`, `splitmix::SplitMix64`,
  `tally::Rate`).

## Surfaced for their owner (not decided in this round)

1. **The trace-context guard is in no CI e2e filter (G10).** It was in none before #95 either.
   Adding it changes two mirrored texts and the generated listing the Gates job compares, so the
   decision belongs to the owner of that contract (Eliott, author of `55eabe10` and `dd8ff175`). The
   foundation leaf touches this guard and runs it by hand on Docker.
2. **Production `EnvironmentStep` syncs into a half-built environment (G11).** Whether it should
   clear the directory before `uv sync` when `ready` is absent is a product decision for the owner of
   evaluation preflight: a candidate for campaign 2 or a fix of its own.

## Roadmap handoff

`__roadmap__/test-suite-interlude-2/`, one integration branch `test/pub-classification` cut from
origin/main, one PR to main.

| Depth | Leaf | Does | Estimate |
|:--|:--|:--|:--|
| 0 | `foundation` | criterion into architecture.md and AGENTS.md; `src/test_support/`; the T4 probe; the Docker world of `controls/tests.rs` folded onto it | ≈ $6 |
| 1 | `pilot/pilot_analysis` | the `analysis` rows classified in two joints, guards moved | ≈ $12 + $2 verifier |
| 2 | `pilot/close/close` | cost per row and per route from transcripts; the later campaign's shape; status; PR body | ≈ $3 |

Coordination ≈ $6. Total ≈ $29.
