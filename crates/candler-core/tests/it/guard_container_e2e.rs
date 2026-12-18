//! The real-Docker guards of the container runner, ignored by default and run in the
//! `container-e2e-serial` and `container-e2e-parallel` nextest groups (`--run-ignored only`).
//!
//! `container_run_e2e`, `container_stop_e2e`, `env_image_e2e`, `controls_e2e` and
//! `opencode_stop_e2e` hold their guards. `gateway_e2e` and `supervision_gates_e2e` each hold one ignored placeholder that panics, so the container
//! gate cannot pass before they hold their own guards.
#![cfg(unix)]

#[path = "guard_container_e2e/egress_e2e.rs"]
mod egress_e2e;
#[path = "guard_container_e2e/env_image_e2e.rs"]
mod env_image_e2e;
#[path = "guard_container_e2e/gateway_e2e.rs"]
mod gateway_e2e;

#[path = "guard_container_e2e/supervision_gates_e2e.rs"]
mod supervision_gates_e2e;
