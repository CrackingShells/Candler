//! Finding and killing the processes a run left behind: by the marker in their environment, and,
//! after the job, by having been reparented to this subreaper. Every signal goes through the
//! guard, one process id at a time. Which processes a marker sweep signals is a pure decision over
//! the processes it was handed and what was read of them.

#[cfg(test)]
mod tests;

use std::sync::Arc;

use candler_schemas::execution::{EventPayload, StopStep, StrayProcess};
use candler_schemas::primitives::Marker;
use candler_schemas::process::ProcessStart;
use rustix::process::Signal;

use super::reap::{Look, reap_by_pid, reap_one};
use crate::supervise::signal::{Caller, Guard, ProcFacts, SignalError, caller, read_facts};
use crate::supervise::stop::StraySweeper;
use crate::supervise::{EventSink, Supervisor, now};

/// The process ids that `/proc` lists; none where there is no `/proc`.
fn listed_pids() -> Vec<u32> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter_map(|entry| entry.file_name().to_str()?.parse::<u32>().ok())
        .collect()
}

/// Records the sweep step of `pid`, with what came of it as its outcome.
// TRAIT_OBJECT: the sink is the job's event log, or a fake in tests
fn record_step(sink: &dyn EventSink, pid: u32, start: &ProcessStart, outcome: String) {
    let Ok(at) = now() else {
        return;
    };
    // BORROW: .clone() gives the event its own start
    let step =
        EventPayload::process_stop_step(pid, start.clone(), StopStep::Sweep, at, Some(outcome));
    if let Ok(payload) = step {
        sink.emit(None, payload);
    }
}

/// Whether the signal killed the process. A process already gone was not killed by it, and a
/// refusal is recorded to `sink` and kills nothing.
fn killed(
    // TRAIT_OBJECT: the sink is the job's event log, or a fake in tests
    sink: Option<&dyn EventSink>,
    pid: u32,
    start: &ProcessStart,
    sent: Result<(), SignalError>,
) -> bool {
    match sent {
        Ok(()) => true,
        Err(SignalError::Gone) => false,
        Err(error) => {
            if let Some(sink) = sink {
                record_step(sink, pid, start, error.to_string());
            }
            false
        }
    }
}

/// The sweeper a job's supervisor installs: on Linux it reads the environment of every process
/// of the same user and kills the ones whose `CANDLER_RUN` is the marker exactly. Elsewhere it
/// finds nothing.
pub(crate) struct ProcMarkerSweeper {
    guard: Arc<Guard>,
    // TRAIT_OBJECT: the sink is the job's log, or none
    events: Option<Arc<dyn EventSink>>,
}

impl ProcMarkerSweeper {
    /// A sweeper that kills through `guard`.
    #[must_use]
    pub(crate) const fn new(guard: Arc<Guard>) -> Self {
        Self {
            guard,
            events: None,
        }
    }

    /// The same sweeper, recording each refusal of the guard to `events`.
    #[must_use]
    // TRAIT_OBJECT: the sink is the job's log
    pub(crate) fn with_events(mut self, events: Arc<dyn EventSink>) -> Self {
        self.events = Some(events);
        self
    }
}

/// What one sweep decides from: the caller, the processes that were listed with what was read of
/// each, and the groups the supervisor holds.
struct SweepFacts {
    /// The caller's own process group and process id.
    caller: Caller,
    /// The user that owns the caller; `None` when the caller cannot be read.
    caller_uid: Option<u32>,
    /// Each listed process id, in listing order, with its facts when they could be read.
    listed: Vec<(u32, Option<ProcFacts>)>,
    /// The groups of the children this supervisor holds.
    held: Vec<u32>,
}

/// The processes of `facts` that a sweep of `marker` signals, with the start each was read with:
/// those that carry the marker exactly, that belong to the caller's user, and that are not in
/// the caller's own group or in a group the supervisor holds. A group the supervisor holds is a
/// live child of its own: the group signal of its ladder ends it, and the tokio runtime that owns
/// it waits for it. A caller that cannot be read sweeps nothing.
fn decide_sweep(marker: &str, facts: &SweepFacts) -> Vec<(u32, ProcessStart)> {
    let Some(uid) = facts.caller_uid else {
        return Vec::new();
    };
    let mut chosen = Vec::new();
    for (pid, read) in &facts.listed {
        if *pid <= 1 || *pid == facts.caller.pid {
            continue;
        }
        let Some(read) = read else {
            continue;
        };
        let carries = read.marker.as_deref() == Some(marker);
        if !carries
            || read.uid != uid
            || read.group == facts.caller.group
            || facts.held.contains(&read.group)
        {
            continue;
        }
        // BORROW: .clone() gives the choice its own start
        chosen.push((*pid, read.start.clone()));
    }
    chosen
}

