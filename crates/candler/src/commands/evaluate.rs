//! `candler evaluate`: starts an evaluate job over stored runs, follows it and prints its report.
//!
//! The verb derives what it can. The plug-ins are the ones the project's `candler.toml` lists
//! under `plugins.dirs`, and the runs are the ones with no complete outcome set for the suite's
//! evaluator versions. It works in the foreground only up to the preflight that builds the
//! plug-in environments; it then writes the job's directory, starts the detached supervisor,
//! prints the job's id on stderr and waits for the job to end, so that the report goes to stdout
//! as the one document of the call. Ctrl-C stops the job through the guarded `kill` path.

use candler_core::jobs::follow::Waited;
use candler_core::jobs::runtime::TEARDOWN_BOUND;
use candler_core::ops::context::Context;
use candler_core::ops::error::OpError;
use candler_core::ops::evaluate::{prepare, report, start};
use candler_core::ops::kill::kill;
use candler_core::ops::wait::wait;
use candler_schemas::execution::JobEnd;
use candler_schemas::listing::{EvaluateReport, KillRow};
use candler_schemas::primitives::JobId;
use std::io::Write as _;
use std::path::PathBuf;
use tokio::signal::unix::{Signal, SignalKind, signal};

use super::{Exit, context};
use crate::Cli;

/// The arguments of `candler evaluate`.
#[derive(Debug, clap::Args)]
pub struct EvaluateArgs {
    #[command(flatten)]
    pub output: super::OutputArgs,
    /// The suite file.
    pub suite: PathBuf,
    /// Grade the runs that this job started, in place of the runs with no complete outcome set.
    #[arg(conflicts_with = "runs")]
    pub job: Option<JobId>,
    /// A glob over run keys to grade, in place of the runs with no complete outcome set.
    /// cannot be derived: which runs to grade again is the caller's choice.
    #[arg(long)]
    pub runs: Option<String>,
}

/// A failure of the verb that has no error type of its own, described by `detail`.
fn failed_with(detail: String) -> OpError {
    OpError::Failed {
        verb: "evaluate",
        source: detail.into(),
    }
}

/// The failure of the wait as this verb's own.
fn of_evaluate(mut error: OpError) -> OpError {
    if let OpError::Failed { verb, .. } = &mut error {
        *verb = "evaluate";
    }
    error
}

/// Waits for the job to end and says whether Ctrl-C reached the command meanwhile. Ctrl-C stops
/// the job, and the wait for its end then lasts at most [`TEARDOWN_BOUND`].
async fn await_end(
    context: &Context,
    id: &JobId,
    sigint: &mut Signal,
) -> Result<(Waited, bool), OpError> {
    tokio::select! {
        biased;
        waited = wait(context, id) => return Ok((waited.map_err(of_evaluate)?, false)),
        _ = sigint.recv() => {}
    }
    // A second Ctrl-C ends the command at once; the job stays stopped by the first.
    let names = [id.to_string()];
    let stopped = tokio::select! {
        stopped = kill(context, &names) => stopped,
        _ = sigint.recv() => return Err(interrupted_again(id)),
    };
    let reason = match stopped {
        Ok(outcome) => outcome.record.jobs.into_iter().find_map(|row| {
            if let KillRow::NotStopped { reason, .. } = row {
                Some(reason)
            } else {
                None
            }
        }),
        Err(error) => Some(error.to_string()),
    };
    tokio::select! {
        biased;
        waited = wait(context, id) => Ok((waited.map_err(of_evaluate)?, true)),
        _ = sigint.recv() => Err(interrupted_again(id)),
        () = tokio::time::sleep(TEARDOWN_BOUND) => {
            let why = reason.as_deref().unwrap_or("the job did not end in time");
            Err(failed_with(format!(
                "job {id} was told to stop and has not ended: {why}"
            )))
        }
    }
}

/// The error of a command that was interrupted twice: the first Ctrl-C has already told the job
/// to stop.
fn interrupted_again(id: &JobId) -> OpError {
    OpError::Runtime {
        detail: format!("`evaluate` was interrupted again; job {id} is being stopped"),
    }
}

/// Prints the report as the document the job wrote: the record without its marker and its job.
fn print_document(record: &EvaluateReport) -> Result<(), OpError> {
    let mut document = serde_json::to_value(record).map_err(|e| OpError::failed("evaluate", e))?;
    if let Some(fields) = document.as_object_mut() {
        // EXPLICIT: the two fields the record adds
        let _ = (fields.remove("schema"), fields.remove("job"));
    }
    writeln!(std::io::stdout(), "{document}").map_err(|e| OpError::failed("evaluate", e))
}

/// Starts an evaluate job over the selected runs, waits for it and prints its report.
///
/// # Errors
/// [`OpError::Refused`] when no plug-in directory is configured, no store is named, or the job
/// named by `<job-id>` started no run; [`OpError::Failed`] when the plug-ins, the preflight or
/// the job fail, with the end of the job's log; [`OpError::Runtime`] when the job was stopped
/// (by Ctrl-C or by `candler kill`) or a request of the evaluation failed.
pub async fn run(cli: &Cli, args: &EvaluateArgs) -> Result<Exit, OpError> {
    let ctx = context("evaluate", cli.store.as_deref())?;
    let prepared = prepare(&ctx, &args.suite, args.job.as_ref(), args.runs.as_deref()).await?;
    // Ctrl-C is caught from here on: before the job exists the default action stops the call, and
    // after it only the guarded stop does.
    let mut sigint = signal(SignalKind::interrupt()).map_err(|e| OpError::failed("evaluate", e))?;
    let id = start(&ctx, prepared).await?.job;
    eprintln!("{id}");

    let (waited, interrupted) = await_end(&ctx, &id, &mut sigint).await?;
    if interrupted && waited.end == JobEnd::Killed {
        return Err(OpError::Runtime {
            detail: "`evaluate` was cancelled".to_owned(), // BORROW: the error owns its text
        });
    }
    let outcome = report(&ctx, &id, waited).await?;
    print_document(&outcome.record)?;
    outcome.error.map_or(Ok(Exit::Success), Err)
}
