#![cfg(test)]
//! Guards for the Docker build contexts the core hands out: a consumer that holds only a store
//! root gets the directories the images are built from.

use std::path::Path;

use candler_core::isolation::assets::build_contexts;
use candler_harness::driver::HarnessDriver;
use candler_harness_claude_code::driver::ClaudeCodeDriver;
use candler_harness_opencode::driver::OpenCodeDriver;
use candler_test_std::oracle::snapshot;
use tempfile::TempDir;

/// Guards: R01 §What a crate exposes, C2 — a library user with an empty store root gets, from one
/// call, the base context of each shipped harness, the env, gateway and fake model contexts, all
/// below the store root, and every file the crate holds under `assets/docker` is written there.
/// Oracle: the files of the crate's `assets/docker` directory, read from the source tree.
/// Bite: a file left out of the embedded table, such as `gateway/gw.js`.
#[test]
fn guard_build_contexts_hands_out_the_crate_files() {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/docker");
    let drivers: [&dyn HarnessDriver; 2] = [&ClaudeCodeDriver::new(), &OpenCodeDriver::new()];
    for driver in drivers {
        let store = TempDir::new().expect("an empty store root");
        let base = driver.base_image().context;
        let got = build_contexts(store.path(), base).expect("the contexts");
        assert_eq!(got.images.store_root, store.path(), "{base}");
        for (context, name) in [
            (&got.images.base_context, base),
            (&got.images.env_context, "env"),
            (&got.gateway, "gateway"),
            (&got.fakemodel, "fakemodel"),
        ] {
            assert!(
                context.starts_with(store.path()),
                "{} is not below the store root",
                context.display()
            );
            assert_eq!(
                snapshot(context),
                snapshot(&tree.join(name)),
                "the {name} context"
            );
        }
        let written = got.images.env_context.parent().expect("the written tree");
        assert_eq!(snapshot(written), snapshot(&tree), "every file is written");
    }
}

/// Guards: R01 §What a crate exposes, C2 — a name that is not the directory of an embedded
/// context is refused by name, and nothing is written below the store root.
/// Oracle: the names are written by hand.
/// Bite: the name joined to the written tree unchecked, which answers with a path that holds no
/// context, or one outside the tree.
#[test]
fn guard_build_contexts_refuses_an_unknown_base_context() {
    for name in ["no-such", "", "..", "base/..", "gateway/gw.js", "testagent"] {
        let store = TempDir::new().expect("an empty store root");
        let error = build_contexts(store.path(), name).expect_err(name);
        assert!(
            error.to_string().contains(&format!("`{name}`")),
            "{name:?}: {error}"
        );
        let written = std::fs::read_dir(store.path()).expect("the store root");
        assert_eq!(written.count(), 0, "{name:?} wrote below the store root");
    }
}
