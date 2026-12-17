# Leaf report: classify the test-only `pub` items of `isolation::container` (v0, v0)

Branch `test/pub-class-isolation_container`, base `test/pub-classification` at `aa3c6445`. Basis for
every verdict: `__design__/architecture.md`, "What a crate exposes" (C1 to C4). A caller count or
a test never decides a row. Joint 1 changes no product code.

## Method

Every `pub` item of `crates/candler-core/src/isolation/container/{exec,expiry,guard,mod,mounts,run,stop,sweeper}.rs`
(78 declarations: fns, methods, consts, types, fields; the seven `pub mod` lines were left as they
are) was narrowed to `pub(crate)` and `RUSTC_WRAPPER=sccache cargo check --workspace --all-targets
--keep-going` was run, in four passes, each reverted before the next:

1. All items narrowed. The lib builds; the CLI and MCP surfaces (`candler`, non-test targets)
   build too. The only non-test user outside the module is `candler-test-core::fakes::docker`
   (field `source` and the type `MountSpec`; a test-support crate, not a consumer). The lib's
   `private_interfaces` warnings (C4 facts) name six types that pub signatures of other groups
   mention: `MountSpec` (`ContainerPlan::mounts`, `isolation::model`), `SweepError`
   (`RecoverError::Sweep`, `jobs::lost`), `ContainerSweeper` (`jobs::lost::recover`),
   `DockerIsolation` (`JobHost::isolation`, `jobs::orchestrate::session`), `ContainerGuard`
   (`jobs::runtime::session::recover_job_dir_with`) and, once those are restored, `LostProof`
   (`ContainerSweeper::sweep_lost`). `MountMode` is the type of a `MountSpec` field. Those seven are
   restored for the later passes.
2. Types public, functions and methods narrowed: lists every test user of a function or method.
3. Free functions public too, methods narrowed: the same, for methods only.
4. Everything public but the fields: lists the fields (`SweepReport.{sweep,unreadable}` only;
   `DockerDirs` and `UnreadableRecord` are built by literal in tests; `Destroyed`, `MountRoots` and
   `MountSpec` fields have no test user but `MountSpec.source` in test-core).
The `dead_code` warnings of the lib build with everything narrowed: `ContainerGuard::destroy_lost`,
`DockerIsolation::{gateway, docker}`, `ContainerStopHook::guard` have no production caller.
No item has a non-test user outside the module (the CLI and MCP build with every method narrowed):
the surfaces reach container steps only through `jobs`, in-crate.

Items with **no user outside the module at all** (not rows, out of scope): `exec::exec_args`,
`expiry::ceil_secs`, `ENV_PATH`, `ENV_HOME`, `ENV_VIRTUAL_ENV`, `ENV_LANG`, `PLAN_ENV_NAMES`,
`GuardRefusal::code`, `LostProof::job`, `ContainerGuard::{with_events, reader-less: destroyable,
stop, destroy_many_reusing, destroy_lost_many}`, `MountRoots` and its fields and `from_plan`,
`mounts::mounts`, `run::{env_pairs, env_args}`, `DockerIsolation::{with_egress_proxies, gateway}`,
`ContainerStopHook::{guard, stop_agent}`, `LabelSweeper::{with_events, sweep_listed_report}`,
`Destroyed` fields, `DockerDirs` fields except by literal. (`stop_agent` is named in
`guard_container_stop.rs` only on a test fake.) No doc names a container item (the leaf says none).

## Table

Guard ids (all under `crates/candler-core/tests/it/` unless said; test counts from `nextest list`):
G1 `guard_container_guard` (11 tests, 1409 lines, fake docker), G2 `guard_container_record` (12,
1342), G3 `guard_container_run` (3, 436), G4 `guard_container_stop` (2, 261), G5 `guard_harness_facts`
(10, 907), G6 `guard_declared_inputs` (1 test names `create_argv`), G7 `guard_refusal_codes`
(`r1_every_wrapper_answers_with_a_registered_code_and_side`), G8 `guard_config_check` (names
`MountSpec`/`MountMode` only), S1 `support/harness_facts.rs`, S2 `support/job_orchestrate.rs`,
S3 `support/wiring.rs`, TC `candler-test-core::fakes::docker`. **Real Docker (ignored, never moved,
renamed or deleted):** E1 `container_run_e2e` (2), E2 `container_stop_e2e` (2), E3 `control_e2e` (1),
E4 `create_e2e` (2), E5 `gateway_e2e` (4), E6 `mcp_tools_e2e` (1), E7 `preflight_e2e` (1),
E8 `supervision_gates_e2e` (2) under `guard_container_e2e/`, and E9 `candler/tests/it/guard_cli_e2e.rs`
(`kill_e2e`, 1 test, line 312 to 344).

