//! The guards of job orchestration that run a job over the rig of the crate.

mod e2e;
mod guard_census_gateway;
mod guard_config_check;
mod guard_controls;
mod guard_egress_proxy;
mod guard_egress_setting;
mod guard_ground_truth_refusal;
mod guard_job_orchestrate;
mod guard_server_check;
mod guard_trace_context_start;
mod guard_wiring;
