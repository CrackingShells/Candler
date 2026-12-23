//! Reference resolution: the one place a reference's `source` becomes bytes.
//!
//! `local_source` is the seam: it gives every reader the local directory of a reference's
//! source, and nothing else in the core reads a `source`. `PinStore::pin` takes a reference
//! through it, resolves its tag or commit, extracts its `path` at that commit and digests the
//! extraction. The pin and the extraction are shared by every cell, the image build and the
//! ground-truth refusal; none of them archives a tree again.
//!
//! The remote-source feature (`reports/remote-reference-sources`) extends `local_source` alone:
//! a URL becomes a fetch into a cache of the store, and the function returns that cache directory
//! as a git directory. It lifts the refusal `PinError::NotLocal` and changes no reader.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};

use candler_schemas::execution::paths::INSTRUCTIONS_GLOBAL;
use candler_schemas::execution::{GitCommit, Reference, ReferencePin, takes_reference};
use candler_schemas::primitives::{Digest, FieldPath};
use serde_json::Value;
use tokio::sync::OnceCell;

use crate::resolve::preflight::PreflightError;
use crate::supervise::Supervisor;
use crate::supervise::git::{
    GitError, READ_DEADLINE, RecordDir, archive_argv, mark_executable, run_git, tree_at_commit,
};
use crate::tree::{BuildContext, Screen, tree_digest};

/// The most bytes read from a short `git` answer.
const GIT_OUTPUT_LIMIT: usize = 4096;

/// The most bytes a file read from a commit may hold.
const SHOW_LIMIT: usize = 1024 * 1024;

/// What the git children of this module are for: the start of their markers.
const ROLE: &str = "reference-pin";

fn failed(detail: String) -> PreflightError {
    PreflightError::Failed { detail }
}

/// Why a reference cannot be pinned.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum PinError {
    /// The `source` is not a local directory: it has a URL scheme.
    NotLocal {
        /// The source as written.
        source: String,
    },
    /// Any other reason, written for the author of the experiment.
    Failed(PreflightError),
}

impl From<PreflightError> for PinError {
    fn from(error: PreflightError) -> Self {
        Self::Failed(error)
    }
}

impl From<PinError> for PreflightError {
    fn from(error: PinError) -> Self {
        match error {
            PinError::NotLocal { source } => failed(format!(
                "the source `{source}` is not a local directory: Candler fetches nothing; clone it, give its local directory as `source` and name a `commit` or a `tag`, so the record says which commit another clone must check out"
            )),
            PinError::Failed(inner) => inner,
        }
    }
}

/// Whether `text` starts with a URL scheme, by RFC 3986: a letter, then letters, digits, `+`, `-`
/// or `.`, then `://`. The scp-like `git@host:path` is no URL here.
#[must_use]
pub(crate) fn is_url(text: &str) -> bool {
    text.split_once("://").is_some_and(|(scheme, _)| {
        let mut chars = scheme.chars();
        chars
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    })
}

/// A reference's source as a directory on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LocalSource {
    /// The directory, absolute.
    pub(crate) dir: PathBuf,
    /// Whether it is the root of a git checkout, so a tag or a commit can be read in it.
    pub(crate) git: bool,
}

/// The local directory of the reference source `source` (absolute, as the location rule made
/// it), and whether it is a git checkout. This is the seam the remote-source feature extends.
///
/// # Errors
/// [`PinError::NotLocal`] for a URL, [`PinError::Failed`] when the directory does not exist or
/// `git` cannot be run.
pub(crate) async fn local_source(
    supervisor: &Supervisor,
    source: &str,
) -> Result<LocalSource, PinError> {
    if is_url(source) {
        return Err(PinError::NotLocal {
            source: source.to_owned(), // BORROW: the error owns the source
        });
    }
    let dir = PathBuf::from(source);
    if !tokio::fs::metadata(&dir)
        .await
        .is_ok_and(|found| found.is_dir())
    {
        return Err(failed(format!("the source {source} is not a directory")).into());
    }
    // `--show-prefix` is empty at the root of a checkout, names the way down below it, and fails
    // outside one.
    let out = run_git(
        supervisor,
        &dir,
        &["rev-parse", "--show-prefix"],
        ROLE,
        GIT_OUTPUT_LIMIT,
        READ_DEADLINE,
    )
    .await
    .map_err(|e| failed(e.to_string()))?; // BORROW: .to_string() gives owned text
    let git = out.code == 0 && String::from_utf8_lossy(&out.stdout).trim().is_empty();
    Ok(LocalSource { dir, git })
}

