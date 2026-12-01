# OpenCode stop guard

**Goal**: The OpenCode stop-script guard finds the export spec by its variant, builds its own base image, lives in candler-core's container e2e module and is named in CI's expected-guard list, so CI runs it on the real binary and fails if it is skipped (O1)
**Estimate**: Sonnet, $1.5, cap $3. At the cap, stop, commit what is green, and list what is left in the leaf report. Builds use the target dir the campaign README names; the leaf removes it at its merge.
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor fix/m6-gaps HEAD` succeeds
- [ ] `[cmd]` `docker info` succeeds
**Success Gates**:
- ⬜ The leaf report records the guard on the base: `no collect` with `CANDLER_OPENCODE_IMAGE` set to an image the leaf built, and `NotPresent` without it
- ⬜ The probe's answer is recorded: with only the export spec found by variant, the guard passes on the base, or the leaf stopped and reported the other failure to the lead
- ⬜ `cargo nextest run -p candler-core --test it -E 'test(/^guard_container_e2e::opencode_stop_e2e::/)' --run-ignored only` passes with no Candler environment variable set
- ⬜ Under the bite "the stop script exits 0 without signalling the agent", the guard goes red; the leaf report records the message
- ⬜ An image the guard built under a tag that did not exist before the run is removed by id; `docker images -q` lists no new id after the run
- ⬜ `.github/workflows/container-e2e.yml`'s expected list names `opencode_real_binary_is_interrupted_by_the_stop_script` and `guard_harness_check_refuses`
- ⬜ `git diff fix/m6-gaps -- crates/candler-harness-opencode/src` prints nothing: what `collect` returns is unchanged (the report's scope boundary)
- ⬜ `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass; the leaf report gives the guard's wall time, cold and with Docker's layer cache warm
**References**: [R01 §O1](../../__reports__/agent_config/05-observation_level2_out_of_scope_v0.md) — the failure, the hand-off question and the scope boundary. Code:
- `crates/candler-harness-opencode/tests/it/guard_opencode_driver.rs`: `opencode_real_binary_is_interrupted_by_the_stop_script` (lines 1085–1225 at `ad74ff94`) and its helpers;
- `crates/candler-harness-opencode/src/driver.rs`: `OpenCodeDriver::collect` (lines 436–463), which returns the `**/*` file spec, then the exclusions, then the `CollectSpec::Exec` export spec;
- `crates/candler-core/tests/it/guard_container_e2e/version_probe_e2e.rs`: how a guard builds `assets/docker/base-opencode` from `driver.base_image().build_args` under its own tag; `crates/candler-core/tests/it/guard_container_e2e.rs`: the module list;
- `.github/workflows/container-e2e.yml`: the `test(/^guard_container_e2e::/)` filter and the expected-guard list.

## Step 1: Probe and the guard on the base
**Goal**: Know whether the spec selection is the only thing broken, and see the guard fail on the base.
**Implementation Logic**:
Build `assets/docker/base-opencode` the way `version_probe_e2e.rs` does, under a scratch tag, and note whether the tag existed before. Run the guard where it is, `cargo nextest run -p candler-harness-opencode --test it -E 'test(=guard_opencode_driver::opencode_real_binary_is_interrupted_by_the_stop_script)' --run-ignored only`, once with `CANDLER_OPENCODE_IMAGE` set to that tag and once without; record both messages.

Probe. Question: with only the export spec found by variant (`collect(..).iter().find_map(|s| match s { CollectSpec::Exec { spec, .. } => Some(spec.argv().to_vec()), _ => None })`), does the guard pass, or has the decoy `serve`, the export argv or the stop script drifted too since `8d88cb50`? Apply only that change on a scratch commit and run the guard again. Decision: if it passes, go on to step 2. If it fails for another reason, stop and send the lead the failing message: changing the driver is outside this leaf.

