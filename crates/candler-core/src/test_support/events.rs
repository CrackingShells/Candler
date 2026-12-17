//! An event sink that drops every event.
//!
//! This file is one source for every test build that needs it. The core's `test_support` module
//! declares it, and `candler-test-core` includes it by `#[path]` and re-exports the sink. It names
//! the core only as `candler_core::`, which resolves in the core itself through the
//! `extern crate self` line of `lib.rs`.

use candler_core::supervise::EventSink;
use candler_schemas::execution::EventPayload;
use candler_schemas::primitives::RunKey;

/// A sink that drops every event.
#[derive(Debug, Default, Clone, Copy)]
pub struct Silent;

impl EventSink for Silent {
    fn emit(&self, _run: Option<&RunKey>, _payload: EventPayload) {}
}
