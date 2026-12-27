//! The guards of the job runtime, and the real-Docker guards of the job supervisor, which are
//! ignored by default.

mod guard_evaluate_job;
mod guard_job_runtime;
mod guard_kill_live;
mod guard_op_supervisor;

#[cfg(unix)]
mod e2e;

mod guard_detach;
mod guard_spec_file;
