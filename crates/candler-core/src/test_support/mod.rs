//! Helpers that more than one unit test of this crate needs. Compiled only for tests.
//!
//! - **T1.** Only a test build compiles this module (`#[cfg(test)]` in `lib.rs`); nothing in it is
//!   reachable from a production build.
//! - **T2.** It holds only what at least two guards need. A helper one guard uses stays with it.
//! - **T3.** It reads nothing outside this package, so the crate stays publishable.
//! - **T4.** A file here that names the core only as `candler_core::` is one source for several
//!   test builds: `lib.rs` has `#[cfg(test)] extern crate self as candler_core;`, so the path
//!   resolves in the crate itself, and the integration tests and `candler-test-core` include the
//!   file by `#[path]`. Such a file is written with `pub` items so that those builds can re-export
//!   them; the module is private, so nothing leaves the crate. A helper that needs a `pub(crate)`
//!   item of the core stays in-crate only and has no such include.
//! - **T5.** `legacy/` is such a chain of three files (the oracle of the legacy import, its rules
//!   and its mini-corpus helpers) under one `mod.rs`, which the integration binary includes. A unit
//!   test reaches it as `crate::test_support::legacy::{import, oracle, rules}`.

pub(crate) mod analysis_fixtures;
pub(crate) mod container_stop;
pub(crate) mod design;
pub(crate) mod digest;
pub(crate) mod docker;
#[expect(dead_code, reason = "each include site uses only part of the file")]
pub(crate) mod docker_fakes;
pub(crate) mod driver;
pub(crate) mod evaluator_env;
#[cfg(unix)]
pub(crate) mod events;
#[expect(
    unused_imports,
    reason = "each include site uses only part of the file"
)]
pub(crate) mod gateway;
pub(crate) mod hostports;
#[expect(
    unused_imports,
    reason = "each include site uses only part of the file"
)]
pub(crate) mod ids;
pub(crate) mod job_evaluate;
pub(crate) mod job_orchestrate;
pub(crate) mod job_runtime;
pub(crate) mod job_store;
#[expect(
    dead_code,
    reason = "a unit test uses part of what the integration binary shares"
)]
pub(crate) mod legacy;
#[expect(
    dead_code,
    unused_imports,
    reason = "each include site uses only part of the file"
)]
pub(crate) mod manifest;
pub(crate) mod mini_store;
#[expect(dead_code, reason = "each include site uses only part of the file")]
pub(crate) mod pins;
#[cfg(unix)]
#[expect(dead_code, reason = "each include site uses only part of the file")]
pub(crate) mod process;
#[expect(dead_code, reason = "each include site uses only part of the file")]
pub(crate) mod run_plan;
pub(crate) mod run_spec;
pub(crate) mod sealed_run;
pub(crate) mod session_rig;
pub(crate) mod start;
pub(crate) mod store_fixtures;
#[cfg(unix)]
pub(crate) mod template;
pub(crate) mod test_image;
pub(crate) mod vectors;
pub(crate) mod wiring;
pub(crate) use docker::fake_docker;
pub(crate) mod scan;
pub(crate) use scan::scan;
