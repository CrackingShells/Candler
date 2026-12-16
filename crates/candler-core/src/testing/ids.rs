//! Ids and digests numbered by a counter or made of one character, for guards that need distinct
//! values and never look inside them.

use std::str::FromStr as _;

use candler_schemas::primitives::{ContainerId, Digest, JobId, RequestId, RunKey};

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

/// A digest made of the character `c`, distinct for each character.
///
/// # Panics
///
/// Never in practice: the text is built to parse.
#[must_use]
pub fn digest_of(c: char) -> Digest {
    digest_text(c).parse().expect("a digest")
}

/// A request id, a `UUIDv7`, distinct for each `n`.
///
/// # Panics
///
/// Panics when `n` does not fit 64 bits; the text is otherwise built to parse.
#[must_use]
pub fn request<N: TryInto<u64, Error: std::fmt::Debug>>(n: N) -> RequestId {
    let n: u64 = n.try_into().expect("a counter that fits 64 bits");
    RequestId::from_str(&format!("01926b3a-7c3e-7a1b-8c4d-{n:012x}")).expect("a request id")
}

/// The text of a digest made of the character `c`.
#[must_use]
pub fn digest_text(c: char) -> String {
    format!("sha256:{}", String::from(c).repeat(64))
}
