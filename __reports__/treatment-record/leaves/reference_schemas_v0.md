# Reference schemas: leaf report (v0)

Date: 2026-12-03

---
type: findings
topic: treatment-record
date: 2026-12-03
version: v0
prior-version: none
---

## Commits (branch `feat/reference-schemas`, in order)

| Subject | Touches |
|:--|:--|
| `reports(schemas): place the reference form in the experiment file` | the architecture report |
| `refactor(isolation): keep import package names free of hyphens` | `candler-core` `package_name_ok` |
| `feat(schemas): allow a hyphen in a field path segment` | `primitives.rs`, vectors, 8 schema files |
| `build(schemas): regenerate the evaluator models for the reference form` | 4 Python model files |
| `feat(schemas): accept a reference at the paths that take one` | catalogue, `Reference`, guards, `reference.schema.json` |
| `feat(schemas): name a reference from a build entry and pin it` | `RefEntry`, `ReferencePin`, guards, `reference-pin.schema.json` |
| `reports(schemas): close the reference schemas` | this report |

No `docs(api)` commit: `contract_pages::` regenerates to the same bytes with and without the bless variable, and the Python models carry nothing else that changed. No refusal code was added; `codes.toml` is untouched.

## Gates

| Gate | Evidence |
|:--|:--|
| 1 parse, one leaf | `guard_reference::{a_fixed_reference_is_one_value_at_its_path, a_factor_of_references_owns_one_leaf, an_inline_text_stays_valid_where_a_reference_is_taken}`; the last clause as amended: `a_reference_shaped_table_where_none_is_taken_flattens` |
| 1 malformed | `a_malformed_reference_is_refused_at_its_pointer`: `experiment.document_invalid` at `/fixed/<path>`, `/fixed/instructions.global/<key>`, `/factors/<i>/levels/<j>` |
| 2 catalogue, not keys | `a_free_key_table_with_reference_keys_stays_a_table` (`hooks.claude-code = {source, path = 3}` stays whole; `prompt.values = {source, path}` too) |
| `leaves_of` | unit guard `execution::guards::a_reference_and_its_pin_are_one_leaf` (reference and pin-shaped object at `skills.htn-creator`, a reference at `instructions.workspace` and `instructions.global.claude-code`) |
| 3 `ref:` | `a_ref_entry_names_a_config_path_and_a_subpath`, `only_the_catalogued_paths_take_a_reference` |
| 4 pin | `a_pin_has_no_source_in_its_canonical_form` |
| 5 schemas | bless then plain `drift` pass; diff of existing files is the pattern and description of `FieldPath` only; two new files |
| 6 | `cargo nextest run -p candler-schemas` 185 passed; clippy `-D warnings` clean; `cargo check --workspace` clean |

Red before green (on the commit before the feature): `a_fixed_reference_is_one_value_at_its_path` (held `None` at `skills.htn-creator`, the cell held `.source` and siblings), `a_factor_of_references_owns_one_leaf` (the factor below was accepted, no `PathOverlap`), `a_malformed_reference_is_refused_at_its_pointer` (the document was accepted). The other three rows of the first batch and the unit guard are regression guards that pass on the base by construction (`leaves_of` already stops at an object outside a table root); their Bite lines say which mutation turns them red. The step 3 guards did not compile before the types existed.

## Reused, added, deleted

Reused: the one catalogue, `free_keys`, `fold_tables`, `leaves_of`, `footprint`, `check_overlaps`, `FieldPath`, `RelPath`, `Digest`, `GitCommit`, `object_only!`, `present`, `ExecutionError::Document`, the existing `with_tables` test helper (now `pub(super)`).

Changed: `TABLE_VALUED_PATHS: [(&str, bool); 3]` became `HELD_WHOLE_PATHS: [HeldPath; 5]` (rows `{root, held: Table | FreeTable | Leaf, reference: Nowhere | AtRoot | BelowRoot}`). The name changed because two of its rows are not tables. It had no reader outside `execution.rs`. `__design__/architecture.md` §Terms and line 284 still say `TABLE_VALUED_PATHS`.

Added helpers: `below_root` (one prefix test used by the three predicates; it replaces the `strip_prefix` that `free_keys` wrote inline), `kept_whole` (the single predicate), `takes_reference` (pub; resolver and driver call it), `check_references` (one reader of the shape). `free_keys` and `table_root` stay, narrowed.

