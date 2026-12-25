//! The records the verbs answer with: the job list of `ps`, the experiment listing of `ls`, the
//! report of `diff`, the per-cell rates of `show --rates`, and what `run`, `kill`, `resolve` and
//! `evaluate` did.
//!
//! Each is a standalone document whose `schema` field holds its version marker. It is built from
//! what the core computed, and printed as JSON or rendered as text.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::execution::JobEnd;
use crate::generate::GeneratedSchema;
use crate::primitives::{JobId, RequestId, schema_tag};
use crate::refusal::RefusalRecord;
use crate::values::{ResolvedValue, SourceEntry};

/// The version marker of the job list.
pub const JOB_LIST_SCHEMA: &str = "job-list/1";

/// The version marker of the experiment listing.
pub const EXPERIMENT_LIST_SCHEMA: &str = "experiment-list/1";

/// The version marker of the diff report.
pub const DIFF_REPORT_SCHEMA: &str = "diff-report/1";

/// The version marker of the rates.
pub const RATES_SCHEMA: &str = "rates/1";

/// The version marker of the `show` counts.
pub const SHOW_COUNTS_SCHEMA: &str = "show-counts/1";

/// The version marker of the ingest report.
pub const INGEST_REPORT_SCHEMA: &str = "ingest-report/1";

/// The version marker of the record of a started job.
pub const JOB_STARTED_SCHEMA: &str = "job-started/1";

/// The version marker of the report of `kill`.
pub const KILL_REPORT_SCHEMA: &str = "kill-report/1";

/// The version marker of the report of `resolve`.
pub const RESOLUTION_REPORT_SCHEMA: &str = "resolution-report/1";

/// The version marker of the report of `evaluate`.
pub const EVALUATE_REPORT_SCHEMA: &str = "evaluate-report/1";

/// The wire root schemas this module publishes.
pub(crate) fn roots() -> Vec<GeneratedSchema> {
    vec![
        GeneratedSchema::of::<JobList>("job-list"),
        GeneratedSchema::of::<ExperimentList>("experiment-list"),
        GeneratedSchema::of::<DiffReport>("diff-report"),
        GeneratedSchema::of::<Rates>("rates"),
        GeneratedSchema::of::<ShowCounts>("show-counts"),
        GeneratedSchema::of::<IngestReport>("ingest-report"),
        GeneratedSchema::of::<JobStarted>("job-started"),
        GeneratedSchema::of::<KillReport>("kill-report"),
        GeneratedSchema::of::<ResolutionReport>("resolution-report"),
        GeneratedSchema::of::<EvaluateReport>("evaluate-report"),
    ]
}

schema_tag! {
    /// The constant `schema` field of the job list.
    pub JobListTag = JOB_LIST_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the experiment listing.
    pub ExperimentListTag = EXPERIMENT_LIST_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the diff report.
    pub DiffReportTag = DIFF_REPORT_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the `show` counts.
    pub ShowCountsTag = SHOW_COUNTS_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the ingest report.
    pub IngestReportTag = INGEST_REPORT_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the record of a started job.
    pub JobStartedTag = JOB_STARTED_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the report of `kill`.
    pub KillReportTag = KILL_REPORT_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the report of `resolve`.
    pub ResolutionReportTag = RESOLUTION_REPORT_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the report of `evaluate`.
    pub EvaluateReportTag = EVALUATE_REPORT_SCHEMA
}

schema_tag! {
    /// The constant `schema` field of the rates.
    pub RatesTag = RATES_SCHEMA
}

/// The jobs of a store and the state of each: what `candler ps` prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JobList {
    /// The version marker of the document: always `job-list/1`.
    pub schema: JobListTag,
    /// The root of the store the jobs were read from.
    pub store: String,
    /// One row per job directory, in the order of their names.
    pub jobs: Vec<JobRow>,
}

impl JobList {
    /// A list of `jobs` read from the store at `store`.
    #[must_use]
    pub const fn new(store: String, jobs: Vec<JobRow>) -> Self {
        Self {
            schema: JobListTag,
            store,
            jobs,
        }
    }
}

