//! Guards for the step of Holm's adjustment that reads the role of an expectation.

use candler_core::analysis::blocking::{holm_groups, holm_rejects};
use candler_schemas::outcome::Role;

/// Guards: a descriptive entry is never rejected, whatever its raw p. `analyze` never reaches this
/// branch (a descriptive expectation is left out of the tests before Holm runs, so the record
/// holds no test of it), which is why the guard sits beside the step and not over `analyze`.
/// Oracle: by hand, p 0.01 is below alpha for a gate and is not rejected as descriptive.
/// Bite: `holm_rejects` ignores the role, and the descriptive p of 0.01 rejects.
#[test]
fn descriptive_is_never_rejected() {
    let keys = [(0, Role::Gate), (0, Role::Descriptive), (0, Role::Quality)];
    let adjusted = holm_groups(&keys, &[0.01, 0.01, 0.2]).expect("an adjustment");
    assert_eq!(holm_rejects(&keys, &adjusted), vec![true, false, false]);
}
