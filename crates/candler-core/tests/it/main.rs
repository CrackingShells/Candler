//! The integration tests of this crate, one binary: one module per former test file.
#![cfg(test)]

#[path = "../../src/test_support/legacy/mod.rs"]
mod legacy;
mod support;

use legacy::oracle;

mod guard_agent_config;
mod guard_analysis_report;
mod guard_analysis_summary;
mod guard_assert_clean;
mod guard_census_gateway;
mod guard_comparability;
mod guard_config_check;
mod guard_container_e2e;
mod guard_container_guard;
mod guard_container_record;
mod guard_container_run;
mod guard_container_stop;
mod guard_controls;
mod guard_declared_inputs;
mod guard_detach;
mod guard_diff;
mod guard_egress_proxy;
mod guard_egress_setting;
mod guard_engine;
mod guard_evaluate_job;
mod guard_frames;
mod guard_golden;
mod guard_ground_truth_refusal;
mod guard_harness_facts;
mod guard_image;
mod guard_import_mini;
mod guard_job_orchestrate;
mod guard_job_runtime;
mod guard_job_store;
mod guard_protocol_client;
mod guard_ref_context;
mod guard_reference_pin;
mod guard_reference_plan;
mod guard_refusal_codes;
mod guard_registry;
mod guard_resolve;
mod guard_resolve_surface;
mod guard_run_context;
mod guard_run_evidence;
mod guard_run_exec;
mod guard_run_plan;
mod guard_seams;
mod guard_secrets_step;
mod guard_selection;
mod guard_server_check;
mod guard_session;
mod guard_settings_out_of_cell;
mod guard_signal;
mod guard_silent_acceptance;
mod guard_spec_file;
mod guard_stats;
mod guard_stats_blocking;
mod guard_store;
mod guard_supervise;
mod guard_test_templates;
mod guard_trace_context_start;
mod guard_transcript;
mod guard_upstream_ca;
mod guard_wiring;
