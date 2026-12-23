# Evaluator helper package

**Goal**: The author of an evaluator plug-in can install `candler-evaluator` from a built package, and a tag is all it takes to release it (parallel with the assets leaf)
**Estimate**: Sonnet, $4, cap $8. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor feat/m7a-publishable-crates HEAD` succeeds in the leaf's worktree
- [ ] `[nl]` The `designing-tests` skill is loaded, and PyPI's trusted publishing documentation is read through Context7 or the web before the workflow is written
**Success Gates**:
- ⬜ `[run]` In a new virtual environment outside the repository, the built wheel is installed and `python -m candler_evaluator echo_plugin` answers a `describe` request. CI does the same on every change; it does not on the base
- ⬜ `[run]` The release workflow's version check refuses a tag that differs from `pyproject.toml`, shown by running the check with a wrong tag
- ⬜ `[static]` The job that may publish has `id-token: write`, builds nothing, runs only on a `candler-evaluator@*` tag, and names the `pypi` environment; no other job has that permission
- ⬜ `[run]` The wheel and the source archive hold the licence text, and neither holds tests, caches or a virtual environment
**References**: [R03 §Evaluator helper line](../../CONTRIBUTING.md) — the tag line and who cuts it; [R02 §Decisions](../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md) — E3; `CrackingShells/Hatch` `.github/workflows/publish.yml` — the organisation's precedent for trusted publishing, the `pypi` environment and pinned actions

## Step 1: Complete the package
**Goal**: What PyPI will show and ship is complete.
**Implementation Logic**:
In `pyproject.toml`: authors as the organisation, keywords, classifiers, project URLs and the licence file; the source archive lists what it includes, so tests and scratch stay out. The page is the README: its first paragraph says what the package is for and names Candler, with no link that only works inside the repository. The version follows CONTRIBUTING: no tag exists, the manifest says `0.2.0`, and the changelog has only `Unreleased`; so the first release is `0.2.0` and that section takes its number and loses the sentence saying the package is never published. The date is written when the tag is cut.
**Deliverables**: `python/candler-evaluator/{pyproject.toml,README.md,CHANGELOG.md,LICENSE}`
**Consistency Checks**: `cd python/candler-evaluator && uv build --out-dir <scratch> && uvx twine check --strict <scratch>/*` (expected: PASS)
**Commit**: `build(evaluator-helper): complete the package for PyPI`

## Step 2: Prove the built wheel in CI
**Goal**: A wheel that would not work fails the pull request that breaks it.
**Implementation Logic**:
Today's `helper` job runs the tests against the source tree, so a module left out of the wheel would pass. Add steps to that job in `ci.yml`: build, install the wheel into a clean environment outside the checkout, copy `examples/echo_plugin/echo_plugin.py` beside it, send one `describe` frame and check the answer. Put the exchange in a small script the release workflow also runs, and see it fail with a module excluded from the wheel. Read how the tests start the helper (`tests/conftest.py`) before writing the frame.
**Deliverables**: `python/candler-evaluator/scripts/check_wheel.py`; the `helper` job of `.github/workflows/ci.yml`
**Consistency Checks**: `python3 python/candler-evaluator/scripts/check_wheel.py <scratch>/*.whl` (expected: PASS)
**Commit**: `ci(evaluator-helper): test the wheel instead of the source tree`

## Step 3: Release from a tag
**Goal**: Cutting `candler-evaluator@X.Y.Z` publishes that version, with no stored token.
**Implementation Logic**:
A new workflow on `push: tags: candler-evaluator@*`. Job `build`: check that the tag's version is the manifest's, build, run `check_wheel.py`, upload the files as an artifact. Job `publish`: needs `build`, environment `pypi`, `id-token: write` only, downloads the artifact and hands it to `pypa/gh-action-pypi-publish`, pinned by commit. The workflow's file name is part of the trust PyPI records, so a comment says it must not be renamed. Hatch builds and publishes in one job and tests a source install; both are deliberately different here. In CONTRIBUTING, the helper's line says how a release is made and keeps that the maintainer decides it.
**Deliverables**: `.github/workflows/publish-evaluator.yml` (jobs `build`, `publish`); `CONTRIBUTING.md` (§Versioning table and §Evaluator helper line); `__reports__/m7a-publishable-crates/leaves/evaluator_package_v0.md`
**Consistency Checks**: `uvx --from actionlint-py actionlint -shellcheck= .github/workflows/publish-evaluator.yml .github/workflows/ci.yml` (expected: PASS)
**Commit**: `ci(evaluator-helper): publish to PyPI from a release tag`
