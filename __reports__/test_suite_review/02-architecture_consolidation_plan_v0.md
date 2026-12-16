# Test-suite consolidation: architecture analysis (v0)

Date: 2026-12-16

## Executive Summary

**Problem.** Two separate faults:
- The controls verdict refuses correct runs: two clocks with different origins meet in one
  subtraction. Users are refused too, not only CI.
- The suite spends most of its time and code where it buys least: one statistics battery, stop
  graces waited in full, fixtures rebuilt per test, stored state assembled by hand, and helpers
  copied per file.

**Proposed change.** Two campaigns, the first kept small.
- **Campaign 1** has four parts:
  - fix the controls verdict;
  - write the suite rules down;
  - land one **test-support foundation**, designed below, before any other leaf;
  - on that foundation, remove the wall-clock oracles and the big costs (known truth, the stop and
    session waits, the e2e tier).
- **Campaign 2** works through the dedupe and delete backlog in
  [01](01-findings_per_test_verdicts_v0.md). It is planned after campaign 1 closes, with its measured
  lessons.

**Non-goals.**
- No change to what any guard protects. A removed guard names the guard that keeps its fact.
- No coverage targets and no test counts.
- No new CI matrix.

**Biggest risks:**
- the foundation grows into a framework;
- leaves bypass the foundation and accrete their own helpers;
- the known-truth rewrite stops seeing the path `analyze` takes.

**Validation.**
- Every changed guard is shown red under its named Bite on the tip, and the evidence goes in the
  leaf report.
- CI timings are compared with the baseline in [00](00-findings_suite_review_v0.md) at close.

## Current State

```mermaid
graph TD
    subgraph core_tests["candler-core tests/it"]
        G1[guard files] --> S1["support/ (22 modules, 6 empty)"]
        G1 --> H1["per-file copies: Silent ×9, ids ×5, facts ×5,<br/>wait_for ×3, fp/js ×10, hand manifests ×5"]
        S1 --> W1["session_rig::Driver and wiring::WiringDriver<br/>(two hand delegating wrappers)"]
        S1 --> R1["run_plan.rs: manifests by json! (second producer)"]
    end
    subgraph cli_tests["candler tests/it"]
        G2[guard files] --> S2[support/ cli_run, seam]
        G2 --> H2["store seeders ×5, hand manifests ×4,<br/>uv sync + hand ready marker"]
    end
    TK["candler-testkit<br/>(std only: tree walks)"] --- G1
    TK --- G2
    CT["candler_core::isolation::testing<br/>(feature test-support)"] --- G1
    CT --- G2
    P["Candler producers: RunManifest::builder, RunWriter,<br/>seal_run, plan_runs, import, preflight env step"]
    G1 -.sometimes.-> P
    G2 -.sometimes.-> P
```

## Proposed State

```mermaid
graph TD
    subgraph core_tests["candler-core tests/it"]
        G1[guard files] --> S1["support/: crate-local rigs only"]
    end
    subgraph cli_tests["candler tests/it"]
        G2[guard files] --> S2["support/: CLI worlds only"]
    end
    TK["candler-testkit (std only)<br/>tree walks + one hang-guarded wait"] --- G1
    TK --- G2
    CT["candler_core::testing (feature test-support)<br/>state builders over the producers, shared fakes"]
    G1 --> CT
    G2 --> CT
    S1 --> CT
    CT --> P["Candler producers: RunManifest::builder, RunWriter,<br/>seal_run, plan_runs, import, preflight env step"]
```

**Rule of homes.** A helper lives in the narrowest home that serves every caller it has:
- crate-local rig → the crate's `support/`;
- needs Candler types and is used by two crates' tests → `candler_core::testing`, behind the
  existing `test-support` feature, already enabled by the CLI crate's dev-dependency;
- std-only and holds no expectation → `candler-testkit`. Its rule stands: it never depends on
  candler-core, so no expectation comes from the code it checks.

