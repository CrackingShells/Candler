#![cfg(test)]
//! The choice of blocks and of the test each comparison runs, read from the record `analyze`
//! writes (`Report::build` into `analysis_report`).
//!
//! Runs are fabricated manifests; every count is a hand count. The expected p-values and ratios are
//! the ones of an independent calculation written in the doc comment of each guard, or a row of the
//! vector files that the second engines wrote, so no expected number comes from `blocking.rs`.

use candler_core::analysis::record::analysis_report;
use candler_core::analysis::report::{Report, ReportInput, RunView};
use candler_core::evaluation::selection::select::Selection;
use candler_schemas::analysis::{AnalysisReport, Entry, Tested};
use candler_test_core::fixtures::analysis::Spec;
use serde_json::json;

use super::guard_analysis_report::{evaluator, store_of};

/// The record of the report over a store.
fn record_of(selection: &Selection, runs: Vec<RunView>) -> AnalysisReport {
    let report = Report::build(ReportInput {
        selection: selection.clone(),
        evaluator: evaluator(),
        runs,
        unsealed: Vec::new(),
    })
    .expect("the report builds");
    analysis_report(&report).expect("the record")
}

/// The tested entries of the comparison on `factor`, one per expectation, in the record's order.
fn tested_on<'a>(record: &'a AnalysisReport, factor: &str) -> Vec<&'a Tested> {
    let comparison = record
        .comparisons
        .iter()
        .find(|c| c.factor == factor)
        .unwrap_or_else(|| panic!("a comparison on {factor}"));
    comparison
        .entries
        .iter()
        .map(|entry| {
            let Entry::Tested(tested) = entry else {
                panic!("a tested entry, not {entry:?}");
            };
            &**tested
        })
        .collect()
}

/// The 2 by 2 store of two blocks `x` and `y`: each block is `(passes, runs)` for `alpha` (arm A)
/// and for `beta` (arm B), the factors being `plan.model` and `plan.other`.
fn two_blocks(blocks: [((u64, u64), (u64, u64)); 2]) -> (Selection, Vec<RunView>) {
    let mut cells = Vec::new();
    for (other, (alpha, beta)) in ["x", "y"].into_iter().zip(blocks) {
        for (model, (passes, count)) in [("alpha", alpha), ("beta", beta)] {
            let mut spec = Spec::new(model, 1);
            spec.extra = vec![("plan.other", json!(other))];
            spec.factors = vec!["plan.model", "plan.other"];
            cells.push((spec, passes, count));
        }
    }
    store_of(&cells)
}

/// Guards: a design with one block gets the mid-p and the difference B minus A, and the choice
/// reads the design alone.
/// Oracle: the mid-p of 3/4 against 1/4 by hand, over the hypergeometric pmf (1, 16, 36, 16, 1)/70:
/// 2/70 for the two less likely tables plus half of 32/70 for the two as likely, 18/70; the
/// difference is 1/4 − 3/4.
/// Bite: `choose` gives `Battery::Cmh` for one block.
#[test]
fn one_block_uses_midp() {
    let (selection, runs) =
        store_of(&[(Spec::new("alpha", 1), 3, 4), (Spec::new("beta", 1), 1, 4)]);
    let record = record_of(&selection, runs);
    let [tested] = tested_on(&record, "plan.model")[..] else {
        panic!("one tested entry");
    };
    assert_eq!(tested.battery.as_deref(), Some("mid_p"));
    assert_eq!(tested.blocks, 1);
    assert!(!tested.fallback);
    assert_eq!(
        (tested.a.k, tested.a.n, tested.b.k, tested.b.n),
        (3, 4, 1, 4)
    );
    assert!((tested.p - 18.0 / 70.0).abs() < 1e-12, "{}", tested.p);
    assert!((tested.diff.expect("a difference") + 0.5).abs() < 1e-12);
    assert_eq!(tested.per_block.len(), 1);
}

/// Guards: two blocks or more run the CMH test, not a pooled table.
/// Oracle: the CMH statistic without continuity correction by hand over the two blocks (20/25
/// against 10/25 and 18/25 against 8/25): χ² = 16.01307, p = 6.29066e-5, and the Mantel–Haenszel
/// odds ratio of B over A is (1 + 1.12) / (6 + 6.12) = 0.174917; each block's own difference is
/// 10/25 − 20/25 and 8/25 − 18/25, both −0.4.
/// Bite: `binary` runs the mid-p on the first block whatever the number of blocks.
#[test]
fn many_blocks_use_cmh() {
    let (selection, runs) = two_blocks([((20, 25), (10, 25)), ((18, 25), (8, 25))]);
    let record = record_of(&selection, runs);
    let [tested] = tested_on(&record, "plan.model")[..] else {
        panic!("one tested entry");
    };
    assert_eq!(tested.battery.as_deref(), Some("cmh"));
    assert_eq!(tested.blocks, 2);
    assert!(!tested.fallback);
    assert!((tested.p - 6.290_664_5e-5).abs() < 1e-9, "{}", tested.p);
    let or_mh = tested.or_mh.expect("an odds ratio");
    assert!((or_mh - 0.174_917_49).abs() < 1e-7, "{or_mh}");
    assert_eq!(tested.per_block.len(), 2);
    for block in &tested.per_block {
        assert!((block.diff + 0.4).abs() < 1e-12, "{}", block.diff);
    }
}

/// Guards: when the Mantel–Fleiss criterion fails the exact conditional mid-p is reported and the
/// fallback is recorded; a silent CMH χ² on a thin design is the bug.
/// Oracle: two blocks of 1/2 against 0/2: A's passes in the two blocks sum to 0, 1 or 2 with
/// probabilities 1/4, 1/2 and 1/4 (convolution of two hypergeometric pmfs); the observed 2 ties
/// with 0, so the mid-p is 1/4.
/// Bite: the Mantel–Fleiss condition removed from the CMH branch of `binary`, so the CMH test runs on the thin design.
#[test]
fn cmh_falls_back_to_exact_when_mantel_fleiss_fails() {
    let (selection, runs) = two_blocks([((1, 2), (0, 2)), ((1, 2), (0, 2))]);
    let record = record_of(&selection, runs);
    let [tested] = tested_on(&record, "plan.model")[..] else {
        panic!("one tested entry");
    };
    assert_eq!(tested.battery.as_deref(), Some("exact_strata"));
    assert!(tested.fallback);
    assert!((tested.p - 0.25).abs() < 1e-12, "{}", tested.p);
}
