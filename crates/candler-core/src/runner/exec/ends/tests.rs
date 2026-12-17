//! Guards for how a run ends: the table of `classify_end`. The expected values are the rows of a
//! hand-written TOML table and recorded files; the tests import no layout.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde_json::Value;

use super::{EndInput, Retry, TraceFacts, classify_end};
use crate::isolation::model::{ImageId, Inspect, InspectState, Labels};
use crate::jobs::model::JobCause;
use candler_schemas::primitives::{ContainerId, Timestamp};
use candler_schemas::trace::{Cap, EndedBy};

/// The directory of this crate.
fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The recorded fixtures of the claude-code reader, by relative path from this crate.
fn streams() -> PathBuf {
    here().join("../candler-harness-claude-code/tests/fixtures/streams")
}

/// Reads a TOML file.
fn toml_of(path: &Path) -> toml::Table {
    let text = fs::read_to_string(path).expect("read a TOML file");
    text.parse::<toml::Table>().expect("parse a TOML file")
}

/// A text key of a table.
fn text<'a>(table: &'a toml::Table, key: &str) -> Option<&'a str> {
    table.get(key).and_then(toml::Value::as_str) // BORROW: the text of a table value
}

/// The recorded `docker inspect` named `name`, as an inspect. `exit_code` and `oom` replace the
/// recorded state when given, for a row that has no recording of its own.
fn inspect_of(name: &str, replace: Option<(i64, bool)>) -> Inspect {
    let path = here().join(format!("tests/fixtures/docker/inspect/{name}.json"));
    let value: Value = serde_json::from_slice(&fs::read(path).expect("read the recording"))
        .expect("parse the recording");
    let first = value.get(0).expect("one container");
    let state = first.get("State").expect("a state");
    let word = |v: &Value, key: &str| v.get(key).and_then(Value::as_str).expect(key).to_owned(); // BORROW: owned text of a recorded field
    let (exit_code, oom) = replace.unwrap_or((
        state.get("ExitCode").and_then(Value::as_i64).expect("exit"),
        state
            .get("OOMKilled")
            .and_then(Value::as_bool)
            .expect("oom"),
    ));
    Inspect::new(
        ContainerId::from_str(&word(first, "Id")).expect("an id"),
        ImageId(word(first, "Image")),
        Timestamp::from_str(&word(first, "Created")).expect("a time"),
        Labels::new(),
        InspectState::new(word(state, "Status"), false, exit_code, oom, None, None),
    )
}

/// How the table's `stream` tag reads as what a reader made of it.
fn trace_of(tag: &str, tokens_zero: bool) -> TraceFacts {
    let read = |ended_by: EndedBy, tokens: u64| TraceFacts::Read {
        ended_by,
        tokens: if tokens_zero { 0 } else { tokens },
    };
    match tag {
        // The recorded mini-corpus stream: its hand-written facts say completed, and its
        // usage totals the output tokens.
        "result_ok" => recorded("mini_clean"),
        // The recorded `api_error` stream: agent_error with reason api_error, status null.
        "result_error_no_status" => recorded("api_error"),
        // A `result` line with `api_error_status: 529` reads as a gateway error
        // (candler-harness-claude-code guard_reader, the second row of `rows`).
        "result_error_provider_status" | "provider_error_during_teardown" => {
            read(EndedBy::GatewayError, 1)
        }
        // `subtype: error_max_turns` reads as the turn cap (the same table, the fifth row).
        "result_max_turns" => read(EndedBy::cap(Cap::Turns), 1),
        "zero_tokens" => read(EndedBy::Completed, 0),
        "none" => TraceFacts::Silent,
        "unparsable" => TraceFacts::ReaderError,
        "unknown_format_version" => TraceFacts::FormatUnknown,
        other => panic!("a stream tag the table has not defined: {other}"),
    }
}

/// What the recorded fixture `name` says: its root session's end and its output tokens.
fn recorded(name: &str) -> TraceFacts {
    let dir = streams().join(name);
    let expected = toml_of(&dir.join("expected.toml"));
    let totals = toml_of(&dir.join("usage_totals.toml"));
    let session = expected
        .get("sessions")
        .and_then(toml::Value::as_array)
        .and_then(|list| list.first())
        .and_then(toml::Value::as_table)
        .expect("one session");
    let ended_by = match text(session, "ended_by").expect("an end") {
        "completed" => EndedBy::Completed,
        "agent_error" => EndedBy::agent_error(Some("api_error".parse().expect("a reason"))),
        other => panic!("an end the table does not use: {other}"),
    };
    let tokens = totals
        .get("session_total")
        .and_then(toml::Value::as_table)
        .and_then(|totals| totals.values().next())
        .and_then(|total| total.get("output_tokens"))
        .and_then(toml::Value::as_integer)
        .expect("output tokens");
    TraceFacts::Read {
        ended_by,
        tokens: u64::try_from(tokens).expect("a count"),
    }
}

/// The text the table uses for an end.
fn ended_text(ended_by: &EndedBy) -> String {
    let value = serde_json::to_value(ended_by).expect("serialise an end");
    let kind = value.get("kind").and_then(Value::as_str).expect("a kind");
    match value.get("cap").and_then(Value::as_str) {
        Some(cap) => format!("{kind}:{cap}"),
        None => kind.to_owned(), // BORROW: owned kind text
    }
}

/// The row `row` with the fields of `variant` laid over it.
fn merged(row: &toml::Table, variant: Option<&toml::Table>) -> toml::Table {
    let mut all = row.clone(); // BORROW: the variant is laid over a copy of the row
    if let Some(variant) = variant {
        for (key, value) in variant {
            all.insert(key.clone(), value.clone()); // BORROW: owned field of the variant
        }
    }
    all
}