A helper that exists twice is a defect, not a convenience.

## Key Flows

### The controls verdict, before and after

```mermaid
sequenceDiagram
    participant D as drive()
    participant S as session clock
    participant A as attempt clock
    participant H as harness
    D->>S: SessionRun::prepare (origin S0)
    D->>D: run_request: container created (δ)
    D->>A: attempt_began (origin A0 = S0 + δ)
    H-->>D: last turn ends (yielded_at = t − S0)
    D->>H: close input after idle_s (CloseRule, injected clock)
    H-->>D: exits (duration = t' − A0)
    Note over D: before: closing = duration − yielded<br/>= real tail − δ, then checked in [idle, idle + 1 s]<br/>→ refuses a correct run when δ > exit latency
    Note over D: after: end == closed, close_forced == false,<br/>turns, nothing pending (no clock arithmetic)
```

### A stop under test, before and after

```mermaid
sequenceDiagram
    participant T as test
    participant L as stop ladder
    participant F as fake client
    T->>L: cancel
    Note over L,F: before: F sleeps 30 s and ignores TERM,<br/>L waits OpenCodeDriver's 10 s grace twice → ≈ 21 s per row
    L->>F: pre-stop / TERM
    Note over L,F: after: Graced driver (grace ≈ 200 ms) and F exits on TERM<br/>or on a release file the test writes → ≈ 1 s per row
    F-->>L: exits
    L-->>T: outcome (the oracle: exec ran with the observed id)
```

## Contracts & Invariants

### Test-support foundation (leaf `support_foundation`)

The signatures are the contract; bodies are the leaf's.

| Item | Home | Signature (shape) | Replaces |
|---|---|---|---|
| manifest builder | `candler_core::testing::manifest` | `fn manifest(cell: &CellSpec) -> RunManifest`, built with `RunManifest::builder()`, the cell digest computed by the production digest, never by a dummy round trip | hand `run-manifest/2` JSON in 9 sites; `support/run_plan.rs::manifest_json` |
| sealed store | `candler_core::testing::store` | `fn sealed(store: &Store, runs: &[RunSpec]) -> Vec<RunKey>`, written through `RunWriter` and `seal_run`; `fn unsealed(...)` through the same writer, stopped before `seal_run` | store seeders in 5–6 files; the faked killed supervisor in `run_plan.rs` |
| template store | `candler_core::testing::store` | `fn mini_copy(into: &Path) -> Store`: the mini corpus imported once per test binary build into a directory keyed by the corpus digest **and the test binary's identity**, under a file lock, then copied | per-test `import_with_reader(&mini(), …)` in guard_run_context, guard_comparability, guard_seams, guard_engine, `EvalRig` |
| evaluator env | `candler_core::testing::env` | `fn evaluator_env(plugin: &Path) -> PathBuf`: one shared `env_root`, built by the production preflight step (`for_plugin(...)`), which writes `ready` itself; keyed by `EnvironmentKey::of_files`; a file lock for concurrent tests | 4 hand `uv sync` and `ready` copies (`guard_engine`, `EvalRig`, `guard_cli::sync_environment`, `support/seam::sync_environment`) |
| shared fakes | `candler_core::testing::fakes` | `Silent` (drops events), `Recorder` (keeps them in order); both `impl EventSink` | ≥ 9 `Silent`/`Quiet`, 3 `Recorder` |
| ids | `candler_core::testing::ids` | `job(n)`, `cid(n)`, `run_key(n)`, `digest(c)` | 4–5 copies |
| graced driver | core `support/driver.rs` | `struct Graced<D: HarnessDriver> { inner: D, grace: Duration, hooks: bool }`, delegating every method once, overriding the stop grace and optionally dropping session hooks | `session_rig::Driver`, `wiring::WiringDriver` |
| release-gated client | core `support/` (fake client) | the fake agent's lifetime becomes `Until::Exit` or `Until::Release(path)`, and it exits on TERM; `fn release(path)` writes the file | `sleep_s` lifetimes in `Scenario` and `FakeAgent` |
| one wait | `candler-testkit` | `fn until<T>(limit: Duration, what: &str, f: impl FnMut() -> Option<T>) -> T`: a hang guard that panics with `what`. Never an oracle; the limit is generous (≥ 30 s). | 3 different `wait_for`s and `all_gone` |
| empty modules | — | delete `support/{comparability,container_run,experiment_resolution,image,run_evidence,run_exec}.rs` | — |

