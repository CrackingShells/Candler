#![cfg(test)]
//! The comparability class verdict and the nuisance set. The verdict rows are data, written by hand from the
//! R01 sentence each cites (`fixtures/comparability/verdicts.json`); no row computes its
//! expectation from `compare`. Nothing here spawns a process or a container.

use crate::support::legacy_import;
use crate::support::legacy_rules;

use std::path::Path;
use std::str::FromStr;

use candler_core::import::assemble::import;
use candler_core::manifest::compare::{ArmView, Verdict, VerdictError, class_verdict};
use candler_core::store::Store;
use candler_schemas::execution::RunManifest;
use candler_schemas::primitives::Digest;
use candler_schemas::primitives::FieldPath;
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// One row of `verdicts.json`.
#[derive(Deserialize)]
struct Row {
    id: String,
    source: String,
    declared: Vec<String>,
    arms: Vec<Value>,
    expected: Value,
    #[serde(default)]
    malformed_because: Option<String>,
}

/// The rows of the table, from the data file.
fn rows() -> Vec<Row> {
    #[derive(Deserialize)]
    struct Table {
        rows: Vec<Row>,
    }
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/comparability/verdicts.json");
    let text = std::fs::read_to_string(&path).expect("the verdict table is readable");
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    serde_json::from_str::<Table>(text.as_str())
        .expect("the verdict table parses")
        .rows
}

/// A digest text of sixty-four copies of `c`.
fn digest_text(c: char) -> String {
    format!("sha256:{}", String::from(c).repeat(64))
}

/// The manifest document of one arm of a row: its literal `comparable`, a source for every value
/// and typed root the cell holds, the measured tool list when the arm records one, and the
/// manifest fields outside the hash the arm sets.
fn manifest_doc(arm: &Value) -> Value {
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    let get = |key: &str| arm.get(key).cloned();
    let mut comparable = get("comparable").expect("an arm holds a comparable");
    if get("unsorted_values") == Some(Value::Bool(true)) {
        let values = comparable
            .get_mut("values")
            .and_then(Value::as_array_mut)
            .expect("values");
        values.swap(0, 1);
    }
    if get("dup_snapshots") == Some(Value::Bool(true)) {
        let list = comparable
            .get_mut("snapshots")
            .and_then(Value::as_array_mut)
            .expect("snapshots");
        // BORROW: explicit conversion makes the owned or borrowed form the next line needs
        let again = list.first().cloned().expect("a snapshot");
        list.push(again);
    }
    let mut paths: Vec<String> = comparable
        .get("values")
        .and_then(Value::as_array)
        .expect("values")
        .iter()
        .map(|v| {
            v.get("path")
                .and_then(Value::as_str)
                .expect("path")
                // BORROW: explicit conversion makes the owned or borrowed form the next line needs
                .to_owned()
        })
        .collect();
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    paths.extend(["harness", "treatment"].map(str::to_owned));
    for list in ["snapshots", "inputs", "environments"] {
        let held = comparable.get(list).and_then(Value::as_array);
        if held.is_some_and(|items| !items.is_empty()) {
            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
            paths.push(list.to_owned());
        }
    }
    let outside = get("outside").unwrap_or_else(|| json!({}));
    let source_of = |path: &str| {
        let own = outside
            .get("extra_sources")
            .and_then(Value::as_array)
            .and_then(|list| {
                list.iter()
                    .find(|e| e.get("path").and_then(Value::as_str) == Some(path))
            });
        match own {
            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
            Some(entry) => entry.get("source").cloned().expect("source"),
            None => json!({"kind": "experiment_file"}),
        }
    };
    let sources: Vec<Value> = paths
        .iter()
        // BORROW: explicit conversion makes the owned or borrowed form the next line needs
        .map(|p| json!({"path": p, "source": source_of(p.as_str())}))
        .collect();
    let mut measured: Vec<Value> = Vec::new();
    if let Some(Value::Array(tools)) = get("init_tools") {
        measured.push(json!({"path": "census.init_tools", "value": tools, "source": {"kind": "experiment_file"}}));
    }
    if let Some(Value::Array(more)) = outside.get("measured") {
        // BORROW: explicit conversion makes the owned or borrowed form the next line needs
        measured.extend(more.iter().cloned());
    }
    // A live arm carries a clean provenance block unless its row overrides parts of it. An
    // imported arm carries none: the importer records the legacy build in `comparable.values`.
    let mut block: Vec<(String, Value)> = if get("import").is_some() {
        Vec::new()
    } else {
        [
            ("eval_infra.tag", json!("v0.1.0")),
            ("eval_infra.commits_ahead", json!(0)),
            ("eval_infra.commit", json!("abc1234")),
            ("eval_infra.dirty", json!(false)),
            ("sandbox_contract", json!("candler-container@1")),
        ]
        // BORROW: explicit conversion makes the owned or borrowed form the next line needs
        .map(|(key, value)| (key.to_owned(), value))
        .into()
    };
    if let Some(Value::Object(overrides)) = get("provenance") {
        for (key, value) in overrides {
            block.retain(|(held, _)| *held != key);
            if !value.is_null() {
                block.push((key, value));
            }
        }
    }
    for (key, value) in block {
        measured.push(json!({"path": format!("provenance.{key}"), "value": value, "source": {"kind": "experiment_file"}}));
    }
    let int = |key: &str, default: u64| outside.get(key).and_then(Value::as_u64).unwrap_or(default);
    let mut doc = Map::new();
    doc.insert("schema".into(), json!("run-manifest/1"));
    doc.insert(
        "run".into(),
        json!({"cell": digest_text('f'), "replicate": int("run_replicate", 1), "attempt": int("run_attempt", 1)}),
    );
    doc.insert(
        "experiment".into(),
        outside
            .get("experiment")
            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
            .cloned()
            .unwrap_or_else(|| json!(digest_text('0'))),
    );
    doc.insert(
        "factors".into(),
        get("claimed").unwrap_or_else(|| json!([])),
    );
    doc.insert("comparable".into(), comparable);
    doc.insert("sources".into(), Value::Array(sources));
    doc.insert(
        "secrets".into(),
        // BORROW: explicit conversion makes the owned or borrowed form the next line needs
        outside.get("secrets").cloned().unwrap_or_else(|| json!([])),
    );
    doc.insert("measured".into(), Value::Array(measured));
    doc.insert(
        "deviations".into(),
        outside
            .get("deviations")
            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
            .cloned()
            .unwrap_or_else(|| json!([])),
    );
    doc.insert("integrity".into(), json!({"kind": "valid"}));
    if let Some(import) = get("import") {
        let mut record = json!({
            "format": "legacy@1",
            "base_commit": "0e84a75000000000000000000000000000000000",
            "legacy_integrity": {"kind": "valid"},
            "sources": [],
            "requests": [],
        });
        if let Some(rules) = import.get("rules").filter(|rules| !rules.is_null()) {
            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
            record["rules"] = rules.clone();
        }
        doc.insert("import".into(), record);
    }
    for key in ["host", "started_at", "ended_at", "job"] {
        if let Some(value) = outside.get(key) {
            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
            doc.insert(key.to_owned(), value.clone());
        }
    }
    Value::Object(doc)
}

