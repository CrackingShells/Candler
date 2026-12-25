//! `ls`: the experiment files of a project, each with its stored runs.

use std::path::PathBuf;

use candler_schemas::listing::ExperimentList;

use super::context::Context;
use super::error::OpError;
use crate::experiment::listing::list_files;

/// The verb the failures name.
const VERB: &str = "ls";

/// The experiment files under the project's `experiments/` directory (the working directory's,
/// with no project) and under `paths`, which are relative to the context's working directory. The
/// working directory itself is not scanned.
///
/// A file that is no experiment is an entry that says why. With no store root to resolve, the
/// record names none and no run is counted.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::list_experiments::list_experiments;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let paths = []; // files beside those under `experiments/`
/// let list = list_experiments(context, &paths).await?;
/// println!("{}", serde_json::to_string(&list)?);
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Failed`] when the configuration is unreadable.
pub async fn list_experiments(
    context: &Context,
    paths: &[PathBuf],
) -> Result<ExperimentList, OpError> {
    let config = context.config(VERB)?;
    let project_root = config
        .project
        .as_ref()
        .map(|project| project.root.as_path());
    let store_root = context.store_root_from(VERB, &config).await.ok();
    let experiments = list_files(project_root, &context.cwd, paths, store_root.as_deref());
    Ok(ExperimentList::new(
        store_root.map(|root| root.display().to_string()),
        experiments,
    ))
}
