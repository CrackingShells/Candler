//! Helpers shared by the core's guard binaries.
// One source with the core's own unit tests; it names the test-core fakes and ids through `super`,
// so the two re-exports below stand where `test_support` has the sources.
pub use candler_test_core::fakes::docker as docker_fakes;
pub use candler_test_core::fakes::events;
pub use candler_test_core::fixtures::ids;
pub use candler_test_core::fixtures::manifest;
pub use candler_test_core::fixtures::store as store_fixtures;
#[expect(dead_code, reason = "each include site uses only part of the file")]
#[path = "../../../src/test_support/container_stop.rs"]
pub mod container_stop;
#[path = "../../../src/test_support/docker.rs"]
#[expect(dead_code, reason = "each include site uses only part of the file")]
pub mod docker;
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
#[expect(dead_code, reason = "each include site uses only part of the file")]
#[path = "../../../src/test_support/job_orchestrate.rs"]
pub mod job_orchestrate;
pub mod job_runtime;
#[path = "../../../src/test_support/job_store.rs"]
pub mod job_store;
pub use candler_test_core::fixtures::start;
pub mod legacy_import;
pub use crate::legacy::rules as legacy_rules;
#[expect(
    dead_code,
    unused_imports,
    reason = "each include site uses only part of the file"
)]
#[path = "../../../src/test_support/pins.rs"]
pub mod pins;
#[expect(dead_code, reason = "each include site uses only part of the file")]
#[path = "../../../src/test_support/process.rs"]
pub mod process;
#[expect(dead_code, reason = "each include site uses only part of the file")]
#[path = "../../../src/test_support/run_plan.rs"]
pub mod run_plan;
#[path = "../../../src/test_support/scan.rs"]
pub mod scan;
#[path = "../../../src/test_support/test_image.rs"]
pub mod test_image;
pub use gateway::fake_docker;
pub use scan::{assert_clean, scan};
