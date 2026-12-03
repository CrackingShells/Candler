#![cfg(test)]
//! The experiment file of the R03 `cont-train` matrix: its translated TOML validates, its cells are
//! the product of its factors in written order, and a file whose paths overlap is refused.

use std::path::Path;

use candler_schemas::execution::{ExecutionError, ExperimentFile, leaf_values, varying_paths};
use candler_schemas::primitives::Digest;
use candler_schemas::values::{JsonValue, ResolvedValue};
use serde_json::{Value, json};

/// The translated plan, read as text.
fn cont_train() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/experiment/cont_train.toml");
    std::fs::read_to_string(path).expect("cont_train.toml is committed")
}

/// The JSON value a cell holds at `path`, if it holds one.
pub(super) fn value_at<'a>(cell: &'a [ResolvedValue], path: &str) -> Option<&'a Value> {
    cell.iter()
        // BORROW: .as_str() compares the path text
        .find(|value| value.path().as_str() == path)
        .and_then(|value| value.value())
        .map(JsonValue::as_value)
}

/// The model and the skill version of a cell.
fn axes(cell: &[ResolvedValue]) -> (Value, Value) {
    (
        value_at(cell, "plan.model").cloned().expect("model"),
        value_at(cell, "plan.skill_version")
            .cloned()
            .expect("skill version"),
    )
}

/// Guards: Real-data acceptance — the cells of the `cont-train` experiment are the product of its two factors and differ in nothing else. Oracle: the axes of `cont-train-version-matrix.yaml` (3 models, 4 skill versions, 3 × 4 = 12 cells), counted and ordered by hand.
#[test]
fn cont_train_has_twelve_cells_in_written_order() {
    // BORROW: .as_str() lends the plan text to the parser
    let file = ExperimentFile::from_toml_str(cont_train().as_str()).expect("the plan validates");
    let cells = file.cells();
    assert_eq!(cells.len(), 12, "3 models x 4 skill versions");

    let models = ["claude-haiku-4-5", "claude-sonnet-4-6", "claude-sonnet-5"];
    let skills = [
        "htn-creator@0.2.6",
        "htn-creator@0.2.5",
        "htn-creator@0.2.4",
        "htn-creator@v0.2.3",
    ];
    // The first factor is the slowest: all four skills of a model come before the next model.
    for (index, cell) in cells.iter().enumerate() {
        // INDEX: the model and skill positions are below 3 and 4 because the index is below 12
        let want = (json!(models[index / 4]), json!(skills[index % 4]));
        let cell = cell.values.as_slice();
        assert_eq!(axes(cell), want, "cell {index}");
        assert_eq!(cell.len(), 7, "four fixed values, two factors, one cap");
        assert_eq!(value_at(cell, "plan.config"), Some(&json!("with_skill")));
        assert_eq!(value_at(cell, "budget.per_run.wall_s"), Some(&json!(3600)));
    }
    assert_eq!(file.replicates(), 20);

    let lists: Vec<Vec<ResolvedValue>> = cells.into_iter().map(|cell| cell.values).collect();
    let varying: Vec<String> = varying_paths(&lists)
        .iter()
        // BORROW: .as_str().to_owned() makes owned path text for the comparison
        .map(|path| path.as_str().to_owned())
        .collect();
    assert_eq!(varying, ["plan.model", "plan.skill_version"]);
}

/// Guards: Real-data acceptance — a fixed value is the same whether the file nests its table or quotes its dotted key. Oracle: the two spellings of `plan.config` written by hand in the test.
#[test]
fn nested_and_quoted_fixed_spellings_agree() {
    let top = "replicates = 1\nschema = \"experiment/1\"\n";
    let tail = "[budget.per_run]\nwall_s = 5\n[harness]\nname = \"h\"\n";
    let quoted = ExperimentFile::from_toml_str(
        // BORROW: .as_str() lends the built document to the parser
        format!("{top}[fixed]\n\"plan.config\" = \"with_skill\"\n{tail}").as_str(),
    )
    .expect("quoted spelling");
    let nested = ExperimentFile::from_toml_str(
        // BORROW: .as_str() lends the built document to the parser
        format!("{top}[fixed.plan]\nconfig = \"with_skill\"\n{tail}").as_str(),
    )
    .expect("nested spelling");
    assert_eq!(quoted.cells(), nested.cells());
    assert_eq!(
        // INDEX: the plan expands to at least one cell
        value_at(&quoted.cells()[0].values, "plan.config"),
        Some(&json!("with_skill"))
    );
}

