//! The reference form: agent configuration kept outside the experiment file and named by source
//! and path. The resolver of the depth that follows reads each [`Reference`]; the experiment file
//! only carries it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::GitCommit;
use crate::primitives::{RelPath, object_only, present};

/// Agent configuration named, not held: a skill, an instruction file. It is written in `[fixed]` or
/// as a factor's level at a path that takes one (see [`takes_reference`](super::takes_reference)).
///
/// A reference is one leaf for ownership. The resolver of the depth that follows reads it and
/// replaces it in the cell by a pin, so nothing here reaches the cell digest.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(deny_unknown_fields)]
#[schemars(deny_unknown_fields)]
#[non_exhaustive]
pub struct Reference {
    /// The directory the configuration is in, as written: relative to the experiment file, or to
    /// the working directory when `--set` gives it. A URL is the resolver's to refuse.
    pub source: String,
    /// A file or a directory inside `source`. Omitted, it is the root of `source`: [`RelPath`]
    /// refuses an empty path and `.`, so omission is the one spelling of the root.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub path: Option<RelPath>,
    /// The tag of the source's git history the configuration is read at.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub tag: Option<String>,
    /// The commit the configuration is read at.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub commit: Option<GitCommit>,
}

object_only!(Reference);
