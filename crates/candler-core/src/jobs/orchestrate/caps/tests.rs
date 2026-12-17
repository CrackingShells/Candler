//! Guards of the table of runs in flight.

use super::{LiveRuns, stop_live};
use crate::jobs::model::JobCause;
use crate::test_support::ids::run_key;

/// Guards: I20 -- a run that enters after a stop starts already told to stop; a table never
/// stopped tells nothing.
/// Oracle: R01 §Budget ("crossing a job cap ... live runs"); literal causes.
/// Bite: drop the seeding of the channel in `LiveRuns::enter`.
#[test]
fn b34_run_entering_after_a_stop_hears_it() {
    let key = run_key(3);
    let calm = LiveRuns::new();
    assert_eq!(
        *calm.enter(&key).borrow(),
        None,
        "a table that was never stopped tells a new run nothing"
    );
    let stopped = LiveRuns::new();
    stop_live(&stopped, JobCause::BudgetStop);
    let late = stopped.enter(&key);
    assert_eq!(
        *late.borrow(),
        Some(JobCause::BudgetStop),
        "a run that enters after a stop starts told to stop"
    );
    stop_live(&stopped, JobCause::Killed);
    assert_eq!(
        *late.borrow(),
        Some(JobCause::Killed),
        "a later kill replaces the budget stop"
    );
    assert_eq!(
        *stopped.enter(&run_key(4)).borrow(),
        Some(JobCause::Killed),
        "a run that enters after the kill starts killed"
    );
}
