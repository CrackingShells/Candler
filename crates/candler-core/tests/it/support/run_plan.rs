//! Helpers for the guards of run planning: builders and fixtures, never expected values.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use candler_core::resolve::layers::Resolution;
use candler_core::runner::plan::PlanCtx;
use candler_core::store::Store;
use candler_schemas::execution::{Comparable, ExperimentFile, RunManifest};
use candler_schemas::primitives::SecretName;
use candler_test_core::fixtures::ids::digest_text;
use candler_test_core::fixtures::manifest::{CellSpec, RunSpec, treatment};
use candler_test_core::fixtures::store::{sealed, unsealed};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The facts a cell stores and a resolution observes: the four re-checked ones.
#[derive(Debug, Clone)]
pub struct Facts {
    /// The image ID.
    pub image: String,
    /// The Claude Code version.
    pub version: String,
    /// The secrets present, by name.
    pub secrets: Vec<String>,
    /// A per-run turn cap a project configuration gives, when there is one.
    pub turns: Option<u64>,
    /// The experiment file's digest character; the stored runs of one experiment share it.
    pub experiment: char,
    /// The digest character of the one build input, when the cell has an input.
    pub input: Option<char>,
    /// Whether the cell also holds inputs named `build-a` and `build_a`, which map to one segment.
    pub clash: bool,
}

impl Facts {
    /// The facts every stored cell of a fixture holds, with no secret declared.
    pub fn bare() -> Self {
        Self {
            secrets: Vec::new(),
            ..Self::base()
        }
    }

    /// The facts every stored cell of a fixture holds.
    pub fn base() -> Self {
        Self {
            image: digest_text('a'),
            version: "2.1.0".to_owned(), // BORROW: the facts own their version text
            secrets: vec!["API_KEY".to_owned()], // BORROW: the facts own their secret names
            turns: None,
            experiment: 'e',
            input: Some('c'),
            clash: false,
        }
    }
}

/// The input records of `facts`, in the order a cell keeps them.
fn inputs_json(facts: &Facts) -> Vec<Value> {
    let Some(c) = facts.input else {
        return Vec::new();
    };
    let mut kinds = vec!["build"];
    if facts.clash {
        kinds.extend(["build-a", "build_a"]);
    }
    kinds
        .into_iter()
        .map(|kind| json!({"kind": kind, "digest": digest_text(c)}))
        .collect()
}

/// An experiment of one factor `model.id` over `models`, with `replicates` runs of each cell.
pub fn experiment(models: &[&str], replicates: u32) -> ExperimentFile {
    let levels = models
        .iter()
        .map(|model| format!("\"{model}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let text = format!(
        "schema = \"experiment/1\"\nreplicates = {replicates}\n\n[[factors]]\npath = \"model.id\"\nlevels = [{levels}]\n\n[budget.per_run]\nwall_s = 3600\n\n[harness]\nname = \"claude-code\"\n"
    );
    ExperimentFile::from_toml_str(&text).expect("an experiment file")
}

/// A fresh resolution that observes `facts`.
pub fn resolution(facts: &Facts) -> Resolution {
    let mut values = vec![
        json!({"path": "harness", "value": {"name": "claude-code", "version": facts.version}}),
        json!({"path": "isolation.image", "value": facts.image}),
    ];
    if let Some(turns) = facts.turns {
        values.push(json!({"path": "budget.per_run.turns", "value": turns}));
    }
    if facts.input.is_some() {
        values.push(json!({"path": "inputs", "value": inputs_json(facts)}));
    }
    serde_json::from_value(json!({
        "values": values,
        "settings": [],
        "sources": [],
        "preflight": [],
    }))
    .expect("a resolution")
}

/// What one stored run of a fixture is.
#[derive(Debug, Clone)]
pub struct Run<'a> {
    /// The model of the run's cell.
    pub model: &'a str,
    /// The replicate, from 1.
    pub replicate: u32,
    /// The attempt, from 1.
    pub attempt: u32,
    /// The facts the cell was stored with.
    pub facts: &'a Facts,
    /// The integrity JSON.
    pub integrity: Value,
    /// Whether `run.done` seals the run.
    pub sealed: bool,
    /// The job that ran it, when there is one.
    pub job: Option<&'a str>,
}