/// What reading one arm gives: its view, or the reason it is malformed. A document the manifest
/// reader refuses is malformed, with the reader's own words.
fn read_arm(arm: &Value) -> Result<ArmView, VerdictError> {
    match serde_json::from_value::<RunManifest>(manifest_doc(arm)) {
        Ok(manifest) => ArmView::from_manifest(&manifest),
        Err(error) => Err(VerdictError::Malformed {
            problem: "the manifest reader refused the arm",
            path: error.to_string(),
        }),
    }
}

/// Guards: I7 — arms are compared only when they differ in declared factors alone: every other
/// path is refused and named, by whole path segments, whatever the order or the number of arms; an
/// unreadable arm gives no verdict. The provenance rows (C45 to C59) gate on the build's identity
/// alone: `eval_infra.commit` recorded and equal, `eval_infra.dirty` false everywhere,
/// `sandbox_contract` equal; `eval_infra.tag`, `commits_ahead` and `packages.*` gate nothing, and
/// an unrecorded commit or dirty flag is refused and named, never counted as equal. The
/// `imported_` rows (an arm with an `import` key is imported; its legacy build sits in
/// `comparable.values`, as the importer writes it) gate an imported comparability class on `import.rules`
/// recorded and equal and on the legacy commit, dirty flag and contract recorded; a legacy dirty
/// build pools with arms of the same commit, flag, contract and rules; a comparability class mixing imported
/// and live arms is refused naming `import`; the live rows follow D8.
/// Oracle: the R01 sentence each row of `verdicts.json` cites (C01 to C23 the lead's, C24 on
/// added); the expected verdict is a literal in the row, written from decision D8, and for the
/// `imported_` rows from decision D7.
/// Bite: compare paths with `str::starts_with` instead of whole segments (`covers`); gate every
/// `provenance.eval_infra.*` path (the tag rows); count an unrecorded commit as equal (the commit
/// rows); apply the imported rule to live arms too (the live rows); pool a dirty legacy build
/// across commits (`imported_commit_differs_refused`).
#[test]
fn class_verdict_table() {
    let rows = rows();
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let lead: Vec<String> = (1..=23).map(|n| format!("C{n:02}")).collect();
    assert_eq!(
        ids.get(..23).map(<[&str]>::to_vec),
        // BORROW: explicit conversion makes the owned or borrowed form the next line needs
        Some(lead.iter().map(String::as_str).collect::<Vec<&str>>()),
        "the lead's rows C01 to C23 open the table, in order"
    );
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    let imported: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| id.starts_with("imported_"))
        .collect();
    assert!(
        imported.len() >= 25,
        "the D7 rows are in the table, one or more per class: {imported:?}"
    );
    let mut failures = Vec::new();
    for row in &rows {
        let declared: Vec<FieldPath> = row
            .declared
            .iter()
            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
            .map(|p| FieldPath::from_str(p.as_str()).expect("a declared path"))
            .collect();
        let arms: Vec<Result<ArmView, VerdictError>> = row.arms.iter().map(read_arm).collect();
        // BORROW: explicit conversion makes the owned or borrowed form the next line needs
        let got = class_verdict(arms.as_slice(), declared.as_slice());
        let ok = match (&row.expected, &got) {
            (Value::String(word), Verdict::Comparable) => word == "comparable",
            (Value::String(word), Verdict::Malformed(errors)) => {
                word == "malformed"
                    && row.malformed_because.as_ref().is_none_or(|needle| {
                        errors
                            .iter()
                            // BORROW: explicit conversion makes the owned or borrowed form the next line needs
                            .any(|e| e.to_string().contains(needle.as_str()))
                    })
            }
            (Value::Object(map), Verdict::Refused(paths)) => {
                let want: Vec<&str> = map
                    .get("refused")
                    .and_then(Value::as_array)
                    .expect("refused paths")
                    .iter()
                    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
                    .map(|p| p.as_str().expect("a path"))
                    .collect();
                // BORROW: explicit .as_str() instead of Deref coercion
                paths.iter().map(FieldPath::as_str).collect::<Vec<&str>>() == want
            }
            _ => false,
        };
        if !ok {
            failures.push(format!(
                "{} ({}): expected {}, got {got:?}",
                row.id, row.source, row.expected
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "rows that disagree:\n{}",
        failures.join("\n")
    );
}

/// The factor the runs of the mini-corpus' two real cells differ in: the treatment, the one factor
/// the importer declares for the version of the skill.
const SKILL_FACTORS: [&str; 1] = ["request.treatment"];

/// Imports the mini-corpus into a fresh store under rules whose file digested to `rules` and
/// reads three runs of it as the arms of one comparability class: runs 6 and 17 of the v0.2.3 cell and run
/// 12 of the v0.2.6 cell. Every run is asserted sealed first.
fn mini_arms(rules: &str) -> Vec<Result<ArmView, VerdictError>> {
    arms_of(rules, &[6, 17, 12], false)
}

/// Imports the mini-corpus as `mini_arms` does and reads the runs of `replicates` as arms. With
/// `live` the arms are read from the manifests with the `import` record removed, so they read as
/// live runs whose comparable records are the imported ones.
fn arms_of(rules: &str, replicates: &[u32], live: bool) -> Vec<Result<ArmView, VerdictError>> {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let store = Store::init(dir.path()).expect("the store initialises");
    let digest =
        Digest::from_str(format!("sha256:{}", rules.repeat(64)).as_str()).expect("a sha256 digest");
    let rules = legacy_rules::builder("resolved_skill_version")
        .entry_params(legacy_rules::entry_params(&["scale", "text", "tier"]))
        .source_digest(digest)
        .build()
        .expect("the rules of the mini-corpus build");
    import(
        &legacy_import::mini(),
        &rules,
        &legacy_import::reader,
        &store,
    )
    .expect("the mini-corpus imports");
    let entries = store.runs().expect("the runs list");
    assert!(
        entries.iter().all(|entry| entry.done),
        "every imported run is sealed: {entries:?}"
    );
    replicates
        .iter()
        .copied()
        .map(|replicate| {
            let key = entries
                .iter()
                .find(|entry| entry.key.replicate() == replicate)
                .unwrap_or_else(|| panic!("no run {replicate} in the store"))
                .key
                .clone(); // BORROW: .clone() gives the lookup its own key
            let mut manifest = store.read_manifest(&key).expect("the manifest reads");
            if live {
                let mut doc = serde_json::to_value(&manifest).expect("a manifest serializes");
                doc.as_object_mut()
                    .expect("a manifest is an object")
                    .remove("import");
                manifest = serde_json::from_value(doc).expect("a live manifest reads");
            }
            ArmView::from_manifest(&manifest)
        })
        .collect()
}

/// The declared factors of the mini-corpus' comparability class.
fn skill_factors() -> Vec<FieldPath> {
    SKILL_FACTORS
        .iter()
        .map(|path| FieldPath::from_str(path).expect("a declared path"))
        .collect()
}

/// Guards: I7 and R01 §Run manifest (imported comparability classes, D7) — three runs of the mini-corpus, read
/// by the real importer under one import-rules digest, differ only in the skill version of their
/// two cells; with that factor declared the comparability class is comparable, though the legacy build they
/// record is dirty.
/// Oracle: the mini-corpus' two `experiment.json` files, diffed by hand with `jq -S`: they differ
/// in `plan.out_dir` (which the importer files under `import`), `plan.skill_version`,
/// `provenance.skill_version` and `resolved_skill_version`; both record `eval_infra` commit
/// `0e84a75`, `dirty: true` and sandbox contract `v5`. The skill snapshot and the treatment are
/// the typed fields that version travels in.
/// Bite: read the measured provenance only (the importer records none there), so the comparability class is
/// refused for its unrecorded commit; stop dropping a value path that maps one to one onto the
/// treatment (`plan.skill_version` and its two spellings come back refused).
#[test]
fn imported_class_of_the_mini_corpus_is_comparable() {
    let arms = mini_arms("1");
    assert!(
        arms.iter()
            .all(|arm| arm.as_ref().is_ok_and(ArmView::is_imported)),
        "every arm reads as imported: {arms:?}"
    );
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    let got = class_verdict(arms.as_slice(), skill_factors().as_slice());
    assert_eq!(got, Verdict::Comparable);
}

/// Guards: R01 §Run manifest (imported comparability classes, D7) — an arm read under other import rules than
/// its comparability class's refuses the comparability class, naming `import.rules`, though every legacy value agrees.
/// Oracle: the two imports are given the digests `1` repeated and `2` repeated by the test; D7
/// says differing rules are refused at `import.rules`, and nothing else differs between the arms.
/// Bite: leave `import.rules` out of the imported gate.
#[test]
fn imported_class_with_other_rules_is_refused() {
    let mut arms = mini_arms("1");
    let other = mini_arms("2");
    let flipped = other
        .into_iter()
        .next()
        .expect("an arm of the second import");
    arms.truncate(2);
    arms.push(flipped);
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    let got = class_verdict(arms.as_slice(), skill_factors().as_slice());
    let want = FieldPath::from_str("import.rules").expect("a path");
    assert_eq!(got, Verdict::Refused(vec![want]));
}

/// Guards: the comparability class verdict for a value path that tracks the treatment — only a comparability class whose
/// arms are all imported drops it. The same three runs of the mini-corpus read as live arms, with
/// `request.treatment` declared, keep refusing `plan.skill_version`, `provenance.skill_version`
/// and `resolved_skill_version`, the paths where the v0.2.3 and v0.2.6 cells differ, though each
/// maps one to one onto the treatment; the three provenance paths a live comparability class needs measured
/// are refused as well, since the import records them as values. Oracle: the two
/// `experiment.json` files diffed with `jq -S` (the three paths above, `plan.out_dir` filed under
/// `import`) and the live rule `declared_covers` of D8, which names `request.treatment` as
/// covering the typed `treatment` root only; the sorted list is written by hand.
/// Bite: drop the all-imported condition (apply the treatment rule to live arms too), and the
/// three skill paths vanish from the refusal.
#[test]
fn live_class_tracking_the_treatment_is_refused() {
    let arms = arms_of("1", &[6, 17, 12], true);
    assert!(
        arms.iter()
            .all(|arm| arm.as_ref().is_ok_and(|view| !view.is_imported())),
        "every arm reads as live: {arms:?}"
    );
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    let got = class_verdict(arms.as_slice(), skill_factors().as_slice());
    let want: Vec<FieldPath> = [
        "plan.skill_version",
        "provenance.eval_infra.commit",
        "provenance.eval_infra.dirty",
        "provenance.sandbox_contract",
        "provenance.skill_version",
        "resolved_skill_version",
    ]
    .iter()
    .map(|path| FieldPath::from_str(path).expect("a path"))
    .collect();
    assert_eq!(got, Verdict::Refused(want));
}

/// Guards: an imported comparability class drops a value path only when its levels map one to one onto the
/// treatments over every arm. Runs 6 (v0.2.3), 12 (v0.2.6) and 1 (the synthetic cell, a third
/// treatment) with `request.treatment` declared: the three skill spellings map one to one and are
/// dropped; `plan.model` (two cells share a model, three treatments) and `plan.runs` (20, 20 and 3)
/// do not, and are refused by name. Oracle: the three `experiment.json` files read with `jq`:
/// model `claude-haiku-4-5`, `claude-haiku-4-5`, `claude-synthetic-1`; runs 20, 20, 3; three
/// distinct `skill_version` strings.
/// Bite: drop a path that does not map one to one (skip the level count in `maps_one_to_one`).
#[test]
fn imported_class_with_a_path_that_does_not_map_one_to_one_is_refused() {
    let arms = arms_of("1", &[6, 12, 1], false);
    assert!(
        arms.iter()
            .all(|arm| arm.as_ref().is_ok_and(ArmView::is_imported)),
        "every arm reads as imported: {arms:?}"
    );
    // BORROW: explicit conversion makes the owned or borrowed form the next line needs
    let got = class_verdict(arms.as_slice(), skill_factors().as_slice());
    let want: Vec<FieldPath> = ["plan.model", "plan.runs"]
        .iter()
        .map(|path| FieldPath::from_str(path).expect("a path"))
        .collect();
    assert_eq!(got, Verdict::Refused(want));
}

/// An arm that holds `prompt.values` as one table, with nothing else that could differ.
fn arm_holding(table: &Value) -> Result<ArmView, VerdictError> {
    read_arm(&json!({
        "comparable": {
            "values": [{"path": "prompt.values", "value": table}],
            "harness": {"name": "claude-code", "version": "2.1.0"},
            "treatment": {"name": "skill", "tag": "v1", "commit": "a".repeat(40)},
            "snapshots": [],
            "inputs": [],
            "environments": []
        },
        "init_tools": ["Read"]
    }))
}

/// The verdict over two arms that hold `prompt.values` as `first` and `second`, with the one
/// factor `prompt.values.a` declared.
fn verdict_below_a_table(first: &Value, second: &Value) -> Verdict {
    let arms = [arm_holding(first), arm_holding(second)];
    let declared = [FieldPath::from_str("prompt.values.a").expect("a declared path")];
    class_verdict(&arms, &declared)
}

/// Guards: I7 — a declared factor below a table owns only its own key: arms that differ at `b`
/// beside `a` are refused, the differing table named, though `a` differs too.
/// Oracle: I7 as the redesign words it, "every differing leaf is owned by a declared factor whose
/// levels differ": `b` differs (2 against 3) and no declared factor owns it.
/// Bite: accept any leaf below a declared path, and the arms are comparable.
#[test]
fn a_key_beside_the_declared_one_that_differs_is_refused() {
    let verdict = verdict_below_a_table(&json!({"a": 1, "b": 2}), &json!({"a": 2, "b": 3}));
    assert!(
        matches!(&verdict, Verdict::Refused(paths) if !paths.is_empty()),
        "a differing `b` is not owned by the factor `prompt.values.a`: {verdict:?}"
    );
}

/// Guards: I7 — arms that differ only at the declared key `a` of a table are comparable.
/// Oracle: I7 as above: the one differing leaf, `a`, is owned by the declared factor.
/// Bite: refuse a table whose declared key differs, and this turns red; it is red today because
/// the arms' differing path is the whole table, which the factor `prompt.values.a` does not cover.
#[test]
#[ignore = "red until treatment-record readers"]
fn arms_differing_only_at_the_declared_key_are_comparable() {
    let verdict = verdict_below_a_table(&json!({"a": 1, "b": 2}), &json!({"a": 2, "b": 2}));
    assert!(
        matches!(verdict, Verdict::Comparable),
        "only `a` differs and it is declared: {verdict:?}"
    );
}
