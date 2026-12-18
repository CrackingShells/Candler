//! The real-Docker guards of the container steps, ignored by default and run with
//! `--run-ignored only` in the container-e2e groups.

mod container_run_e2e;
mod container_stop_e2e;

mod control_e2e;
mod create_e2e;
mod mcp_tools_e2e;
mod opencode_stop_e2e;
