# M7a publishable crates: knowledge transfer

Closed on 2026-12-24. Anyone can run `cargo install --locked candler` and
`pip install candler-evaluator`, and a merge to `main` that releases now publishes to crates.io.

## What shipped

| Merge on `main` | What it did |
|---|---|
| `5e107518` (#98) | The Docker build contexts and their loader live in `candler-core`; six complete manifests and pages; CI builds each crate from its tarball and runs one job with the installed binary, with no checkout |
| `bb68ded9` (#99) | `release-plz` publishes through trusted publishing; the README installs from crates.io |
| `e8ba08e9` (#100) | The fix for the first release from CI, which had stopped partway |

| Published | Version | By |
|---|---|---|
| Six crates | core line 0.26.0, `candler-schemas` 0.18.1 | The maintainer, by hand |
| `candler-evaluator` (PyPI) | 0.2.0 | CI, approved by the maintainer |
| The five core crates | 0.26.1 | CI; crates.io names the run for each, and the repository holds no secret |

## What M7b inherits

- `candler_core::isolation` hands out the Docker build contexts, so `run` can move into the core
  with nothing left behind in `candler`.
- `build_contexts` refuses a context name the core does not ship. When `run` calls it from the core,
  a driver with its own base image still needs a way to pass a directory. The structs are
  `#[non_exhaustive]`, so that can be added without a break.
- The core's public surface is now a published one: a breaking change needs a minor release, and
  outside programs can depend on it.
- Two CI checks guard moves between crates: the build from tarballs refuses a file read from outside
  a package, and the dev-dependency check refuses a versioned test dependency on a sibling.

## What went well

- **A guard made of the real thing.** `cargo publish --workspace --dry-run` needed no scanner and
  caught what it was built to catch.
- **The first publish was the maintainer's, step by step.** No session saw a credential, and
  every uploaded crate has the checksum of the package built from the tag.
- **One seam review by someone who had seen none of the work** found what no leaf owned: the
  install command that ignored the lock file, yanked dependencies, names that would have become
  public for good.

## What went wrong

- **The first release from CI stopped after one crate.** `candler-core` named the two driver crates,
  which only its tests use, with a version. cargo then wants that version on crates.io to pack the
  core; `release-plz` ignores dev-dependencies when it orders the crates and published the core
  first. Every rehearsal had used cargo's own order, which counts them, and the rehearsal of
  `release-plz` stopped at its version bump. Lesson: rehearse the publishing tool's own order, or
  dry-run each crate alone against the registry, in the state between two versions.
- **The recovery was cheap because versions do not move.** With 0.26.1 half published, the next run
  kept the version and published what was missing. No yank and no manual publish was needed.
- **Processes of one CI machine killed each other's children**, because test runs shared one
  constant process marker (`f964e874`). It showed only on Linux.
- **The environment's rule for PyPI was first saved as a branch**, not a tag. Reading it back through
  the API before the release found it.

## Spend

About $48 at list prices, for an estimate of $50 and a cap of $100: the coordinating session about
$30, 17 subagents about $18. Most of the coordinator's part is a long conversation read again at
each step; the publishing day should have been a session of its own.

## Open

- **The registry token used for the first publish.** CI no longer needs it. Its revocation is the
  maintainer's and was not confirmed when this was written.
- **A question for the maintainer.** A breaking `candler-schemas` change releases the core only as a
  patch. Recommendation: it should raise the core's minor version, because the core's public types
  carry those records.

## Follow-ups

- Each run needs its own process marker, so that two jobs from two stores on one machine cannot
  reach each other's processes. Read in the code, not reproduced.
- The helper refuses graders installed from a package index, so a plug-in published on PyPI cannot
  name their version (`helper.instrument_install_unrecorded`).
- An interrupted `candler run` leaves its `docker build` running (`supervise/spawn.rs`).
- Docker children receive no `PATH` (`isolation/docker.rs`), so a credential helper may not be found.
- The preflight refusal cuts docker's error line.
- `candler --version` does not name the commit.
- No CI job builds on macOS.
- `cargo test` on a published tarball does not compile: the tests and the test-only crates are left
  out.
- The small test debts are in `01-findings_seam_review_v0.md`.
