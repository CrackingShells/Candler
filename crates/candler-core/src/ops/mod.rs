//! The operations of Candler: what a surface calls, and what it answers with.
//!
//! Every surface, the command line or a program that links this crate, calls the same
//! operations. An operation that has a document to give answers with a record of
//! `candler_schemas`; [`wait::wait`], [`events::events`] and [`inspect::transcript`] answer with
//! the values their pages describe. Any of them can fail with an [`error::OpError`], and
//! [`error::OpError::record`] is the `refusal/1` record of that error, the one a surface prints or
//! returns. A failure names its operation by the verb of the command line: that of
//! [`list_jobs::list_jobs`] says `ps`, and that of [`events::events`] says `watch`.
//!
//! Every operation takes a [`context::Context`]. One whose work can be partly done when it fails
//! answers with a [`context::Outcome`].
//!
//! A file here strings calls together, and logic lives in the module that owns the concept.
//! Dependencies point from here to the modules: a lower function returns its module's own error
//! when that is all that can go wrong, or the plain [`refusal::OpRefusal`] when it only refuses,
//! and the operation adds the verb.

pub mod analyze;
pub mod context;
pub mod diff;
pub mod error;
pub mod evaluate;
pub mod events;
pub mod ingest;
pub mod inspect;
pub mod kill;
pub mod list_experiments;
pub mod list_jobs;
pub mod refusal;
pub mod resolve;
pub mod run;
pub mod show;
pub mod supervise;
pub mod wait;