/// What a reference was pinned to: the pin a cell holds, and the extraction every reader reads.
#[derive(Debug)]
pub(crate) struct Pinned {
    pin: ReferencePin,
    extraction: Extracted,
}

impl Pinned {
    /// The pin the cell holds.
    #[must_use]
    pub(crate) const fn pin<'a>(&'a self) -> &'a ReferencePin {
        &self.pin
    }

    /// The extracted file or directory.
    #[must_use]
    pub(crate) fn root(&self) -> &Path {
        &self.extraction.root
    }

    /// `sub` inside the extraction, resolved: the extraction itself for `None`. A path into a
    /// single-file reference, or one that leaves the extraction, is refused.
    fn target(&self, sub: Option<&str>) -> Result<PathBuf, PreflightError> {
        let Some(sub) = sub else {
            return Ok(self.root().to_path_buf()); // BORROW: the caller owns the path
        };
        if !self.root().is_dir() {
            return Err(failed(format!(
                "`{sub}` is read inside the reference, which is a single file: name the reference alone"
            )));
        }
        let target = self.root().join(sub);
        let inside = std::fs::canonicalize(&target)
            .ok()
            .zip(std::fs::canonicalize(self.root()).ok())
            .is_some_and(|(real, root)| real.starts_with(root));
        if inside {
            Ok(target)
        } else {
            Err(failed(format!(
                "`{sub}` is not in the reference, or leaves it through a link"
            )))
        }
    }

    /// The directory `sub` of the extraction (the extraction for `None`), for a build context.
    ///
    /// # Errors
    /// [`PreflightError::Failed`] when `sub` is absent, a link, a file, or into a single file.
    pub(crate) fn dir_at(&self, sub: Option<&str>) -> Result<PathBuf, PreflightError> {
        let target = self.target(sub)?;
        match std::fs::symlink_metadata(&target) {
            Ok(found) if found.is_dir() => Ok(target),
            _ => Err(failed(format!("{} is not a directory", target.display()))),
        }
    }

    /// The bytes of the file `sub` of the extraction (the extraction for `None`), for a
    /// requirement source: at most [`SHOW_LIMIT`] bytes, as `show_file` reads a file of a commit,
    /// and never a link.
    ///
    /// # Errors
    /// [`PreflightError::Failed`] when `sub` is absent, a link, a directory, too large, or into a
    /// single file.
    pub(crate) async fn file_at(&self, sub: Option<&str>) -> Result<Vec<u8>, PreflightError> {
        let target = self.target(sub)?;
        let found = tokio::fs::symlink_metadata(&target)
            .await
            .map_err(|e| failed(format!("{} cannot be read: {e}", target.display())))?;
        if found.is_dir() {
            return Err(failed(format!(
                "{} is a directory, and a requirement source is a file",
                target.display()
            )));
        }
        if !found.is_file() {
            return Err(failed(format!(
                "{} is not a regular file",
                target.display()
            )));
        }
        if found.len() > u64::try_from(SHOW_LIMIT).unwrap_or(u64::MAX) {
            return Err(failed(format!(
                "{} is larger than {SHOW_LIMIT} bytes",
                target.display()
            )));
        }
        tokio::fs::read(&target)
            .await
            .map_err(|e| failed(format!("{} cannot be read: {e}", target.display())))
    }
}

/// An extraction: a directory or a file in a scratch directory, removed when it is dropped; or,
/// for a source read as it stands, the path in the source.
#[derive(Debug)]
struct Extracted {
    _dir: Option<RecordDir>,
    root: PathBuf,
}

