//! Run manifests built over [`RunManifest::builder`]: the caller chooses the cell's values and the
//! run's coordinates, and the schema crate computes the cell digest, sorts the lists and checks that
//! the sources cover the values.

use candler_schemas::execution::{
    Comparable, DigestRef, EnvironmentRef, HarnessIdentity, Integrity, RunManifest, SecretPresence,
    TreatmentEntry,
};
use candler_schemas::primitives::{Digest, JobId, Name, RunKey};
use candler_schemas::values::{JsonValue, MeasuredValue, ResolvedValue, SourceEntry};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::fixtures::ids::digest_text;

/// What one cell holds: the values of its fields and its harness, inputs, environments and
/// snapshots, the parts the cell digest hashes.
#[derive(Debug, Clone)]
pub struct CellSpec {
    /// The recorded values, as `(field path, value)`.
    pub values: Vec<(String, Value)>,
    /// The harness's name and version.
    pub harness: (String, String),
    /// The paths the cell holds without a value, which the run did not record.
    pub unrecorded: Vec<String>,
    /// The input digests, as `{"kind": .., "digest": ..}`.
    pub inputs: Vec<Value>,
    /// The plug-in environments, as `{"plugin": .., "lock_digest": ..}`.
    pub environments: Vec<Value>,
    /// The catalog digests an imported run recorded, when the cell carries a `snapshots` key.
    pub snapshots: Option<Vec<Value>>,
}

impl CellSpec {
    /// A cell of `values` under the harness `h` at `1.0.0`, with no input, environment or snapshot.
    #[must_use]
    pub fn of(values: &[(&str, Value)]) -> Self {
        Self {
            values: values
                .iter()
                .map(|(path, value)| ((*path).to_owned(), value.clone())) // BORROW: the spec owns its values
                .collect(),
            harness: ("h".to_owned(), "1.0.0".to_owned()), // BORROW: the spec owns its harness
            unrecorded: Vec::new(),
            inputs: Vec::new(),
            environments: Vec::new(),
            snapshots: None,
        }
    }

    /// The cell, built by [`Comparable::builder`].
    ///
    /// # Panics
    ///
    /// Panics with the spec when a path, a value or a list entry is not what the schema accepts.
    #[must_use]
    pub fn comparable(&self) -> Comparable {
        let (name, version) = &self.harness;
        let mut builder = Comparable::builder().harness(HarnessIdentity::new(
            name.parse::<Name>().expect("a harness name"),
            version.parse().expect("a harness version"),
        ));
        for (path, value) in &self.values {
            builder = builder.value(ResolvedValue::recorded(
                path.parse()
                    .unwrap_or_else(|e| panic!("field path {path:?}: {e}")),
                JsonValue::new(value.clone()) // BORROW: the builder owns the value
                    .unwrap_or_else(|e| panic!("value of {path:?}: {e}")),
            ));
        }
        for path in &self.unrecorded {
            builder = builder.value(ResolvedValue::unrecorded(
                path.parse()
                    .unwrap_or_else(|e| panic!("field path {path:?}: {e}")),
            ));
        }
        for input in &self.inputs {
            builder = builder.input(read::<DigestRef>(input));
        }
        for environment in &self.environments {
            builder = builder.environment(read::<EnvironmentRef>(environment));
        }
        if let Some(snapshots) = &self.snapshots {
            builder = builder.snapshots(snapshots.iter().map(read::<DigestRef>).collect());
        }
        builder
            .build()
            .unwrap_or_else(|e| panic!("cell {self:?}: {e}"))
    }
}

/// One run of a cell: its coordinates and everything else a manifest records.
#[derive(Debug, Clone)]
pub struct RunSpec {
    /// The cell the run belongs to.
    pub cell: CellSpec,
    /// A cell already built, as a planner gives it, which replaces `cell` when set.
    pub comparable: Option<Comparable>,
    /// The replicate, from 1.
    pub replicate: u32,
    /// The attempt, from 1.
    pub attempt: u32,
    /// The digest of the experiment file.
    pub experiment: Digest,
    /// What the run received of each factor.
    pub treatment: Vec<TreatmentEntry>,
    /// The secrets the run needed, as `(name, present)`.
    pub secrets: Vec<(String, bool)>,
    /// The values measured, as `{"path", "value", "source"}`.
    pub measured: Vec<Value>,
    /// The integrity, as `{"kind": "valid"}` or an invalid one.
    pub integrity: Value,
    /// The job that ran it, when there is one.
    pub job: Option<JobId>,
    /// The host it ran on, when it names one.
    pub host: Option<String>,
    /// The kind of source of a path, where it is not `experiment_file`: `(path, kind)`.
    pub kinds: Vec<(String, String)>,
}

