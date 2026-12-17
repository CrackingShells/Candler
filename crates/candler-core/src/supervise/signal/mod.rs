//! Signal delivery: the one place this crate sends a signal or probes a process with one.
//!
//! A `Guard` signals a process group only if this supervisor spawned it and still holds it in
//! its table, and only after the leader's process id and start time are read again from the
//! operating system and match. Everything else is refused, and a refusal sends nothing. As a
//! second layer the guard refuses group numbers 0 and 1 and numbers that do not fit a process id
//! (`kill(-1, sig)` signals every process the user owns), the caller's own process group, and the
//! caller's own process id.
//!
//! The rules are a pure decision over facts (`decide`), gathered right before each signal by a thin
//! reader of the operating system (`read`); the `Guard` reads, decides and then acts. The only code
//! that calls a `kill` function of `rustix` is `OsSignaller` and the two existence probes of
//! `read`. With the `test-support` feature, tests replace the signaller with a recording fake, so
//! that the logic of the escalation is checked without a signal being sent. Without the feature
//! this module is private to the crate.

mod decide;
mod read;
#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use candler_schemas::primitives::Marker;
use candler_schemas::process::ProcessStart;
use rustix::io::Errno;
use rustix::process::{Pid, Signal, kill_process, kill_process_group};

pub(crate) use self::decide::Caller;
use self::decide::{GroupVerdict, NOT_A_GROUP, NOT_A_STRAY, StrayVerdict};
pub(crate) use self::read::{caller, group_exists, process_exists, read_facts};
use super::platform::pid_of;

/// Delivers a signal to a process group. Implemented by `OsSignaller` for production and by a
/// recording fake in tests; no other type sends a signal.
pub trait Signaller: Send + Sync {
    /// Sends `signal` to every member of the process group `group`.
    ///
    /// # Errors
    /// The system's error, `ESRCH` when the group has no member.
    fn signal_group(&self, group: Pid, signal: Signal) -> Result<(), Errno>;

    /// Sends `signal` to the one process `pid`, never to its group. The default delivers
    /// nothing and answers `ENOSYS`, so a signaller that does not override it cannot signal a
    /// process by accident.
    ///
    /// # Errors
    /// The system's error, `ESRCH` when the process does not exist.
    fn signal_process(&self, pid: Pid, signal: Signal) -> Result<(), Errno> {
        let _ = (pid, signal);
        Err(Errno::NOSYS)
    }
}

/// The signaller of production: `killpg`.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct OsSignaller;

impl Signaller for OsSignaller {
    fn signal_group(&self, group: Pid, signal: Signal) -> Result<(), Errno> {
        kill_process_group(group, signal)
    }

    fn signal_process(&self, pid: Pid, signal: Signal) -> Result<(), Errno> {
        kill_process(pid, signal)
    }
}

/// Why a signal was not delivered.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SignalError {
    /// The guard refused the group and sent nothing.
    Refused {
        /// Which rule refused it.
        detail: &'static str,
    },
    /// The group has no member.
    Gone,
    /// The system failed the signal.
    Failed {
        /// The system's error.
        detail: String,
    },
}

impl fmt::Display for SignalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused { detail } => write!(f, "refused: {detail}"),
            Self::Gone => f.write_str("the group has no member"),
            Self::Failed { detail } => write!(f, "failed: {detail}"),
        }
    }
}

/// What the operating system says about one process right now: the facts the rules of
/// [`Guard::signal_marked`] and [`Guard::signal_adopted`] are decided from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcFacts {
    /// When the process started.
    pub start: ProcessStart,
    /// The process id of its parent.
    pub parent: u32,
    /// Its process group.
    pub group: u32,
    /// The user that owns it.
    pub uid: u32,
    /// The value of `CANDLER_RUN` in its environment, if it has one and it can be read.
    pub marker: Option<String>,
    /// Its state letter, as `/proc/<pid>/stat` gives it: `Z` for a process that has exited and
    /// has not been waited for.
    pub state: char,
}