/// Guards: Real-data acceptance — a file whose factor paths overlap a fixed value or one another, or that leaves a cell empty, is refused, and the plain base is accepted. Oracle: the refusals follow from the rule "a path that is another's prefix is the same field", worked by hand on four documents.
#[test]
fn overlapping_or_empty_experiments_are_refused() {
    let top = "replicates = 1\nschema = \"experiment/1\"\n";
    let tail = "[budget.per_run]\nwall_s = 5\n[harness]\nname = \"h\"\n";
    // BORROW: .as_str() lends the built document to the parser
    let read = |head: &str| ExperimentFile::from_toml_str(format!("{top}{head}{tail}").as_str());

    let base = "[fixed]\n\"plan.a\" = 1\n[[factors]]\npath = \"plan.b\"\nlevels = [1, 2]\n";
    assert_eq!(read(base).expect("base").cells().len(), 2);

    let fixed_overlap = "[fixed]\n\"plan.a\" = 1\n[[factors]]\npath = \"plan\"\nlevels = [1, 2]\n";
    assert!(matches!(
        read(fixed_overlap),
        Err(ExecutionError::PathOverlap { .. })
    ));

    let factors_overlap = "[[factors]]\npath = \"plan.a\"\nlevels = [1]\n[[factors]]\npath = \"plan.a\"\nlevels = [2]\n";
    assert!(matches!(
        read(factors_overlap),
        Err(ExecutionError::PathOverlap { .. })
    ));

    let no_levels = "[[factors]]\npath = \"plan.a\"\nlevels = []\n";
    assert!(matches!(
        read(no_levels),
        Err(ExecutionError::NoLevels { .. })
    ));

    let fill_overlap =
        "[fixed]\n\"plan.a.x\" = 1\n[[factors]]\npath = \"plan.a\"\nlevels = [{ x = 1 }]\n";
    assert!(matches!(
        read(fill_overlap),
        Err(ExecutionError::PathOverlap { .. })
    ));
}

/// Guards: Experiment file — a file with no new field and no table under `prompt.values` lists the cells it listed before, so no cell digest and no resume check moves. Oracle: the cell digests recorded from the b017d31 code before this change, in `vectors/experiment/legacy_cells.toml`.
#[test]
fn unchanged_cells_keep_their_digests() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors/experiment");
    let text = std::fs::read_to_string(dir.join("legacy_cells.toml")).expect("committed");
    // BORROW: .as_str() lends the vector text to the parser
    let doc: toml::Table = toml::from_str(text.as_str()).expect("a TOML vector file");
    let cases = doc
        .get("case")
        .and_then(toml::Value::as_array)
        .expect("cases");
    assert!(cases.len() >= 4, "every recorded text is present");
    for case in cases {
        let case = case.as_table().expect("a case table");
        let name = case
            .get("name")
            .and_then(toml::Value::as_str)
            .expect("a name");
        let experiment = if let Some(text) = case.get("text").and_then(toml::Value::as_str) {
            text.to_owned()
        } else {
            let file = case
                .get("file")
                .and_then(toml::Value::as_str)
                .expect("a text or a file");
            std::fs::read_to_string(dir.join(file)).expect("the named file is committed")
        };
        // BORROW: .as_str() lends the experiment text to the parser
        let file = ExperimentFile::from_toml_str(experiment.as_str()).expect(name);
        let got: Vec<String> = file
            .cells()
            .iter()
            .map(|cell| {
                let json = serde_json::to_value(&cell.values).expect("a cell is JSON");
                Digest::of_canonical(&json)
                    .expect("a cell has a canonical form")
                    // BORROW: .as_str().to_owned() makes owned digest text
                    .as_str()
                    .to_owned()
            })
            .collect();
        let want: Vec<String> = case
            .get("cells")
            .and_then(toml::Value::as_array)
            .expect("recorded cells")
            .iter()
            .map(|digest| digest.as_str().expect("digest text").to_owned())
            .collect();
        assert_eq!(got, want, "{name}: the cells moved");
    }
}

