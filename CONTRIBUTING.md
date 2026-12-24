# Contributing to Candler

Humans and agents both commit here. The rules below are what the `commit-msg` hook, `cog`, `scripts/release_due.py` and `release-plz` enforce (see [Enforcement](#enforcement)).

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/), with a mandatory scope and three types of our own (`merge`, `rdm`, `reports`):

```
<type>(<scope>): <why this change exists, imperative, lowercase>

<body: the reasoning, trade-offs and context the diff cannot show>

<footers: BREAKING CHANGE:, Resolves #n, Co-Authored-By:>
```

- The subject says why, not only what. Write a body whenever the reason does not fit in the subject.
- Subject: imperative mood, lowercase after the colon, no trailing period, at most 72 characters.
- Body lines wrap at about 72 characters.
- A breaking change uses `!` after the scope or a `BREAKING CHANGE:` footer, and its body states the migration path.
- Agent-authored commits end with a `Co-Authored-By:` trailer naming the model.

### Types

| Type | Use for |
|---|---|
| `feat` | New capability |
| `fix` | A defect corrected |
| `perf` | Faster or cheaper, same behaviour (with a measurement in the body) |
| `refactor` | Restructuring with no behaviour change |
| `style` | Formatting only |
| `test` | Tests and fixtures only |
| `docs` | Documentation outside `__roadmap__/` and `__reports__/` |
| `rdm` | Roadmaps in `__roadmap__/` |
| `reports` | Reports in `__reports__/` |
| `build` | Packaging, dependencies, environments |
| `ci` | CI workflows |
| `chore` | Repository upkeep that fits nothing above |
| `revert` | Reverting an earlier commit (body names it) |
| `merge` | The merge commit that integrates a branch |

### Scopes

A scope names the topic of the commit, never the action or a layer (`core`, `misc`, `update` are not scopes). Related commits share one scope so the history reads as a story: a milestone's plan, merge and close-out share the scope of what it builds (`rdm(schemas)`, `merge(schemas)`, `reports(schemas)`). Use these, and add a new one only when no existing scope fits:

| Area | Scopes |
|---|---|
| Operation API | `api`, `resolve`, `jobs`, `budgets` |
| Execution | `experiment`, `orchestrator`, `runner`, `isolation`, `injection`, `census` |
| Ingestion | `trace-model`, `adapter-claude-code`, `adapter-opencode` (one `adapter-<harness>` per harness), `importer` |
| Storage | `run-store`, `manifest`, `outcome-store` |
| Evaluation | `evaluation`, `outcome-algebra`, `evaluator-protocol`, `registry`, `evaluator-helper` (the Python package in `python/candler-evaluator`) |
| Analysis | `analysis`, `stats` |
| Surfaces | `library`, `cli`, `mcp` |
| Wire schemas | `schemas` |
| Documents | `design`, `readme`, `contributing` |
| Repository | `repo`, `release`, `deps`, `test-suite` (the test suite as a whole: its rules, support and cost) |

## Versioning

Six release lines, each with its own number and tags:

| Line | Tags | Covers |
|---|---|---|
| Core | `v<major>.<minor>.<patch>` | The crates `candler` and `candler-core`, which share one number |
| Harness interface | `candler-harness@<major>.<minor>.<patch>` | The crate `crates/candler-harness` |
| Claude Code driver | `candler-harness-claude-code@<major>.<minor>.<patch>` | The crate `crates/candler-harness-claude-code` |
| OpenCode driver | `candler-harness-opencode@<major>.<minor>.<patch>` | The crate `crates/candler-harness-opencode` |
| Wire schemas | `schemas@<major>.<minor>.<patch>` | The crate `crates/candler-schemas`: every schema file under its `schema/`, the roots that [R01 §The `schemas@` line holds](__design__/architecture.md) lists, and the Rust types that read and write them |
| Evaluator helper | `candler-evaluator@<major>.<minor>.<patch>` | The Python package `python/candler-evaluator`; its version lives only in its `pyproject.toml`, and it is published to PyPI from its tag, only on Eliott's go |

A number moves when its crate changes, so a release of one harness crate or of the schemas tells their users nothing about the others. Plug-ins pin a schema version.

### When a release is due

`scripts/release_due.py` alone decides it, from the commits since the last `v<version>` tag, merge commits aside. A commit calls for a release when both hold:

- its type is `feat`, `fix`, `perf` or `revert`, or it is breaking, whatever its type: `!` before the colon of the subject, or a `BREAKING CHANGE:` footer;
- it touches something published: a file of a published crate outside that crate's `tests/`, the root `Cargo.toml` or `Cargo.lock`.

When no commit does, nothing is released. A listed commit that changes no package, such as a `feat` and its revert or a root `Cargo.toml` edit that only the test crates see, cuts no tag, so it stays in the range and a later `refactor` alone is then released; this is harmless.

### What ships

Once a release is due, `release-plz` releases every crate whose package changed since its last release, whatever the types of those commits. A `refactor`, a `style` change or a crate's `README.md` therefore ships with the next release, and never makes one alone. The root `README.md` belongs to no package.

A sibling's release can also move a crate that did not change itself:

- `candler` requires its siblings by three numbers, so a release of any of them releases `candler`, and `candler-core` with it. That is how a fix reaches `cargo install --locked candler`.
- The libraries require their siblings by two numbers. A dependency's breaking release changes that requirement and moves its dependents by a patch. A project that uses the libraries and is locked on an older sibling may, after updating only one crate, lack an item that crate needs; `cargo update` of the siblings fixes it.

#### When a break reaches a dependent's public types

A patch is wrong for a library that exposes the types that broke: `candler-core` and the two drivers expose those of `candler-harness`, and all four expose those of `candler-schemas`. A project on `"0.26"` of both crates would get two versions of the dependency from `cargo update`, and stop compiling. `release-plz` cannot see this, and no commit touches the dependent, so the pull request that makes the break also raises the dependent's middle number by hand, in one commit `refactor(release): …` without `!`:

1. the crate's `version`, or `[workspace.package] version` for `candler-core`;
2. the requirements on it in the root `Cargo.toml` (two numbers) and in `crates/candler/Cargo.toml` (three numbers);
3. `Cargo.lock`, then `python3 scripts/contract_versions.py`.

`release-plz` keeps a number set above the published one. A `!` on that commit would also raise `candler`, whose manifest it edits; `build` would leave the crate's changelog without an entry.

### Bumps

The same moves serve every line. The highest one across the commits of a release wins.

| Commits that touch the crate since its last release | Bump while the version is `0.y.z` |
|---|---|
| One with `!` or a `BREAKING CHANGE:` footer | The middle number |
| Any other | The last number |

A breaking change states its migration path in the body. From `1.0.0` on, a breaking change bumps the major, a `feat` the minor and anything else the patch. The core stays at `0.y.z` through a long dogfooding period; `__design__/architecture.md` §Future features lists the stability review that decides when `1.0.0` is due.

### Schema line

| Change to a schema | Class | Bump while `0.y.z` | Commit |
|---|---|---|---|
| A record valid before becomes invalid (field removed or renamed, optional field made required, enum value removed, type narrowed) | major | The middle number | Any type with `!` or a `BREAKING CHANGE:` footer, such as `fix(schemas)!` |
| A new optional field or enum value; every record valid before stays valid | minor | The last number | `feat(schemas)` |
| Descriptions, examples or `$comment` only | patch | The last number | `fix(schemas)` |

`release-plz` reads the bump from the commit, not from the schema diff, so the commit must carry the class of its change. A change that makes any record valid before invalid is never unmarked, even when it corrects a defect: it would break every plug-in pinned to the line.

`release-plz` gives a commit's bump to every crate whose files the commit touches, so a commit that calls for a release and touches `crates/candler-schemas/` uses scope `schemas` and touches no other crate; its changes elsewhere go in a commit of their own.

### Evaluator helper line

`release-plz` does not cover the Python helper. Its version is bumped by hand in `python/candler-evaluator/pyproject.toml` by the same rules, read from the `evaluator-helper` commits since its last tag: a `feat`, `fix`, `perf`, `revert` or breaking one calls for a release, a breaking one moves the middle number and anything else the last.

A release is made in two steps, and Eliott decides it:

1. A pull request to `main` sets the version in `pyproject.toml`, runs `uv lock` there, gives the version's section of the package's `CHANGELOG.md` its number and date, and rewrites the contract pages that quote it (`python3 scripts/contract_versions.py`).
2. On Eliott's go, the tag `candler-evaluator@<version>` is cut on the merged commit and pushed. `.github/workflows/publish-evaluator.yml` refuses a tag that differs from `pyproject.toml`, builds the package, tests the wheel and publishes both archives through PyPI's [trusted publishing](https://docs.pypi.org/trusted-publishers/), from the `pypi` environment, with no stored token. The environment's required reviewer approves the run: the workflow itself checks neither who pushed the tag nor that its commit is on `main`.

## Branches and integration

- `main` is always releasable and changes only through pull requests, with one exception: a branch that touches only `__roadmap__/` and `__reports__/` releases nothing and may be pushed directly, once the maintainer agrees to that push. It is rebased onto `origin/main`, checked with `cog check origin/main..HEAD` and merged with `git merge --no-ff` first; if `main` refuses the push, it goes through a pull request. Work happens on a topic branch named `<type>/<topic>`, for example `feat/outcome-record`, usually in its own worktree: `python3 scripts/worktree.py add <path> <branch>` creates it from `origin/main` and sets it up.
- Push the branch and open a pull request against `main`. Its title becomes the merge commit's subject, `merge(<scope>): <what lands and why>`, so the merge itself records the reason. GitHub appends ` (#<number>)` to it, and the title with that suffix fits in 72 characters. Its body becomes the merge commit's body; an agent-authored one ends with the `Co-Authored-By:` trailer.
- CI runs the gates and the commit check on the pull request. Before merging, rebase the branch onto `main` (`git rebase origin/main`, then `git push --force-with-lease`).
- Merge with a merge commit; the repository refuses squash and rebase merges. The merge is a push to `main`, which runs CI again and then the release (see [Enforcement](#enforcement)).
- GitHub deletes the merged branch. Remove the worktree and its local branch with `python3 scripts/worktree.py remove <path>`, which refuses a branch `main` does not contain yet, then pull `main`, which may also carry the release job's `chore(release)` commit.

## Tools

| Tool | Used for | Version checked |
|---|---|---|
| `cog` (cocogitto) | Checking commit messages, locally and in CI | 7.0.0 |
| `release-plz` | Versions, changelogs and releases from the commits | 0.4.3, as the release job pins it |
| `cargo-nextest` | Running the tests | 0.9.150 |
| `uv` | The evaluator helper's tests and lints, and the evaluation guards that run it | 0.9.18 |
| Docker | The container guards (the lib `tests::e2e` modules and `guard_cli_e2e`, ignored by default) | Docker Desktop or a Linux engine |
| `python3` and `openssl` | The gateway's TLS fake in the container guards (`tests/fixtures/gateway/`) | Python 3.9 or later |

```
brew install cocogitto cargo-nextest uv
cargo install --locked release-plz@0.4.3   # Homebrew has no release-plz formula
python3 scripts/worktree.py sync    # in any checkout; a Claude Code session runs it on start
```

Git does not copy hooks on clone, and the installed hook is a copy of the script in `cog.toml`. `scripts/worktree.py sync` rewrites it from `main`'s `cog.toml` whenever the two differ, into the repository's `.git/hooks/`, which every worktree shares. It also refuses the settings that would break a checkout's build or bypass the hook (see its header). Incremental compilation is off in every checkout through the tracked `.cargo/config.toml`. The tracked `.claude/settings.json` runs `sync --quiet` when a Claude Code session starts, so an agent's checkout is set up before its first commit and any problem lands in its context.

## Enforcement

| Check | Runs | Rejects |
|---|---|---|
| `commit-msg` hook | On every local commit, in every worktree, kept current by `scripts/worktree.py sync` | A subject without a `type(scope):` prefix, a subject over 72 characters, then, through `cog verify`, a type or scope outside the tables above |
| `cog check <base>..<head>` | In CI (`.github/workflows/ci.yml`), on the range each pull request or push to `main` adds (run it by hand as `cog check main..HEAD`) | The same for every commit in the range, except the subject length, which only the hook checks |
| Schemas release check | In CI, on the same range as `cog check`, merge commits aside | A commit that `scripts/release_due.py` lists, touches `crates/candler-schemas/` and has no scope `schemas`, or also touches another crate under `crates/` |
| Release rule guard | In CI, in the commit check (`python3 scripts/test_release_due.py`) | A `release_due.py` that lists other commits than [When a release is due](#when-a-release-is-due) says |
| Pull request title | In CI (`pr-title.yml`), when a pull request is opened, reopened or retitled, as the subject of the merge commit it becomes | A title that is not `merge(<scope>): …` with a scope from the tables above, or that does not fit in 72 characters with GitHub's ` (#<number>)` |
| `release-plz` | In CI (`.github/workflows/ci.yml`), on a push to `main` once the gates, the commit check, the packaged build and the job run by the installed binary pass, and only when `scripts/release_due.py` lists a commit: `release-plz update` commits the new versions and changelogs as `chore(release): … [skip ci]`, then, whether or not versions moved, `release-plz release` publishes each new crate version to crates.io through [trusted publishing](https://release-plz.dev/docs/github/quickstart), with no stored token, from the `crates-io` environment, which admits only `main` and may hold the job for its wait timer, and tags it: one `v<version>` for the core, `<crate>@<version>` for a harness crate and `schemas@<version>`, with a GitHub release for the core and the schemas. A new crate's first version cannot be published this way, so the maintainer publishes it by hand and gives the crate its trusted publisher on crates.io | Nothing; while no commit calls for a release, a push releases nothing new |

The types and scopes live in `cog.toml` and equal the tables in this file; change both together. `cog` itself does not require a scope, which is why the hook checks the prefix first. A checkout without `cog.toml` passes the hook, so a branch cut before the file landed can still commit.

Commits made before `cog.toml` landed on `main` are outside every checked range: a pull request's range starts at `main`, so CI never sees them.

## Contract pages

`docs/contract/` holds one page per surface an author writes or a plug-in speaks, and `index.md`, which lists the pages and the versions they match. The reader is a coding agent, so the pages hold tables and rules, no narrative.

Every page has these `##` sections, in this order, and no other:

| Section | Holds | Comes from |
|---|---|---|
| Surface | One sentence: what the surface is, who writes it, who reads it | By hand |
| Version | The wire tag, and the release line the page matches | Generated from the committed schema files and the manifests |
| Fields | One row per property: path, type, class, default | Generated from the committed schema files in `crates/candler-schemas/schema/` |
| Refusals | The codes a reader of the surface refuses with | Generated from the code's catalog and `docs/contract/codes.toml` |
| Notes | What the generated sections cannot say | By hand |

A `###` heading inside Fields names one root of a page that has several. A union is one table per alternative, titled by its `method` or `kind`.

Each field has one class:

| Class | Meaning | Read from |
|---|---|---|
| `required` | An author sets it | The object's `required` |
| `optional` | An author may set it | A property not in `required` |
| `candler` | Candler writes it; an author never sets it | `x-candler-class` in the schema |
| `free` | Stored and never read | `x-candler-class` in the schema |

Notes are tentative. A page holds at most 120 words of them, not counting bullet markers and stamps, and each note is a bullet ending in a stamp `[checked: <line>@<version>]`, where `<line>` is `schemas`, `v`, `candler-harness` or `candler-evaluator`.

Every version number of a page sits inside a `<!-- versions -->` block. After a release, `python3 scripts/contract_versions.py` rewrites those blocks from the manifests (Python 3.11 or later, no build), refuses a block that names no release line, and with `--check` it writes nothing and exits 1 when a block differs.

After a schema file or a manifest changes, regenerate the pages and commit them with the change:

```
CANDLER_BLESS_CONTRACT=1 cargo nextest run -p candler -E 'test(/^contract_pages::/)'
```

`docs/contract/codes.toml` is append-only: a released code is never renamed or removed.

| Check | Test | Fails when |
|---|---|---|
| Generated sections | `d1_regenerating_the_pages_changes_nothing` | A page or the index differs from what the schema files and manifests generate |
| Classes | `d1_fields_agree_with_the_hand_classes` | A generated class differs from `crates/candler-schemas/tests/vectors/field_classes.toml` |
| Frame | `d2_each_page_has_the_five_sections_in_order` | A page has an extra or misplaced section, or a Notes section that is too long or unstamped |
| Versions | `d4_compatibility_table_equals_the_manifests` | A version a page quotes differs from its manifest, or sits outside a block |