/// The input a row describes. A field the row omits takes a neutral value.
fn input_of(row: &toml::Table, collect_ok: bool) -> EndInput {
    let int = |key: &str| row.get(key).and_then(toml::Value::as_integer);
    let flag = |key: &str, otherwise: bool| {
        row.get(key)
            .and_then(toml::Value::as_bool)
            .unwrap_or(otherwise)
    };
    let inspect = match text(row, "inspect") {
        Some("missing") => None,
        Some("unrecorded") => {
            let exit = int("inspect_exit").expect("an exit");
            Some(inspect_of("clean", Some((exit, flag("oom_killed", false)))))
        }
        Some(name) => {
            let recorded = inspect_of(name, None);
            if let Some(exit) = int("inspect_exit") {
                assert_eq!(recorded.state.exit_code, exit, "{name}: the recorded exit");
            }
            assert_eq!(
                recorded.state.oom_killed,
                flag("oom_killed", false),
                "{name}: the recorded OOMKilled"
            );
            Some(recorded)
        }
        None => Some(inspect_of("clean", None)),
    };
    let stop = match text(row, "our_stop") {
        Some("budget_stop") => Some(JobCause::BudgetStop),
        Some("killed") => Some(JobCause::Killed),
        Some("none") | None => None,
        Some(other) => panic!("a stop the table has not defined: {other}"),
    };
    let tokens_zero = text(row, "tokens") == Some("zero");
    let trace = text(row, "stream").map_or_else(
        || trace_of("result_ok", tokens_zero),
        |tag| trace_of(tag, tokens_zero),
    );
    EndInput::new()
        .with_client_exit(Some(
            i32::try_from(int("client_exit").unwrap_or(0)).expect("an exit"),
        ))
        .with_inspect(inspect)
        .with_container_started(flag("container_started", true))
        .with_stop(stop)
        .with_deadline(flag("deadline", false))
        .with_gateway_failed(text(row, "gateway_signal") == Some("connection_refused"))
        .with_trace(trace)
        .with_collect_ok(collect_ok)
        .with_attempt(u32::try_from(int("attempt").unwrap_or(1)).expect("an attempt"))
}

/// Guards: B29, the ends table: every row E01 to E18 that `classify_end` owns gives the status,
/// reason, end and retry of the table, in the R2 order.
/// Oracle: `ends_table.toml`, hand-written
/// from R01 section Ends and 00-architecture section 13, with the recorded `docker inspect` of a
/// clean exit, a self-expiry and an OOM kill. Rows E01 and E02 read recorded claude-code streams
/// (`mini_clean`, `api_error`); every other row reads a hand-built `TraceFacts` with `guard_reader`
/// provenance (`trace_of`). E15 expects the literal `completed`.
/// Bite: swap
/// the `OOMKilled` and `ExitCode == 137` checks, and E10 stops being a never-retried failure.
#[test]
fn b29_ends_table() {
    let table = toml_of(&here().join("tests/oracle/vectors/ends_table.toml"));
    let rows = table
        .get("row")
        .and_then(toml::Value::as_array)
        .expect("rows");
    let mut seen = BTreeSet::new();
    let mut checked = 0_usize;
    for row in rows {
        let row = row.as_table().expect("a row table"); // BORROW: the row as a table
        let id = text(row, "id").expect("an id");
        seen.insert(id.to_owned()); // BORROW: owned id for the set
        if id == "E13" {
            // seal_interrupted after `lost`: never a live run, so not a classify_end row.
            continue;
        }
        let variants: Vec<Option<&toml::Table>> = match row.get("variant") {
            Some(list) => list
                .as_array()
                .expect("variants")
                .iter()
                .map(|v| v.as_table())
                .collect(),
            None => vec![None],
        };
        for variant in variants {
            let all = merged(row, variant);
            let label = format!("{id} {:?}", variant.and_then(|v| text(v, "name")));
            let end = classify_end(&input_of(
                &all,
                all.get("collect_ok") != Some(&false.into()),
            ));
            let status = text(&all, "status").expect("a status");
            assert_eq!(
                end.invalid.is_none(),
                status == "valid",
                "{label}: status {status}"
            );
            let reason = text(&all, "reason").unwrap_or("");
            let got = end.invalid.map_or(String::new(), |reason| {
                serde_json::to_value(reason)
                    .expect("serialise a reason")
                    .as_str() // BORROW: the reason as text
                    .expect("text")
                    .to_owned() // BORROW: owned reason text
            });
            assert_eq!(got, reason, "{label}: reason");
            let want = text(&all, "ended_by").expect("an end");
            assert_eq!(ended_text(&end.ended_by), want, "{label}: ended_by");
            let retry = text(&all, "retry").expect("a retry");
            let want_retry = match retry {
                "once" => Retry::Once,
                "never" => Retry::Never,
                "none" => Retry::None,
                other => panic!("a retry the table has not defined: {other}"),
            };
            assert_eq!(end.retry, want_retry, "{label}: retry");
            checked += 1;
        }
    }
    let ids: Vec<String> = (1..=18).map(|n| format!("E{n:02}")).collect();
    assert_eq!(seen, ids.into_iter().collect::<BTreeSet<_>>(), "E01 to E18");
    // 17 rows, E09 with 3 variants, E16 with 2 and E18 with 2: 17 - 3 + 3 + 2 + 2.
    assert_eq!(checked, 21, "the rows and variants that were checked");
}
