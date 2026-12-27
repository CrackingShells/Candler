//! What a store says of one run, or of one job: the two records of `inspect`.

use std::collections::BTreeMap;
use std::error::Error;

use candler_schemas::inspect::{
    InspectJob, InspectJobRun, InspectJobTag, InspectOutcome, InspectRun, InspectRunTag, Spent,
};
use candler_schemas::outcome::OutcomeRecord;
use candler_schemas::primitives::{JobId, RunKey};
use serde_json::Value;

use super::spend::spend_of;
use crate::evaluation::selection::select::select;
use crate::jobs::dir::JobDir;
use crate::jobs::lost::state_word;
use crate::store::Store;

/// Why a record could not be read.
// TRAIT_OBJECT: the store, the job directory and the serialiser fail with their own errors
type ReadError = Box<dyn Error + Send + Sync>;

/// The outcome record as `inspect` shows it.
fn outcome_of(record: &OutcomeRecord) -> Result<InspectOutcome, ReadError> {
    let whole = serde_json::to_value(record)?;
    let field = |name: &str| whole.get(name).cloned(); // BORROW: the record owns its copy
    Ok(InspectOutcome {
        evaluator: field("evaluator"),
        expectation: field("expectation_id"),
        role: field("role"),
        status: field("status"),
        value: field("value"),
        weight: field("weight"),
        cause: field("cause"),
        evidence: field("evidence"),
        request: field("request_id"),
    })
}

/// The resolved values of the cell at `root` or below it, by path: the configuration of that
/// family the run was installed with.
fn values_under(whole: &Value, root: &str) -> BTreeMap<String, Value> {
    whole
        .pointer("/comparable/values")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let path = entry.get("path").and_then(Value::as_str)?;
            let value = entry.get("value")?;
            let below = path
                .strip_prefix(root)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
            below.then(|| (path.to_owned(), value.clone())) // BORROW: the record owns its copy
        })
        .collect()
}

/// The record of the run `key`: whether it is sealed and counts, what it was read from, the
/// provenance and the other values it measured, and its outcomes with their evidence.
///
/// # Errors
/// When the manifest or an outcome file cannot be read.
pub(crate) fn run_record(store: &Store, key: &RunKey) -> Result<InspectRun, ReadError> {
    let manifest = store.read_manifest(key)?;
    let whole = serde_json::to_value(&manifest)?;
    let field = |name: &str| whole.get(name).cloned(); // BORROW: the record owns its copy
    let mut provenance = BTreeMap::new();
    let mut measured = BTreeMap::new();
    for entry in whole
        .get("measured")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let (Some(path), Some(value)) = (
            entry.get("path").and_then(Value::as_str),
            entry.get("value"),
        ) else {
            continue;
        };
        let into = if path.starts_with("provenance.") {
            &mut provenance
        } else {
            &mut measured
        };
        into.insert(path.to_owned(), value.clone()); // BORROW: the record owns its copy
    }
    let mut records = store.run_outcomes(key)?;
    records.sort_by(|a, b| {
        a.evaluator()
            .to_string()
            .cmp(&b.evaluator().to_string())
            .then_with(|| {
                a.expectation_id()
                    .to_string()
                    .cmp(&b.expectation_id().to_string())
            })
            .then_with(|| b.request_id().cmp(a.request_id()))
    });
    let outcomes = records
        .iter()
        .map(outcome_of)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(InspectRun {
        schema: InspectRunTag,
        run: key.to_string(),
        sealed: store.layout().done(key).exists(),
        integrity: field("integrity"),
        experiment: field("experiment"),
        job: field("job"),
        started_at: field("started_at"),
        ended_at: field("ended_at"),
        host: field("host"),
        import: field("import"),
        mcp: values_under(&whole, "mcp"),
        instructions: values_under(&whole, "instructions"),
        hooks: values_under(&whole, "hooks"),
        provenance,
        measured,
        outcomes,
    })
}

/// How many current outcomes of `key` have each status.
fn status_counts(store: &Store, key: &RunKey) -> Result<BTreeMap<String, u64>, ReadError> {
    let mut counts: BTreeMap<String, u64> =
        ["pass", "fail", "blocked", "not_measured", "not_applicable"]
            .iter()
            .map(|status| ((*status).to_owned(), 0)) // BORROW: the map owns its keys
            .collect();
    let selection = select(store.run_outcomes(key)?);
    for record in selection.current() {
        let status = serde_json::to_value(record.status())?;
        if let Some(count) = status.as_str().and_then(|text| counts.get_mut(text)) {
            *count = count.saturating_add(1);
        }
    }
    Ok(counts)
}

/// The record of the job `id`: its state and the runs whose manifest names it. It reads every
/// manifest of the store.
///
/// # Errors
/// When the job record, the runs or their outcomes cannot be read.
pub(crate) fn job_record(store: &Store, id: &JobId) -> Result<InspectJob, ReadError> {
    let dir = JobDir::open(store.layout(), id)?;
    let record = dir.record()?;
    let state = state_word(&dir)?;
    let mut runs = Vec::new();
    let mut sealed = Vec::new();
    for entry in store.runs()? {
        // EXPLICIT: a run whose manifest cannot be read names no job
        let Ok(manifest) = store.read_manifest(&entry.key) else {
            continue;
        };
        if manifest.job() != Some(id) {
            continue;
        }
        let integrity = serde_json::to_value(manifest.integrity())?;
        runs.push(InspectJobRun {
            key: entry.key.to_string(),
            integrity,
            outcomes: status_counts(store, &entry.key)?,
        });
        if entry.done {
            sealed.push(manifest);
        }
    }
    let spend = spend_of(sealed.iter());
    Ok(InspectJob {
        schema: InspectJobTag,
        id: record.id().to_string(),
        state,
        runs,
        spent: Spent {
            cost_usd: spend.cost_usd,
            runs_counted: spend.runs_counted,
            runs_without_total: spend.runs_without_total,
        },
    })
}