impl StraySweeper for ProcMarkerSweeper {
    fn sweep(&self, marker: &Marker) -> Vec<StrayProcess> {
        let caller = caller();
        let listed = listed_pids()
            .into_iter()
            .map(|pid| (pid, read_facts(pid)))
            .collect();
        let facts = SweepFacts {
            caller,
            caller_uid: read_facts(caller.pid).map(|own| own.uid),
            listed,
            held: self.guard.held_groups(),
        };
        let mut dead = Vec::new();
        // BORROW: .as_str() compares the marker exactly, never by prefix
        for (pid, start) in decide_sweep(marker.as_str(), &facts) {
            let sent = self.guard.signal_marked(pid, &start, marker, Signal::KILL);
            let sink = self.events.as_deref();
            if killed(sink, pid, &start, sent)
                && let Ok(stray) = StrayProcess::new(pid, start)
            {
                dead.push(stray);
            }
        }
        let _reaped = reap_by_pid(&dead);
        dead
    }
}

/// The processes that have exited, that this process is the parent of, and that are not a leader
/// this supervisor spawned: such a leader belongs to the runtime that spawned it, which waits
/// for it.
fn zombies(guard: &Guard) -> Vec<(u32, ProcessStart)> {
    let own_pid = caller().pid;
    let mut found = Vec::new();
    for pid in listed_pids() {
        if pid <= 1 || pid == own_pid {
            continue;
        }
        let Some(facts) = read_facts(pid) else {
            continue;
        };
        let held_leader = facts.group == pid && guard.holds(pid);
        if facts.parent == own_pid && facts.state == 'Z' && !held_leader {
            found.push((pid, facts.start));
        }
    }
    found
}

/// Waits, without blocking, for every process that `zombies` finds, once: for a moment when no
/// spawn is in flight. Each wait names one process id. Reaping sends no signal. Returns how many
/// were reaped.
#[must_use]
pub(crate) fn reap_zombies(guard: &Guard) -> usize {
    zombies(guard)
        .into_iter()
        .filter(|(pid, _)| reap_one(*pid) == Look::Reaped)
        .count()
}

/// Waits for the processes that `zombies` finds now and found, with the same start, in
/// `previous`, and leaves `previous` holding the ones seen now and not reaped. A child that
/// exits between its spawn and its entry in the table is either in the table a tick later, and
/// then not found, or already waited for by the runtime that spawned it; it is never taken in
/// the tick that first sees it. Returns how many were reaped.
#[must_use]
pub(crate) fn reap_confirmed(guard: &Guard, previous: &mut Vec<(u32, ProcessStart)>) -> usize {
    let now = zombies(guard);
    let mut reaped = 0;
    let mut kept = Vec::new();
    for seen in now {
        if previous.contains(&seen) && reap_one(seen.0) == Look::Reaped {
            reaped += 1;
        } else {
            kept.push(seen);
        }
    }
    *previous = kept;
    reaped
}

/// Kills, once the last run is sealed, every process that was reparented to this subreaper and
/// that no group of the supervisor holds, each through `Guard::signal_adopted`, and reaps it
/// by process id. A process the guard refuses, such as one without the marker, is recorded and
/// left alive. Returns the processes killed.
#[must_use]
// TRAIT_OBJECT: the sink is the job's event log, or a fake in tests
pub fn sweep_orphans(supervisor: &Supervisor, sink: &dyn EventSink) -> Vec<StrayProcess> {
    let guard = supervisor.guard();
    let own_pid = caller().pid;
    let mut dead = Vec::new();
    for pid in listed_pids() {
        if pid <= 1 || pid == own_pid {
            continue;
        }
        let Some(facts) = read_facts(pid) else {
            continue;
        };
        if facts.parent != own_pid || guard.holds(facts.group) {
            continue;
        }
        let sent = guard.signal_adopted(pid, &facts.start, Signal::KILL);
        if killed(Some(sink), pid, &facts.start, sent) {
            // BORROW: the step owns its outcome
            record_step(sink, pid, &facts.start, "killed as an orphan".to_owned());
            if let Ok(stray) = StrayProcess::new(pid, facts.start) {
                dead.push(stray);
            }
        }
    }
    let _reaped = reap_by_pid(&dead);
    let _zombies = reap_zombies(&guard);
    dead
}
