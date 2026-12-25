//! The operations of Candler: what a surface calls, and what it answers with.
//!
//! Every surface, the command line or a program that links this crate, calls the same
//! operations. An operation answers with a record of `candler_schemas`, or with an
//! [`error::OpError`]. [`error::OpError::record`] is the `refusal/1` record of that error, the one
//! a surface prints or returns.

pub mod error;
pub mod refusal;
