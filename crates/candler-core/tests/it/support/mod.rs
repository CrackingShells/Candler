//! Helpers shared by the core's guard binaries.
//!
//! Every scan guard calls [`assert_clean`], so a scan that silently reads nothing cannot pass.
// One source with the core's own unit tests; it names the test-core fakes and ids through `super`,
// so the two re-exports below stand where `test_support` has the sources.
pub use candler_test_core::fakes::docker as docker_fakes;
pub use candler_test_core::fakes::events;
pub use candler_test_core::fixtures::ids;
#[expect(dead_code, reason = "each include site uses only part of the file")]
#[path = "../../../src/test_support/container_stop.rs"]
pub mod container_stop;
#[path = "../../../src/test_support/docker.rs"]
#[expect(dead_code, reason = "each include site uses only part of the file")]
pub mod docker;
pub mod driver;
#[expect(
    dead_code,
    unused_imports,
    reason = "each include site uses only part of the file"
)]
#[path = "../../../src/test_support/gateway.rs"]
pub mod gateway;
pub mod harness_facts;
#[path = "../../../src/test_support/hostports.rs"]
pub mod hostports;
pub mod job_evaluate;
pub mod job_orchestrate;
pub mod job_runtime;
#[path = "../../../src/test_support/job_store.rs"]
pub mod job_store;
pub mod legacy_import;
pub use crate::legacy::rules as legacy_rules;
pub mod pins;
#[path = "../../../src/test_support/process.rs"]
pub mod process;
pub mod run_plan;
pub mod session_rig;
#[path = "../../../src/test_support/test_image.rs"]
pub mod test_image;
pub mod wiring;

#[path = "../../../src/test_support/dir_scan.rs"]
mod dir_scan;
pub use dir_scan::{assert_clean, scan};

use std::path::{Path, PathBuf};

/// The fake `docker` script of the fixtures: it logs its arguments to `$FAKE_DOCKER_LOG` and
/// answers from `$FAKE_DOCKER_DIR/<verb>.out` and `<verb>.code`.
pub fn fake_docker() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/docker/fake-docker")
}
