//! Whether a supervisor holds the lock of a job, asked of the operating system without the code
//! under test: the job's `lock` file is locked with `flock`, which is how the kernel says that a
//! process holds it, and is released when the holder dies.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

/// The file of a job directory that a supervisor locks.
const LOCK_FILE: &str = "lock";

/// Whether some process holds the lock of the job whose directory is `job_dir`. The probe takes
/// the lock itself when nobody holds it and lets go at once, so it never outlasts the call. Like
/// the supervisor, it creates the file when the job has none yet.
///
/// # Panics
/// Panics when the file cannot be opened or the lock cannot be tried: an error is never "free".
#[must_use]
#[expect(
    clippy::panic,
    reason = "a test helper: a lock that cannot be read fails the test, it is never free"
)]
pub fn is_held(job_dir: &Path) -> bool {
    let path = job_dir.join(LOCK_FILE);
    let file: File = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .unwrap_or_else(|error| panic!("the lock file {} opens: {error}", path.display()));
    match file.try_lock() {
        Ok(()) => false,
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(error)) => {
            panic!("the lock {} is tried: {error}", path.display())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::is_held;

    /// Guards: the probe reads a lock that is held as held and one that is free, or released, as
    /// free, and does not keep the lock it takes to look.
    /// Oracle: a lock this test takes itself on the same file, with the std call.
    /// Bite: a probe that answers one way for every file fails one of the three asserts; one that
    /// keeps the lock fails the last.
    #[test]
    fn guard_lock_probe_reads_held_and_free() {
        let dir =
            std::env::temp_dir().join(format!("candler-test-std-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a directory");
        assert!(!is_held(&dir), "no one holds a new lock");
        let holder = std::fs::File::create(dir.join("lock")).expect("the lock file");
        holder.lock().expect("the lock");
        assert!(is_held(&dir), "the holder's lock reads as held");
        drop(holder);
        assert!(!is_held(&dir), "a released lock reads as free");
        assert!(!is_held(&dir), "the probe kept no lock");
        std::fs::remove_dir_all(&dir).expect("cleanup");
    }
}
