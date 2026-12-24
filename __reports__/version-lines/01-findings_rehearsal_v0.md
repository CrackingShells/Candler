# Rehearsal of the version rules (release-plz 0.4.3, f7b527b4)

## Verdict

Every row of the leaf's table holds. The publish dry run, the versioned dev-dependency check and
the install from the packed crates pass (`candler 0.26.2`).

The campaign goal does not hold for one kind of release. After a sibling's breaking release, a
library that exposes that sibling's types gets a patch number, and a consumer's build stops
compiling after `cargo update` (case C, observed). The rule "the commit that changes that crate is
marked breaking" cannot apply: no commit changes that crate. A hand-set number works (case A).

## The table

"+p" is the last number, "+m" the middle one. cli = `candler`, cc and oc = the drivers. A crate not
named did not move. Baseline after case 1: 0.26.2, schemas 0.18.1.

| Case | Expected | Observed | Holds |
|---|---|---|---|
| Branch against crates.io | cli, core, 3 harness crates 0.26.2; schemas same | 0.26.1 to 0.26.2 for those five; schemas 0.18.1 | yes |
| `feat` core; `fix` core | core, cli +p | 0.26.3 each | yes |
| `refactor` alone; crate README alone | nothing | script lists nothing | yes |
| `refactor` harness, then `feat` core (also via a `--no-ff` merge) | harness, core, cli +p | harness, core, cli 0.26.3 | yes |
| same, narrowed `release_commits` | harness left behind | core, cli 0.26.3; harness 0.26.2 | yes |
| `!` in core | core +m | core, cli 0.27.0 | yes |
| footer on `refactor` of harness | harness +m, others at most +p | harness 0.27.0; core, cc, oc, cli 0.26.3 | yes |
| compatible schemas change | schemas, core, cli +p | schemas 0.18.2; core, cli 0.26.3 | yes |
| `fix` in one driver (cc, then oc) | driver, core, cli +p | as expected | yes |
| `fix` of `Cargo.lock` alone | core, cli +p | 0.26.3; **no changelog entry** | numbers yes |
| `fix` of `tests/` alone; of the helper alone | nothing | script lists nothing (forced run: nothing) | yes |
| second run after a release | nothing | script lists nothing (forced run: nothing) | yes |
| **Added A** (below) | | | |
| **B** `feat(api)` + exact `revert(api)`, run | nothing, no tag | script lists 2; release-plz moves nothing | yes |
| B, then `refactor` alone in core | releases | core, cli 0.26.3; changelog has the refactor only | yes |
| **C** `feat(harness)!`, harness only | | harness 0.27.0; core, cc, oc, cli 0.26.3; schemas 0.18.1 | see C |
| extra: `fix(schemas)!` | | schemas 0.19.0; harness, cc, oc, core, cli +p; requirement 0.19 | |
| extra: `fix(opencode)!` | | oc 0.27.0; core, cli +p | |
| extra: `chore(harness)!` | | harness 0.27.0, changelog "Chore [breaking]"; cc, oc, core, cli +p | |
| extra: `fix(cli)` alone | | cli, core 0.26.3 (shared number) | |
| extra: held refactor, then an unrelated fix (core, or oc) | | harness ships with it, with its "Refactoring" entry | |
| extra: three releases, harness skips the 1st and 3rd | | harness 0.26.2, 0.26.3 (2nd), 0.26.3; compare link correct | |
| extra: `feat(schemas)!` released, then `fix(core)` | | second release: core, cli +p only | |
| extra: `fix(deps)` raising a floor in root `Cargo.toml` | | core, cli +p; **no changelog entry** | |
| extra: `fix` of a root lint; `fix` pinning a dev-only dependency | | listed as due, nothing ships | |

The root requirement of a sibling
changes only when its middle number moves (harness 0.26 to 0.27 in C); candler's three-number
requirement follows every release of that sibling.

No added changelog section is empty. Where a sibling's release moves a crate, that crate's changelog
gains no section at all. candler's changelog carries the sibling's entry (harness or schemas).

## A: hand-set number

