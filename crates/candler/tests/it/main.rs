//! The integration tests of this crate, one binary: one module per former test file.
#![cfg(test)]

mod support;

/// The binary's driver registry, compiled from its source so the capability page reads the drivers
/// the binary registers.
#[path = "../../src/drivers.rs"]
#[expect(
    dead_code,
    reason = "the page reads the registry's drivers, not every method"
)]
mod drivers;

mod contract_pages;
mod guard_analyze;
mod guard_analyze_golden;
mod guard_cli;
mod guard_cli_e2e;
mod guard_cli_evaluate;
mod guard_cli_kill;
mod guard_cli_kill_live;
mod guard_cli_observe;
mod guard_cli_refusal;
mod guard_cli_run;
mod guard_cli_surface;
mod guard_driver_answers;
mod guard_eval_infra;
mod guard_golden_design;
mod guard_ground_truth_cli;
mod guard_ingest;
mod guard_input_seam;
mod guard_inspect;
mod guard_inspect_mcp_config;
mod guard_instruction_collision;
mod guard_mcp_origin;
mod guard_registry;
mod guard_run_context_files;
mod guard_run_evaluate;
