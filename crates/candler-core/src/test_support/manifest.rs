//! Run manifests built over [`RunManifest::builder`]: the caller chooses the cell's values and the
//! run's coordinates, and the schema crate computes the cell digest, sorts the lists and checks that
//! the sources cover the values. The cell and run specs are one source shared with the core's own
//! unit tests (`candler-core/src/test_support/run_spec.rs`).

use candler_schemas::execution::{RunManifest, TreatmentEntry};
use serde_json::{Value, json};

use super::run_spec::read;
pub use super::run_spec::{CellSpec, RunSpec, treatments};

/// The manifest of replicate 1, attempt 1 of `cell`.
///
/// # Panics
///
/// As [`RunSpec::manifest`].
#[must_use]
pub fn manifest(cell: &CellSpec) -> RunManifest {
    RunSpec::new(cell.clone()).manifest() // BORROW: the run owns its cell
}

/// The manifest of replicate 1, attempt 1 of the cell whose one value `plan.a` is 1, for guards
/// that need a stored run and nothing of what it holds.
///
/// # Panics
///
/// Never in practice: the cell is valid.
#[must_use]
pub fn plain() -> RunManifest {
    manifest(&CellSpec::of(&[("plan.a", json!(1))]))
}

/// The treatment entry of the factor `path` set to `value`, as a factor that owns that one path.
///
/// # Panics
///
/// Panics when `path` is not a field path.
#[must_use]
pub fn treatment(path: &str, value: &Value) -> TreatmentEntry {
    read(&json!({"factor": path, "owns": [path], "level": [{"path": path, "value": value}]}))
}

/// The provenance a clean live run measures: the evaluation infrastructure's commit, a clean tree
/// and the sandbox contract.
#[must_use]
pub fn clean_provenance() -> Vec<Value> {
    [
        ("provenance.eval_infra.commit", json!("abc1234")),
        ("provenance.eval_infra.dirty", json!(false)),
        ("provenance.sandbox_contract", json!("candler-container@1")),
    ]
    .into_iter()
    .map(|(path, value)| json!({"path": path, "value": value, "source": {"kind": "experiment_file"}}))
    .collect()
}
