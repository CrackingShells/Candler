# Seam review of the publishable crates

One reviewer who had seen none of the work read `origin/main...feat/m7a-publishable-crates` for what
no leaf owns. Nothing blocked the first merge, and no path publishes anything before the maintainer
acts. The first publish is made from the tag the first merge creates, so what had to be right before
that publish was fixed before the merge.

## Fixed on the branch

| Finding | Consequence if published | Change |
|---|---|---|
| The page advertised `cargo install candler`; Rust 1.99 then ignores the packaged `Cargo.lock` | A bad release of any dependency breaks installs while CI stays green | The advertised command is `cargo install --locked candler`, the one CI runs |
| `Cargo.lock` held four yanked versions | `--locked` users build them, with warnings | Those four updated, nothing else |
| `register_m2b_steps`, `M2bServices` were public | A milestone's name in every consumer's code; a rename breaks them | `register_execution_steps`, `ExecutionServices` |
| `ImageAssets` could be built literally by a consumer | A third image breaks them | `#[non_exhaustive]` |
| `jsonschema` was required at exactly one version | A consumer cannot take its next patch | `"0.60.2"`, a lower bound |
| The macOS build needs Apple's Command Line Tools | A build error that names `libproc` | Said on the crate page |
| A driver author with their own base image had no instruction | `build_contexts` refuses the name | Said on the `candler-harness` page |
| A pull request that changes only a crate's page skipped the package check | The error appears on `main` and holds the release | Crate pages count as code in the filter |
| Three texts said less than what the release waits for | A search for the cause in the wrong job | Corrected |

## Moved into the publishing leaves

A trusted publisher that names only a repository and a workflow file trusts every branch that can
edit that file. `first_publish` now creates the GitHub environment `crates-io`, limited to `main`,
before the publishers are registered with it, and `publish_switch` puts the release job in it and
pins that job's actions by commit.

## Answered, not changed

- **Required status checks.** `main` has none. The release job and roadmap-only changes push to
  `main` directly, which required checks would refuse; the merge waits for green checks by hand.
- **A core operation that calls `build_contexts` with a driver's own name** (M7b's `run` in the
  core) must keep a way to pass a directory the core does not ship. Both structs are
  `#[non_exhaustive]`, so it can be added without a break. For M7b's plan.
- **A macOS build in CI.** A follow-up: macOS is only built on developers' machines.

## Tests on the integrated branch (macOS, arm64)

- The 25 real-Docker guards pass.
- The whole suite: 852 of 853 on the final code, never fully green in one run here. The
  `guard_wiring::wiring_stop_*` rows report `exec timed out` now and then on this loaded machine,
  run alone too: they give a fake `docker exec` 2 s. The code they exercise is unchanged by this
  branch, and nine later runs each of the branch and of `main` all passed.
- `cargo publish --workspace --dry-run` keeps working once a version is on crates.io: a throwaway
  workspace that reused the newest version of a published crate was built against its local copy,
  with a warning. With an older version cargo picks the newer published one, so a branch behind
  `main` must be rebased before its packaged build means anything.

## Small debts seen on the way

- The `evaluation::engine` tests find the target directory by its `CACHEDIR.TAG`, which cargo writes
  only when it creates that directory: a `CARGO_TARGET_DIR` made beforehand fails twelve tests.
- Some real-Docker tests remove a container without its anonymous volume; a run left ten.
- An interrupted `candler run` leaves its `docker build` running (`supervise/spawn.rs`).
- Docker children receive no `PATH` (`isolation/docker.rs`), so a credential helper may not be found.
- The 2 s that `wiring_stop_*` gives a fake `docker exec` is short for a loaded machine.
