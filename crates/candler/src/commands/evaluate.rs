//! `candler evaluate`: starts an evaluate job over stored runs, follows it and prints its report.
//!
//! The verb derives what it can. The plug-ins are the ones the project's `candler.toml` lists
//! under `plugins.dirs`, and the runs are the ones with no complete outcome set for the suite's
//! evaluator versions. It works in the foreground only up to the preflight that builds the
//! plug-in environments; it then writes the job's directory, starts the detached supervisor,
//! prints the job's id on stderr and waits for the job to end, so that the report goes to stdout
//! as the one document of the call. Ctrl-C stops the job through the guarded `kill` path.

use candler_core::jobs::dir::JobDir;
use candler_core::jobs::follow::Waited;
use candler_core::jobs::runtime::TEARDOWN_BOUND;
use candler_core::jobs::runtime::evaluate::REPORT_FILE;
use candler_core::jobs::runtime::refusal::REFUSAL_FILE;
use candler_core::ops::context::Context;
use candler_core::ops::error::OpError;
use candler_core::ops::evaluate::{prepare, start};
use candler_core::ops::kill::kill;
use candler_core::ops::wait::wait;
use candler_core::store::layout::StoreLayout;
use candler_schemas::execution::JobEnd;
use candler_schemas::listing::KillRow;
use candler_schemas::primitives::JobId;
use candler_schemas::refusal::RefusalRecord;
use serde_json::Value;
use std::io::Write as _;
use std::path::PathBuf;
use tokio::signal::unix::{Signal, SignalKind, signal};

use super::{Exit, context};
use crate::Cli;

/// How many of the last lines of the supervisor's log a failed job's error carries.
const LOG_LINES: usize = 5;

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

/// The error of a job that ended without a report: the job's recorded refusal when it left one,
/// else the text alone.
fn job_failure(dir: &JobDir, id: &JobId, recovered: Option<u32>) -> OpError {
    let text = recovered.map_or_else(
        || format!("job {id} ended without a report: {}", log_tail(dir)),
        |processes| {
            let lost = format!(
                "job {id} ended without a report: it was lost, its supervisor died; recovery stopped {processes} process(es) and ended it failed"
            );
            log_lines(dir).map_or(lost.clone(), |lines| format!("{lost}; {lines}")) // BORROW: both arms own the text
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
        verb: "evaluate",
        source: detail.into(),
    }
}

/// The last lines of the supervisor's log of the job in `dir`, on one line, or the words that say
/// it holds none.
fn log_tail(dir: &JobDir) -> String {
    log_lines(dir).unwrap_or_else(|| "its supervisor.log is empty".to_owned()) // BORROW: the text is a literal
}

/// The last lines of the supervisor's log of the job in `dir`, on one line, if it holds any.
fn log_lines(dir: &JobDir) -> Option<String> {
    let text = std::fs::read_to_string(dir.path().join("supervisor.log")).unwrap_or_default();
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let from = lines.len().saturating_sub(LOG_LINES);
    let kept = lines.get(from..).unwrap_or_default();
    (!kept.is_empty()).then(|| kept.join("; "))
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

/// Prints the report of the finished job and decides the exit by its failed requests.
fn print_report(dir: &JobDir) -> Result<Exit, OpError> {
    let text = std::fs::read_to_string(dir.path().join(REPORT_FILE)).map_err(|error| {
        failed_with(format!(
            "the job completed without a readable report: {error}"
        ))
    })?;
    let document: Value = serde_json::from_str(text.as_str()) // BORROW: explicit .as_str()
        .map_err(|e| OpError::failed("evaluate", e))?;
    writeln!(std::io::stdout(), "{document}").map_err(|e| OpError::failed("evaluate", e))?;
    let count = document
        .get("failed_requests")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    if count == 0 {
        Ok(Exit::Success)
    } else {
        Err(OpError::Runtime {
            detail: format!("`evaluate`: {count} request(s) failed"),
        })
    }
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
    let root = ctx.store_root("evaluate").await?;
    let dir =
        JobDir::open(&StoreLayout::new(&root), &id).map_err(|e| OpError::failed("evaluate", e))?;
    match waited.end {
        JobEnd::Completed => print_report(&dir),
        JobEnd::Killed if interrupted => Err(OpError::Runtime {
            detail: "`evaluate` was cancelled".to_owned(), // BORROW: the error owns its text
        }),
        JobEnd::Killed => Err(OpError::Runtime {
            detail: "`evaluate` was killed".to_owned(), // BORROW: the error owns its text
        }),
        JobEnd::Failed | JobEnd::BudgetStop | _ => Err(job_failure(&dir, &id, waited.recovered)),
    }
}
