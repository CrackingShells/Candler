//! Step two of a context: private copies of the chosen stored files, and the digest of what was
//! written.

use std::fs::{self, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use candler_schemas::evaluation::{ContextArtifact, ContextRaw, ContextRef, RunContext};
use candler_schemas::primitives::{Digest, RelPath};

use super::ContextError;
use super::assemble::{Assembled, AssembledFile, Served};
use crate::store::blob::digest_of_file;

/// Wraps a failed call on `path` as a [`ContextError::Io`] of `op`.
fn io_error<'a>(op: &'static str, path: &'a Path) -> impl FnOnce(io::Error) -> ContextError + 'a {
    move |source| ContextError::Io {
        op,
        path: path.to_path_buf(),
        source,
    }
}

/// The mode of a materialised file: nobody can write it.
const READ_ONLY: u32 = 0o444;
/// The mode of a materialised file that had an execute bit.
const READ_ONLY_EXEC: u32 = 0o555;
/// The mode a file has while it is being written, before it is made read-only.
const WRITING: u32 = 0o600;

/// A request's workspace: a directory outside the store with an `outputs/` that this call made.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct Workspace {
    root: PathBuf,
}

/// The real path of `path`, resolving every symbolic link of its deepest existing ancestor.
fn resolved(path: &Path) -> Result<PathBuf, ContextError> {
    let mut tail = Vec::new();
    let mut head = path.to_path_buf();
    loop {
        match head.canonicalize() {
            Ok(mut real) => {
                for part in tail.iter().rev() {
                    real.push(part);
                }
                return Ok(real);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                match (head.file_name(), head.parent()) {
                    (Some(name), Some(parent)) => {
                        tail.push(name.to_owned()); // BORROW: the tail owns its parts
                        head = parent.to_path_buf();
                    }
                    (None, _) | (_, None) => {
                        return Err(io_error("resolve the workspace", path)(error));
                    }
                }
            }
            Err(error) => return Err(io_error("resolve the workspace", &head)(error)),
        }
    }
}

impl Workspace {
    /// Prepares `root` as a workspace: it must be absolute, valid UTF-8 and outside the store at
    /// `store_root` and not above it, and the `outputs/` below it must not exist yet, so nothing but the
    /// materialised files can be there.
    ///
    /// # Errors
    /// Returns [`ContextError::Workspace`] for a relative, non-UTF-8, in-store or store-containing path and
    /// [`ContextError::Io`] when a directory cannot be made, which includes an existing `outputs/`.
    pub(crate) fn prepare(root: &Path, store_root: &Path) -> Result<Self, ContextError> {
        let refuse = |detail| ContextError::Workspace {
            path: root.to_path_buf(),
            detail,
        };
        if !root.is_absolute() {
            return Err(refuse("is not an absolute path"));
        }
        if root.to_str().is_none() {
            return Err(refuse("is not valid UTF-8"));
        }
        let store = resolved(store_root)?;
        let real = resolved(root)?;
        if real.starts_with(&store) {
            return Err(refuse("lies inside the store"));
        }
        if store.starts_with(&real) {
            return Err(refuse("contains the store"));
        }
        fs::create_dir_all(root).map_err(io_error("create the workspace", root))?;
        let workspace = Self {
            root: root.to_path_buf(),
        };
        let outputs = workspace.outputs_dir();
        fs::create_dir(&outputs).map_err(io_error("create the workspace outputs", &outputs))?;
        Ok(workspace)
    }

    /// The workspace directory.
    #[must_use]
    pub(crate) fn root<'a>(&'a self) -> &'a Path {
        self.root.as_path()
    }

    /// The directory the artifacts are copied under.
    #[must_use]
    pub(crate) fn outputs_dir(&self) -> PathBuf {
        self.root.join("outputs")
    }
}

