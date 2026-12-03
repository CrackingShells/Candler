//! The orchestration of a job's runs: scheduling, caps and teardown.
//!
//! A job plans its runs under the experiment lock, starts its gateway on networks of its own,
//! runs the plans under the parallel cap and the machine's slots, stops runs in flight when a job
//! cap is crossed, and destroys what it made through the container guard on every path.

pub mod caps;
pub mod config;
pub mod controls;
pub mod schedule;
pub mod servers;
pub mod session;
pub mod teardown;

use std::collections::BTreeMap;
use std::sync::Arc;

use candler_schemas::execution::JobEnd;
use futures::future::BoxFuture;

use self::config::check_config;
use self::schedule::Scheduler;
use self::servers::check_servers;
use self::session::{
    DockerHost, EnvSecrets, JobHost, JobSession, OrchestrateError, cells_of, image_of,
    record_packages,
};
use crate::isolation::model::{ImageId, ImageRef, SweepScope};
use crate::jobs::model::{JobControl, JobOutcome, JobSpec};
use crate::refusal::record_of;
use crate::runner::plan::{Force, Levels, PlanCtx, PlanMode, experiment_of, plan_runs};
use crate::runner::{JobMeter, Runtime};

/// Runs the runs of `spec` under `rt` on the machine's docker and says how the job ended.
pub fn orchestrate(rt: Runtime, spec: JobSpec, ctl: JobControl) -> BoxFuture<'static, JobOutcome> {
    orchestrate_with(rt, spec, ctl, Arc::new(DockerHost::default()))
}

/// Runs the runs of `spec` under `rt` on `host` and says how the job ended.
pub fn orchestrate_with(
    rt: Runtime,
    spec: JobSpec,
    ctl: JobControl,
    // TRAIT_OBJECT: the host is docker, or a fake in tests
    host: Arc<dyn JobHost>,
) -> BoxFuture<'static, JobOutcome> {
    Box::pin(run_job(rt, spec, ctl, host))
}

