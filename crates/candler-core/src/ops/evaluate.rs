//! `evaluate`: grades stored runs in a job of its own.
//!
//! [`prepare`] makes every check and builds every plug-in environment, so that everything that can
//! be refused is refused before a job exists. [`start`] writes the job's directory and starts its
//! supervisor, which outlives the call. The job is waited for with [`super::wait::wait`] and
//! stopped with [`super::kill::kill`], and [`report`] then reads what it did.

use std::path::Path;
use std::sync::Arc;

use candler_schemas::execution::JobEnd;
use candler_schemas::listing::{EVALUATE_REPORT_SCHEMA, EvaluateReport, JobStarted};
use candler_schemas::primitives::JobId;
use candler_schemas::refusal::RefusalRecord;
use serde_json::{Map, Value};

use super::context::{Context, Outcome};
use super::error::OpError;
use super::refusal::OpRefusal;
use crate::evaluation::engine::{EvaluateError, RunSelection};
use crate::evaluation::registry::{
    Registry, default_env_root, discover_manifests, register_evaluation_steps,
};
use crate::jobs::dir::JobDir;
use crate::jobs::events::{JobEvents, Progress, TailPos};
use crate::jobs::follow::Waited;
use crate::jobs::model::{EvaluateSpec, JobSpecFile};
use crate::jobs::runtime::evaluate::REPORT_FILE;
use crate::jobs::runtime::launch::{SupervisorEnv, launch, spec_digest};
use crate::jobs::runtime::refusal::REFUSAL_FILE;
use crate::resolve::preflight::Resolver;
use crate::resolve::store_root::{resolve_with_store, resolved_root};
use crate::store::Store;
use crate::store::layout::StoreLayout;
use crate::supervise::Supervisor;

/// The verb the failures name.
const VERB: &str = "evaluate";

/// An evaluation that has passed every check and has no job yet: what [`start`] starts.
#[derive(Debug)]
pub struct PreparedEvaluation {
    store: StoreLayout,
    spec: JobSpecFile,
}

/// Checks the evaluation of the suite file `suite` and builds the environments of the plug-ins the
/// project's `candler.toml` lists. It grades the runs the job `job` started when one is named,
/// else the runs whose keys match the glob `runs` when one is given, else the runs with no
/// complete outcome set. A `job` wins over `runs`. No job is made.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::evaluate::{prepare, start};
/// use std::path::Path;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let (job, runs) = (None, None);
/// let prepared = prepare(context, Path::new("suites/first.toml"), job, runs).await?;
/// let started = start(context, prepared).await?;
/// println!("{}", started.job);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] when no plug-in directory is configured, no evaluator slot exists or no
/// store is named, [`OpError::Refused`] when the job named by `job` started no run, and
/// [`OpError::Failed`] when the configuration, the suite, the plug-ins, the preflight, the store
/// or that job cannot be read or built.
pub async fn prepare(
    context: &Context,
    suite: &Path,
    job: Option<&JobId>,
    runs: Option<&str>,
) -> Result<PreparedEvaluation, OpError> {
    let config = context.config(VERB)?;
    let plugin_dirs = config
        .project
        .as_ref()
        .map(|project| project.plugin_dirs.clone()) // BORROW: the spec owns its directories
        .unwrap_or_default();
    if plugin_dirs.is_empty() {
        return Err(OpError::refused_by(OpRefusal::NoPluginDirs));
    }
    if config.user.slots_evaluators == Some(0) {
        return Err(OpError::refused_by(OpRefusal::NoEvaluatorSlots));
    }
    let suite = context.cwd.join(suite);
    let suite_bytes = std::fs::read(&suite).map_err(|source| {
        OpError::failed(
            VERB,
            EvaluateError::Io {
                op: "read the suite",
                path: suite.clone(), // BORROW: the error owns the path
                source,
            },
        )
    })?;
    let manifests = discover_manifests(plugin_dirs.as_slice()) // BORROW: explicit .as_slice()
        .map_err(|e| OpError::failed(VERB, e))?;
    let registry = Registry::load(manifests.as_slice()) // BORROW: explicit .as_slice()
        .map_err(|e| OpError::failed(VERB, e))?;
    let env_root = default_env_root(&config).map_err(|e| OpError::failed(VERB, e))?;
    // TRAIT_OBJECT: the supervisor takes any sink
    let supervisor = Arc::new(Supervisor::new(Arc::clone(&context.sink)));
    let resolver = register_evaluation_steps(
        Resolver::new(Arc::clone(&config)),
        &registry,
        env_root.as_path(), // BORROW: explicit .as_path()
        &supervisor,
    )
    .map_err(|e| OpError::failed(VERB, e))?;
    let resolution = resolve_with_store(context.store.as_deref(), &config, &resolver)
        .await
        .map_err(|e| OpError::failed(VERB, e))?;
    let root = resolved_root(&resolution).map_err(OpError::refused_by)?;
    let store = Store::open(root.as_path()).map_err(|e| OpError::failed(VERB, e))?; // BORROW: explicit .as_path()

    let selection = match (job, runs) {
        (Some(job), _) => runs_of_job(store.layout(), job)?,
        (None, Some(glob)) => RunSelection::Glob(glob.to_owned()), // BORROW: the spec owns its glob
        (None, None) => RunSelection::Pending,
    };
    let spec = EvaluateSpec {
        suite_digest: spec_digest(suite_bytes.as_slice()).map_err(|e| OpError::failed(VERB, e))?, // BORROW: explicit .as_slice()
        suite,
        plugin_dirs,
        env_root,
        selection,
        request_deadline_secs: None,
    };
    Ok(PreparedEvaluation {
        store: store.layout().clone(), // BORROW: the value owns its layout
        spec: JobSpecFile::Evaluate(spec),
    })
}

