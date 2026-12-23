# Release rehearsal

release-plz 0.4.3 (`cargo install --locked`), in scratch clones whose only remote is a local bare
repository, with every token unset. Base is `937ca0be` (`origin/main`: `v0.25.1`, `schemas@0.18.0`,
path-only internal dependencies). Tip is `13617d36`, merged into the base and released by the
release job's own steps (`v0.26.0`, `schemas@0.18.1`, requirements carrying versions).

## The first merge

| Line | Before | After | Tag and GitHub release |
|---|---|---|---|
| `candler-schemas` | 0.18.0 | 0.18.1 | `schemas@0.18.1` |
| Core (`candler`, `-core`, `-harness`, `-harness-claude-code`, `-harness-opencode`) | 0.25.1 | 0.26.0 | `v0.26.0` |

`release --dry-run` names those two tags and releases and nothing else; the test-only crates are
left alone. The bumped tree passes `cargo publish --workspace --dry-run` (exit 0, six crates
verified) and `contract_versions.py --check`. A second `update` on the tagged tree changes nothing.
The versions the maintainer publishes by hand are those of the tagged `chore(release)` commit, not
of the merge commit, which still says 0.25.1 and 0.18.0.

## The release job runs two versions

The job pins 0.4.3 for `update`, then `release-plz/action@v0.5` installs its own release-plz over
it: its `version` input defaults to `0.5.0`
(<https://raw.githubusercontent.com/release-plz/action/v0.5/action.yml>, read 2026-12-23). So the
tags, the releases and, after the switch, the publishing are done by 0.5.0. `release --dry-run`
with 0.5.0 on the first merge's tree names the same two tags, and its trusted publishing condition
is the one of 0.4.3 (`release_plz_core` 0.44.0). `version: "0.4.3"` on that step would make the job
run one version; neither branch changes it here.

## One commit after a release

Core line versions are written `core`, schema line `schemas`.

| Commit, alone | Base (core 0.25.1, schemas 0.18.0) | Tip (core 0.26.0, schemas 0.18.1) |
|---|---|---|
| `fix(schemas)` in `candler-schemas/src` | schemas 0.18.1, **core 0.25.2** | schemas 0.18.2, **core 0.26.1** |
| `feat(schemas)` | schemas 0.19.0, **core 0.25.2** | schemas 0.19.0, **core 0.26.1** |
| `feat(schemas)!` | not run | schemas 0.19.0, **core 0.26.1** |
| `fix(cli)` in `candler/src` | core 0.25.2, schemas unchanged | core 0.26.1, schemas unchanged |
| `docs(readme)`, root `README.md` | **nothing** | **nothing** |
| `docs(readme)`, `crates/candler/README.md` | not run | core 0.26.1, schemas unchanged |

- Versions in the requirements do not change which crates bump. They change what is rewritten: on
  the tip the six `[workspace.dependencies]` versions follow, on the base there is nothing to
  rewrite and git-only mode propagates through the path dependencies
  (`release_plz_core` 0.43.0, `command/update/package_dependencies.rs`, `should_update_dependency`).
- A schema release has always taken the core with it; the `chore(release)` commits of the history
  show it. CONTRIBUTING did not say so and now does.
- The core's patch writes no core changelog entry.
- A patch of the core can move its `candler-schemas` requirement from 0.18 to 0.19, which Cargo
  treats as incompatible. Once published, a library user who also names `candler-schemas = "0.18"`
  gets two copies of the types from a core patch. Not changed here: it is a versioning decision.
- The root `README.md` alone releases nothing, so the switch leaf's proof release needs its
  correction in `crates/candler/README.md` too.

## The switch

With `publish = true` and no `git_only`, `release-plz update` accepts the configuration, finds none
of the six names on crates.io (so all are free today) and exits 1:

```
package `candler-schemas` not found in the registry, but the git tag schemas@0.18.1 exists. Consider running `cargo publish` manually to publish this package.
```

So the switch must not reach `main` before the six first versions are published.

- Trusted publishing needs no step: `release` obtains the token itself when it runs in GitHub
  Actions, targets crates.io, has no registry token and is not a dry run
  (`release_plz_core` 0.43.0, `command/release.rs`, `release_package`). The job only needs
  `id-token: write`. A failed exchange is a warning, and the publish then fails for lack of a token.
- The release job would now build every crate while publishing. The dry run took about three
  minutes here with a warm cache; the switch raises `timeout-minutes` from 10 to 30.

## Sources

- <https://release-plz.dev/docs/github/quickstart> — trusted publishing: `id-token: write` on the
  job that runs `release`, no `CARGO_REGISTRY_TOKEN`, a new crate published by hand first
- <https://release-plz.dev/docs/config> — `git_only` with `publish = true` is an error
- <https://release-plz.dev/docs/faq> — packages with `publish = false` are not published

## Not covered

Registry mode was run only up to the missing crates. Nothing was published, and no GitHub release
was created, so the text of the release notes was not seen. `cargo-semver-checks` is not installed
here or in the release job, so no bump comes from an API check.
