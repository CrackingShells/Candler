# M7a: what the plan session changed in the spec

**Date**: 2026-12-23. **Source of**: amendment A16. **Base checked**: `origin/main` at `362e0bf1`.

The M7a plan session checked the leaf's claims against `main`, crates.io, cargo 1.99 and release-plz 0.4.3. Most hold. This page records what does not, and what was decided.

## Evidence

| Spec claim | What the check found |
|:--|:--|
| The Docker build contexts move into the `candler` crate | `candler-core` builds the images (`isolation/image.rs`, `jobs/orchestrate/controls.rs`) and most tests that read the contexts are its own. A library consumer cannot build an image today, because only the binary carries the files. M7b moves `run` into the core, so it would move them again |
| `release-plz` is set to publish within the milestone's one merge | `git_only = true` with `publish = true` is a configuration error. Without `git_only`, `release-plz update` fails while a tagged package is absent from the registry. crates.io refuses trusted publishing for a crate's first version. So the first publish is manual and must come before the switch |
| A guard fails on a build-time read outside the package | `cargo publish --workspace --dry-run` (cargo 1.90 and later) compiles each crate from its own tarball, in dependency order. It is that guard, wherever the files live |
| `candler-testkit` stays unpublished | The crate no longer exists. The test-only crates are `candler-test-core`, `candler-test-std` and `candler-test-driver` |
| (absent) | `crates/candler/build_infra.rs` watches `../../assets` for the build identity; the entry follows the files |

The six crate names were free on crates.io, and `candler-evaluator` on PyPI, on 2026-12-23.

## Decisions (2026-12-23)

| # | Decision |
|:--|:--|
| E1 | The Docker build contexts and their loader live in `candler-core` |
| E2 | M7a lands in two merges, with the first publish between them. The maintainer enters every credential; the session guides the publish |
| E3 | The evaluator helper is prepared for PyPI inside M7a, and its first release is part of the same session. This answers round 03's open question |
| E4 | Six crates, one advertised install. `cargo install candler` brings the core, the CLI and both drivers. The other five are published because cargo requires every dependency of a published crate, optional ones included, to be published; each says who it is for |
| E5 | M7a makes nothing optional. The drivers bring no dependency the core lacks. M7e decides whether the MCP server is an optional feature |

Who names each crate directly:

| Crate | Consumer |
|:--|:--|
| `candler` | anyone running experiments |
| `candler-core` | a Rust program using Candler as a library |
| `candler-harness` | the author of a driver for another agent |
| `candler-harness-claude-code`, `candler-harness-opencode` | a library user who runs agents |
| `candler-schemas` | a Rust program reading Candler's records |

Merging crates later would leave dead names on crates.io, while adding one is cheap. That is why the split was settled before the first publish.
