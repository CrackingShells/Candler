//! Fakes of what Candler runs against: [`docker`] for the container seams and the jobs view,
//! [`events`] for the supervisor's event sinks.

// One source with the core's own unit tests (`candler-core/src/test_support/`).
#[path = "../../../candler-core/src/test_support/docker_fakes.rs"]
pub mod docker;
pub mod events;
