//! Guards of the refusal codes of the errors of jobs that tests of other groups cannot name.

use candler_harness::driver::DriverError;
use candler_schemas::refusal::Refusal as _;

use crate::jobs::orchestrate::config::ConfigCheckError;

/// Guards: R1 -- a `ConfigCheckError` that wraps a driver's refusal answers through the walk of
/// causes with the wrapped error's code and side, and one that wraps nothing answers with its own
/// registered code `jobs.config_check_failed`.
/// Oracle: the codes written by hand (`experiment.harness_rejected_input`,
/// `jobs.config_check_failed`) and the side of the wrapped driver error, built by hand.
/// Bite: change the code of the `Check` row of the catalogue, or make the `Driver` row answer
/// with its own code instead of the driver's.
#[test]
fn a_config_check_error_answers_with_its_own_code_or_the_wrapped_one() {
    let driver = || DriverError::HarnessRejectedInput {
        path: "/fixed/hooks".to_owned(),
        installed: "the files `a`".to_owned(),
        at: "the workspace".to_owned(),
        harness: "claude-code".to_owned(),
        output: "bad".to_owned(),
    };
    let wrapped = ConfigCheckError::Driver(driver());
    let found = crate::refusal::find(&wrapped).expect("the walk finds a refusal");
    assert_eq!(found.code().as_str(), "experiment.harness_rejected_input");
    assert_eq!(found.side().as_str(), driver().side().as_str());
    let own = ConfigCheckError::Check {
        detail: "no container".to_owned(),
    };
    let found = crate::refusal::find(&own).expect("the walk finds a refusal");
    assert_eq!(found.code().as_str(), "jobs.config_check_failed");
}
