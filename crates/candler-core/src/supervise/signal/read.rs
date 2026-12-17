//! The reader of the signal guard: what the operating system says about the caller, about a
//! process and about a group, gathered as the facts the rules of `decide` are decided from. A
//! failed read is an absent fact; no rule is applied here.

use rustix::io::Errno;
use rustix::process::{getpgrp, getpid, test_kill_process, test_kill_process_group};

use super::decide::{Caller, GroupFacts, Held, StrayFacts};
use super::{Entry, ProcFacts};
#[cfg(target_os = "linux")]
use crate::supervise::platform::read_proc_stat;
use crate::supervise::platform::{pid_of, process_start};

/// Whether a process with this id exists. A zombie exists until its parent reaps it, and a
/// process of another user exists too: the system answers `EPERM`. Signal 0 is sent; nothing is
/// delivered.
pub(crate) fn process_exists(pid: u32) -> bool {
    let Some(target) = pid_of(pid) else {
        return false;
    };
    // EXPLICIT: signal 0 delivers nothing; the call only asks whether the process exists
    match test_kill_process(target) {
        Ok(()) => true,
        Err(error) => error == Errno::PERM,
    }
}

/// Whether the process group `pgid` has a member. A zombie is a member until its parent reaps
/// it. Signal 0 is sent; nothing is delivered.
pub(crate) fn group_exists(pgid: u32) -> bool {
    let Some(target) = pid_of(pgid) else {
        return false;
    };
    // EXPLICIT: signal 0 delivers nothing; the call only asks whether a member exists
    match test_kill_process_group(target) {
        Ok(()) => true,
        Err(error) => error == Errno::PERM,
    }
}

/// The number of a process id as the unsigned type of this crate, or 0.
fn raw(pid: rustix::process::Pid) -> u32 {
    u32::try_from(pid.as_raw_nonzero().get()).unwrap_or(0)
}

/// The caller's own process group and process id.
pub(crate) fn caller() -> Caller {
    Caller {
        group: raw(getpgrp()),
        pid: raw(getpid()),
    }
}

/// The name of the variable that carries a run's marker.
#[cfg(target_os = "linux")]
const MARKER_VARIABLE: &str = "CANDLER_RUN";

/// The value of `CANDLER_RUN` in the text of the environment of a process: entries are separated
/// by NUL and the first entry of the name wins, as `getenv` reads it.
#[cfg(target_os = "linux")]
fn marker_in(environ: &[u8]) -> Option<String> {
    environ.split(|byte| *byte == 0).find_map(|entry| {
        let text = std::str::from_utf8(entry).ok()?;
        let (name, value) = text.split_once('=')?;
        // BORROW: .to_owned() gives the facts their own text
        (name == MARKER_VARIABLE).then(|| value.to_owned())
    })
}

/// Reads the facts of `pid` from `/proc`; `None` when the process is gone or not readable.
#[cfg(target_os = "linux")]
pub(crate) fn read_facts(pid: u32) -> Option<ProcFacts> {
    use std::os::unix::fs::MetadataExt;
    let stat = read_proc_stat(pid)?;
    let began = process_start(pid);
    let uid = std::fs::metadata(format!("/proc/{pid}")).ok()?.uid();
    let marker = std::fs::read(format!("/proc/{pid}/environ"))
        .ok()
        .and_then(|environ| marker_in(&environ));
    // The process may have been replaced while it was read: the start is read last again.
    (process_start(pid) == began).then_some(ProcFacts {
        start: began,
        parent: stat.parent,
        group: stat.group,
        uid,
        marker,
        state: stat.state,
    })
}

/// Without `/proc` no process can be inspected, so every signal to a process this supervisor did
/// not spawn is refused.
#[cfg(not(target_os = "linux"))]
pub(crate) fn read_facts(pid: u32) -> Option<ProcFacts> {
    let _ = pid;
    None
}

/// The facts of the group `pgid` the table holds as `entry`: its leader and its members now.
pub(super) fn group_facts(entry: Option<&Entry>) -> GroupFacts {
    GroupFacts {
        caller: caller(),
        held: entry.map(|entry| Held {
            // BORROW: .clone() gives the facts their own start
            recorded: entry.start.clone(),
            leader_exists: process_exists(entry.pid),
            leader_start: process_start(entry.pid),
            group_populated: group_exists(entry.pgid),
        }),
    }
}

/// The facts of the process `pid` and of the caller, for a signal to a stray; the leader of the
/// stray's group is read too when `with_leader` is set and the group is another process's.
pub(super) fn stray_facts(pid: u32, with_leader: bool) -> StrayFacts {
    let caller = caller();
    let target = read_facts(pid);
    let leader = target
        .as_ref()
        .filter(|facts| with_leader && facts.group != pid)
        .and_then(|facts| read_facts(facts.group));
    StrayFacts {
        caller,
        target,
        caller_facts: read_facts(caller.pid),
        leader,
    }
}
