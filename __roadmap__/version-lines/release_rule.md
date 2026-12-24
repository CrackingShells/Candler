# Release rule and version lines

**Goal**: A merge to `main` releases only when a commit calls for it, ships every crate that changed, and moves the middle number only for a break; each harness crate has its own number (P0)
**Estimate**: sonnet, $9, cap $18. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the worktree's own `target/`; the leaf removes it at its merge.
**Pre-conditions**:
- [x] `[cmd]` `git merge-base --is-ancestor claude/version-rules-f69b28 HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ✅ `[run]` `python3 scripts/release_due.py <range>` lists a `refactor` whose footer is `BREAKING CHANGE:` and a `fix` on a published crate, and lists neither a plain `refactor`, a `docs(readme)` on a crate's `README.md`, a change under a crate's `tests/`, nor a `fix` of the Python helper; the base has no such script and its regex releases the refactor
- ✅ `[run]` `cargo metadata --no-deps` gives each harness crate a version of its own; raising the workspace version leaves the three unchanged, where on the base it moves them
- ✅ `[run]` The contract pages quote `candler-harness@<version>` in the driver pages and the index, and `python3 scripts/contract_versions.py --check` fails when that number is stale
- ✅ `[static]` `CONTRIBUTING.md` and `__design__/architecture.md` §Workspace state the new lines and rules, and no sentence states the old ones
**References**: [R02 §Versioning](../../CONTRIBUTING.md) — the rules to rewrite; [R01 §Workspace](../../__design__/architecture.md) — the release-line column and the Tooling paragraph

## Step 1: Decide when a release is due
**Goal**: One reader of commit messages decides whether anything is released, footers included.
**Implementation Logic**:
1. `scripts/release_due.py [<range>]` prints one line, `<sha> <subject>`, per commit that calls for a release. With no range it reads from the last `v[0-9]*` tag reachable from `HEAD` to `HEAD`. Merge commits are left out.
2. A commit calls for a release when its type is `feat`, `fix`, `perf` or `revert`, or when it is breaking, whatever its type: `!` before the colon of the subject, or a line of the body starting `BREAKING CHANGE: ` or `BREAKING-CHANGE: `. And it must touch something that is published: a file of a published crate outside that crate's `tests/`, the root `Cargo.toml`, or `Cargo.lock`. Published crates are the members whose manifest does not say `publish = false`; read them, do not list them.
3. Exit 0 with or without lines, 2 when git or a manifest cannot be read. The output, not the status, carries the answer, so an error can never pass for "nothing to release".
4. In `ci.yml`, the release job runs it after the "main has moved" check and stops the step with "Nothing to release." when the output is empty; an error fails the step. The later publish step still runs, so a half-published release recovers.
5. In `ci.yml`, the schemas check of the `commits` job takes its candidates from the script over its range instead of reading a regex out of `release-plz.toml`. What it refuses stays the same. Its first-push case is `<sha>^!`.
6. In `release-plz.toml`, delete `features_always_increment_minor` and `release_commits`; the header comment says where the rule lives now.
7. One table-driven guard, `scripts/test_release_due.py` (standard `unittest`), builds a real git repository in a temporary directory and compares the listed subjects with a table written by hand. The `commits` job runs it.
**Deliverables**: `scripts/release_due.py` (`calls_for_release`, `published_crates`, `main`); `scripts/test_release_due.py`; `.github/workflows/ci.yml` (jobs `commits`, `release`); `release-plz.toml`
**Consistency Checks**: `python3 scripts/test_release_due.py && actionlint -shellcheck= .github/workflows/ci.yml` (expected: PASS)
**Commit**: `ci(release): release when a commit calls for it, not for a refactor`

## Step 2: Give each harness crate its own version
**Goal**: A crate's number moves only when that crate changed.
**Implementation Logic**:
1. The three harness crates take an explicit `version = "0.26.1"`. `[workspace.dependencies]` requires every published sibling by two numbers (`"0.26"`, `"0.18"`). `crates/candler/Cargo.toml` names its five siblings itself, by path and three numbers, with a comment that says why: a sibling's release must release `candler`.
2. `release-plz.toml`: the harness crates leave the group `core`; each gets `git_tag_enable = true` and `git_tag_name = "<crate>@{{ version }}"`, and no GitHub release. `candler-harness-opencode` keeps a changelog of its own. `candler`'s `changelog_include` gains `candler-schemas`.
3. The contract pages learn the line `candler-harness@`: `Versions` and `check_blocks` match every line by name and refuse an unknown one; `version_section` names the harness crate's own number and requires it to have one; the index's table has its row; a note's stamp may name it. `scripts/contract_versions.py` does the same. Regenerate the pages; do not edit them by hand.
**Deliverables**: `Cargo.toml`, `Cargo.lock`, `crates/candler/Cargo.toml`, `crates/candler-harness*/Cargo.toml`, `release-plz.toml`, `scripts/contract_versions.py`, `crates/candler/tests/it/support/contract_pages/{versions,harness,index,frame}.rs`, `crates/candler/tests/it/contract_pages.rs`, the pages under `docs/contract/` that change
**Consistency Checks**: `cargo nextest run -p candler -E 'test(/contract_pages::/)' && python3 scripts/contract_versions.py --check && cargo check --workspace --all-targets --locked` (expected: PASS)
**Commit**: `build(release): give each harness crate a version of its own`

## Step 3: State the rules
**Goal**: The documents say what the tooling does.
**Implementation Logic**:
1. `CONTRIBUTING.md` §Versioning: the lines table gains the three harness lines; one bump table serves every line (below 1.0: breaking moves the middle, everything else the last); when a release is due and what ships are stated as two rules; a refactor, `style` or crate README ships with the next release; `candler` moves with every sibling, and `candler-core` with it; a dependency's breaking release moves its dependents by a patch, so an author whose break reaches a dependent's public types raises that crate's number by hand in the same pull request (the rehearsal showed that no commit touches the dependent, so none can be marked breaking); the schema classes map to the same two moves; the helper line follows the same rules, by hand.
2. §Enforcement (schemas check, `release-plz`) and §Contract pages (stamps) follow.
3. `__design__/architecture.md`: the Release line column of §Workspace and the Tooling paragraph.
4. `python/candler-evaluator/README.md`: which number may break a plug-in.
5. Search the documents for any other statement of the old rules (colgrep), completed roadmaps and reports left alone.
**Deliverables**: `CONTRIBUTING.md`, `__design__/architecture.md`, `python/candler-evaluator/README.md`
**Consistency Checks**: `! grep -n "features_always_increment_minor\|Three release lines" CONTRIBUTING.md release-plz.toml` (expected: PASS)
**Commit**: `docs(contributing): say what moves a version and what ships`
