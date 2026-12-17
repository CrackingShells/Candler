//! Guards for the rules of the signal guard, decided over made-up facts: what the guard refuses,
//! what it lets through and which process or group it names. Nothing here reads the system or sends
//! a signal, so a mutated rule cannot signal anything. The reader and the delivery of a signal are
//! held by `tests/it/guard_signal.rs`, over real processes.

use candler_schemas::primitives::Marker;
use candler_schemas::process::ProcessStart;

use super::ProcFacts;
use super::decide::{
    Caller, GroupFacts, GroupVerdict, Held, StrayFacts, StrayVerdict, decide_adopted, decide_group,
    decide_marked, decide_register,
};

/// The caller of the rows below.
const CALLER: Caller = Caller {
    group: 7_100_001,
    pid: 7_100_002,
};
/// The caller's user.
const OWN_UID: u32 = 1000;
/// A stray.
const STRAY: u32 = 7_100_010;
/// The leader of a group a stray is a member of.
const LEADER: u32 = 7_100_011;

/// A start on a made-up host, `sec` seconds after its epoch.
fn at(sec: u64) -> ProcessStart {
    ProcessStart::darwin(sec, 0)
}

/// A start on a made-up Linux host: `ticks` since the boot `boot`.
fn linux_at(boot: &str, ticks: u64) -> ProcessStart {
    ProcessStart::linux(boot.parse().expect("a boot id"), ticks)
}

/// The facts of a process.
fn facts(start: u64, parent: u32, group: u32, uid: u32, marker: Option<&str>) -> ProcFacts {
    ProcFacts {
        start: at(start),
        parent,
        group,
        uid,
        marker: marker.map(str::to_owned), // BORROW: .to_owned() gives the facts their own text
        state: 'S',
    }
}

/// The caller as a process, started at 100.
fn caller_facts() -> ProcFacts {
    facts(100, 1, CALLER.group, OWN_UID, None)
}

/// An orphan of the caller that carries the marker `run-aaa`.
fn orphan(start: u64, group: u32) -> ProcFacts {
    facts(start, CALLER.pid, group, OWN_UID, Some("run-aaa"))
}

/// The facts of a signal to a stray: the process, and the leader of its group.
fn stray(target: Option<ProcFacts>, leader: Option<ProcFacts>) -> StrayFacts {
    StrayFacts {
        caller: CALLER,
        target,
        caller_facts: Some(caller_facts()),
        leader,
    }
}

/// The refusal of a verdict, or a failed assertion.
fn reason(got: StrayVerdict) -> &'static str {
    match got {
        StrayVerdict::Refuse(detail) => detail,
        other @ StrayVerdict::Send { .. } => panic!("expected a refusal, got {other:?}"),
    }
}

/// A held leader whose id still names the process that was spawned, with a group that lives.
fn spawned() -> Held {
    Held {
        recorded: at(500),
        leader_exists: true,
        leader_start: at(500),
        group_populated: true,
    }
}

/// The facts of a group the table holds as `held`.
fn group_of(held: Option<Held>) -> GroupFacts {
    GroupFacts {
        caller: CALLER,
        held,
    }
}

