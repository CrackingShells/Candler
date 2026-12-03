#![cfg(test)]
//! The reference form: a table at a path that takes one is one value and one leaf, told from a
//! free-key table by the path catalogue and never by its keys, and a malformed one is refused at
//! its pointer.

use candler_schemas::execution::{ExecutionError, ExperimentFile};
use serde_json::{Value, json};

use super::guard_experiment_file::with_tables;

const SKILL: &str = "{ source = \"../..\", path = \".claude/skills/htn-creator\", tag = \"v0.4.2\" }";

/// The value the first cell holds at `path`.
fn held(file: &ExperimentFile, path: &str) -> Option<Value> {
    file.cells().first()?.iter().find_map(|value| {
        (value.path().as_str() == path)
            .then(|| value.value().map(|json| json.as_value().clone()))
            .flatten()
    })
}

fn fixed_file(fixed: &str) -> Result<ExperimentFile, ExecutionError> {
    ExperimentFile::from_toml_str(&with_tables(fixed, ""))
}

/// Guards: gate 1, a reference written in `[fixed]` at each path that takes one reaches the cell
/// as one object at that path, never as one value per key.
/// Oracle: the tables are written by hand; the expected values are the same tables as JSON.
/// Bite: leave `skills` and `instructions.workspace` out of the catalogue: the cell holds
/// `skills.htn-creator.source` and its siblings instead.
#[test]
fn a_fixed_reference_is_one_value_at_its_path() {
    let fixed = format!(
        "skills.htn-creator = {SKILL}\ninstructions.workspace = {{ source = \".\", path = \"w.md\" }}\ninstructions.global.claude-code = {{ source = \".\", path = \"variants/AGENTS-b.md\" }}\n"
    );
    let file = fixed_file(&fixed).expect("references parse");
    assert_eq!(
        held(&file, "skills.htn-creator"),
        Some(json!({"source": "../..", "path": ".claude/skills/htn-creator", "tag": "v0.4.2"}))
    );
    assert_eq!(
        held(&file, "instructions.workspace"),
        Some(json!({"source": ".", "path": "w.md"}))
    );
    assert_eq!(
        held(&file, "instructions.global"),
        Some(json!({"claude-code": {"source": ".", "path": "variants/AGENTS-b.md"}}))
    );
}

/// Guards: an inline text at `instructions.global.<harness>` and at `instructions.workspace`
/// stays valid and is held as the text.
/// Oracle: the texts are written by hand.
/// Bite: read every value at those paths as a reference: the document is refused.
#[test]
fn an_inline_text_stays_valid_where_a_reference_is_taken() {
    let file = fixed_file(
        "instructions.workspace = \"Be brief.\"\ninstructions.global.claude-code = \"Global\"\n",
    )
    .expect("texts parse");
    assert_eq!(
        held(&file, "instructions.workspace"),
        Some(json!("Be brief."))
    );
    assert_eq!(
        held(&file, "instructions.global"),
        Some(json!({"claude-code": "Global"}))
    );
}

/// Guards: gate 1, a factor whose levels are references owns one leaf, the factor's path: a
/// second factor below it overlaps, and a second reference factor beside it does not.
/// Oracle: the paths are written by hand; the cell count is 2 x 2.
/// Bite: read a reference level as its keys: the factor owns `.source` and `.tag`, so the factor
/// below it at `.extra` is accepted.
#[test]
fn a_factor_of_references_owns_one_leaf() {
    let level = |tag: &str| format!("{{ source = \".\", tag = \"{tag}\" }}");
    let factor = |path: &str, tags: [&str; 2]| {
        format!(
            "[[factors]]\npath = \"{path}\"\nlevels = [{}, {}]\n",
            level(tags[0]),
            level(tags[1])
        )
    };
    let beside = format!(
        "{}{}",
        factor("skills.htn-creator", ["v1", "v2"]),
        factor("skills.other-skill", ["v3", "v4"])
    );
    let file = ExperimentFile::from_toml_str(&with_tables("", &beside)).expect("two skills");
    assert_eq!(file.cells().len(), 4);
    assert_eq!(
        held(&file, "skills.other-skill"),
        Some(json!({"source": ".", "tag": "v3"}))
    );

    let below = format!(
        "{}[[factors]]\npath = \"skills.htn-creator.extra\"\nlevels = [1, 2]\n",
        factor("skills.htn-creator", ["v1", "v2"])
    );
    assert!(matches!(
        ExperimentFile::from_toml_str(&with_tables("", &below)),
        Err(ExecutionError::PathOverlap { .. })
    ));
}

