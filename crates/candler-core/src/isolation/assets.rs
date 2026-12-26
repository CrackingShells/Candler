//! The Docker build contexts of the base, env, fake-model and gateway images,
//! embedded at compile time and written once, under a directory named by their digest, below a
//! store root. No repository is needed to obtain them, and the image tags, which follow the
//! content of a context, do not move with the path it is written to.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use candler_schemas::primitives::Digest;

use super::image::ImageAssets;

/// Every file of the crate's `assets/docker`, by its path below that directory, in path order.
const ASSETS: [(&str, &[u8]); 14] = [
    (
        "base-opencode/Dockerfile",
        include_bytes!("../../assets/docker/base-opencode/Dockerfile"),
    ),
    (
        "base/.dockerignore",
        include_bytes!("../../assets/docker/base/.dockerignore"),
    ),
    (
        "base/Dockerfile",
        include_bytes!("../../assets/docker/base/Dockerfile"),
    ),
    (
        "env/.dockerignore",
        include_bytes!("../../assets/docker/env/.dockerignore"),
    ),
    (
        "env/Dockerfile",
        include_bytes!("../../assets/docker/env/Dockerfile"),
    ),
    (
        "fakemodel/Dockerfile",
        include_bytes!("../../assets/docker/fakemodel/Dockerfile"),
    ),
    (
        "fakemodel/fakemodel.py",
        include_bytes!("../../assets/docker/fakemodel/fakemodel.py"),
    ),
    (
        "gateway/.dockerignore",
        include_bytes!("../../assets/docker/gateway/.dockerignore"),
    ),
    (
        "gateway/Dockerfile",
        include_bytes!("../../assets/docker/gateway/Dockerfile"),
    ),
    (
        "gateway/egress.conf.template",
        include_bytes!("../../assets/docker/gateway/egress.conf.template"),
    ),
    (
        "gateway/egress.js",
        include_bytes!("../../assets/docker/gateway/egress.js"),
    ),
    (
        "gateway/entrypoint.sh",
        include_bytes!("../../assets/docker/gateway/entrypoint.sh"),
    ),
    (
        "gateway/gw.js",
        include_bytes!("../../assets/docker/gateway/gw.js"),
    ),
    (
        "gateway/nginx.conf.template",
        include_bytes!("../../assets/docker/gateway/nginx.conf.template"),
    ),
];

/// The directory below a store root that holds the written assets.
const CACHE_DIR: &str = "assets";

/// The directory the assets are written to inside a cache entry.
const DOCKER_DIR: &str = "docker";

/// Numbers the staging directories of one process.
static STAGINGS: AtomicU64 = AtomicU64::new(0);

/// The build contexts written below a store root.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BuildContexts {
    /// The base and env build contexts and the store root, as the image service takes them.
    pub images: ImageAssets,
    /// The build context of the gateway's sidecar image.
    pub gateway: PathBuf,
    /// The build context of the fake model's image, which the session controls run against.
    pub fakemodel: PathBuf,
}

/// Why there are no build contexts to hand out.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetsError {
    /// The name asked for is not the directory of an embedded context.
    #[error("no build context is named `{name}`")]
    UnknownContext {
        /// The name asked for.
        name: String,
    },
    /// The contexts could not be written.
    #[error("cannot write the image assets to {}: {error}", path.display())]
    Unwritten {
        /// The directory or file that could not be written.
        path: PathBuf,
        /// What the system reported. The message holds it, so it is not also a cause.
        error: std::io::Error,
    },
}

/// The build contexts below `store_root`, written when they are not there yet, in
/// `<store root>/assets/<digest>/docker/`. `base_context` is the context name of a harness's base
/// image, as its driver's `base_image` gives it. Contexts that are there are left as they are, so
/// a second call writes nothing.
///
/// # Errors
/// [`AssetsError::UnknownContext`] when `base_context` is not the directory of an embedded
/// context, before anything is written, and [`AssetsError::Unwritten`] when a directory or a file
/// cannot be written.
pub fn build_contexts(store_root: &Path, base_context: &str) -> Result<BuildContexts, AssetsError> {
    let embedded = ASSETS.iter().any(|(path, _)| {
        path.split_once('/')
            .is_some_and(|(context, _)| context == base_context)
    });
    if !embedded {
        return Err(AssetsError::UnknownContext {
            name: base_context.to_owned(), // BORROW: the error owns the name
        });
    }
    let docker = materialise(store_root)?.join(DOCKER_DIR);
    Ok(BuildContexts {
        images: ImageAssets {
            base_context: docker.join(base_context),
            env_context: docker.join("env"),
            store_root: store_root.to_path_buf(), // BORROW: the assets own their store root
        },
        gateway: docker.join("gateway"),
        fakemodel: docker.join("fakemodel"),
    })
}

/// The digest of the embedded assets: the digest of the lines `<path>\0<digest of the bytes>\n`
/// in path order.
fn digest() -> Digest {
    let mut lines: Vec<u8> = Vec::new();
    for (path, bytes) in ASSETS {
        let each = Digest::of_bytes(bytes);
        lines.extend_from_slice(path.as_bytes()); // BORROW: explicit .as_bytes()
        lines.push(0);
        lines.extend_from_slice(each.hex().as_bytes()); // BORROW: explicit .as_bytes()
        lines.push(b'\n');
    }
    Digest::of_bytes(lines.as_slice()) // BORROW: explicit .as_slice()
}

/// The failure of writing the assets at `at`.
fn unwritten(at: &Path, error: std::io::Error) -> AssetsError {
    AssetsError::Unwritten {
        path: at.to_path_buf(), // BORROW: the error owns its path
        error,
    }
}

/// Writes every asset below `dir/docker`.
fn write_all(dir: &Path) -> Result<(), AssetsError> {
    for (path, bytes) in ASSETS {
        let target = dir.join(DOCKER_DIR).join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| unwritten(parent, e))?;
        }
        std::fs::write(&target, bytes).map_err(|e| unwritten(&target, e))?;
    }
    Ok(())
}

/// The directory that holds the assets for `store_root`, written when it is not there yet:
/// `<store root>/assets/<digest>`, with the contexts below its `docker` directory. A directory
/// that is there is left as it is, so a second call writes nothing. The files are written into a
/// hidden temporary directory that is renamed onto the final one, so a half-written directory is
/// never the answer; a rename that finds the directory present lost a race and is not an error.
///
/// # Errors
/// [`AssetsError::Unwritten`] when a directory or a file cannot be written.
fn materialise(store_root: &Path) -> Result<PathBuf, AssetsError> {
    let cache = store_root.join(CACHE_DIR);
    let dir = cache.join(digest().hex());
    if dir.join(DOCKER_DIR).is_dir() {
        return Ok(dir);
    }
    std::fs::create_dir_all(&cache).map_err(|e| unwritten(&cache, e))?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let number = STAGINGS.fetch_add(1, Ordering::Relaxed);
    let staging = cache.join(format!(".staging-{}-{nanos}-{number}", std::process::id()));
    let written = write_all(&staging);
    let renamed = written.and_then(|()| {
        std::fs::rename(&staging, &dir).or_else(|error| {
            if dir.join(DOCKER_DIR).is_dir() {
                Ok(())
            } else {
                Err(unwritten(&dir, error))
            }
        })
    });
    if staging.exists() {
        // A leftover staging directory is ours alone: it is named by this process and this call.
        drop(std::fs::remove_dir_all(&staging));
    }
    renamed?;
    Ok(dir)
}

#[cfg(test)]
mod guard_build_contexts;