/// The marker of one control call, such as one `docker` client run: `control-<pid>-<n>`, with
/// the process id of the caller and a number that no other call of the process shares. A marker
/// shared by two live calls would let the sweep after one of them end the other.
#[must_use]
pub fn control_marker() -> Marker {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let seq = NEXT.fetch_add(1, Ordering::Relaxed);
        let text = format!("control-{}-{seq}", std::process::id());
        // EXPLICIT: the text always fits the grammar of a marker; the loop ends on its first pass
        if let Ok(marker) = text.parse::<Marker>() {
            return marker;
        }
    }
}

/// A child this supervisor spawned: its leader and the leader's start time.
#[derive(Debug, Clone)]
struct Entry {
    pid: u32,
    pgid: u32,
    start: ProcessStart,
}

/// The table of children and the signaller that may signal them.
pub struct Guard {
    // TRAIT_OBJECT: production sends real signals, tests record them
    signaller: Arc<dyn Signaller>,
    table: Mutex<Vec<Entry>>,
}

impl fmt::Debug for Guard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Guard").finish_non_exhaustive()
    }
}

impl Guard {
    /// A guard with an empty table that signals through `signaller`.
    // TRAIT_OBJECT: production sends real signals, tests record them
    pub fn new(signaller: Arc<dyn Signaller>) -> Self {
        Self {
            signaller,
            table: Mutex::new(Vec::new()),
        }
    }

    /// Records a child this supervisor spawned. The child leads the group it was started in, so
    /// its group id is its process id. The table never holds a number that
    /// [`Guard::signal_group`] would refuse on sight: 0, 1, a number that does not fit a process
    /// id, the caller's own process group and the caller's own process id.
    ///
    /// # Errors
    /// [`SignalError::Refused`] for such a number; the table is left as it was.
    pub fn register(&self, pid: u32, start: ProcessStart) -> Result<(), SignalError> {
        decide::decide_register(pid, caller()).map_err(|detail| SignalError::Refused { detail })?;
        self.insert(Entry {
            pid,
            pgid: pid,
            start,
        });
        Ok(())
    }

    /// Puts `entry` in the table, replacing the one for the same leader.
    fn insert(&self, entry: Entry) {
        let mut table = self.table.lock().unwrap_or_else(PoisonError::into_inner);
        table.retain(|held| held.pid != entry.pid);
        table.push(entry);
    }

    /// Whether the table holds a group led by `pgid`.
    pub fn holds(&self, pgid: u32) -> bool {
        let table = self.table.lock().unwrap_or_else(PoisonError::into_inner);
        table.iter().any(|entry| entry.pgid == pgid)
    }

    /// The groups the table holds now.
    pub(crate) fn held_groups(&self) -> Vec<u32> {
        let table = self.table.lock().unwrap_or_else(PoisonError::into_inner);
        table.iter().map(|entry| entry.pgid).collect()
    }

    /// Sends `signal` to every group in the table, each through [`Guard::signal_group`], and
    /// ignores what comes back: this is how a test cleans up after itself.
    #[cfg(feature = "test-support")]
    pub fn signal_all(&self, signal: Signal) {
        for pgid in self.held_groups() {
            let _ = self.signal_group(pgid, signal);
        }
    }

    /// Drops a child that has ended.
    pub fn forget(&self, pid: u32) {
        let mut table = self.table.lock().unwrap_or_else(PoisonError::into_inner);
        table.retain(|entry| entry.pid != pid);
    }

    /// Sends `signal` to the one process `pid`, for a process that left its group, if its
    /// environment carries exactly `marker` in `CANDLER_RUN`. Everything is read again from the
    /// operating system right before the signal: the process's start time must be `start`, its
    /// marker must be `marker`, and its user must be the caller's. A marker found by an earlier
    /// scan is not enough.
    ///
    /// # Errors
    /// [`SignalError::Refused`] when a rule refuses, with nothing sent; [`SignalError::Gone`] when
    /// the process does not exist; [`SignalError::Failed`] for any other system error.
    pub fn signal_marked(
        &self,
        pid: u32,
        start: &ProcessStart,
        marker: &Marker,
        signal: Signal,
    ) -> Result<(), SignalError> {
        let facts = read::stray_facts(pid, false);
        match decide::decide_marked(pid, start, marker, &facts) {
            StrayVerdict::Refuse(detail) => Err(SignalError::Refused { detail }),
            StrayVerdict::Send { .. } => self.deliver_process(pid, signal),
        }
    }

