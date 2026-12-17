//! The fabricated runs and outcome records the analysis guards of both crates share: a [`Spec`]
//! of one run built into its manifest and its [`RunView`], and an outcome record built through
//! [`OutcomeRecord::builder`].
//!
//! This file is one source for every test build that needs it. The core's `test_support` module
//! declares it, and `candler-test-core` includes it by `#[path]` as `fixtures::analysis`. It reaches
//! its helpers as the sibling modules `digest` and `run_spec`, and names the core only as
//! `candler_core::`, which resolves in the core itself through the `extern crate self` line of
//! `lib.rs`.

use candler_schemas::execution::RunManifest;
use candler_schemas::outcome::{Cause, OutcomeRecord, Weight};
use candler_schemas::primitives::{RequestId, RunKey};
use serde_json::{Value, json};

use super::digest::digest_of;
use super::run_spec::{CellSpec, RunSpec, treatments};
use candler_core::analysis::report::RunView;
use candler_core::analysis::tally::RunFacts;

/// The evaluator that grades the fabricated runs.
pub const EVALUATOR: &str = "suite-eval@1.0.0";

/// What one fabricated run holds besides its model.
#[derive(Clone)]
pub struct Spec {
    /// The level of `plan.model`.
    pub model: &'static str,
    /// The replicate of the run key.
    pub replicate: u32,
    /// The integrity block of the manifest.
    pub integrity: Value,
    /// Further `comparable` values, `(path, value)`.
    pub extra: Vec<(&'static str, Value)>,
    /// Further measured values, `(path, value)`.
    pub measured: Vec<(&'static str, Value)>,
    /// Overrides of the clean provenance block; `null` drops the path.
    pub provenance: Vec<(&'static str, Value)>,
    /// Paths of the cell whose value was not recorded.
    pub unrecorded: Vec<&'static str>,
    /// The factors the manifest records.
    pub factors: Vec<&'static str>,
    /// The character the experiment digest is made of.
    pub experiment: char,
    /// The build inputs of the cell.
    pub inputs: Value,
    /// The plug-in environment locks of the cell.
    pub environments: Value,
}

impl Spec {
    /// A valid run of `model` at `replicate` recording the factor `plan.model`.
    #[must_use]
    pub fn new(model: &'static str, replicate: u32) -> Self {
        Self {
            model,
            replicate,
            integrity: json!({"kind": "valid"}),
            extra: Vec::new(),
            measured: Vec::new(),
            provenance: Vec::new(),
            unrecorded: Vec::new(),
            factors: vec!["plan.model"],
            experiment: '0',
            inputs: json!([]),
            environments: json!([]),
        }
    }
}

/// The manifest of one run, whose key carries the cell's real digest. Every run carries the clean
/// provenance block that a verdict needs, unless its spec overrides a part of it.
///
/// # Panics
///
/// Panics when the spec holds a value the manifest cannot be built from.
#[must_use]
pub fn manifest(spec: &Spec) -> RunManifest {
    let mut values: Vec<(&str, Value)> = vec![("plan.model", json!(spec.model))];
    values.extend(
        spec.extra
            .iter()
            .map(|(path, value)| (*path, value.clone())),
    );
    let mut cell = CellSpec::of(&values);
    cell.unrecorded = spec
        .unrecorded
        .iter()
        .map(|path| (*path).to_owned())
        .collect();
    cell.inputs = spec.inputs.as_array().cloned().unwrap_or_default();
    cell.environments = spec.environments.as_array().cloned().unwrap_or_default();
    cell.snapshots = Some(Vec::new());
    let mut block: Vec<(String, Value)> = vec![
        ("eval_infra.commit".to_owned(), json!("abc1234")),
        ("eval_infra.dirty".to_owned(), json!(false)),
        ("sandbox_contract".to_owned(), json!("candler-container@1")),
    ];
    for (key, value) in &spec.provenance {
        block.retain(|(held, _)| held != key);
        if !value.is_null() {
            block.push(((*key).to_owned(), value.clone()));
        }
    }
    let mut measured: Vec<Value> = block
        .into_iter()
        .map(|(key, value)| {
            json!({"path": format!("provenance.{key}"), "value": value, "source": {"kind": "experiment_file"}})
        })
        .collect();
    for (path, value) in &spec.measured {
        measured.push(json!({"path": path, "value": value, "source": {"kind": "experiment_file"}}));
    }
    // One entry for each factor the manifest records, owning that path alone, with the value the
    // cell holds there.
    let record: Vec<Value> = spec
        .factors
        .iter()
        .map(|factor| {
            let level: Vec<Value> = values
                .iter()
                .filter(|(path, _)| path == factor)
                .map(|(path, value)| json!({"path": path, "value": value}))
                .chain(
                    spec.unrecorded
                        .iter()
                        .filter(|path| *path == factor)
                        .map(|path| json!({"path": path})),
                )
                .collect();
            json!({"factor": factor, "owns": [factor], "level": level})
        })
        .collect();
    RunSpec {
        replicate: spec.replicate,
        experiment: digest_of(spec.experiment),
        treatment: treatments(&record),
        measured,
        integrity: spec.integrity.clone(), // BORROW: the run spec owns its integrity
        ..RunSpec::new(cell)
    }
    .manifest()
}

/// The run of `spec` as the report reads it.
///
/// # Panics
///
/// Panics when the spec holds a value the manifest cannot be built from.
#[must_use]
pub fn view(spec: &Spec) -> RunView {
    let manifest = manifest(spec);
    RunView {
        facts: RunFacts::new(manifest.run().clone(), manifest.integrity().clone()),
        manifest,
    }
}

/// One outcome record of `evaluator` on `run`, in the request `request`. `outcome` is the status,
/// the weight as `(num, den)` (absent for the default of the status) and the reason code of a
/// `blocked`, `not_measured` or `not_applicable`.
///
/// # Panics
///
/// Panics when a name, role, status or reason is not one the schema knows.
#[must_use]
pub fn record(
    evaluator: &str,
    run: &RunKey,
    request: &RequestId,
    expectation: &str,
    role: &str,
    outcome: (&str, Option<(u32, u32)>, Option<&str>),
) -> OutcomeRecord {
    let (status, weight, cause) = outcome;
    let mut builder = OutcomeRecord::builder()
        .run(run.clone()) // BORROW: the record owns its key
        .expectation_id(expectation.parse().expect("an expectation id"))
        .role(serde_json::from_value(json!(role)).expect("a role"))
        .evaluator(evaluator.parse().expect("an evaluator"))
        .suite_entry_digest(digest_of('1'))
        .context_digest(digest_of('2'))
        .request_id(request.clone()) // BORROW: the record owns its request id
        .status(serde_json::from_value(json!(status)).expect("a status"));
    if let Some((num, den)) = weight {
        builder = builder.weight(Weight::new(u64::from(num), u64::from(den)).expect("a weight"));
    }
    if let Some(reason) = cause {
        builder = builder.cause(Cause::Reason(reason.parse().expect("a reason code")));
    }
    builder.build().expect("an outcome record")
}
