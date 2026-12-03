# Integration: leaf report (v0)

---
type: findings
topic: treatment-record
date: 2026-12-04
version: v0
prior-version: none
---

Branch `chore/treatment-integration`, cut from `bd96b980`. The consumer branch is `feat/candler-reference-form` in htn-eval-clean's repository. Nothing is pushed.

## Commits

| Repo | Commit | Subject |
|:--|:--|:--|
| Candler | 26531714 | feat(schemas): hand back a document's schema tag error |
| Candler | a71380f6 | fix(run-store): refuse an old manifest with its schema tag code |
| Candler | b2a25c84 | test(analysis): drop the confirm rows and the old form's remains |
| Candler | 46d80b3d | reports(analysis): tick every row of the treatment inventory |
| Candler | c1486b54 | reports(analysis): delete the treatment inventory |
| Candler | 4b557f7b | test(importer): key the golden oracle by the reference form's cells |
| Candler | ec05a4a8 | test(importer): record the manifest bytes the import writes now |
| Candler | (this report) | reports(schemas): close the configuration-by-reference campaign |
| htn-eval | 664d81a0 | refactor(htn-eval): configure the skill by reference in the experiment |
| htn-eval | 134c89c3 | docs(htn-eval): mark the text that names the old treatment form stale |

## What was deleted

C1 and C2 (`guard_analyze.rs`), the inventory (every one of its 109 rows ticked in the parent commit, none left for an owner; the spec's "110" counted one row twice), and three remains of the retired setting `request.treatment` in tests: a resolution that pushed one nothing read (`guard_agent_config.rs`), an image test that passed its level as one (`guard_image.rs`, now a reference at `skills.htn`), and a row of the oracle's path list (`field_paths.toml`). `git grep -n 'confirm_\|red until treatment-record' -- crates python` and the retired-names sweep print nothing.

## G10: the old store's code

`Store::read_manifest` now reads the bytes, calls `RunManifest::check_schema_tag` (new, in candler-schemas, returns `SchemaTagError`, made public) and only then parses. Two spec premises did not hold:

- `FormatError` cannot hold the tag error, and the existing `StoreError::Format` arm cannot give the code: its row is a `value(...)` row, which answers `store.value_invalid` for any document-side format error. It also holds no path, and the gate wants the manifest named.
- So one arm was added, `StoreError::SchemaTag { path, tag }`: it names the file, and `store_answer` answers with the tag error's own code, side and `/schema` pointer. The contract pages and error-variant counts did not change (`SchemaTagError` was already catalogued and delegating rows are not coded).

G10 asserts `format.schema_tag_mismatch` as well as the manifest's path and the way out; a unit guard in schemas asserts the typed check. The hook allows no scope `store`; the scope is `run-store`.

## Golden numbers against `df2fbd27`

| Quantity | `df2fbd27` | Tip |
|:--|:--|:--|
| `guard_golden_design` | 4 pass | 4 pass |
| A4 rates by cell (12 cells, gate and quality sums) | `rates_by_cell.toml` | equal, the 12 pairs are identical as a multiset; only the cell hex keys moved |
| A4 status counts | total 10320; imported pass 7999, zero_weight 209, fail 415, blocked 466, not_measured 0; live pass 7790, not_applicable 209 | equal (`counts.toml` is byte-identical) |
| A8 declared factors | `plan.model`, `request.treatment`; 6 comparisons in 3 blocks, 3 comparisons in 4 blocks | `plan.model`, `skills.htn-creator`; 6 in 3, 3 in 4, every class comparable |

The ignored golden guard was never run by an earlier leaf, and failed on the first run for two reasons that are labels and keys, not numbers: its oracle keyed the 12 cells by digests of the old typed root, and its import used the mini corpus rules, which name no skill since `manifest_v2`. The generator `gen_oracle.py` writes the skill as `{tag}` at `skills.<name>` (as `cell_digest.toml` already spells it), the guard adds the `[[reference]]` rule to a copy of the mini rules, and the A8 label moved. Three runs of about 110 s each, once, plus one rerun of A8.

## Gates

| Gate | Result |
|:--|:--|
| `cargo nextest run --workspace` (once) | 831 of 832 passed; the one failure, `guard_run_context::the_live_context_digest_is_the_independent_vector`, recorded a stored manifest's hash that the writers leaf changed. Regenerated with `gen_live_context.py` (`--check` passes) and rerun alone: 12 of 12 |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |
| `contract_pages::*` without blessing | 7 of 7 pass; no page re-blessed |
| `guard_analyze::*` | 21 of 21 pass |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` (campaign gate) | **fails**, three broken intra-doc links, doc-only; not fixed here (see Left) |

## Consumer

`phase6-run2/experiment.toml`, `candler-plugin.toml`, `htn-results-rules.toml`, `test_guard_agent_environment.py` and the two comments are in the reference form (see the commit). The skill is a factor at `skills.htn-creator` with `path = ".claude/skills/htn-creator"`; `ref:skills.htn-creator/scripts` replaces the build context, and `ref:skills.htn-creator/scripts/pyproject.toml` the plug-in requirement; the rules' `[treatment]` became `[[reference]]` with its `pointer` and `resolved`. Nine roadmap and report files carry a stale note under their title; evidence files are untouched.

- The consumer's tests do not locate a candler binary: nothing in its Python calls one. The run is therefore the suites of the projects that hold the migrated files: `candler-plugin` 18 passed, `infrastructure/tests/test_skill_requirements.py` passed. The root `uv run pytest` has no lock file in that repository and does not touch these files; not run.
- The binary built in this worktree (`target/debug/candler resolve`) resolves the migrated experiment: `skills.htn-creator` pins `htn-creator@0.2.7` to commit `6af06f8f`, `isolation.build.context` is `ref:skills.htn-creator/scripts`, and the layered image resolves. The three images that resolve built were removed.
- The `candler-evaluator` pin and the vendored outcome-record schema did not change.

## Not covered

- `candler resolve` prints the first tuple's values only.
- A `ref:` entry found only in a plug-in fragment explains nothing.
- A reference with no commit is compared by tag.
- A rule's `resolved` leaf is owned by the rule alone.
- Reference tables in plug-in fragments at `skills.*`, and scp-style `git@host:x` sources.

## Left

- Three broken doc links, doc comments only, for the owners: `crates/candler-harness/src/layout.rs` lines 2 and 57 (`HarnessDriver::layout`, `driver_layouts`) and `crates/candler-core/src/resolve/steps/reference_pin.rs` line 3 (`takes_reference`, `reference_resolver`).
- Rebasing onto `origin/main`, the PR and the spend per leaf: the coordinator's.
