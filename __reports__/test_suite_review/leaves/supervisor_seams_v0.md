# Supervisor seams: verdicts (v0)

Base `f8c5d499` (both depth-0 merges present). Searches: colgrep over `crates` (index built on the
worktree) plus `COLGREP_BYPASS=1 rg -n` for exact line lists over `crates` (colgrep's units give
spans, not lines). Rulings that bind: no test-only code, feature or `pub` item in a product crate;
a seam stays only with a product caller or a documented library use; never widen `pub`.

## Verdict table

| Seam | Product callers (src) | Documented library use | Test users | Verdict | Rewrite of the users |
|---|---|---|---|---|---|
| `Supervisor::holds_group` `supervise/mod.rs:138` | none (it forwards to `Guard::holds`, which has product callers: `reap.rs:131`, `sweep.rs:124,156,213`; `Guard::holds` stays) | none | 0 | **delete** | none |
| `Supervisor::with_signaller` `mod.rs:148` + `Signaller` `signal.rs:35` | `with_signaller`: none. `Signaller`: `OsSignaller` impl `signal.rs:58`, built by `Supervisor::new` `mod.rs:124` | `__design__/architecture.md:177` (new platform code goes "through the existing seams (`Signaller`, `Supervisor`, …)") and `:547` ("Delivery sits behind a `Signaller` seam") | 6 files/9 (`with_signaller`), 7/33 (`Signaller`) | `with_signaller`: **delete** (coordinator ruling 1). `Signaller` stays as the crate-internal delivery seam (OsSignaller, the platform-port seam); no re-export, no visibility change here | guards go on real children, see the rewrite table |
| `Supervisor::kill_all` `mod.rs:131` (+ `Guard::signal_all` `signal.rs:411`) | none: job teardown ends children through `Child::stop` / `Supervisor::reap`; `kill_all` has no `src` caller, `signal_all` is called only by `kill_all` | none | 1 file/2 uses (`guard_supervise`: the `KillAll` drop, line 68, and line 194); the 20 `KillAll(&supervisor)` sites use the drop | **delete**; `signal_all` then has no caller: depth 2 (it is in `signal.rs`, the sibling's file) | `KillAll` becomes test-local: it holds the pgids the test spawned (or reads its own records dir) and calls `rustix::process::kill_process_group`, as `guard_supervise.rs:933` and `support/job_runtime.rs:104,139` already do |
| `DockerCli::destroyer_for_tests` `docker.rs:559` | none; the product constructor is `ContainerGuard::over_docker` `guard.rs:184` (`session.rs:143` recovery, `orchestrate/session.rs:686`) via crate-private `destroyer()` `docker.rs:548` | none: `docker.rs:7` and `guard.rs:20` state the invariant that only the container guard holds a destroy half; a `pub` constructor would break it | 7 files/8 (`guard_cli_e2e:294` and 6 `guard_container_e2e` files), all `AllowlistDriver::new(cli.destroyer_for_tests())` | **delete** | the allowlist wraps a test-local `DestroyDriver` that runs `docker container stop/rm` and `network rm` as real processes (the e2e files already shell out to docker); `AllowlistDriver` lives in `candler-test-core/src/fakes/docker.rs` |
| `DockerControlRunner::run_in` `controls.rs:605` | none: the product path is `run_control` (`:575`, via `ControlRunner::run`), which removes its work dir | none | 1 test user: `guard_trace_context_start.rs:63` (Docker-ignored guard). The other `run_in(` matches are `World::run_in` in `env_image_e2e.rs` (an unrelated test helper) | **unresolved, kept as is** (ruling 4: the guard cannot be rewritten through a real run without widening) | see below |
| `GatewayHandle::secret_hex` `model.rs:531` | none | none | 1/1: `gateway_e2e.rs:792` | **delete** | see spec defect below |

## Coordinator rulings applied

1. `with_signaller`: delete. `architecture.md:547` stated the seam's reason as testing, and no product caller or recording/remote feature exists. `Signaller` stays crate-internal for `OsSignaller` and the platform port (`architecture.md:177`); depth 2 makes `supervise::signal` `pub(crate)`. Line 547 now says what is, and the file inventory is 20.
2. `kill_all`: delete. One group-kill cleanup, `support/process.rs::KillGroups`, reads the records dir of the supervisor the test made, re-verifies each record by start time, refuses pgid <= 1 and the test's own group, and kills only those groups. It folds `guard_supervise::KillAll`/`KillPids` and the `job_runtime` helpers (`KillPids` moved there). `platform_inventory.toml` lost the `supervise/mod.rs` entry.
3. `destroyer_for_tests`: delete. Per file, see the docker table.
4. `run_in`: not deleted (see Unresolved).
5. `secret_hex`: delete. Spec defect recorded below.
6. `holds_group`: delete.

### Guards rewritten on real children (no `Signaller`, no `Recording`)

Each stub or child traps `TERM` and appends `TERM` to a log, then the test reads the log. `await_trap` waits for a `<log>.ready` file through `candler_test_std::wait` (an event, no elapsed time).

| Guard | Now observes | Mutation seen red |
|---|---|---|
| `guard_supervise::the_ladder_signals_exactly_the_group_it_spawned` | asked/late children log `TERM, TERM` and end with `Signal(9)`; natural exit logs nothing; a bystander group leader is alive and its log empty | M3 |
| `guard_supervise::reap_signals_nothing_for_a_record_it_cannot_verify` | forged start and a group the process does not lead, forged against live trapping children: logs empty, refusal in the report; positive control reaps a good record and sees `TERM, TERM` and `Gone` | M2 |
| `guard_supervise::reap_refuses_a_record_whose_group_the_process_does_not_lead` | forged record on a live bystander in the test's own group: report is `GroupMismatch`, bystander alive. No group of that number exists to signal, so the report is the observable; the old "no call recorded" Oracle is not reproducible with real processes | M1 |
| `guard_container_guard::b14_hook_error_logged_ladder_continues` | trapping child logs `TERM, TERM` and ends with `Signal(9)` after a failing hook | M3 |
| `guard_container_stop::stop_asks_the_daemon_and_falls_back_to_the_client` | the client stub logs the `TERM` it catches on the rows that fall back to the client, nothing on the rows that do not (deadline raised to 1500 ms: it bounds the behaviour, nothing syncs on it) | M6 |
| `guard_protocol_client::every_failure_path_of_an_evaluator_is_accounted_for`, `a_deadline_beats_an_answer_that_is_already_waiting` | each stub (all 7 got a `TERM` trap) logs to `signals` in its cwd; non-empty exactly when the row stops; absent for the deadline-wins row | M4, M6 |
| `guard_engine::dependencies_and_applies_to_decide_what_is_sent` | no `process.stop_step` other than `sweep` is reported | M7 |
| `guard_job_runtime::b32_sigterm_seals_killed` | both children caught `TERM` twice, i.e. they went through the ladder, and are gone. The old "no signal went to a group the body did not spawn" Oracle is unobservable with real signals and is dropped | M5 (red by a 60 s hang on a child that is never stopped) |

Mutations (transient, reverted by `git checkout`): M1 `reap.rs` `GroupMismatch` branch made unreachable; M2 `platform.rs::alive` ignores the start time; M3 `stop.rs::terminate` sends KILL instead of TERM; M4 `evaluation/client/session.rs::settle` does not request a stop after the grace; M5 `support/job_runtime.rs` drops the children instead of `child.stop()`; M6 `stop.rs::signal_of` maps `Term` to KILL; M7 `settle` requests a stop at once. M3 reported `FAIL + LEAK` on the ladder guard (the killed child's `sleep` grandchild), which is the mutation's own residue. `guard_container_stop` is not red under M3 (its rows go through `signal_of`, not `terminate`) but is under M6.

### Docker: per file path taken

| File | Path |
|---|---|
| `candler-core/tests/it/guard_container_e2e/container_stop_e2e.rs` | product guard: `ContainerGuard::over_docker`; the whole file guards the product's destroy, so the allowlist is dropped (a test only reaches containers carrying its own `candler.job` label) |
| `.../supervision_gates_e2e.rs` recovery (`:365`) | product guard: `recover_job_dir_with(&dir, ContainerGuard::over_docker)` |
| `.../supervision_gates_e2e.rs` rig cleanup (`:118`) | stand-in `candler_test_core::fakes::docker::CleanupDestroyer` under `AllowlistDriver` |
| `.../container_run_e2e.rs`, `gateway_e2e.rs`, `create_e2e.rs`, `mcp_tools_e2e.rs` | stand-in `CleanupDestroyer` (they clean what they created; the destroy under test is the guard's decisions, not the docker verbs) |
| `candler/tests/it/guard_cli_e2e.rs::destroy_made` | stand-in `CleanupDestroyer` |

`CleanupDestroyer` lives once in `candler-test-core/src/fakes/docker.rs` and runs `docker container stop/rm` and `network rm` as real processes. None of the 7 docker e2e guards was run (see Unverified).

### Unresolved: `run_in`

`guard_trace_context_start` drives `ControlWorld` with script `c2` and reads `trace.jsonl` and the gateway stream from the work dir. The public `ControlRunner::run` returns only `Measures` and removes its work dir; the `graded_trace_e2e` rig uses model `g1` with real harness images in the `candler` crate. Rewriting through a real run would need another script and image set, not a mechanical change, and the only alternative is widening `pub`. `run_in` and its `cfg(any(test, feature))` gate stay: the B1/B3 gate is not met for it. The coordinator rules at depth 2.

## Risks and spec defects to rule on

- **`secret_hex` (spec defect in R04, accepted by the coordinator).** R04 says "the guard reads the secret where the product
  writes it". The product writes the secret nowhere: `GatewayHandle::secret` is read from
  `/dev/urandom` in `new` (`model.rs:470`), used only by `run_tag` (`:518`) and redacted in `Debug`
  (`:451`). The e2e scan for it in agent files and logs is true by construction. The invariant it
  states ("an agent that does not hold the secret cannot name another run's tag", `model.rs:511`)
  is better scanned with a public value: the `run_tag` of a run key the agent was not given must
  appear in no haystack. Proposed rewrite: scan for that foreign tag through `assert_clean`, so the
  Oracle becomes a derived value rather than the secret itself. The Docker guard cannot be seen red
  here unless the daemon is free (`docker info` answers: client 29.9.2); a mutation would be a
  gateway that logs a tag of a run it was not asked for. Done: `gateway_e2e` scans for
  `run_tag(&run_key(77))`, a run the agent was not given; the guard was not run (Unverified).
- **`run_in` (reach, now unresolved above).** The only public path, `ControlRunner::run`, returns `Measures` and removes
  its work dir, so the guard cannot read the stored trace through it. The proposed rewrite drives
  the production run loop, the way `guard_cli_e2e::graded_trace_e2e` does (real `candler` run
  against the fake model, trace read from the job's store), and reads the stored trace and the
  gateway stream from there. I have not checked that the script `c2` can be driven through that rig.
  If it cannot, I stop at this guard and report it BLOCKED rather than widen `pub`.
- `kill_all` removes the only unix API use in `supervise/mod.rs` (`rustix::process::Signal::KILL`
  at `:132`), so the `[[file]]` of `crates/candler-core/src/supervise/mod.rs` leaves
  `platform_inventory.toml` (`:30-33`), and the "21 files" count in `architecture.md` follows.
  `README.md:21-26` and `Cargo.toml:12-15` list `kill_all`/`holds_group`; I update both lines.
- `DockerDestroyer`'s own code is reached by `container_stop_e2e` and the recovery e2e through
  `over_docker`; the other e2e guards clean up through the stand-in.

## Depth-2 list

- `Guard::signal_all` (`signal.rs:411`): no caller since `kill_all` went; delete with the sibling leaf.
- `supervise::signal` is `pub` under the `test-support` feature (`mod.rs:33-36`); depth 2 makes it `pub(crate)` and deletes the feature, its `Cargo.toml` comment and the README line.
- `Supervisor::guard()` is `pub` and used by tests (`container_stop_e2e` signals through it): rule at depth 2.
- `DockerControlRunner::run_in` (`controls.rs:604`, `cfg(any(test, feature))`) and its one guard.
- `jobs::runtime::session::recover_job_dir_with`: takes a guard-building closure so that tests can inject one; with `over_docker` as its only caller in this tree, its product caller is `recover_job_dir`; check the closure parameter at depth 2.
- The B3 lines in `signal.rs:289-391` and `sweep.rs:86` are the sibling leaf's.

## Searches (raw)

`COLGREP_BYPASS=1 rg -n` over `crates`; the cli test names `kill_all_*` / `b40_kill_all…` /
`b41_kill_all…` are not users of `Supervisor::kill_all` and are left out of each count.

- `holds_group`: `candler-core/Cargo.toml:13`, `candler-core/README.md:24`,
  `src/supervise/mod.rs:138`. Test users: 0. Second shape (semantic only, "test asks whether the
  supervisor table still holds a process group"): `mod.rs:135-140`, `signal.rs:402-406`
  (`Guard::holds`, product callers above), no test.
- `with_signaller`: `Cargo.toml:12`, `README.md:23`, `src/supervise/mod.rs:148`,
  `tests/it/guard_container_stop.rs:107`, `guard_engine.rs:134`, `guard_protocol_client.rs:84`,
  `guard_container_guard.rs:625`, `guard_supervise.rs:697,840,874,1425`, `support/job_runtime.rs:293`
  (6 files, 9 uses).
- `Signaller\b`: 7 test files (`guard_signal`, `guard_container_guard`, `guard_protocol_client`,
  `guard_container_stop`, `guard_engine`, `guard_supervise`, `support/job_runtime`), 33 uses;
  `src`: `mod.rs:18,19,124,148`, `signal.rs:10,33,35,56,58,250,277`, `README.md:23`.
- `kill_all\b`: `README.md:24`, `src/supervise/mod.rs:131`, `src/supervise/stop.rs:866` (a comment),
  `Cargo.toml:13`, `tests/it/guard_supervise.rs:68,194`, `tests/vectors/platform_inventory.toml:32,33`.
  `signal_all`: `mod.rs:132`, `signal.rs:411`.
- `destroyer_for_tests`: `src/isolation/docker.rs:559`; tests `crates/candler/tests/it/guard_cli_e2e.rs:294`,
  `guard_container_e2e/{mcp_tools_e2e:354, container_stop_e2e:65, gateway_e2e:112,
  container_run_e2e:122, supervision_gates_e2e:118,365, create_e2e:137}.rs` (7 files, 8 uses).
- `secret_hex`: `src/isolation/model.rs:531`; `tests/it/guard_container_e2e/gateway_e2e.rs:792`.
- `run_in(`: `src/jobs/orchestrate/controls.rs:605`; `tests/it/guard_trace_context_start.rs:63`;
  `guard_container_e2e/env_image_e2e.rs:234,267,321,330,332` (`World::run_in`, unrelated).

### B3 (a): pattern `[Ff]or tests only|for a test|so that a test|Tests use it|for tests\b|_for_tests` over the product `src` set

colgrep (`limit: null`) over the six `src` dirs, units: `docker.rs:555-561` (`destroyer_for_tests`),
`signal.rs:298-306` (`with_verifier`), `:308-316` (`with_inspector`), `:390-400` (`seed_unchecked`),
`:289-296` (`with_identity`), `sweep.rs:85-92` (`with_listing`), `supervise/mod.rs:142-147`
(`with_signaller`), `:128-133` (`kill_all`), `evaluation/client/deadline.rs:1-9` (the clock).
`rg` over `crates/*/src`, by line: `supervise/mod.rs:128,143`; `signal.rs:289,298,300,310,390,391`;
`sweep.rs:86`; `evaluation/client/deadline.rs:3`; `isolation/docker.rs:559`. Two more lines match
in `candler-test-std/src/lib.rs:1` and `candler-test-core/src/{fakes/docker.rs:1,fakes/events.rs:1,lib.rs:8}`
(test crates, not the product set).

Rows of this leaf: `destroyer_for_tests`, `kill_all`, `with_signaller`. The `signal.rs` and
`sweep.rs` hits are the sibling leaf's. `deadline.rs:3` is `deadline::Clock`: a documented library
seam with product callers, kept, outside this leaf. `holds_group`, `secret_hex` and `run_in` do not
match the pattern; they are in B1.

B3 (b), semantic only "seam that exists only so a test can replace behaviour", limit 25 over
`candler-core/src` and `candler/src`: 25 units, none new (`#[cfg(test)]` module headers, impl
blocks of ordinary types); the seams above do not rank, which is the reason B3 (a) is the check.

### B1 lines in my files (`feature = "test-support"` and `cfg(any(test`)

`supervise/mod.rs:17,35,37,130,136,145`; `docker.rs:557`; `model.rs:529`; `controls.rs:604`.
(`signal.rs` and `sweep.rs` lines belong to the sibling leaf.)

## Commit scope

The cog hook rejected scope `supervisor`; Step 2 is committed with scope `orchestrator`, as
instructed. No scope was added.

## Tip checks (after the rewrite)

- `COLGREP_BYPASS=1 rg -n 'holds_group|kill_all\b|with_signaller|destroyer_for_tests|secret_hex' crates __design__`: 0 hits after the comment in `stop.rs:866` was reworded (it was the only hit). Second shape: colgrep "supervisor forcibly kills every process group it holds": no unit but `Child::stop` and `Supervisor::reap`.
- B3 pattern over `crates/*/src`: hits are `signal.rs:289,298,300,310,390,391` and `sweep.rs:86` (sibling leaf), `evaluation/client/deadline.rs:3` (`Clock`, kept, product callers), and doc lines of the test crates (not the product set). None is a row of this leaf.
- B1 over my files: `supervise/mod.rs:33,35` (the `signal` module pair, depth 2) and `controls.rs:604` (`run_in`, unresolved). `docker.rs` and `model.rs` have none.
- Gates run: nextest filter 55/55 green; `cargo clippy -p candler-core -p candler --all-targets -- -D warnings` clean; `cargo check --workspace --all-targets` and `--target x86_64-unknown-linux-gnu` compile.

## S2/S3 probe: the paused clock for the spawn deadline

Probe branch `probe/interlude-s3` (off this branch, deleted, never merged). tokio `test-util` as a
dev-dependency of `candler-core`; a variant of `the_deadline_counts_from_the_spawn` on
`#[tokio::test(flavor = "current_thread", start_paused = true)]` that advances the clock by the
deadline after the spawn, then calls `wait` while the gate is released after the first poll.
The deadline is a `tokio::time::Instant` (`spawn.rs:665`, `stop.rs:45`), so the paused clock does govern it.
Context7 (`/tokio-rs/tokio`): a paused clock auto-advances to the next timer whenever the runtime
has no ready work and parks.

| Run | Result |
|---|---|
| paused variant, `--stress-count 20` | 20/20 green (0.4 s in all) |
| paused variant, spawned without `.deadline(..)` | red (`Exited`) |
| deadline counted late (`sleep_until(at + 1 s)` in `Child::wait`), paused variant | **green** |
| the same mutant, real-clock guard | red (`Exited`, 1.06 s) |

Verdict: the paused clock does not work for this guard. The child is a real process, so the
runtime parks while it waits for the child, the clock auto-advances to the next timer, and the
deadline fires whether it was counted from the spawn or from the wait; the variant sees only a
missing deadline, not the property the guard states. Campaign 2a.1 should not use `start_paused`
here. It should give the supervisor an injectable clock: `Supervisor::with_clock` over a
`deadline::Clock`-style trait (today `deadline::Clock` serves the evaluator client only;
`Supervisor` has no clock seam), read in `spawn` (deadline instant) and in `wait` (`sleep_until`),
so that a test sets "now" at the spawn and reads the verdict without elapsed time. Until then the
real-clock guard (1 s, bounded by `HANG`, no assertion on elapsed time) is the one that bites.
S2 and S3 themselves are unchanged.

## Review fixes

- **Leaks (F1).** `trapping_argv` now loops 2400 times (about two minutes) and ends by itself. `support/process.rs::Bystander` is a trapping child the supervisor did not spawn (in the test's group or a group of its own) that is killed on drop; the ladder guard, B32, the GroupMismatch guard and `guard_protocol_client::check` use it. B32 holds a `KillPids` over the child pids it collects. Evidence: a `panic!` injected right after the spawns in the ladder guard and in B32 leaves no `sleep 0.05` process (`ps` empty after both runs).
- **`KillGroups` (F2).** Also kills a group whose recorded leader is gone when the leader's pid is free (`kill(pid, 0)` fails) and `kill(-pgid, 0)` says the group is populated. Not run red: a leader reaped while its group lives needs a supervisor that outlives a leader it has reaped, which no guard here sets up.
- **Dropped oracles restored (F4), as sensor checks.** B32 has a trapping bystander in the test's group and one in a group of its own, each asserted alive with an empty log; `guard_protocol_client::check` has a trapping neighbour group with the same assertions. No product mutation can reach a bystander whose pid the product never learns, so the sensors were shown red by a test-side `TERM` to the bystander (B32 own group, B32 test's group, every-failure-path neighbour group: each red with "was signalled"/"the neighbour caught [\"TERM\"]"). `reap_refuses_a_record_whose_group_the_process_does_not_lead` keeps its refusal-in-report Oracle (red under M1) and now also asserts its trapping bystander is alive with an empty log; a group observation is impossible there: the record must read `pgid == pid` and name a pid that leads no group, and no group numbered by a non-leader pid exists to be signalled.
- **F3 (accepted).** Dropped rows: `reap_signals_nothing_for_a_record_it_cannot_verify` no longer forges the test's own pid, its own group or pid 1 (unsafe with a real signal); they are guarded at unit level by `decide_register` and `guard_signal::the_table_never_holds_a_number_no_child_leads`. `guard_protocol_client`'s "only the spawned group is signalled" is restored with the neighbour group above.
- **F5.** The ladder guard calls `await_trap` for `late` before its deadline can fire.
- **F6.** `DockerDestroyer` has no public constructor (`DockerCli::destroyer` is `pub(super)`), so `ContainerGuard::new(AllowlistDriver<DockerDestroyer>)` cannot be built from the public API; widening is excluded, so `container_stop_e2e` and the `b36` recovery keep `over_docker`.
- **F7 (what the paused variant changed).** `tokio = { workspace = true, features = ["test-util"] }` added under `[dev-dependencies]` of `candler-core`; the guard's attribute became `#[tokio::test(flavor = "current_thread", start_paused = true)]`; after the spawn it calls `tokio::time::advance(DEADLINE).await` instead of the real-clock `while spawned.elapsed() < DEADLINE` loop; the rest is unchanged.
- **F8.** The `Cargo.toml` feature comment names `supervise::http` again.

## Docker e2e (run, `docker info` 29.9.2)

All through `cargo-shared.sh nextest run --run-ignored only -j1` with the filter of `.config/e2e-guards.txt`, narrowed to the files I rewrote: `container_stop_e2e` 2/2 (`b13_client_killed_container_gone`, `destroy_verifies_by_one_inspect`); `container_run_e2e`, `create_e2e`, `gateway_e2e` (b17, b18, b37, trace_context), `mcp_tools_e2e`, `supervision_gates_e2e::b36_supervisor_sigkill_nothing_left` 10/10; `candler` `guard_cli_e2e` (non-shim) 5/5, including `kill_e2e` which reaches `destroy_made`. Bite of the foreign-tag scan: scanning the agent's own run tag instead of `run_key(77)` turned `b17_canary_absent` red ("the tag of a run the agent was not given leaked: ... agent env"), then restored. Docker ids created by me: none that outlive a test (no new image tag was built; containers, networks and images before and after are identical, compared by id list); nothing was pruned or removed by me.

## Unverified

The seven docker e2e guards were not run before the review fixes; they were run afterwards (see Docker e2e). `.config/e2e-guards.txt` is unchanged: no e2e guard was renamed or removed.
