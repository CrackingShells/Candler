# Test-suite interlude — Architecture Analysis (v0)

Date: 2026-12-17

The interlude proposed in [R03 §"Interlude, then campaign 2"](03-knowledge_transfer_campaign1_v0.md)
(items I.1–I.4), checked against main `7d487453` and reshaped with the maintainer. It runs before
campaign 2. Roadmap: `__roadmap__/test-suite-interlude/`.

## Executive Summary

- **Problem.** Test support lives inside the product crates. candler-core carries two `testing`
  modules (1,695 lines) and about twenty test-only seams behind the `test-support` feature or
  `cfg(any(test, feature))`. candler-harness carries the 1,315-line driver conformance suite behind a
  `conformance` feature. #92 had to make a semver break only because tuning constants and two
  `Measures` fields were `pub` for a test.
- **Rule (maintainer, 2026-12-16).** candler-core is the product core. Anything that only helps run
  tests leaves it, and no item is `pub` only so a test can reach it.
- **Proposed change.**
  1. Three test crates, each named for the one product layer it may depend on:
     `candler-test-std`, `candler-test-driver`, `candler-test-core`.
  2. The signal guard's and sweeper's test overrides disappear: their rules become a pure decision
     over facts, behind a thin OS reader, the way `CloseRule` is built.
  3. Every remaining seam gets a verdict.
  4. Items that are test-only by construction leave the product crates: the `test-support`
     feature, every item gated on it or on `cfg(any(test, feature))`, and test tooling compiled
     into a product crate. Every `pub` item whose only users outside its crate are tests is listed,
     as the input of a design classification in campaign 2.
  5. AGENTS.md §Tests states the rule.
- **Non-goals.**
  - Renaming the product crates (candler-harness → candler-driver).
  - Closing S2–S6 and S9. That is campaign 2a.1; this report only designs the S2/S3 seam.
  - Narrowing items that have no user at all. They are listed, not changed.
  - Narrowing an ordinary `pub` item because only tests call it today. Usage cannot tell a test
    hook from API that only tests exercise yet; whether the item belongs to its crate's API is a
    design decision, taken per module in campaign 2.
- **Biggest risks.**
  - A boundary is claimed moved but is not.
  - The signal refactor changes what gets signalled.
  - A rewritten guard loses its Bite.
- **Validation.** A baseline boundary map (B1–B8, below) is built with colgrep on `7d487453`. Each
  leaf re-runs its rows, and the close leaf re-runs all of them.

## Verified facts (main `7d487453`)

R03's claims hold, with the corrections and additions marked **new**.