/// The outcome of a job that never started a run: it ended `failed` and carries the record of
/// `error`, which the supervisor writes to the job's `refusal.json` before `job.ended`. One line
/// on the supervisor's stderr, its log, names why the job could not start for a human. Errors name
/// a secret, never its value.
fn refused(what: &str, error: &(dyn std::error::Error + 'static)) -> JobOutcome {
    #[expect(clippy::print_stderr, reason = "the supervisor's stderr is its log")]
    {
        eprintln!("orchestrate: {what}: {error}");
    }
    JobOutcome {
        end: JobEnd::Failed,
        runs: Vec::new(),
        refusal: Some(record_of(error)),
    }
}

/// Runs the session controls once when a cell of the job is a session, and gives each session
/// cell the record it relies on. A job without a session cell never reads or runs a control.
///
/// # Errors
/// [`OrchestrateError::Controls`] when the controls do not pass or cannot run.
pub async fn gate_controls(
    rt: &mut Runtime,
    spec: &JobSpec,
    // TRAIT_OBJECT: the host is the process's own host, or a fake in tests
    host: &dyn JobHost,
    ctl: &JobControl,
) -> Result<(), OrchestrateError> {
    if !rt
        .cells
        .values()
        .any(|cell| controls::is_session(&cell.comparable))
    {
        return Ok(());
    }
    let runner = host
        .controls()
        .map_err(|reason| OrchestrateError::Controls {
            harness: "the harness".to_owned(), // BORROW: the error owns its text
            control: "setup".to_owned(),       // BORROW: the error owns its text
            reason,
        })?;
    let control = controls::ensure(rt, spec, &*runner, ctl).await?;
    let cells = std::mem::take(&mut rt.cells);
    rt.cells = cells
        .into_iter()
        .map(|(id, cell)| {
            if controls::is_session(&cell.comparable) {
                // BORROW: the session cell is rebuilt with the record it relies on
                (id, Arc::new((*cell).clone().with_control(control.clone())))
            } else {
                (id, cell)
            }
        })
        .collect();
    Ok(())
}

/// Plans, opens the session, runs the plans and closes the session.
async fn run_job(
    mut rt: Runtime,
    spec: JobSpec,
    ctl: JobControl,
    // TRAIT_OBJECT: the host is the process's own host, or a fake in tests
    host: Arc<dyn JobHost>,
) -> JobOutcome {
    let secrets = EnvSecrets::new(spec.experiment.secrets());
    // the supervisor pins each source again: it stages only the tree the plan pinned
    if let Err(error) = spec
        .references
        .repin(spec.level_resolutions(), &rt.pins)
        .await
    {
        return refused("a reference changed since the job was planned", &error);
    }
    let levels =
        || Levels::from(spec.level_resolutions()).with_references(&spec.references, &rt.pins);
    let fresh = match experiment_of(&spec.experiment, levels()) {
        Ok(fresh) => fresh,
        Err(error) => return refused("the experiment cannot be identified", &error),
    };
    let ctx = PlanCtx {
        store: rt.store.clone(), // BORROW: the context owns its handle on the store
        experiment_lock: rt.store.layout().experiment_lock(&fresh),
        secrets_present: secrets.present(),
        driver: Some(Arc::clone(&rt.driver)),
        // The spec keeps the files the inputs mount, not the names of the inputs, so a refusal
        // quotes the path.
        input_targets: spec
            .inputs
            .iter()
            .map(|input| (input.path.clone(), input.path.clone())) // BORROW: the context owns its texts
            .collect(),
    };
    let force = if spec.force { Force::Yes } else { Force::No };
    let outcome = match plan_runs(&ctx, &spec.experiment, levels(), force, PlanMode::Hold) {
        Ok(outcome) => outcome,
        Err(error) => return refused("the plan was refused", &error),
    };
    let mut names: Vec<String> = spec
        .level_resolutions()
        .iter()
        .flat_map(record_packages)
        .collect();
    names.sort();
    names.dedup();
    let mut packages = BTreeMap::new();
    if !names.is_empty() {
        // EXPLICIT: the loop fills `packages` and skips images it already holds; .map() would hide the state update
        for comparable in outcome.fresh.values() {
            let Some(id) = image_of(comparable) else {
                continue;
            };
            if packages.contains_key(&id) {
                continue;
            }
            // BORROW: the image reference owns the id it names
            let image = ImageRef {
                id: ImageId(id.clone()),
                harness_version: None,
            };
            if let Some(readings) = host.packages(&rt, &image, &names).await {
                packages.insert(id, readings);
            }
        }
    }
    let cells = match cells_of(&spec, &outcome, &secrets.present(), &packages) {
        Ok(cells) => cells,
        Err(error) => return refused("the cells cannot be built", &error),
    };
    rt.cells = cells;
    if let Err(error) = gate_controls(&mut rt, &spec, &*host, &ctl).await {
        return refused("session mode is refused", &error);
    }
    let session =
        match JobSession::open(&mut rt, &spec, &outcome.experiment, &*host, &secrets).await {
            Ok(session) => session,
            Err(error) => return refused("the job's session cannot be opened", &error),
        };
    if let Err(error) = check_servers(&rt, &outcome.plans).await {
        let _report = session.close(&SweepScope::CurrentJob).await;
        return refused("a declared server does not start", &error);
    }
    if let Err(error) = check_config(&mut rt, &outcome.plans).await {
        let _report = session.close(&SweepScope::CurrentJob).await;
        return refused("the harness rejects the files installed for it", &error);
    }
    let _lock = outcome.lock;
    let scheduler = Scheduler::with_clock(
        Arc::new(rt),
        spec.budget.clone(), // BORROW: the scheduler owns the job's caps
        Arc::new(JobMeter::new()),
        host.clock(),
    );
    let schedule = scheduler.run(outcome.plans, ctl.cancel.subscribe()).await;
    // the report names what stayed behind; the job's end stays what its runs said
    let _report = session.close(&SweepScope::CurrentJob).await;
    JobOutcome {
        end: schedule.end,
        runs: schedule.runs,
        refusal: None,
    }
}
