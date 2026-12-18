//! Helpers for tests that depend on `std` alone: [`oracle`] holds the expectations a guard
//! compares against (the tree walks, the leak scan), [`wait`] the one bounded wait, [`start`] the
//! start time of a process and [`lock`] the lock of a job.
//!
//! This crate is a dev-dependency only (`publish = false`, no release line). It depends on `std`
//! alone, and never on a Candler crate: a guard that checks the production walker, a digest or
//! a scan must keep an expectation that does not come from the code it checks.

pub mod lock;
pub mod oracle;
pub mod start;
pub mod wait;