/// An experiment document: the head holds the `[fixed]` and factor tables, and the tail the required ones.
fn document(head: &str) -> String {
    format!(
        "schema = \"experiment/1\"\nreplicates = 1\n{head}\n[budget.per_run]\nwall_s = 5\n[harness]\nname = \"h\"\n"
    )
}

/// The cells of the document `head` completes.
fn cells_of(head: &str) -> Vec<Vec<ResolvedValue>> {
    // BORROW: .as_str() lends the built document to the parser
    ExperimentFile::from_toml_str(document(head).as_str())
        .expect("a valid experiment")
        .cells()
        .into_iter()
        .map(|cell| cell.values)
        .collect()
}

/// The paths of a cell that lie at or below `root`.
fn paths_under(cell: &[ResolvedValue], root: &str) -> Vec<String> {
    cell.iter()
        // BORROW: .as_str() compares the path text
        .map(|value| value.path().as_str())
        .filter(|path| *path == root || path.starts_with(format!("{root}.").as_str()))
        .map(str::to_owned)
        .collect()
}

/// Guards: Experiment file — a table written at or below `prompt.values` reaches the cell as one object, whether the file nests it or quotes dotted keys, so a template reads `values.a.b` whole. Oracle: the cell written by hand from the TOML: `prompt.values` holds `{"a": 1, "b": {"c": "x"}}` and no leaf path of it exists.
#[test]
fn table_value_fixed_folds_into_one_object() {
    let want = json!({"a": 1, "b": {"c": "x"}});
    let nested = cells_of("[fixed.prompt.values]\na = 1\n[fixed.prompt.values.b]\nc = \"x\"\n");
    let quoted = cells_of("[fixed]\n\"prompt.values.a\" = 1\n\"prompt.values.b.c\" = \"x\"\n");
    let whole = cells_of("[fixed]\n\"prompt.values\" = { a = 1, b = { c = \"x\" } }\n");
    for cells in [&nested, &quoted, &whole] {
        assert_eq!(cells.len(), 1);
        // INDEX: the experiment has one cell
        let cell = &cells[0];
        assert_eq!(value_at(cell, "prompt.values"), Some(&want));
        assert_eq!(paths_under(cell, "prompt.values"), ["prompt.values"]);
    }
    assert_eq!(nested, quoted);
    assert_eq!(nested, whole);
}

/// Guards: Experiment file — a table at any path that is not declared table-valued still flattens into one value per leaf. Oracle: the cell written by hand: `plan.values.a` and `plan.values.b` are two values and `plan.values` is none.
#[test]
fn table_value_undeclared_paths_still_flatten() {
    let cells = cells_of("[fixed.plan.values]\na = 1\nb = 2\n[fixed.prompt]\nother = { c = 3 }\n");
    // INDEX: the experiment has one cell
    let cell = &cells[0];
    assert_eq!(value_at(cell, "plan.values.a"), Some(&json!(1)));
    assert_eq!(value_at(cell, "plan.values.b"), Some(&json!(2)));
    assert_eq!(value_at(cell, "plan.values"), None);
    assert_eq!(value_at(cell, "prompt.other.c"), Some(&json!(3)));
    assert_eq!(value_at(cell, "prompt.other"), None);
}

/// Guards: Experiment file — the levels of a factor at or below `prompt.values` fold per cell into one object, merged with the `[fixed]` part, in the order the levels are written. Oracle: the four cells written by hand, the first factor varying slowest.
#[test]
fn table_value_factor_levels_fold_per_cell() {
    let head = "[fixed.prompt.values]\nk = \"fixed\"\n\
                [[factors]]\npath = \"prompt.values.a\"\nlevels = [1, 2]\n\
                [[factors]]\npath = \"prompt.values.b\"\nlevels = [{ x = true }, { x = false }]\n";
    let cells = cells_of(head);
    let got: Vec<Option<&Value>> = cells
        .iter()
        .map(|cell| value_at(cell, "prompt.values"))
        .collect();
    let want = [
        json!({"k": "fixed", "a": 1, "b": {"x": true}}),
        json!({"k": "fixed", "a": 1, "b": {"x": false}}),
        json!({"k": "fixed", "a": 2, "b": {"x": true}}),
        json!({"k": "fixed", "a": 2, "b": {"x": false}}),
    ];
    assert_eq!(got, want.iter().map(Some).collect::<Vec<_>>());
    for cell in &cells {
        assert_eq!(paths_under(cell, "prompt.values"), ["prompt.values"]);
    }

    let at_path = cells_of(
        "[[factors]]\npath = \"prompt.values\"\nlevels = [{ a = 1 }, { c = { b = 2 } }]\n",
    );
    let got: Vec<Option<&Value>> = at_path
        .iter()
        .map(|cell| value_at(cell, "prompt.values"))
        .collect();
    assert_eq!(got, [Some(&json!({"a": 1})), Some(&json!({"c": {"b": 2}}))]);
}

