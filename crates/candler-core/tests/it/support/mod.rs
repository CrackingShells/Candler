//! Helpers shared by the core's guard binaries.
pub mod legacy_import;
pub use crate::legacy::rules as legacy_rules;
#[expect(
    dead_code,
    unused_imports,
    reason = "each include site uses only part of the file"
)]
#[path = "../../../src/test_support/pins.rs"]
pub mod pins;
#[path = "../../../src/test_support/scan.rs"]
pub mod scan;
pub use scan::{assert_clean, scan};
#[path = "../../../src/test_support/hostports.rs"]
pub mod hostports;