/// Guards: I22 — the core never signals a process group or pid it did not spawn and re-verify.
/// Oracle: POSIX kill(2) for pid <= 1 (`kill(-1, sig)` signals every process the user owns) and the
/// refusal each row's rule words, against made-up facts in which only the rule under test can refuse.
/// Bite: delete the `pgid == facts.caller.group` refusal in `decide_group` (the own-group row goes
/// red); drop `pid > 1` from `names_a_process` (the init rows go red).
#[test]
fn the_guard_refuses_what_it_did_not_spawn_and_signals_nothing() {
    // `register` keeps such numbers out of the table.
    for (label, number, why) in [
        ("zero", 0, "not a process group number a child can lead"),
        ("init", 1, "not a process group number a child can lead"),
        (
            "minus one as a raw u32",
            u32::MAX,
            "not a process group number a child can lead",
        ),
        (
            "a negative number as a raw u32",
            0xFFFF_FFF0,
            "not a process group number a child can lead",
        ),
        (
            "own group",
            CALLER.group,
            "the caller's own process group or process id",
        ),
        (
            "own pid",
            CALLER.pid,
            "the caller's own process group or process id",
        ),
    ] {
        assert_eq!(decide_register(number, CALLER), Err(why), "{label}");
    }
    assert_eq!(decide_register(STRAY, CALLER), Ok(()), "the control");

    // `decide_group` refuses each of them by its own rule, although the table holds them with a
    // start that is true, so that no other rule can be what refuses.
    for (label, number, why) in [
        ("zero", 0, "not a process group number a child can lead"),
        ("init", 1, "not a process group number a child can lead"),
        (
            "minus one as a raw u32",
            u32::MAX,
            "not a process group number a child can lead",
        ),
        (
            "a negative number as a raw u32",
            0xFFFF_FFF0,
            "not a process group number a child can lead",
        ),
        ("own group", CALLER.group, "the caller's own process group"),
        ("own pid", CALLER.pid, "the caller's own process id"),
    ] {
        assert_eq!(
            decide_group(number, &group_of(Some(spawned()))),
            GroupVerdict::Refuse(why),
            "{label}"
        );
    }

    // A group the table never held.
    assert_eq!(
        decide_group(STRAY, &group_of(None)),
        GroupVerdict::Refuse("this supervisor did not spawn the group"),
        "never held"
    );
    // A leader whose id now names a process that started at another time.
    let recycled = Held {
        leader_start: at(501),
        ..spawned()
    };
    assert_eq!(
        decide_group(STRAY, &group_of(Some(recycled))),
        GroupVerdict::Refuse("the leader's process id now names another process"),
        "recycled pid, different start"
    );
    // A start that was never known matches nothing, even a start that cannot be read.
    let unknown = Held {
        recorded: ProcessStart::Unavailable,
        leader_start: ProcessStart::Unavailable,
        ..spawned()
    };
    assert_eq!(
        decide_group(STRAY, &group_of(Some(unknown))),
        GroupVerdict::Refuse("the leader's process id now names another process"),
        "an unavailable start"
    );

    // The positive control: a group the table holds with a true start is signalled.
    assert_eq!(
        decide_group(STRAY, &group_of(Some(spawned()))),
        GroupVerdict::Send
    );
}

/// Guards: I22 — a group with no member reads `Gone` and nothing is sent to it; a leader that has
/// not been reaped keeps its group signalled whether or not another member is left.
/// Oracle: POSIX kill(2) for what an id means: a reaped leader's id stays reserved while a member
/// keeps the group, and an id with no member names nothing.
/// Bite: delete the `group_populated` test in `decide_group` (the empty-group row reads `Send`).
#[test]
fn a_reaped_leader_reads_gone_when_its_group_is_empty_and_is_signalled_when_it_is_not() {
    let reaped = |group_populated| Held {
        leader_exists: false,
        group_populated,
        ..spawned()
    };
    assert_eq!(
        decide_group(STRAY, &group_of(Some(reaped(false)))),
        GroupVerdict::Gone,
        "no member is left"
    );
    assert_eq!(
        decide_group(STRAY, &group_of(Some(reaped(true)))),
        GroupVerdict::Send,
        "a member keeps the group"
    );
    // A leader that is itself the spawned process needs no other member.
    let alone = Held {
        group_populated: false,
        ..spawned()
    };
    assert_eq!(
        decide_group(STRAY, &group_of(Some(alone))),
        GroupVerdict::Send,
        "the leader is the last member"
    );
}

