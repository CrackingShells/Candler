//! Guards for what `platform` reads about a process: the `/proc` stat and status readers (which
//! fields they read whatever the command name holds, and that they refuse files that name another
//! process), and the liveness of a child record, which compares the pid and the start time.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use candler_schemas::primitives::Marker;
use candler_schemas::process::ChildRecord;
use candler_test_std::wait::HANG;
use serde_json::{Value, json};

use super::{Liveness, ProcFile, ProcStat, liveness, process_start, read_proc_checked};
use crate::supervise::Supervisor;
use crate::supervise::spawn::SpawnRequest;
use crate::test_support::events::Silent;
use crate::test_support::process::KillGroups;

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

/// The value at `path` in `value`, or `Null`.
fn at<'a>(value: &'a Value, path: &[&str]) -> &'a Value {
    path.iter()
        .fold(value, |here, key| here.get(*key).unwrap_or(&Value::Null))
}

/// The one record file under `dir`, read and parsed, with the JSON it was parsed from.
fn only_record(dir: &Path) -> (PathBuf, Value, ChildRecord) {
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

/// Guards: I15 and PID reuse — a record whose start differs by one tick (or microsecond), whose start is unavailable, or whose pid names another live process reads `Gone` while the child runs; the true record reads `Alive` and then `Gone` once the child is dead. Oracle: hand-forged records built from the true one, and the OS for the child's life. Bite: compare the pid alone in `alive` (drop its start comparison).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_forged_record_does_not_read_alive() {
    // The test process stands in for another live process. On Linux a start time counts clock
    // ticks of 10 ms, and a test process can spawn its child within the tick it started in, so
    // the child is spawned at least 30 ms later: the two start times then differ by three ticks.
    tokio::time::sleep(Duration::from_millis(30)).await;
    let records = tempfile::tempdir().expect("a temp dir");
    let marker: Marker = "m1-supervisor-guard".parse().expect("a marker");
    let supervisor = Supervisor::new(Arc::new(Silent));
    let child = supervisor
        .spawn(
            SpawnRequest::builder()
                .argv(vec!["sleep".to_owned(), "30".to_owned()])
                .env(vec![("PATH".to_owned(), "/usr/bin:/bin".to_owned())])
                .marker(marker)
                .record_dir(records.path().to_path_buf())
                .build()
                .expect("a request"),
        )
        .expect("a child");
    let _cleanup = KillGroups::in_dir(records.path());
    let (_, json, record) = only_record(records.path());
    assert_eq!(liveness(&record), Liveness::Alive);

    let with_start = |start: Value, pid: Option<u32>| -> ChildRecord {
        let mut forged = json.clone(); // BORROW: .clone() forges a copy and leaves the true record alone
        if let Some(map) = forged.as_object_mut() {
            map.insert("start".to_owned(), start);
            if let Some(pid) = pid {
                map.insert("pid".to_owned(), json!(pid));
                map.insert("pgid".to_owned(), json!(pid));
            }
        }
        serde_json::from_value(forged).expect("a forged record")
    };
    let true_start = at(&json, &["start"]).clone(); // BORROW: .clone() copies the true start
    let off_by_one = {
        let mut start = true_start.clone(); // BORROW: .clone() copies the true start
        let field = if at(&true_start, &["kind"]).as_str() == Some("darwin") {
            "usec"
        } else {
            "ticks"
        };
        let value = at(&true_start, &[field]).as_u64().expect("a start number");
        let moved = if field == "usec" && value >= 999_999 {
            value - 1
        } else {
            value + 1
        };
        if let Some(map) = start.as_object_mut() {
            map.insert(field.to_owned(), json!(moved));
        }
        start
    };
    let other = std::process::id();
    assert_ne!(
        serde_json::to_value(process_start(other)).expect("JSON"),
        true_start,
        "the fixture's other live process shares the child's start time"
    );
    let table: [(&str, ChildRecord); 3] = [
        ("one off", with_start(off_by_one, None)),
        (
            "unavailable",
            with_start(json!({"kind": "unavailable"}), None),
        ),
        (
            "another live pid",
            with_start(true_start.clone(), Some(other)), // BORROW: .clone() copies the true start
        ),
    ];
    for (label, forged) in &table {
        assert_eq!(liveness(forged), Liveness::Gone, "{label}");
    }
    assert_eq!(liveness(&record), Liveness::Alive);

    child.stop().await.expect("an exit");
    let mut waited = Duration::ZERO;
    while liveness(&record) == Liveness::Alive && waited < HANG {
        tokio::time::sleep(Duration::from_millis(50)).await;
        waited += Duration::from_millis(50);
    }
    assert_eq!(
        liveness(&record),
        Liveness::Gone,
        "the dead child still reads alive"
    );
}
