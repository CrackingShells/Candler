//! The reference form: agent configuration kept outside the experiment file and named by source
//! and path, the pin a cell holds in its place, and the `ref:` entry of a build setting that names
//! a file inside a reference.
//!
//! The resolver of the depth that follows builds a [`ReferencePin`] from each [`Reference`] and
//! reads each [`RefEntry`]; the experiment file only carries them.

use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ExecutionError, GitCommit, paths, takes_reference};
use crate::primitives::{Digest, FieldPath, RelPath, object_only, present};

/// Agent configuration named, not held: a skill, an instruction file. It is written in `[fixed]` or
/// as a factor's level at a path that takes one (see [`takes_reference`](super::takes_reference)).
///
/// A reference is one leaf for ownership. The resolver replaces it in the cell by its
/// [`ReferencePin`], so nothing here reaches the cell digest.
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

impl Reference {
    /// A reference to the root of `source`, with no path, tag or commit; those are public fields to
    /// set. The struct is `non_exhaustive`, so a caller outside this crate builds one through this
    /// constructor, whatever the form it reads it from.
    #[must_use]
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            path: None,
            tag: None,
            commit: None,
        }
    }
}

/// What a cell holds in place of a [`Reference`]: the extracted content's path and digest and its
/// git identity, and no `source`, so two checkouts of one commit give one cell.
///
/// This serde form is the canonical form the cell digest hashes. The depth 3 resolver builds it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(remote = "Self")]
#[serde(deny_unknown_fields)]
#[schemars(deny_unknown_fields)]
#[non_exhaustive]
pub struct ReferencePin {
    /// The file or directory of the source that was extracted; omitted for its root.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub path: Option<RelPath>,
    /// The content digest of the extracted path.
    pub digest: Digest,
    /// The commit the content was read at, when the source is a git checkout.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub commit: Option<GitCommit>,
    /// The tag the reference named, as its source names it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "present"
    )]
    pub tag: Option<String>,
}

object_only!(ReferencePin);

impl ReferencePin {
    /// A pin of the content with `digest`, with no path, commit or tag; those are public fields to
    /// set. The struct is `non_exhaustive`, so the resolver outside this crate can build a pin only
    /// through this constructor.
    #[must_use]
    pub const fn new(digest: Digest) -> Self {
        Self {
            path: None,
            digest,
            commit: None,
            tag: None,
        }
    }
}

/// A build entry that names a file inside a reference: `ref:<config path>/<subpath>`. The config
/// path is a dotted field path that takes a reference and holds no `/`; the subpath is a path
/// inside the extraction of the reference the cell holds there. It replaces the retired `treatment` build entry.
/// The depth 3 resolver reads it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct RefEntry {
    /// The configuration path of the reference.
    pub config_path: FieldPath,
    /// The path inside the reference's extraction.
    pub subpath: RelPath,
}

impl FromStr for RefEntry {
    type Err = ExecutionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let fault = |detail: String| ExecutionError::Document {
            detail,
            path: String::new(),
        };
        let rest = text
            .strip_prefix(paths::REFERENCE_SOURCE_PREFIX)
            .ok_or_else(|| fault(format!("`{text}` does not start with `ref:`")))?;
        let (config, subpath) = rest.split_once('/').ok_or_else(|| {
            fault(format!(
                "`{text}` has no `/` between the configuration path and the path inside it"
            ))
        })?;
        let config_path = FieldPath::from_str(config)?;
        if !takes_reference(&config_path) {
            return Err(fault(format!("`{config}` takes no reference")));
        }
        Ok(Self {
            config_path,
            subpath: RelPath::from_str(subpath)?,
        })
    }
}

impl fmt::Display for RefEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}/{}",
            paths::REFERENCE_SOURCE_PREFIX,
            self.config_path,
            self.subpath
        )
    }
}
