# First publish of the crates

**Scope**: the first versions of the six crates on crates.io, published by hand on 2026-12-24 (JST)
from the tag `v0.26.0` (`f9bbfde5`), and the evaluator helper's first release on PyPI.

## What is published

| Crate | Version | Published (UTC, 2026-12-23) |
|---|---|---|
| `candler-schemas` | 0.18.1 | 15:04:22 |
| `candler-harness` | 0.26.0 | 15:04:25 |
| `candler-harness-claude-code` | 0.26.0 | 15:04:27 |
| `candler-harness-opencode` | 0.26.0 | 15:04:29 |
| `candler-core` | 0.26.0 | 15:04:32 |
| `candler` | 0.26.0 | 15:27:46 |

The checksum crates.io serves for each equals the package cargo built from the tag.

`candler-evaluator` 0.2.0 reached PyPI on 2026-12-23 at 16:06 UTC, from the tag
`candler-evaluator@0.2.0` on `bb68ded9`, through trusted publishing.

## What was checked from the registries

| Check | Result |
|---|---|
| `cargo install --locked candler`, with no checkout (macOS, arm64) | Installed in 181 s |
| `smoke_installed.py` with that binary and `v0.26.0`'s commit | Passed: one fake-model job on Docker, sealed in 10 s |
| A new crate that depends on `candler-core = "0.26"` alone | Compiled in 34 s and wrote the 14 files of the Docker build contexts |
| `candler-evaluator` from PyPI in a new environment | Passed the wheel check, and served the example of its own page |

## What the next first publish should know

- crates.io took five new crates in one go and held the sixth, as its limit says: five at once, then
  one every ten minutes. `cargo publish --workspace` stops there; `cargo publish -p candler`
  finished it.
- cargo reads the token from `CARGO_REGISTRY_TOKEN`, so `cargo login`, which writes it to disk, is
  not needed.
- A new crate needs its first version published by hand, then its trusted publisher
  (repository, `ci.yml`, environment `crates-io`), before a merge can release it.

## Settings

- The GitHub environment `crates-io` admits only `main` and waits 5 minutes. The release job runs
  on every push to `main`, so each waits, one that releases nothing included.
- Each crate's one owner is the maintainer who published it, by their decision: the planned team
  co-owner was dropped. If that account is lost, only CI can publish, and nobody can change the
  owners or the trusted publishers.
- The trusted publishers cannot be read from outside. Those of the five core crates are proven by
  0.26.1, which CI published; that of `candler-schemas` is proven by its next release.
