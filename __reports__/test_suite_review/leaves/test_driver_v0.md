# Leaf report: test_driver (v0)

Branch `test/interlude-driver`. The driver conformance suite moved from candler-harness
(feature `conformance`) to the new crate `candler-test-driver`.

## Test counts

Command: `cargo nextest run -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode --test it --no-tests=fail -E 'test(/conformance/)'`

| State | Tests run | Passed | Skipped |
|---|---|---|---|
| Base (untouched worktree) | 13 | 13 | 45 |
| After the move | 13 | 13 | 45 |

## Boundary map rows (raw hits)

- B1 over `crates/candler-harness` (`feature = "test-support"|feature = "conformance"|cfg\(any\(test`; manifest `test-support|conformance`): 0 hits.
- B2 over `crates/candler-harness/src` (`mod testing|mod conformance|testing::|conformance::`): 0 hits.
  Second shape (colgrep semantic, no pattern, over `src`): no conformance or feature-gated unit.
- B4: `candler-test-driver` `[dependencies]` are `candler-harness` and `candler-schemas`; `use candler_` in its `src`: `conformance.rs` uses `candler_schemas::` (2) and `candler_harness::` (1) plus `use candler_` lines (5).
- B5: `candler_test_driver` over the product `crates/*/src`: 0 hits. `cargo tree -p candler-harness -e dev -d` reports no duplicate package: one candler-harness reaches the tests.
- B6: `candler_harness::conformance` over `crates`: 0 hits. `candler_test_driver` users (3 files, 4 uses):
  - `crates/candler-harness/tests/it/conformance_shapes.rs:28`, `:105`
  - `crates/candler-harness-claude-code/tests/it/conformance.rs:27`
  - `crates/candler-harness-opencode/tests/it/conformance.rs:23`

## Finding

The suite matches `#[non_exhaustive]` enums of candler-harness (`EnvValue`, `Action`,
`CollectSpec`) exhaustively. That compiles inside candler-harness and not from another crate.
Four match sites gained a wildcard arm that returns a `Failure` ("the suite does not know this
..."), so a new variant fails the suite instead of passing unchecked. No item of candler-harness
was made `pub`; no other visibility need appeared.

Ruling (coordinator): accepted. `#[non_exhaustive]` forces the wildcard arms across the crate
boundary, and failing closed is the right behaviour for a conformance suite. Each arm carries an
`EXHAUSTIVE:` comment.
