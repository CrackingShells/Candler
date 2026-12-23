# Packaged build gate

Leaf: [package_gate](../../../__roadmap__/m7a-publishable-crates/packaging/package_gate.md).

## Seen red, then green

A scratch commit added `include_bytes!("../../../README.md")` to `crates/candler/src/main.rs`.
`cargo check -p candler` passed on it. `cargo publish --workspace --dry-run` exited 101:

```
Verifying candler v0.25.1
error: couldn't read `src/../../../README.md`: No such file or directory (os error 2)
   --> src/main.rs:175:28
error: could not compile `candler` (bin "candler") due to 1 previous error
error: failed to verify package tarball
```

The commit was dropped. Without it the command exits 0 and verifies the six crates.

## Page and licence check

The step after the dry run wants one `.crate` per publishable member, each with `README.md` and the
root `LICENSE`. Seen red with one file removed at a time, then green with it restored:

```
::error::candler-harness-0.25.1 holds no copy of the root LICENSE
::error::candler-harness-opencode-0.25.1 holds no README.md
```

## Packages

| Crate | Compressed (bytes) | Files |
|---|---|---|
| `candler-schemas` 0.18.0 | 231819 | 69 |
| `candler-harness` 0.25.1 | 48295 | 16 |
| `candler-harness-claude-code` 0.25.1 | 45674 | 16 |
| `candler-harness-opencode` 0.25.1 | 42581 | 12 |
| `candler-core` 0.25.1 | 945339 | 327 |
| `candler` 0.25.1 | 102769 | 29 |

Each holds its README and a `LICENSE` identical to the root one (a symlink in the tree, a regular
file in the tarball), and no `tests/` directory. `candler-schemas` holds `schema/` (35 files),
`candler-core` `assets/` (14).

## Time and size

On the development Mac, through `sccache`, whose shared cache was not emptied:

| Target dir | Wall time | Dir size after |
|---|---|---|
| empty | 57.5 s | 2.3 GB |
| warm | 7.5 s | 2.3 GB |

The 57.5 s is therefore a lower bound for a runner with no cache. The job has not run on GitHub.
It restores the gates' `workspace` cache, because the dry run builds into the same `target/debug`,
and saves none.

## What surprised

- The dev-dependencies of `candler-core` on the two drivers carry a version now, so the packaged
  manifest keeps them: both drivers have to reach the registry before the core does. cargo orders
  them so.
- cargo warns that `Cargo.lock` holds yanked versions of `serde`, `serde_core`, `serde_derive`
  (1.0.229) and `pin-project-lite` (0.2.17).
- cargo packs a crate whose README or licence is gone without a word, so the job checks the
  packages itself (below).
- A second dry run with the same target dir is not a clean one. cargo unpacks sibling crates into
  `~/.cargo/registry/src/-<hash>/candler-*`, the hash being that of the target dir's temporary
  registry, and does not unpack a version again: dependents then build against the first run's
  siblings. Delete those directories before a local rerun. A fresh runner has none.