/// Copies the stored file of `file` to its path below `root` as a new file, makes it read-only
/// and returns the path of the copy and the digest it was checked to have.
///
/// This is the only routine that copies a stored file to a workspace.
fn copy_stored(root: &Path, file: &AssembledFile) -> Result<(PathBuf, Digest), ContextError> {
    let target = root.join(file.workspace.as_str()); // BORROW: explicit .as_str()
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(io_error("create a served directory", parent))?;
    }
    let mut source =
        fs::File::open(&file.source).map_err(io_error("open a stored file", &file.source))?;
    // `create_new` refuses an existing name, a dangling link included, so the copy is a new inode.
    let mut copy = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(WRITING)
        .open(&target)
        .map_err(io_error("create a served copy", &target))?;
    io::copy(&mut source, &mut copy).map_err(io_error("copy a stored file", &target))?;
    let mode = if file.executable {
        READ_ONLY_EXEC
    } else {
        READ_ONLY
    };
    // The mode is set on the open handle, so no name that was swapped in meanwhile is changed.
    copy.set_permissions(Permissions::from_mode(mode))
        .map_err(io_error("make a served copy read-only", &target))?;
    // The copy is scratch for one request and is removed after it, so it is never synced.
    drop(copy);
    let written = digest_of_file(&target)?;
    if written != file.sha256 {
        return Err(ContextError::CorruptBlob {
            stored: file.source.clone(), // BORROW: the error owns the path
            expected: file.sha256.to_string(),
            actual: written.to_string(),
        });
    }
    Ok((target, written))
}

/// The context's entry for the copy at `copy`, named `path` and holding `digest`.
fn artifact_of(
    path: &RelPath,
    copy: &Path,
    digest: Digest,
) -> Result<ContextArtifact, ContextError> {
    Ok(ContextArtifact::new(
        path.clone(), // BORROW: the context owns its paths
        text_of(copy)?,
        digest,
    ))
}

/// `path` as the text the context carries.
fn text_of(path: &Path) -> Result<String, ContextError> {
    path.to_str()
        .map(str::to_owned) // BORROW: the context owns its path text
        .ok_or_else(|| ContextError::Workspace {
            path: path.to_path_buf(),
            detail: "is not valid UTF-8",
        })
}

/// Copies every assembled file into the workspace and builds the run's context from the files as
/// written: the artifacts below `<workspace>/outputs/`, the files of each input below
/// `<workspace>/inputs/<kind>/`, the trace as `<workspace>/trace.jsonl`, each raw stream as
/// `<workspace>/raw/<stream>.jsonl.gz` and the manifest as `<workspace>/manifest.json`. An
/// input's entry in the context holds the directory of its tree and the digest of its list; every
/// file is checked against the digest recorded when it was assembled: the store's record for a
/// blob, the hash taken at assembly for the trace, a raw stream or the manifest.
///
/// Each file is a fresh copy, never a hard link or a symbolic link to a stored file, and is made
/// read-only once written. The digest of the context is computed from the hash of each written
/// file, and a file whose hash differs from the record is an error. `workspace` must be an
/// absolute directory outside the store whose `outputs/` does not exist; its removal is the
/// engine's job.
///
/// # Errors
/// Returns [`ContextError::Workspace`] when `workspace` is unfit, [`ContextError::Io`] when a copy
/// fails, [`ContextError::CorruptBlob`] when a copy does not have the recorded digest, and
/// [`ContextError::Build`] when the context cannot be built.
pub(crate) fn materialise(
    assembled: &Assembled,
    workspace: &Path,
) -> Result<RunContext, ContextError> {
    let space = Workspace::prepare(workspace, assembled.store_root())?;
    let root = text_of(space.root())?;
    let mut builder = RunContext::builder()
        .run(assembled.run().clone()) // BORROW: the context owns the key
        .root(root);
    for file in assembled.files() {
        let (copy, digest) = copy_stored(space.root(), file)?;
        builder = match &file.served {
            // An input's files were copied and checked against the digest of their blob above;
            // the context carries the directory of the input's tree and the digest of its list
            // (below), and no digest per file.
            Served::Input => builder,
            Served::Artifact(path) => builder.artifact(artifact_of(path, &copy, digest)?),
            Served::Trace => builder.trace(artifact_of(&file.workspace, &copy, digest)?),
            Served::Raw(stream) => builder.raw(ContextRaw::new(
                stream.clone(), // BORROW: the context owns its streams
                text_of(&copy)?,
                digest,
            )),
            Served::Manifest => builder.manifest(artifact_of(&file.workspace, &copy, digest)?),
        };
    }
    let inputs = space.root().join("inputs");
    for input in assembled.inputs() {
        let tree = inputs.join(input.kind.as_str()); // BORROW: explicit .as_str()
        builder = builder.input(ContextRef::new(
            input.kind.clone(), // BORROW: the context owns its kinds
            text_of(&tree)?,
            input.digest.clone(), // BORROW: the context owns its digests
        ));
    }
    for (path, value) in assembled.metadata() {
        builder = builder.metadata(path.clone(), value.clone()); // BORROW: the context owns its entries
    }
    Ok(builder.build()?)
}
