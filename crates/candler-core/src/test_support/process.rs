//! Real processes a guard spawns: the cleanup that leaves none behind, and a child that logs the
//! signals it receives. Helpers only: builders and probes, never expected values.
use std::fs;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use candler_core::supervise::platform::process_start;
use candler_schemas::process::{ChildRecord, ProcessStart};
use candler_test_std::wait::{HANG, until};
use rustix::process::{
    Pid, Signal, getpgrp, kill_process, kill_process_group, test_kill_process,
    test_kill_process_group,
};
use serde_json::Value;

/// Kills, when it goes out of scope, each group a supervisor recorded under `dir`, so a failed
/// assertion leaves no process. A group is signalled only when its record's leader still has the
/// start time the record names, or when the leader is gone (its process id is free) and the group
/// still has members, the window `Guard::signal_group` accepts; never when it is 0 or 1 or the
/// test's own.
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
            let pid = i32::try_from(record.pid()).ok().and_then(Pid::from_raw);
            let (Some(group), Some(pid)) = (group, pid) else {
                continue;
            };
            // An unreadable start equals any other unreadable start, so it identifies nothing.
            let led = *record.start() != ProcessStart::Unavailable
                && process_start(record.pid()) == *record.start();
            // A leader that is gone and whose id nobody took: the group may still have members.
            let orphaned =
                test_kill_process(pid).is_err() && test_kill_process_group(group).is_ok();
            if record.pgid() > 1 && group != getpgrp() && (led || orphaned) {
                // EXPLICIT: group kill of a group this test's supervisor spawned, re-verified by
                // the leader's start time or by the leader's id being free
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
/// `TERM`, writes `<log>.ready` once the trap is set, and loops over short sleeps for about two
/// minutes, so only `KILL` ends it in the time a guard needs. The process that runs it is the leader of the group the supervisor gives it.
#[must_use]
pub fn trapping_argv(log: &Path) -> Vec<String> {
    // The loop is bounded (about two minutes) so that a child a failed test leaves ends by itself.
    let script = r#"trap 'echo TERM >> "$0"' TERM; : > "$0.ready"; n=0; while [ $n -lt 2400 ]; do sleep 0.05; n=$((n+1)); done"#;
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

/// A trapping child the supervisor did not spawn, killed when it goes out of scope. It stands for
/// a process a wrong signal would hit: its log names each `TERM` it caught.
pub struct Bystander {
    child: Child,
    log: PathBuf,
    leads_group: bool,
}

impl Bystander {
    /// Starts it, in a group of its own when `leads_group` and in the test's group otherwise, and
    /// returns once its trap is set.
    #[must_use]
    pub fn spawn(log: &Path, leads_group: bool) -> Self {
        let argv = trapping_argv(log);
        let mut command = Command::new("sh");
        command.args(argv.iter().skip(1));
        if leads_group {
            command.process_group(0);
        }
        let child = command.spawn().expect("a bystander");
        let bystander = Self {
            child,
            log: log.to_path_buf(),
            leads_group,
        };
        await_trap(log);
        bystander
    }

    /// Its process id.
    #[must_use]
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    /// Whether it has not ended.
    pub fn alive(&mut self) -> bool {
        self.child.try_wait().expect("a status").is_none()
    }

    /// The signals it has caught.
    #[must_use]
    pub fn caught(&self) -> Vec<String> {
        caught(&self.log)
    }
}

impl Drop for Bystander {
    fn drop(&mut self) {
        if self.leads_group
            && let Some(group) = i32::try_from(self.child.id()).ok().and_then(Pid::from_raw)
        {
            // EXPLICIT: group kill of the group this test made for its own unreaped child
            let _ = kill_process_group(group, Signal::KILL);
        }
        // EXPLICIT: handle kill of this test's own unreaped child; no pid or group number is passed
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The value at `path` in `value`, or `Null`.
pub fn at<'a>(value: &'a Value, path: &[&str]) -> &'a Value {
    path.iter()
        .fold(value, |here, key| here.get(*key).unwrap_or(&Value::Null))
}

/// The one record file under `dir`, read and parsed, with the JSON it was parsed from.
pub fn only_record(dir: &Path) -> (PathBuf, Value, ChildRecord) {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("a record dir")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    assert_eq!(names.len(), 1, "record dir holds {names:?}");
    let path = dir.join(names.first().expect("a name"));
    let bytes = fs::read(&path).expect("a readable record");
    let json: Value = serde_json::from_slice(&bytes).expect("a JSON record");
    let record = serde_json::from_slice(&bytes).expect("a child record");
    (path, json, record)
}
