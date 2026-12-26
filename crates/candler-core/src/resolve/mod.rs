//! Resolution of an experiment: project and user configuration, layered values with their sources, and preflight steps.

mod archive;
pub mod config;
#[cfg(unix)]
pub(crate) mod foreground;
pub mod layers;
pub mod paths;
pub mod preflight;
pub(crate) mod reference;
pub(crate) mod refusal;
#[cfg(unix)]
pub mod steps;
#[cfg(unix)]
pub mod store_root;
