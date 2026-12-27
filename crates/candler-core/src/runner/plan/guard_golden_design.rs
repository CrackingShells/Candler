//! Guard for the HTN golden experiment's design as `plan_runs` reads it. The comparisons
//! `analyze` gives over a store of that shape are guarded in the binary, beside the same
//! `design.toml`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use candler_core::resolve::layers::Resolution;
use candler_core::runner::plan::{Force, Levels, PlanCtx, PlanMode, plan_runs};
use candler_core::store::Store;
use candler_schemas::execution::ExperimentFile;
use serde::Deserialize;
use serde_json::json;
use tempfile::TempDir;

use crate::test_support::ids::digest_text;

/// The one part of `design.toml` this guard reads.
#[derive(Deserialize)]
struct Design {
    tags: Vec<String>,
}

fn design() -> Design {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../candler/tests/oracle/golden_design/design.toml");
    let text = fs::read_to_string(path).expect("design.toml reads");
    toml::from_str(&text).expect("design.toml parses")
}

/// The resolution of the experiment: the harness and the image.
fn resolution() -> Resolution {
    serde_json::from_value(json!({
        "values": [
            {"path": "harness", "value": {"name": "claude-code", "version": "2.1.0"}},
            {"path": "isolation.image", "value": digest_text('a')},
        ],
        "settings": [],
        "sources": [],
        "preflight": [],
    }))
    .expect("a resolution")
}

/// Guards: the golden design is one experiment file: 3 `model.id` levels by 4 `skills.htn-creator`
/// reference levels at 20 replicates plan 12 cells and 240 runs, each (model, version) pair one
/// cell holding 20 runs, and each cell holds its own level's reference.
/// Oracle: the arithmetic 3 x 4 x 20 and the tags written in `design.toml`.
/// Bite: fold every cell to the first reference level, or drop one table level from the count.
#[test]
fn gd_plan_twelve_cells() {
    let design = design();
    let text = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/golden_design/experiment.toml"),
    )
    .expect("the experiment file reads");
    let file = ExperimentFile::from_toml_str(&text).expect("an experiment file");
    let resolution = resolution();
    let dir = TempDir::new().expect("a temporary directory");
    let store = Store::init(&dir.path().join("store")).expect("a store");
    let ctx = PlanCtx {
        store,
        experiment_lock: dir.path().join("experiments").join("x").join("lock"),
        secrets_present: BTreeSet::new(),
        input_targets: Vec::new(),
        driver: None,
    };
    let out = plan_runs(
        &ctx,
        &file,
        Levels::from(&resolution),
        Force::No,
        PlanMode::Check,
    )
    .expect("a plan");
    assert_eq!(out.plans.len(), 240);
    let mut runs: BTreeMap<(String, String), usize> = BTreeMap::new();
    for plan in &out.plans {
        let cell = out.fresh.get(&plan.cell).expect("the plan's cell");
        let model = cell
            .values()
            .iter()
            .find(|held| held.path().as_str() == "model.id")
            .and_then(|held| held.value())
            .map(|value| value.as_value().clone()) // BORROW: the cell owns the level
            .expect("a model");
        let skill = cell
            .values()
            .iter()
            .find(|held| held.path().as_str() == "skills.htn-creator")
            .and_then(|held| held.value())
            .expect("the level's reference");
        let tag = skill.as_value()["tag"].as_str().expect("a tag").to_owned();
        assert!(design.tags.contains(&tag), "a known tag");
        let key = (model.as_str().expect("a model id").to_owned(), tag);
        *runs.entry(key).or_default() += 1;
    }
    assert_eq!(runs.len(), 12, "one cell per (model, version) pair");
    assert!(runs.values().all(|count| *count == 20), "{runs:?}");
    let models: BTreeSet<&String> = runs.keys().map(|(m, _)| m).collect();
    assert_eq!(models.len(), 3);
}
