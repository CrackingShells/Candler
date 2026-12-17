//! Guards for the signal guard over real processes: the reader of the system, the table, and the
//! delivery of a signal and of the system's answer. The rules themselves are held over made-up
//! facts by `src/supervise/signal/tests.rs`. The only signaller here is a recording fake, so a
//! mutated guard cannot signal anything; the only processes are `sleep` leaders that the test
//! ends. Mutations of the guard or of a process or group number are run against this binary alone.
//! The reader of `/proc/<pid>/stat` and `/proc/<pid>/status` is held here too: which fields it
//! reads whatever the command name holds, and that it refuses files that name another process.
#![cfg(test)]

use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::sync::{Arc, Mutex, PoisonError};

use candler_core::supervise::platform::{ProcFile, ProcStat, process_start, read_proc_checked};
use candler_core::supervise::signal::{Guard, SignalError, Signaller, control_marker};
use candler_schemas::process::ProcessStart;
use rustix::io::Errno;
use rustix::process::{Pid, Signal};

/// Records each group it is asked to signal, signals nothing and answers `reply`. It does not
/// signal single processes: the default answers `ENOSYS`.
struct Fake {
    calls: Mutex<Vec<(i32, i32)>>,
    reply: Result<(), Errno>,
}

impl Signaller for Fake {
    fn signal_group(&self, group: Pid, signal: Signal) -> Result<(), Errno> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((group.as_raw_nonzero().get(), signal.as_raw()));
        self.reply
    }
}

impl Fake {
    fn calls(&self) -> Vec<(i32, i32)> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone() // BORROW: .clone() copies the log out of the lock
    }
}

/// A live process that leads a group of its own, ended when it is dropped.
struct Leader(Child);

impl Leader {
    /// Starts a `sleep` in a process group of its own.
    fn start() -> Self {
        let child = Command::new("sleep")
            .arg("60")
            .process_group(0)
            .spawn()
            .expect("sleep starts");
        Self(child)
    }

    /// The process id of the leader, which is also its group.
    fn pid(&self) -> u32 {
        self.0.id()
    }

