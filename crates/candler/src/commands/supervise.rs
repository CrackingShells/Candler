//! `candler supervise`: the detached supervisor of a job. `candler run` starts it by re-executing
//! the binary; the supervisor calls `setsid` on itself.
//!
//! The work is the operation's ([`candler_core::ops::supervise`]), which reads the job's spec
//! from the standard input. This file reads the arguments and says which build the binary is.

use candler_core::ops::error::OpError;
use candler_core::ops::supervise::supervise;
use candler_core::runner::evidence::provenance::EvalInfra;
use candler_schemas::primitives::JobId;
use std::path::Path;

use super::{Exit, context};

/// The build identity's reader, shared with `build.rs` and its guard. The build side of the file
/// is not used here.
#[path = "../../build_infra.rs"]
#[expect(dead_code, reason = "the build script's half of the shared file")]
mod build_infra;
use build_infra::read_recorded;

/// The arguments of `candler supervise`.
#[derive(Debug, clap::Args)]
pub struct Args {
    /// The job to supervise.
    #[arg(long)]
    pub job: String,
}

/// The build of the evaluation infrastructure this binary is, as `build.rs` proved it. A field
/// the build could not prove is unrecorded.
pub(super) fn eval_infra() -> EvalInfra {
    let recorded = read_recorded(
        option_env!("CANDLER_BUILT_TAG"),
        option_env!("CANDLER_BUILT_COMMITS_AHEAD"),
        option_env!("CANDLER_BUILT_COMMIT"),
        option_env!("CANDLER_BUILT_DIRTY"),
    );
    EvalInfra {
        tag: recorded.tag,
        commits_ahead: recorded.commits_ahead,
        commit: recorded.commit,
        dirty: recorded.dirty,
    }
}

/// Supervises the job the arguments name.
///
/// # Errors
/// The errors of [`supervise`], and [`OpError::Failed`] when the id is not a job's; the exit is 2.
pub async fn run(args: Args, store: Option<&Path>) -> Result<Exit, OpError> {
    let job: JobId = args
        .job
        .parse()
        .map_err(|e| OpError::failed("supervise", e))?;
    let context = context("supervise", store)?;
    supervise(&context, &job, std::io::stdin()).await?;
    Ok(Exit::Success)
}
