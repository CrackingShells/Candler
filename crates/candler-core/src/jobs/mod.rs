//! Jobs: the job directory and its locks, the slots, the lost-job recovery, the supervisor that
//! runs a job and the orchestration of its runs.
//!
//! A job is one invocation of an experiment. Its directory under the store holds the event log,
//! the records of the children and containers it started, and the slots that bound its parallelism.

pub mod dir;
pub mod events;
pub mod follow;
pub(crate) mod list;
pub(crate) mod lock;
pub mod lost;
pub(crate) mod model;
pub(crate) mod orchestrate;
pub(crate) mod refusal;
pub mod runtime;
pub mod slots;
pub(crate) mod stop;
pub(crate) mod view;