/// Guards: gate 2, a reference is told from a free-key table by the catalogue alone: a table with
/// the keys `source` and `path` at `hooks` stays a free-key table, and so does one at
/// `prompt.values`; neither is read as a reference.
/// Oracle: the tables are written by hand; `path = 3` would refuse a reference.
/// Bite: recognise a reference by its keys: the `hooks` table is refused or flattened.
#[test]
fn a_free_key_table_with_reference_keys_stays_a_table() {
    let file = fixed_file(
        "hooks.claude-code = { source = \"x\", path = 3 }\nprompt.values = { source = \"a\", path = 4 }\n",
    )
    .expect("tables parse");
    assert_eq!(
        held(&file, "hooks"),
        Some(json!({"claude-code": {"source": "x", "path": 3}}))
    );
    assert_eq!(
        held(&file, "prompt.values"),
        Some(json!({"source": "a", "path": 4}))
    );
}

/// Guards: gate 1, a reference-shaped table at a path that takes none is not read as a reference:
/// it flattens to its leaves, which the core refuses as `experiment.unknown_path`.
/// Oracle: the leaves are the table's keys, written by hand.
/// Bite: keep any table with `source` whole: the cell holds `model.id`.
#[test]
fn a_reference_shaped_table_where_none_is_taken_flattens() {
    let file = fixed_file("model.id = { source = \".\", path = \"x\" }\n").expect("it parses");
    assert_eq!(held(&file, "model.id"), None);
    assert_eq!(held(&file, "model.id.source"), Some(json!(".")));
    assert_eq!(held(&file, "model.id.path"), Some(json!("x")));
}

/// Guards: a malformed reference, with an unknown key, a source that is not text or a path that
/// climbs out, is refused as a fault of the document at the pointer of the value, in `[fixed]`
/// and in a level.
/// Oracle: the pointers are written by hand from the key and the indices.
/// Bite: leave the shape unchecked: the document is accepted.
#[test]
fn a_malformed_reference_is_refused_at_its_pointer() {
    let pointer = |result: Result<ExperimentFile, ExecutionError>| match result {
        Err(ExecutionError::Document { path, .. }) => path,
        other => panic!("expected a document fault, got {other:?}"),
    };
    for bad in [
        "{ source = \".\", bogus = 1 }",
        "{ source = 3 }",
        "{ path = \"x\" }",
        "{ source = \".\", path = \"../x\" }",
        "{ source = \".\", commit = \"nope\" }",
    ] {
        assert_eq!(
            pointer(fixed_file(&format!("skills.htn-creator = {bad}\n"))),
            "/fixed/skills.htn-creator",
            "{bad}"
        );
    }
    let factors = format!(
        "[[factors]]\npath = \"skills.htn-creator\"\nlevels = [{SKILL}, {{ source = \".\", bogus = 1 }}]\n"
    );
    assert_eq!(
        pointer(ExperimentFile::from_toml_str(&with_tables("", &factors))),
        "/factors/0/levels/1"
    );
    assert_eq!(
        pointer(fixed_file(
            "instructions.global.claude-code = { source = \".\", bogus = 1 }\n"
        )),
        "/fixed/instructions.global/claude-code"
    );
}
