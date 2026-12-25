//! The operations of Candler: what a surface calls, and what it answers with.
//!
//! Every surface, the command line or a program that links this crate, calls the same
//! operations. An operation that has a document to give answers with a record of
//! `candler_schemas`. These answer with something else, which their pages describe:
//! [`wait::wait`], [`events::events`], [`inspect::transcript`], [`kill::kill_targets`],
//! [`evaluate::prepare`], whose answer is what [`evaluate::start`] takes in place of a request,
//! and [`supervise::supervise`], the other side of the jobs that [`run::run`] and
//! [`evaluate::start`] start. Any of them can fail with an [`error::OpError`], and
//! [`error::OpError::record`] is the `refusal/1` record of that error, the one a surface prints or
//! returns. A failure names its operation by the verb of the command line: that of
//! [`list_jobs::list_jobs`] says `ps`, and that of [`events::events`] says `watch`. No verb is
//! [`wait::wait`] alone, so its failures say `wait`.
//!
//! Every operation takes a [`context::Context`]. One whose work can be partly done when it fails
//! answers with a [`context::Outcome`].
//!
//! Operations read and write the store on the thread that polls them, and importing or analysing
//! a large store takes minutes. A caller that serves requests runs those off its request loop.
//!
//! A caller builds the context once and passes it to each call:
//!
//! ```no_run
//! use candler_core::ops::context::Context;
//! use candler_core::ops::list_jobs::list_jobs;
//! use candler_core::runner::harnesses::Harnesses;
//!
//! // `Harnesses::new` takes the drivers you ship, such as `ClaudeCodeDriver::new()` of the crate
//! // `candler-harness-claude-code`, each in an `Arc`
//! # async fn example(harnesses: Harnesses) -> Result<(), Box<dyn std::error::Error>> {
//! let cwd = std::env::current_dir()?;
//! // the executable that supervises the jobs, such as an installed `candler`
//! let mut context = Context::new(cwd, harnesses, "/usr/local/bin/candler".into());
//! context.store = Some("store".into());
//! let outcome = list_jobs(&context).await?;
//! println!("{}", serde_json::to_string(&outcome.record)?);
//! // what failed comes beside the record of what was done
//! if let Some(error) = outcome.error {
//!     return Err(error.into());
//! }
//! # Ok(())
//! # }
//! ```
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
