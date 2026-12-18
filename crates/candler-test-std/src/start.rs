//! When a process started, read from the operating system without the code under test: the
//! oracle for a guard that names a process by its id and its start time.
//!
//! The reader never calls Candler (this crate depends on `std` alone). On Linux it reads
//! `/proc/<pid>/stat` and the boot identifier; on macOS it asks `ps -o lstart=`, which reports
//! whole seconds, so a macOS [`Start`] has no microseconds and two starts in one second are equal.
//! That is enough to tell a process from a reused process id, which is all an oracle needs.

#[cfg(target_os = "macos")]
use std::process::Command;

/// The start time of a process as the system reports it. The variants mirror the forms a host
/// reports, not the type a record stores; a guard that compares with a record maps one onto the
/// other by hand.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Start {
    /// A Linux process: the boot it ran in and its start in clock ticks since that boot.
    Linux {
        /// The boot identifier, as `/proc/sys/kernel/random/boot_id` holds it.
        boot_id: String,
        /// Field 22 of `/proc/<pid>/stat`.
        ticks: u64,
    },
    /// A macOS process: whole seconds since the Unix epoch.
    Darwin {
        /// Seconds since the Unix epoch.
        sec: u64,
    },
    /// The process is gone or the host reports no start. It equals only itself, so a guard that
    /// needs a start asserts against it first.
    Unavailable,
}

/// The start of the process `pid` now, or [`Start::Unavailable`].
#[must_use]
pub fn of(pid: u32) -> Start {
    read(pid).unwrap_or(Start::Unavailable)
}

/// Whether the process `pid` is gone: the system reports no start for it, or the start it reports
/// is not the one `same` accepts (the number was taken by another process), or it is a zombie, a
/// process that has exited and waits for a parent to reap it. A zombie keeps its start time, and
/// under a PID 1 that does not reap (a container started without `--init`) it stays one.
#[must_use]
pub fn gone_unless(pid: u32, same: impl Fn(&Start) -> bool) -> bool {
    let now = of(pid);
    now == Start::Unavailable || !same(&now) || is_zombie(pid)
}

/// [`gone_unless`] for the process that started at `before`. A `before` of
/// [`Start::Unavailable`] reads every pid as gone: read `before` while the process is known to
/// live, or after the fact only where a live process would have given a start and failed the probe.
#[must_use]
pub fn gone(pid: u32, before: &Start) -> bool {
    gone_unless(pid, |now| now == before)
}

/// Whether `/proc/<pid>/stat` gives the state `Z`. The state is the first field after the last
/// `)`, since the command name may hold one. No `/proc` (macOS) reads as not a zombie.
fn is_zombie(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
        stat.rsplit_once(')')
            .and_then(|(_, rest)| rest.split_whitespace().next())
            .is_some_and(|state| state == "Z")
    })
}

#[cfg(target_os = "linux")]
fn read(pid: u32) -> Option<Start> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let boot_id = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    Some(Start::Linux {
        boot_id: boot_id.trim().to_owned(),
        ticks: ticks_of(&stat)?,
    })
}

#[cfg(target_os = "macos")]
fn read(pid: u32) -> Option<Start> {
    let said = run("ps", &["-o", "lstart=", "-p", &pid.to_string()])?;
    let said = said.trim();
    // `date -j` parses the text without setting the clock; `ps` prints local time.
    let epoch = run("date", &["-j", "-f", "%a %b %e %T %Y", said, "+%s"])?;
    Some(Start::Darwin {
        sec: epoch.trim().parse().ok()?,
    })
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn read(_pid: u32) -> Option<Start> {
    None
}

/// Runs `program` in the C locale and returns its standard output when it succeeds with some.
#[cfg(target_os = "macos")]
fn run(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    (output.status.success() && !text.trim().is_empty()).then_some(text)
}

/// Field 22 of a `/proc/<pid>/stat` line: the 20th word after the last `)`, which ends the command
/// name whatever characters that name holds.
#[cfg(any(target_os = "linux", test))]
fn ticks_of(line: &str) -> Option<u64> {
    let (_, rest) = line.rsplit_once(')')?;
    rest.split_whitespace().nth(19)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::{Start, of, ticks_of};

    /// Guards: the field the Linux reader takes from a stat line (field 22, after the last `)`),
    /// whatever the command name holds, and a line too short to have it.
    /// Oracle: lines written out by hand, each with its start chosen before the line was built.
    /// Bite: take the first `)` instead of the last, or the 19th word instead of the 20th.
    #[test]
    fn guard_start_ticks_come_from_field_22_after_the_last_paren() {
        let tail = |start: u64| {
            format!("S 1 2 3 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 {start} 1048576 256 99")
        };
        for (name, start) in [
            ("(sleep)", 123),
            ("(tmux: server)", 7),
            ("(a) (b)", 99),
            ("(x))", 0),
        ] {
            let line = format!("4242 {name} {}", tail(start));
            assert_eq!(ticks_of(&line), Some(start), "{line}");
        }
        assert_eq!(ticks_of("4242 (sleep) S 1 2 3"), None);
        assert_eq!(ticks_of("no command name"), None);
    }

    /// Guards: the reader names a live process and not a missing one, and reads the same start
    /// twice.
    /// Oracle: this test process is alive and a process id above any the kernels allow (past 2^22
    /// on Linux, 99999 on macOS) names none.
    /// Bite: a reader that answers for any id fails the second assert; one that never reads fails
    /// the first.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn guard_start_reads_a_live_process_and_no_other() {
        let own = std::process::id();
        let first = of(own);
        assert_ne!(first, Start::Unavailable);
        assert_eq!(of(own), first);
        assert_eq!(of(u32::MAX / 2), Start::Unavailable);
    }
}
