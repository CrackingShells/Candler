//! The real-Docker guards of the container runner, ignored by default and run in the
//! `container-e2e-serial` and `container-e2e-parallel` nextest groups (`--run-ignored only`).
//!
//! The guards of the gateway, the supervision gates and the env image live in the crate
//! (`isolation::gateway::tests::e2e`, `jobs::runtime::tests::e2e`, `isolation::image::tests::e2e`),
//! so the items only they reach stay private.
#![cfg(unix)]

#[path = "guard_container_e2e/control_e2e.rs"]
mod control_e2e;
#[path = "guard_container_e2e/controls_e2e.rs"]
pub(crate) mod controls_e2e_runs;
#[path = "guard_container_e2e/create_e2e.rs"]
mod create_e2e;
#[path = "guard_container_e2e/mcp_tools_e2e.rs"]
mod mcp_tools_e2e;
#[path = "guard_container_e2e/opencode_stop_e2e.rs"]
mod opencode_stop_e2e;
