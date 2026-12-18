//! The digest and the request id a fabricated record is made of.
//!
//! This file is one source for every test build that needs it. The core's `test_support` module
//! declares it, and `candler-test-core` includes it by `#[path]` and re-exports it as `ids`. It
//! names no module of the core.

use std::str::FromStr as _;

use candler_schemas::primitives::{Digest, RequestId};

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
