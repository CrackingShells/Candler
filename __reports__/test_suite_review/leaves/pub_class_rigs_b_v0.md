# pub classification, leaf `rigs`, joint 2, Agent B (R6 real-Docker guards and their held items)

Branch `test/pub-class-rigs-b`, base `test/pub-classification` at `96c49945`. Basis for every verdict: `__design__/architecture.md`, "What a crate exposes". Verdicts of the earlier leaves stand; nothing is reopened.

## What moved, and by which route

Route A (guard moved into the lib by `git mv`, never retyped; helpers as T4 sources in `src/test_support/`):

| Guard (ignored, real Docker) | From | To |
|---|---|---|
| `b17_canary_absent`, `b18_internal_network_no_route`, `b37_untrusted_upstream_gets_no_credential`, `trace_context_gateway_records_the_first_request_with_tools_that_holds_a_context` (D-R4: `gateway_e2e` moves) | `tests/it/guard_container_e2e/gateway_e2e.rs` | `isolation::gateway::tests::e2e::gateway_e2e` |
| `egress_allowlist_holds_on_a_real_daemon` | `.../egress_e2e.rs` | `isolation::gateway::tests::e2e::egress_e2e` |
| `b36_supervisor_sigkill_nothing_left` (+ its re-exec entry `supervisor_child`, not ignored) | `.../supervision_gates_e2e.rs`, `support/supervision_gates.rs` | `jobs::runtime::tests::e2e::{supervision_gates_e2e, gates}` |
| `x1_env_image_prunes_the_named_file_and_reads_the_pin`, `x1_env_image_without_requirements_has_only_seed_packages` | `.../env_image_e2e.rs` | `isolation::image::tests::e2e::env_image_e2e` |

Shared helpers, each one source: `support/gateway.rs` is now `src/test_support/gateway.rs` (the `it` binary includes it by `#[path]`, so `control_e2e`/`controls_e2e` keep `crate::support::gateway`); `support/job_store.rs` is `src/test_support/job_store.rs` (reads `super::ids::digest_of`); the directory scan (`Scan`, `scan`, `assert_clean`) came out of `tests/it/support/mod.rs` into `src/test_support/dir_scan.rs` (the lib guard needs it; `guard_assert_clean` keeps `support::{assert_clean, scan}` by a re-export). Edits to shared lines: `src/test_support/mod.rs` (3 `mod` lines), `tests/it/support/mod.rs` (gateway, docker, job_store includes; the scan block moved; `supervision_gates` removed), `tests/it/guard_container_e2e.rs` (3 `mod` lines and the stale doc paragraph).

