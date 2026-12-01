# OpenCode stop-script guard: the base, the probe, the move (v0)

Leaf `opencode_stop_guard` of the campaign `__roadmap__/m6_gaps/`. Closes O1 of
`__reports__/agent_config/05-observation_level2_out_of_scope_v0.md`.

## 1. The guard on the base

The guard `guard_opencode_driver::opencode_real_binary_is_interrupted_by_the_stop_script` was run
where it lives, on `fix/m6-gaps`, against an image built from `assets/docker/base-opencode` with
`--build-arg OC_VERSION=2.2.7` (the driver's `base_image` arguments) under the scratch tag
`candler-test-stop-guard:opencode`. The tag did not exist before; the build took 2.5 s because
Docker's layer cache held every layer.

| Run | Result | Message |
|---|---|---|
| `CANDLER_OPENCODE_IMAGE` set to the scratch tag | FAIL in 0.05 s | `Error: "no collect"` |
| `CANDLER_OPENCODE_IMAGE` unset | FAIL in 0.02 s | `Error: NotPresent` |

Cause: the guard takes `collect(..).first()`, but `OpenCodeDriver::collect` now returns the `**/*`
file spec first and the `CollectSpec::Exec` export spec later. The guard never reaches Docker.

## 2. The probe

Question: with only the export spec found by variant, does the guard pass, or have the decoy
`serve`, the export argv or the stop script drifted too since `8d88cb50`?

Change applied (and discarded after the run, step 2 carries it): `first()` plus the match became
`.iter().find_map(|s| match s { CollectSpec::Exec { spec, .. } => Some(spec.argv().to_vec()), _ => None }).ok_or("no collect")?`.

Answer: the guard PASSES (7.5 s, `1 passed`) on the real `opencode` 2.2.7 image. Only the spec
selection drifted; the decoy, the export argv and the stop script still agree with the driver. The
driver is not wrong, so the leaf goes on to the move.

## 3. The move

The guard now lives in `crates/candler-core/tests/it/guard_container_e2e/opencode_stop_e2e.rs`
under the same name, ignored as its siblings are, and is declared in `guard_container_e2e.rs`. It
selects the export spec by variant. The image builder of `version_probe_e2e.rs` was lifted into
`build_base_image` / `BuiltImage` (pub(crate)) and both guards call it; the guard builds under the
tag `candler-test-version-probe:opencode`, so Docker's layer cache serves CI's second build of
`base-opencode`. `BuiltImage` removes the image by id in `Drop` only when the tag did not exist
before the build. Drop, not an explicit call, because the first bite run (below) failed an
assertion before the explicit removal and left an image behind; that image
(`sha256:1b61db53c906...`) was removed by id and the cleanup moved into `Drop`. The nextest
group `container-e2e` runs the guards one at a time, so the two guards never share the tag at once.
`CANDLER_OPENCODE_IMAGE` is gone (`git grep` finds it only in reports and the roadmap), and the
guard and its helper were removed from `guard_opencode_driver.rs`.

CI's expected list names `opencode_real_binary_is_interrupted_by_the_stop_script` and
`guard_harness_check_refuses` (the latter lives in
`crates/candler/tests/it/guard_cli_e2e/agent_config_e2e.rs`; the job's regex covers `guard_cli_e2e`).

## 4. The bite

Bite: `crates/candler-harness-opencode/src/stop.py` made to start with `import sys; sys.exit(0)`
on a scratch branch (discarded; the `src` diff against `fix/m6-gaps` is empty). The guard goes red
after 37 s, verbatim:

```
Traceback (most recent call last):
  File "<string>", line 22, in <module>
  File "/usr/local/lib/python3.12/subprocess.py", line 1264, in wait
    return self._wait(timeout=timeout)
subprocess.TimeoutExpired: Command '['opencode', 'run', '--standalone', '--format', 'json', '--auto', '-m', 'candler/claude-x', '--', 'Do it']' timed out after 30 seconds
```
(panicked at `opencode_stop_e2e.rs`, the assertion on the container's exit status). Run twice; after
the `Drop` fix the second bite run left no new image.

## 5. Wall times

A true cold time needs a prune of Docker's layer cache, which is forbidden here, so every figure
below is with the cache as it stood (all `base-opencode` layers cached from earlier builds on this
machine).

| Run | Guard time |
|---|---|
| first run on the tip (image tag absent, layers cached) | 8.3 s (49 s wall including the compile) |
| second and later runs | 7.1 to 7.4 s |

Estimate for CI: `version_probe_e2e` already builds `base-opencode` in the same job; this guard's
build is then a cache hit (about 2.5 s measured) plus its run (about 5 s of container time), so it
adds roughly 10 s. If the guard ran first on an empty runner it would pay the image download and
install instead, which the probe guard pays today.

## 6. Gates

`cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: clean. `cargo nextest run --workspace`:
772 passed, 35 skipped (6 slow, among them `kt_simpson_blocked_holds`; no timing failure, so no
rerun was needed). The container selection `test(/opencode_real_binary_is_interrupted_by_the_stop_script$/)
--run-ignored only`: passed. `git diff fix/m6-gaps -- crates/candler-harness-opencode/src` is empty;
`git grep -n confirm_ -- crates python` is empty.

## 7. Deviations and observations

- The builder lifting touched `version_probe_e2e.rs` (allowed: shared helper) and made its module
  `pub(crate)`.
- The step-2 commit was amended once (via a rebase) to carry the `Drop` fix; one commit per step holds.
- Observation: `guard_harness_check_refuses` is in `crates/candler`, not `candler-core`; the
  expected-list regex is the one that covers both. Other guards named in the list were not audited.
- Observation: an image built by a guard that panics before its cleanup leaks; any sibling guard
  that removes an image by an explicit call after assertions (`version_probe_e2e` did) shares that
  risk; it is now covered through `Drop`.
