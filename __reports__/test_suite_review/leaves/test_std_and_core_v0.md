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

## Step 2 and Step 3 result (tip of `test/interlude-std-core`)

Commits: `db2bce4a` (rename to candler-test-std), then the candler-test-core commit.

### Rulings applied
- `base64` (coordinator ruling): `candler-test-std::oracle` carries its own private std-only encoder, because the oracle must not come from the code it checks (R04 F6, R02 rule of homes): a leak scan that encoded the secret with the product's `base64` would agree with the product by construction. Its doc comment says so. One guard, `oracle::tests::guard_base64_rfc4648_vectors`, checks the RFC 4648 vectors ("" through "foobar", every padding case). Seen red once (mutation `position >= chunk.len()` gave `"Z==="` for `"f"`), green after the mutation was reverted. No `base64` crate dependency. `gateway.rs` keeps its own `base64` (product code at `auth_conf`).
- `assert_clean`, `Leak`, `LeakKind` live in `candler-test-std::oracle`; `gateway.rs` has 0 `cfg(any(test` hits.

### Gates
- candler-test-std: package `candler-test-std`, `publish = false`, no `[dependencies]`, no `use candler_` in its `src/`; modules `oracle` (walks, leak scan), `wait` (`until`, `poll`, `HANG`); `crates/candler-testkit` gone.
- candler-test-core: `publish = false`, depends on candler-core (no feature), candler-harness, candler-schemas and external crates; `use candler_` hits in its `src/`: candler_core 15, candler_schemas 13. Modules `fixtures` (manifest, store, env, template, ids, analysis) and `fakes` (`events`, `docker`). `#![cfg(unix)]` at the root.
- `cargo tree -p candler-core -e dev`: one `candler-core` package (the path crate, once as root and once as `(*)` duplicate marker of the same node); candler-test-core sits on it without the feature. `cargo tree -i candler-core -e dev` shows a single node.
- `cargo check --workspace --all-targets`: PASS. `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets`: PASS. `cargo clippy -p candler-test-std -p candler-test-core -p candler-core -p candler --all-targets -- -D warnings`: PASS. The nextest filter of the gates: 36 run, 36 passed.

### Baseline searches on the result
- B6: `candler_testkit` 0, `candler_core::testing` 0, `isolation::testing` 0 over `crates`, `Cargo.toml`, `release-plz.toml`. Users: `candler_test_std` 33 files/36 uses (baseline 32/35, plus `gateway_e2e.rs` now importing `assert_clean`), `candler_test_core` 62 files/110 uses (baseline 61/96 plus 13/14 = 110 uses over the union of 62 files: 53 in candler-core, 9 in candler).
- B5: `candler_test_` over `crates/*/src`, outside the test crates themselves: 0 hits.
- B2 over the product `src` set: only `candler-harness/src/lib.rs:17` (belongs to `test_driver`); candler-core has none.
- B1 remaining files: `isolation/docker.rs` 1, `isolation/model.rs` 1, `jobs/orchestrate/controls.rs` 1, `jobs/runtime/sweep.rs` 1, `supervise/mod.rs` 6, `supervise/signal.rs` 14 (all depth 1), plus the harness files of `test_driver`. `gateway.rs`, `lib.rs`, `isolation/mod.rs` no longer appear. Manifest lines `test-support` in core (`:16`, `:46`) and candler (`:28`) stay for depth 1.
- Re-check of the empty B5 and gateway results with a second shape: pattern-only over `crates` for `candler_test_` under `src/` shows only the test crates; the colgrep trial queries of Step 1 returned no `src/` user.

### No guard assertion changed
The diff of every migrated test file touches `use` lines, the inline path in `guard_*` setup calls (`candler_core::testing::manifest::manifest(...)`, `isolation::testing::RecordingDocker::new()`), and the rustfmt reordering of imports; a filter over the changed lines (everything except `use` lines, the old/new crate paths and bare name lists) returned 0 lines. `gateway_e2e.rs`: `assert_clean` moved out of the `gateway::{...}` import to `candler_test_std::oracle::assert_clean`; its call sites are unchanged.

### Other
- `AGENTS.md` (3 mentions of the old homes) updated to the new crate names.
- `release-plz.toml`: entries for `candler-test-std` (renamed) and `candler-test-core`, none for candler-testkit.
- Not run: the full suite (coordinator runs it once after the merge). Tests of the `candler` crate compile (check) but were not run.

## Coordinator go
Coordinator go: 2026-12-17 — go on the planned layout; base64 ruling as above