/// The pins of one plan: each distinct reference is pinned and extracted once, and every cell
/// and reader shares the result.
///
/// The key is the reference as the cell holds it, after the location rule. Cells that hold an
/// equal reference wait on one pin; a tag is resolved once per plan. The extractions are removed
/// when the store is dropped. One store serves a plan: the resolver's steps, `resolve_each` (the planner's
/// resolution of each tuple) and the runner's staging all pin and read through it.
#[derive(Debug)]
pub struct PinStore {
    supervisor: Arc<Supervisor>,
    made: Mutex<HashMap<Reference, Arc<OnceCell<Arc<Pinned>>>>>,
    held: Mutex<HashMap<ReferencePin, Arc<Pinned>>>,
}

impl PinStore {
    /// An empty store whose git calls run in `supervisor`.
    #[must_use]
    pub fn new(supervisor: Arc<Supervisor>) -> Self {
        Self {
            supervisor,
            made: Mutex::new(HashMap::new()),
            held: Mutex::new(HashMap::new()),
        }
    }

    /// The pin and extraction of `reference`, made on the first call and shared after.
    ///
    /// # Errors
    /// [`PinError`] when the source is not local, a tag or commit names nothing, the path is not
    /// in the commit, or the tree cannot be read.
    pub(crate) async fn pin(&self, reference: &Reference) -> Result<Arc<Pinned>, PinError> {
        let cell = {
            let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
            // BORROW: `.clone()` gives the map its own key; `Arc::clone` shares the cell
            Arc::clone(made.entry(reference.clone()).or_default())
        };
        let pinned = cell
            .get_or_try_init(|| async { pin_new(&self.supervisor, reference).await.map(Arc::new) })
            .await?;
        // BORROW: `.clone()` gives the map its own key; `Arc::clone` shares the pin
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(pinned.pin.clone(), Arc::clone(pinned));
        Ok(Arc::clone(pinned))
    }

    /// The pin and extraction made for `pin`, when a reference of this store gave it. A reader
    /// finds the extraction of a pin it reads in a cell this way.
    #[must_use]
    pub(crate) fn held(&self, pin: &ReferencePin) -> Option<Arc<Pinned>> {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(pin)
            .map(Arc::clone) // BORROW: the reader shares the pin
    }
}

async fn pin_new(supervisor: &Supervisor, reference: &Reference) -> Result<Pinned, PinError> {
    let local = local_source(supervisor, &reference.source).await?;
    let path = reference.path.as_ref().map(ToString::to_string);
    let named = reference.tag.is_some() || reference.commit.is_some();
    if named && !local.git {
        return Err(failed(format!(
            "the reference names a tag or a commit, and {} is not the root of a git checkout",
            local.dir.display()
        ))
        .into());
    }
    let commit = if named {
        Some(commit_of(supervisor, &local.dir, reference).await?)
    } else {
        None
    };
    let extraction = match &commit {
        Some(commit) => extract(supervisor, &local.dir, commit, path.as_deref()).await?,
        None => as_it_stands(&local.dir, path.as_deref())?,
    };
    let digest = digest_of(&extraction.root).await?;
    let mut pin = ReferencePin::new(digest);
    // BORROW: `.clone()` gives the pin its own path and tag
    pin.path.clone_from(&reference.path);
    pin.commit = commit;
    pin.tag.clone_from(&reference.tag);
    Ok(Pinned { pin, extraction })
}

/// The commit the tag and the commit of `reference` name in `dir`; a tag and a commit that
/// disagree are refused.
async fn commit_of(
    supervisor: &Supervisor,
    dir: &Path,
    reference: &Reference,
) -> Result<GitCommit, PreflightError> {
    let revision = match (&reference.tag, &reference.commit) {
        (Some(tag), _) => format!("refs/tags/{tag}^{{commit}}"),
        (None, Some(commit)) => format!("{commit}^{{commit}}"),
        (None, None) => {
            return Err(failed(
                "the reference names no tag and no commit".to_owned(),
            ));
        } // BORROW: owned text
    };
    let found = resolve_commit(supervisor, dir, &revision).await?;
    if let Some(wanted) = &reference.commit
        && *wanted != found
    {
        return Err(failed(format!(
            "the reference asks for commit {wanted} but its tag is at {found}"
        )));
    }
    Ok(found)
}