**Invariants:**
- No stored state in any test is assembled outside Candler's producers. A builder only chooses
  inputs.
- Each helper exists once. The foundation leaf migrates **every** caller of what it replaces, and
  leaves no second copy.
- `candler_core::testing` holds only what two crates' tests need. It compiles only under
  `test-support`, which no production edge enables.
- A template or a cache never outlives the code that built it: its key includes the test binary's
  identity, or the lock digest for envs.
- `until` is a hang guard. No test asserts on how long it took.

**Error model.** Builders panic with the input that failed; a test's failure is its report. The
cache and template fall back to building in place when the lock cannot be taken in the hang limit.

### Controls verdict (leaf `controls_verdict`)

- `verdict(control, measures)` keeps: valid and completed, `idle_s` equal to the control's, `turns`,
  `nothing_pending == Some(true)`, `end == "closed"`, `close_forced == Some(false)`.
- Removed: the close window, `least_yield_ms`, `CLOSE_TOLERANCE_MS`, `C1_JOB_MS`,
  `Measures.yielded_at_ms`, `Measures.duration_ms`, and their keys in `control_digest`. Stored
  records re-run once, since the digest changes.
- `__design__/architecture.md` §Session runner: the control asserts "the harness leaves on end of
  input without being forced". The idle wait is held by `CloseRule` and the run-loop guard.
- Every session run still records `session.yielded_at_ms` as a measure. It is a measure, never a gate.

### Known truth (leaf `known_truth_layers`)

| Layer | Holds | Trials | 99 % half-width at 0.05 |
|---|---|---|---|
| statistic (`blocking::test_blocked` on hand `Stratum`/`UnitBlock`, the call `report::tested_of` makes) | size of the blocked binary test; size of the weighted test (ties and continuous merged); power at a stated effect with a real bound | binary about 20 000; weighted 300–500 | ±0.004; ±0.032–0.025 |
| report (`Report::build`) | Simpson: blocking avoids pooling; one unequal-block H0 | 100–300 | ±0.056–0.032, enough to separate 0.05 from about 0.9 or a constant p |

Deleted:
- `kt_h0_one_block_nominal`, covered by `midp_matches_scipy_hypergeom` and `one_block_uses_midp`;
- `guard_stats::t2_family_wise_error_holds_under_h0`, covered by `t1_holm_matches_the_second_engine`;
- `t2_power_is_found`, whose oracle is the code under test.

The leaf starts with a **probe**: time `test_blocked` against `Report::build` on one trial. The
decision it feeds: if assembly does not dominate the binary cost, cut trials instead of moving
layers.

### Suite rules (leaf `suite_rules`, added to AGENTS.md)

Each rule names the existing test or tool that holds it, where one exists:
- A test is a guard with `Guards:`, `Oracle:` and `Bite:` lines.
- No assertion on elapsed time and no sleep as synchronisation. Hang deadlines and the product's
  bounded waits are not oracles and stay.
- Stored state comes from Candler's producers; see `candler_core::testing`.
- Search the support homes before writing a helper.
- A re-exec entry is not a test.
- Run the owning tests; CI runs the whole suite.

## Alternatives Considered

