//! Guards for which processes a marker sweep signals, decided over made-up facts: nothing here
//! reads the system or sends a signal.

use candler_schemas::process::ProcessStart;

use super::{SweepFacts, decide_sweep};
use crate::supervise::signal::{Caller, ProcFacts};

/// The caller of the rows below.
const CALLER: Caller = Caller {
    group: 7_100_001,
    pid: 7_100_002,
};
/// The caller's user.
const OWN_UID: u32 = 1000;
/// A live child of the caller, in a group of its own the supervisor holds.
const FIRST: u32 = 7_100_020;
/// A second live child, in a group of its own the supervisor holds.
const SECOND: u32 = 7_100_021;
/// A process that left every group of the caller and carries the marker of the sweep.
const OUTLAW: u32 = 7_100_022;

/// The facts of a process that started at `sec` on a made-up host.
fn proc(sec: u64, group: u32, uid: u32, marker: Option<&str>) -> ProcFacts {
    ProcFacts {
        start: ProcessStart::darwin(sec, 0),
        parent: CALLER.pid,
        group,
        uid,
        marker: marker.map(str::to_owned), // BORROW: .to_owned() gives the facts their own text
        state: 'S',
    }
}

/// The facts of a sweep by the caller, who holds the groups of `FIRST` and `SECOND`.
fn sweep_of(listed: Vec<(u32, ProcFacts)>) -> SweepFacts {
    SweepFacts {
        caller: CALLER,
        caller_uid: Some(OWN_UID),
        listed: listed
            .into_iter()
            .map(|(pid, read)| (pid, Some(read)))
            .collect(),
        held: vec![FIRST, SECOND],
    }
}

/// When a control call exits, the sweep that follows it by its own marker chooses nothing of
/// another live call of the same supervisor: not because the markers differ, and not when they
/// are the same, because the group of a live child is held.
///
/// Guards: I22 — a sweep never reaches a live child of the caller.
/// Oracle: the processes the decision chooses, against made-up facts in which the second child is
/// the only difference between the rows.
/// Bite: drop the `facts.held.contains` skip in `decide_sweep` (the shared-marker row goes red).
#[test]
fn a_sweep_never_signals_a_live_child_of_the_caller() {
    // The first call has exited; the second is alive with its own marker.
    let own = sweep_of(vec![(
        SECOND,
        proc(150, SECOND, OWN_UID, Some("control-1-1")),
    )]);
    assert_eq!(decide_sweep("control-1-0", &own), vec![]);

    // The same, with a marker the two calls share: the held group keeps the second safe.
    let shared = sweep_of(vec![(
        SECOND,
        proc(150, SECOND, OWN_UID, Some("control-1-0")),
    )]);
    assert_eq!(decide_sweep("control-1-0", &shared), vec![]);

    // The control: a process of no held group that carries the marker is chosen, and only it.
    let outlaw = sweep_of(vec![
        (FIRST, proc(150, FIRST, OWN_UID, Some("control-1-1"))),
        (SECOND, proc(150, SECOND, OWN_UID, Some("control-1-0"))),
        (OUTLAW, proc(160, OUTLAW, OWN_UID, Some("control-1-0"))),
    ]);
    assert_eq!(
        decide_sweep("control-1-0", &outlaw),
        vec![(OUTLAW, ProcessStart::darwin(160, 0))]
    );
}

/// A sweep chooses a process only if its marker is the sweep's exactly, its user the caller's and
/// it is neither the caller nor in the caller's group; what cannot be read is not chosen.
///
/// Guards: I22 — a sweep signals only the processes of its own marker and user.
/// Oracle: the processes the decision chooses, in listing order, against made-up facts with one
/// difference per row.
/// Bite: compare the marker by prefix instead of exactly (the prefix and tail rows go red); drop
/// the user comparison (the other-user row goes red).
#[test]
fn a_sweep_chooses_only_the_processes_of_its_marker_and_user() {
    let marker = "run-aaa";
    let mine = |group| proc(160, group, OWN_UID, Some(marker));
    for (label, held) in [
        ("the caller's own group", mine(CALLER.group)),
        (
            "a prefix of the marker",
            proc(160, OUTLAW, OWN_UID, Some("run-aa")),
        ),
        (
            "the marker with a tail",
            proc(160, OUTLAW, OWN_UID, Some("run-aaab")),
        ),
        ("no marker", proc(160, OUTLAW, OWN_UID, None)),
        ("another user", proc(160, OUTLAW, 0, Some(marker))),
    ] {
        assert_eq!(
            decide_sweep(marker, &sweep_of(vec![(OUTLAW, held)])),
            vec![],
            "{label}"
        );
    }
    // A process whose facts cannot be read is not chosen.
    let unreadable = SweepFacts {
        listed: vec![(OUTLAW, None)],
        ..sweep_of(vec![])
    };
    assert_eq!(decide_sweep(marker, &unreadable), vec![], "unreadable");

    // Init and the caller itself are never chosen, whatever they carry.
    let all = sweep_of(vec![
        (0, mine(OUTLAW)),
        (1, mine(OUTLAW)),
        (CALLER.pid, mine(OUTLAW)),
    ]);
    assert_eq!(decide_sweep(marker, &all), vec![], "init or the caller");

    // A caller that cannot be read sweeps nothing.
    let blind = SweepFacts {
        caller_uid: None,
        ..sweep_of(vec![(OUTLAW, mine(OUTLAW))])
    };
    assert_eq!(decide_sweep(marker, &blind), vec![], "a blind caller");

    // The control: two strays, chosen in the order they were listed.
    let two = sweep_of(vec![(OUTLAW + 1, mine(OUTLAW + 1)), (OUTLAW, mine(OUTLAW))]);
    assert_eq!(
        decide_sweep(marker, &two)
            .into_iter()
            .map(|(pid, _)| pid)
            .collect::<Vec<_>>(),
        vec![OUTLAW + 1, OUTLAW]
    );
}
