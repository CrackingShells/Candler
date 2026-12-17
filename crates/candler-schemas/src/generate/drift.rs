//! The check that keeps the committed schema files in step with the generated schemas: the
//! comparison, the blessing and the drift tests.
//!
//! Setting `CANDLER_BLESS_SCHEMAS=1` rewrites the files instead of comparing them.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{FILE_SUFFIX, GeneratedSchema, generated_schemas};

/// What was being done to a schema file or its directory when it failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(super) enum SchemaFileAction {
    /// Reading a committed file.
    Read,
    /// Creating the schema directory.
    Create,
    /// Writing a generated file.
    Write,
    /// Listing the schema directory.
    List,
}

impl fmt::Display for SchemaFileAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Read => "read",
            Self::Create => "create",
            Self::Write => "write",
            Self::List => "list",
        })
    }
}

/// The environment variable that, set to `1`, makes the drift test write the schema files
/// instead of comparing them.
pub(super) const BLESS_ENV: &str = "CANDLER_BLESS_SCHEMAS";

/// Why a committed schema file could not be checked or written.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(super) enum SchemaFileError {
    /// The file or its directory could not be read, listed or written.
    #[error("failed to {action} {}: {source}", .path.display())]
    Io {
        /// What was attempted.
        action: SchemaFileAction,
        /// The file or directory involved.
        path: PathBuf,
        /// The underlying failure.
        source: io::Error,
    },
    /// The committed file does not exist.
    #[error("schema file {} is missing (run with {BLESS_ENV}=1 to write it)", .path.display())]
    Missing {
        /// The expected location of the file.
        path: PathBuf,
    },
    /// The committed file differs from the generated text.
    #[error("schema file {} differs from its generated form (first difference at line {line}; run with {BLESS_ENV}=1 to rewrite it)", .path.display())]
    Drift {
        /// The committed file.
        path: PathBuf,
        /// The first line, counted from 1, that differs.
        line: usize,
    },
}

impl SchemaFileError {
    fn io(action: SchemaFileAction, path: &Path, source: io::Error) -> Self {
        Self::Io {
            action,
            // BORROW: .to_owned() makes the owned path the error holds
            path: path.to_owned(),
            source,
        }
    }
}

/// Compares the generated text of `root` with the file it is committed to in `dir`, or, when
/// `bless` is set, writes the generated text there instead.
///
/// Blessing creates `dir` if it is missing and leaves a file that already matches untouched.
///
/// # Errors
/// Returns [`SchemaFileError::Missing`] if the file does not exist.
/// Returns [`SchemaFileError::Drift`] if the file differs from the generated text.
/// Returns [`SchemaFileError::Io`] if the file cannot be read, or the directory or file cannot be
/// written.
pub(super) fn check_or_bless(
    root: &GeneratedSchema,
    dir: &Path,
    bless: bool,
) -> Result<(), SchemaFileError> {
    let path = dir.join(&root.file_name);
    let generated = root.render();
    let committed = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(SchemaFileError::io(SchemaFileAction::Read, &path, e)),
    };
    if bless {
        // BORROW: explicit .as_str() instead of Deref coercion
        if committed.as_deref() == Some(generated.as_str()) {
            return Ok(());
        }
        fs::create_dir_all(dir)
            .map_err(|e| SchemaFileError::io(SchemaFileAction::Create, dir, e))?;
        return fs::write(&path, generated)
            .map_err(|e| SchemaFileError::io(SchemaFileAction::Write, &path, e));
    }
    match committed {
        None => Err(SchemaFileError::Missing { path }),
        Some(text) if text == generated => Ok(()),
        Some(text) => Err(SchemaFileError::Drift {
            line: first_difference(&text, &generated),
            path,
        }),
    }
}

/// Lists the schema files in `dir` that no root generates, in name order.
///
/// A missing directory holds none. Files that do not end in `.schema.json` are not schema files.
///
/// # Errors
/// Returns [`SchemaFileError::Io`] if the directory cannot be listed.
pub(super) fn unexpected_files(
    roots: &[GeneratedSchema],
    dir: &Path,
) -> Result<Vec<String>, SchemaFileError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(SchemaFileError::io(SchemaFileAction::List, dir, e)),
    };
    let mut names = entries
        .map(|entry| entry.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<Vec<String>, io::Error>>()
        .map_err(|e| SchemaFileError::io(SchemaFileAction::List, dir, e))?;
    names.retain(|name| {
        name.ends_with(FILE_SUFFIX) && !roots.iter().any(|root| root.file_name == *name)
    });
    names.sort_unstable();
    Ok(names)
}

/// The 1-based number of the first line at which two texts differ.
fn first_difference(left: &str, right: &str) -> usize {
    left.lines()
        .zip(right.lines())
        .position(|(l, r)| l != r)
        .unwrap_or_else(|| left.lines().count().min(right.lines().count()))
        + 1
}

fn schema_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("schema")
}

#[test]
fn committed_schemas_have_no_drift() {
    let bless = std::env::var(BLESS_ENV).is_ok_and(|value| value == "1");
    for root in generated_schemas() {
        if let Err(e) = check_or_bless(&root, &schema_dir(), bless) {
            panic!("{e}");
        }
    }
}

#[test]
fn every_committed_schema_file_has_a_root() {
    match unexpected_files(&generated_schemas(), &schema_dir()) {
        Ok(stale) => assert!(
            stale.is_empty(),
            "schema files without a generated root, delete them: {stale:?}"
        ),
        Err(e) => panic!("{e}"),
    }
}
