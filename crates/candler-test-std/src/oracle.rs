//! The expectations a guard compares against: the tree walks and the leak scan, written in
//! `std` alone so that none of them comes from the code a guard checks.
//!
//! Every walk is recursive and iterative, lists regular files only, and does not follow or list
//! symbolic links (a link is skipped, so a test that plants one sees it left out). Relative
//! paths are written with `/`. All helpers panic with the path on an I/O error, which in a test
//! is a failure.

#![allow(clippy::panic, reason = "a failed test helper panics")]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Calls `visit(absolute, relative)` for every regular file under `root`, in no fixed order.
fn each_file(root: &Path, mut visit: impl FnMut(&Path, String)) {
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("list {}: {e}", dir.display())) {
            let entry = entry.unwrap_or_else(|e| panic!("entry of {}: {e}", dir.display()));
            let kind = entry
                .file_type()
                .unwrap_or_else(|e| panic!("type of {}: {e}", entry.path().display()));
            let path = entry.path();
            if kind.is_dir() {
                pending.push(path);
            } else if kind.is_file() {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or_else(|e| panic!("{} is under the root: {e}", path.display()))
                    .components()
                    .map(|part| part.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                visit(&path, rel);
            }
        }
    }
}

/// Copies the tree at `from` to `to`: directories are created, every other entry is copied with
/// `fs::copy` (so a file keeps its mode and a link is read through).
///
/// # Panics
///
/// Panics when a directory cannot be listed or created, or a file copied.
pub fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap_or_else(|e| panic!("create {}: {e}", to.display()));
    for entry in fs::read_dir(from).unwrap_or_else(|e| panic!("list {}: {e}", from.display())) {
        let entry = entry.unwrap_or_else(|e| panic!("entry of {}: {e}", from.display()));
        let target = to.join(entry.file_name());
        let source = entry.path();
        let kind = entry
            .file_type()
            .unwrap_or_else(|e| panic!("type of {}: {e}", source.display()));
        if kind.is_dir() {
            copy_tree(&source, &target);
        } else {
            fs::copy(&source, &target).unwrap_or_else(|e| panic!("copy {}: {e}", source.display()));
        }
    }
}

/// Every regular file under `root` as `/`-separated relative path to its bytes.
///
/// # Panics
///
/// Panics when a directory cannot be listed or a file read.
#[must_use]
pub fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    each_file(root, |path, rel| {
        let bytes = fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        found.insert(rel, bytes);
    });
    found
}

/// Every regular file under `root` as a `/`-separated relative path, sorted.
///
/// # Panics
///
/// Panics when a directory cannot be listed.
#[must_use]
pub fn file_list(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    each_file(root, |_, rel| found.push(rel));
    found.sort();
    found
}

/// The relative paths of [`file_list`], as a set.
///
/// # Panics
///
/// Panics when a directory cannot be listed.
#[must_use]
pub fn file_set(root: &Path) -> BTreeSet<String> {
    file_list(root).into_iter().collect()
}

/// Every regular file under `root` as a path that starts with `root`, sorted.
///
/// # Panics
///
/// Panics when a directory cannot be listed.
#[must_use]
pub fn file_paths(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    each_file(root, |path, _| found.push(path.to_path_buf()));
    found.sort();
    found
}

/// A source of a secret found by a scan: which named source held which form of the canary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leak {
    /// The name of the source that held it.
    pub source: String,
    /// Which form was found.
    pub kind: LeakKind,
}

/// Which form of the canary a scan found, or that it scanned nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum LeakKind {
    /// The canary itself.
    Canary,
    /// The canary in base64.
    Base64,
    /// Its first 16 characters.
    Prefix,
    /// The source held no bytes at all, so the scan proves nothing.
    Empty,
}

/// Scans every named source for the canary, its base64 and its first 16 characters.
///
/// # Errors
/// A [`Leak`] naming the first source that holds one of them, or that is empty.
pub fn assert_clean(canary: &str, haystacks: &[(&str, &[u8])]) -> Result<(), Leak> {
    let encoded = base64(canary.as_bytes());
    let prefix: String = canary.chars().take(16).collect();
    for (source, bytes) in haystacks {
        let leak = |kind| Leak {
            // BORROW: .to_owned() names the source in the leak
            source: (*source).to_owned(),
            kind,
        };
        if bytes.is_empty() {
            return Err(leak(LeakKind::Empty));
        }
        let holds = |needle: &str| {
            let needle = needle.as_bytes();
            !needle.is_empty() && bytes.windows(needle.len()).any(|window| window == needle)
        };
        if holds(canary) {
            return Err(leak(LeakKind::Canary));
        }
        // BORROW: explicit .as_str() instead of Deref coercion
        if holds(encoded.as_str()) {
            return Err(leak(LeakKind::Base64));
        }
        // BORROW: explicit .as_str() instead of Deref coercion
        if holds(prefix.as_str()) {
            return Err(leak(LeakKind::Prefix));
        }
    }
    Ok(())
}

/// The oracle's own standard-alphabet base64 encoder with padding, independent of the product's:
/// a leak scan that encoded the secret with the code it checks would agree with it by
/// construction.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let mut group = [0_u8; 3];
        for (slot, byte) in group.iter_mut().zip(chunk) {
            *slot = *byte;
        }
        let [first, second, third] = group;
        let word = (u32::from(first) << 16) | (u32::from(second) << 8) | u32::from(third);
        for position in 0..4_usize {
            if position > chunk.len() {
                text.push('=');
            } else {
                let shift = 18_u32.saturating_sub(6 * u32::try_from(position).unwrap_or(0));
                let index = usize::try_from((word >> shift) & 0x3f).unwrap_or(0);
                text.push(char::from(ALPHABET.get(index).copied().unwrap_or(b'A')));
            }
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::base64;

    /// Guards: the oracle's encoder against the RFC 4648 section 10 vectors, a whole group, and
    /// each padded tail.
    /// Oracle: the RFC 4648 test vectors, written out by hand.
    /// Bite: an alphabet or padding fault changes one of the encoded strings.
    #[test]
    fn guard_base64_rfc4648_vectors() {
        for (plain, encoded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), encoded, "encoding {plain:?}");
        }
    }
}
