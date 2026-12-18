//! What the guards of the legacy import share: the independent oracle ([`oracle`]), the import
//! rules of the mini-corpus ([`rules`]) and the mini-corpus, the reader and the import into a
//! store ([`import`]).
//!
//! One source for two builds (T4 of [`super`]). This file is a `mod.rs`, so the three files below
//! are found beside it wherever it is included, and they reach one another as `super::` siblings:
//! the unit tests of the core declare it as `test_support::legacy`, and the integration binary
//! includes it with `#[path = "../../src/test_support/legacy/mod.rs"] mod legacy;`. Each file names
//! the core only as `candler_core::` and uses only its public items.
pub mod import;
pub mod oracle;
pub mod rules;