/// One job of a [`JobList`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JobRow {
    /// The job id, or the directory name when the directory cannot be read.
    pub id: String,
    /// The digest of the job's spec, or `-` when it cannot be read.
    pub spec: String,
    /// `running`, `starting`, `ended (<reason>)`, `unreadable <path>: <detail>` or a `lost: ...`
    /// line.
    pub state: String,
    /// `<runs ended>/<runs started>`, `?` when the event log cannot be read.
    pub progress: String,
    /// What the job runs: `experiment:<12 hex of the experiment digest>`, `suite:<file name>`, or
    /// `-` when the job has no readable spec file.
    pub what: String,
    /// Whether the row reports a failure.
    pub failed: bool,
}

/// The experiment files a project holds and the stored runs each matches: what `candler ls`
/// prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ExperimentList {
    /// The version marker of the document: always `experiment-list/1`.
    pub schema: ExperimentListTag,
    /// The root of the store the runs were counted in; `null` when the root cannot be resolved.
    pub store: Option<String>,
    /// One entry per file found, in the order of their paths.
    pub experiments: Vec<ListedExperiment>,
}

impl ExperimentList {
    /// A listing of `experiments` whose runs were counted in the store at `store`.
    #[must_use]
    pub const fn new(store: Option<String>, experiments: Vec<ListedExperiment>) -> Self {
        Self {
            schema: ExperimentListTag,
            store,
            experiments,
        }
    }
}

/// One file of an [`ExperimentList`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum ListedExperiment {
    /// A file that reads as an experiment.
    Experiment {
        /// The file.
        path: String,
        /// How many cells it declares.
        cells: u64,
        /// How many sealed stored runs match it.
        runs: u64,
    },
    /// A file that is no experiment, or could not be read.
    Skipped {
        /// The file.
        path: String,
        /// Why it was skipped.
        reason: String,
    },
}

/// The comparison of two evaluator versions over the stored outcomes: what `candler diff` prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffReport {
    /// The version marker of the document: always `diff-report/1`.
    pub schema: DiffReportTag,
    /// How many expectations were compared.
    pub compared: u64,
    /// How many of them are unchanged.
    pub unchanged: u64,
    /// How many changes the equivalence file excuses.
    pub excused: u64,
    /// How many changes are not excused.
    pub changed: u64,
    /// Each change that is not excused.
    pub changes: Vec<DiffChange>,
    /// The expectations of one side that the other lacks, with how many rows each.
    pub uncompared: Vec<DiffUncompared>,
    /// The equivalence file the comparison was made with, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub equivalence: Option<DiffEquivalence>,
}

/// One change of a [`DiffReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffChange {
    /// The class of the change, as the core names it.
    pub class: String,
    /// The run the change is in.
    pub run: String,
    /// The expectation that changed.
    pub expectation: String,
    /// The four fields of the base side, `null` when that side has no row.
    pub from: Value,
    /// The four fields of the compared side, `null` when that side has no row.
    pub to: Value,
}

/// An expectation of a [`DiffReport`] that only one side holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffUncompared {
    /// The expectation.
    pub expectation: String,
    /// How many rows it has.
    pub count: u64,
}

/// The equivalence file a [`DiffReport`] was made with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DiffEquivalence {
    /// The digest of the file.
    pub sha256: String,
    /// How many rows it names.
    pub rows: u64,
}

/// The per-cell rates of one evaluator: what `candler show --rates` prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rates {
    /// The version marker of the document: always `rates/1`.
    pub schema: RatesTag,
    /// The gate and quality rates of each cell, by the cell's digest.
    pub cell: BTreeMap<String, CellRate>,
}

impl Rates {
    /// The rates of the cells in `cell`.
    #[must_use]
    pub const fn new(cell: BTreeMap<String, CellRate>) -> Self {
        Self {
            schema: RatesTag,
            cell,
        }
    }
}

/// The rates of one cell in [`Rates`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CellRate {
    /// The rate of the gate expectations, as the core computed it.
    pub gate: Value,
    /// The rate of the quality expectations, as the core computed it.
    pub quality: Value,
}

/// How many current outcomes each evaluator has with each status: what `candler show` prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShowCounts {
    /// The version marker of the document: always `show-counts/1`.
    pub schema: ShowCountsTag,
    /// The counts by evaluator, then by status.
    pub counts: BTreeMap<String, BTreeMap<String, u64>>,
}

