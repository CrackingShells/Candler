//! Guards for the treatment record: what `ExperimentFile::treatment_of` gives each cell, and the
//! `treatment` of a run manifest.

use std::str::FromStr as _;

use candler_schemas::execution::{ExperimentFile, RunManifest, TreatmentEntry};
use candler_schemas::primitives::FieldPath;
use candler_schemas::refusal::Refusal as _;
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::{Value, json};

use super::guard_experiment_file::with_tables;

fn path(text: &str) -> FieldPath {
    FieldPath::from_str(text).expect("a field path")
}

fn file(fixed: &str, factors: &str) -> ExperimentFile {
    // BORROW: .as_str() lends the built document to the parser
    ExperimentFile::from_toml_str(with_tables(fixed, factors).as_str()).expect("a valid experiment")
}

/// One factor of a record: its path, the leaves it owns and the `(path, value)` of its level.
type Entry = (String, Vec<String>, Vec<(String, Value)>);

/// The record of the cell at `index`.
fn record(file: &ExperimentFile, index: usize) -> Vec<Entry> {
    let cells = file.cells();
    let cell = cells.get(index).expect("a cell");
    file.treatment_of(cell)
        .into_iter()
        .map(|entry| {
            (
                entry.factor.to_string(),
                entry.owns.iter().map(ToString::to_string).collect(),
                entry
                    .level
                    .iter()
                    .map(|value| {
                        (
                            value.path().to_string(),
                            value.value().expect("recorded").as_value().clone(), // BORROW: .clone() copies the value for the comparison
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

/// Guards: gate 2, R01 shape 1 — a factor at a table, `model {id, effort}`, owns both leaves of its
/// levels, not the factor's path, and the cell's level holds each leaf's value.
/// Oracle: the two cells written by hand from the levels.
/// Bite: own the factor's path (a prefix rule): `owns` is `["model"]` and `level` is the whole table.
#[test]
fn a_table_valued_factor_owns_the_leaves_its_levels_fill() {
    let file = file(
        "",
        "[[factors]]\npath = \"model\"\nlevels = [{ id = \"a\", effort = \"low\" }, { id = \"b\", effort = \"high\" }]\n",
    );
    let owns = vec![String::from("model.effort"), String::from("model.id")];
    assert_eq!(
        record(&file, 1),
        [(
            String::from("model"),
            owns,
            vec![
                (String::from("model.effort"), json!("high")),
                (String::from("model.id"), json!("b")),
            ]
        )]
    );
}

/// Guards: gate 2, R01 shape 2 — a fixed `model.effort` under a factor `model {id}` is the fixed
/// part's, so the factor owns `model.id` alone.
/// Oracle: the footprint written by hand: `fixed` owns `model.effort`, the factor `model.id`.
/// Bite: fold the cell's `model` table into the level: `model.effort` appears in it.
#[test]
fn a_fixed_leaf_beside_a_factor_stays_out_of_its_level() {
    let file = file(
        "model.effort = \"low\"\n",
        "[[factors]]\npath = \"model\"\nlevels = [{ id = \"a\" }, { id = \"b\" }]\n",
    );
    assert_eq!(
        record(&file, 0),
        [(
            String::from("model"),
            vec![String::from("model.id")],
            vec![(String::from("model.id"), json!("a"))]
        )]
    );
}

/// Guards: gate 2, R01 shape 3 — a factor at `prompt.values.a` below a held table owns that leaf,
/// and the cell holds the table whole.
/// Oracle: the four cells of two two-level factors, the first varying slowest, written by hand.
/// Bite: give the level the whole `prompt.values` table: it carries `k` and the other factor's leaf.
#[test]
fn a_factor_below_a_held_table_owns_its_leaf_not_the_table() {
    let file = file(
        "[fixed.prompt.values]\nk = \"fixed\"\n",
        "[[factors]]\npath = \"prompt.values.a\"\nlevels = [1, 2]\n[[factors]]\npath = \"prompt.values.b\"\nlevels = [{ x = true }, { x = false }]\n",
    );
    let cells = file.cells();
    assert_eq!(
        cells
            .iter()
            .map(|cell| cell.levels.clone())
            .collect::<Vec<_>>(),
        [vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1]],
        "the first factor varies slowest"
    );
    assert_eq!(
        record(&file, 2),
        [
            (
                String::from("prompt.values.a"),
                vec![String::from("prompt.values.a")],
                vec![(String::from("prompt.values.a"), json!(2))]
            ),
            (
                String::from("prompt.values.b"),
                vec![String::from("prompt.values.b.x")],
                vec![(String::from("prompt.values.b.x"), json!(true))]
            ),
        ]
    );
}

/// Guards: a reference level is its pin in the record, never its source: the cell the planner
/// resolved holds the pin at the reference's path, and the level reads it there.
/// Oracle: the pin is written by hand and put in the cell in place of the written table.
/// Bite: read the level from the experiment file's own level: the record holds `source`.
#[test]
fn a_reference_level_is_its_pin() {
    let file = file(
        "",
        "[[factors]]\npath = \"skills.demo\"\nlevels = [{ source = \"s\", tag = \"a\" }, { source = \"s\", tag = \"b\" }]\n",
    );
    let pin = json!({"digest": format!("sha256:{}", "a".repeat(64)), "tag": "a"});
    let mut cells = file.cells();
    let cell = cells.first_mut().expect("a cell");
    for value in &mut cell.values {
        if value.path().as_str() == "skills.demo" {
            *value = ResolvedValue::recorded(
                path("skills.demo"),
                JsonValue::new(pin.clone()).expect("a value"), // BORROW: .clone() keeps the pin for the comparison
            );
        }
    }
    let record = file.treatment_of(cells.first().expect("a cell"));
    assert_eq!(record.len(), 1);
    let entry = record.first().expect("one factor");
    assert_eq!(entry.owns, [path("skills.demo")]);
    assert_eq!(
        entry
            .level
            .first()
            .and_then(ResolvedValue::value)
            .map(JsonValue::as_value),
        Some(&pin)
    );
}

/// A manifest with `treatment` as given and one value, `plan.a`, in its cell.
fn manifest(treatment: &Value) -> Value {
    json!({
        "schema": "run-manifest/2",
        "run": {"cell": format!("sha256:{}", "f".repeat(64)), "replicate": 1, "attempt": 1},
        "experiment": format!("sha256:{}", "0".repeat(64)),
        "treatment": treatment,
        "comparable": {
            "values": [{"path": "plan.a", "value": 1}, {"path": "skills.demo", "value": {"tag": "v1"}}],
            "harness": {"name": "h", "version": "1.0.0"},
            "inputs": [],
            "environments": []
        },
        "sources": [
            {"path": "plan.a", "source": {"kind": "experiment_file"}},
            {"path": "skills.demo", "source": {"kind": "unrecorded"}},
            {"path": "harness", "source": {"kind": "experiment_file"}}
        ],
        "secrets": [],
        "measured": [],
        "deviations": [],
        "integrity": {"kind": "valid"}
    })
}

fn read(treatment: &Value) -> Result<RunManifest, serde_json::Error> {
    serde_json::from_value(manifest(treatment))
}

/// Guards: gate 3 — a manifest reads its treatment record, a reference stored by the import as its
/// tag alone included, and refuses a record that is not sorted, holds a value it does not own,
/// or owns a leaf twice.
/// Oracle: the records are written by hand; the refusals follow the rules in the field's `$comment`.
/// Bite: skip `check_treatment`: every refused record reads.
#[test]
fn a_manifest_reads_a_sound_treatment_record_and_refuses_the_others() {
    let sound = json!([
        {"factor": "plan.a", "owns": ["plan.a"], "level": [{"path": "plan.a", "value": 1}]},
        {"factor": "skills.demo", "owns": ["skills.demo"], "level": [{"path": "skills.demo", "value": {"tag": "v1"}}]}
    ]);
    let read_back = read(&sound).expect("a sound record");
    assert_eq!(
        serde_json::to_value(&read_back).expect("JSON")["treatment"],
        sound
    );
    assert_eq!(
        read_back
            .treatment()
            .first()
            .map(|entry: &TreatmentEntry| entry.owns.len()),
        Some(1)
    );
    for (what, refused) in [
        (
            "owns out of order",
            json!([{"factor": "m", "owns": ["plan.b", "plan.a"], "level": []}]),
        ),
        (
            "a level value it does not own",
            json!([{"factor": "plan.a", "owns": ["plan.a"], "level": [{"path": "plan.b", "value": 1}]}]),
        ),
        (
            "one leaf owned twice",
            json!([
                {"factor": "plan.a", "owns": ["plan.a"], "level": []},
                {"factor": "plan", "owns": ["plan.a"], "level": []}
            ]),
        ),
        (
            "a leaf below another factor's",
            json!([
                {"factor": "plan.a", "owns": ["plan.a"], "level": []},
                {"factor": "plan.a.b", "owns": ["plan.a.b"], "level": []}
            ]),
        ),
        (
            "a factor twice",
            json!([
                {"factor": "plan.a", "owns": ["plan.a"], "level": []},
                {"factor": "plan.a", "owns": ["plan.c"], "level": []}
            ]),
        ),
    ] {
        assert!(read(&refused).is_err(), "{what} is refused");
    }
}

/// Guards: gate 3 — a `run-manifest/1` record is refused with the schema-tag refusal, and its
/// message says to re-import or rerun.
/// Oracle: the old tag and the old `factors` key, written by hand.
/// Bite: leave the tag at `run-manifest/1`: the old record reads.
#[test]
fn a_version_one_manifest_is_refused_with_the_way_out() {
    let mut old = manifest(&json!([]));
    old["schema"] = json!("run-manifest/1");
    let error = serde_json::from_value::<RunManifest>(old).expect_err("refused");
    let text = error.to_string();
    assert!(
        text.contains("run-manifest/2") && text.contains("re-import") && text.contains("rerun"),
        "{text}"
    );
}

/// Guards: G10's first half — the tag check reads the `schema` field of a stored manifest before the
/// manifest, and hands back the tag error typed, so a store can answer with its code.
/// Oracle: the old tag written by hand; a current manifest and a text that is no document.
/// Bite: return `Ok` for every tag: the version-one record passes the check.
#[test]
fn the_tag_check_refuses_a_version_one_manifest_typed() {
    let mut old = manifest(&json!([]));
    old["schema"] = json!("run-manifest/1");
    let bytes = serde_json::to_vec(&old).expect("JSON writes");
    let error = RunManifest::check_schema_tag(&bytes).expect_err("refused");
    assert!(error.to_string().contains("run-manifest/1"), "{error}");
    assert_eq!(error.code().as_str(), "format.schema_tag_mismatch");
    let current = serde_json::to_vec(&manifest(&json!([]))).expect("JSON writes");
    RunManifest::check_schema_tag(&current).expect("the current tag passes");
    RunManifest::check_schema_tag(b"not json")
        .expect("a text that is no document is left to the reader");
}
