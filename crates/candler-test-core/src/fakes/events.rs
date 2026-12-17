//! Event sinks for tests: one that drops every event and one that keeps them.

// Both sinks are one source shared with the core's own unit tests.
#[path = "../../../candler-core/src/test_support/events.rs"]
mod sinks;
pub use sinks::{Recorder, Silent};
