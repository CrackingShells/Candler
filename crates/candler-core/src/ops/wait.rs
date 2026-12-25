//! `wait`: waits for a job to end.

use std::convert::Infallible;
use std::future;
use std::ops::ControlFlow;

use candler_schemas::primitives::JobId;

use super::context::Context;
use super::error::OpError;
use crate::jobs::dir::JobDir;
use crate::jobs::follow::{self, WaitError, Waited};
use crate::store::layout::StoreLayout;

/// The verb the failures name.
const VERB: &str = "wait";

impl WaitError {
    /// The failure of `verb`. An error of the job directory is the cause itself, so that its
    /// refusal code answers; the others are reported by their words.
    #[must_use]
    pub fn of_verb(self, verb: &'static str) -> OpError {
        match self {
            Self::Job(error) => OpError::failed(verb, error),
            other @ (Self::BadLine { .. } | Self::Recover(_)) => OpError::Failed {
                verb,
                source: other.to_string().into(),
            },
        }
    }
}

/// Waits for the job `id` to end and says how it did.
///
/// A job found lost is recovered, which writes to the store. Dropping the future halfway loses
/// nothing: a recovery cut short releases the job's lock and leaves the job lost, so a later call
/// recovers it again. A job whose supervisor never logged `job.started` never ends, so a caller
/// that may name one bounds the wait.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::wait::wait;
/// use candler_schemas::primitives::JobId;
/// # async fn example(context: &Context, job: &JobId) -> Result<(), Box<dyn std::error::Error>> {
/// let waited = wait(context, job).await?;
/// println!("{:?}", waited.end);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// The errors of [`Context::store_root`], and [`OpError::Failed`] when the store holds no such
/// job, it cannot be read or its recovery fails.
pub async fn wait(context: &Context, id: &JobId) -> Result<Waited, OpError> {
    let root = context.store_root(VERB).await?;
    let dir = JobDir::open(&StoreLayout::new(&root), id).map_err(|e| OpError::failed(VERB, e))?;
    let waited = follow::wait(&dir, &mut None, future::pending::<Infallible>())
        .await
        .map_err(|e| e.of_verb(VERB))?;
    match waited {
        ControlFlow::Continue(waited) => Ok(waited),
        ControlFlow::Break(never) => match never {},
    }
}
