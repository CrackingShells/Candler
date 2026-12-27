//! `supervise`: what the detached supervisor of a job does. The executable
//! [`Context::supervisor_exe`] names answers `supervise --job <id>` by calling this.
//!
//! The job's spec is checked against the digest in `job.json`, the supervisor records its own
//! identity there, and the job runs what its spec names: the orchestration of a run, or the
//! evaluation of an evaluate job. The store is the one the launcher names in the process
//! environment; without it the store is the context's.

use std::io::{Cursor, Read};
use std::path::PathBuf;

use candler_schemas::primitives::JobId;
use serde_json::Value;

use super::context::Context;
use super::error::OpError;
use crate::jobs::dir::JobDir;
use crate::jobs::model::{JobSpec, JobSpecFile};
use crate::jobs::orchestrate::controls::harness_of;
use crate::jobs::orchestrate::orchestrate_here;
use crate::jobs::runtime::evaluate::{EvaluateEntry, supervise_evaluate};
use crate::jobs::runtime::launch::{STORE_ENV, own_identity};
use crate::jobs::runtime::session::{checked_bytes, read_spec};
use crate::jobs::runtime::{JobEntry, JobServices, supervise_entry};
use crate::store::Store;

/// The verb the failures name.
const VERB: &str = "supervise";

/// Supervises the job `job`, whose spec is read from `spec` to its end, and returns when the job
/// has ended. The process becomes the job's supervisor: it leads a session of its own and takes
/// the job's lock.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::supervise::supervise;
/// use candler_schemas::primitives::JobId;
/// # async fn example(context: &Context, job: &JobId) -> Result<(), Box<dyn std::error::Error>> {
/// // in the executable that `Context::supervisor_exe` names, for `supervise --job <id>`
/// supervise(context, job, std::io::stdin()).await?;
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Failed`] when the spec is refused, the store or the job's directory cannot be
/// opened, or the supervisor fails; [`OpError::Coded`] when the job's harness is unknown.
pub async fn supervise(context: &Context, job: &JobId, spec: impl Read) -> Result<(), OpError> {
    let root = match std::env::var_os(STORE_ENV) {
        Some(root) => PathBuf::from(root),
        None => context.store_root(VERB).await?,
    };
    let store = Store::open(root.as_path()).map_err(|e| OpError::failed(VERB, e))?;
    let dir = JobDir::open(store.layout(), job).map_err(|e| OpError::failed(VERB, e))?;
    let bytes = checked_bytes(dir.path(), spec).map_err(|e| OpError::failed(VERB, e))?;
    let file: JobSpecFile =
        serde_json::from_slice(bytes.as_slice()).map_err(|e| OpError::failed(VERB, e))?; // BORROW: explicit .as_slice()
    dir.set_supervisor(own_identity().map_err(|e| OpError::failed(VERB, e))?)
        .map_err(|e| OpError::failed(VERB, e))?;
    let job = job.clone(); // BORROW: the entry owns its id
    match file {
        JobSpecFile::Run(_) => {
            // The digest was checked above; the reader checks it again and keeps `spec.json`.
            let spec =
                read_spec(dir.path(), Cursor::new(bytes)).map_err(|e| OpError::failed(VERB, e))?;
            run_job(context, store, job, spec).await
        }
        JobSpecFile::Evaluate(spec) => {
            let entry = EvaluateEntry { store, job, spec };
            supervise_evaluate(entry)
                .await
                .map_err(|e| OpError::failed(VERB, e))?;
            Ok(())
        }
    }
}

/// Supervises the run job of `spec` with the caller's driver of the job's harness.
async fn run_job(
    context: &Context,
    store: Store,
    job: JobId,
    spec: JobSpec,
) -> Result<(), OpError> {
    let name = harness_of(&spec)
        .and_then(|harness| harness.get("name"))
        .and_then(Value::as_str)
        .ok_or_else(|| OpError::refused("the job's resolution names no harness"))?;
    let driver = context
        .harnesses
        .driver(name)
        .map_err(OpError::refused_by)?;
    let entry = JobEntry {
        store,
        job,
        spec,
        services: JobServices {
            driver,
            eval_infra: context.eval_infra.clone(), // BORROW: the job records the build
        },
    };
    supervise_entry(entry, orchestrate_here)
        .await
        .map_err(|e| OpError::failed(VERB, e))?;
    Ok(())
}
