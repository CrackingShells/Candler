# Leaf report: test_std_and_core (v0)

Worktree `interlude-std-core`, branch `test/interlude-std-core`. Pre-conditions: `merge-base --is-ancestor` succeeds; the shared target dir is `/Users/hacker/Documents/tmp/candler-interlude-target` (set by `cargo-shared.sh`; `cargo 1.99.0`).

## Step 1: inventory

Everything below was verified by a trial build: `candler-test-core` written outside the commit (depends on candler-core WITHOUT `test-support`, plus candler-harness, candler-schemas, futures, rustix, serde, serde_json, sha2, tokio) and checked with `cargo check -p candler-test-core`. It compiles with only path rewrites. No `pub` item widened.

| Item (source) | Lands in | candler-core paths used (all `pub` without the feature) |
|---|---|---|
| `testing/analysis.rs` | `fixtures::analysis` | `analysis::report::RunView`, `analysis::tally::RunFacts` |
| `testing/env.rs` | `fixtures::env` | `evaluation::registry::{EnvironmentKey, EnvironmentStep, Registry, Plugin}`, `resolve::{config, layers, preflight}`, `supervise::Supervisor` |
| `testing/fakes.rs` (event sinks `Silent`, recorder) | `fakes::events` | `supervise::EventSink` |
| `testing/ids.rs`, `manifest.rs`, `template.rs` | `fixtures::{ids,manifest,template}` | none (schemas, serde_json, rustix, sha2) |
| `testing/store.rs` | `fixtures::store` | `runner::exec::seal::{SealStep, seal_run, seal_run_observed}`, `store::{Store, run::{Existing, RunWriter}}` |
| `isolation/testing.rs` (`RecordingDocker`, `RecordingDestroyer`, `AllowlistDriver`, `FakeJobView`, `ProbingIsolation`) | `fakes::docker` | `isolation::{docker::{DockerError, ExecOutput, AttachedRun, attached_request}, driver, model, container::mounts::MountSpec, Isolation, IsolationError, StartProbe, RunOutputs, IsolatedRequest}`, `jobs::view`, `supervise::{spawn::SpawnRequest, SuperviseError, stop::Exit}` |
| `gateway::{Leak, LeakKind, assert_clean}` | `candler-test-std::oracle` | none |

Module layout planned for test-core: `lib.rs` (`#![cfg(unix)]`, `pub mod fakes; pub mod fixtures;`), `fixtures/{mod,analysis,env,ids,manifest,store,template}.rs`, `fakes/{mod,events,docker}.rs`. Old-to-new import map: `candler_core::testing::fakes::X` to `candler_test_core::fakes::events::X`; `candler_core::testing::M::X` to `candler_test_core::fixtures::M::X`; `candler_core::isolation::testing::X` to `candler_test_core::fakes::docker::X`; `candler_core::isolation::gateway::{Leak, LeakKind, assert_clean}` to `candler_test_std::oracle::...`.

Nothing cannot move without widening `pub`.

## The three design checks

1. No `#[cfg(test)]` code in `src/` uses an item to move: HOLDS. `gateway.rs` has no `#[cfg(test)]` module and no other user of `Leak`, `LeakKind`, `assert_clean` (only their definitions). No `src/` file outside the two `testing` modules names either `testing` module.
2. `assert_clean` needs no candler-core type: HOLDS (it uses only std). It goes to `candler-test-std::oracle`. One wrinkle: it calls the private `base64` of `gateway.rs`, and that function is also product code (`gateway.rs:1162`, the body-scrub in `auth_conf`). So `base64` stays in gateway and `oracle` gets its own std-only copy (about 22 lines). That is an independent encoder, which is the right shape for an oracle, but it is a duplicate; the alternative is the `base64` crate as a dependency of test-std, which breaks the "std only" rule of F2. Coordinator: confirm the copy.
3. The `unix` gate carries over: HOLDS. `#![cfg(unix)]` at the root of `candler-test-core` (candler-core's `isolation`, `jobs`, `runner`, `supervise` are all `cfg(unix)`).

## Baseline searches re-run on the worktree (tip `254be91d`-derived)

- B6 counts over `crates/*/tests` (`rg -l`/`rg -o`): `candler_testkit` 32 files/35 uses; `candler_core::testing` 61/96; `isolation::testing` 13/14. Matches R04.
- B5 old shapes over `crates/*/src`: `candler_testkit|candler_core::testing|isolation::testing` 0 hits. `candler_test_` 0 hits.
- B2 (`mod testing|mod conformance|testing::|conformance::` over product `src`): 3 hits: `candler-harness/src/lib.rs:17`, `candler-core/src/lib.rs:27`, `candler-core/src/isolation/mod.rs:18`. The harness hit belongs to `test_driver`.
- B1 (`feature = "test-support"|feature = "conformance"|cfg\(any\(test` over `crates`): line hits in `candler-core`: `lib.rs:26`, `isolation/mod.rs:17`, `isolation/gateway.rs:1346,1356,1374` (these five leave in step 3), and the depth-1 files `controls.rs:604`, `supervise/mod.rs:17,35,37,130,136,145`, `supervise/signal.rs` (19 lines), `sweep.rs:87`, `model.rs:529`, `docker.rs:557`. Harness: `lib.rs:16`, `tests/it/main.rs:6`, `tests/it/support/mod.rs:4` (`test_driver`). Manifests: core `:16`, `:46`; candler `:28` (`candler-core` dev-dep with `test-support`); harness `:21`; claude-code `:22`; opencode `:22`.
- Candler's own tests use `candler-core` with `test-support` (`crates/candler/Cargo.toml:28`); that line stays for depth 1.

Empty-result re-checks (semantic query of another shape): "references to the testing modules from product src" returned only the module docs, the depth-1 seams and the gateway items, no `src/` user. "uses of assert_clean Leak LeakKind" returned only the definitions.

## Coordinator go

(pending)
