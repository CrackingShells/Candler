//! Candler harness interface.
//!
//! A harness driver describes how to prepare, launch, observe, stop and collect one agent
//! harness, and a trace reader turns the harness's raw output into normalised sessions. Both are
//! synchronous and return data: a driver never spawns, signals or opens a socket, and the core
//! runs every command and HTTP call a driver describes.
//!
//! - [`spec`] holds the data a driver returns to the core.
//! - [`driver`] holds [`driver::HarnessDriver`] and its error.
//! - [`agent_config`] holds the one reader of a cell's instruction texts and hooks.
//! - [`skills`] holds [`skills::SkillTree`], where a harness reads its skills.
//! - [`reader`] holds [`reader::TraceReader`], its frame input and its error.

#![deny(clippy::allow_attributes)]

pub mod agent_config;
#[cfg(feature = "conformance")]
pub mod conformance;
pub mod driver;
pub mod layout;
pub mod mcp;
pub mod reader;
pub mod refusal;
pub mod skills;
pub mod spec;
