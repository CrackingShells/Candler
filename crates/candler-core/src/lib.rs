//! Candler core: resolution in [`resolve`], process supervision in [`supervise`], raw frame files
//! in [`frames`], trace normalisation in [`trace`], the run store in [`store`], the legacy
//! importer in [`import`], plug-in evaluation in [`evaluation`], container isolation in
//! `isolation`, jobs in `jobs`, running one cell in `runner`, the operations every surface calls in
//! `ops`, and what an experiment file says in
//! [`experiment`] and [`manifest`].

#![deny(clippy::allow_attributes)]

// The shared test sources name the core as `candler_core::`; this makes that path resolve here.
#[cfg(test)]
extern crate self as candler_core;

pub mod analysis;
pub mod evaluation;
pub mod experiment;
pub mod frames;
pub mod import;
#[cfg(unix)]
pub mod isolation;
#[cfg(unix)]
pub mod jobs;
pub mod manifest;
#[cfg(unix)]
pub mod ops;
pub mod refusal;
pub mod resolve;
#[cfg(unix)]
pub mod runner;
pub mod store;
#[cfg(unix)]
pub mod supervise;
#[cfg(test)]
mod test_support;
pub mod trace;
pub(crate) mod tree;