impl RunSpec {
    /// Replicate 1, attempt 1 of `cell`: valid, of the experiment `0…0`, with no treatment, secret
    /// or measure.
    ///
    /// # Panics
    ///
    /// Never in practice: the experiment digest is a literal.
    #[must_use]
    pub fn new(cell: CellSpec) -> Self {
        Self {
            cell,
            comparable: None,
            replicate: 1,
            attempt: 1,
            experiment: digest_text('0').parse().expect("a digest"),
            treatment: Vec::new(),
            secrets: Vec::new(),
            measured: Vec::new(),
            integrity: json!({"kind": "valid"}),
            job: None,
            host: None,
            kinds: Vec::new(),
        }
    }

    /// The manifest of the run: one `experiment_file` source for each value and for each typed
    /// root the cell holds, and a run key that carries the cell's digest.
    ///
    /// # Panics
    ///
    /// Panics with the spec when the cell or a part of the run is not what the schema accepts, or
    /// when the sources do not cover the cell.
    #[must_use]
    pub fn manifest(&self) -> RunManifest {
        let comparable = self
            .comparable
            .clone() // BORROW: the manifest owns its cell
            .unwrap_or_else(|| self.cell.comparable());
        let key = RunKey::new(comparable.digest(), self.replicate, self.attempt)
            .unwrap_or_else(|e| panic!("run key of {self:?}: {e}"));
        // One source for each value and for each typed root the cell holds.
        let mut paths: Vec<(String, &str)> = comparable
            .values()
            .iter()
            .map(|value| {
                let kind = if value.value().is_some() {
                    "experiment_file"
                } else {
                    "unrecorded"
                };
                (value.path().to_string(), kind)
            })
            .collect();
        paths.push(("harness".to_owned(), "experiment_file"));
        for (root, held) in [
            ("inputs", !comparable.inputs().is_empty()),
            ("environments", !comparable.environments().is_empty()),
            ("snapshots", !comparable.snapshots().is_empty()),
        ] {
            if held {
                paths.push((root.to_owned(), "experiment_file"));
            }
        }
        let mut builder = RunManifest::builder()
            .run(key)
            .experiment(self.experiment.clone()) // BORROW: the builder owns the digest
            .comparable(comparable)
            .integrity(read::<Integrity>(&self.integrity));
        for (path, kind) in paths {
            let kind = self
                .kinds
                .iter()
                .find(|(named, _)| *named == path)
                .map_or(kind, |(_, set)| set.as_str());
            builder = builder.source(read::<SourceEntry>(
                &json!({"path": path, "source": {"kind": kind}}),
            ));
        }
        for entry in &self.treatment {
            builder = builder.treatment(entry.clone()); // BORROW: the builder owns the entry
        }
        for (name, present) in &self.secrets {
            builder = builder.secret(SecretPresence::new(
                name.parse()
                    .unwrap_or_else(|e| panic!("secret name {name:?}: {e}")),
                *present,
            ));
        }
        for entry in &self.measured {
            builder = builder.measured(read::<MeasuredValue>(entry));
        }
        if let Some(job) = &self.job {
            builder = builder.job(job.clone()); // BORROW: the builder owns the id
        }
        if let Some(host) = &self.host {
            builder = builder.host(host.clone()); // BORROW: the builder owns the host
        }
        builder
            .build()
            .unwrap_or_else(|e| panic!("manifest of {self:?}: {e}"))
    }
}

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

/// The treatment entries written as JSON, `{"factor", "owns", "level"}` each.
///
/// # Panics
///
/// Panics when an entry is not a treatment entry.
#[must_use]
pub fn treatments(entries: &[Value]) -> Vec<TreatmentEntry> {
    entries.iter().map(read).collect()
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

/// A schema value read from its JSON form.
fn read<T: DeserializeOwned>(value: &Value) -> T {
    serde_json::from_value(value.clone()) // BORROW: the reader consumes its own copy
        .unwrap_or_else(|e| panic!("{value}: {e}"))
}
