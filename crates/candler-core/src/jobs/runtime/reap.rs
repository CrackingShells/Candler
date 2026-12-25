//! Reaping what the supervisor killed: a wait on one process id at a time.

use std::time::{Duration, Instant};

use candler_schemas::execution::{JobRecord, StrayProcess};
use candler_schemas::process::ProcessStart;
use rustix::io::Errno;
use rustix::process::{WaitOptions, waitpid};

use crate::supervise::platform::{pid_of, process_start, start_until_waited};

/// The longest a killed process is waited for.
pub(crate) const REAP_BOUND: Duration = Duration::from_secs(2);
/// The pause between two looks at a process that has not yet exited.
const POLL: Duration = Duration::from_millis(10);

/// Waits, without blocking, for each of `pids` that is a child of this process, so that a killed
/// stray never stays a zombie. Every wait names one process id, never "any child". A process
/// whose id now names another start is not waited for, and a process that is not this process's
/// child is left to its parent. Returns how many were reaped.
#[must_use]
pub(crate) fn reap_by_pid(pids: &[StrayProcess]) -> usize {
    let started = Instant::now();
    let mut reaped = 0;
    for stray in pids {
        let Some(pid) = pid_of(stray.pid()) else {
            continue;
        };
        loop {
            let now = process_start(stray.pid());
            if &now != stray.start() && !matches!(now, ProcessStart::Unavailable) {
                break;
            }
            match waitpid(Some(pid), WaitOptions::NOHANG) {
                Ok(Some(_)) => {
                    reaped += 1;
                    break;
                }
                // EXPLICIT: the child has not exited yet; the loop polls again until the bound
                Ok(None) => {}
                Err(Errno::INTR) => continue,
                Err(_) => break,
            }
            if started.elapsed() >= REAP_BOUND {
                break;
            }
            std::thread::sleep(POLL);
        }
    }
    reaped
}

/// Collects the supervisor `record` names, if it is a child of this process that has exited, and
/// says whether it is a child that still runs. Nothing else is waited for: the process of that
/// id must have the recorded start time. A process that is not its parent is told `false` and
/// left alone.
///
/// A supervisor is a child of what started it, and one nobody waits for stays a zombie, which
/// the liveness check of a stop reads as alive. What lists, stops or follows a job therefore
/// calls this. One that has not exited by the time a follower answers with the job's end is
/// collected by the next listing, stop or wait.
#[must_use]
pub(crate) fn collect_supervisor(record: &JobRecord) -> bool {
    let supervisor = record.supervisor();
    if matches!(supervisor.start(), ProcessStart::Unavailable)
        || start_until_waited(supervisor.pid()) != *supervisor.start()
    {
        return false;
    }
    reap_one(supervisor.pid()) == Look::Running
}

/// What one look for a child found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    /// The child had exited, and is now waited for.
    Reaped,
    /// The child has not exited.
    Running,
    /// The process is no child of this process, or there is no such process.
    NotOurs,
}

/// Waits, without blocking, for the one process `pid`, and says what it found.
#[must_use]
pub(crate) fn reap_one(pid: u32) -> Look {
    let Some(pid) = pid_of(pid) else {
        return Look::NotOurs;
    };
    loop {
        match waitpid(Some(pid), WaitOptions::NOHANG) {
            Ok(Some(_)) => return Look::Reaped,
            Ok(None) => return Look::Running,
            // EXPLICIT: an interrupted wait is retried by the loop
            Err(Errno::INTR) => {}
            Err(_) => return Look::NotOurs,
        }
    }
}