Write the leaf report's first section (the base messages and the probe's answer).
**Deliverables**: `__reports__/m6_gaps/leaves/opencode_stop_guard_v0.md` (base messages, probe answer)
**Consistency Checks**: the guard on the base fails with `no collect` when the image is set (expected: FAIL)
**Commit**: `reports(adapter-opencode): record the stop-script guard on the base`

## Step 2: Move and repair the guard
**Goal**: The guard runs in candler-core's container e2e module on an image it builds, with no environment variable.
**Implementation Logic**:
Move the guard to `crates/candler-core/tests/it/guard_container_e2e/opencode_stop_e2e.rs` under the same name, with `#[ignore = "needs Docker; run with --run-ignored only"]` as its siblings have, and declare the module in `guard_container_e2e.rs`. Select the export spec by variant as in the probe. Build the base image as `version_probe_e2e.rs` does: if its builder is private to that file, lift it into a helper both guards call rather than copying it. Remove the image by id at the end only if its tag did not exist before the run, so a cached image another guard uses survives. Drop `CANDLER_OPENCODE_IMAGE`, and remove the guard and any helper that only it used from `guard_opencode_driver.rs`. Its doc comment carries `Guards: / Oracle: / Bite:`; the bite is the one step 4 runs. Do not change `OpenCodeDriver::collect`.
**Deliverables**: `crates/candler-core/tests/it/guard_container_e2e/opencode_stop_e2e.rs` (`opencode_real_binary_is_interrupted_by_the_stop_script`); `crates/candler-core/tests/it/guard_container_e2e.rs` (`mod opencode_stop_e2e`); the shared image builder if lifted; `crates/candler-harness-opencode/tests/it/guard_opencode_driver.rs` (guard removed)
**Consistency Checks**: `cargo nextest run -p candler-core --test it -E 'test(/^guard_container_e2e::opencode_stop_e2e::/)' --run-ignored only` with no Candler variable set, and `git grep -n CANDLER_OPENCODE_IMAGE` prints nothing (expected: PASS)
**Commit**: `test(adapter-opencode): run the stop-script guard on an image it builds`

## Step 3: Expect the guards in CI
**Goal**: CI's container-e2e job fails if the stop-script guard or G6 is skipped or renamed.
**Implementation Logic**:
Add `opencode_real_binary_is_interrupted_by_the_stop_script` and `guard_harness_check_refuses` to the expected list in `.github/workflows/container-e2e.yml`. Both are already selected by the job's `test(/^guard_container_e2e::/) | test(/^guard_cli_e2e::/)` filter; the list makes their absence an error. `guard_harness_check_refuses` passes on the base (it asserts on the message today), and `job_refusal_record` changes what it asserts, not its name. No other workflow line changes; a missing name for another guard goes in the leaf report as an observation.
**Deliverables**: `.github/workflows/container-e2e.yml` (two names in the expected list)
**Consistency Checks**: `grep -cE 'opencode_real_binary_is_interrupted_by_the_stop_script|guard_harness_check_refuses' .github/workflows/container-e2e.yml` prints `2` (expected: PASS)
**Commit**: `ci(repo): expect the OpenCode stop and harness-check guards`

## Step 4: Bite and verify
**Goal**: The guard goes red under its bite, and the leaf leaves nothing behind.
**Implementation Logic**:
On a scratch branch, make the driver's stop script exit 0 without signalling the agent, run the guard and record the failing message; discard the branch. Run the guard twice on the tip, cold and with the layer cache warm, and record both wall times. Check that `docker images -q` lists no id the leaf made, and remove by id any it did. Run the whole-workspace gates. Delete every `confirm_` test. Finish the leaf report: base messages, probe answer, bite message, wall times, and any observation.
**Deliverables**: `__reports__/m6_gaps/leaves/opencode_stop_guard_v0.md` (complete)
**Consistency Checks**: `git grep -n confirm_ -- crates python` prints nothing (expected: PASS)
**Commit**: `reports(adapter-opencode): close the OpenCode stop-script guard`
