//! The event sink of the command line, which it hands to the core.

use candler_core::supervise::EventSink;
use candler_schemas::execution::EventPayload;
use candler_schemas::primitives::RunKey;

/// The sink the supervisor reports to: one JSON line per event on stderr.
#[derive(Debug, Default, Clone, Copy)]
pub struct StderrSink;

impl EventSink for StderrSink {
    fn emit(&self, run: Option<&RunKey>, payload: EventPayload) {
        if let Ok(line) = serde_json::to_string(&payload) {
            match run {
                Some(run) => eprintln!("candler: event {run} {line}"),
                None => eprintln!("candler: event {line}"),
            }
        }
    }
}