D1 to D3 are doubts, below. "Route" is what the guard's property needs if the verdict is internal;
"E" means a real-Docker guard reaches the item, which no route A can serve (D2).

| item | kind | outside users today | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `mounts::MountSpec` (+ `source`, `target`, `mode`) | struct | TC, E1, E3, E4, E6, E7, G2, G3, G5, G8, S1 | API (D1) | C4 | none | G2, G3, G5, G8, TC | field of `ContainerPlan.mounts`; needs docs on the fields |
| `mounts::MountMode` | enum | E1, E3, E4, E6, G2, G3, G5, G6, G8, S1 | API (D1) | C4 | none | as above | field of `MountSpec` |
| `sweeper::SweepError` | enum | G2, G7, S3 | API (D1) | C4 | none | G2, G7 | payload of `RecoverError::Sweep` and error of `ContainerSweeper` |
| `sweeper::ContainerSweeper` | trait | G2, S2, S3 | API (D1) | C4 (C3 if D3 X) | none | G2 | param of `jobs::lost::recover`; tests implement it, which does not count |
| `mod::DockerIsolation` | struct | E4, E6, G2, G6, S1, S2, S3 | API (D1) | C4 | none | G2, G6 | return of `JobHost::isolation` |
| `guard::ContainerGuard` | struct | E1, E2, E4, E5, E6, E8, E9, G1, G2, G4 | API (D1) | C4 | none | G1, G2, G4 | return of the closure of `recover_job_dir_with` |
| `guard::LostProof` | struct | E2, E8, E9, G1 | API (D1) | C4 | none | G1 | param of `ContainerSweeper::sweep_lost` |
| `guard::LostProof::held` | method | E2, E8, E9, G1 | internal (D3) | none (C3 if D3 X) | A (G1), E | G1, E2, E8, E9 | the only way to make a proof |
| `guard::ContainerGuard::new` | method | E1, E2, E4, E5, E6, E8, E9, G1, G2, G4 | internal (D3) | none (C3 if D3 X) | A (G1, G4), B or A (G2), E | all | built by hand in every rig |
| `guard::ContainerGuard::over_docker` | method | E2, E8, G1, TC | internal | none | A (G1), E | G1, E2, E8 | production builds it in `jobs::runtime`, in-crate |
| `guard::ContainerGuard::destroy` | method | E1, E2, E5, G1, G4 | internal | none | A (G1, G4), E | G1, G4, E1, E2, E5 | a step of the stop |
| `guard::ContainerGuard::destroy_many` | method | G1 | internal | none | A | G1 | step |
| `guard::ContainerGuard::destroy_lost` | method | E8, E9, G1 | internal | none | A (G1), E; `dead_code` once narrowed | G1, E8, E9 | no production caller |
| `guard::ContainerGuard::destroy_network` | method | E1, E5, E8, E9, G1 | internal | none | A (G1), E | G1, E1, E5, E8, E9 | step |
| `guard::ContainerGuard::destroy_network_lost` | method | E8, E9, G1 | internal | none | A (G1), E | G1, E8, E9 | step |
| `guard::ContainerGuard::reader` | method | E1 | internal | none | E | E1 | handle on the guard's docker reader |
| `guard::GuardError` | enum | E1, G1 | internal | none | A (G1), E | G1, E1 | not named by any pub signature (pass 1) |
| `guard::GuardRefusal` | enum | G1 | internal | none | A | G1 | payload of `GuardError::Refused` |
| `guard::Destroyed` | struct | E1, G1, G2 | internal | none | A (G1, G2), E | G1, G2, E1 | result of a step |
| `mod::DockerIsolation::new` | method | E4, E6, G2, G6, S1, S3 | internal (D3) | none | B or A (G2), E; S1, S3, G6 setup | G2, G6, E4, E6 | production builds it in-crate (`jobs`) |
| `mod::DockerIsolation::with_sweeper` | method | S2 | internal | none | A (setup of S2) | S2 | |
| `mod::DockerIsolation::with_recorder` | method | E4, E6, G2 | internal | none | A (G2), E | G2, E4, E6 | |
| `mod::DockerIsolation::with_dirs` | method | G2 | internal | none | A | G2 | |
| `mod::DockerIsolation::docker` | method | E4 | internal | none | E; `dead_code` once narrowed | E4 | no production caller |
| `mod::DockerDirs` (literal fields) | struct | G2 | internal | none | A | G2 | |
| `mod::agent_home` | fn | E7 | internal | none | E | E7 | |
| `mounts::MountError` | enum | G5, G7 | internal | none | A (G5), B (G7) | G5, G7 | only `isolation::refusal` (pub(crate)) maps it |
| `mounts::MountSpec::to_arg` | method | E7 | internal | none | E | E7 | |
| `run::RunArgvError` | enum | G3, G5, G7, S1 | internal | none | A (G3, G5), B (G7) | G3, G5, G7, S1 | as `MountError` |
| `run::create_argv` | fn | E1, E4, G3, G6 | internal | none | A (G3), E, G6 (setup) | G3, G6, E1, E4 | |
| `run::agent_argv` | fn | G5, S1 | internal | none | A (G5, S1 helper in-crate) | G5 | |
| `run::start_argv` | fn | G5 | internal | none | A | G5 | |
| `run::build_start_request` | fn | E4, G3 | internal | none | A (G3), E | G3, E4 | |
| `exec::collect_spec` | fn | E3, G3 | internal | none | A (G3), E | G3, E3 | |
| `expiry::wrap_expiry` | fn | E1, E4 | internal | none | E | E1, E4 | |
| `stop::ContainerStopHook` | struct | E2, G1, G4 | internal | none | A (G1, G4), E | G1, G4, E2 | `Isolation::stop_hook` returns it as a trait object |
| `stop::ContainerStopHook::new` | method | E2, G1, G4 | internal | none | A, E | G1, G4, E2 | |
| `stop::ContainerStopHook::with_observer` | method | G1 | internal | none | A | G1 | |
| `sweeper::LabelSweeper` | struct | E2, E4, E6, G1, G2, G4 | internal | none | A (G1, G4), B or A (G2), E | G1, G2, G4, E2, E4, E6 | |
| `sweeper::LabelSweeper::new` | method | same | internal | none | same | same | |
| `sweeper::LabelSweeper::sweep_report` | method | E2, G1 | internal | none | A, E | G1, E2 | |
| `sweeper::LabelSweeper::sweep_lost_report` | method | E2, G1 | internal | none | A, E | G1, E2 | |
| `sweeper::SweepReport` (+ `sweep`, `unreadable`) | struct | E2, G1 | internal | none | A, E | G1, E2 | result of the two methods above |
| `sweeper::UnreadableRecord` (+ `path`, `error`) | struct | G1 | internal | none | A | G1 | |

