#![cfg(test)]
//! Guards for the rate algebra of the tally: what `analyze` counts for each arm and expectation.
//! The runs are fabricated manifests and every count is a hand count; the counts are read from the
//! record that `Report::build` and `analysis_report` write.

use std::collections::BTreeMap;

use candler_core::analysis::error::StatsError;
use candler_core::analysis::record::analysis_report;
use candler_core::analysis::report::{Report, ReportInput, RunView};
use candler_core::evaluation::selection::rates::{CellKey, Rates, rates};
use candler_core::evaluation::selection::select::select;
use candler_schemas::analysis::{AnalysisReport, Arm, ArmExpectation};
use candler_schemas::outcome::{Cause, OutcomeRecord, OutcomeRecordBuilder, Role, Status, Weight};
use candler_schemas::primitives::{ExpectationId, NameVersion};
use candler_test_core::fixtures::analysis::{EVALUATOR, Spec, view};
use candler_test_core::fixtures::ids::{digest_of, request};
use serde_json::json;

fn evaluator() -> NameVersion {
    EVALUATOR.parse().expect("an evaluator")
}

fn expectation(id: &str) -> ExpectationId {
    id.parse().expect("an expectation id")
}

fn reason(code: &str) -> Cause {
    Cause::Reason(code.parse().expect("a reason code"))
}

/// The model of the arm named by a letter: `a` is `alpha`, `b` is `beta`.
fn model_of(cell: char) -> &'static str {
    match cell {
        'a' => "alpha",
        'b' => "beta",
        other => panic!("no arm {other}"),
    }
}

/// The run of arm `cell` at `replicate`, valid.
fn valid(cell: char, replicate: u32) -> RunView {
    view(&Spec::new(model_of(cell), replicate))
}

/// The run of arm `cell` at `replicate`, invalid for the reason `why`.
fn invalid(cell: char, replicate: u32, why: &str) -> RunView {
    let mut spec = Spec::new(model_of(cell), replicate);
    spec.integrity = json!({"kind": "invalid", "reason": why});
    view(&spec)
}

/// A gate record of `run`, expectation `id`, request number `n`.
fn gate(run: &RunView, n: u64, id: &str, status: Status) -> OutcomeRecordBuilder {
    OutcomeRecord::builder()
        .run(run.manifest.run().clone()) // BORROW: the record owns its key
        .expectation_id(expectation(id))
        .role(Role::Gate)
        .evaluator(evaluator())
        .suite_entry_digest(digest_of('d'))
        .context_digest(digest_of('c'))
        .request_id(request(n))
        .status(status)
}

fn built(builder: OutcomeRecordBuilder) -> OutcomeRecord {
    builder.build().expect("a valid record")
}

/// The report over `records` and `runs`.
fn report_of(records: Vec<OutcomeRecord>, runs: Vec<RunView>) -> Result<Report, StatsError> {
    Report::build(ReportInput {
        selection: select(records),
        evaluator: evaluator(),
        runs,
        unsealed: Vec::new(),
    })
}

/// The record of the report over `records` and `runs`.
fn record_of(records: Vec<OutcomeRecord>, runs: Vec<RunView>) -> AnalysisReport {
    let report = report_of(records, runs).expect("a report");
    analysis_report(&report).expect("the record")
}

/// The arm of the run `run`'s cell.
fn arm_of<'a>(record: &'a AnalysisReport, run: &RunView) -> &'a Arm {
    let cell = CellKey::new(run.manifest.run().cell().clone()).to_string(); // BORROW: the key owns its digest
    record
        .arms
        .iter()
        .find(|arm| arm.cell == cell)
        .unwrap_or_else(|| panic!("no arm of {cell}"))
}

fn expectation_of<'a>(arm: &'a Arm, id: &str) -> &'a ArmExpectation {
    arm.expectations
        .iter()
        .find(|held| held.id == id)
        .unwrap_or_else(|| panic!("no expectation {id}"))
}

/// `k` and `n` of an expectation: its passes, and its passes, fails and blocked outcomes.
fn counts_of(arm: &Arm, id: &str) -> (u64, u64) {
    let held = expectation_of(arm, id);
    (held.pass, held.pass + held.fail + held.blocked)
}

fn rate_of(fraction: candler_schemas::analysis::Fraction) -> (u64, u64) {
    (fraction.num, fraction.den)
}

