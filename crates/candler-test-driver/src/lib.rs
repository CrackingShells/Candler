//! The driver test crate: the shared fixture suite every harness driver runs on its own recorded
//! fixtures.
//!
//! This crate may depend on `candler-harness` and `candler-schemas` only, and no product crate
//! depends on it except as a dev-dependency.
//!
//! - [`conformance`] holds the suite: [`conformance::run`], its [`conformance::Case`]s and its
//!   [`conformance::Failure`].

#![deny(clippy::allow_attributes)]

pub mod conformance;
