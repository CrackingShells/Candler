Title: merge(test-suite): move test code out of the product crates

## Why

The product crates carried code that existed only for tests:
- a `test-support` feature in candler-core, with candler-core depending on itself to switch it on;
- a `conformance` feature in candler-harness;
- `testing` modules;
- public overrides such as `with_signaller`, `kill_all`, `with_verifier` and `destroyer_for_tests`, which let a test replace the code that signals processes.

Library users could reach all of it, and every product change paid for a second compiled shape of candler-core. This branch moves test support into three test crates, each limited to the layer it may reach, and replaces the overrides with pure decisions over facts. Unit tests stay in each crate's own `#[cfg(test)]` modules, as Rust intends.

## Changes

- **Three test crates, dev-dependencies only, serving the integration tests under `tests/`:**
  - `candler-test-std` (renamed from candler-testkit) reaches nothing in Candler. It holds the oracle side: waits, leak scans and encodings.
  - `candler-test-driver` reaches candler-harness and candler-schemas. It holds the shared driver suite that was the harness `conformance` feature.
  - `candler-test-core` reaches candler-core and below. It holds the fixtures and fakes that were `candler_core::testing` and `isolation::testing`.
- **No test feature left in a product crate.** candler-core's `test-support` feature, its self dev-dependency, candler's line enabling it and every item gated on it are gone. So is candler-harness' `conformance` feature.
- **The signal guard and the marker sweep decide over read facts.** `supervise::signal` reads the OS into facts (`/proc` on Linux) and decides from them; `jobs::runtime::sweep` does the same through `decide_sweep`. The guards of those decisions live in sibling `tests.rs` files. The overrides `with_verifier`, `with_inspector`, `Inspector`, `with_identity`, `seed_unchecked`, `with_listing` and `signal_all` are deleted.
- **Test-only supervisor seams deleted:** `with_signaller`, `kill_all`, `destroyer_for_tests`, `secret_hex` and `holds_group`. The guards now drive real children that trap TERM into a log. `supervise::signal` and `Supervisor::guard` are crate-internal.
- **Schema test tooling compiled only for tests.** The drift check and its bless step moved into candler-schemas' `#[cfg(test)]` modules.
- **The rule is written down.** AGENTS.md §Tests names the three crates and their layers, and keeps unit tests in the crate's own `cfg(test)` modules. It says nothing compiled outside `cfg(test)` exists for tests, that whether a `pub` item is API is a design decision rather than a count of its callers, and that a seam a test needs is a pure decision over facts or an injected clock.
- **Breaking changes**, each carrying a `BREAKING CHANGE:` footer: the removed features and modules, the deleted overrides, and the schema tooling that is no longer public.

## Hard parts

- **Tests inside a crate cannot use candler-test-core or candler-test-driver.** Both link a second copy of the crate under test, whose types do not unify with the crate's own. A guard moved into a module's `tests.rs` has to build its fixtures from the crate's own types.
- **Usage does not decide test-only.** An inventory found 582 `pub` items whose only users outside their crate are tests. Some are API no in-repo consumer calls yet: the harness parses its own setting text with `from_text`, and candler-schemas is a wire contract plugins pin on their own release line. Only items test-only by construction were removed. The rest are listed with the visibility their crate-internal users would allow, for the next campaign to classify module by module.
- **Real signals in guards.** Replacing the signal overrides with real children needed bounded TERM-trapping children, a drop-kill helper for bystanders, and group cleanup that also kills groups whose leader is already reaped. The refusal rows for the caller's own pid and for pid 1 stay at unit level over facts: sending real signals there is unsafe.
- **The control-runner guard.** No public path both runs the scripted fake model and keeps the stored trace. Its guard therefore moved into the crate, with a small Docker world of its own that removes its images on drop.

## Not covered

- **The `pub` items only tests use** stay public. The inventory in `__reports__/test_suite_review/leaves/pub_inventory_v0.md` lists them per crate and test file; deciding which are API is the next campaign's design work.
- **The Linux `/proc` reader** ran here only through the Linux type check; CI runs it.
- **The panic path of the Docker world's image cleanup** was not demonstrated.
- **The trace-context guard** is in no CI e2e filter, as before.

## Observations

- **candler-core is still compiled twice** across `cargo build --workspace` and `cargo build --workspace --tests`, now with no features in either. Dev-dependencies enable extra features of `once_cell`, `getrandom`, `bit-set` and `bit-vec`, so core's dependency hash differs. Aligning those features in the workspace manifest would remove it. Within a single `build --tests`, core is built once.
- **Stale `codes.toml` rows stay.** The file is append-only, so `[internal]` rows for moved enums (`candler_harness::conformance::Failure`, `candler_schemas::generate::SchemaFileError`) stay next to their new ones. A retire mechanism for internal rows would keep the file true.
- **Gates.** fmt, clippy with `-D warnings`, rustdoc with `-D warnings` and the Linux check are clean. The full nextest run passes: 838 run, 838 passed, 31 skipped.
- **The boundary map** (feature gates, test modules, overrides, layers, imports, test users, test-only `pub`, docs) is re-run with its before/after table in `__reports__/test_suite_review/leaves/interlude_close_v0.md`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
