# Import rules: leaf report (v0)

Date: 2026-12-03

---
type: findings
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: import_rules_architecture_v0
---

## Commits (branch `feat/reference-import`)

| Subject | Touches |
|:--|:--|
| `reports(importer): import references by rule` | architecture report |
| `reports(importer): record the go for the import rules` | the go and R1-R5 |
| `reports(importer): withdraw R3 and record the old rule's ruling` | R3 withdrawn, R6 (option A) |
| `feat(importer): name a reference in the import rules` | `import/rules.rs`, `import/manifest.rs`, `commands/ingest.rs`, two guard files |
| `reports(importer): close the import rules` | this report |
| `fix(importer): refuse an empty reference tag` | verifier fixes: the `TreatmentRule` doc names `gen_vectors.py` and `cell_digest.toml`; a `[[reference]]` value `x@` is refused (`ImportError::Layout`, `import.layout_invalid`, naming path and pointer); the source assertion is an equality with the imported `experiment.json` |

## Gates (as reworded by the coordinator, d96f8739)

| Gate | Evidence |
|:--|:--|
| 1 `{tag}` at `skills.htn-creator`, no commit, digest or source | `guard_import_mini::mapping::a_reference_row_stores_the_tag_and_nothing_else` (`v0.2.3`, `0.2.6`); CLI `guard_ingest::i2_a_reference_row_is_stored_as_a_tag` asserts the key list is exactly `["tag"]` on all six stored manifests |
| 2 side by side; refusal names the path | `two_reference_rows_import_side_by_side`; `a_reference_row_at_a_path_that_takes_none_is_refused` (`model.id`, a repeated path, a bad pointer); CLI `i2_a_reference_row_at_no_reference_path_is_refused` (`config.import_rule_invalid`, path in the message) |
| 3 old rule unchanged, writes no reference value | `the_mapped_identity_is_the_oracle_vectors` and the whole `guard_import_mini` (25) and `guard_ingest` (20) pass with no edit; `[treatment]` reads through `name_and_tag`, shared with the rows |
| 4 no claimed commit or digest | the key-list assertions above; `a_reference_value_without_a_tag_is_refused` for a source with no `@` |
| 5 commands | `cargo nextest run -p candler-core -E 'test(/import::\|guard_import_mini/)'` 25 passed; `cargo nextest run -p candler -E 'test(/^guard_ingest::/)'` 20 passed; `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` clean; `cargo check --workspace` clean; `contract_pages::` 7 passed (no new code, no page change) |

Red before green: the core guards were written first and failed to compile (`no ReferenceRule in import::rules`, no method `reference`). The two CLI guards were not run red separately; before the change `[[reference]]` is an unknown field of `RulesFile` (`deny_unknown_fields`), so the first would refuse and the second would give the wrong refusal.

## Reused, added

Reused: `is_pointer` and `check()` (the rules' one pointer validation), `Value::pointer`, `candler_schemas::execution::takes_reference` (no second list), `FieldPath`, `ResolvedValue`, the builder pattern, `ImportError::Rules` (`config.import_rule_invalid`). The stored value is plain JSON `{"tag"}` (R1); `Reference` needs a `source` and `ReferencePin` a `digest`, so neither fits and `candler-schemas` is untouched.

Added: `ReferenceRule` (used by the CLI parser and `cell_model`); `name_and_tag`, which replaces the inline `name@tag` reader of `cell_model` and has two callers.

## The old rule and its owner

`[treatment]` imports exactly as before and writes no reference value, because `cell_digest.toml` pins the cell digest of the legacy rules (ruling R6, option A). `manifest_v2` deletes it and rewrites the import oracle (`gen_vectors.py`, `cell_digest.toml`) in the reference form. Its doc comment says so.

## Carried to others

- `writers`/readers/`manifest_v2`: a reader that deserialises a stored reference value must accept the imported tag-only form (R1).
- A rules file needs `[treatment]` and, to record a reference, a `[[reference]]` row beside it until `manifest_v2`; the consumer adds `[[reference]] path = "skills.htn-creator", pointer = "/plan/skill_version"`.
- Runs imported with a row get a different cell digest from the same corpus without one; old stores are not migrated.
- A row's `<name>` before `@` is read and dropped; the path is the authority (R2).