44 rows: 7 API (D1), 37 internal. Route A for the fake guards G1 to G5; route B only where a guard
can drive `DockerIsolation` or `recover` through an operation (G2 part, G7); `E` rows need D2.

## Doubts for the maintainer

**D1. The seven C4 rows hang on items of other groups.** Nothing outside this module uses them in
non-test code; the one thing that makes them API is that a `pub` signature of `jobs` or
`isolation::model` names them. If the jobs leaf or the model leaf judges `recover`, `RecoverError`,
`JobHost::isolation`, `recover_job_dir_with` or `ContainerPlan::mounts` internal, the seven rows turn
internal with them (and E9, E2, E8, G1, G2 lose their type). Order the groups so these verdicts come
first, or adjudicate on the assumption they stay API?

**D2. Real-Docker guards reach 22 internal items; no route serves them.** E1 to E9 build their rig
by hand (`ContainerGuard::new`, `LabelSweeper::new`, `ContainerStopHook::new`, `DockerIsolation::new`,
`LostProof::held`), call guard steps (`destroy`, `destroy_network`, `destroy_lost`,
`sweep_report`, `sweep_lost_report`, `reader`), and build argv by hand (`create_argv`,
`wrap_expiry`, `build_start_request`, `collect_spec`, `to_arg`, `agent_home`). A real-Docker guard
cannot move into the lib (R05 G10, F3) and cannot be deleted, so these items either stay `pub`
without a clause (forbidden) or those guards are rewritten so that the property is observed
through an operation. Which operation? E1 (`create_argv` + `wrap_expiry` + `destroy`) tests the
argv a `docker create` is given and E2 (`destroy_verifies_by_one_inspect`) tests the guard
directly, so the property is a step's, not an operation's. Options: (a) rewrite their setup to build
through `Isolation::{create,start,stop}` and `recover_job_dir_with` (the one public seam over a real
guard) and assert the same outcomes; (b) Eliott's decision that a step a real-Docker guard names is
API by C3-like reasoning (a harness-side seam); (c) these guards move off the CI e2e filter, which F3
forbids. I recommend (a) for E2, E8 and E9 (they already drive `recover_job_dir_with` or the stop
hook) and ask Eliott for E1, E3, E4, E5, E6, E7. Joint 2 cannot start the real-Docker part before
this is answered.

