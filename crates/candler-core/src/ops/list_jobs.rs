//! `list_jobs`: every job of the store, with its state and how far it is.

use candler_schemas::listing::JobList;

use super::context::{Context, Outcome};
use super::error::OpError;
use crate::jobs::list::rows;
use crate::store::layout::StoreLayout;

/// The verb the failures name.
const VERB: &str = "ps";

/// The jobs of the store of `context`, one row per directory under `jobs/`.
///
/// A job whose supervisor was lost is recovered on the way, which writes to the store. A row that
/// could not be read or recovered is in the record, and the outcome then carries a failure.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::list_jobs::list_jobs;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let outcome = list_jobs(context).await?;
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
/// The errors of [`Context::store_root`], and [`OpError::Failed`] when `jobs/` cannot be listed.
pub async fn list_jobs(context: &Context) -> Result<Outcome<JobList>, OpError> {
    let root = context.store_root(VERB).await?;
    let (jobs, failed) = rows(StoreLayout::new(&root))
        .await
        .map_err(|e| OpError::failed(VERB, e))?;
    Ok(Outcome {
        record: JobList::new(root.display().to_string(), jobs),
        error: failed.map(|failed| OpError::failed(VERB, failed)),
    })
}
