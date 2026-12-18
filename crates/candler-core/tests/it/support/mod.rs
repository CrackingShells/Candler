//! Helpers shared by the core's guard binaries.
// One source with the core's own unit tests; it names the test-core fakes and ids through `super`,
// so the two re-exports below stand where `test_support` has the sources.
pub use candler_test_core::fakes::events;
pub use candler_test_core::fixtures::ids;
pub use candler_test_core::fixtures::manifest;
pub use candler_test_core::fixtures::store as store_fixtures;
pub mod legacy_import;
pub use crate::legacy::rules as legacy_rules;
#[path = "../../../src/test_support/job_store.rs"]
pub mod job_store;
#[expect(
    dead_code,
    unused_imports,
    reason = "each include site uses only part of the file"
)]
#[path = "../../../src/test_support/pins.rs"]
pub mod pins;
#[expect(dead_code, reason = "each include site uses only part of the file")]
#[path = "../../../src/test_support/run_plan.rs"]
pub mod run_plan;
#[path = "../../../src/test_support/scan.rs"]
pub mod scan;
pub use scan::{assert_clean, scan};
#[path = "../../../src/test_support/hostports.rs"]
pub mod hostports;