**D3. Is `recover_job_dir_with` (and `ContainerSweeper`) an extension point (C3)?** Its doc says
"for a caller that fits the guard with a destroy half of its own": a consumer who implements a
destroy half builds the guard with `ContainerGuard::new` and shows a `LostProof` through
`ContainerSweeper::sweep_lost`. Only tests (E9) do. By C3 a seam a consumer implements is API,
and then `ContainerGuard::new`, `LostProof::held` and `DockerIsolation::new` are API with docs;
if the seam exists only for tests it is not. I read the CLI's verbs and `§Operation API` and found
no consumer that supplies a destroy half: my reading is internal, which also answers D2 against
keeping `ContainerGuard::new` public.

## Guard routes and candidate helpers

| guard | route | where it lands | what it needs |
|---|---|---|---|
| G1 (11) | A | `container/guard/tests.rs`, `container/stop/tests.rs`, `container/sweeper/tests.rs` (split by item) | `candler_test_core` fakes: a lib test build links a different `candler_core` than test-core, so they come by T4 (one file by `#[path]`), a large port; `test_support::docker` exists and covers part |
| G2 (12) | A for steps; B where it drives `DockerIsolation` over an operation | `container/tests.rs` | same fakes and rig; `DockerIsolation::new` over a fake |
| G3 (3) | A | `container/run/tests.rs`, `container/exec/tests.rs` | plan builder (`planned`), T4 if it uses fixtures |
| G4 (2) | A | `container/stop/tests.rs` | fake guard and sweeper |
| G5 (10) | A for the argv tests; the rest unchanged | `container/run/tests.rs` | `S1` helper moves with it |
| G6 (1), G8 (0 rows internal), S2, S3, TC | setup only | stay | their builders call `DockerIsolation::{new, with_sweeper}` (S2, S3 via a public path if D3 is internal: D2) |
| G7 (1) | B | stays | builds the wrappers over a cause; `MountError`, `RunArgvError` have no public path, so its two cases need the error through an operation or a unit test beside `isolation::refusal` |
| E1 to E9 | D2 | stay | setup must change |

Candidate `src/test_support/` helpers (two moved guards each): the guard-over-fake-docker rig
(`guard_of(kill, read, view)`, written in G1 and G2 and G4), the sweeper rig, the job-view fake. Check
`test_support::docker` first; I have not read it yet and will reuse it before writing any.

## Filter and base counts

