# Reference schemas: architecture (v0)

Date: 2026-12-03

---
type: architecture
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
decision-required: two rulings (A1 hyphenated path segments, A2 pin path at the root), one wording fix (gate 1, last clause)
---

## Purpose

Place the reference form in `candler-schemas` before code. Base: `58e1937d`. Read: `execution.rs` (`TABLE_VALUED_PATHS`, `free_keys`, `table_root`, `leaves_of`, `fold_tables`, `Level::fills`, `fill_leaves`, `flatten_into`, `footprint`, `check_overlaps`, `ExperimentFile::build`, `TreatmentRef`), `execution/paths.rs`, `primitives.rs` (`FieldPath`, `RelPath`, `Digest`), and, outside the leaf's scope but owning the full catalogue, `candler-core/src/resolve/paths.rs`.

## Findings that change the leaf

1. **A skill name is not a `FieldPath` segment.** A segment is `[a-z][a-z0-9_]*` (`is_field_path`, `FIELD_PATH_PATTERN`; `FieldPath::join` refuses anything else). `skills.htn-creator` therefore cannot be a factor path, a `fixed` key, a footprint entry, or the `<config path>` of a `ref:` entry. Gate 1 (footprint exactly `{skills.htn-creator}`) cannot hold with the type as it is. This is why `instructions.global` and `hooks` are free-key tables today: their keys (`claude-code`) are not segments, so the whole table is the leaf. Options:
   - **A (recommended):** widen a segment to `[a-z][a-z0-9_-]*`. One regex in `primitives.rs`, one doc line, the error text of `join`. Every schema that carries `FieldPath` loosens its pattern (accepts a superset, so no old document breaks), which is not "additive only" as the gate words it, and it changes the evaluator-protocol schemas, so the Python models regenerate. It also lets `owns` say `skills.htn-creator` and `instructions.global.claude-code`, as the design writes them.
   - B: make `skills` a free-key table like `hooks`. The footprint is `skills` whole, two skill factors overlap, and `owns` cannot name a skill. Contradicts the design (Terms, Footprint).
   - C: require snake_case skill names. Contradicts the design's own example.
   I will build A unless redirected.
2. **The full path catalogue is in the core** (`CONFIGURATION_PATHS`, `is_known_path`), not in the schemas, so the schemas cannot know that `model.id` takes no reference. See "Refusal".
3. **`leaves_of` already stops at an object** outside a table-valued root (its last arm). The flattening of a reference happens in the two writers of the plan, `flatten_into` (TOML `[fixed]`) and `fill_leaves` (a table level), both guarded by `free_keys`. The one-leaf rule enters there, not in `leaves_of`.

## Shape

```
  experiment TOML ──flatten_into──┐                      ┌── fold_tables (Table rows only)
  table level ────fill_leaves─────┼─ kept_whole(path)? ──┤
  Level::Value ───────────────────┘   (one predicate)    └── leaves_of ── footprint ── check_overlaps
                                           ▲
              TABLE_VALUED_PATHS  ── rows: Table{free} | Reference   (one catalogue, one extra column)
                                           ▲
              takes_reference(path) ── skills.<name>, instructions.workspace, instructions.global.<harness>
                                           │
              Reference {source, path?, tag?, commit?}  ──pin (depth 3)──▶  ReferencePin {path, digest, commit?, tag?}
              RefEntry  "ref:<config path>/<subpath>"  = {config_path: FieldPath, subpath: RelPath}
```

## Decisions

