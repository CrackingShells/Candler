//! Ids and digests numbered by a counter or made of one character, for guards that need distinct
//! values and never look inside them.

use std::str::FromStr as _;

use candler_schemas::primitives::{ContainerId, Digest, JobId, RunKey};

/// A job id that is a valid `UUIDv7`, distinct for each `n`.
///
/// # Panics
///
/// Never in practice: the text is built to parse.
#[must_use]
pub fn job(n: u32) -> JobId {
    JobId::from_str(&format!("{n:08x}-0000-7000-8000-{n:012x}")).expect("a UUIDv7")
}

/// A full container id, distinct for each `n`.
///
/// # Panics
///
/// Never in practice: the text is built to parse.
#[must_use]
pub fn cid(n: u32) -> ContainerId {
    ContainerId::from_str(&format!("{n:064x}")).expect("64 hex digits")
}

/// A digest, distinct for each `n`.
///
/// # Panics
///
/// Never in practice: the text is built to parse.
#[must_use]
pub fn digest(n: u32) -> Digest {
    Digest::from_hex(&format!("{n:064x}")).expect("64 hex digits")
}

/// A run key of the cell `n`, first replicate, first attempt.
///
/// # Panics
///
/// Never in practice: the replicate and the attempt are 1.
#[must_use]
pub fn run_key(n: u32) -> RunKey {
    RunKey::new(digest(n), 1, 1).expect("a run key")
}

// The digest and request helpers are one source shared with the core's own unit tests (see `mod.rs`).
pub use super::digest::{digest_of, digest_text, request};