/// Guards: I22 and PID reuse — a leader whose process id now names another live process is
/// refused though the group lives.
/// Oracle: the verdict, a refusal; the live process has the leader's id, another start, and a
/// group with a member.
/// Bite: delete the `leader_exists` refusal in `decide_group` (the row falls through to the group
/// check and reads `Send`).
#[test]
fn a_leader_whose_pid_names_another_live_process_is_refused_though_the_group_lives() {
    let other = Held {
        leader_start: at(900),
        ..spawned()
    };
    assert!(other.group_populated);
    assert_eq!(
        decide_group(STRAY, &group_of(Some(other))),
        GroupVerdict::Refuse("the leader's process id now names another process")
    );
}

/// `decide_marked` refuses every process but the verified one, and names that one alone.
///
/// Guards: I22 — pid, start, marker and user are read again right before the signal.
/// Oracle: the refusal each row's rule words, against made-up facts.
/// Bite: delete the marker comparison in `marked`.
#[test]
fn signal_marked_refuses_all_but_the_verified_process() {
    let marker: Marker = "run-aaa".parse().expect("a marker");
    let stray_facts = || facts(200, 1, STRAY, OWN_UID, Some("run-aaa"));
    let verdict = |pid, start: &ProcessStart, target: Option<ProcFacts>| {
        decide_marked(pid, start, &marker, &stray(target, None))
    };

    for (label, pid, start, why) in [
        ("zero", 0, at(200), "not a process id a stray can have"),
        ("init", 1, at(200), "not a process id a stray can have"),
        (
            "minus one as a raw u32",
            u32::MAX,
            at(200),
            "not a process id a stray can have",
        ),
        (
            "own pid",
            CALLER.pid,
            at(100),
            "the caller's own process id",
        ),
        (
            "own group",
            CALLER.group,
            at(100),
            "the caller's own process group",
        ),
    ] {
        // The process is read and passes every other rule, so that only the number refuses.
        let got = verdict(pid, &start, Some(stray_facts()));
        assert_eq!(reason(got), why, "{label}");
    }

    let got = verdict(STRAY, &at(200), None);
    assert_eq!(reason(got), "the process cannot be inspected", "unreadable");
    let got = verdict(STRAY, &at(201), Some(stray_facts()));
    assert_eq!(
        reason(got),
        "the process id now names another process",
        "a start of another process"
    );
    let got = verdict(STRAY, &ProcessStart::Unavailable, Some(stray_facts()));
    assert_eq!(
        reason(got),
        "the process id now names another process",
        "an unavailable start"
    );

    // Forged marker: a prefix, a longer text, another run, none at all.
    for (label, held) in [
        ("prefix of the marker", Some("run-aa")),
        ("the marker with a tail", Some("run-aaab")),
        ("another run", Some("run-bbb")),
        ("no marker", None),
    ] {
        let got = verdict(STRAY, &at(200), Some(facts(200, 1, STRAY, OWN_UID, held)));
        assert_eq!(
            reason(got),
            "the process does not carry the marker",
            "{label}"
        );
    }
    // Another user's process that carries the exact marker.
    let got = verdict(
        STRAY,
        &at(200),
        Some(facts(200, 1, STRAY, 0, Some("run-aaa"))),
    );
    assert_eq!(reason(got), "the process belongs to another user");

    // Pid reuse: the scan saw start 200, and the id now names a process that started at 300.
    let got = verdict(
        STRAY,
        &at(200),
        Some(facts(300, 1, STRAY, OWN_UID, Some("run-aaa"))),
    );
    assert_eq!(reason(got), "the process id now names another process");

    // The caller cannot be read.
    let blind = StrayFacts {
        caller_facts: None,
        ..stray(Some(stray_facts()), None)
    };
    let got = decide_marked(STRAY, &at(200), &marker, &blind);
    assert_eq!(reason(got), "the caller cannot be inspected");

    // The positive control: one process, and no group.
    assert_eq!(
        verdict(STRAY, &at(200), Some(stray_facts())),
        StrayVerdict::Send { group: None }
    );
}

