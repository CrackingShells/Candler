# Control key by executable

**Goal**: A session-control record is reused only by the build of Candler that wrote it (P1)
**Estimate**: sonnet, $4, cap $8. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the worktree's own `target/`; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor claude/version-rules-f69b28 HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` Two executables with different bytes give two control digests under one crate version, and the same executable gives the same one; on the base both give the same digest
- ⬜ `[static]` No session-control code or document names the crate version as part of the key
**References**: [R01](../../__design__/architecture.md) — the session-controls paragraph ("The record is keyed by …")

## Step 1: Key the record by the running executable
**Goal**: The key names the code that judges the controls.
**Implementation Logic**:
1. `control_digest` in `controls.rs` takes the digest of the executable beside `fake_files`, and its parameters hold it under `executable` in place of `candler_core`.
2. `DockerControlRunner::identify` reads the file at `std::env::current_exe()` without blocking the runtime and digests it with `digest_of`. A read failure is an error of `identify`, with the path, like its other failures.
3. The module's doc comment, the doc of `Identity::control_digest` and of `control_digest` say so. The cost is stated once: each new build runs the two controls once per base image.
4. A guard beside the reuse guard holds the first success gate at the narrowest seam that can fail: it goes red when the executable leaves the parameters. The reuse guard's own text stays true; change it only if it is not.
5. The architecture paragraph on session controls says what the key holds and that a rebuilt Candler re-runs the controls.
6. After the review: the parameters also hold the `commit` and `dirty` compiled into the running program, because on macOS a program replaced while it starts reads the new file's bytes. The guard calls the production `identify`.
**Deliverables**: `crates/candler-core/src/jobs/orchestrate/controls.rs` (`control_digest`, `DockerControlRunner::identify`); `crates/candler-core/src/jobs/orchestrate/tests/guard_controls.rs`; `__design__/architecture.md`
**Consistency Checks**: `cargo nextest run -p candler-core -E 'test(/guard_controls::/)' && ! grep -n CARGO_PKG_VERSION crates/candler-core/src/jobs/orchestrate/controls.rs` (expected: PASS)
**Commit**: `fix(orchestrator): re-run the session controls for each build`
