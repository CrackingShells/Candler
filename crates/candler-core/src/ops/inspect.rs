//! `inspect`: one run, or one job, with what its store holds of it.
//!
//! The target says what to look at and the rest is derived from it. A run directory
//! (`<store>/runs/<key>`) names its own store two levels up, so no other store is read for it; a
//! job id and a prefix of a run key are looked up in the store of the [`Context`]. The store is
//! opened read-only, and a lost job is shown as lost, never recovered.

use std::fs;
use std::path::Path;
use std::str::FromStr as _;

use candler_schemas::inspect::{InspectJob, InspectRun};
use candler_schemas::primitives::{JobId, RunKey};

use super::context::Context;
use super::error::OpError;
use super::refusal::{FORMS, OpRefusal};
use crate::analysis::inspect::{job_record, run_record};
use crate::analysis::refusal::ReportError;
use crate::store::Store;
use crate::store::target::{looks_like_key_prefix, only_run, run_directory};
use crate::trace::{TranscriptForm, render_transcript};

/// The verb the failures name.
const VERB: &str = "inspect";

/// The record of what a target names.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::exhaustive_enums,
    reason = "a target names a run or a job, and there is no third"
)]
pub enum Inspected {
    /// The record of a run.
    Run(Box<InspectRun>),
    /// The record of a job.
    Job(InspectJob),
}

/// What a target names.
enum Target {
    /// A run of a store.
    Run(Store, RunKey),
    /// A job of a store.
    Job(Store, JobId),
}

/// What `target` names: an existing run directory, else a job of the store, else the one run of
/// the store whose key starts with it.
async fn find(context: &Context, target: &str) -> Result<Target, OpError> {
    let path = context.cwd.join(target);
    if path.join("manifest.json").is_file() {
        let dir = fs::canonicalize(&path).map_err(|e| OpError::failed(VERB, e))?;
        let (store, key) = run_directory(&dir, Path::new(target)).map_err(OpError::refused_by)?;
        return Ok(Target::Run(store, key));
    }
    let job = JobId::from_str(target).ok();
    let prefix = looks_like_key_prefix(target);
    if job.is_none() && !prefix {
        return Err(OpError::refused_by(OpRefusal::InspectTargetInvalid {
            target: target.to_owned(), // BORROW: the refusal owns the target
        }));
    }
    let store = context.open_store(VERB).await?;
    if let Some(id) = job
        && store.layout().job_dir(&id).is_dir()
    {
        return Ok(Target::Job(store, id));
    }
    if !prefix {
        return Err(OpError::refused(format!(
            "no job `{target}` in the store; a target is {FORMS}"
        )));
    }
    let matches = store
        .runs_with_prefix(target)
        .map_err(|e| OpError::failed(VERB, e))?;
    let key = only_run(target, &matches).map_err(OpError::refused_by)?;
    Ok(Target::Run(store, key))
}

/// The record of the run or the job that `target` names: a run directory, a prefix of a run key
/// or a job id. A job's record reads every manifest of the store.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::inspect::{Inspected, inspect};
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let target = "3f9a1c"; // a run directory, a run key prefix or a job id
/// let json = match inspect(context, target).await? {
///     Inspected::Run(run) => serde_json::to_string(&run)?,
///     Inspected::Job(job) => serde_json::to_string(&job)?,
/// };
/// println!("{json}");
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// [`OpError::Coded`] for a target that matches none of the three forms, for a prefix that names
/// no run or more than one, and for a run directory that no store holds; [`OpError::Refused`] for
/// a job id the store does not hold; [`OpError::Failed`] when the store cannot be opened or read.
pub async fn inspect(context: &Context, target: &str) -> Result<Inspected, OpError> {
    let found = match find(context, target).await? {
        Target::Run(store, key) => {
            run_record(&store, &key).map(|record| Inspected::Run(Box::new(record)))
        }
        Target::Job(store, id) => job_record(&store, &id).map(Inspected::Job),
    };
    found.map_err(|source| OpError::Failed { verb: VERB, source })
}

/// The stored trace of the run that `target` names, one line per event in `form`.
///
/// ```no_run
/// # use candler_core::ops::context::Context;
/// use candler_core::ops::inspect::transcript;
/// use candler_core::trace::TranscriptForm;
/// # async fn example(context: &Context) -> Result<(), Box<dyn std::error::Error>> {
/// let target = "3f9a1c";
/// for line in transcript(context, target, TranscriptForm::Text).await? {
///     println!("{line}");
/// }
/// # Ok(())
/// # }
/// ```
///
/// # Errors
/// The errors of [`inspect`] in finding the target; [`OpError::Coded`] when it names a job, which
/// holds no trace, or a run with no stored trace; [`OpError::Failed`] when the stored file cannot
/// be read as a trace.
pub async fn transcript(
    context: &Context,
    target: &str,
    form: TranscriptForm,
) -> Result<Vec<String>, OpError> {
    let found = find(context, target).await?;
    let no_trace = || {
        OpError::refused_by(ReportError::NoStoredTrace {
            target: target.to_owned(), // BORROW: the refusal owns the text
        })
    };
    let Target::Run(store, key) = found else {
        return Err(no_trace());
    };
    if !store.layout().trace(&key).is_file() {
        return Err(no_trace());
    }
    let trace = store
        .read_trace(&key)
        .map_err(|e| OpError::failed(VERB, e))?;
    render_transcript(&trace, form).map_err(|e| OpError::failed(VERB, e))
}
