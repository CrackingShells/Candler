# Leaf report: evaluator_package (v0)

## Seen red
| Check | Bite | Message |
|---|---|---|
| `check_wheel.py` | wheel without `_models/outcome_record.py` | `ModuleNotFoundError: No module named 'candler_evaluator._models.outcome_record'` (importing the modules) |
| `check_wheel.py` | wheel without `isolate.py` | `ModuleNotFoundError: No module named 'candler_evaluator.isolate'` (importing the modules) |
| `check_wheel.py` | wheel without `__main__.py` | `No module named candler_evaluator.__main__; 'candler_evaluator' is a package and cannot be directly executed` (serving the echo plug-in) |
| Version check of `publish-evaluator.yml`, its `run` text executed locally | `TAG=candler-evaluator@0.2.1` | `::error::the tag is candler-evaluator@0.2.1, and pyproject.toml is at version 0.2.0` (exit 1; `@v0.2.0` likewise; `@0.2.0` exit 0) |
| `tests/test_guard_readme.py` | `KINDS` renamed `KIND` in the README's block | `PluginError: my_plugin defines no KINDS`; `assert [] == [('my-plugin', ['ok'])]` |
| `check_wheel.py` | wheel without `__init__.py`, or without `_models/__init__.py` | `candler_evaluator is in the wheel without its __init__.py`, and the same for `candler_evaluator._models` |

Green: the wheel passes under Python 3.10, 3.12 and 3.14 on macOS; `twine check --strict` passes
both archives; the README's example plug-in answers `describe` from the built wheel. Neither
workflow has run on GitHub.

## Surprises
- A `describe` request alone does not notice a missing `outcome_record.py`: the wheel without it
  still answered. The script therefore also imports every module of the source tree, which the
  leaf did not ask for.
- `venv.create` copies the interpreter unless told otherwise, and a copied uv-managed CPython 3.10
  aborts in `ensurepip`. The script uses symlinks.
- The source archive holds `.gitignore`, the repository's, which hatchling adds although
  `only-include` does not list it.

## Sources
- PyPI, through Context7 `/pypi/warehouse`: `docs/user/trusted-publishers/` `using-a-publisher.md`
  (`id-token: write` on the job), `security-model.md` (publish job takes its files from a separate
  build job; per-job permissions; a dedicated environment with reviewers; tag protection) and
  `creating-a-project-through-oidc.md` (a pending publisher creates the project on first upload
  and does not reserve the name before).
- `pypa/gh-action-pypi-publish` is not in Context7. Its README at `7245906f` was read through
  the GitHub API: no username or password under trusted publishing, attestations on by default,
  no trusted publishing from a reusable workflow. The pinned commit is the one tag `v1.14.3`
  names.
- `actions/download-artifact` v8.0.0 release notes: a digest mismatch now fails the run.