    /// Ends the leader and waits for it, so that its id names nothing.
    fn end(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Drop for Leader {
    fn drop(&mut self) {
        self.end();
    }
}

/// A guard over a fresh fake that answers `reply` to every signal.
fn replying_guard(reply: Result<(), Errno>) -> (Guard, Arc<Fake>) {
    let fake = Arc::new(Fake {
        calls: Mutex::new(Vec::new()),
        reply,
    });
    // TRAIT_OBJECT: the guard takes its signaller as a trait object
    let signaller: Arc<dyn Signaller> = fake.clone(); // BORROW: .clone() shares the fake with the test
    (Guard::new(signaller), fake)
}

/// A start that is not the start of the process it was read from.
fn other_start(start: &ProcessStart) -> ProcessStart {
    if matches!(start, ProcessStart::Unavailable) {
        return ProcessStart::Unavailable;
    }
    let mut json = serde_json::to_value(start).expect("JSON");
    let field = if json.get("usec").is_some() {
        "usec"
    } else {
        "ticks"
    };
    let value = json
        .get(field)
        .and_then(serde_json::Value::as_u64)
        .expect("a number");
    if let Some(map) = json.as_object_mut() {
        // BORROW: .to_owned() makes the owned key the map holds
        map.insert(field.to_owned(), serde_json::json!(value.wrapping_add(1)));
    }
    serde_json::from_value(json).expect("a start")
}

/// Guards: I22 — a leader is signalled only while the table holds it and its start is the one it
/// was registered with, read again from the system; a group the table never held, or one it
/// forgot, is refused. Oracle: the fake's call log against a real leader whose start the test read;
/// the table's own answer to `holds`.
/// Bite: delete the `leader_start == held.recorded` comparison in `decide_group` (the other-start
/// row signals); make `forget` keep the entry (the forgotten row signals).
#[test]
fn a_held_group_is_signalled_once_and_a_forgotten_or_unverified_one_is_refused() {
    let leader = Leader::start();
    let pid = leader.pid();
    let start = process_start(pid);
    let refused = |got: &Result<(), SignalError>| matches!(got, Err(SignalError::Refused { .. }));

    // A leader registered with another start is not the process that was spawned.
    let (guard, fake) = replying_guard(Ok(()));
    assert_eq!(guard.register(pid, other_start(&start)), Ok(()));
    let got = guard.signal_group(pid, Signal::KILL);
    assert!(refused(&got), "a start that is not the leader's: {got:?}");
    assert_eq!(fake.calls(), Vec::<(i32, i32)>::new());

    // Another supervisor's table is another table.
    let (stranger, stranger_fake) = replying_guard(Ok(()));
    let got = stranger.signal_group(pid, Signal::KILL);
    assert!(refused(&got), "never held: {got:?}");
    assert_eq!(stranger_fake.calls(), Vec::<(i32, i32)>::new());

    // The positive control: a group the table holds with a true start is signalled, once, with
    // exactly that number.
    let (guard, fake) = replying_guard(Ok(()));
    assert_eq!(guard.register(pid, start), Ok(()));
    assert!(guard.holds(pid));
    assert_eq!(guard.signal_group(pid, Signal::TERM), Ok(()));
    assert_eq!(
        fake.calls(),
        vec![(i32::try_from(pid).expect("fits"), Signal::TERM.as_raw())]
    );

    guard.forget(pid);
    assert!(!guard.holds(pid));
    let got = guard.signal_group(pid, Signal::KILL);
    assert!(refused(&got), "a forgotten group: {got:?}");
    assert_eq!(fake.calls().len(), 1, "a forgotten group was signalled");
}

/// Guards: I22 — numbers that name no group never enter the table, and the caller's own group is
/// never a child's. Oracle: POSIX kill(2) for pid <= 1 (`kill(-1, sig)` signals every process the
/// user owns); the real process id and group of the test process.
/// Bite: delete the `pid == caller.group || pid == caller.pid` refusal in `decide_register`.
#[test]
fn the_table_never_holds_a_number_no_child_leads() {
    let (guard, _fake) = replying_guard(Ok(()));
    let own_pid = std::process::id();
    let own_group = rustix::process::getpgrp().as_raw_nonzero().get();
    for (label, number) in [
        ("zero", 0),
        ("init", 1),
        ("minus one as a raw u32", u32::MAX),
        ("a negative number as a raw u32", 0xFFFF_FFF0),
        ("own group", u32::try_from(own_group).expect("positive")),
        ("own pid", own_pid),
    ] {
        let got = guard.register(number, ProcessStart::Unavailable);
        assert!(
            matches!(got, Err(SignalError::Refused { .. })),
            "register accepted {label}: {got:?}"
        );
        assert!(!guard.holds(number), "the table holds {label}");
    }
}

/// Guards: I22 — a group with no member reads `Gone` and nothing is sent to it; a signal the
/// system answers `ESRCH` reads `Gone`; any other system error is `Failed`, never `Gone` or a
/// refusal. Oracle: the fake's call log and its scripted answers; POSIX kill(2) for the meaning of
/// `ESRCH` (no such process) and `EPERM`. A process id above the largest the kernels allow
/// (4194304 on Linux) names no process, and a leader that was ended and waited for names none.
/// Bite: answer `Failed` for `ESRCH` in `Guard::signal_group`; drop the `group_populated` test in
/// `decide_group` (the ended leader is signalled).
#[test]
fn a_group_that_is_gone_reads_gone_and_a_system_error_reads_failed() {
    // No process has this id, so the table's group has no member.
    let (guard, fake) = replying_guard(Ok(()));
    let mut ended = Leader::start();
    let start = process_start(ended.pid());
    let gone = ended.pid();
    ended.end();
    assert_eq!(guard.register(gone, start), Ok(()));
    assert_eq!(
        guard.signal_group(gone, Signal::KILL),
        Err(SignalError::Gone)
    );
    assert_eq!(
        fake.calls(),
        Vec::<(i32, i32)>::new(),
        "a gone group was signalled"
    );

    // The leader is true and the system says the group vanished between the check and the signal.
    let leader = Leader::start();
    let start = process_start(leader.pid());
    let (guard, fake) = replying_guard(Err(Errno::SRCH));
    assert_eq!(guard.register(leader.pid(), start.clone()), Ok(())); // BORROW: .clone() seeds one start per row
    assert_eq!(
        guard.signal_group(leader.pid(), Signal::TERM),
        Err(SignalError::Gone)
    );
    assert_eq!(fake.calls().len(), 1, "the signal was not attempted");

    // Any other error is the system's, and says so.
    let (guard, fake) = replying_guard(Err(Errno::PERM));
    assert_eq!(guard.register(leader.pid(), start), Ok(()));
    let got = guard.signal_group(leader.pid(), Signal::TERM);
    assert!(
        matches!(&got, Err(SignalError::Failed { detail }) if !detail.is_empty()),
        "{got:?}"
    );
    assert_eq!(fake.calls().len(), 1);
}

/// Guards: I22 — no two control calls share a marker, so the sweep after one cannot end another.
/// Oracle: two markers read from `control_marker`; the documented form `control-<pid>-<n>`.
/// Bite: give `control_marker` a fixed value.
#[test]
fn no_two_control_calls_share_a_marker() {
    let (first, second) = (control_marker(), control_marker());
    assert_ne!(first, second, "two control calls share a marker");
    // BORROW: explicit .as_str() instead of Deref coercion
    assert!(first.as_str().starts_with("control-"));
}

/// The `.rs` files under `dir`.
fn rust_files(dir: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a directory lists").flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

/// The places in `text` that parse a marker from a string literal starting with `control`:
/// `Marker::from_str("control…")`, `"control…".parse`, or a `&str` constant of that value that
/// `Marker::from_str` or `.parse` takes.
fn control_literals(text: &str) -> Vec<String> {
    let direct =
        regex::Regex::new(r#"from_str\(\s*"control|"control[^"]*"\s*\.parse"#).expect("a pattern");
    let constant =
        regex::Regex::new(r#"(?:const|static|let)\s+(\w+)\s*(?::\s*&str\s*)?=\s*"control"#)
            .expect("a pattern");
    let mut found: Vec<String> = direct
        .find_iter(text)
        .map(|m| m.as_str().to_owned())
        .collect(); // BORROW: .to_owned() keeps the text
    for caps in constant.captures_iter(text) {
        // INDEX: group 1 is the name, which the pattern always captures
        let name = &caps[1];
        let taken = regex::Regex::new(&format!(
            r"from_str\(\s*{name}\b|\b{name}\s*\.parse|parse::<Marker>\(\s*{name}\b"
        ))
        .expect("a pattern");
        if taken.is_match(text) {
            found.push(name.to_owned()); // BORROW: .to_owned() keeps the name
        }
    }
    found
}

/// The control calls of the core carry the marker `control_marker` gives them, never a literal
/// they share.
///
/// Guards: I22 — no marker is parsed from a literal starting with `control` outside `control_marker`.
/// Oracle: the text of the source of the core, and a planted literal that must be found.
/// Bite: put `Marker::from_str(CONTROL_MARKER)` over a `"control"` constant back at one site.
#[test]
fn no_control_call_parses_a_shared_marker_literal() {
    let planted =
        "const CONTROL_MARKER: &str = \"control\";\nlet m = Marker::from_str(CONTROL_MARKER);";
    assert_eq!(
        control_literals(planted).len(),
        1,
        "the scan cannot see a planted literal"
    );
    assert_eq!(
        control_literals("let m = \"control\".parse::<Marker>();").len(),
        1
    );
    assert_eq!(
        control_literals("const CONTROL_ROLE: &str = \"control\";").len(),
        0
    );
    assert_eq!(
        control_literals("let shared = \"control\";\nlet m = Marker::from_str(shared);").len(),
        1,
        "the scan cannot see a planted `let` literal"
    );
    assert_eq!(
        control_literals("static SHARED: &str = \"control\";\nlet m = Marker::from_str(SHARED);")
            .len(),
        1,
        "the scan cannot see a planted `static` literal"
    );

    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    assert!(files.len() > 50, "the scan read {} files", files.len());
    let mut offending = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a source file");
        for hit in control_literals(&text) {
            offending.push(format!("{}: {hit}", file.display()));
        }
    }
    assert_eq!(offending, Vec::<String>::new());
}

/// The 20 fields that follow the command name (fields 3 to 22), from the state to `start`.
fn tail(state: &str, parent: u32, group: u32, start: u64) -> String {
    format!(
        "{state} {parent} {group} 4242 0 -1 4194560 100 0 0 0 1 2 0 0 20 0 1 0 {start} 1048576 256 18446744073709551615"
    )
}

/// The two files of a process as `read_proc_checked` asks for them: `stat` of process `stat_pid`
/// with its parent and group, and `status` of process `status_pid` with its parent and group.
fn pair(
    (stat_pid, stat_group): (u32, u32),
    (status_pid, status_group): (u32, u32),
    parent: u32,
    file: ProcFile,
) -> String {
    match file {
        ProcFile::Stat => format!("{stat_pid} (sleep) {}", tail("S", parent, stat_group, 5)),
        ProcFile::Status => {
            format!("Pid:\t{status_pid}\nPPid:\t{parent}\nNSpgid:\t{status_group}\n")
        }
    }
}

/// Guards: I22 — the parent, the group and the state of a process are read from the right
/// fields whatever its command name holds. Oracle: literal lines, each row's pid, state, parent,
/// group and start ticks chosen before the line was built.
/// Bite: `find(')')` in place of `rfind(')')`; a field index off by one.
#[test]
fn s4_proc_stat_reads_every_field_for_any_command_name() {
    let names: [(&str, &str); 7] = [
        ("plain", "sleep"),
        ("close then fields", "a) S 1 1 (b"),
        ("spaces", "tmux: server"),
        ("open parens", "(("),
        ("close parens", "))"),
        ("fifteen bytes", "abcdefghijklmno"),
        ("empty", ""),
    ];
    // (state, parent, group, start): distinct numbers, so a field read from the wrong place shows.
    let facts: [(char, u32, u32, u64); 3] = [
        ('S', 4_111, 4_222, 123_456),
        ('R', 7, 9, 0),
        ('Z', 1, 1, 18_446_744_073_709_551_615),
    ];
    for (label, name) in names {
        for (state, parent, group, start) in facts {
            let line = format!(
                "4242 ({name}) {}",
                tail(&state.to_string(), parent, group, start)
            );
            let stat = ProcStat::parse(&line).unwrap_or_else(|error| panic!("{label}: {error}"));
            assert_eq!(
                stat,
                ProcStat {
                    pid: 4242,
                    state,
                    parent,
                    group,
                    start_ticks: start
                },
                "{label}: {line}"
            );
        }
    }
    // A command name that holds a newline: the kernel escapes few bytes, so it is read as given.
    let line = format!("4242 (a\nb) {}", tail("S", 11, 12, 13));
    let stat = ProcStat::parse(&line).expect("a name with a newline");
    assert_eq!((stat.parent, stat.group, stat.start_ticks), (11, 12, 13));
}

/// Guards: I22 — files that name another process than the one asked for are refused, not read.
/// Oracle: readers whose `stat` names pid 4243, or whose `status` does, for the pid 4242 asked,
/// every other field agreeing.
/// Bite: replace the pid check (`stat.pid != pid || status.pid != pid`) with `if false`.
#[test]
fn s4_cross_check_refuses_files_that_name_another_pid() {
    let wrong_stat = read_proc_checked(4242, &|_, file| {
        Some(pair((4243, 4242), (4242, 4242), 5, file))
    });
    assert_eq!(wrong_stat, None, "stat of another pid");
    let wrong_status = read_proc_checked(4242, &|_, file| {
        Some(pair((4242, 4242), (4243, 4242), 5, file))
    });
    assert_eq!(wrong_status, None, "status of another pid");
    let right = read_proc_checked(4242, &|_, file| {
        Some(pair((4242, 4242), (4242, 4242), 5, file))
    });
    assert_eq!(
        right.map(|stat| stat.pid),
        Some(4242),
        "the control: both name 4242"
    );
}
