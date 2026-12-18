//! The one bridge between the start time an oracle reads and the start time a record stores.

use candler_schemas::process::ProcessStart;
use candler_test_std::start::Start;

/// Whether `live`, read from the operating system, is the start `recorded` names. A start that is
/// unavailable on either side never matches. A macOS record keeps microseconds that the reader of
/// `candler-test-std` does not see, so the two agree on whole seconds.
#[must_use]
pub fn is_recorded_start(live: &Start, recorded: &ProcessStart) -> bool {
    match (live, recorded) {
        (
            Start::Linux { boot_id, ticks },
            ProcessStart::Linux {
                boot_id: kept,
                ticks: at,
                ..
            },
        ) => boot_id == kept.as_str() && ticks == at,
        (Start::Darwin { sec }, ProcessStart::Darwin { sec: at, .. }) => sec == at,
        _ => false,
    }
}

/// The record form of `live`, for a guard that must hand a start to a type that stores one (an
/// event or a fake's answer that only echoes it). A macOS start has no microseconds, so it is never
/// the start a record of that process holds: do not give it to a check that compares with the
/// system.
///
/// # Panics
/// Panics when the boot identifier of `live` is not a valid one.
#[must_use]
pub fn as_recorded(live: &Start) -> ProcessStart {
    match live {
        Start::Linux { boot_id, ticks } => ProcessStart::linux(
            boot_id
                .parse()
                .expect("the boot id of the system is a UUID"),
            *ticks,
        ),
        Start::Darwin { sec } => ProcessStart::darwin(*sec, 0),
        // EXPLICIT: `Start::Unavailable` and any start this host does not report are no start
        Start::Unavailable | _ => ProcessStart::Unavailable,
    }
}
