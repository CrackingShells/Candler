//! The integration tests of this crate, one binary: one module per former test file.
#![cfg(test)]

#[path = "../../src/test_support/legacy/mod.rs"]
mod legacy;
mod support;

use legacy::oracle;

mod guard_analysis_report;
mod guard_analysis_summary;
mod guard_assert_clean;
mod guard_frames;
mod guard_golden;
mod guard_import_mini;
mod guard_resolve;
mod guard_resolve_surface;
mod guard_seams;
mod guard_signal;
mod guard_stats;
mod guard_stats_blocking;
mod guard_store;
mod guard_test_templates;
mod guard_transcript;
mod guard_upstream_ca;