`F = test(/isolation::container::/) | (binary(it) & test(/^(guard_container_guard|guard_container_record|guard_container_run|guard_container_stop|guard_harness_facts|guard_job_orchestrate|guard_wiring|guard_config_check|guard_declared_inputs|guard_container_e2e|guard_cli_e2e|guard_refusal_codes::r1_every_wrapper)/))`,
listed with `cargo nextest list --workspace --run-ignored all`. It adds the users of the support
files (S1 to S3) to the tests that name a row directly. On the base: **95 tests**: lib 0
(`isolation::container` holds no unit test), `candler-core::it` 88 (guard_config_check 8,
guard_container_guard 11, guard_container_record 12, guard_container_run 3, guard_container_stop 2,
guard_declared_inputs 10, guard_harness_facts 10, guard_job_orchestrate 5, guard_refusal_codes 1,
guard_wiring 6, `guard_container_e2e` 20 of which all are `#[ignore]`d), `candler::it` 7
(`guard_cli_e2e`, of which 2 `shim_refusals` run by default and 5 are e2e).
Real-Docker part of F: 20 + 5 e2e guards (those in `.config/e2e-guards.txt`).

## Joint 2 result (2a and 2b)

Commits: 2a `06bb8b95`; 2b is the commit after it on `test/pub-class-isolation_container`.

### Narrowed to `pub(crate)`

2a: `ContainerGuard::destroy_many`, `ContainerStopHook::with_observer`, `UnreadableRecord` (and its fields), `SweepReport.unreadable`.
2b: `ContainerStopHook` (and `new`, `stop_agent`; `guard` is now `#[cfg(test)]`), `ContainerGuard::reader`, `LabelSweeper::sweep_report`, `sweep_listed_report`, `sweep_lost_report`, `SweepReport` and `SweepReport.sweep`.

### Documented (I5) and README

`MountSpec`, `MountMode`, `DockerIsolation`, `ContainerSweeper`, `SweepError`, `ContainerGuard`, `LostProof` have consumer-use doc comments; `crates/candler-core/README.md` has the `isolation::container` row. Conditional C4, kept out of the docs: `SweepError` (jobs leaf's verdict on `RecoverError`) and `ContainerGuard` (jobs leaf's verdict on `recover_job_dir_with`).

### Guards moved into the crate (route A), all seen red once under a Bite

