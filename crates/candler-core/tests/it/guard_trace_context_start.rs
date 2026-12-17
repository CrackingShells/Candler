#![cfg(test)]
//! Guards of the trace's starting context: a trace stored without the event still reads, and the
//! reader of the gateway log takes the first request with tools. The live proof, that the first
//! event of a run's trace is the first model request's system text and first message as the
//! gateway saw them, is `src/jobs/orchestrate/controls/tests.rs`.

use candler_core::isolation::gateway::{census_context, census_of};
use candler_schemas::primitives::RunKey;
use candler_schemas::trace::{EventKind, TraceFile};

use crate::support::wiring::{Scenario, run};

/// Guards: a trace stored without a `context_start` still reads — the run of the wiring (the
/// `OpenCode` driver over the fake docker client and the recorded gateway log, which holds no
/// context line) makes its trace through the production run loop, the trace file reads as it is
/// stored, holds no `context_start`, and counts its events from 0 without a gap.
/// Oracle: the recorded log, which has census lines only.
/// Bite: make `context_start` a kind a reader must find, or place the event with no log line.
#[test]
fn trace_context_a_trace_stored_without_the_event_still_reads() {
    let ran = run(&Scenario::exited("completed_o1"), |_, _| {});
    let bytes = std::fs::read(ran.dir.join("trace.jsonl")).expect("the stored trace");
    let trace = TraceFile::read(&bytes).expect("a trace without the event reads");
    assert!(!trace.events().is_empty(), "the run has events");
    assert!(
        trace
            .events()
            .iter()
            .all(|entry| !matches!(entry.event.kind, EventKind::ContextStart { .. })),
        "no event is context_start"
    );
    assert_eq!(
        trace.write(),
        bytes,
        "reading and writing gives the file back"
    );
}

/// Guards: the reader of the gateway log takes the context line of the run and tag it is asked
/// about, the lowest sequence number of them, with the line's index in the stream; it drops a line
/// of another run or tag, a body with a member beside the two, a body that is not JSON and a
/// context line with no sequence number, and leaves the census lines as they were.
/// Oracle: the log written here, by the shape the gateway's script writes.
/// Bite: take the last context line instead of the lowest, or ignore the run.
#[test]
fn trace_context_reader_takes_the_lowest_line_of_the_run() {
    let key = |text: &str| -> RunKey { text.parse().expect("a run key") };
    let cell = "1".repeat(64);
    let (mine, theirs) = (format!("{cell}-r1-a1"), format!("{cell}-r2-a1"));
    let tag = "b".repeat(32);
    let body = |system: &str| format!("{{\"system\":\"{system}\",\"first_message\":\"m\"}}");
    let log = [
        format!("census run={mine} tag={tag} seq=1 tools=[]"),
        format!("context run={mine} tag={tag} seq=4 body={}", body("late")),
        format!("context run={theirs} tag={tag} seq=1 body={}", body("other run")),
        format!("context run={mine} tag={} seq=1 body={}", "c".repeat(32), body("other tag")),
        format!("context run={mine} tag={tag} seq=0 body={{\"system\":\"x\",\"first_message\":\"m\",\"tools\":[]}}"),
        format!("context run={mine} tag={tag} seq=2 body=not json"),
        format!("context run={mine} tag={tag} seq=x body={}", body("no seq")),
        format!("census run={mine} tag={tag} seq=2 tools=[\"read\"]"),
        format!("context run={mine} tag={tag} seq=2 body={}", body("first")),
    ]
    .join("\n");
    let stream = census_of(&log, &key(&mine), &tag);
    let text = String::from_utf8(stream.clone()).expect("text");
    assert_eq!(text.lines().count(), 4, "{text}");
    let (frame, kind) = census_context(&stream).expect("a context");
    assert_eq!(frame, 3, "the line of seq 2 is the fourth of the stream");
    assert_eq!(
        kind,
        EventKind::context_start(String::from("first"), String::from("m"))
    );
}