/// The commit `revision` names in the repository at `source`, read by `git rev-parse`.
async fn resolve_commit(
    supervisor: &Supervisor,
    source: &Path,
    revision: &str,
) -> Result<GitCommit, PreflightError> {
    let args = ["rev-parse", "--verify", "--quiet", revision];
    let out = run_git(
        supervisor,
        source,
        &args,
        ROLE,
        GIT_OUTPUT_LIMIT,
        READ_DEADLINE,
    )
    .await
    .map_err(|e| failed(e.to_string()))?;
    let (code, stdout) = (out.code, out.stdout);
    if code != 0 {
        return Err(failed(format!(
            "`{revision}` does not name a commit in {} (git exited {code})",
            source.display()
        )));
    }
    let text = String::from_utf8_lossy(&stdout);
    GitCommit::from_str(text.trim()).map_err(|e| failed(format!("git printed no commit: {e}")))
}

/// Whether `path` is a file (`blob`) or a directory (`tree`) in `commit`, by `git cat-file -t`.
/// `show_file` and `tree_at` each fail on the kind they do not read, so neither can say.
async fn kind_at(
    supervisor: &Supervisor,
    source: &Path,
    commit: &GitCommit,
    path: &str,
) -> Result<String, PreflightError> {
    let object = format!("{commit}:./{path}");
    let out = run_git(
        supervisor,
        source,
        &["cat-file", "-t", &object],
        ROLE,
        GIT_OUTPUT_LIMIT,
        READ_DEADLINE,
    )
    .await
    .map_err(|e| failed(e.to_string()))?;
    if out.code != 0 {
        return Err(failed(format!(
            "`{path}` is not in commit {commit} of {} (git exited {})",
            source.display(),
            out.code
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned()) // BORROW: owned kind
}

/// `path` of `commit` extracted: a directory by `git archive`, a file by `git show`, the root of
/// the source when `path` is `None`.
async fn extract(
    supervisor: &Supervisor,
    source: &Path,
    commit: &GitCommit,
    path: Option<&str>,
) -> Result<Extracted, PreflightError> {
    let Some(inside) = path else {
        return tree_at(supervisor, source, commit, None).await;
    };
    if kind_at(supervisor, source, commit, inside).await? == "blob" {
        let bytes = show_file(supervisor, source, commit, inside).await?;
        let base = RecordDir::temp("reference-file")
            .map_err(|e| failed(format!("cannot make the file directory: {e}")))?;
        let name = Path::new(inside)
            .file_name()
            .ok_or_else(|| failed(format!("`{inside}` names no file")))?;
        let root = base.path().join(name);
        tokio::fs::write(&root, bytes)
            .await
            .map_err(|e| failed(format!("cannot write the file: {e}")))?;
        return Ok(Extracted {
            _dir: Some(base),
            root,
        });
    }
    tree_at(supervisor, source, commit, Some(inside)).await
}

/// `path` of the directory `source` as it stands, for a source with no commit to read.
fn as_it_stands(source: &Path, path: Option<&str>) -> Result<Extracted, PreflightError> {
    let root = path.map_or_else(|| source.to_path_buf(), |inside| source.join(inside));
    if !root.exists() {
        return Err(failed(format!("{} does not exist", root.display())));
    }
    Ok(Extracted { _dir: None, root })
}

/// The name rule of a source read as it stands: its `.git` directory is not content.
pub(crate) fn skip_git(name: &str) -> Screen {
    if name == ".git" {
        Screen::Skip
    } else {
        Screen::Keep
    }
}

/// The content digest of an extraction: the tree digest of a directory (a `.git` directory left
/// out, as the source read as it stands may hold one), the SHA-256 of the bytes of a file.
async fn digest_of(root: &Path) -> Result<Digest, PreflightError> {
    let root = root.to_path_buf(); // BORROW: the blocking read owns its path
    tokio::task::spawn_blocking(move || {
        if root.is_dir() {
            let walk = BuildContext::walk().screen(skip_git);
            let listing = walk.list(&root).map_err(std::io::Error::from)?;
            tree_digest(&listing)
        } else {
            Digest::of_reader(std::fs::File::open(&root)?)
        }
    })
    .await
    .map_err(|e| failed(format!("the extraction was not read: {e}")))?
    .map_err(|e| failed(format!("the extraction cannot be digested: {e}")))
}

/// The bytes of `path` as `commit` holds them, with `path` read relative to the directory `source`.
///
/// `commit` is a full hex id, so the revision argument cannot start with `-`; a path that is
/// absolute or climbs out of `source` is refused.
///
/// # Errors
/// [`PreflightError::Failed`] when the path is not below `source`, the file is not in the commit,
/// or it is larger than [`SHOW_LIMIT`] bytes.
async fn show_file(
    supervisor: &Supervisor,
    source: &Path,
    commit: &GitCommit,
    path: &str,
) -> Result<Vec<u8>, PreflightError> {
    let below = Path::new(path)
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    if path.is_empty() || !below {
        return Err(failed(format!(
            "`{path}` is not a path below the reference's source"
        )));
    }
    let object = format!("{commit}:./{path}");
    let out = run_git(
        supervisor,
        source,
        &["show", &object],
        ROLE,
        SHOW_LIMIT + 1,
        READ_DEADLINE,
    )
    .await
    .map_err(|e| failed(e.to_string()))?;
    let (code, stdout) = (out.code, out.stdout);
    if code != 0 {
        return Err(failed(format!(
            "`{path}` is not in commit {commit} of {} (git exited {code})",
            source.display()
        )));
    }
    if stdout.len() > SHOW_LIMIT {
        return Err(failed(format!(
            "`{path}` is larger than {SHOW_LIMIT} bytes"
        )));
    }
    Ok(stdout)
}

/// The directory `path` of the checkout `source`, as `commit` holds it (the whole checkout when
/// `path` is `None`), written to a scratch directory: the bytes of the commit, never those of the
/// working tree.
///
/// A link, a device or an entry that leaves `path` is refused, as is a tree of
/// [`ARCHIVE_LIMIT`](crate::supervise::git::ARCHIVE_LIMIT) bytes or more.
///
/// # Errors
/// [`PreflightError::Failed`] when `path` is not a path below `source`, names no directory with
/// files in the commit, or the archive cannot be read or written.
async fn tree_at(
    supervisor: &Supervisor,
    source: &Path,
    commit: &GitCommit,
    path: Option<&str>,
) -> Result<Extracted, PreflightError> {
    let trimmed = path.map(|text| text.trim_end_matches('/'));
    let shown = trimmed.unwrap_or(".");
    let below = Path::new(shown).components().all(|part| {
        matches!(
            part,
            std::path::Component::Normal(_) | std::path::Component::CurDir
        )
    });
    if shown.is_empty() || !below {
        return Err(failed(format!(
            "`{shown}` is not a path below the reference's source"
        )));
    }
    let revision = commit.to_string();
    let tar = tree_at_commit(
        supervisor,
        archive_argv(source, &revision, shown),
        ROLE,
        None,
    )
    .await
    .map_err(|e| match e {
        GitError::Failed(code) => failed(format!(
            "`{shown}` is not in commit {commit} of {} (git exited {code})",
            source.display()
        )),
        GitError::TooLarge(limit) => failed(format!("`{shown}` is larger than {limit} bytes")),
        other @ (GitError::Record(_)
        | GitError::Request(_)
        | GitError::Run(_)
        | GitError::Signal(_)
        | GitError::Deadline) => failed(other.to_string()),
    })?;
    let scope = trimmed.map_or_else(String::new, |text| format!("{text}/"));
    let files = super::archive::unpack(&tar, &scope).map_err(|e| {
        failed(format!(
            "`{shown}` cannot be read from commit {commit}: {e}"
        ))
    })?;
    if files.is_empty() {
        return Err(failed(format!(
            "`{shown}` is not a directory with files in commit {commit}"
        )));
    }
    let base = RecordDir::temp("reference-tree")
        .map_err(|e| failed(format!("cannot make the tree directory: {e}")))?;
    let root = trimmed.map_or_else(|| base.path().to_path_buf(), |text| base.path().join(text));
    for (inside, data, executable) in files {
        let plain = Path::new(&inside)
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)));
        if !plain {
            return Err(failed(format!("`{inside}` leaves `{shown}`")));
        }
        let target = root.join(&inside);
        let parent = target.parent().unwrap_or(&root);
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| failed(format!("cannot make the tree directory: {e}")))?;
        tokio::fs::write(&target, data)
            .await
            .map_err(|e| failed(format!("cannot write the tree: {e}")))?;
        if executable {
            mark_executable(&target).map_err(|e| failed(format!("cannot write the tree: {e}")))?;
        }
    }
    Ok(Extracted {
        _dir: Some(base),
        root,
    })
}

