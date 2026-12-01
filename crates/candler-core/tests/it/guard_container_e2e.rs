//! The real-Docker guards of the container runner, ignored by default and run in the
//! `container-e2e` nextest group (`--run-ignored only`).
//!
//! `container_run_e2e`, `container_stop_e2e`, `env_image_e2e`, `controls_e2e`, `version_probe_e2e` and `opencode_stop_e2e` hold their guards. `gateway_e2e`
//! and `supervision_gates_e2e` each hold one ignored placeholder that panics, so the container
//! gate cannot pass before they hold their own guards.
#![cfg(unix)]

#[path = "guard_container_e2e/container_run_e2e.rs"]
mod container_run_e2e;
#[path = "guard_container_e2e/container_stop_e2e.rs"]
mod container_stop_e2e;
#[path = "guard_container_e2e/control_e2e.rs"]
mod control_e2e;
#[path = "guard_container_e2e/controls_e2e.rs"]
pub(crate) mod controls_e2e_runs;
#[path = "guard_container_e2e/create_e2e.rs"]
mod create_e2e;
#[path = "guard_container_e2e/egress_e2e.rs"]
mod egress_e2e;
#[path = "guard_container_e2e/egress_proxy_e2e.rs"]
mod egress_proxy_e2e;
#[path = "guard_container_e2e/env_image_e2e.rs"]
mod env_image_e2e;
#[path = "guard_container_e2e/gateway_e2e.rs"]
mod gateway_e2e;
#[path = "guard_container_e2e/opencode_stop_e2e.rs"]
mod opencode_stop_e2e;
#[path = "guard_container_e2e/plugin_env_e2e.rs"]
mod plugin_env_e2e;
#[path = "guard_container_e2e/preflight_e2e.rs"]
mod preflight_e2e;
#[path = "guard_container_e2e/supervision_gates_e2e.rs"]
mod supervision_gates_e2e;
#[cfg(test)]
#[path = "guard_container_e2e/version_probe_e2e.rs"]
pub(crate) mod version_probe_e2e;
