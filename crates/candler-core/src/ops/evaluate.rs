//! `evaluate`: grades stored runs in a job of its own.
//!
//! [`prepare`] makes every check and builds every plug-in environment, so that everything that can
//! be refused is refused before a job exists. [`start`] writes the job's directory and starts its
//! supervisor, which outlives the call. The job is waited for with [`super::wait::wait`] and
//! stopped with [`super::kill::kill`].

use std::path::Path;
use std::sync::Arc;

use candler_schemas::listing::JobStarted;
use candler_schemas::primitives::JobId;

use super::context::Context;
use super::error::OpError;
use super::refusal::OpRefusal;
use crate::evaluation::engine::{EvaluateError, RunSelection};
use crate::evaluation::registry::{
    Registry, default_env_root, discover_manifests, register_evaluation_steps,
};
use crate::jobs::dir::JobDir;
use crate::jobs::events::{JobEvents, Progress, TailPos};
use crate::jobs::model::{EvaluateSpec, JobSpecFile};
use crate::jobs::runtime::launch::{SupervisorEnv, launch, spec_digest};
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
/// # Errors
/// [`OpError::Failed`] when the job's directory cannot be made or its supervisor does not start,
/// and [`OpError::Runtime`] when the task that starts it is lost.
pub async fn start(context: &Context, prepared: PreparedEvaluation) -> Result<JobStarted, OpError> {
    let PreparedEvaluation { store, spec } = prepared;
    let env = SupervisorEnv::Inherited;
    let (_, started) = launch(VERB, context, &store, &spec, env).await?;
    Ok(JobStarted::new(started.job))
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