| Decision | Options | Chosen and why | Trade-off accepted |
|---|---|---|---|
| The controls window | widen it; align the two clocks and keep it; take `attempt_began` before `prepare`; delete it | **Delete.** Every bound it checks is held elsewhere: the `CloseRule` guard and `close_forced`. A same-clock duration check would assert, with a clock, what an event already proves. | `session.yielded_at_ms` stays a measure without a gate |
| Known-truth cost | an optimised test profile; a CI job gated on paths; fewer trials at report level; split by layer; exact enumeration | **Split by layer.** It keeps both Bites at a fraction of the cost, with no global build change. A profile slows every compile of the most-edited crate. A path-gated job misses the feeders and is not green by default. Exact enumeration is sharper but needs a reference band first (recorded, later). | The statistic layer does not see assembly; the report-level pair keeps that seam |
| Cross-crate state builders | a new dev crate; `candler-testkit` with a candler-core dependency; `candler_core::testing` behind `test-support`; a copy per crate | **`candler_core::testing`.** The feature exists and the CLI tests already enable it. Testkit keeps its no-candler-core rule. A new crate adds a package to publish-check. Copies are what the review found. | Test helpers sit in the core source under a feature, so the module's own scope rule must be kept |
| Fixture reuse across tests | `OnceLock` (per process); on-disk template keyed by the binary's identity | **On-disk, keyed.** nextest runs each test in its own process, so a `OnceLock` shares nothing. | A cache dir under the target dir; stale-key risk handled by the key |
| Stop waits in tests | an injected clock in the stop ladder; a short grace plus an event-gated client | **Short grace plus event-gated client.** The ladder's grace is a real product timeout; the tests only need not to wait it out, and the oracle is the outcome. | Grace values in tests differ from production |
| The e2e guard list | keep the PASS-grep; `--no-tests=fail` per filter; a committed `nextest list` diffed in Gates | **Generated list diffed in Gates.** It catches a shrunk selection without parsing the human log. | A rename edits the list file in the same PR, which is a review signal |
| One campaign or two | everything in one roadmap; foundation first, then a small set, then a later campaign | **Two campaigns** (the maintainer's call). Many parallel leaves accrete helpers and leave the remains of failed attempts. | Campaign 2's savings arrive later |

## Risks & Mitigations

| Risk | Mitigation |
|---|---|
| The foundation grows into a framework that nobody needs | Its verifier attacks size: every item must have ≥ 2 callers on the tip, or be deleted |
| Leaves write their own helpers anyway | Every brief opens with "you are not alone" and points at this section. Each seam review asks "was any helper, fixture or fake added that already existed?" A duplicate sends the leaf back. |
| Leftovers of failed attempts land | Implementers review their own diff for dead code before committing; the verifier and seam review look for it |
| A stale template or env masks a code change | Keys include the test binary's identity or the lock digest; the verifier attacks this |
| The known-truth rewrite tests a path `analyze` no longer takes | Its verifier checks that `report::tested_of` still calls `test_blocked`; the report-level pair stays |
| The e2e merges drop a real-only fact | The e2e verifier lists each merged guard's facts and finds each one on the tip |
| Test runs make iteration slow | Agents run only the files or category they work on; the coordinator runs the full suite locally only where critical; CI runs it on the PR |
| `Measures` changes a stored record | No external users; the digest change re-runs the controls once; the compat note goes to the supervising session |

## Roadmap Recommendation

Campaign 1 is `__roadmap__/test-suite/`, authored with `dirtree-rdm`. Depth is ordering; siblings
run in parallel.

```
test-suite/
├─ suite_rules.md          d0  coordinator
├─ controls_verdict.md     d0  [verifier]  its own PR; waits for container-e2e
├─ support_foundation.md   d0  [verifier]  the contract above, every caller migrated
└─ level1/                 d1  uses the foundation; adds no helper outside it
   ├─ known_truth_layers.md  [verifier]
   ├─ session_timing.md
   ├─ stop_timing.md
   ├─ e2e_tier.md            [verifier]
   └─ close/               d2
      └─ measure_and_transfer.md
```

Campaign 2 is cut from [01](01-findings_per_test_verdicts_v0.md) after `close`, with the measured
lessons of campaign 1.
