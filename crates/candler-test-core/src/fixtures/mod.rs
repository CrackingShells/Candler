//! Fixtures shared by the guards of more than one crate: stored state built through Candler's
//! producers ([`manifest`], [`store`]), the fabricated runs and outcome records of the analysis
//! guards ([`analysis`]), the evaluator environment built once per lock digest
//! ([`env`](mod@env), over [`template`]), and the ids the guards share ([`ids`]).
//!
//! A builder only chooses inputs: every digest, source and stored file comes from the production
//! code. A builder that cannot build what it was asked for panics with the input that failed, so a
//! guard's failure reports it; each such function says so in a `# Panics` section.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a test builder that fails to build what a guard asked for panics with the input"
)]

// One source each with the core's own unit tests (`candler-core/src/test_support/`); they reach one
// another as siblings, so they are declared here beside `ids` and `manifest`.
#[path = "../../../candler-core/src/test_support/analysis_fixtures.rs"]
pub mod analysis;
#[path = "../../../candler-core/src/test_support/digest.rs"]
mod digest;
#[path = "../../../candler-core/src/test_support/evaluator_env.rs"]
pub mod env;
#[path = "../../../candler-core/src/test_support/ids.rs"]
pub mod ids;
#[path = "../../../candler-core/src/test_support/manifest.rs"]
pub mod manifest;
#[path = "../../../candler-core/src/test_support/run_spec.rs"]
mod run_spec;
#[path = "../../../candler-core/src/test_support/start.rs"]
pub mod start;
#[expect(
    clippy::must_use_candidate,
    reason = "the run is written to the store; a guard often needs no key"
)]
#[path = "../../../candler-core/src/test_support/store_fixtures.rs"]
pub mod store;
#[path = "../../../candler-core/src/test_support/template.rs"]
pub mod template;
pub use crate::fakes::events;