/// Guards: Experiment file — an empty table at `prompt.values` is refused, and so is a table whose leaf a fixed value or a factor also gives, while disjoint leaves share one object. Oracle: the rule "a path that is another's prefix is the same field", worked by hand on the documents.
#[test]
fn table_value_empty_and_overlapping_tables_are_refused() {
    // BORROW: .as_str() lends the built document to the parser
    let read = |head: &str| ExperimentFile::from_toml_str(document(head).as_str());
    assert!(matches!(
        read("[fixed.prompt.values]\n"),
        Err(ExecutionError::EmptyTable { .. })
    ));
    assert!(matches!(
        read("[fixed]\n\"prompt.values\" = {}\n"),
        Err(ExecutionError::EmptyTable { .. })
    ));
    assert!(matches!(
        read("[fixed]\n\"prompt.values.a\" = 1\n[fixed.prompt.values]\na = 2\n"),
        Err(ExecutionError::Duplicate { .. })
    ));
    assert!(matches!(
        read(
            "[fixed.prompt.values]\na = 1\n[[factors]]\npath = \"prompt.values\"\nlevels = [{ a = { x = 1 } }]\n"
        ),
        Err(ExecutionError::PathOverlap { .. })
    ));
    assert!(matches!(
        read(
            "[fixed.prompt.values]\na = 1\n[[factors]]\npath = \"prompt.values.a\"\nlevels = [2]\n"
        ),
        Err(ExecutionError::PathOverlap { .. })
    ));
    for disjoint in [
        "[fixed.prompt.values]\na = 1\n[[factors]]\npath = \"prompt.values.b\"\nlevels = [2]\n",
        "[fixed.prompt.values]\na = 1\n[[factors]]\npath = \"prompt.values\"\nlevels = [{ b = 1 }]\n",
    ] {
        assert!(read(disjoint).is_ok(), "{disjoint}");
    }
    // Disjoint leaves share one object.
    let merged = cells_of(
        "[fixed.prompt.values]\na = 1\n[[factors]]\npath = \"prompt.values\"\nlevels = [{ b = 1 }]\n",
    );
    // INDEX: the experiment has one cell
    assert_eq!(
        value_at(&merged[0], "prompt.values"),
        Some(&json!({"a": 1, "b": 1}))
    );
}

/// The experiment text with `fixed` (already TOML) and `factors` (already TOML).
pub(super) fn with_tables(fixed: &str, factors: &str) -> String {
    format!(
        "schema = \"experiment/1\"\nreplicates = 1\n\n[fixed]\n{fixed}\n{factors}\n[budget.per_run]\nwall_s = 60\n\n[harness]\nname = \"claude-code\"\n\n"
    )
}

