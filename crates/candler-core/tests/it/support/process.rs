//! Real processes a guard spawns: the cleanup that leaves none behind, and a child that logs the
//! signals it receives. Helpers only: builders and probes, never expected values.
use std::fs;
use std::path::{Path, PathBuf};

use candler_core::supervise::platform::process_start;
use candler_schemas::process::{ChildRecord, ProcessStart};
use candler_test_std::wait::{HANG, until};
use rustix::process::{Pid, Signal, getpgrp, kill_process, kill_process_group};

/// Kills, when it goes out of scope, each group a supervisor recorded under `dir` that the
/// recorded process still leads, so a failed assertion leaves no process. A group is signalled
/// only when its record's leader still has the start time the record names, and never when it is
/// 0 or 1 or the test's own.
pub struct KillGroups {
    dir: PathBuf,
}

impl KillGroups {
    /// A cleanup over the records the supervisor of the test writes to `dir`.
    #[must_use]
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
        }
    }
}

impl Drop for KillGroups {
    fn drop(&mut self) {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return;
        };
        for entry in entries.flatten() {
            let record = fs::read(entry.path())
                .ok()
                .and_then(|bytes| serde_json::from_slice::<ChildRecord>(&bytes).ok());
            let Some(record) = record else {
                continue;
            };
            let group = i32::try_from(record.pgid()).ok().and_then(Pid::from_raw);
            if let Some(group) = group
                && record.pgid() > 1
                && group != getpgrp()
                // An unreadable start equals any other unreadable start, so it identifies nothing.
                && *record.start() != ProcessStart::Unavailable
                && process_start(record.pid()) == *record.start()
            {
                // EXPLICIT: group kill of a group this test's supervisor spawned, re-verified by
                // the leader's start time
                let _ = kill_process_group(group, Signal::KILL);
            }
        }
    }
}

/// Kills, when it goes out of scope, each process that still has the start time it was noted
/// with, so a failed assertion leaves no process. It signals one process id at a time, never a
/// group, and never 0, 1 or the test process.
pub struct KillPids(pub Vec<(u32, ProcessStart)>);

impl Drop for KillPids {
    fn drop(&mut self) {
        for (pid, start) in &self.0 {
            let target = i32::try_from(*pid).ok().and_then(Pid::from_raw);
            if let Some(target) = target
                && *pid > 1
                && *pid != std::process::id()
                // An unreadable start equals any other unreadable start, so it identifies nothing.
                && *start != ProcessStart::Unavailable
                && process_start(*pid) == *start
            {
                // EXPLICIT: single-pid kill of a process this test spawned, re-verified by its start time
                let _ = kill_process(target, Signal::KILL);
            }
        }
    }
}

/// The argv of a child that logs each `TERM` it receives to `log` and goes on running: it traps
/// `TERM`, writes `<log>.ready` once the trap is set, and loops over short sleeps, so only `KILL`
/// ends it. The process that runs it is the leader of the group the supervisor gives it.
#[must_use]
pub fn trapping_argv(log: &Path) -> Vec<String> {
    let script = r#"trap 'echo TERM >> "$0"' TERM; : > "$0.ready"; while :; do sleep 0.05; done"#;
    vec![
        "sh".to_owned(),   // BORROW: .to_owned() makes the owned argument
        "-c".to_owned(),   // BORROW: .to_owned() makes the owned argument
        script.to_owned(), // BORROW: .to_owned() makes the owned argument
        log.display().to_string(),
    ]
}

/// Waits until the trap of the child that logs to `log` is set, so a signal sent after this
/// returns is caught and not fatal.
pub fn await_trap(log: &Path) {
    let ready = PathBuf::from(format!("{}.ready", log.display()));
    until("the trap of the child to be set", HANG, || ready.exists());
}

/// The signals the child that logs to `log` has caught, one name per line; none when it caught
/// nothing.
#[must_use]
pub fn caught(log: &Path) -> Vec<String> {
    fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned) // BORROW: .to_owned() makes the owned line
        .collect()
}