| # | Fact | Where |
|---|---|---|
| F1 | `candler_core::testing`: 7 modules, 1,040 lines, `#[cfg(all(unix, feature = "test-support"))] pub mod testing;`. 61 test files use it (96 uses), and no `src/` file does. It imports only public modules. | `crates/candler-core/src/lib.rs:26-27`, `src/testing/` |
| F2 | **new.** A second module, `isolation::testing` (655 lines: `RecordingDocker`, `RecordingDestroyer`, `AllowlistDriver`, `FakeJobView`, `ProbingIsolation`). 13 test files use it (14 uses). It reaches only public modules. Its one fn dependency, `attached_request`, is `pub`. | `src/isolation/mod.rs:17-18`, `src/isolation/testing.rs`, `src/isolation/docker.rs:235` |
| F3 | **new.** A third test-only feature: candler-harness `conformance = []` gates the 1,315-line driver suite. It uses only candler-harness's public API and candler-schemas. Users: candler-harness's tests and both drivers' `tests/it/conformance.rs`. | `crates/candler-harness/Cargo.toml:21`, `src/lib.rs:16`, `src/conformance.rs` |
| F4 | **new.** More gated seams than R03 lists (verdicts in [Per-seam verdicts](#per-seam-verdicts)). Under the feature: `Guard::with_identity`, `with_verifier`, `with_inspector`, `Inspector`, `seed_unchecked`, `signal_all`; `ProcMarkerSweeper::with_listing`; `DockerCli::destroyer_for_tests`. Under `cfg(any(test, feature))`: `DockerControlRunner::run_in`, `GatewayHandle::secret_hex`, `gateway::{Leak, LeakKind, assert_clean}`. | `src/supervise/signal.rs:159-419`, `src/jobs/runtime/sweep.rs:87`, `src/isolation/docker.rs:557`, `src/jobs/orchestrate/controls.rs:604`, `src/isolation/model.rs:529`, `src/isolation/gateway.rs:1346-1374` |
| F5 | **new.** `Supervisor::holds_group` has no user anywhere. | `src/supervise/mod.rs:136` |
| F6 | **corrects R03.** candler-testkit is std-only by design. Its walks are the expectation guards compare against, so they must not come from the code they check ([R02 §"Rule of homes"](02-architecture_consolidation_plan_v0.md)). The rule protects the oracle side, not the crate. Its manifest has no `[dependencies]`. | `crates/candler-testkit/src/lib.rs`, `Cargo.toml` |
| F7 | **new.** No crate is published (`publish = false` everywhere; release-plz `git_only = true`). A break costs one minor bump of the core line (0.23 → 0.24), plus 0.17 → 0.18 for candler-schemas if it is narrowed. | `crates/*/Cargo.toml`, `release-plz.toml` |
| F8 | **new.** I.3 is large: about 2,600 `pub` items (core 1,480, schemas 791, harness 193, drivers 40, candler 127, testkit 8). There is no nightly or cargo-public-api here. `RUSTC_BOOTSTRAP=1 cargo rustdoc -- -Zunstable-options --output-format json` on the pinned 1.99 gives the list. | count over `crates/*/src` |
| F9 | **new.** Core already has two clock seams: `evaluation::client::deadline::Clock` (`now`, `sleep_until`, `Client::with_clock`) and `Scheduler::with_clock`. A new seam reuses one. | `src/evaluation/client/deadline.rs` |
| F10 | **new.** The core README §Feature lists `supervise::http` as feature-gated. It is not. | `crates/candler-core/README.md:21-25`, `src/supervise/mod.rs` |
| F11 | **new.** Binary size is unaffected, because disabled features and dev-dependencies never enter a production build. The gains are elsewhere: product source holds no test code, the feature can never be turned on in production, and candler-core and candler stop being built twice for tests (once per feature set, since resolver 3 unifies features only within dev targets). | `crates/candler-core/Cargo.toml:16,46`, `crates/candler/Cargo.toml:28` |
| F12 | No `#[cfg(test)]` code in any `src/` uses candler-testkit or a `testing` module. So a test crate that depends on candler-core and is also its dev-dependency forms a sound cycle: only one candler-core reaches the integration tests. | B5 below |

## Current state

```mermaid
graph TD
  subgraph product["product crates"]
    schemas[candler-schemas]
    harness["candler-harness<br/>+ conformance (feature)"]
    cc[candler-harness-claude-code]
    oc[candler-harness-opencode]
    core["candler-core<br/>+ testing, isolation::testing,<br/>~20 seams (feature test-support)"]
    cli[candler]
  end
  testkit["candler-testkit<br/>(std only)"]
  harness --> schemas
  cc --> harness
  oc --> harness
  core --> harness
  cli --> core
  core -. "dev: self + test-support" .-> core
  cli -. "dev: test-support" .-> core
  cc -. "dev: conformance" .-> harness
  oc -. "dev: conformance" .-> harness
  core -. dev .-> testkit
  cli -. dev .-> testkit
  cc -. dev .-> testkit
```

## Proposed state

```mermaid
graph TD
  subgraph product["product crates: no test code, no test feature"]
    schemas[candler-schemas]
    harness[candler-harness]
    cc[candler-harness-claude-code]
    oc[candler-harness-opencode]
    core[candler-core]
    cli[candler]
  end
  subgraph test["test crates: publish = false, dev-dependencies only"]
    tstd["candler-test-std<br/>oracle, wait"]
    tdrv["candler-test-driver<br/>conformance"]
    tcore["candler-test-core<br/>fixtures, fakes"]
  end
  harness --> schemas
  cc --> harness
  oc --> harness
  core --> harness
  cli --> core
  tdrv --> harness
  tcore --> core
  core -. dev .-> tcore
  core -. dev .-> tstd
  cli -. dev .-> tcore
  cli -. dev .-> tstd
  cc -. dev .-> tdrv
  oc -. dev .-> tdrv
  harness -. dev .-> tdrv
```

The crates are named `candler-test-<scope>`. The scope is the one product layer the crate may
depend on, and modules name the role:

| Crate | May depend on | Modules | From |
|---|---|---|---|
| `candler-test-std` | nothing in Candler | `oracle` (tree walks, the gateway leak scan), `wait` (`until`, `poll`, `HANG`) | candler-testkit, renamed; `gateway::{Leak, LeakKind, assert_clean}` |
| `candler-test-driver` | candler-harness, candler-schemas | `conformance` | `candler_harness::conformance` |
| `candler-test-core` | candler-core and below | `fixtures` (stored state, evaluator env, manifest, template, ids), `fakes` (docker, job view, sinks) | `candler_core::testing`, `candler_core::isolation::testing` |

"Harness" is not used in a test-crate name. In Rust it also means libtest's harness, and in Candler
the crate holds the driver interface (`HarnessDriver`).

Placing the leak scan depends on its inputs. If `assert_clean` reads only bytes and paths, it goes
to `candler-test-std::oracle`. If it needs a core type, it goes to `candler-test-core`. The
test_std_and_core leaf decides by reading `gateway.rs:1346-1404`.

## Contracts & invariants

**Boundary invariants** (each one is a row of the boundary map):

- I1. No product crate declares a test feature or a `cfg(any(test, feature = …))` item (B1).
- I2. No product crate holds a test-support module compiled outside `cfg(test)` (B2).
- I3. No product item exists only so a test can replace behaviour. A seam stays only with a product
  caller or a recorded reason (B3).
- I4. Each test crate depends on its scope and below, never above (B4).
- I5. No product `src/`, `cfg(test)` code included, uses `candler-test-core` or
  `candler-test-driver`: they link a second copy of the crate under test, whose types do not unify
  with the crate's own. This is the cycle rule (B5). Support for a crate's own unit tests lives in
  that crate's `#[cfg(test)]` modules; `candler-test-std` depends on no Candler crate and may serve
  them too. The test crates serve `tests/`.
- I6. No item is `pub` only so a test can reach it: nothing gated on a test feature, no override a
  test swaps in, no test tooling outside `cfg(test)`, and a private decision is guarded beside it,
  not opened to `tests/` (B1, B3, B7). Whether an existing item that only tests call today is such
  an item is a design question (I.3), not a count of callers.

**The signal guard as a pure decision.** Today `Guard` reads the OS inside its rules, and tests
replace the reads through four overrides. After the change:

```text
struct Facts      { leader: Option<ProcessFacts>, caller: Identity, table: &Table, … }
fn decide(op: Op, facts: &Facts) -> Verdict          // pure, crate-private; Signal(pid/pgid, sig) | Refuse(reason)
fn read_facts(op: Op, table: &Table) -> Facts         // thin OS reader: /proc, getpgid, getpid, process_start
Guard::signal_*(…) = { let f = read_facts(op, &table); act(decide(op, &f)) }
```

- `decide` keeps every rule today's `Guard` applies, in the same order. The verifier attacks this
  equivalence on fact sets taken from each guard_signal test.
- `with_verifier`, `with_inspector`/`Inspector`, `with_identity` and `seed_unchecked` are deleted,
  not moved. `ProcMarkerSweeper::with_listing` becomes the same split: `decide_sweep(&[pid], …)`
  plus a `/proc` lister.
- The guards of a private decision live in a sibling file, `src/supervise/signal/tests.rs`, reached
  by a single `#[cfg(test)] mod tests;` line. Each keeps its Guard, Oracle and Bite, and each is
  seen red once.
- **Error model.** A refusal is a value of `Verdict`, as today. The OS reader's failures (a process
  gone mid-read) become `None` facts, which the decision already refuses on.

**Narrowing (I.3).** An item is test-only by construction when it is gated on a test feature or on
`cfg(any(test, feature))`, when it exists so a test can replace behaviour, or when it is tooling
that only a test runs (the schema drift check and its bless step). These leave the product crates
in this interlude. An inventory lists every other `pub` item whose only users outside its crate are
tests, with the visibility its crate-internal users would allow; it is evidence for campaign 2,
which decides per module whether each item is the crate's API (it stays `pub`, documented) or
internal (it is narrowed, and its guard goes through a public path or moves beside its code). An
item with no user is listed, not changed.

## Per-seam verdicts

| Seam | Test users (files/uses) | Verdict | Leaf |
|---|---|---|---|
| `Guard::with_verifier` | 1/2 | deleted; decision tested over facts | signal_decision |
| `Guard::with_inspector`, `Inspector` | 1/3, 1/4 | deleted; same | signal_decision |
| `Guard::with_identity` | 1/1 | deleted; identity is a fact | signal_decision |
| `Guard::seed_unchecked` | 1/5 | deleted; the table is a fact | signal_decision |
| `ProcMarkerSweeper::with_listing` | 1/1 | deleted; the pid list is a fact | signal_decision |
| `Supervisor::holds_group` | 0/0 | deleted | supervisor_seams |
| `Supervisor::with_signaller`, `Signaller` | 6/9, 7/33 | a documented product injection point if a product reason exists (recording or remote signalling), else guards use real signals on real children | supervisor_seams |
| `Supervisor::kill_all`, `Guard::signal_all` | 1/2 (guard_supervise) | product API if job teardown calls it; else tests reap through `reap`/`stop` | supervisor_seams |
| `DockerCli::destroyer_for_tests` | 7/8 | a product constructor of `DockerDestroyer`, or the e2e guards build it through a public path | supervisor_seams |
| `DockerControlRunner::run_in` | 1 test user (`guard_trace_context_start.rs:63`) | public constructor with a product reason, or the guard goes through the public run | supervisor_seams |
| `GatewayHandle::secret_hex` | 1/1 | removed; the guard reads the secret where the product writes it | supervisor_seams |
| `gateway::{Leak, LeakKind, assert_clean}` | 10/24 (`assert_clean`) | moved into a test crate (see Proposed state) | test_std_and_core |
| `supervise::signal` visibility (`pub` under the feature) | — | `pub(crate)` once the users above are gone | narrow_core |

Guards that lose access and must keep their Bite: guard_signal, guard_supervise (the `KillAll`
drop), guard_protocol_client (`recording_supervisor`), guard_container_stop (`stop_run`),
guard_container_guard (the ladder), support/job_runtime (`killed_body`), guard_seams,
guard_trace_context_start; and the e2e files supervision_gates_e2e, container_run_e2e,
container_stop_e2e, gateway_e2e, mcp_tools_e2e, create_e2e, env_image_e2e, and
`candler/tests/it/guard_cli_e2e` (`destroy_made`).

## The S2/S3 seam (design for campaign 2a.1)

```mermaid
sequenceDiagram
  participant T as guard (current_thread, paused clock)
  participant S as Supervisor
  participant C as Child
  T->>S: spawn(deadline = 1 s)
  S->>C: start; deadline = tokio Instant + 1 s
  T->>T: tokio::time::advance(1 s)
  C-->>S: sleep_until(deadline) fires
  S-->>T: event: deadline stop
```

- **S2** (`tests/it/guard_supervise.rs:124-140`). A 30 ms sleep makes the test process's start
  differ from the child's by more than one 10 ms tick. **No product seam is needed.** The guard
  forges the record against the parent process (the nextest runner, started long before), using
  `getppid` and the public `platform::process_start`.
- **S3** (`:1180-1222`). A wall loop waits past a 1 s deadline. `Child`'s deadline is a
  `tokio::time::Instant` awaited by `sleep_until` (`supervise/spawn.rs:25,464,665`;
  `stop.rs:45,782-789`). Tokio's paused clock (`test-util`, a dev-dependency only, on a
  current_thread runtime) moves it with no product API.
  - **Risk.** Tokio auto-advances the paused clock when the runtime is idle. While it waits on a
    real process, the deadline can fire early, so the Bite may never go red.
  - **Probe.** supervisor_seams runs it.
  - **Fallback.** If the probe fails, `Supervisor::with_clock` over the existing
    `deadline::Clock`: a product seam, but one the evaluator client already justifies.

