//! `candler ps`: lists the jobs and their state.
//!
//! A job is `running`, `ended` or `lost` from its lock and its event log alone; the `state`
//! field of `job.json` is a hint nothing reads. A lost job is recovered once, then shown as
//! `ended`. A job whose supervisor has not logged `job.started` is `starting`, never `lost`:
//! the launcher is still waiting for it, or it never began and nothing of it needs recovering.

use std::io::{self, Write};
use std::path::Path;

use candler_core::ops::error::OpError;
use candler_core::ops::list_jobs::list_jobs;
use candler_schemas::listing::JobList;

use super::{Exit, OutputArgs, context, write_record};

/// The arguments of `candler ps`.
#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(flatten)]
    pub output: OutputArgs,
}

/// Writes one line per job of `list`: id, spec digest, state, progress and what the job runs.
///
/// # Errors
/// The write error of `out`.
// TRAIT_OBJECT: the output is stdout, or a buffer in tests
pub fn render_text(list: &JobList, out: &mut dyn Write) -> io::Result<()> {
    for row in &list.jobs {
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}",
            row.id,
            row.spec,
            row.state,
            row.progress,
            row.what.split_whitespace().collect::<Vec<_>>().join("_")
        )?;
    }
    Ok(())
}

/// Runs the verb.
///
/// # Errors
/// [`OpError`] when the jobs cannot be listed or a job's recovery failed.
pub async fn run(args: Args, store: Option<&Path>) -> Result<Exit, OpError> {
    let outcome = list_jobs(&context("ps", store)?).await?;
    let mut stdout = io::stdout().lock();
    if args.output.text() {
        render_text(&outcome.record, &mut stdout).map_err(|e| OpError::failed("ps", e))?;
    } else {
        write_record("ps", &mut stdout, &outcome.record)?;
    }
    outcome.error.map_or(Ok(Exit::Success), Err)
}
