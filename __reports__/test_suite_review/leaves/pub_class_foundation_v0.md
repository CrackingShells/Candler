# Foundation leaf: criterion and test support (v0)

Leaf `__roadmap__/test-suite-interlude-2/foundation.md`, branch `test/pub-class-foundation`.

## Where things are

- The criterion: `__design__/architecture.md`, `### Workspace`, subsection `#### What a crate exposes`
  (C1-C4, the internal definition, four rules, three worked examples). `AGENTS.md` §Tests links to it
  from the sentence "Whether a `pub` item is API is a design decision about its consumers".
- Test support: `crates/candler-core/src/test_support/` (`mod.rs` with T1-T4, `docker.rs`, `events.rs`),
  reached by `#[cfg(test)] mod test_support;` in `lib.rs`.

## The T4 probe

`#[cfg(test)] extern crate self as candler_core;` at the crate root. Two files, each included where a copy lived.

| Source file | Include site | Result |
|---|---|---|
| `events.rs` (`Silent`, written against `candler_core::supervise::EventSink`) | in-crate `test_support` | compiles |
| | `candler-test-core/src/fakes/events.rs`, by `#[path]`, re-exported as `Silent` | compiles |
| | `tests/it/support/`: no copy there; it reaches `Silent` through `candler_test_core` | not needed |
| `docker.rs` (`Ran`, `run`, `docker`, `image_id`, `random_hex`, `random_job`; std and `candler_schemas` only) | in-crate `test_support` | compiles |
| | `tests/it/support/gateway.rs`, by `#[path]`, re-exported | compiles |
| | `candler-test-core`: holds no copy | not needed |

All include sites compile, so one source is kept and the copies are deleted: the `Ran`/`docker`/`random_job`
block of `gateway.rs`, `Silent` in `candler-test-core`, `image_id` in `guard_container_e2e/controls_e2e.rs`,
and the four helpers of `controls/tests.rs`. Notes:
- The shared files use `pub` items (a `pub(crate)` item cannot be re-exported by `candler-test-core`).
  The module is private and test-only, so nothing leaves the crate; `cargo build -p candler-core --release`
  has no `test_support` symbol (`nm` on the rlib: 0).
- `events.rs` is `#[cfg(unix)]` because `supervise` is.
- `tests/it/support/test_image.rs` is untouched.

## Helpers moved and removed

From `controls/tests.rs`: `docker` (now `Ran`-shaped: `ok()`, `must()`, `both()`), `image_id`,
`random_job`, `Silent`. The `World` image cleanup stays: it removes three guard-specific images and has one
user in the crate, so T2 keeps it there.

## Duplicates left

- `Silent` as a local struct in `src/supervise/git.rs` (tests), `src/runner/references.rs` (tests),
  `crates/candler/src/commands/{resolve,preflight}.rs`; the in-crate two can take `test_support::events::Silent`.
- `ControlWorld` in `tests/it/guard_container_e2e/controls_e2e.rs` repeats most of the controls `World`;
  it is an integration-test world, not a unit-test helper, and is left.

## The guard on Docker

`docker image ls -q | sort` before: 22 ids; after each run: identical.

Green (`cargo nextest run -p candler-core --lib --run-ignored only -j1 -E 'test(/trace_context_first_event/)'`):

    PASS [  11.718s] (1/1) candler-core jobs::orchestrate::controls::tests::trace_context_first_event_is_the_first_request_with_tools_on_both_harnesses
    Summary [  11.719s] 1 test run: 1 passed, 33 skipped

Mutation 1 (the one the spec suggests): `min_by_key` to `max_by_key` in `census_context`. Still green, so it
does not bite here: the sidecar writes one context line per run (for the first request with tools), so
min and max pick the same line. The `min` is guarded by `guard_trace_context_start`, not by this guard.

Mutation 2: `census_context` returns `frame + 1` (the index of the wrong line). Red:

    FAIL [  10.908s] (1/1) ... trace_context_first_event_is_the_first_request_with_tools_on_both_harnesses
    "claude-code: the event is the gateway's line None, not the first request with tools (Some(2))",
    "claude-code: the event differs from the gateway's line",
    "opencode: the event is the gateway's line None, not the first request with tools (Some(2))",
    "opencode: the event differs from the gateway's line",

Reverted (`git checkout`), green again: `1 test run: 1 passed, 33 skipped`.

## Spec defects and deviations

- The branch was cut at `da1db58f`, one commit behind `test/pub-classification` (`ca4a812a`, a roadmap
  status commit), so the first pre-condition failed. Fast-forwarded the branch; no code differed.
- Gate `cargo nextest run -p candler-core --lib -E 'test(/controls::tests/)'` selects no test (the only test
  there is `#[ignore]`) and nextest exits "no tests to run". It compiles the module; use `--no-tests pass`
  or the ignored run above as the evidence.
- The `AGENTS.md` link text is "Whether a `pub` item is API", so `grep 'What a crate exposes' AGENTS.md`
  does not match; the link target is `#what-a-crate-exposes`.
- The mutation suggested by the spec does not bite (above); mutation 2 stands in.
- `crates/candler`'s tests do not include `test_image.rs` by path in this tree; unchanged, `cargo nextest run -p candler --no-run` builds.

## Checks

`cargo check --workspace --all-targets` and the `x86_64-unknown-linux-gnu` check, `cargo clippy --workspace
--all-targets -- -D warnings`, `cargo fmt --check`: pass. `binary(it) & test(/guard_gateway|guard_container|guard_census_gateway|guard_egress/)`:
44 passed.

## Files touched

`__design__/architecture.md`, `AGENTS.md`, `crates/candler-core/src/lib.rs`, `src/test_support/{mod,docker,events}.rs`,
`src/jobs/orchestrate/controls/tests.rs`, `tests/it/support/gateway.rs`,
`tests/it/guard_container_e2e/controls_e2e.rs`, `crates/candler-test-core/src/fakes/events.rs`, this report.