| Point | Decision |
|:--|:--|
| Where `Reference` sits | new `crates/candler-schemas/src/execution/reference.rs` (the module `paths` already lives beside `execution.rs`), re-exported from `execution`. Holds `Reference`, `ReferencePin`, `RefEntry`. `source: String` (a local directory; URL refusal is the resolver's), `path: Option<RelPath>`, `tag: Option<String>`, `commit: Option<GitCommit>`; `deny_unknown_fields`, `object_only!` like `TreatmentRef`. Doc comments say the depth 3 resolver is the caller. |
| How the catalogue marks a path | `TABLE_VALUED_PATHS` stays the one catalogue. Its `bool` becomes a small enum per row: `Table { free }` (today's three rows) and `Reference` (new rows `skills`, `instructions.workspace`; a row says whether it is the path itself or its children). `instructions.global` stays a free table whose children take a reference. `fold_tables` and `absorb` fold only `Table` rows; `free_keys` becomes `kept_whole`, true for a free table or a path at or below a reference path. Nothing outside `execution.rs` reads `TABLE_VALUED_PATHS` (checked), so the type change is local. One new `pub fn takes_reference(&FieldPath) -> bool`, which the depth 3 resolver and the driver layout call instead of a third list; it replaces nothing and has no caller in this leaf outside the tests, so I mark it exempt like `Reference`. |
| One-leaf rule | `kept_whole` in `flatten_into` and `fill_leaves`; `leaves_of` needs no new arm for a reference outside a table root (it already pushes the path), and under `instructions.global` the whole table is already one leaf. Both cases get a guard. |
| `ref:` type and parser | `RefEntry` with `FromStr` and `Display`; prefix constant `REFERENCE_SOURCE_PREFIX = "ref:"` in `paths.rs` beside `TREATMENT_SOURCE_PREFIX`, which stays. Split at the first `/` (a config path holds none); the left side is a `FieldPath` that must satisfy `takes_reference`; the right is a `RelPath`. Dotted config paths and dotted subpath segments parse (`RelPath` forbids only a `.` or `..` segment). No new helper for splitting: `FieldPath::from_str` and `RelPath::from_str` do the work. A bad entry is a `FormatError` and so `experiment.document_invalid`. |
| `ReferencePin` | `{path, digest: Digest, commit?, tag?}`, `deny_unknown_fields`, skipped `None`s, no `source`. Its serde form is the canonical form the cell hashes (RFC 8785 over it); a test shows two pins from two sources are equal. **A2:** `Reference.path` defaults to the root, but `RelPath` is non-empty. I will make the pin's `path` an `Option<RelPath>`, omitted at the root, unless you prefer a sentinel. |
| Reference or plain value | By the catalogue and the JSON kind, never by keys. At `instructions.global.<harness>` and `instructions.workspace` a string is inline text (valid, as today) and an object is a reference; at `skills.<name>` only an object is valid. A path that takes a reference reads an object as a `Reference` (`deny_unknown_fields`), so `{source, bogus}` is a shape fault at the document pointer. `hooks` is not a reference row, so `hooks.source = {...}` stays a free-key table. Check runs in `ExperimentFile::build` over `fixed` and each filled level, before the footprints. |
| Refusal | A reference at a path that takes none cannot be refused by the schemas: the path is not in their catalogue, and recognising `{source, path}` by keys is rejected. Such a table flattens to leaves such as `model.id.source`, which the core already refuses as `experiment.unknown_path`, naming that path. For hooks, MCP and plug-ins the design refuses at `resolve` as `config.reference_not_laid_out` (depth 3, driver layout). No new code in this leaf, so `codes.toml` is not touched. **Wording fix for gate 1:** its last clause is shown in the schemas as "the table flattens to leaves, none of them a reference path"; the refusal itself is a core guard of depth 3. The malformed-reference shape fault reuses `experiment.document_invalid`. |
| Contract pages | The schemas gain `Reference`, `ReferencePin` (a defs addition, in `experiment.schema.json` and the run-manifest schema's neighbours as the generator places them). `experiment-file.md` is regenerated in the separate docs commit. No new page section expected; `contract_pages.rs` unchanged. |
| Python models | Under A, yes: the evaluator-protocol schemas carry the `FieldPath` pattern, so they regenerate (`uv run --frozen python scripts/gen_models.py`), committed separately. Under B or C, no. |

## Reuses and rejects

Reuses `TABLE_VALUED_PATHS`, `free_keys`, `fold_tables`, `leaves_of`, `footprint`, `check_overlaps`, `FieldPath`, `RelPath`, `Digest`, `GitCommit`, `object_only!` and the `present` deserialiser. Rejected: recognising a reference by its keys (`source` is a legal hook event or file name); a second path list beside `TABLE_VALUED_PATHS`; a new prefix splitter; a new refusal code for a shape fault the document code already covers; a second `leaves_of`.

## Risks

- A is a type change on a widely used primitive. Mitigation: loosening only, the schema drift test shows the diff, and each consumer in the workspace compiles (`cargo check --workspace`).
- `instructions.global` keeps whole-table ownership: two factors, one per harness, overlap, and a factor at `instructions.global.claude-code` owns `instructions.global`. This is today's behaviour; refining it changes the cell shape and belongs to a later leaf. Flagged, not built.
- The core's `agent_config` reader of `instructions.global` expects strings; an object there is refused by it until depth 3. Expected in the expand phase.

## Go

Pending the coordinator.

Go (coordinator, 2026-12-03): option A for hyphenated segments, with `package_name_ok` kept free of `-` in a commit of its own; wording of gate 1 confirmed; `leaves_of` also guarded on held cell values and pins; `Option<RelPath>` at the root in `Reference` and `ReferencePin`; `Instructions` untouched; whole-table ownership of `instructions.global` left to `manifest_v2`.
