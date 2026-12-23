# Docker contexts in the core: leaf report

## Seen red, then green
| Guard | Red under | Message |
|:--|:--|:--|
| `guard_build_contexts_hands_out_the_crate_files` | the base | `error[E0432]: unresolved import candler_core::isolation::assets` |
| same | `gateway/gw.js` dropped from the embedded table | `assertion left == right failed: the gateway context` |
| `guard_build_contexts_refuses_an_unknown_base_context` | the name joined unchecked | `no-such: BuildContexts { images: ImageAssets { base_context: ".../docker/no-such", ...` |
| `git_checkout_dirty_records_dirty`, the Docker file case | the base's watch list | `crates/candler-core/assets/docker/env/Dockerfile`, `left: Some(false)`, `right: Some(true)` |
| `every_linked_workspace_crate_is_watched` | the list without the OpenCode driver | `linked but not watched: ["../candler-harness-opencode/src", "../candler-harness-opencode/Cargo.toml"]` |

## Measured
- `-p candler-core -p candler`: 594 passed, 31 skipped (ignored). Clippy (workspace, all targets) and `fmt --check` clean.
- `cargo package --list -p candler-core` holds the 14 files under `assets/docker`.
- The 16 files are pure renames: 14 to `crates/candler-core/assets/docker`, and the test agent, which only tests read, to `crates/candler-core/tests/assets/testagent`. No file of a context changed, so no image tag moves. The `assets/<digest>/` directory name does change once, because the embedded table is shorter: a store written before gets one new directory.

## Surprises
- A context file's comment is part of its bytes: editing the build path in it moves the image tag and the asset digest. The comments stay as they are and read from the crate's directory.
- A base context name was joined to the written tree unchecked, so an unknown name, an empty one or `..` returned paths that only failed at image build. It is now refused (`AssetsError::UnknownContext`) before anything is written. It is a variant of its own, since the write failure's "cannot write" would be false for it.
- `r1_every_error_enum_is_coded_or_internal` also covers error types with no code: `AssetsError` has an `[internal]` row.
- The ignored tests are compiled but not run, so a path they read can be wrong while every gate is green: `test_image.rs` is also built into `candler`'s `it` binary by `#[path]`, where a `CARGO_MANIFEST_DIR` path pointed into `crates/candler` and `b40_kill_all_destroys_lost_jobs_containers` failed on NotFound before reaching Docker. It now fails on the absent daemon. The other moved paths were checked to exist.
- `AssetsError::Unwritten` holds the `io::Error` in `error`, not `source`: the CLI records the causes of a failure by walking `source()`, so the text would be recorded as a second cause.
- The test agent's Dockerfile comment still names `assets/docker/testagent`; editing it would move the test image's tag.

## Not run
The `#[ignore]` real-Docker tests (Docker is not running here). They compile. Among them, those that read the moved files: the `isolation::{container,image,gateway}::tests::e2e` modules, both `jobs::orchestrate` controls e2e modules, and `guard_cli_e2e`.
