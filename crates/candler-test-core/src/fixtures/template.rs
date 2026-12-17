//! A directory built once and then shared by every test process of one build.
//!
//! nextest runs each test in a process of its own, so a value kept in a `OnceLock` is rebuilt by
//! every test. A template lives on disk instead, under a name that holds the key of what built it,
//! and a test that finds it copies or uses it.

use std::fs::{self, File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

use rustix::io::Errno;
use rustix::process::{Pid, test_kill_process};
use sha2::{Digest as _, Sha256};

/// How long a test waits for the lock of a template another process is building, before it builds
/// its own copy. It fires only when a build hangs.
const LOCK_LIMIT: Duration = Duration::from_secs(180);

/// The key of the running test binary: its size and its modification time. A build that changes
/// any code the binary links changes the file, so a template keyed by it never outlives the code
/// that built it.
///
/// # Panics
///
/// Panics when the binary's metadata cannot be read.
#[must_use]
pub fn binary_key() -> String {
    let exe = std::env::current_exe().expect("the test binary's path");
    let meta = fs::metadata(&exe).unwrap_or_else(|e| panic!("stat {}: {e}", exe.display()));
    let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    let mut hasher = Sha256::new();
    hasher.update(meta.len().to_le_bytes());
    hasher.update(modified.to_le_bytes());
    hasher.update(exe.as_os_str().as_encoded_bytes());
    hex(&hasher.finalize())
}

/// The key of the files under `root`: a hash of every file's relative path and bytes, in path
/// order, so a template built from them is rebuilt when one of them changes.
///
/// # Panics
///
/// Panics when a directory cannot be listed or a file read.
#[must_use]
pub fn tree_key(root: &Path) -> String {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("list {}: {e}", dir.display())) {
            let path = entry
                .unwrap_or_else(|e| panic!("entry of {}: {e}", dir.display()))
                .path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut hasher = Sha256::new();
    for file in files {
        let relative = file.strip_prefix(root).unwrap_or(&file);
        hasher.update(relative.as_os_str().as_encoded_bytes());
        hasher.update([0]);
        hasher.update(fs::read(&file).unwrap_or_else(|e| panic!("read {}: {e}", file.display())));
        hasher.update([0]);
    }
    hex(&hasher.finalize())
}

/// The lowercase hex of `bytes`.
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(text, "{byte:02x}").expect("write to a string");
    }
    text
}

/// The directory `build` makes for `name` under `key` below `scratch`, built at most once for as
/// long as `key` holds.
///
/// `build` receives an empty directory and fills it; the directory appears under its final name
/// whole or not at all. A process that finds the directory returns it. One that does not takes a
/// file lock, builds, and renames; the others wait for the lock. A directory of an earlier key of
/// the same `name` is removed when a new key builds. When the lock cannot be taken within the hang
/// limit, `build` runs in a directory of its own that nobody else uses.
///
/// # Panics
///
/// Panics when the scratch area cannot be written.
pub fn keyed_dir(scratch: &Path, name: &str, key: &str, build: impl FnOnce(&Path)) -> PathBuf {
    let root = templates(scratch);
    let held = format!("{name}-{key}");
    let dir = root.join(&held);
    if dir.is_dir() {
        return dir;
    }
    let pending = root.join(format!("{held}.partial-{}", std::process::id()));
    let Some(_lock) = take_lock(&root, &held) else {
        // The lock is not freed in time: build apart, and leave the shared name alone.
        remake(&pending);
        build(&pending);
        return pending;
    };
    if !dir.is_dir() {
        remake(&pending);
        build(&pending);
        fs::rename(&pending, &dir).unwrap_or_else(|e| panic!("publish {held}: {e}"));
        prune(&root, name, &held);
    }
    dir
}

/// Like [`keyed_dir`], for a directory too big or too tied to its own path to be renamed (a
/// virtual environment): `build` fills the final directory itself, under the lock, and `done`
/// says whether the directory holds a finished build. A directory `done` refuses (a build that was
/// killed, or one a build cache emptied of its files) is removed, and the next caller builds into
/// an empty directory at the same path, so nothing the earlier build left can steer the new one.
///
/// # Panics
///
/// Panics when the scratch area cannot be written, or when the lock is not freed within the hang
/// limit.
pub fn built_in_place(
    scratch: &Path,
    name: &str,
    key: &str,
    done: impl Fn(&Path) -> bool,
    build: impl FnOnce(&Path),
) -> PathBuf {
    let root = templates(scratch);
    let held = format!("{name}-{key}");
    let dir = root.join(&held);
    if done(&dir) {
        return dir;
    }
    let _lock = take_lock(&root, &held)
        .unwrap_or_else(|| panic!("the lock of {held} was not freed in {LOCK_LIMIT:?}"));
    if !done(&dir) {
        remake(&dir);
        build(&dir);
        prune(&root, name, &held);
    }
    dir
}

/// The directory the templates live in, made.
fn templates(scratch: &Path) -> PathBuf {
    let root = scratch.join("templates");
    fs::create_dir_all(&root).unwrap_or_else(|e| panic!("create {}: {e}", root.display()));
    root
}

/// The lock of `held`, held until the returned file drops; `None` when it is not freed within the
/// hang limit.
fn take_lock(root: &Path, held: &str) -> Option<File> {
    let lock = File::create(root.join(format!("{held}.lock")))
        .unwrap_or_else(|e| panic!("create the lock of {held}: {e}"));
    let until = Instant::now() + LOCK_LIMIT;
    loop {
        match lock.try_lock() {
            Ok(()) => return Some(lock),
            Err(TryLockError::WouldBlock) if Instant::now() < until => {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(TryLockError::WouldBlock) => return None,
            Err(TryLockError::Error(e)) => panic!("lock {held}: {e}"),
        }
    }
}

/// An empty directory at `path`.
fn remake(path: &Path) {
    drop(fs::remove_dir_all(path));
    fs::create_dir_all(path).unwrap_or_else(|e| panic!("create {}: {e}", path.display()));
}

/// Whether the process `pid` still runs.
fn alive(pid: i32) -> bool {
    Pid::from_raw(pid).is_none_or(|pid| match test_kill_process(pid) {
        Ok(()) => true,
        Err(error) => error != Errno::SRCH,
    })
}

/// Whether `file` is a directory a process that is gone left behind: `<x>.partial-<pid>` or
/// `<x>.stub-<pid>`.
fn left_behind(file: &str) -> bool {
    let Some((_, tail)) = file
        .rsplit_once(".partial-")
        .or_else(|| file.rsplit_once(".stub-"))
    else {
        return false;
    };
    tail.parse::<i32>().is_ok_and(|pid| !alive(pid))
}

/// Removes the directories and lock files of `name` that an earlier key built, and every
/// directory a dead process left half built.
fn prune(root: &Path, name: &str, keep: &str) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        if left_behind(&file) {
            drop(fs::remove_dir_all(entry.path()));
        } else if file != keep && file.starts_with(&format!("{name}-")) {
            if entry.path().extension().is_some_and(|ext| ext == "lock") {
                drop(fs::remove_file(entry.path()));
            } else if !file.contains('.') {
                drop(fs::remove_dir_all(entry.path()));
            }
        }
    }
}
