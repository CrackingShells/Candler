//! Helpers for the guards of the job store: builders and fixtures, never expected values.
use candler_schemas::execution::{JobRecord, JobState, SupervisorIdentity};
use candler_schemas::primitives::JobId;
use candler_schemas::process::ProcessStart;
use candler_test_core::fixtures::ids::digest_of;

/// A job record of `job` in `state`.
pub fn job_record(job: &JobId, state: JobState) -> JobRecord {
    JobRecord::builder()
        .id(job.clone()) // BORROW: the record owns its id
        .supervisor(SupervisorIdentity::new(4242, ProcessStart::Unavailable).expect("a supervisor"))
        .spec_digest(digest_of('b'))
        .state(state)
        .build()
        .expect("a job record")
}
