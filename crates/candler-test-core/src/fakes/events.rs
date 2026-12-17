//! Event sinks for tests: one that drops every event and one that keeps them.

use std::sync::{Mutex, PoisonError};

use candler_schemas::execution::EventPayload;
use candler_schemas::primitives::RunKey;

use candler_core::supervise::EventSink;

// The sink that drops every event is one source shared with the core's own unit tests.
#[path = "../../../candler-core/src/test_support/events.rs"]
mod silent;
pub use silent::Silent;

/// A sink that keeps every event it is given, in order.
#[derive(Debug, Default)]
pub struct Recorder {
    events: Mutex<Vec<(Option<RunKey>, EventPayload)>>,
}

impl Recorder {
    /// The events so far.
    #[must_use]
    pub fn events(&self) -> Vec<(Option<RunKey>, EventPayload)> {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone() // BORROW: .clone() copies the events out of the lock
    }
}

impl EventSink for Recorder {
    fn emit(&self, run: Option<&RunKey>, payload: EventPayload) {
        // BORROW: .cloned() keeps the run key for the test to read
        let run = run.cloned();
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((run, payload));
    }
}