/// The spec of `run`: its cell, its coordinates and what the facts say it recorded.
fn spec(run: &Run<'_>) -> RunSpec {
    let mut values = vec![
        ("budget.per_run.wall_s", json!(3600)),
        ("isolation.image", json!(run.facts.image)),
        ("model.id", json!(run.model)),
    ];
    if let Some(turns) = run.facts.turns {
        values.push(("budget.per_run.turns", json!(turns)));
    }
    let mut cell = CellSpec::of(&values);
    cell.harness = ("claude-code".to_owned(), run.facts.version.clone()); // BORROW: the spec owns its harness
    cell.inputs = inputs_json(run.facts);
    RunSpec {
        replicate: run.replicate,
        attempt: run.attempt,
        experiment: digest_text(run.facts.experiment).parse().expect("a digest"),
        treatment: vec![treatment("model.id", &json!(run.model))],
        secrets: run
            .facts
            .secrets
            .iter()
            .map(|name| (name.clone(), true)) // BORROW: the spec owns the names
            .collect(),
        integrity: run.integrity.clone(), // BORROW: the spec owns its integrity
        job: run.job.map(|job| job.parse().expect("a job id")),
        kinds: run
            .facts
            .turns
            .map(|_| {
                (
                    "budget.per_run.turns".to_owned(),
                    "project_config".to_owned(),
                )
            })
            .into_iter()
            .collect(),
        ..RunSpec::new(cell)
    }
}

/// The manifest of `run`; its key carries the cell's digest.
pub fn manifest(run: &Run<'_>) -> RunManifest {
    spec(run).manifest()
}

/// The stored cell of the cell of `model` under `facts`.
pub fn stored_cell(model: &str, facts: &Facts) -> Comparable {
    let run = Run {
        model,
        replicate: 1,
        attempt: 1,
        facts,
        integrity: json!({"kind": "valid"}),
        sealed: true,
        job: None,
    };
    manifest(&run).comparable().clone() // BORROW: the plan context owns the comparable facts
}

/// Writes `run` into `store`: a sealed run through the runner's seal, an unsealed one stopped after
/// its manifest, as a killed supervisor leaves it.
pub fn write_run(store: &Store, run: &Run<'_>) -> RunManifest {
    let spec = spec(run);
    let write = if run.sealed { sealed } else { unsealed };
    write(store, &spec);
    spec.manifest()
}

/// The planning context of `store` and `lock` when the secrets of `facts` are present.
pub fn plan_ctx(store: &Store, lock: &Path, facts: &Facts) -> PlanCtx {
    PlanCtx {
        store: store.clone(), // BORROW: the context owns a handle to the store
        experiment_lock: lock.to_path_buf(),
        secrets_present: facts
            .secrets
            .iter()
            .map(|name| name.parse::<SecretName>().expect("a secret name"))
            .collect::<BTreeSet<_>>(),
        driver: None,
        input_targets: Vec::new(),
    }
}

/// A fresh store and the path of an experiment lock in the same temporary directory.
pub fn fresh_store() -> (TempDir, Store, PathBuf) {
    let dir = TempDir::new().expect("a temporary directory");
    let store = Store::init(&dir.path().join("store")).expect("a store");
    let lock = dir.path().join("experiments").join("x").join("lock");
    (dir, store, lock)
}

/// The bytes of every file under `<store>/runs`, by path relative to the store.
pub fn snapshot(store_root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut pending = vec![store_root.join("runs")];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries {
            let entry = entry.expect("a directory entry");
            let path = entry.path();
            if entry.file_type().expect("a file type").is_dir() {
                pending.push(path);
            } else {
                let relative = path.strip_prefix(store_root).expect("below the store");
                files.insert(
                    relative.to_path_buf(),
                    fs::read(&path).expect("read a file"),
                );
            }
        }
    }
    files
}

/// The attempt numbers on disk for `cell_hex` and `replicate`, read from the directory names
/// `<cell hex>-r<replicate>-a<attempt>`.
pub fn attempts_on_disk(store_root: &Path, cell_hex: &str, replicate: u32) -> Vec<u32> {
    let prefix = format!("{cell_hex}-r{replicate}-a");
    let mut found: Vec<u32> = fs::read_dir(store_root.join("runs"))
        .expect("the runs directory")
        .filter_map(|entry| {
            let name = entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
            name.strip_prefix(&prefix)?.parse().ok()
        })
        .collect();
    found.sort_unstable();
    found
}