/// Starts the job of `prepared`, whose supervisor is given the caller's whole environment, so that
/// the evaluators inherit it.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::evaluate::{PreparedEvaluation, start};
/// # async fn example(context: &Context, prepared: PreparedEvaluation) -> Result<(), Box<dyn std::error::Error>> {
/// let started = start(context, prepared).await?;
/// println!("{}", started.job);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Failed`] when the job's directory cannot be made or its supervisor does not start,
/// and [`OpError::Runtime`] when the task that starts it is lost.
pub async fn start(context: &Context, prepared: PreparedEvaluation) -> Result<JobStarted, OpError> {
    let PreparedEvaluation { store, spec } = prepared;
    let env = SupervisorEnv::Inherited;
    let (_, started) = launch(VERB, context, &store, &spec, env).await?;
    Ok(JobStarted::new(started.job))
}

/// The report of the job `id` that ended as `waited` says. A report in which requests failed
/// comes with the failure that counts them.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::evaluate::report;
/// use candler_core::ops::wait::wait;
/// use candler_schemas::primitives::JobId;
/// # async fn example(context: &Context, job: &JobId) -> Result<(), Box<dyn std::error::Error>> {
/// let waited = wait(context, job).await?;
/// let outcome = report(context, job, waited).await?;
/// println!("{}", outcome.record.job);
/// // what failed comes beside the record of what was done
/// if let Some(error) = outcome.error {
///     return Err(error.into());
/// }
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// The errors of [`Context::store_root`]; [`OpError::Runtime`] when the job was killed;
/// [`OpError::JobFailed`] when it failed and recorded why; and [`OpError::Failed`] when it ended
/// without a report and recorded nothing, with the end of its log, or when the job or its report
/// cannot be read.
pub async fn report(
    context: &Context,
    id: &JobId,
    waited: Waited,
) -> Result<Outcome<EvaluateReport>, OpError> {
    let root = context.store_root(VERB).await?;
    let dir = JobDir::open(&StoreLayout::new(&root), id).map_err(|e| OpError::failed(VERB, e))?;
    match waited.end {
        JobEnd::Completed => completed(&dir, id),
        JobEnd::Killed => Err(OpError::Runtime {
            detail: "`evaluate` was killed".to_owned(), // BORROW: the error owns its text
        }),
        JobEnd::Failed | JobEnd::BudgetStop | _ => Err(job_failure(&dir, id, waited.recovered)),
    }
}

/// The record of the report the completed job `id` wrote in `dir`, which holds neither the
/// record's marker nor the job's id.
fn completed(dir: &JobDir, id: &JobId) -> Result<Outcome<EvaluateReport>, OpError> {
    let text = std::fs::read_to_string(dir.path().join(REPORT_FILE)).map_err(|error| {
        failed_with(format!(
            "the job completed without a readable report: {error}"
        ))
    })?;
    let mut document: Map<String, Value> = serde_json::from_str(text.as_str()) // BORROW: explicit .as_str()
        .map_err(|e| OpError::failed(VERB, e))?;
    document.insert("schema".to_owned(), EVALUATE_REPORT_SCHEMA.into()); // BORROW: the map owns its keys
    document.insert("job".to_owned(), id.to_string().into()); // BORROW: the map owns its keys
    let record: EvaluateReport =
        serde_json::from_value(Value::Object(document)).map_err(|e| OpError::failed(VERB, e))?;
    let count = record.failed_requests.len();
    let error = (count > 0).then(|| OpError::Runtime {
        detail: format!("`evaluate`: {count} request(s) failed"),
    });
    Ok(Outcome { record, error })
}

/// The error of a job that ended without a report: the job's recorded refusal when it left one,
/// else the text alone.
fn job_failure(dir: &JobDir, id: &JobId, recovered: Option<u32>) -> OpError {
    let lines = dir.log_lines();
    let text = recovered.map_or_else(
        || {
            let tail = lines.as_deref().unwrap_or("its supervisor.log is empty");
            format!("job {id} ended without a report: {tail}")
        },
        |processes| {
            let lost = format!(
                "job {id} ended without a report: it was lost, its supervisor died; recovery stopped {processes} process(es) and ended it failed"
            );
            lines
                .as_ref()
                .map_or_else(|| lost.clone(), |lines| format!("{lost}; {lines}")) // BORROW: both arms own the text
        },
    );
    let record = std::fs::read(dir.path().join(REFUSAL_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<RefusalRecord>(bytes.as_slice()).ok()); // BORROW: explicit .as_slice()
    match record {
        Some(record) => OpError::job_failed(record, text),
        None => failed_with(text),
    }
}

/// A failure of the verb that has no error type of its own, described by `detail`.
fn failed_with(detail: String) -> OpError {
    OpError::Failed {
        verb: VERB,
        source: detail.into(),
    }
}

/// The runs the job `id` started, from its event log, as the selection of keys.
fn runs_of_job(layout: &StoreLayout, id: &JobId) -> Result<RunSelection, OpError> {
    let dir = JobDir::open(layout, id).map_err(|e| OpError::failed(VERB, e))?;
    let tail = JobEvents::open(&dir)
        .and_then(|events| events.tail(TailPos(0)))
        .map_err(|e| OpError::failed(VERB, e))?;
    let mut progress = Progress::default();
    progress.extend(&tail.events);
    if progress.started().is_empty() {
        return Err(OpError::Refused {
            reason: format!("job {id} started no run, so there is nothing to grade"),
        });
    }
    Ok(RunSelection::Keys(
        progress.started().iter().cloned().collect(), // BORROW: the selection owns its keys
    ))
}
