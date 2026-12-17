//! Guards for what the signal guard's neighbours read: the reader of `/proc/<pid>/stat` and
//! `/proc/<pid>/status` (which fields it reads whatever the command name holds, and that it
//! refuses files that name another process) and the source scan that keeps control markers
//! unshared. The table and the delivery of a signal are held over a recording signaller by
//! `src/supervise/signal/tests.rs`.
#![cfg(test)]

use candler_core::supervise::platform::{ProcFile, ProcStat, read_proc_checked};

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
