//! The row of each job of a store: its state, how far it is and what it runs.

use std::error::Error;
use std::io;
use std::path::Path;

use candler_schemas::listing::JobRow;
use candler_schemas::primitives::JobId;

use super::dir::JobDir;
use super::events::{JobEvents, Progress, TailPos};
use super::lost::{self, JobLiveness, describe_recovery};
use super::model::JobSpecFile;
use super::runtime::reap::collect_supervisor;
use super::runtime::session::{kept_spec, recover_job_dir};
use crate::runner::plan::experiment_of;
use crate::store::layout::StoreLayout;

/// The error behind a row that failed.
// TRAIT_OBJECT: the failures of different crates travel as one type
type Cause = Box<dyn Error + Send + Sync>;

/// A listing in which a row failed: the error behind the first such row is its cause, so that the
/// refusal it holds names the failure.
#[derive(Debug, thiserror::Error)]
#[error("a job could not be listed or recovered; see its row")]
pub(crate) struct RowFailed {
    #[source]
    cause: Option<Cause>,
}

/// How many hex digits of the experiment digest a row shows.
const SHORT: usize = 12;

/// The rows of the jobs of `store`, in the order of their names, each lost job recovered once on
/// the way, and the failure of the listing when a row reports one.
///
/// # Errors
/// The error of the listing of `jobs/`.
pub(crate) async fn rows(store: StoreLayout) -> io::Result<(Vec<JobRow>, Option<RowFailed>)> {
    let mut rows = Vec::new();
    let mut cause: Option<Cause> = None;
    for name in store.job_names()? {
        let path = store.jobs_dir().join(&name);
        let (row, found) = row_of(&store, name, &path).await;
        if cause.is_none() {
            cause = found;
        }
        rows.push(row);
    }
    let failed = rows
        .iter()
        .any(|row| row.failed)
        .then_some(RowFailed { cause });
    Ok((rows, failed))
}

/// What the job of `dir` runs, read from the spec file the supervisor keeps in the job directory.
/// A job with no file, or one that does not read as a spec, shows `-`.
fn what_of(dir: &JobDir) -> String {
    let none = || String::from("-");
    match kept_spec(dir) {
        None => none(),
        Some(JobSpecFile::Evaluate(spec)) => spec
            .suite
            .file_name()
            .map_or_else(none, |name| format!("suite:{}", name.to_string_lossy())),
        Some(JobSpecFile::Run(spec)) => {
            experiment_of(&spec.experiment, spec.resolutions.as_slice()).map_or_else(
                |_| none(),
                |digest| {
                    format!(
                        "experiment:{}",
                        digest.hex().chars().take(SHORT).collect::<String>()
                    )
                },
            )
        }
    }
}

/// How many runs the log shows ended and started.
fn progress_of(dir: &JobDir) -> String {
    let Ok(tail) = JobEvents::open(dir).and_then(|events| events.tail(TailPos(0))) else {
        return String::from("?");
    };
    let mut progress = Progress::default();
    progress.extend(&tail.events);
    format!("{}/{}", progress.ended().len(), progress.started().len())
}

/// The row of the job `name` whose directory is `path`, recovering it once when it is lost, and
/// the error behind the row when it could not be read.
async fn row_of(store: &StoreLayout, name: String, path: &Path) -> (JobRow, Option<Cause>) {
    let unreadable = |detail: String| JobRow {
        id: name.clone(), // BORROW: the row owns its id
        spec: String::from("-"),
        state: format!("unreadable {}: {detail}", path.display()),
        progress: String::from("-"),
        what: String::from("-"),
        failed: true,
    };
    let id = match name.parse::<JobId>() {
        Ok(id) => id,
        Err(error) => {
            return (
                unreadable(String::from("not a job id")),
                Some(Box::new(error)),
            );
        }
    };
    let dir = match JobDir::open(store, &id) {
        Ok(dir) => dir,
        Err(error) => return (unreadable(error.to_string()), Some(Box::new(error))),
    };
    let record = match dir.record() {
        Ok(record) => record,
        Err(error) => return (unreadable(error.to_string()), Some(Box::new(error))),
    };
    let liveness = match lost::classify(&dir) {
        Ok(liveness) => liveness,
        Err(error) => return (unreadable(error.to_string()), Some(Box::new(error))),
    };
    if liveness != JobLiveness::Running {
        // EXPLICIT: a supervisor that has not exited yet is collected by a later look
        let _ = collect_supervisor(&record);
    }
    let mut failed = false;
    let state = match liveness {
        JobLiveness::Running | JobLiveness::Ended(_) => liveness.word(),
        JobLiveness::Lost if lost::is_starting(&dir) => String::from("starting"),
        JobLiveness::Lost => match recover_job_dir(&dir).await {
            Ok(report) => {
                let (text, bad) = describe_recovery(&report);
                failed = bad;
                text
            }
            Err(reason) => {
                failed = true;
                format!("lost: recover failed: {reason}")
            }
        },
    };
    let row = JobRow {
        id: id.to_string(),
        spec: record.spec_digest().to_string(),
        state,
        progress: progress_of(&dir),
        what: what_of(&dir),
        failed,
    };
    (row, None)
}
