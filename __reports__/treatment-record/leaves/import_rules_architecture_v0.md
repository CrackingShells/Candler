# Import rules: architecture (v0)

Date: 2026-12-03

---
type: architecture
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
---

## Shape

```mermaid
flowchart LR
  T[rules.toml] -->|serde RulesFile, ingest.rs| S["[[reference]] path, pointer<br/>[treatment] pointer, resolved"]
  S -->|ImportRulesBuilder.reference / treatment| R[ImportRules.references + treatment]
  R -->|check: is_pointer, takes_reference path| E[ImportError::Rules]
  R -->|cell_model, manifest.rs| P["Value::pointer -> name@tag"]
  P --> V["ResolvedValue.recorded(path, {tag})"]
  P --> TR[typed root treatment, until manifest_v2]
  V --> C[Comparable.values + SourceEntry imported]
```

## Contracts

- Parse: `RulesFile` (crates/candler `ingest.rs`) gains `reference: Vec<ReferenceSection{path, pointer}>`, `deny_unknown_fields` like its siblings. `ImportRules` gains `references: Vec<ReferenceRule{path: FieldPath, pointer}>` and the builder a `reference()` adder, as `snapshot()` and `marker()` do. Rows at different paths import side by side.
- Refusal: `check()` (the one place that already validates pointers) adds each reference pointer to its pointer list and refuses a path for which `candler_schemas::execution::takes_reference` is false. It uses the existing `ImportError::Rules` (`config.import_rule_invalid`) with the path in the detail. No new code, so no `codes.toml` or contract-page change.
- Value: in `cell_model`, the inline `pointer -> as_str -> split_once('@')` becomes one function used by both rules: it returns `(name, tag)` or the existing `layout` error. A reference row stores `{"tag": <tag>}` at its path as a `recorded` value, with source `imported(experiment file)`, like every other leaf of that file. The value holds the tag only: no `commit`, no `digest`, no `source`.
- Old rule (as amended by R6): `[treatment]` keeps filling the typed root `treatment` (`TreatmentRef`) and the `resolved` leaf and writes no reference value; it shares the name@tag reader. `manifest_v2` deletes it.
- Invariant: a reference value of an imported run has exactly one key, `tag`. A guard asserts the key set, so a later change that adds `commit` or `digest` fails.

## Finding: neither `Reference` nor `ReferencePin` fits

`Reference` requires `source: String` and `ReferencePin` requires `digest`; an import has neither. Building either would invent a source or a digest. So the stored value is a plain JSON object `{tag}` in `ResolvedValue`, which is generic JSON and needs no schema change. The consequence for later leaves: a reader that parses every value at a `takes_reference` path as `ReferencePin` (resolver comparison, `writers`, `manifest_v2`) must accept `{tag}` alone for an imported run. If you want that typed, it is a `candler-schemas` change (a pin whose digest is optional, or an `ImportedReference` type) outside this leaf. I take plain JSON unless you say otherwise.

## Reused / rejected

Reused: `is_pointer` and `Value::pointer` (the one pointer reader), `check()`, `takes_reference`, `FieldPath`, `ResolvedValue::recorded`, `SourceEntry`, the builder pattern. Added: `ReferenceRule`, one name@tag function (replaces inline code, two callers).

| Rejected | Why |
|:--|:--|
| Build a `Reference`/`ReferencePin` with a placeholder | claims a source or digest the import lacks |
| Translate `[treatment]` in the parser into a `ReferenceRule` | the path needs the name read from the source value at map time |
| New refusal code | `config.import_rule_invalid` already means this |
| Make `[treatment]` optional now | `RunManifest` still requires the typed root until `manifest_v2` |

## Open questions

1. Is the name before `@` checked against the last segment of the row's path (`skills.htn-creator` vs `htn-creator`)? I propose no check: the rule's path is the authority and the name is not stored. A mismatch silently relabels, so say if you want it refused.
2. Rules files need both `[treatment]` and `[[reference]]` until `manifest_v2` (the first stays required). The consumer adds a row beside the old one.
3. Spec defect: the spec's path `import/htn-results-rules.toml` is at `.claude/skills/htn-creator-workspace/candler-plugin/import/` in htn-eval-clean (read at `/Users/hacker/Documents/tmp/claude-worktrees/mcp-python-ingestion/htn-eval-clean`); its `[treatment] pointer = "/plan/skill_version"` is the one rule to translate.
4. Risk: a new value in `comparable.values` changes the cell digest of imported runs. I find no guard pinning a cell digest in `guard_import_mini`/`guard_ingest` (the literal digests are suite-entry digests); step 2 will show it. Stores imported before this leaf keep their old digests and re-import to a different run key (Gotcha: old stores are not migrated).

## Coordinator's go

Go, 2026-12-03, with rulings R1-R5 below.

- R1, the value form: a plain JSON `{"tag": ...}` and no change to `candler-schemas`. `leaves_of` keeps the value whole by its path (`kept_whole` -> `takes_reference_at`), so it is one leaf whatever its type. The key stays exactly `tag`, the key `ReferencePin` uses, so a reader that compares tags reads the same key on native and imported runs. The value builder's doc comment states the limit: tag only, no commit, digest or source. Typing it is carried to writers/readers/manifest_v2 as "a reader that deserialises a stored reference value must accept the imported tag-only form."
- R2, the name check: none; the path is the authority, said in one line of the rule's doc comment.
- R3 (withdrawn, 2026-12-03, after the step 2 finding): it required a `[[reference]]` row and the `[treatment]` translation landing on one path to read the same pointer. Under R6 `[treatment]` writes no reference value, so there is one writer per value and nothing to guard. `[treatment]` still stays required until `manifest_v2`.
- R4, changed cell digests on re-import are accepted (old stores are not migrated). Confirm in step 2 that no guard pins a cell digest; if one does, stop and tell the coordinator rather than edit the guard.
- R6, option A (after the finding that `the_mapped_identity_is_the_oracle_vectors` pins the cell digest through `cell_digest.toml`): `[treatment]` imports exactly as today and writes no reference value, leaving the comparable unchanged. It reads `name@tag` through the one shared reader also used by `[[reference]]`. Only `[[reference]]` rows write the `{tag}` value. Its doc comment names `manifest_v2` as the leaf that deletes it and rewrites the import oracle. Gate 3 is reworded on the campaign branch (d96f8739). R4's digest change therefore touches only runs imported with `[[reference]]` rows.
- R5, refusal: reuse `ImportError::Rules` / `config.import_rule_invalid` with the path in the detail; no new code.