After `feat(schemas)!`, a second commit sets one number by hand. release-plz keeps it ("local
version > registry version. Only changelog will be updated"). It neither adds to it nor undoes it.

| Hand-set | Commit subject | harness | core, cli | cc, oc | schemas | Changelog of the hand-set crate |
|---|---|---|---|---|---|---|
| harness | `build(release)!` | 0.27.0 | **0.27.0** | 0.26.3 | 0.19.0 | "Build [breaking]" |
| harness | `build(release)` | 0.27.0 | 0.26.3 | 0.26.3 | 0.19.0 | none (`build` is skipped) |
| harness | `refactor(release)` | 0.27.0 | 0.26.3 | 0.26.3 | 0.19.0 | "Refactoring" entry |
| core | `build(release)!` | 0.26.3 | 0.27.0 | 0.26.3 | 0.19.0 | core: none; candler: entry |
| core | `build(release)` | 0.26.3 | 0.27.0 | 0.26.3 | 0.19.0 | core: none; candler: no mention |

- The `!` on the harness commit drags core and candler to 0.27.0, because the commit edits
  `crates/candler/Cargo.toml`.
- Smallest edit, harness: its `version`; the requirement in root `Cargo.toml` (`"0.27"`) and in
  `crates/candler/Cargo.toml` (`"0.27.0"`); `Cargo.lock`; `python3 scripts/contract_versions.py`.
  Subject `refactor(release): …`, no `!`.
- Smallest edit, core: `[workspace.package] version`; `candler-core` in the same two manifests; the
  lock; the contract pages. Same subject.
- Leaving out either requirement fails resolution. A stale lock fails `--locked`. Stale contract
  pages fail `contract_versions.py --check`.

## C: what a consumer resolves

The released states were packed with `cargo package` and resolved by a consumer of
`candler-core = "0.26"`, `candler-harness = "0.26"`, `candler-schemas = "0.18"`, with the packed
crates patched over crates.io.

- `cargo update` gives core 0.26.3 and **two** harness crates: 0.26.2 (the user's) and 0.27.0
  (core's).
- A call to `candler_core::runner::exec::spawn::live_observer` with the user's
  `Box<dyn TraceReader>` fails: `E0308 mismatched types ... multiple different versions of crate
  candler_harness`.

So harness consumers are safe only if they do not also use core. Read, not run: the drivers take the
same path (patch number, new harness requirement), so a user of `candler-harness = "0.26"` with a
driver `"0.26"` should break too; a breaking schemas release does the same to any library exposing
schema types. For this case the hand-set number belongs on the dependents (core, drivers), not on
the crate that broke. `cargo install candler` is unaffected.

## Surprises and causes

1. **Patch release that breaks consumers** (C). Cause: release-plz bumps a dependent whose only
   change is a requirement by the last number.
2. **Versions with no changelog entry at all** (lock-only fix, root floor raise). Cause: no commit
   touches a package path, so release-plz substitutes `chore: update Cargo.lock/Cargo.toml
   dependencies`, which `commit_parsers` skips. The `fix` subject is lost; the GitHub release body
   would be empty (read, not run).
3. **Case 1 harness crates ship 0.26.2 without a section.** Their only change is `build(release)`,
   which is skipped. opencode's new `CHANGELOG.md` holds only `## [Unreleased]`.
4. **candler's changelog shows "[breaking]" under a patch number** when a sibling breaks.
5. **Narrowed `release_commits`:** candler's changelog still lists the harness refactor that did not
   ship.
6. **Publishing does not depend on the script** (read in `ci.yml`, not run): the `release-plz
   release` step runs on every push to `main`. A hand-set version merged with nothing due would be
   published, although `release_due.py` listed nothing.

## `--registry-manifest-path` against crates.io

Case 1 run both ways gives an identical diff and identical bump lines. In source mode release-plz
has no published commit sha, so history is bounded by tags alone (every released crate is tagged in
the baseline), and it compares the source `Cargo.toml` and `cargo package --list` instead of
`Cargo.toml.orig`. No difference was seen. The later cases were not checked against a registry.

`cargo-semver-checks` is not installed here and `ci.yml` does not install it, so bumps come from
commits alone.

## Commands

Each run is, in a scratch clone of the case, with every token variable removed:

```sh
python3 scripts/release_due.py
release-plz update --repo-url https://github.com/CrackingShells/Candler \
    [--registry-manifest-path <last released state>/Cargo.toml]
python3 scripts/contract_versions.py     # then commit and tag locally
```

The packages were checked with `cargo publish --workspace --dry-run`, the `package` job's
dependency check, `python3 scripts/install_packaged.py --root <dir>` and the installed
`candler --version`. The case scripts lived in a scratch directory and are not kept.

## The first live release (2026-12-24)

The merge of https://github.com/CrackingShells/Candler/pull/101 released what the first case showed. crates.io has 0.26.2 of `candler`, `candler-core` and the three harness crates, and `candler-schemas` stays at 0.18.1. The tags `v0.26.2` and `candler-harness@0.26.2`, `candler-harness-claude-code@0.26.2`, `candler-harness-opencode@0.26.2` name the version commit, and only `candler` got a GitHub release. The published `candler` requires its siblings by three numbers and the libraries theirs by two. After it, `scripts/release_due.py` lists nothing.
