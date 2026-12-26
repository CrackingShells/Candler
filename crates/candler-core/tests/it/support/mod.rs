//! Helpers shared by the core's guard binaries.
pub mod legacy_import;
pub use crate::legacy::rules as legacy_rules;
#[path = "../../../src/test_support/scan.rs"]
pub mod scan;
pub use scan::{assert_clean, scan};