/// `decide_adopted` refuses every orphan but a verified one and names its group only when the
/// group's leader passes the same checks.
///
/// Guards: I22 — parent, start, marker and user are read again right before the signal.
/// Oracle: the refusal each row's rule words and the group the verdict names, against made-up
/// facts.
/// Bite: drop the parent check in `adopted`; leave the darwin arm of `started_no_earlier` strict
/// (the row that starts with the caller goes red).
#[test]
fn signal_adopted_refuses_all_but_a_verified_orphan_and_its_verified_group() {
    let decide = |pid, start: &ProcessStart, target: Option<ProcFacts>, leader| {
        decide_adopted(pid, start, &stray(target, leader))
    };

    for (label, pid, why) in [
        ("zero", 0, "not a process id a stray can have"),
        ("init", 1, "not a process id a stray can have"),
        (
            "minus one as a raw u32",
            u32::MAX,
            "not a process id a stray can have",
        ),
        ("own pid", CALLER.pid, "the caller's own process id"),
        ("own group", CALLER.group, "the caller's own process group"),
    ] {
        // The process passes every other rule, so that only the number refuses.
        let got = decide(pid, &at(200), Some(orphan(200, STRAY)), None);
        assert_eq!(reason(got), why, "{label}");
    }
    let got = decide(STRAY, &at(200), None, None);
    assert_eq!(reason(got), "the process cannot be inspected", "unreadable");

    // (label, what the process is now, the start the caller read earlier, the reason)
    let rows: [(&str, ProcFacts, ProcessStart, &str); 8] = [
        (
            "pid reuse: the start changed",
            orphan(300, STRAY),
            at(200),
            "the process id now names another process",
        ),
        (
            "an unavailable start",
            orphan(200, STRAY),
            ProcessStart::Unavailable,
            "the process id now names another process",
        ),
        (
            "a parent that is not the caller",
            facts(200, 4242, STRAY, OWN_UID, Some("run-aaa")),
            at(200),
            "the process is not a child of the caller",
        ),
        (
            "started before the caller",
            orphan(99, STRAY),
            at(99),
            "the process started before the caller",
        ),
        (
            "started before the caller, by a later clock",
            orphan(50, STRAY),
            at(50),
            "the process started before the caller",
        ),
        (
            "reparented without the marker",
            facts(200, CALLER.pid, STRAY, OWN_UID, None),
            at(200),
            "the process carries no marker",
        ),
        (
            "a marker that is not one",
            facts(200, CALLER.pid, STRAY, OWN_UID, Some("not a marker!")),
            at(200),
            "the process carries no marker",
        ),
        (
            "another user's orphan",
            facts(200, CALLER.pid, STRAY, 0, Some("run-aaa")),
            at(200),
            "the process belongs to another user",
        ),
    ];
    for (label, held, start, why) in rows {
        let got = decide(STRAY, &start, Some(held), None);
        assert_eq!(reason(got), why, "{label}");
    }
    let blind = StrayFacts {
        caller_facts: None,
        ..stray(Some(orphan(200, STRAY)), None)
    };
    let got = decide_adopted(STRAY, &at(200), &blind);
    assert_eq!(reason(got), "the caller cannot be inspected");

    let alone = StrayVerdict::Send { group: None };
    // A member that passes, in a group whose leader is not a child of the caller: the member is
    // named alone.
    let foreign = facts(150, 4242, LEADER, OWN_UID, Some("run-aaa"));
    assert_eq!(
        decide(STRAY, &at(200), Some(orphan(200, LEADER)), Some(foreign)),
        alone
    );

    // The same group with a leader that fails on the marker, then one that cannot be read.
    let unmarked = facts(150, CALLER.pid, LEADER, OWN_UID, None);
    assert_eq!(
        decide(STRAY, &at(200), Some(orphan(200, LEADER)), Some(unmarked)),
        alone,
        "a failed leader's group was named"
    );
    assert_eq!(
        decide(STRAY, &at(200), Some(orphan(200, LEADER)), None),
        alone,
        "an unreadable leader's group was named"
    );

    // A group in the caller's own group is never named, though its leader would pass every other
    // check: only the exclusion refuses it.
    assert_eq!(
        decide(
            STRAY,
            &at(200),
            Some(orphan(200, CALLER.group)),
            Some(orphan(150, CALLER.group))
        ),
        alone,
        "the caller's own group was named"
    );

    // The same for a group numbered like the caller's own pid, whose leader reads as a passing
    // orphan.
    assert_eq!(
        decide(
            STRAY,
            &at(200),
            Some(orphan(200, CALLER.pid)),
            Some(orphan(150, CALLER.pid))
        ),
        alone,
        "the caller's own pid was named as a group"
    );

    // Groups 0 and 1 are never named.
    for number in [0, 1] {
        assert_eq!(
            decide(
                STRAY,
                &at(200),
                Some(orphan(200, number)),
                Some(orphan(150, number))
            ),
            alone,
            "group {number} was named"
        );
    }

    // The positive control: the leader passes the same checks, so the group is named too.
    assert_eq!(
        decide(
            STRAY,
            &at(200),
            Some(orphan(200, LEADER)),
            Some(orphan(150, LEADER))
        ),
        StrayVerdict::Send {
            group: Some(LEADER)
        }
    );

    // A leader that is the orphan itself passes by the orphan's own check.
    assert_eq!(
        decide(STRAY, &at(200), Some(orphan(200, STRAY)), None),
        StrayVerdict::Send { group: Some(STRAY) }
    );

    // The caller's own start (100): the orphan started in the caller's own tick, so it is named.
    assert_eq!(
        decide(STRAY, &at(100), Some(orphan(100, STRAY)), None),
        StrayVerdict::Send { group: Some(STRAY) }
    );
}

