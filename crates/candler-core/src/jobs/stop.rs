//! Stopping a job, and what became of each job a stop was asked for.
//!
//! A running job is stopped by reaping its supervisor from the identity `job.json` records: the
//! record is read against the operating system again and every signal passes the process guard.
//! A job whose supervisor is gone, or still has not ended the job after the grace, is recovered.

use std::error::Error;
use std::sync::Arc;

use candler_harness::spec::{StopSignal, StopSpec};
use candler_schemas::execution::JobRecord;
use candler_schemas::listing::KillRow;
use candler_schemas::primitives::{JobId, Marker, Timestamp};
use candler_schemas::process::ChildRecord;

use super::dir::JobDir;
use super::events::JobEvents;
use super::follow::POLL;
use super::lost::{self, JobLiveness, RecoverOutcome, describe_recovery};
use super::runtime::TEARDOWN_BOUND;
use super::runtime::reap::collect_supervisor;
use super::runtime::session::recover_job_dir;
use crate::store::layout::StoreLayout;
use crate::supervise::{EventSink, Supervisor};

/// The record of a supervisor that leads its own group, from the identity in `job.json`.
fn supervisor_record(record: &JobRecord, id: &JobId) -> Result<ChildRecord, String> {
    let identity = record.supervisor();
    let marker = id
        .as_str() // BORROW: explicit .as_str() instead of Deref coercion
        .parse::<Marker>()
        .map_err(|e| e.to_string())?;
    // The record does not say when the supervisor was spawned; the reap never reads it.
    let spawned = "1970-01-01T00:00:00Z"
        .parse::<Timestamp>()
        .map_err(|e| e.to_string())?;
    ChildRecord::builder()
        .pid(identity.pid())
        .pgid(identity.pid())
        .start(identity.start().clone()) // BORROW: the record owns its start
        .marker(marker)
        .spawned_at(spawned)
        .build()
        .map_err(|e| e.to_string())
}

/// Why a job was not stopped: the reason as text, and the error behind it when there is one.
#[derive(Debug)]
pub(crate) struct NotStopped {
    reason: String,
    cause: Option<Box<dyn Error + Send + Sync>>,
}

impl std::fmt::Display for NotStopped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason)
    }
}

impl Error for NotStopped {
    fn source<'a>(&'a self) -> Option<&'a (dyn Error + 'static)> {
        self.cause
            .as_ref()
            .map(|cause| -> &(dyn Error + 'static) { cause.as_ref() })
    }
}

impl NotStopped {
    /// A job that was not stopped for `reason`, which no error stands behind.
    fn text(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            cause: None,
        }
    }

    /// A job that was not stopped because of `error`, whose text is the reason.
    fn caused<E: Error + Send + Sync + 'static>(error: E) -> Self {
        Self {
            reason: error.to_string(),
            // TRAIT_OBJECT: the failures of different crates travel as one type
            cause: Some(Box::new(error)),
        }
    }
}

/// The failure of a stop that left jobs running: how many and which, with the first job's
/// reason as its cause, so that the refusal behind that reason names the failure.
#[derive(Debug, thiserror::Error)]
#[error("{text}")]
pub(crate) struct KillFailed {
    text: String,
    #[source]
    first: NotStopped,
}

/// Stops the job `id` and says what became of it: left alone, stopped or recovered, never
/// [`KillRow::NotStopped`]. A job that has ended is left alone.
///
/// A supervisor that is this process's child is collected once it has exited, so that the stop
/// returns then and leaves no zombie. Must be called within a Tokio runtime.
///
/// # Errors
/// [`NotStopped`] when the job could not be stopped or recovered.
pub(crate) async fn stop_job(store: &StoreLayout, id: &JobId) -> Result<KillRow, NotStopped> {
    let dir = JobDir::open(store, id).map_err(NotStopped::caused)?;
    let first = lost::classify(&dir).map_err(NotStopped::caused)?;
    let record = dir.record();
    if first != JobLiveness::Running
        && let Ok(record) = &record
    {
        // EXPLICIT: a supervisor that has not exited yet is collected by a later look
        let _ = collect_supervisor(record);
    }
    // BORROW: the row owns its id
    let owned = id.to_string();
    if let JobLiveness::Ended(end) = first {
        return Ok(KillRow::LeftAlone { id: owned, end });
    }
    if first == JobLiveness::Running {
        let events = Arc::new(JobEvents::open(&dir).map_err(NotStopped::caused)?);
        // TRAIT_OBJECT: the supervisor takes its sink as a trait object
        let sink: Arc<dyn EventSink> = events;
        let sup = Supervisor::new(sink);
        let record = record.map_err(NotStopped::caused)?;
        let child = supervisor_record(&record, id).map_err(NotStopped::text)?;
        let stop = StopSpec::new(None, StopSignal::Term, TEARDOWN_BOUND);
        let reaping = sup.reap(None, &child, &stop);
        tokio::pin!(reaping);
        // The reap waits for the process to be gone, which a child is only once collected.
        let reaped = loop {
            tokio::select! {
                reaped = &mut reaping => break reaped,
                () = tokio::time::sleep(POLL) => {
                    // EXPLICIT: the next pause looks again
                    let _ = collect_supervisor(&record);
                }
            }
        };
        reaped.map_err(NotStopped::caused)?;
        // EXPLICIT: the reap may have ended between two pauses
        let _ = collect_supervisor(&record);
        if let JobLiveness::Ended(end) = lost::classify(&dir).map_err(NotStopped::caused)? {
            return Ok(KillRow::Stopped { id: owned, end });
        }
    }
    let report = recover_job_dir(&dir)
        .await
        .map_err(|e| NotStopped::text(format!("recover failed: {e}")))?;
    match report.outcome {
        RecoverOutcome::NotLost => Err(NotStopped::text("its supervisor still holds the job")),
        RecoverOutcome::Recovered | RecoverOutcome::AlreadyEnded => Ok(KillRow::Recovered {
            id: owned,
            containers: report.containers,
        }),
        RecoverOutcome::Incomplete | _ => {
            let (text, _) = describe_recovery(&report);
            Err(NotStopped::text(text))
        }
    }
}

/// Stops the jobs `names`, in their order, going on past one that cannot be stopped. Returns a
/// row for each and, when some were not stopped, the failure of the whole.
pub(crate) async fn stop_jobs(
    store: &StoreLayout,
    names: &[String],
) -> (Vec<KillRow>, Option<KillFailed>) {
    let mut rows = Vec::new();
    let mut left = Vec::new();
    let mut first: Option<NotStopped> = None;
    for name in names {
        let stopped = match name.parse::<JobId>() {
            Ok(id) => stop_job(store, &id).await,
            Err(error) => Err(NotStopped::caused(error)),
        };
        rows.push(match stopped {
            Ok(row) => row,
            Err(reason) => {
                // BORROW: the row and the failure each own the name
                let row = KillRow::NotStopped {
                    id: name.clone(),
                    reason: reason.to_string(),
                };
                left.push(name.as_str()); // BORROW: explicit .as_str()
                first.get_or_insert(reason);
                row
            }
        });
    }
    let failed = first.map(|first| KillFailed {
        text: format!("{} job(s) not stopped: {}", left.len(), left.join(" ")),
        first,
    });
    (rows, failed)
}
