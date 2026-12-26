//! `kill`: stops jobs. One operation says what would be stopped and one stops it, so that a
//! caller can ask for a confirmation between the two.

use candler_schemas::listing::KillReport;
use candler_schemas::primitives::JobId;

use super::context::{Context, Outcome};
use super::error::OpError;
use crate::jobs::stop::stop_jobs;
use crate::store::layout::StoreLayout;

/// The verb the failures name.
const VERB: &str = "kill";

/// What a stop of `job` would take: that job, or, with none named, the name of every directory
/// under `jobs/` of the store of `context`. Nothing is written.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::kill::kill_targets;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let job = None; // every job of the store
/// let names = kill_targets(context, job).await?;
/// println!("would stop: {}", names.join(" "));
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// The errors of [`Context::store_root`], and [`OpError::Failed`] when `jobs/` cannot be listed.
pub async fn kill_targets(context: &Context, job: Option<&JobId>) -> Result<Vec<String>, OpError> {
    let root = context.store_root(VERB).await?;
    if let Some(id) = job {
        return Ok(vec![id.to_string()]);
    }
    StoreLayout::new(&root)
        .job_names()
        .map_err(|e| OpError::failed(VERB, e))
}

/// Stops the jobs `names`, as [`kill_targets`] gives them, one row per name in their order. A
/// running job's supervisor is stopped, a lost job is recovered, and an ended job is left alone.
///
/// A job that could not be stopped is in the record, the others are stopped all the same, and
/// the outcome then carries a failure.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::kill::{kill, kill_targets};
/// use candler_schemas::primitives::JobId;
/// # async fn example(context: &Context, job: &JobId) -> Result<(), Box<dyn std::error::Error>> {
/// let names = kill_targets(context, Some(job)).await?;
/// let outcome = kill(context, &names).await?;
/// println!("{}", serde_json::to_string(&outcome.record)?);
/// // what failed comes beside the record of what was done
/// if let Some(error) = outcome.error {
///     return Err(error.into());
/// }
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// The errors of [`Context::store_root`].
pub async fn kill(context: &Context, names: &[String]) -> Result<Outcome<KillReport>, OpError> {
    let root = context.store_root(VERB).await?;
    let (rows, failed) = stop_jobs(&StoreLayout::new(&root), names).await;
    Ok(Outcome {
        record: KillReport::new(rows),
        error: failed.map(|failed| OpError::failed(VERB, failed)),
    })
}
