//! `run`: resolves an experiment, plans its runs and starts the job's supervisor.
//!
//! The operation works in the foreground up to the point where nothing can be refused any more: it
//! reads the experiment file, resolves it through the preflight steps, plans the runs without
//! taking the experiment lock, and writes the job's directory. It then starts the detached
//! supervisor, [`Context::supervisor_exe`], and answers with the job's id. The supervisor
//! outlives the call: the operation waits only until the supervisor holds the job's lock, never
//! for the job, and reaps its handle when the supervisor exits first. When the supervisor does
//! not start, the operation fails and removes nothing: a supervisor that is only late is left to
//! run, and listing the jobs shows what became of it.
//!
//! The only paths read relative to the working directory are the experiment file, the treatment
//! source an override names, and the project configuration found from it. Jobs are registered
//! only through [`crate::resolve::preflight::Resolver::register`]; no `environments[]` is written.

use std::sync::Arc;

use candler_schemas::listing::JobStarted;

use super::context::Context;
use super::error::OpError;
use crate::experiment::inputs::resolve_inputs;
use crate::experiment::request::{
    ExperimentRequest, plan_job, request_settings, requested_harness, with_declared_inputs,
};
use crate::jobs::runtime::launch::{SupervisorEnv, launch};
use crate::resolve::foreground::foreground;
use crate::resolve::steps::ground_truth::GroundTruth;
use crate::runner::references::resolve_each;
use crate::store::Store;

/// The verb the failures name.
const VERB: &str = "run";

/// Starts the job of the experiment of `request`. The store is made if it is not there. `force`
/// accepts the differences the plan finds against the stored runs. The supervisor is given the
/// secrets the experiment declares and a fixed set of the caller's variables, and no other.
///
/// ```no_run
/// use candler_core::experiment::request::ExperimentRequest;
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::run::run;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let request = ExperimentRequest {
///     experiment: "experiments/first.toml".into(),
///     overrides: Vec::new(),
/// };
/// let force = false;
/// let started = run(context, &request, force).await?;
/// println!("{}", started.job);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] when the experiment cannot be resolved or planned, [`OpError::Failed`]
/// when the configuration, docker, the store or the supervisor fails, and [`OpError::Runtime`]
/// when the task that starts the supervisor is lost.
pub async fn run(
    context: &Context,
    request: &ExperimentRequest,
    force: bool,
) -> Result<JobStarted, OpError> {
    let (file, experiment_dir) = request.read(&context.cwd)?;
    let config = context.config(VERB)?;
    let root = context.store_root_from(VERB, &config).await?;
    let store = Store::init(&root).map_err(|e| OpError::failed(VERB, e))?;
    let settings = request_settings(
        VERB,
        &file,
        experiment_dir.as_path(),
        &request.overrides,
        &context.cwd,
    )?;
    let declared = resolve_inputs(&store, file.inputs(), experiment_dir.as_path())
        .map_err(OpError::refused_by)?;
    let input = with_declared_inputs(VERB, settings, &declared)?;
    let driver = context
        .harnesses
        .driver(&requested_harness(&input)?)
        .map_err(OpError::refused_by)?;
    let truth = GroundTruth::from_inputs(declared.files.as_slice()); // BORROW: explicit .as_slice()
    let services = foreground(VERB, Arc::clone(&config), &root, &driver, truth)?;
    services.ensure_sidecar(VERB).await?;
    let resolved = resolve_each(&file, experiment_dir.as_path(), &services.resolver, &input)
        .await
        .map_err(OpError::refused_by)?;
    let spec = plan_job(
        &store,
        &file,
        resolved,
        &services.pins,
        force,
        declared,
        &driver,
    )?;
    let env = SupervisorEnv::Declared(file.secrets());
    let (_, started) = launch(VERB, context, store.layout(), &spec, env).await?;
    Ok(JobStarted::new(started.job))
}