## Alternatives considered

| Decision | Options | Chosen, and why | Tradeoff accepted |
|---|---|---|---|
| Where test support lives | (a) keep `candler_core::testing` behind the feature (R02's choice); (b) one test crate for everything; (c) one test crate per product layer | (c). Each crate's name states the boundary it may cross, and the std-only oracle rule (F6) survives as a crate of its own. | Three crates to keep in the workspace instead of one. |
| Crate names | `candler-testkit` / `candler-fixtures`; `candler-test-<type>-<scope>`; `candler-test-<scope>` with roles as modules | `candler-test-<scope>`. The maintainer judged "testkit" a poor name. The scope is the boundary; the role is a module. | candler-testkit is renamed, which touches 32 test files. |
| Conformance | stay behind the harness feature; move to a test crate | move. It is test-only code, and the boundary rule applies. | Driver crates take one more dev-dependency. |
| Guard overrides | keep `pub` under the feature; make them `pub(crate)` with sibling tests; pure decision with no overrides | pure decision. Keeping a test-only seam crate-private still leaves test code in product source. | A refactor of a kill path. The verifier attacks equivalence. |
| Decision visibility | `pub` decision tested from `tests/`; private decision with sibling `tests.rs` | private plus sibling `tests.rs`. A public decision would break I6. | Those guards move from `tests/it` into `src/`. |
| I.3 scope | every unused `pub`; every item only tests call; items test-only by construction, the rest classified by design | test-only by construction now, the rest by design in campaign 2. Usage cannot tell a test hook from API that only tests exercise yet: a parser or a builder a plugin needs has no caller in this repository. Narrowing an internal item also moves its guard into the crate, where `candler-test-core`'s fixtures cannot follow (I5). | The usage inventory's items stay public until campaign 2 rules on each module. |
| S3 clock | new `with_clock`; tokio paused clock | paused clock first, since it adds no product API | Probe risk; fallback named. |

## Risks & mitigations

| Risk | Effect | Mitigation |
|---|---|---|
| `src/` code under `cfg(test)` uses a test crate | two copies of candler-core, type mismatch | B5 gate in L0; rule in I.4; clean today |
| A fake implements a core trait that names a crate-private type | L0 cannot move it | implementer reports; coordinator decides under I6, never by widening `pub` silently |
| The signal refactor changes what is signalled | silent kill-path regression | one verifier attacks the decision's equivalence and each rewritten guard's Bite |
| A guard loses access (list above) | a guard silently weakened | the verifier checks each rewritten guard's Bite |
| Narrowing hides library API with no caller yet | breaks "every consumer through the API" | only items test-only by construction are narrowed; the usage inventory is classified by design in campaign 2 |
| Tokio auto-advance | S3 Bite cannot go red | probe; fallback `with_clock` |
| Linux-only build break (as in campaign 1) | red CI | every brief runs `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` |
| Rename churn across many files | merge conflicts between the two L0 leaves | test_driver touches only the harness crates; root `Cargo.toml` conflicts go to the coordinator |
| **A boundary is claimed moved but is not** | the interlude's purpose fails silently | the boundary map below; nothing is called done before its searches are run and their results recorded |

## Baseline boundary map (colgrep, `7d487453`)

Each search is exhaustive (`limit: null`). The product `src` set is `crates/{candler-core,
candler-harness, candler-schemas, candler-harness-claude-code, candler-harness-opencode,
candler}/src`. A search that comes back empty is checked with a second query of another shape
before it counts as empty. Counts of test-file users are taken with `rg -l`/`rg -o` over
`crates/*/tests`, because colgrep's listing is capped by its token budget on the test tree.

| # | Boundary | Search | Baseline hits | Expected after |
|---|---|---|---|---|
| B1 | no test feature in product crates | pattern `feature = "test-support"\|feature = "conformance"\|cfg\(any\(test` over `crates`; manifests `rg 'test-support\|conformance' crates/*/Cargo.toml` | 28 units. signal.rs 158-161, 247-261, 277-287, 289-296, 298-306, 308-316, 318-325, 326-332, 334-341, 342-348, 390-400, 408-419; supervise/mod.rs 1-38, 128-133, 135-140, 142-147; gateway.rs 1345-1353, 1355-1368, 1370-1404; controls.rs 599-617; sweep.rs 85-92; docker.rs 555-561; model.rs 528-539; core lib.rs 1-29; isolation/mod.rs 1-31; harness lib.rs 1-23; harness tests/it/main.rs 1-10, tests/it/support/mod.rs 1-32. Manifests: core `:16` (`test-support = []`), core `:46`, candler `:28`, harness `:21` (`conformance = []`), claude-code `:22`, opencode `:22`. | 0 hits in product crates |
| B2 | no test module in product crates | pattern `mod testing\|mod conformance\|testing::\|conformance::` over the product `src` set | 3: core lib.rs 1-29, isolation/mod.rs 1-31, harness lib.rs 1-23 | 0 |
| B3 | no test-only override left | (a) pattern `[Ff]or tests only\|for a test\|so that a test\|Tests use it\|for tests\b\|_for_tests` over the product `src` set; (b) semantic only, "seam that exists only so a test can replace behaviour", limit 25 | (a) 11: docker.rs 555-561 `destroyer_for_tests`; signal.rs 298-306 `with_verifier`, 308-316 `with_inspector`, 390-400 `seed_unchecked`, 289-296 `with_identity`; sweep.rs 85-92 `with_listing`; supervise/mod.rs 128-133 `kill_all`, 142-147 `with_signaller`; isolation/testing.rs 1-21; testing/fakes.rs 1-8; deadline.rs 1-9 (a product clock: keep). (b) 25, mostly `#[cfg(test)] mod tests` units and noise; the seams among them are `with_verifier` (signal.rs 298-306) and `docker.rs` 1124-1130 (its unit-test module). | 0 hits, or each one in the verdict table with a reason; `deadline::Clock` stays |
| B4 | test crates keep their layer | each test crate's `Cargo.toml` `[dependencies]`; `use candler_` in its `src/` | candler-testkit: no `[dependencies]`, no `use candler_` | test-std: none; test-driver: harness and schemas only; test-core: core and below |
| B5 | no product `src` uses a test crate | `rg 'candler_testkit\|candler_core::testing\|isolation::testing' crates/*/src`; after: pattern `candler_test_` over the product `src` set | 0 (both shapes) | 0 |
| B6 | guards reach support through test crates | pattern counts over `crates/*/tests` | `candler_testkit` 32 files/35 uses; `candler_core::testing` 61/96; `isolation::testing` 13/14; `candler_harness::conformance` 3/4 | old paths 0; new crate names carry the users |
| B7 | test-only `pub` gone | the I.3 rustdoc-JSON inventory re-run after L2 | inventory built by pub_inventory | no item test-only by construction is public; the items only tests use are listed for campaign 2 |
| B8 | docs agree with code | pattern `testkit\|test-support\|conformance\|candler_core::testing\|isolation::testing` over `AGENTS.md CONTRIBUTING.md README.md crates/*/README.md .config .github`; semantic "where test support lives" | AGENTS.md:79, 81, 84; crates/candler-core/README.md:23. Also `crates/candler-core/tests/vectors/platform_inventory.toml:32` names `kill_all` as "the test-support cleanup" | only the new names; the vector follows the `kill_all` verdict |

Users of each seam in tests (`rg` over `crates/*/tests`): `destroyer_for_tests` 7/8, `assert_clean`
10/24, `with_signaller` 6/9, `kill_all` 1 file in core (guard_supervise, 2 uses; the other matches
are CLI test names such as `kill_all_without_confirmation…`), `holds_group` 0/0, `secret_hex` 1/1,
`run_in(` 2/6, `with_listing` 1/1, `seed_unchecked` 1/5, `with_identity` 1/1, `with_verifier` 1/2,
`with_inspector` 1/3, `Signaller` 7/33, `Inspector` 1/4.

## Roadmap handoff

Roadmap: `__roadmap__/test-suite-interlude/`. Depth is order, and siblings run in parallel.

| Level | Leaf | Item | Verifier |
|---|---|---|---|
| 0 | test_std_and_core | I.1: candler-test-std (rename + `oracle`/`wait` + leak scan), candler-test-core (`fixtures`/`fakes`), imports in 62 test files (plus 32 candler-testkit users) | merge on report |
| 0 | test_driver | I.1: candler-test-driver from `conformance`; harness feature dropped | merge on report |
| 1 | signal_decision | I.2: pure decision + OS reader for `Guard` and `ProcMarkerSweeper`; overrides deleted; sibling `tests.rs` | shared verifier (with supervisor_seams) |
| 1 | supervisor_seams | I.2: a verdict per remaining seam; S2/S3 probe | shared verifier |
| 1 | pub_inventory | I.3a: rustdoc-JSON inventory, read-only, as a leaf report | merge on report |
| 2 | narrow_core | I.3b: delete `test-support`, core's self-dev-dependency and every item gated on them | verifier |
| 2 | narrow_schemas_drivers | I.3b: test tooling compiled into the other crates moves under `cfg(test)` | merge on report |
| 3 | rule_and_close | I.4: AGENTS.md §Tests, core README, status, full boundary map re-run, double-build measure, PR body | coordinator |

All leaves land on one branch, as one PR to main: one minor bump of the core line, with breaking
commits marked `!`. Estimated spend: about $45 at list rate (campaign 1 as the yardstick).
