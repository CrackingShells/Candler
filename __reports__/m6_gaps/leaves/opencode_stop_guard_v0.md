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
