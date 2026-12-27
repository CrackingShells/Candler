//! The one loop that follows a job to its end, recovering one whose supervisor was lost. What
//! waits for a job and what reads its events as they come are both uses of it.

use std::convert::Infallible;
use std::future::{self, Future};
use std::ops::ControlFlow;
use std::time::Duration;

use candler_schemas::execution::{Envelope, JobEnd};

use super::dir::{JobDir, JobError};
use super::events::{JobEvents, TailPos};
use super::lost::{self, JobLiveness};
use super::runtime::reap::collect_supervisor;
use super::runtime::session::recover_job_dir;

/// How often a job is looked at while it is followed.
pub(crate) const POLL: Duration = Duration::from_millis(200);

/// Why a job could not be followed to its end.
///
/// It is a type of its own, not variants of [`JobError`]: each variant of that type has a public
/// refusal code, and these failures are reported without one.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum WaitError {
    /// The job directory or its log could not be read.
    #[error(transparent)]
    Job(#[from] JobError),
    /// A line of the event log is not an event.
    #[error("the event log has a line that is not an event at byte {offset}")]
    BadLine {
        /// The byte offset of the line.
        offset: u64,
    },
    /// The job was lost and its recovery failed, for this reason.
    #[error("the job is lost and recover failed: {0}")]
    Recover(String),
}

/// How a job that was waited for ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Waited {
    /// The reason its log gives for the end.
    pub end: JobEnd,
    /// How many processes the recovery stopped, when the job was found lost and recovered.
    pub recovered: Option<u32>,
}

/// What a look at the job's lock and log, and the recovery of a lost job, found.
#[derive(Debug, Clone, Copy)]
enum Seen {
    /// The job runs.
    Running,
    /// The log has the job's end.
    Ended(JobEnd),
    /// The job was lost, and its recovery left no end in the log.
    Recovered,
}

/// Calls `look` every [`POLL`] until it finds something, or `interrupt` completes between two
/// looks. `look` is called with nothing before the job is classified, and with what was seen
/// after. A lost job is recovered first, and `recovered` then holds how many processes that
/// stopped. `interrupt` is raced against the pause alone, so a recovery is never cut short.
///
/// The supervisor of a job that no longer runs is collected when it is this process's child. It
/// logs the end before it exits, so a child still running at that point is given one more
/// pause, and the end is then answered whether or not it has exited.
async fn poll<T, I>(
    dir: &JobDir,
    recovered: &mut Option<u32>,
    interrupt: impl Future<Output = I>,
    mut look: impl FnMut(Option<Seen>) -> Result<Option<T>, WaitError>,
) -> Result<ControlFlow<I, T>, WaitError> {
    tokio::pin!(interrupt);
    let mut exit_awaited = false;
    loop {
        if let Some(found) = look(None)? {
            return Ok(ControlFlow::Continue(found));
        }
        let mut liveness = lost::classify(dir)?;
        if liveness == JobLiveness::Lost {
            let report = recover_job_dir(dir).await.map_err(WaitError::Recover)?;
            *recovered = Some(report.processes);
            liveness = lost::classify(dir)?;
        }
        // A record that cannot be read names no supervisor to collect.
        let exiting = liveness != JobLiveness::Running
            && dir.record().is_ok_and(|record| collect_supervisor(&record));
        let seen = match liveness {
            JobLiveness::Running => Seen::Running,
            JobLiveness::Ended(_) if exiting && !exit_awaited => {
                exit_awaited = true;
                Seen::Running
            }
            JobLiveness::Ended(end) => Seen::Ended(end),
            JobLiveness::Lost => Seen::Recovered,
        };
        if let Some(found) = look(Some(seen))? {
            return Ok(ControlFlow::Continue(found));
        }
        tokio::select! {
            got = &mut interrupt => return Ok(ControlFlow::Break(got)),
            () = tokio::time::sleep(POLL) => {}
        }
    }
}

/// Waits for the job of `dir` to end, or for `interrupt`, whose output is then returned.
///
/// A job found lost is recovered, which writes to the store. A recovery can leave no end in the
/// log (a container was refused, or another process holds the job); it is tried again at the
/// next look, and `recovered` keeps what it stopped for a later call. A job whose supervisor
/// never logged `job.started` is not ended by a recovery, so only `interrupt` ends the wait.
///
/// `interrupt` is looked at between two looks, never during a recovery. Dropping the future
/// halfway releases the job's lock: the job stays lost until its end is logged, so a later call
/// recovers it again.
///
/// # Errors
/// [`WaitError`] when the job cannot be read or its recovery fails.
pub(crate) async fn wait<I>(
    dir: &JobDir,
    recovered: &mut Option<u32>,
    interrupt: impl Future<Output = I>,
) -> Result<ControlFlow<I, Waited>, WaitError> {
    let ended = poll(dir, recovered, interrupt, |seen| {
        Ok(match seen {
            Some(Seen::Ended(end)) => Some(end),
            Some(Seen::Running | Seen::Recovered) | None => None,
        })
    })
    .await?;
    Ok(match ended {
        ControlFlow::Continue(end) => ControlFlow::Continue(Waited {
            end,
            recovered: *recovered,
        }),
        ControlFlow::Break(got) => ControlFlow::Break(got),
    })
}

/// The events of one job, read from where the last batch ended.
#[derive(Debug)]
pub(crate) struct Follower {
    dir: JobDir,
    events: JobEvents,
    pos: TailPos,
    follow: bool,
    /// Whether the last call returned a batch, so that the next one classifies the job before it
    /// reads the log again.
    just_read: bool,
    done: bool,
}

impl Follower {
    /// The events of the job of `dir`: those logged so far, or, with `follow`, every one until
    /// the job ends.
    pub(crate) fn new(dir: JobDir, follow: bool) -> Result<Self, WaitError> {
        let events = JobEvents::open(&dir)?;
        Ok(Self {
            dir,
            events,
            pos: TailPos(0),
            follow,
            just_read: false,
            done: false,
        })
    }

    /// The next events, or nothing once there are no more. The position moves only with a batch
    /// that is returned.
    pub(crate) async fn next(&mut self) -> Result<Option<Vec<Envelope>>, WaitError> {
        if self.done {
            return Ok(None);
        }
        let Self {
            dir,
            events,
            pos,
            follow,
            just_read,
            done,
        } = self;
        let read = |seen: Option<Seen>| {
            if seen.is_none() && std::mem::take(just_read) {
                return Ok(None);
            }
            if matches!(seen, Some(Seen::Running)) {
                return Ok(None);
            }
            let tail = events.tail(*pos).map_err(|error| {
                if let JobError::Corrupt { offset, .. } = error {
                    WaitError::BadLine { offset }
                } else {
                    WaitError::Job(error)
                }
            })?;
            // A followed job is over when its classification says so, not at the end it logs:
            // the classification is what collects its supervisor.
            let over = !*follow || seen.is_some();
            if tail.events.is_empty() && !over {
                return Ok(None);
            }
            *pos = tail.next;
            *done = over;
            *just_read = !over;
            Ok(Some(tail.events))
        };
        match poll(dir, &mut None, future::pending::<Infallible>(), read).await? {
            ControlFlow::Continue(batch) => Ok(Some(batch).filter(|batch| !batch.is_empty())),
            ControlFlow::Break(never) => match never {},
        }
    }
}
