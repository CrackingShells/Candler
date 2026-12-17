//! The refusal record of a job: the one place both job kinds build it, write it and end the job
//! after it.
//!
//! A job that an error ended leaves `jobs/<id>/refusal.json`, the `refusal/1` record of that
//! error, written before `job.ended`, so that whoever waits for the job reads its code, side and
//! pointer from the job's own state and not from a log.

use candler_schemas::execution::{EventPayload, JobEnd};
use candler_schemas::refusal::RefusalRecord;

use super::session::note;
use crate::jobs::dir::{JobDir, write_atomic};
use crate::supervise::EventSink;

/// The file of the job directory that holds the `refusal/1` record of the error a failed job ended
/// with, as the binary would print it. It is written, atomically, before `job.ended`, so that a
/// command that waits for the job can answer with the same code, side and path.
pub const REFUSAL_FILE: &str = "refusal.json";

/// Writes `record` to [`REFUSAL_FILE`] of `dir`. A write that fails is noted and the job goes on:
/// the command that waits then falls back to the text of the log.
pub(crate) fn write_refusal(dir: &JobDir, record: &RefusalRecord) {
    let written = serde_json::to_vec(record)
        .map_err(|e| e.to_string())
        .and_then(|bytes| {
            write_atomic(&dir.path().join(REFUSAL_FILE), &bytes).map_err(|e| e.to_string())
        });
    if let Err(reason) = written {
        note(&format!("the refusal cannot be written: {reason}"));
    }
}

/// Ends the job: writes `refusal` when there is one, then emits `job.ended` with `end`. The
/// record is on disk before the event, whichever kind of job this is.
pub(crate) fn end_job(
    // TRAIT_OBJECT: the sink is the job's event log
    sink: &dyn EventSink,
    dir: &JobDir,
    end: JobEnd,
    refusal: Option<&RefusalRecord>,
) {
    if let Some(record) = refusal {
        write_refusal(dir, record);
    }
    sink.emit(None, EventPayload::job_ended(end));
}
