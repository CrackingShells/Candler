# Docker contexts in the core

**Goal**: A program that depends on `candler-core` alone can obtain the Docker build contexts Candler's images are built from, with no repository present (first: everything after it packages the result)
**Estimate**: Sonnet, $6, cap $12. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor feat/m7a-publishable-crates HEAD` succeeds in the leaf's worktree
**Success Gates**:
- ⬜ `[run]` A guard in `crates/candler-core/tests/it/` writes the contexts below an empty store root through the public API and finds each context the image service and the session controls need, with the bytes of `crates/candler-core/assets/docker/`. On the base it does not compile, since the core has no such function
- ⬜ `[run]` `u3_a_copied_binary_runs_run` passes on the tip, and `run` still asks docker for the same image tags: the tag constants in `isolation/image/tests/guard_image.rs` are unchanged
- ⬜ `[run]` `guard_eval_infra` fails when a file under `crates/candler-core/assets/` is edited and the watch list does not name that directory, and when it does not name `candler-harness-opencode`; both are seen red on the base's list
- ⬜ `[static]` `git ls-files assets` prints nothing, and `crates/candler/src/` holds no `include_bytes!`
**References**: [R01 §What a crate exposes](../../__design__/architecture.md) — an item is `pub` only by clause C1 to C4; [R02 §Decisions](../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md) — E1; [the campaign rules](README.md) — target dir, worktree, tests

## Step 1: Move the contexts and their loader
**Goal**: `candler-core` owns the Docker build contexts and hands them out.
**Implementation Logic**:
`git mv assets/docker crates/candler-core/assets/docker`, so history follows. Move `crates/candler/src/commands/assets.rs` (`ASSETS`, `digest`, `write_all`, `materialise`) to `crates/candler-core/src/isolation/assets.rs`, and with it `asset_paths` and its result type from `commands/preflight.rs`: they turn a store root and a base context name into the paths of the four contexts, which is what a consumer needs. One function and its result type are `pub`; the table, the digest and the writer stay private. The error is a core type that names the path it could not write; the CLI's message for that failure does not change. A new error type may need an `[internal]` row in `docs/contract/codes.toml`: the guard that reads it says so. `preflight.rs` and `supervise.rs` call the core. The write stays atomic (staging directory, then rename) and the layout `<store root>/assets/<digest>/docker/` stays, so stores written before are reused.
Then follow every other reader of the old path: the tests and `cfg(test)` support of `candler-core` and `candler` that join `../../assets/docker`, doc comments in `candler-harness/src/spec.rs`, `isolation/image.rs` and `jobs/orchestrate/controls.rs`, and `.github/workflows/container-e2e.yml`, whose `assets/docker/**` line goes because `crates/**` covers it. No file inside a context changes, comments included: its tag follows its content, and a resumed experiment checks that its image is the one it was run with. The comments that say `assets/docker/<name>` stay true, read from the crate's directory. A base context name that is not one of the embedded contexts is refused, since the function is public. Recorded provenance under `tests/fixtures/**/PROVENANCE.toml` states where a recording came from at the time, and is not edited.
**Deliverables**: `crates/candler-core/assets/docker/**`; `crates/candler-core/src/isolation/assets.rs` with one public function, its result type and its error; a guard `guard_build_contexts` in `crates/candler-core/tests/it/`; `crates/candler/src/commands/{preflight,supervise}.rs` calling it; `crates/candler/src/commands/assets.rs` removed
**Consistency Checks**: `cargo nextest run -p candler-core -p candler -E 'test(guard_build_contexts) | test(guard_image) | test(u3_)'` (expected: PASS)
**Commit**: `feat(isolation): hand out the docker build contexts from the core`

## Step 2: Follow the move in the build identity
**Goal**: A binary built from edited Docker files still records that it is dirty.
**Implementation Logic**:
In `crates/candler/build_infra.rs`, `WATCHED` names `../../assets`; it becomes `../candler-core/assets`. A packaged build has no such path and reads `.cargo_vcs_info.json` instead, which is already handled. Prove it in `guard_eval_infra.rs` by behaviour: a checkout with one of these files edited reports dirty.
**Deliverables**: `crates/candler/build_infra.rs` (`WATCHED`); the matching case in `crates/candler/tests/it/guard_eval_infra.rs`
**Consistency Checks**: `cargo nextest run -p candler --test it -E 'test(guard_eval_infra)'` (expected: PASS)
**Commit**: `fix(cli): watch the docker files where they now live`

## Step 3: Watch the OpenCode driver
**Goal**: A binary built from an edited OpenCode driver records that it is dirty.
**Implementation Logic**:
`WATCHED` lists every linked crate except `candler-harness-opencode`, so such a build claims to be clean. Add its `src` and `Cargo.toml`. The guard derives the expected crates from the binary's own dependencies (`cargo metadata`, or the manifest), so the next driver cannot be forgotten the same way. This defect predates the campaign and is fixed here because this leaf already edits the list.
**Deliverables**: `crates/candler/build_infra.rs` (`WATCHED`, 17 entries); a guard in `guard_eval_infra.rs` that compares the list with the linked workspace crates
**Consistency Checks**: `cargo nextest run -p candler --test it -E 'test(guard_eval_infra)'` (expected: PASS)
**Commit**: `fix(cli): record an edited opencode driver as a dirty build`

## Step 4: Say where the files live
**Goal**: The design describes what is built.
**Implementation Logic**:
In `__design__/architecture.md`, the sentences that place the contexts under `assets/docker` or have the binary embed them now name `candler-core`. Replace what is there; add no history.
**Deliverables**: `__design__/architecture.md` (§Harness drivers, §OpenCode v2, the embedding sentences); `__reports__/m7a-publishable-crates/leaves/assets_in_core_v0.md`
**Consistency Checks**: `git grep -nE '(^|[^e]/|`)assets/docker' -- __design__ crates/candler/src crates/candler-harness/src` (expected: FAIL)
**Commit**: `docs(design): place the docker build contexts in the core`