/// Guards: a run's expectation counts once per evaluator, by its latest record, when a regrade
/// gave it another context digest or another suite entry digest: a blocked outcome under the
/// empty context then a pass under the real one is 1/1, and a fail under one suite entry then a
/// pass under its edited params is 1/1, in `n`, `k`, the gate rate and `rates`.
/// Oracle: R01's rate rule, hand counts.
/// Bite: `tally` reads `Selection::current` (every record under its I4 key) in place of `outcomes`.
#[test]
fn t3_regraded_outcomes_count_once() {
    let runs: Vec<RunView> = (1..=2).map(|r| valid('a', r)).collect();
    let records = vec![
        built(
            gate(&runs[0], 1, "E1", Status::Blocked)
                .cause(reason("missing_input"))
                .context_digest(digest_of('e')),
        ),
        built(gate(&runs[0], 2, "E1", Status::Pass)),
        built(gate(&runs[1], 3, "E1", Status::Fail).suite_entry_digest(digest_of('f'))),
        built(gate(&runs[1], 4, "E1", Status::Pass)),
    ];
    let selection = select(records.clone());
    let record = record_of(records, runs.clone());
    let a = arm_of(&record, &runs[0]);
    assert_eq!(counts_of(a, "E1"), (2, 2));
    assert_eq!(rate_of(a.rates.gate), (2, 2));
    let sums = rates(&selection, &evaluator());
    assert_eq!(
        sums.get(&CellKey::new(runs[0].manifest.run().cell().clone())) // BORROW: the key owns its digest
            .map(Rates::gate),
        Some((2, 2))
    );
}

/// Guards: `not_measured` and `not_applicable` are out of `n` and counted with their causes
/// (`reason:`, `artifact:`, `expectation:` keys); two instrument errors, one deadline and two
/// applicability causes leave `n` at the one graded run.
/// Oracle: R01's rate rule, hand counts.
/// Bite: a `not_applicable` outcome counted as a fail, so it enters `n`.
#[test]
fn t3_excluded_statuses_are_counted_with_their_causes() {
    let artifact = Cause::Artifact("out/plan.json".parse().expect("a path"));
    let upstream = Cause::Expectation(expectation("E0"));
    let runs: Vec<RunView> = (1..=6).map(|r| valid('a', r)).collect();
    let records = vec![
        built(gate(&runs[0], 1, "E1", Status::Pass)),
        built(gate(&runs[1], 2, "E1", Status::NotMeasured).cause(reason("instrument_error"))),
        built(gate(&runs[2], 3, "E1", Status::NotMeasured).cause(reason("instrument_error"))),
        built(gate(&runs[3], 4, "E1", Status::NotMeasured).cause(reason("deadline"))),
        built(gate(&runs[4], 5, "E1", Status::NotApplicable).cause(artifact)),
        built(gate(&runs[5], 6, "E1", Status::NotApplicable).cause(upstream)),
    ];
    let record = record_of(records, runs.clone());
    let a = arm_of(&record, &runs[0]);
    let e1 = expectation_of(a, "E1");
    assert_eq!(counts_of(a, "E1"), (1, 1));
    assert_eq!(
        e1.not_measured,
        BTreeMap::from([
            ("reason:instrument_error".to_owned(), 2),
            ("reason:deadline".to_owned(), 1)
        ])
    );
    assert_eq!(
        e1.not_applicable,
        BTreeMap::from([
            ("artifact:out/plan.json".to_owned(), 1),
            ("expectation:E0".to_owned(), 1)
        ])
    );
    assert_eq!(rate_of(a.rates.gate), (1, 1));
}

