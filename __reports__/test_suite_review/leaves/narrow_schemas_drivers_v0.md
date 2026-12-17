# narrow_schemas_drivers: report v0

Branch `test/interlude-narrow-rest`, cut from `claude/test-suite-interlude-clean` after depth 1. Sonnet. Done: the
test tooling compiled into candler-schemas is now compiled only for its tests. Nothing in the harness, the two
driver crates or candler was test tooling; the opencode guard now reads through public paths.

## The scope rule applied

Only items that exist for a test run leave the public API (R04 §Narrowing). A `pub` item that only tests call today
is not one by that fact alone: candler-schemas is the wire contract plugins pin (it has its own release line,
CONTRIBUTING §Versioning), so its constructors, builders, readers and validators are API whether or not this
repository calls them. The inventory's rows for these crates stay public and listed, for campaign 2 to classify.

## Items done

| Crate | Item | Action | Route |
|---|---|---|---|
| schemas | schema drift check (`BLESS_ENV`, `SchemaFileError`, `SchemaFileAction`, `check_or_bless`, `unexpected_files`, `first_difference`) | moved to `#[cfg(test)] generate/drift.rs`, no longer public | A |
| schemas | `guard_pattern_vectors` | moved to `generate/pattern_vectors.rs` (uses the public `GeneratedSchema::of`) | A |
| opencode | `guard_opencode_driver` read `Session::model`, `PermissionMode::from_text`, `EffortLevel::from_text`, `CommandSpec::uses_session_id` | reads the serialised session, the cell's `mode_at` and `effort_at`, and `Action::uses_session_id` | B |

The schemas commit carries a `BREAKING CHANGE:` footer, so the schemas release line bumps.

## Red runs (mutation, owning nextest filter, file restored)

| Mutation | Guards red |
|---|---|
| drift prefix (`generate/drift.rs`) | `committed_schemas_have_no_drift` |
| pattern field (`generate/pattern_vectors.rs`) | `field_path_and_marker_patterns_agree_with_their_parsers_on_hand_written_vectors` |
| `ImportRecord.rules` not serialised | `committed_schemas_have_no_drift` |
| effort text mapping | 2 in `guard_opencode_driver` |
| session model dropped | `opencode_export_reader_covers_trace_errors_cache_cost_and_child_sessions` |

## B7 for these crates

No test tooling is public: the drift check was the only item of these crates that exists for a test run. The
inventory's other rows for these crates stay public, listed.

## Filters and gates run

- nextest `-p candler-schemas -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode`: passed.
- `check --workspace --all-targets` and the Linux-target check: clean.
- `clippy --workspace --all-targets -- -D warnings`: clean.
- `doc -p candler-schemas -p candler-harness -p candler-harness-claude-code -p candler-harness-opencode --no-deps`: clean.

## Cost

The leaf first narrowed by usage and paid about 100 tool calls for it before the scope rule above put the wire API
back; what lands is the two moves and the opencode guard rewrite.
