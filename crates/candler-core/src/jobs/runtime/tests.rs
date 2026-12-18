//! The guards of the job runtime, and the real-Docker guards of the job supervisor, which are
//! ignored by default.

mod guard_evaluate_job;
mod guard_job_runtime;

#[cfg(unix)]
mod e2e;
