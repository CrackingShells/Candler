//! Resolution of an experiment: project and user configuration, layered values with their sources, and preflight steps.

pub mod config;
pub mod layers;
pub(crate) mod legacy;
pub mod paths;
pub mod preflight;
pub mod reference;
pub(crate) mod refusal;
#[cfg(unix)]
pub mod steps;
