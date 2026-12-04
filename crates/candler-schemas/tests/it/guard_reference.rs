#![cfg(test)]
//! The reference form: a table at a path that takes one is one value and one leaf, told from a
//! free-key table by the path catalogue and never by its keys, and a malformed one is refused at
//! its pointer.

use candler_schemas::execution::{ExecutionError, ExperimentFile};
use serde_json::{Value, json};

use super::guard_experiment_file::{value_at, with_tables};

const SKILL: &str =
    "{ source = \"../..\", path = \".claude/skills/htn-creator\", tag = \"v0.4.2\" }";

/// The value the first cell holds at `path`.
fn held(file: &ExperimentFile, path: &str) -> Option<Value> {
    value_at(&file.cells().first()?.values, path).cloned()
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

/// Guards: a reference is held whole at exactly the depth the catalogue names: a quoted key that
/// reaches `skills.a.b` is not a reference path and flattens like any table.
/// Oracle: the leaves are the table's keys, written by hand.
/// Bite: hold anything below `skills` whole: the cell holds `skills.a.b`.
#[test]
fn a_table_two_segments_below_skills_is_not_held_whole() {
    let file = fixed_file("skills.\"a.b\" = { source = \".\" }\n").expect("it parses");
    assert_eq!(held(&file, "skills.a.b"), None);
    assert_eq!(held(&file, "skills.a.b.source"), Some(json!(".")));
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

/// Guards: gate 3, `ref:<config path>/<subpath>` splits at the first `/`, a dotted config path and
/// dots in the subpath both parse, the entry prints as it was written, and an entry whose path
/// takes no reference, has no subpath or climbs out is refused.
/// Oracle: the splits are written by hand.
/// Bite: split at the last `/` or at the first `.`: the subpath or the config path is wrong.
#[test]
fn a_ref_entry_names_a_config_path_and_a_subpath() {
    use candler_schemas::execution::RefEntry;
    use std::str::FromStr as _;

    for (text, config, sub) in [
        (
            "ref:skills.htn-creator/scripts/requirements.txt",
            "skills.htn-creator",
            "scripts/requirements.txt",
        ),
        (
            "ref:instructions.workspace/a.b.md",
            "instructions.workspace",
            "a.b.md",
        ),
        (
            "ref:instructions.global.claude-code/x",
            "instructions.global.claude-code",
            "x",
        ),
    ] {
        let entry = RefEntry::from_str(text).expect(text);
        assert_eq!(entry.config_path.as_str(), config, "{text}");
        assert_eq!(entry.subpath.as_str(), sub, "{text}");
        assert_eq!(entry.to_string(), text);
    }
    for bad in [
        "skills.htn-creator/x",
        "ref:skills.htn-creator",
        "ref:skills.htn-creator/",
        "ref:skills/x",
        "ref:model.id/x",
        "ref:hooks/x",
        "ref:skills.a/../x",
        "ref:skills.a/./x",
        "ref:skills.a.b/x",
        "ref:Skills.a/x",
        concat!("treat", "ment:scripts/x"),
    ] {
        assert!(RefEntry::from_str(bad).is_err(), "{bad}");
    }
}

/// Guards: gate 3, the paths that take a reference are those the catalogue names and no others.
/// Oracle: the list is written by hand from the design.
/// Bite: take a reference at `hooks.<event>` or at the table root `skills`.
#[test]
fn only_the_catalogued_paths_take_a_reference() {
    use candler_schemas::execution::takes_reference;
    use candler_schemas::primitives::FieldPath;
    use std::str::FromStr as _;

    for (path, takes) in [
        ("skills.htn-creator", true),
        ("instructions.workspace", true),
        ("instructions.global.claude-code", true),
        ("skills", false),
        ("skills.a.b", false),
        ("instructions", false),
        ("instructions.global", false),
        ("instructions.workspace.x", false),
        ("hooks.claude-code", false),
        ("model.id", false),
        ("skillset.a", false),
    ] {
        let path_of = FieldPath::from_str(path).expect(path);
        assert_eq!(takes_reference(&path_of), takes, "{path}");
    }
}

/// Guards: gate 4, a pin is `{path?, digest, commit?, tag?}` and its canonical form has no
/// `source`: a pin that carries one is refused, so two checkouts of one commit write one text.
/// Oracle: the canonical text is written by hand, keys in RFC 8785 order.
/// Bite: give the pin a `source` field: the pin with a source reads, and the text differs.
#[test]
fn a_pin_has_no_source_in_its_canonical_form() {
    use candler_schemas::canonical::to_jcs;
    use candler_schemas::execution::ReferencePin;

    let digest = format!("sha256:{}", "b".repeat(64));
    let commit = "c".repeat(40);
    let pin: ReferencePin = serde_json::from_value(
        json!({"tag": "v1", "path": "a/b", "digest": digest, "commit": commit}),
    )
    .expect("a pin");
    let text = to_jcs(&serde_json::to_value(&pin).expect("a value")).expect("a text");
    assert_eq!(
        text,
        format!(r#"{{"commit":"{commit}","digest":"{digest}","path":"a/b","tag":"v1"}}"#)
    );

    let root: ReferencePin = serde_json::from_value(json!({"digest": digest})).expect("a root pin");
    assert_eq!(
        serde_json::to_value(&root).expect("a value"),
        json!({"digest": digest})
    );
    for bad in [
        json!({"digest": digest, "source": "."}),
        json!({"path": "a"}),
        json!({"digest": digest, "path": ""}),
        json!({"digest": digest, "path": null}),
    ] {
        assert!(
            serde_json::from_value::<ReferencePin>(bad.clone()).is_err(),
            "{bad}"
        );
    }
}
