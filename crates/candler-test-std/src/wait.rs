//! The one wait of the suite: a check that is polled while a process or a job runs elsewhere,
//! ended by a limit.

use std::time::{Duration, Instant};

/// How long a wait for something that must happen may last before a test gives up: a limit on a
/// hang, never an oracle, and far above what any wait takes. A wait that ends by this limit
/// fails the test; one that must clean up first uses [`poll`] with it.
pub const HANG: Duration = Duration::from_secs(60);

/// How long [`poll`] sleeps between two checks.
const TICK: Duration = Duration::from_millis(25);

/// Polls `check` until it holds or `limit` has passed; returns whether it held. The check runs
/// once more at the limit, so a limit of zero is one plain check.
///
/// Use it only where the caller must act before it fails (kill a child, add the child's stderr
/// to the message); every other wait is [`until`]. A check that stays false for a while proves
/// nothing about the code under test, so no caller asserts that it did not hold: that is an event
/// or an order the test observes.
#[must_use]
pub fn poll(limit: Duration, mut check: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + limit;
    loop {
        if check() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(TICK);
    }
}

/// Waits until `check` holds, for at most `limit`.
///
/// A new caller gives a limit of at least 30 s: a wait that ends early only on a loaded machine
/// is a flake, and the limit costs nothing when the check holds.
///
/// # Panics
///
/// Panics with `what` when `check` has not held within `limit`.
pub fn until(what: &str, limit: Duration, check: impl FnMut() -> bool) {
    assert!(
        poll(limit, check),
        "timed out after {limit:?} waiting for {what}"
    );
}
