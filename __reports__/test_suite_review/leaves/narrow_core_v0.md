# Narrow core (v0)

Leaf `narrow_core`, branch `test/interlude-narrow-core`, cut from `c88fc4f0`. Sonnet. Done: the feature, core's self-dev-dependency and every item gated on them are gone. Ordinary `pub` items that only tests use are out of scope (R04 §Narrowing); the inventory lists them for campaign 2.

## Rows done

| Row group | Route | Seen red |
|---|---|---|
| Feature `test-support`, core self-dev-dependency, `candler/Cargo.toml` line, README §Feature | deleted | n/a |
| `supervise::signal` | `pub(crate)` (feature pair deleted) | n/a |
| `Guard::signal_all` | deleted (no caller) | n/a |
| `Signaller`, `Guard::new` | stay crate-internal; their last outside guard moved (A) | `forget` made a no-op: `a_held_group_is_signalled_once_and_a_forgotten_or_unverified_one_is_refused` red |
| `Supervisor::guard` | `pub(crate)`; `container_stop_e2e::b13` signals the recorded group with `rustix` | `b13` run green on Docker (the premise assertions are unchanged) |
| `DockerControlRunner::run_in` | route (b): a function of `jobs/orchestrate/controls/tests.rs`, over a small own docker world (sidecar, fake model, base image, `Runtime`); `ControlWorld::harness` deleted (dead) | `census_context` result dropped in `runner/exec/mod.rs`: `trace_context_first_event_is_the_first_request_with_tools_on_both_harnesses` red; it is green unmutated |

`ProcFacts` stays `pub` in text but is unreachable (its module is `pub(crate)`); no change was needed.

## Deletions

`Guard::signal_all`; `ControlWorld::harness` (tests support); the feature, its dev-dependency and the README paragraph.

## Out of scope

The other candler-core rows of the inventory (about 500) are ordinary `pub` items whose only users outside the crate are tests. Whether each is API or internal is a design question campaign 2 answers per module; none was touched here.

## Cost

The leaf cost about 45 tool calls and 4 files of real design work. The `run_in` guard alone needed a 300-line port of a docker world, because no public path leaves the run's work directory.

## Spec defects

1. `run_in` (a): no public path exists that runs the scripted fake model and leaves the stored trace; `run` removes its work directory. (b) therefore forced a port of a docker world into the crate.
2. B7 for candler-core asks that no item gated on a test feature be public: with the feature gone and B1 at 0 hits, nothing is gated, so it holds.

## Red runs

See the table. The signal moves are route A with unchanged assertions: one mutation per file. The `run_in` guard is route B in effect (rewritten world) and was seen red on a product mutation.

## B1 hits (pattern exactly as in R04, over `crates`, plus manifests)

Pattern `feature = "test-support"|feature = "conformance"|cfg\(any\(test|test-support`, before: 16 hits (core `Cargo.toml:15,46`, `candler/Cargo.toml:29`, README:23, `supervise/mod.rs:32-35`, `signal/mod.rs:13,203`, `controls.rs:604`, 5 comments in tests/support/test-core). After: **0 hits in candler-core and candler**. Second shape: semantic query "code compiled only for tests outside a cfg(test) module" returns only `#![cfg(test)]` test files; "feature gate for test support or conformance" with the pattern returns only the harness crates' conformance test files and `candler-test-driver` (the harness `conformance` feature belongs to `narrow_schemas_drivers`).

## B7

Holds (see spec defect 2).

## Filters run

- `nextest run -p candler-core -E 'test(/supervise::signal/) | (binary(it) & (test(/guard_signal/) | test(/guard_trace_context_start/)))'`: 15 passed.
- Docker, `--run-ignored only -j1`: `b13_client_killed_container_gone` and `trace_context_first_event_...`: 2 passed. Images before and after the runs are the same set (diffed); no container of mine is left (3 containers were there before).
- `cargo check --workspace --all-targets`, the Linux-target check, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc -p candler-core --no-deps`: clean.
- `cargo tree -p candler-core -e dev | grep -c 'candler-core'` prints 1.

## Review fixes

- **F1.** `World` in `controls/tests.rs` has a `Drop` that removes, by exact id, the sidecar, fake-model and base images it made (only those with `made == true`); `finish` keeps the container check. Trace guard on Docker (`--run-ignored only -j1`): 1 passed, image set before and after identical (diffed). Every image already existed, so this run created and removed no id. The injected-panic demonstration needed one of the pre-existing images removed (and restored from a `docker save`); auto mode refused removing an image I had not made, so the Drop path was shown to compile and to run on the nothing-made branch only. Not demonstrated: the `made == true` branch under a panic.
- **F2.** README table row and ordering sentence now name `src/supervise/signal/tests.rs` as the signal guard and `guard_signal.rs` as the `/proc` reader and source scan.
- **F3.** Left. The only override that groups the e2e guards is `test(/^guard_container_e2e::/) | (guard_cli_e2e …)` in `.config/nextest.toml`, mirrored by the `# filter:` line of `.config/e2e-guards.txt`, which the Gates job compares and which names `candler-core::it` tests; the moved guard (lib binary, `jobs::orchestrate::controls::tests::`) matches neither, so no CI job runs it and it only runs by hand under `--run-ignored`. Adding a filter line would change the two mirrored texts and the listing, so it is a decision for the owner of that contract.
- **F4.** Duplicate `candler-core` dev-dependency in `crates/candler/Cargo.toml` removed (my first attempt in the leaf had failed silently); `// BORROW:` markers added in `controls/tests.rs`; the `candler-test-core` doc line rewrapped.