/// Guards: the tables at `hooks` and `instructions.global` keep the keys the harness gives them
/// (a harness id with `-`, a hook event, a file name) in `[fixed]` and in a factor level, and
/// reach the cell as one table at that path; a table anywhere else keeps the key rule.
/// Oracle: the tables are written by hand; the expected cell values are the same tables.
/// Bite: apply the key rule below `hooks` (the document is refused).
#[test]
fn free_key_tables_reach_the_cell_whole() {
    let fixed = "[fixed.instructions.global]\nclaude-code = \"Global\"\n[fixed.hooks.claude-code.settings]\nSessionStart = [1]\n[fixed.hooks.claude-code.files]\n\"start.sh\" = \"echo\"\n";
    let text = with_tables("", "").replace("[fixed]\n", fixed);
    let file = ExperimentFile::from_toml_str(&text).expect("free keys parse");
    let cells = file.cells();
    let cell = &cells.first().expect("one cell").values;
    let value = |path: &str| {
        cell.iter()
            .find(|held| held.path().as_str() == path)
            .and_then(|held| held.value().map(|json| json.as_value().clone()))
    };
    assert_eq!(
        value("hooks"),
        Some(
            serde_json::json!({"claude-code": {"settings": {"SessionStart": [1]}, "files": {"start.sh": "echo"}}})
        )
    );
    assert_eq!(
        value("instructions.global"),
        Some(serde_json::json!({"claude-code": "Global"}))
    );

    let levels = with_tables(
        "",
        "[[factors]]\npath = \"hooks\"\nlevels = [{claude-code = {settings = {Stop = [1]}}}, {opencode = {plugins = {\"a.js\" = \"x\"}}}]\n",
    );
    let file = ExperimentFile::from_toml_str(&levels).expect("free keys in levels parse");
    assert_eq!(file.cells().len(), 2);

    let refused = with_tables("", "").replace("[fixed]\n", "[fixed.model.Odd]\nx = 1\n");
    assert!(
        ExperimentFile::from_toml_str(&refused).is_err(),
        "a table elsewhere keeps the key rule"
    );
}

/// Guards: a key of a factor level that breaks the key rule, and an empty table inside a level,
/// are refused as faults of the document at the level's own pointer, and the same key below
/// `hooks` is not refused.
/// Oracle: the pointers are written by hand from the factor and level indices.
/// Bite: leave the pointer out of the refusal (the path is empty), or apply the key rule below
/// `hooks`.
#[test]
fn a_level_key_that_breaks_the_rule_is_refused_at_the_level() {
    let refused = |level: &str| {
        let factors = format!(
            "[[factors]]\npath = \"model.id\"\nlevels = [\"m\"]\n[[factors]]\npath = \"env\"\nlevels = [{level}]\n"
        );
        match ExperimentFile::from_toml_str(&with_tables("", &factors)) {
            Err(ExecutionError::Document { path, .. }) => path,
            other => panic!("expected a document fault at the level, got {other:?}"),
        }
    };
    assert_eq!(refused("{Odd-Var = \"x\"}"), "/factors/1/levels/0");
    assert_eq!(refused("{x = {}}"), "/factors/1/levels/0");

    let free = with_tables(
        "",
        "[[factors]]\npath = \"hooks\"\nlevels = [{Odd-Key = {Event = \"x\"}}]\n",
    );
    assert!(
        ExperimentFile::from_toml_str(&free).is_ok(),
        "the same key below hooks is free"
    );
}

/// Guards: `leaf_values` splits a table held at a table-valued path into its leaves with the value
/// at each, keeps a kept-whole value and a scalar as one leaf, and keeps an unrecorded value.
/// Oracle: the table written here, one leaf per key, sorted by path.
/// Bite: return the held values unsplit, and `prompt.values` is one leaf.
#[test]
fn leaf_values_splits_a_held_table_into_its_leaves() {
    let held = vec![
        ResolvedValue::recorded(
            "model.id".parse().expect("a path"),
            JsonValue::new(json!("m")).expect("a value"),
        ),
        ResolvedValue::recorded(
            "prompt.values".parse().expect("a path"),
            JsonValue::new(json!({"a": 1, "b": {"c": 2}})).expect("a value"),
        ),
        ResolvedValue::unrecorded("budget.per_run.wall_s".parse().expect("a path")),
    ];
    let got: Vec<(String, Option<Value>)> = leaf_values(&held)
        .iter()
        .map(|leaf| {
            (
                leaf.path().to_string(),
                leaf.value().map(|json| json.as_value().clone()),
            )
        })
        .collect();
    assert_eq!(
        got,
        vec![
            ("budget.per_run.wall_s".to_owned(), None),
            ("model.id".to_owned(), Some(json!("m"))),
            ("prompt.values.a".to_owned(), Some(json!(1))),
            ("prompt.values.b.c".to_owned(), Some(json!(2))),
        ]
    );
}