/// Guards: an invalid run is out of `k` and `n` in its own arm only, and is counted once by run
/// key with its reason, whatever its records (it may have several, or none). Another arm's
/// counts do not move.
/// Oracle: I10, hand counts.
/// Bite: the invalid-run skip of `tally` removed, so the records of an invalid run count.
#[test]
fn t3_invalid_runs_are_out_per_arm_with_their_reason() {
    let runs = vec![
        valid('a', 1),
        invalid('a', 2, "gateway"),
        // Run a3 is invalid and has no record at all.
        invalid('a', 3, "input_leak"),
        invalid('a', 4, "gateway"),
        valid('b', 1),
    ];
    let records = vec![
        built(gate(&runs[0], 1, "E1", Status::Pass)),
        // Run a2 is invalid and has two records, both passes: none may count.
        built(gate(&runs[1], 2, "E1", Status::Pass)),
        built(gate(&runs[1], 3, "E2", Status::Pass)),
        built(gate(&runs[4], 4, "E1", Status::Fail)),
    ];
    let record = record_of(records, runs.clone());
    let a = arm_of(&record, &runs[0]);
    assert_eq!(a.runs.valid, 1);
    assert_eq!(
        a.runs.invalid,
        BTreeMap::from([("gateway".to_owned(), 2), ("input_leak".to_owned(), 1)])
    );
    assert_eq!(counts_of(a, "E1"), (1, 1));
    assert!(
        a.expectations.iter().all(|held| held.id != "E2"),
        "E2 had records only in the invalid run"
    );
    let b = arm_of(&record, &runs[4]);
    assert_eq!((b.runs.valid, b.runs.invalid.len()), (1, 0));
    assert_eq!(counts_of(b, "E1"), (0, 1));
}

/// Guards: a `pass` weighing 0/0 is out of `k`, out of `n` and out of every sum, and is counted
/// in `zero_weight`.
/// Oracle: R01's rate rule (a 0/0 weight adds nothing), hand counts.
/// Bite: the zero-weight early return of `ExpectationTally::count` removed.
#[test]
#[expect(deprecated, reason = "a zero weight carries the legacy cause")]
fn t3_zero_weight_passes_add_nothing() {
    let legacy = Cause::Legacy("zero_weight".parse().expect("a reason code"));
    let runs: Vec<RunView> = (1..=3).map(|r| valid('a', r)).collect();
    let records = vec![
        built(gate(&runs[0], 1, "E1", Status::Pass)),
        built(
            gate(&runs[1], 2, "E1", Status::Pass)
                .weight(Weight::new(0, 0).expect("a weight"))
                .cause(legacy),
        ),
        built(gate(&runs[2], 3, "E1", Status::Fail)),
    ];
    let record = record_of(records, runs.clone());
    let a = arm_of(&record, &runs[0]);
    let e1 = expectation_of(a, "E1");
    assert_eq!(e1.zero_weight, 1);
    assert_eq!((e1.pass, e1.fail), (1, 1));
    assert_eq!(counts_of(a, "E1"), (1, 2));
    assert!(
        e1.wilson.is_some(),
        "a zero weight does not make the rest weighted"
    );
    assert_eq!(rate_of(a.rates.gate), (1, 2));
}

/// Guards: no number without its counts. A rate is a pair of counts (a role with nothing
/// counted is 0/0, not a float), an expectation's `k` and `n` are `pass` and `pass + fail +
/// blocked`, `n = 0` is omitted as `no_runs`, and a current record of a run the caller did not
/// list is a refusal, not a guess.
/// Oracle: R01's I2, hand counts.
/// Bite: blocked outcomes left out of `n` in `ExpectationTally::count`; the unlisted-run refusal
/// turned into a skip in `Report::build` and in `tally` (both refuse, so both are removed).
#[test]
fn t3_every_rate_carries_its_counts() {
    let runs: Vec<RunView> = (1..=3).map(|r| valid('a', r)).collect();
    let records = vec![
        built(gate(&runs[0], 1, "E1", Status::Pass)),
        built(gate(&runs[1], 2, "E1", Status::Blocked).cause(reason("missing_input"))),
        built(gate(&runs[2], 3, "E2", Status::NotMeasured).cause(reason("instrument_error"))),
    ];
    let record = record_of(records.clone(), runs.clone());
    let a = arm_of(&record, &runs[0]);
    let e1 = expectation_of(a, "E1");
    assert_eq!(counts_of(a, "E1"), (1, 2));
    assert_eq!((e1.pass, e1.pass + e1.fail + e1.blocked), (1, 2));
    let e2 = expectation_of(a, "E2");
    assert_eq!(e2.omitted.as_deref(), Some("no_runs"));
    assert!(e2.wilson.is_none());
    assert_eq!(rate_of(a.rates.quality), (0, 0));

    let unlisted = report_of(records, runs[..2].to_vec()).err();
    assert_eq!(
        unlisted,
        Some(StatsError::RunNotListed {
            run: runs[2].manifest.run().clone() // BORROW: the error owns its key
        })
    );
}
