//! Test support shared by the guards of more than one crate, behind the `test-support` feature:
//! stored state built through Candler's producers ([`manifest`], [`store`]), the fabricated runs
//! and outcome records of the analysis guards ([`analysis`]), the evaluator
//! environment built once per lock digest ([`env`], over [`template`]), and the event sinks and
//! ids the guards share ([`fakes`], [`ids`]).
//!
//! A builder only chooses inputs: every digest, source and stored file comes from the production
//! code. A builder that cannot build what it was asked for panics with the input that failed, so a
//! guard's failure reports it; each such function says so in a `# Panics` section.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a test builder that fails to build what a guard asked for panics with the input"
)]

pub mod analysis;
pub mod env;
pub mod fakes;
pub mod ids;
pub mod manifest;
pub mod store;
pub mod template;