/// An orphan that started before the caller on a Linux host is refused, and one that started in
/// the caller's own tick or after it, in the same boot, is named; a start of another boot cannot
/// be ordered.
///
/// Guards: I22 — the order of two Linux starts reads the boot and the ticks, and a start in the
/// caller's own tick is not earlier.
/// Oracle: R01 §Process supervision as amended (an adopted orphan's start is not earlier than the
/// supervisor's own); the verdict against made-up boot ids and ticks.
/// Bite: restore `>` in the Linux arm of `started_no_earlier` (the same-ticks row goes red); loosen
/// the comparison to `true` (the fewer-ticks and another-boot rows go red).
#[test]
fn signal_adopted_orders_linux_starts_by_boot_and_ticks() {
    /// The boot id of the caller and of the orphan that shares its boot.
    const BOOT: &str = "5b0fd5a2-1c1e-4d3c-9a38-6f1d0c9e2a11";
    /// A boot id that is not the caller's.
    const OTHER: &str = "0a0fd5a2-1c1e-4d3c-9a38-6f1d0c9e2a22";
    let own = ProcFacts {
        start: linux_at(BOOT, 1_000),
        ..facts(100, 1, CALLER.group, OWN_UID, None)
    };
    for (label, start, ordered) in [
        ("fewer ticks", linux_at(BOOT, 900), false),
        ("the same ticks", linux_at(BOOT, 1_000), true),
        ("another boot", linux_at(OTHER, 5_000), false),
        ("more ticks", linux_at(BOOT, 1_001), true),
    ] {
        let held = ProcFacts {
            start: start.clone(), // BORROW: .clone() keeps the start for the call
            ..facts(0, CALLER.pid, STRAY, OWN_UID, Some("run-aaa"))
        };
        let all = StrayFacts {
            caller_facts: Some(own.clone()), // BORROW: .clone() gives each row its own caller
            ..stray(Some(held), None)
        };
        let got = decide_adopted(STRAY, &start, &all);
        if ordered {
            assert_eq!(got, StrayVerdict::Send { group: Some(STRAY) }, "{label}");
        } else {
            assert_eq!(
                reason(got),
                "the process started before the caller",
                "{label}"
            );
        }
    }
}
