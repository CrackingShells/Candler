//! Test support that builds on candler-core and the crates below it: [`fixtures`] holds the
//! stored state and ids that guards build through Candler's own producers, [`fakes`] the event
//! sinks and the docker seams that stand in for a process or a daemon.
//!
//! This crate is a dev-dependency only (`publish = false`, no release line). It depends on
//! candler-core without its `test-support` feature, so it names only what candler-core exposes
//! to every consumer; a fake that needs more is a seam to decide in candler-core, not a `pub`
//! item to add for a test. The `unix` gate is that of the candler-core modules it builds on.
#![cfg(unix)]

pub mod fakes;
pub mod fixtures;