Shared sources moved to `crates/candler-core/src/test_support/` (T4 include by `#[path]` from `candler-test-core` and `tests/it`): `docker_fakes.rs`, `ids.rs`, `container_stop.rs`, `process.rs`, `test_image.rs` (the `candler` crate's `tests/it` includes `test_image.rs` too, through its own `events` re-export).

| Guard | Now in | Red under |
|---|---|---|
| `b10_guard_refusals` | `container/guard/tests.rs` | `if job == self.view.job()` forced true |
| `b11_one_inspect_before_the_verbs` | same | dropped `claims_hold` check |
| `b15_unreadable_child_reported` | same | dropped `unreadable.push` |
| `vanished_between_list_and_inspect` | same | `NotFound` arm returns an error |
| `inspect_many_maps_each_id` | same | answers keyed by the id's first 12 characters |
| `reuse_never_crosses_containers` | same | `answers.next()` to `next_back()` in `verify_many_inner` (the recorded Bite was stale, since `verify_many` no longer reuses the facts memory; the coordinator rewrote it to this mutation) |
| `spawn_budget_paths` | same | `inspect_many` made one call per id |
| `b10_allow_networks_follow_the_job_rule` | same | `belongs_to` replaced by a `for_job`-only comparison |
| `spawn_budget_container_created_between_hooks` | `container/guard/tests.rs` | `sweep_listed` given an empty list (a stronger mutation than the recorded Bite, "the destroy reusing the pre-stop's list", which was not run) |
| `spawn_budget_lost_sweep_allow_networks` | same | `networks_of_job` stubbed empty |
| `a_cancel_racing_the_deadline_stops_once` | same | `stop_once` called twice |
| `b14_hook_error_logged_ladder_continues` | `container/guard/tests.rs` | hook Err arm panics |
| `b07_secret_and_auth_overlay_refused` | `container/run/tests.rs` | `SecretRefused` return replaced by `continue` |
| `control_kind_flags_and_limits` | same | dropped `--cap-drop ALL` |
| `client_env_is_the_allowlist_on_every_spawn` | same | allowlist filter replaced |
| `stop_asks_the_daemon_and_falls_back_to_the_client` | same | `let done = false` |

(The b14, client_env and stop_asks rows live in the file their `git mv` source maps to; the Bite mutation sites are in the product files named in the transcript batch outputs.) None of the 16 needed Docker.

### Real-Docker guards moved (2b), each green, red under its Bite, green

`isolation::container::tests::e2e::{container_run_e2e, container_stop_e2e}` in the lib binary, still `#[ignore]` with the old reasons, run with `--run-ignored only -j 1` under the Docker lock. `b09_host_uid_sealable` is Linux-only and does not run on this macOS host.

| Guard | Bite mutation | Result |
|---|---|---|
| `b06_kernel_facts` | dropped `--cap-drop ALL` in `hardening.rs` | RED (91 s incl. rebuild) |
| `b08_self_expiry` | `wrap_expiry` returns `env` instead of the `timeout` wrapper | RED (118 s) |
| `b13_client_killed_container_gone` | `ContainerStopHook::destroy` returns an empty sweep | RED (32 s) |
| `destroy_verifies_by_one_inspect` | lost job's network destroy skipped | RED (49 s) |

Green runs of the four (wall time of the nextest command): 44 s before the mutations and 54 s after them (test times 2, 5, 7, 24 s). A first green attempt failed for a cold image build (the testagent image was not yet there); a later green failed because cargo had kept a mutated binary, since my restore script gave the file an mtime older than the mutated build. Touching the sources and rerunning gave green. Lesson for the red scripts: restore with `touch`. The image the cold build left (`59eeeffae1bb`) was removed by the test; no container, image or network of mine remains (`docker ps -a` is as before).

### Not moved, and why (held for the coordinator)

E3 `control_e2e`, E4 `create_e2e`, E5 `gateway_e2e`, E6 `mcp_tools_e2e`, E7 `preflight_e2e` and E8 `supervision_gates_e2e` build on the tests/it rigs (`job_orchestrate` 944 lines, `run_plan`, `job_store`, `support::gateway`, `controls_e2e_runs`) that the coordinator said not to move, and E9 `guard_cli_e2e` lives in the `candler` crate, which cannot reach `pub(crate)` core items. Neither route is the smaller change, so I stopped here. Held `pub` because of them: `GuardError`, `Destroyed`, `GuardRefusal`, `destroy`, `destroy_network`, `destroy_lost`, `destroy_network_lost`, `ContainerGuard::new`, `over_docker`, `LostProof::held`, `LabelSweeper::new`, `DockerIsolation::new`, `with_recorder`, `docker`, `create_argv`, `wrap_expiry`, `build_start_request`, `collect_spec`, `to_arg`, `agent_home`, `with_sweeper`, `agent_argv`, `RunArgvError`, `MountError`, `start_argv`, `with_dirs`, `DockerDirs`. G2 `guard_container_record` and G5 `guard_harness_facts` stay in `tests/it` (they depend on the S1/S2 rigs).

### CI edits for Eliott (not made by me)

1. `.config/e2e-guards.txt`: add the lib-binary lines for `isolation::container::tests::e2e::container_run_e2e::{b06_kernel_facts,b08_self_expiry,b09_host_uid_sealable}` and `...::container_stop_e2e::{b13_client_killed_container_gone,destroy_verifies_by_one_inspect}`, and drop the same names from the `guard_container_e2e::` entries.
2. `.config/nextest.toml`: the parallel override `test(/::container_run_e2e::b08_/) | test(/::container_run_e2e::b09_/)` already matches by name; the serial override `test(/^guard_container_e2e::/) | ...` needs `| (binary_id(candler-core) & test(/^isolation::container::tests::e2e::/))` added, and the parallel one must exclude them from serial the same way it does now.
3. `.github/workflows/container-e2e.yml`: run the lib binary too (`-p candler-core --lib` with `--run-ignored only`) next to the `it` binaries. The same change brings the trace-context guard (G10) back under CI.

### Counts

Area filter at the tip: `candler-core` lib 20 (16 run, 4 ignored e2e), `candler-core::it` 68, `candler::it` 7: 95, the base. Moved: 16 guards from `it` to lib (G1, G3, G4) and 4 e2e. Run results: lib container filter 16/16 green, it remainder 55/55 green, ignored e2e 4/4 green.

### Checks

`cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc -p candler-core --no-deps` with `-D warnings` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` are clean.
