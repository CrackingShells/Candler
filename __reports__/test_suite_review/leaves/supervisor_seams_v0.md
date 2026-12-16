# Supervisor seams: verdicts (v0)

Base `f8c5d499` (both depth-0 merges present). Searches: colgrep over `crates` (index built on the
worktree) plus `COLGREP_BYPASS=1 rg -n` for exact line lists over `crates` (colgrep's units give
spans, not lines). Rulings that bind: no test-only code, feature or `pub` item in a product crate;
a seam stays only with a product caller or a documented library use; never widen `pub`.

## Verdict table

| Seam | Product callers (src) | Documented library use | Test users | Verdict | Rewrite of the users |
|---|---|---|---|---|---|
| `Supervisor::holds_group` `supervise/mod.rs:138` | none (it forwards to `Guard::holds`, which has product callers: `reap.rs:131`, `sweep.rs:124,156,213`; `Guard::holds` stays) | none | 0 | **delete** | none |
| `Supervisor::with_signaller` `mod.rs:148` + `Signaller` `signal.rs:35` | `with_signaller`: none. `Signaller`: `OsSignaller` impl `signal.rs:58`, built by `Supervisor::new` `mod.rs:124` | `__design__/architecture.md:177` (new platform code goes "through the existing seams (`Signaller`, `Supervisor`, …)") and `:547` ("Delivery sits behind a `Signaller` seam") | 6 files/9 (`with_signaller`), 7/33 (`Signaller`) | **keep, flagged for a ruling** (see below) | drop the gate; re-export `Signaller` from `supervise`; Grit doc |
| `Supervisor::kill_all` `mod.rs:131` (+ `Guard::signal_all` `signal.rs:411`) | none: job teardown ends children through `Child::stop` / `Supervisor::reap`; `kill_all` has no `src` caller, `signal_all` is called only by `kill_all` | none | 1 file/2 uses (`guard_supervise`: the `KillAll` drop, line 68, and line 194); the 20 `KillAll(&supervisor)` sites use the drop | **delete**; `signal_all` then has no caller: depth 2 (it is in `signal.rs`, the sibling's file) | `KillAll` becomes test-local: it holds the pgids the test spawned (or reads its own records dir) and calls `rustix::process::kill_process_group`, as `guard_supervise.rs:933` and `support/job_runtime.rs:104,139` already do |
| `DockerCli::destroyer_for_tests` `docker.rs:559` | none; the product constructor is `ContainerGuard::over_docker` `guard.rs:184` (`session.rs:143` recovery, `orchestrate/session.rs:686`) via crate-private `destroyer()` `docker.rs:548` | none: `docker.rs:7` and `guard.rs:20` state the invariant that only the container guard holds a destroy half; a `pub` constructor would break it | 7 files/8 (`guard_cli_e2e:294` and 6 `guard_container_e2e` files), all `AllowlistDriver::new(cli.destroyer_for_tests())` | **delete** | the allowlist wraps a test-local `DestroyDriver` that runs `docker container stop/rm` and `network rm` as real processes (the e2e files already shell out to docker); `AllowlistDriver` lives in `candler-test-core/src/fakes/docker.rs` |
| `DockerControlRunner::run_in` `controls.rs:605` | none: the product path is `run_control` (`:575`, via `ControlRunner::run`), which removes its work dir | none | 1 test user: `guard_trace_context_start.rs:63` (Docker-ignored guard). The other `run_in(` matches are `World::run_in` in `env_image_e2e.rs` (an unrelated test helper) | **delete** | see risk below |
| `GatewayHandle::secret_hex` `model.rs:531` | none | none | 1/1: `gateway_e2e.rs:792` | **delete** | see spec defect below |

## Keep, flagged: `with_signaller` and `Signaller`

Strict reading of the ruling: `with_signaller` has no product caller and the consumer need is not
stated anywhere except the design's description of the delivery seam, so it would be deleted.
Why I recommend keeping it anyway:

- The design names the `Signaller` seam as the place a non-unix port plugs delivery
  (`architecture.md:177`, `:547`). The trait is product code (`OsSignaller`, `mod.rs:124`); only
  the injection point has no product caller.
- The I22 guards (`the_ladder_signals_exactly_the_group_it_spawned`, `reap_signals_nothing_for_a_record_it_cannot_verify`,
  `reap_refuses_a_record_whose_group_the_process_does_not_lead`, the container ladder, `stop_run`)
  assert the exact signals the guard lets through (`TERM, TERM, KILL`) and that a forged record
  signals nothing. Their failure mode is a real `kill` of a group the test did not spawn. With
  real signals the Oracle cannot observe which signal arrived, and a regression of the very rule
  they guard would signal the nextest runner's own group.

If the ruling is "delete": nine guards are rewritten on real children that log the signals they
receive (a `trap` script) and survive TERM, with the forged-record cases observed as "still alive".
That loses the "nothing was signalled" Oracle for pid-1-like forged records and risks the runner.
I would not do it without your word. If kept, the kept seam carries no `cfg(feature)`, a Grit doc
comment that says who calls it and why, and `pub use signal::Signaller` in `supervise/mod.rs`
(mine); the module's own visibility stays for depth 2.

## Risks and spec defects to rule on

- **`secret_hex` (spec defect in R04).** R04 says "the guard reads the secret where the product
  writes it". The product writes the secret nowhere: `GatewayHandle::secret` is read from
  `/dev/urandom` in `new` (`model.rs:470`), used only by `run_tag` (`:518`) and redacted in `Debug`
  (`:451`). The e2e scan for it in agent files and logs is true by construction. The invariant it
  states ("an agent that does not hold the secret cannot name another run's tag", `model.rs:511`)
  is better scanned with a public value: the `run_tag` of a run key the agent was not given must
  appear in no haystack. Proposed rewrite: scan for that foreign tag through `assert_clean`, so the
  Oracle becomes a derived value rather than the secret itself. The Docker guard cannot be seen red
  here unless the daemon is free (`docker info` answers: client 29.9.2); a mutation would be a
  gateway that logs a tag of a run it was not asked for.
- **`run_in` (reach).** The only public path, `ControlRunner::run`, returns `Measures` and removes
  its work dir, so the guard cannot read the stored trace through it. The proposed rewrite drives
  the production run loop, the way `guard_cli_e2e::graded_trace_e2e` does (real `candler` run
  against the fake model, trace read from the job's store), and reads the stored trace and the
  gateway stream from there. I have not checked that the script `c2` can be driven through that rig.
  If it cannot, I stop at this guard and report it BLOCKED rather than widen `pub`.
- `kill_all` removes the only unix API use in `supervise/mod.rs` (`rustix::process::Signal::KILL`
  at `:132`), so the `[[file]]` of `crates/candler-core/src/supervise/mod.rs` leaves
  `platform_inventory.toml` (`:30-33`), and the "21 files" count in `architecture.md` follows.
  `README.md:21-26` and `Cargo.toml:12-15` list `kill_all`/`holds_group`; I update both lines.
- `DockerDestroyer`'s own code is no longer reached by the e2e guards (they destroy through the
  test-local driver); the real binary's `candler kill` e2e (`guard_cli_e2e::kill_e2e`) and the
  recovery path still reach it.
- Depth 2: `Guard::signal_all` (no caller once `kill_all` goes); `supervise::signal` visibility;
  the `test-support` feature and its README paragraph.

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