/// What one ingested path added to the store: what `candler ingest` prints, one document per
/// results folder, or one for all the raw trace directories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IngestReport {
    /// The version marker of the document: always `ingest-report/1`.
    pub schema: IngestReportTag,
    /// How many runs the ingest holds.
    pub runs: u64,
    /// How many outcome records a results folder held; set for a results folder only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub records: Option<u64>,
    /// How many runs the ingest created; set for raw trace directories only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<u64>,
    /// How many runs the store already held; set for raw trace directories only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing: Option<u64>,
    /// The entries left out and why; set for raw trace directories only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped: Option<Vec<IngestSkipped>>,
}

/// An entry an ingest left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IngestSkipped {
    /// The entry.
    pub path: String,
    /// Why it was left out.
    pub reason: String,
}

/// The job a call started: what `candler run` answers with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct JobStarted {
    /// The version marker of the document: always `job-started/1`.
    pub schema: JobStartedTag,
    /// The id of the job.
    pub job: JobId,
}

impl JobStarted {
    /// The record of the started job `job`.
    #[must_use]
    pub const fn new(job: JobId) -> Self {
        Self {
            schema: JobStartedTag,
            job,
        }
    }
}

/// What became of each job `candler kill` was asked to stop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KillReport {
    /// The version marker of the document: always `kill-report/1`.
    pub schema: KillReportTag,
    /// One row per job, in the order they were taken.
    pub jobs: Vec<KillRow>,
}

impl KillReport {
    /// A report of the rows `jobs`.
    #[must_use]
    pub const fn new(jobs: Vec<KillRow>) -> Self {
        Self {
            schema: KillReportTag,
            jobs,
        }
    }
}

/// One job of a [`KillReport`]. Its `id` is the job id, or the name of a directory under `jobs/`
/// that is no job id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
#[non_exhaustive]
pub enum KillRow {
    /// The job had already ended, and nothing was done.
    LeftAlone {
        /// The job.
        id: String,
        /// How it had ended.
        end: JobEnd,
    },
    /// The job's supervisor was stopped and the job ended.
    Stopped {
        /// The job.
        id: String,
        /// How it ended.
        end: JobEnd,
    },
    /// The job was recovered: its supervisor was gone, or left the job open after the stop.
    Recovered {
        /// The job.
        id: String,
        /// How many containers the recovery destroyed.
        containers: u32,
    },
    /// The job could not be stopped or recovered.
    NotStopped {
        /// The job.
        id: String,
        /// Why.
        reason: String,
    },
}

/// What an experiment resolves to, or why it does not: what `candler resolve` answers with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
#[non_exhaustive]
pub enum ResolutionReport {
    /// Every check passed.
    Resolved {
        /// The version marker of the document: always `resolution-report/1`.
        schema: ResolutionReportTag,
        /// The resolved values, sorted by path. They can reach a cell digest.
        values: Vec<ResolvedValue>,
        /// The resolved operational settings, sorted by path. They never reach a cell digest.
        settings: Vec<ResolvedValue>,
        /// The source of every path of `values` and `settings`, sorted by path.
        sources: Vec<SourceEntry>,
        /// The report of every preflight step that ran, in registration order, as the core
        /// computed it: the `step`, the `derived` path and value pairs, the `origins` of those
        /// that have one, and the `checks`, each with its `name`, `passed` and `explanation`.
        preflight: Vec<Value>,
    },
    /// Some check failed.
    Failed {
        /// The version marker of the document: always `resolution-report/1`.
        schema: ResolutionReportTag,
        /// Every failed check and step.
        failures: Vec<ResolutionFailure>,
    },
}

/// One failure of a [`ResolutionReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ResolutionFailure {
    /// `<step>.<check>` for a check, `<step>.error` for a step that returned an error, or
    /// `plugins.dir_missing`.
    pub id: String,
    /// What was checked and what was found.
    pub explanation: String,
}

/// What an evaluate job graded: what `candler evaluate` answers with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvaluateReport {
    /// The version marker of the document: always `evaluate-report/1`.
    pub schema: EvaluateReportTag,
    /// The id of the job.
    pub job: JobId,
    /// The id of every request sent.
    pub request_ids: Vec<RequestId>,
    /// The number of outcome records per status.
    pub counts: BTreeMap<String, u64>,
    /// The outcome files written.
    pub outcome_files: Vec<String>,
    /// The requests that failed and published no outcome file.
    pub failed_requests: Vec<EvaluateFailure>,
}

/// One failed request of an [`EvaluateReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EvaluateFailure {
    /// The request.
    pub request: RequestId,
    /// Why it failed.
    pub refusal: RefusalRecord,
}
