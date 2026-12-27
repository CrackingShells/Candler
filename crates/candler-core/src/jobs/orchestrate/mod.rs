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
use crate::isolation::assets::build_contexts;
use crate::isolation::model::{ImageId, ImageRef, SweepScope};
use crate::jobs::model::{JobControl, JobOutcome, JobSpec};
use crate::jobs::orchestrate::controls::ControlContexts;
use crate::ops::error::OpError;
use crate::refusal::record_of;
use crate::resolve::config::{ConfigEnv, UserConfig};
use crate::runner::plan::{Force, Levels, PlanCtx, PlanMode, experiment_of, plan_runs};
use crate::runner::references::repin;
use crate::runner::{JobMeter, Runtime};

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

/// The build contexts the session controls of the job's harness need, or why they cannot be had.
fn control_contexts(rt: &Runtime) -> Result<ControlContexts, String> {
    let base = rt.driver.base_image();
    let assets = build_contexts(rt.store().layout().root(), base.context)
        .map_err(|e| OpError::failed("run", e).to_string())?;
    Ok(ControlContexts {
        base: assets.images.base_context,
        base_build_args: base.build_args,
        fakemodel: assets.fakemodel,
        gateway: assets.gateway,
    })
}

/// The orchestration of a run job on this machine's docker, with the build contexts the session
/// controls need. A machine whose contexts cannot be had gets a host without controls, which
/// refuses a job that has a session cell and says why.
pub(crate) fn orchestrate_here(
    rt: Runtime,
    spec: JobSpec,
    ctl: JobControl,
) -> BoxFuture<'static, JobOutcome> {
    let contexts = control_contexts(&rt);
    // The user configuration was read and checked when the job was started; the supervisor reads
    // the same file from the same environment. A read that fails now is not a reason to run with
    // the system bundle: the job refuses and says why.
    let ca =
        upstream_ca_of(UserConfig::load(&ConfigEnv::from_process()).map(|u| u.gateway_upstream_ca));
    let host = match (contexts, ca) {
        (_, Err(why)) => DockerHost::without_controls(&why),
        (Ok(contexts), Ok(ca)) => DockerHost::with_controls(contexts).with_upstream_ca(ca),
        (Err(why), Ok(ca)) => DockerHost::without_controls(&why).with_upstream_ca(ca),
    };
    orchestrate_with(rt, spec, ctl, Arc::new(host))
}

/// The upstream CA the supervisor's read of the user configuration holds, or the reason the read
/// failed, worded for the job's refusal.
fn upstream_ca_of<E: std::fmt::Display>(
    read: Result<Option<Vec<u8>>, E>,
) -> Result<Option<Vec<u8>>, String> {
    read.map_err(|why| format!("the supervisor cannot read the user configuration: {why}"))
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
pub(crate) async fn gate_controls(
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
    if let Err(error) = repin(&spec.resolutions, &rt.pins).await {
        return refused("a reference changed since the job was planned", &error);
    }
    let levels = || Levels::from(spec.resolutions.as_slice()).with_store(&rt.pins);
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
        .resolutions
        .iter()
        .flat_map(|held| record_packages(&held.resolution))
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
    rt.cells = cells_of(&spec, &outcome, &secrets.present(), &packages);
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

#[cfg(test)]
mod tests;

#[cfg(test)]
mod upstream_ca_read_tests {
    use super::upstream_ca_of;

    /// Guards: a failed second read of the user configuration is an error the job reports, never a
    /// silent run on the system bundle.
    ///
    /// Oracle: the failure text and the bytes of a good read, as given.
    ///
    /// Bite: the failure turned into `Ok(None)` (red at the first assertion).
    #[test]
    fn a_failed_read_is_reported_and_a_good_one_passes_the_bytes() {
        let refused = upstream_ca_of::<&str>(Err("the file is gone"));
        assert!(refused.is_err_and(|why| why.contains("the file is gone")));
        assert_eq!(
            upstream_ca_of::<&str>(Ok(Some(b"pem".to_vec()))),
            Ok(Some(b"pem".to_vec()))
        );
        assert_eq!(upstream_ca_of::<&str>(Ok(None)), Ok(None));
    }
}
