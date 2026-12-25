//! The harness drivers this binary ships.
//!
//! This is the one place the binary names a driver crate: everything else asks the registry for
//! the driver of a harness by name and asks the driver for the rest.

use std::sync::{Arc, LazyLock};

use candler_core::runner::harnesses::Harnesses;
use candler_harness::driver::HarnessDriver;
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_harness_opencode::driver::OpenCodeDriver;

/// The registry of the shipped harnesses, built on first use.
static BUILTIN: LazyLock<Harnesses> = LazyLock::new(|| {
    // TRAIT_OBJECT: the driver is chosen by the harness's name at runtime
    let shipped: [Arc<dyn HarnessDriver>; 2] = [
        Arc::new(ClaudeCodeDriver::new()),
        Arc::new(OpenCodeDriver::new()),
    ];
    Harnesses::new(shipped)
});

/// The registry of the harnesses this binary ships.
#[must_use]
pub fn builtin() -> &'static Harnesses {
    &BUILTIN
}