Exempt pub items (read by depth 3): `Reference`, `ReferencePin` (and `ReferencePin::new`, which its `non_exhaustive` needs), `RefEntry`, `takes_reference`, `HELD_WHOLE_PATHS` with `Held`, `TakesReference`, `HeldPath`, and `paths::{SKILLS, REFERENCE_SOURCE_PREFIX}`. `HELD_WHOLE_PATHS` was already pub as `TABLE_VALUED_PATHS`.

## Caller audit of the widened `FieldPath` segment

| Caller | Effect |
|:--|:--|
| `candler-core` `isolation/image.rs::package_name_ok` | the only name validator on `is_field_path`; kept refusing `-` (its own commit, guard `guard_import_mini::a_package_name_is_a_field_path_segment` already has `a-b`) |
| `FieldPath::segment_of`, `lower_snake` | fold every other character to `_`: unchanged; deviation paths do not move |
| `ReasonCode` | its own pattern: unchanged |
| `FieldPath::join` in `fill_leaves`/`leaves_of` | a table key such as `a-b` below a non-free table was refused as a key, now accepted as a path segment |
| `candler-harness` `mcp.rs::field_at_fault` | an MCP server key with `-` now extends the error path to that key |
| `FieldPath::from_str` in CLI `--set` and `parse_field`, the resolver's `path_of` | accept `-` in a segment; the resolver then refuses an unknown path as before |
| core `resolve/paths.rs` catalogue (`CONFIGURATION_PATHS`) | has no row for `skills`; depth 3 must add it from `takes_reference` rather than a third list |

Schemas that changed by the pattern and description only: `evaluator-describe-result`, `evaluator-evaluate-params`, `evaluator-message`, `evaluator-request-side`, `experiment`, `plugin-manifest`, `run-manifest`, `suite`.

## Readers that refuse a reference-shaped `{source = "."}` at a path with no reference

All three are `DriverError::InvalidValue`, code `experiment.cell_value_invalid`:
- `hooks.<harness>`: `candler_harness::agent_config::hooks` reads the entry as `ClaudeCodeHooks` or `OpenCodeHooks`, both `deny_unknown_fields`; `source` is an unknown field, named at `hooks`.
- an MCP server entry: `candler_harness::mcp::read` reads it as `McpServer` (`deny_unknown_fields`); the error path is `mcp.servers.<key>.source`.
- a plug-in entry: an agent plug-in is a value of `hooks.opencode.plugins.<file>`, typed `String`, so a table fails in the same reader. (The evaluator plug-in manifest fragment is a different thing: `plugin.unknown_field`.)

Below a path that is not table-valued, such as `model.id`, the table flattens and the core's `experiment.unknown_path` names the leaf.

## Deviations and notes

- `HELD_WHOLE_PATHS` rename (above).
- A non-table value at `skills.<name>` is not refused here: a value is a reference only when it is a table, and the driver or resolver judges the rest. Say if you want the type refused at parse.
- The `Instructions` type is untouched; `instructions.global.claude-code = { source = ".", path = "x" }` parses and builds a plan (gate 1), and the harness reader that reads text refuses an object at depth 3.
- One footnote: the second schemas commit also runs `cargo fmt` over the previous one.

## Review fixes

- `HELD_WHOLE_PATHS`, `Held`, `TakesReference` and `HeldPath` are `pub(crate)`; `takes_reference` is the one public question. `TABLE_VALUED_PATHS` leaving the public API goes in `manifest_v2`'s BREAKING footer.
- The `agent_config.rs` module doc no longer links a private item (`cargo doc -p candler-schemas --no-deps` is clean) and names the free-key rows of `HELD_WHOLE_PATHS` in code.
- `kept_whole` and `takes_reference` share `takes_reference_at`: a reference is held whole at exactly the depth the catalogue names (guard `a_table_two_segments_below_skills_is_not_held_whole`).
- `Reference`, `ReferencePin` and `RefEntry` say the depth 3 resolver uses them; `ReferencePin::new` stays because the struct is `non_exhaustive`, and its doc says so.
- The guard helper `held` reuses `value_at`.
