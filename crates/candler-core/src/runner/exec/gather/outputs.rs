//! Guards for what a run collects from its workspace.

use std::fs;

use super::collect_outputs;
use crate::runner::evidence::{InputDigest, Inputs};
use crate::test_support::digest::digest_text;
use candler_harness::spec::CollectSpec;

/// Guards: I10 — the mount point of an input file, an empty file in the workspace, is not an
/// output of the run: collection leaves out every path an input is mounted at and keeps the rest.
/// Oracle: a hand-built workspace listing; the expected outputs are written out.
/// Bite: the mount points collected again.
#[test]
fn declared_input_mount_points_are_not_outputs() {
    let dir = tempfile::tempdir().expect("a directory");
    let ws = dir.path();
    fs::create_dir_all(ws.join("srv/sub")).expect("directories");
    fs::write(ws.join("a.txt"), "").expect("a mount point");
    fs::write(ws.join("srv/sub/two.txt"), "").expect("a mount point");
    fs::write(ws.join("srv/made.txt"), "kept").expect("an output");
    fs::write(ws.join("empty_output.txt"), "").expect("an output");
    fs::write(ws.join("a.txt.bak"), "kept").expect("an output named like a mount point");
    fs::write(ws.join("srv/sub/two.txt2"), "kept").expect("an output named like a mount point");
    fs::create_dir_all(ws.join("srv/sub/two.txtd")).expect("a directory");
    fs::write(ws.join("srv/sub/two.txtd/f"), "kept")
        .expect("an output under a lookalike directory");
    let at = |path: &str| InputDigest {
        path: path.to_owned(),
        digest: digest_text('a').parse().expect("a digest"),
    };
    let inputs = Inputs {
        digests: vec![at("a.txt"), at("srv/sub/two.txt")],
    };
    let found =
        collect_outputs(ws, &[CollectSpec::file("**".to_owned())], &inputs).expect("a collection");
    let paths: Vec<&str> = found.iter().map(|out| out.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "a.txt.bak",
            "empty_output.txt",
            "srv/made.txt",
            "srv/sub/two.txt2",
            "srv/sub/two.txtd/f"
        ]
    );
}
