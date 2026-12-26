//! The evidence a run leaves: its census, the leak check, its session measures and
//! its tree.

pub(crate) mod census;
pub(crate) mod leak;
mod measure;
pub mod provenance;
pub(crate) mod run;
pub(crate) mod session;
pub(crate) mod tree;

use candler_schemas::execution::RunTree;
use candler_schemas::primitives::Digest;

/// A file the run produced and its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OutputDigest {
    /// The path relative to the workspace.
    pub path: String,
    /// The digest of the content.
    pub digest: Digest,
    /// Whether the file has an execute bit for the owner, the group or others.
    pub executable: bool,
}

/// A file the run was given and its digest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct InputDigest {
    /// The path relative to the workspace.
    pub path: String,
    /// The digest of the content.
    pub digest: Digest,
}

/// What the run was given.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Inputs {
    /// The digest of every input file.
    pub digests: Vec<InputDigest>,
}

/// What a run left behind.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Evidence {
    /// The files the run produced.
    pub outputs: Vec<OutputDigest>,
    /// The tree of the run.
    pub tree: RunTree,
}

#[cfg(test)]
mod tests;