Not moved: `opencode_stop_e2e` names no core item, only `control_e2e::build_base_image` (A's file); Agent A has since moved it with `control_e2e` (`isolation::container::tests::e2e`), so I left it. `test_image` and `container_stop` were already T4 sources; no change.

Two new fixtures in the moved file `gates.rs` that the `it` rig had elsewhere (see doubts): `services()` and `job_spec()`.

## Items

Made private (`pub(crate)`; commit `1c7c9bb3`, `BREAKING CHANGE` footer): `DockerGateway` (`new`, `logs`), `GatewayLogs` (`read_since`), `UpstreamConfig`, `UpstreamConfigBuilder` (`builder`, `host`, `port`, `ca_pem`, `build`), `egress_create_args`, `ClientEnv::pairs`, `GatewayHandle::{agent_networks, run_base_url}`, `JobDir::control_dir`. One doc link to `DockerGateway` in `DockerHost`'s docs became plain code.

Left `pub`, each with the blocker (all are users in a file that is not mine; a narrowing here would break the other agent's file on this branch, so the list is ready for the close):

| Item | Verdict | Blocked by |
|---|---|---|
| `census_of`, `census_context` | internal | `guard_census_gateway`, `guard_trace_context_start`, `support/wiring.rs` (A, R3) |
| `DockerCli::with_binary`, `NetworkName::{for_job, egress_for_job, allow_for, belongs_to}`, `GatewayHandle::run_tag` | internal | A's rigs and `guard_egress_proxy`/`guard_container_record`/`guard_image`/`create_e2e`/`mcp_tools_e2e`; C's `harness_facts` and `candler` `guard_cli_e2e` |
| `DockerCli::{binary, control}`, `ControlSpec` (+`args`), `outcome`, `collect_spec` (named by `ControlSpec`), `PackageProbe`, `base_tag`, `probe_env`, `probe_spec`, `DockerImageService::base` | internal | `control_e2e`, `controls_e2e`, `guard_image` (A). `ControlSpec` cannot go before `collect_spec` does (`private_interfaces`) |
| D2 chain: `ContainerGuard`, `destroy_lost`, `destroy_network_lost`, `over_docker`, `LostProof::held`, `JobView`, `ChildEntry`, `JobViewError`, `RecoverError`, `recover_job_dir_with`, and by signature `DockerIsolation::{new, guard}`, `LabelSweeper::new` | internal (D3) | `candler` `guard_cli_e2e` (kill_e2e) and `guard_cli_evaluate` (C); `create_e2e`, `mcp_tools_e2e`, `guard_container_record`, `guard_refusal_codes` (A); `FakeJobView` in `docker_fakes`, which `candler-test-core` includes |
| `SecretValue::new` | internal | `guard_egress_proxy` (A, `FakeGateway`) |
| `ExecOutput::{printed, exited}` (D-R5) | internal, see below | `docker_fakes::FakeIsolation::{print, ran}` is included in `candler-test-core`; `guard_config_check`, `job_orchestrate` (A) |
| `ZombieTick`, `become_subreaper`, `sweep_orphans` | internal | b33's red run needs Linux; stays `pub`, said so |

**D-R5 ruling by the criterion.** `ExecOutput` is nameable (C4, through `DockerDriver`), but no consumer implements `DockerDriver`, so a constructor of it is a step: `printed` and `exited` are internal; a cross-crate fake is a test, not a consumer. Nothing but `docker_fakes` (`FakeIsolation::{print, ran}` and `prints`), `guard_config_check` and `job_orchestrate` build one. They narrow once A's two files are in the lib, and `FakeIsolation` goes in-crate only (T4: a helper that needs a `pub(crate)` item has no include). I did not split it now: A's rig still reaches it through `candler-test-core` on this base.

## Red-run table (each one mutation, run alone, restored from a copy, `touch`ed; logs deleted with the scratch dir)

| Guard | Bite (mutation) | Red because | Run |
|---|---|---|---|
| `b17_canary_absent` | `AGENT_NOTE` env of the agent set to the real token | `the real token leaked: Leak { source: "agent env" }` | 21 s test, 32 s wall |
| `b18_internal_network_no_route` | agent joined to the egress network | `the agent reached the host: host=open` | 7.5 s, 23 s |
| `b37_untrusted_upstream_gets_no_credential` | `proxy_ssl_verify off;` in the sidecar config | `the untrusted upstream answered: HTTP/1.1 200` | 13.6 s, 32 s |
| `trace_context_...first_request_with_tools...` | gateway records the first request, not the first with tools | `left: ContextStart { system: "title", first_message: "t" }` vs the expected text | 16.5 s, 17 s |
| `egress_allowlist_holds_on_a_real_daemon` | `EGRESS_RIG_BITE=agent_on_egress` (the guard's own toggle) | `row 4 an unlisted host: sink 3 received 37 bytes, expected 0` | 20.8 s, 21 s |
| `b36_supervisor_sigkill_nothing_left` | `lost::recover(&sup, &NoContainers, dir)` in `recover_job_dir_with` (the lost-job path skips the sweep) | `containers of the job remain: [3 ids]` | 7.8 s, 29 s |
| `x1_env_image_prunes_the_named_file_and_reads_the_pin` | env Dockerfile ignores `PRUNE` (`do true; done`) | `isatty_test.py is still under /opt/env` | 2.9 s, 15 s |
| `x1_env_image_without_requirements_has_only_seed_packages` | env Dockerfile installs `colorama` (the Dockerfile-side form of "a package the lock did not name": a mutated lock keeps the image key and a cached image would hide it) | `third-party packages present: ["colorama"]` | 2.7 s, 3 s |

## Docker runs (all under the campaign lock, no `--run-ignored` run outside it)

| Run | Result | Wall |
|---|---|---|
| gateway guards, first green, default parallelism | 1 passed, 4 failed: parallel builds of the test images race (`the image it printed is not there`). This is the serial-group edit below, not a product fault | 21 s |
| gateway guards, `--test-threads 1` | 5 green | 75 s |
| `b36` + 2 `x1` | 3 green | 36 s |
| the eight red runs above | red | 3 to 32 s each |
| all 8 ignored guards on the tip, `--test-threads 1` | 8 green | 159 s (90 s of tests, the rest the build) |

Docker ids: I created nothing that outlives a test (each guard removes what it built); the three `kill_e2e` containers and `candler-d6607f600000-net` on the daemon are not mine and I left them.

## CI edits the moved guards need (the coordinator makes them)

1. `.config/e2e-guards.txt`: delete the eight lines `candler-core::it guard_container_e2e::{gateway_e2e::b17_canary_absent, gateway_e2e::b18_internal_network_no_route, gateway_e2e::b37_untrusted_upstream_gets_no_credential, gateway_e2e::trace_context_gateway_records_the_first_request_with_tools_that_holds_a_context, egress_e2e::egress_allowlist_holds_on_a_real_daemon, env_image_e2e::x1_env_image_prunes_the_named_file_and_reads_the_pin, env_image_e2e::x1_env_image_without_requirements_has_only_seed_packages, supervision_gates_e2e::b36_supervisor_sigkill_nothing_left}`, and add these lib lines (nextest prints a lib test with no binary suffix): `candler-core isolation::gateway::tests::e2e::egress_e2e::egress_allowlist_holds_on_a_real_daemon`, `candler-core isolation::gateway::tests::e2e::gateway_e2e::{b17_canary_absent, b18_internal_network_no_route, b37_untrusted_upstream_gets_no_credential, trace_context_gateway_records_the_first_request_with_tools_that_holds_a_context}`, `candler-core isolation::image::tests::e2e::env_image_e2e::{x1_env_image_prunes_the_named_file_and_reads_the_pin, x1_env_image_without_requirements_has_only_seed_packages}`, `candler-core jobs::runtime::tests::e2e::supervision_gates_e2e::b36_supervisor_sigkill_nothing_left`. The header's listing command becomes `cargo nextest list -p candler-core -p candler --lib --test it --run-ignored only -E '<filter>' --message-format oneline`.
2. The `# filter:` line of the same file and the serial override in `.config/nextest.toml` (identical text): add `| test(/^isolation::gateway::tests::e2e::/) | test(/^jobs::runtime::tests::e2e::/) | test(/^isolation::image::tests::e2e::/)` to the `^guard_container_e2e::` alternative. Without it these guards run in parallel and race on the image builds (the failed first run above).
3. `.github/workflows/container-e2e.yml`: generate the listing with `--lib --test it`, and run `--run-ignored only` over both binaries.

## Filter and counts

Filter: `test(/gateway_e2e::/) | test(/egress_e2e::/) | test(/supervision_gates_e2e::/) | test(/env_image_e2e::/)`, `cargo nextest list --workspace --run-ignored all`. Base: 9 (from source, as in the map: `gateway_e2e` 4, `egress_e2e` 1, `supervision_gates_e2e` 2 including the re-exec entry, `env_image_e2e` 2), all in `candler-core::it`. Tip: 9, all in the `candler-core` lib; 8 ignored pass on Docker, `supervisor_child` is the empty re-exec entry. No count changes; the whole move is by name only (`guard_container_e2e::X::` becomes `<module>::tests::e2e::X::`).

Gates on the tip: `cargo clippy --workspace --all-targets -- -D warnings` (also with `--target x86_64-unknown-linux-gnu`), `RUSTDOCFLAGS="-D warnings" cargo doc -p candler-core --no-deps`, `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets`, `cargo fmt --check`: all pass.

## Doubts

- **D-B1 (merge with C).** C replaced `process_start` in `supervision_gates_e2e.rs` and `supervision_gates.rs` by `candler_test_std::start::{of, Start}` (their worktree). My moved copies still use `candler_core::supervise::platform::process_start` in `b36` (`known = [(agent_client, process_start(...))]`) and in `gates.rs::alive_since` (non-Linux branch of `marked`). At the merge both become `of(pid)`, `Start` and `of(pid) == *start`; `alive_since` is then `gone` of C's `job_runtime.rs` in a second place, which should be one helper in `candler-test-std`. Git sees rename plus 4-line edits; the resolution is mechanical.
- **D-B2.** `gates.rs` has its own `services()` and `job_spec()` (minimal; `gates_body` ignores the spec). `tests/it/support/job_runtime.rs` (C) has the same two over `run_plan`, which a lib test cannot reach (it uses `candler-test-core`). Two copies of 25 lines until `job_runtime`'s guards move into the lib; then it is one `src/test_support` file.
- **D-B3.** A also did `git mv support/job_store.rs src/test_support/job_store.rs` (same destination); my copy differs by one `use` line (`super::ids::digest_of`).
- **D-B4.** `supervision_gates_e2e` builds a `Runtime` in `gates_body` and reads `rt.store`, `rt.job`, `rt.supervisor`, `rt.docker`. With D-R1 (A) these must stay readable from `jobs::runtime::tests`: `pub(crate)` fields work; fields private to `runner` do not. If A's `Runtime` fields are private to their module, `gates_body` needs an accessor, which is a doubt for A and the coordinator, not something I added.
- **D-B5.** `egress_e2e`'s Bite is an env toggle of the guard's own rig (`EGRESS_RIG_BITE`), as in the original; I kept it and ran red through it.
- **D-B6.** `supervisor_child` finds its own name through `module_path!()`, so it works at the new depth only because the lib's module path is `candler_core::jobs::runtime::tests::e2e::...`; the guard strips the crate name, and the run shows it green.