/// The references a cell value holds, each with the path it is at: the value itself at a path
/// that takes one, and each member of the table `instructions.global`, which a cell holds whole
/// and whose members are the references at `instructions.global.<harness>`. An inline text, at
/// a path that takes a reference or as a member, is no reference.
pub(crate) fn references_in(path: &FieldPath, value: &Value) -> Vec<(FieldPath, Value)> {
    if takes_reference(path) {
        if !value.is_object() {
            return Vec::new();
        }
        return vec![(path.clone(), value.clone())]; // BORROW: the caller owns the list
    }
    if path.as_str() != INSTRUCTIONS_GLOBAL {
        return Vec::new();
    }
    let Some(members) = value.as_object() else {
        return Vec::new();
    };
    members
        .iter()
        .filter_map(|(key, member)| {
            let at = FieldPath::from_str(&format!("{INSTRUCTIONS_GLOBAL}.{key}")).ok()?;
            (takes_reference(&at) && member.is_object()).then(|| (at, member.clone())) // BORROW: the caller owns the list
        })
        .collect()
}

/// `value` with each reference it holds (see [`references_in`]) replaced by what `swap` gives
/// for it; a reference `swap` gives nothing for stays as it is.
pub(crate) fn replace_in(
    path: &FieldPath,
    value: &Value,
    swap: &dyn Fn(&FieldPath, &Value) -> Option<Value>,
) -> Value {
    if takes_reference(path) && value.is_object() {
        return swap(path, value).unwrap_or_else(|| value.clone()); // BORROW: the caller owns the value
    }
    let (true, Some(members)) = (path.as_str() == INSTRUCTIONS_GLOBAL, value.as_object()) else {
        return value.clone(); // BORROW: the caller owns the value
    };
    Value::Object(
        members
            .iter()
            .map(|(key, member)| {
                let swapped = FieldPath::from_str(&format!("{INSTRUCTIONS_GLOBAL}.{key}"))
                    .ok()
                    .filter(|at| takes_reference(at) && member.is_object())
                    .and_then(|at| swap(&at, member));
                // BORROW: the new table owns its keys and members
                (key.clone(), swapped.unwrap_or_else(|| member.clone()))
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use candler_schemas::primitives::FieldPath;
    use serde_json::json;

    use super::{is_url, references_in};

    /// Guards: inline text is no reference, at a path that takes one or as a member of
    /// `instructions.global`, so a factor of inline texts is not resolved once per level.
    /// Oracle: the reference form is a table (design §1), written by hand.
    #[test]
    fn inline_text_is_no_reference() {
        let at = |text: &str| FieldPath::from_str(text).expect("a field path");
        let table = json!({"source": "."});
        let found = |path: &str, value: &serde_json::Value| {
            references_in(&at(path), value)
                .into_iter()
                .map(|(path, _)| path.as_str().to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            found("instructions.workspace", &json!("text")),
            Vec::<String>::new()
        );
        assert_eq!(
            found("instructions.workspace", &table),
            ["instructions.workspace"]
        );
        assert_eq!(
            found(
                "instructions.global",
                &json!({"claude-code": "text", "opencode": table})
            ),
            ["instructions.global.opencode"]
        );
    }

    /// Guards: the scheme rule of RFC 3986 — a letter, then letters, digits, `+`, `-` or `.`, then
    /// `://`; a path, a Windows drive and a name with a colon are no URL.
    /// Oracle: RFC 3986 section 3.1, each row written by hand.
    #[test]
    fn a_url_has_an_rfc_3986_scheme() {
        for (text, url) in [
            ("https://h/x", true),
            ("ssh://h/x", true),
            ("git+ssh://h/x", true),
            ("git+https://h/x", true),
            ("s3://b", true),
            ("https://", true),
            ("./a", false),
            ("../a", false),
            ("C:/x", false),
            ("/abs", false),
            ("dir/a:b", false),
            ("git@host:x", false),
            ("1http://h", false),
            ("a b://h", false),
        ] {
            assert_eq!(is_url(text), url, "{text}");
        }
    }
}