    /// Sends `signal` to the one process `pid` that this process adopted as a subreaper, and to
    /// its process group only when the group's leader passes the same checks. Right before the
    /// signal the process is read again: its start time must be `start` and no earlier than the
    /// caller's own, its parent must be the caller, its environment must carry a well-formed
    /// `CANDLER_RUN`, and its user must be the caller's. A group is signalled only for a leader
    /// that passes, never because one member did. The caller reaps with `waitpid(pid)`.
    ///
    /// # Errors
    /// [`SignalError::Refused`] when a rule refuses, with nothing sent; [`SignalError::Gone`] when
    /// the process does not exist; [`SignalError::Failed`] for any other system error.
    pub fn signal_adopted(
        &self,
        pid: u32,
        start: &ProcessStart,
        signal: Signal,
    ) -> Result<(), SignalError> {
        // The group is decided before anything is sent: its leader is read and checked now.
        let facts = read::stray_facts(pid, true);
        let group = match decide::decide_adopted(pid, start, &facts) {
            StrayVerdict::Refuse(detail) => return Err(SignalError::Refused { detail }),
            StrayVerdict::Send { group } => group.and_then(pid_of),
        };
        self.deliver_process(pid, signal)?;
        if let Some(group) = group {
            // EXPLICIT: the leader can exit between the check and this signal; the group's
            // members keep its id reserved, and a group that is already empty is not an error
            let _ = self.signaller.signal_group(group, signal);
        }
        Ok(())
    }

    /// Delivers `signal` to the one process `pid`, reading the system's answer. The decision has
    /// passed only a number that names a process.
    fn deliver_process(&self, pid: u32, signal: Signal) -> Result<(), SignalError> {
        let Some(target) = pid_of(pid) else {
            return Err(SignalError::Refused {
                detail: NOT_A_STRAY,
            });
        };
        match self.signaller.signal_process(target, signal) {
            Ok(()) => Ok(()),
            Err(error) if error == Errno::SRCH => Err(SignalError::Gone),
            Err(error) => Err(SignalError::Failed {
                detail: error.to_string(),
            }),
        }
    }

    /// Sends `signal` to the process group `pgid` if every rule allows it.
    ///
    /// # Errors
    /// [`SignalError::Refused`] when a rule refuses, with nothing sent; [`SignalError::Gone`]
    /// when the group has no member; [`SignalError::Failed`] for any other system error.
    pub fn signal_group(&self, pgid: u32, signal: Signal) -> Result<(), SignalError> {
        let entry = {
            let table = self.table.lock().unwrap_or_else(PoisonError::into_inner);
            table.iter().find(|entry| entry.pgid == pgid).cloned() // BORROW: .cloned() releases the table before the reads
        };
        let facts = read::group_facts(entry.as_ref());
        // EXPLICIT: one race remains. The last member can exit and the id can be reused between
        // the read of the group and the signal below; the window is the two calls, and it exists
        // only for a leader that was reaped while its group lived.
        match decide::decide_group(pgid, &facts) {
            GroupVerdict::Refuse(detail) => return Err(SignalError::Refused { detail }),
            GroupVerdict::Gone => return Err(SignalError::Gone),
            GroupVerdict::Send => {}
        }
        let Some(target) = pid_of(pgid) else {
            return Err(SignalError::Refused {
                detail: NOT_A_GROUP,
            });
        };
        match self.signaller.signal_group(target, signal) {
            Ok(()) => Ok(()),
            Err(error) if error == Errno::SRCH => Err(SignalError::Gone),
            Err(error) => Err(SignalError::Failed {
                detail: error.to_string(),
            }),
        }
    }
}
