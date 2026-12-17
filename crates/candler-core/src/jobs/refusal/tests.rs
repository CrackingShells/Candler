//! Guards of the refusal codes of the errors of jobs that tests of other groups cannot name.

use std::fs;
use std::path::Path;

use candler_harness::driver::DriverError;

use crate::jobs::orchestrate::config::ConfigCheckError;

/// Whether `codes.toml` has a row `[<section>."<code>"]` with this `side`.
fn registered(table: &toml::Table, code: &str, side: &str) -> bool {
    table
        .values()
        .filter_map(toml::Value::as_table)
        .any(|section| {
            section
                .get(code)
                .and_then(toml::Value::as_table)
                .is_some_and(|row| row.get("side").and_then(toml::Value::as_str) == Some(side))
        })
}

/// Guards: R1 -- a `ConfigCheckError` that wraps a driver's refusal answers through the walk of
/// causes with the wrapped error's code and side, one that wraps nothing answers with its own
/// code `jobs.config_check_failed`, and each `(code, side)` pair is a row of `codes.toml`.
/// Oracle: the codes and sides written by hand (`experiment.harness_rejected_input` and
/// `experiment`, `jobs.config_check_failed` and `environment`), and `docs/contract/codes.toml`,
/// read as data and never generated.
/// Bite: two independent routes give the wrapped code, so only both mutations together bite: the
/// `Driver` arm of `config_answer` answering with the wrapper, and the `Driver` row of the
/// catalogue made a coded row instead of a `delegate`. Alone, each leaves the test green. The code
/// of the `Check` row changed, or the side of either row changed to `Experiment` (no row of
/// `codes.toml` has that pair), bite alone.
#[test]
fn a_config_check_error_answers_with_its_own_code_or_the_wrapped_one() {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/contract/codes.toml"),
    )
    .expect("codes.toml is read");
    let table: toml::Table = text.parse().expect("codes.toml parses");
    let wrapped = ConfigCheckError::Driver(DriverError::HarnessRejectedInput {
        path: "/fixed/hooks".to_owned(),
        installed: "the files `a`".to_owned(),
        at: "the workspace".to_owned(),
        harness: "claude-code".to_owned(),
        output: "bad".to_owned(),
    });
    let own = ConfigCheckError::Check {
        detail: "no container".to_owned(),
    };
    for (error, code, side) in [
        (&wrapped, "experiment.harness_rejected_input", "experiment"),
        (&own, "jobs.config_check_failed", "environment"),
    ] {
        let found = crate::refusal::find(error).expect("the walk finds a refusal");
        let (code_of, side_of) = (found.code(), found.side());
        let (found_code, found_side) = (code_of.as_str(), side_of.as_str());
        assert!(
            registered(&table, found_code, found_side),
            "{found_code} ({found_side}) is no row of codes.toml"
        );
        assert_eq!(found_code, code);
        assert_eq!(found_side, side, "{code}: side");
    }
}
