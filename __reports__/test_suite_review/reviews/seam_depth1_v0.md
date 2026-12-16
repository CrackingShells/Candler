# Seam review, depth 1, v0

Scope: `git diff e5bdc7c7..test/test-suite -- crates python assets .config .github` (known_truth_layers,
session_timing, stop_timing, e2e_tier). Read-only, no build, no test run. Searches by `git grep`
(the colgrep tool was not needed for exact names).

Verdict: FIX FIRST, small. One campaign gate fails on a second copy (F1); the timing gate
(README Success Gates, 3rd bullet) is not met as worded (11 synchronisation hits, 4 of them cheap
to remove, F2-F5). Everything else is minor or campaign 2.

## Q1 Duplicates and dead code

- F1 (blocking, gate "no second copy") `gone` and `all_gone` exist twice.
  `tests/it/guard_supervise.rs:961` `gone` and `:972` `all_gone` (a closure) against
  `tests/it/support/job_runtime.rs:181` `gone` and `:236` `all_gone` (a bool). The supervise copy lacks the
  zombie check of the support copy (`is_zombie`, job_runtime.rs:186), so the two answer differently for the
  same process. `all_gone` is a name in the foundation's inventory (`until` row) and R02 names both copies.
  Fix: guard_supervise imports `support::job_runtime::{gone, all_gone}` and wraps
  `let starts = ..; move || all_gone(&starts)`; delete the local pair.
- F6 (minor) `guard_job_runtime.rs:272-290` is a second copy of `guard_supervise.rs:938-958` `read_tree`
  (poll the pidfile for `ready`, then `leader`/`group`/`detached` by `pid_of`). Both files are stop_timing's.
  Move `Tree` and `read_tree` to `support/job_runtime.rs`.
- F7 (minor) local wait loops that still sit beside `until` (73 of the 75 hang-deadline hits below are such
  loops). Only the async ones have a reason (`until` blocks: `guard_supervise.rs:225 settle` is the adapter,
  and it is private to one file; the hand async loops are `guard_job_runtime.rs:272`, `guard_supervise.rs:939`,
  `guard_engine.rs:1117`, `support/session_rig.rs:507`). The sync ones have none:
  `container_stop_e2e.rs:224`, `create_e2e.rs:483`, `egress_e2e.rs:516,851`, `gateway_e2e.rs:268,310,510,961`,
  `supervision_gates_e2e.rs:226,312,397`, `support/supervision_gates.rs:108`, `guard_evaluate_job.rs:322`,
  `support/job_evaluate.rs:314 wait_exit`, `guard_job_runtime.rs:166`, `guard_supervise.rs:549`,
  `guard_job_orchestrate.rs:201`, candler `guard_cli_evaluate.rs:485,1192`, `guard_cli_kill_live.rs:242,306,452`.
  The e2e ones are e2e_tier's files (the leaf did not claim them); the stop_timing report listed the rest as left.
  Campaign 2: one async `settle` next to `until` (support, not testkit: testkit is std only) and move these.
  Two spellings of `until` itself: `guard_cli_observe.rs:955-960` and `guard_cli_surface.rs:844` are
  `assert!(poll(..), "msg")`, which the foundation fix round turned into `until` elsewhere.
- F8 (minor) cross-crate twin: `guard_container_e2e/supervision_gates_e2e.rs:225 wait_ready` and
  `candler/tests/it/guard_cli_kill_live.rs:305 wait_ready` (same shape: read `ready`, `try_wait`, hang limit).
- F9 (minor) three copies of `format!("{CELL_HEX}-r1-a{n}").parse()`: `gateway_e2e.rs:230`,
  `support/supervision_gates.rs:43`, `egress_e2e.rs:491`. The foundation kept two on purpose; `CELL_HEX` lives in
  `support/gateway.rs:26`, so one `gateway::run_key(attempt)` removes all three.
- F10 (minor) `ids::request` has two hand-written bodies left in the `candler` crate:
  `guard_cli.rs:59` and `guard_cli_surface.rs:383` (`format!("01926b3a-7c3e-7a1b-8c4d-{:012x}", n + 1)`), and the
  two `seed` functions around them are twins. Depth-0 leftovers, CLI surface = campaign 2.
- F11 (minor, dead code) `Rig::new(delay_s)` in `support/job_orchestrate.rs:~596`: all 22 callers pass `0`, so the
  parameter and its `run.delay` branch are dead. stop_timing recorded it as "left for the next campaign";
  the depth-0 seam review asked for removal once unused, and it is unused now. The `.delay` verb of fake-docker
  stays live for `guard_image.rs:92` (`build.delay`).
- F12 (minor) `guard_session.rs:1273` builds `Graced { grace: Some(..), ..Graced::session(true) }` where
  `Graced::with_grace` (support/driver.rs:63, added for stop_timing) exists. One line.
- F13 (campaign 2, dead stub) `fixtures/gateway/tls_upstream.py:96-98` serves `/slow` (`time.sleep(3)`); no test
  calls it (it was already unused at e5bdc7c7). `engine_pool.py:31` writes `time.monotonic()` stamps that no reader
  uses any more (`guard_engine.rs:725 marks` keeps only `start|end`), README row 19 still documents them.
- No other leftovers found: `Until::After`, `last_at`, `FAKE_DELAY_SECS`, `power.toml`/`make_power`, `rand_chacha`,
  `parity_e2e`/`egress_proxy_e2e`/`version_probe_e2e` have no remaining reference outside `__roadmap__`/`__reports__`.
  The known_truth builders (`testing/analysis.rs`) sit on `testing::manifest` and `ids::digest_of`; no parallel
  `Spec`, `manifest(spec)` or `record` remains in `guard_analysis_report.rs` (a 12-line wrapper over `analysis::record`)
  or candler `guard_analyze.rs`.
- Release mechanisms do not overlap: `Until::Release` / `fake-docker <verb>.release` / `Rig::release` is the
  host-level fake docker client (core tests, no daemon); `FAKE_DIR/release` in `assets/docker/fakemodel/fakemodel.py`
  is the in-container fake model (real Docker, i8 only: `i8_e2e.rs:454` is the only writer, and the only user of
  model `c3`). `session_rig`'s STUB has its own `wait_eof` and trace-marker canceller (`execute_controlled`), a third
  event gate but at the harness-stdin layer; it does not duplicate either. Asymmetry worth a line: the fake-docker
  gate now has a 120 s ceiling, `fakemodel.py wait_for_file` (`release` and `done`) has none (minor; the container is
  destroyed by the guard's cleanup).

## Q2 Replaced helper names (campaign gate)

| Name (foundation list) | Tip |
|---|---|
| `wait_for`, `until_ready` | no definition left (only `wait_ready`, `wait_file`, `wait_for_container`, `wait_exit`: local loops, F7) |
| `all_gone` | TWO copies (F1), with `gone` |
| `digest`, `digest_text`, `digest_of`, `job_id`, `request`, `run_key`, `cid` | core guards: none left. Left on purpose / other: `gateway_e2e.rs:230` and `supervision_gates.rs:43` `run_key` (F9); schemas tests keep their own `digest_text`/`digest` (core's `testing` cannot be a dev-dependency of schemas); content hashes (`guard_import_mini.rs:2245`, `guard_declared_inputs.rs:530`, `support/job_evaluate.rs:56`, `guard_seams.rs:308`) are not id builders. Request-id bodies: candler `guard_cli.rs:59`, `guard_cli_surface.rs:383` (F10) |
| `Silent`, `Recorder` | none in tests. The `Recorder`s of `gateway_e2e.rs:62`, `egress_e2e.rs:195`, `guard_reference_pin.rs:341` implement `ChildRecorder`/`ImageService`, not `EventSink` |
| `manifest`, `store::sealed/unsealed`, `mini_copy`, `evaluator_env`, `facts` | one copy each; the hand `RunWriter::create` sites left are the ones the foundation ruled out |
| `Graced` / `WiringDriver` | one `Graced`; `guard_session.rs:1273` uses the struct instead of `with_grace` (F12) |

## Q3 Timing hits (`sleep(`, `elapsed()`, `Instant::now`, `time.sleep`, `time.monotonic`)

Search: `git grep -nE 'sleep\(|elapsed\(\)|Instant::now|time\.sleep|time\.monotonic'` limited to
`crates/*/tests/**` and `python/candler-evaluator/tests/**`: 109 hits in 27 files; the Python tests have none.
Kinds: HD hang deadline (the loop's only timing is its limit), PI product input, SB stub script's own behaviour,
DG diagnostic print with no assertion, SY oracle or synchronisation (a finding).

| Kind | Hits |
|---|---:|
| HD hang deadline | 75 (73 are hand-rolled wait loops, F7; 2 are the Python rendezvous limit) |
| SB stub behaviour | 13 |
| PI product input | 6 |
| DG diagnostic print | 4 |
| SY oracle / synchronisation | 11 |

### SY: findings (11 regex hits, plus one the regex cannot see)

| # | file:line | What it does | Sev. / fix |
|---|---|---|---|
| S1 | guard_supervise.rs:649 (`sleep(1500ms)` in the watcher thread) | proves "a refused URL is not called" by waiting 1.5 s before one `accept`. The accept after `child.stop().await` (line 666) already sees any queued connection | minor, cheap: drop the sleep, accept after the stop. Saves 1.5 s |
| S2 | guard_supervise.rs:127 (`sleep(30ms)`) | spaces the child's start 30 ms after the test's own (three 10 ms ticks) so the start times differ | minor; documented in the test; an injected start time would remove it (campaign 2) |
| S3 | guard_supervise.rs:1272,1273,1274 (`Instant::now`, `elapsed`, `sleep(20ms)`) | wall-waits 1 s so the product's real deadline (`supervise/spawn.rs:665`) has passed. Bounds no elapsed time, but is a wait for the clock | campaign 2: needs an injectable clock in `Child`; the leaf argued it |
| S4 | guard_engine.rs:810 (`sleep(25ms)`) | a sampler of the slot files while the grading runs; the `most >= 1` oracle depends on the 25 ms cadence against the 1 s dwell (`hold_s`) | campaign 2 (read the slot files from inside the stub's rendezvous instead) |
| S5 | guard_protocol_client.rs:283,284 (`sleep(100ms)`, `std::thread::sleep(1200ms)`) | blocks the only runtime thread so a 400 ms deadline passes before the 300 ms stub answer is read; the order is wall-clock (stub `ready.sh` sleeps 0.3 s) | campaign 2 (R01 kept "protocol_client deadlines") |
| S6 | guard_container_e2e/create_e2e.rs:569 (`sleep(20ms)`) | sampler that lists containers every 20 ms to allow-list ids; a container created and removed between samples is missed and `seen.len() == 2` goes red | minor (e2e); campaign 2 |
| S7 | guard_container_e2e/egress_e2e.rs:1047 (`sleep(3s)`) | waits for the DNS rebind to take effect after flipping `dns/map` | minor: poll the resolver for the new answer with `until` |
| S8 | guard_container_e2e/opencode_stop_e2e.rs:113 (`time.sleep(6)` in the in-container script) | waits for OpenCode to create the session before reading `sessionID` | minor: read the first line of `/tmp/out.jsonl` with a loop and a limit |
| S9 | (no regex hit) guard_session.rs:1103-1112 | `yielded >= floor`: compares `session.yielded_at_ms` with a difference of two stub clock readings. An ordering fact by construction, but it is the PR 90 shape (two durations from different instants) and AGENTS.md:76 reads "no test asserts on elapsed time" | campaign 2, or state the exception in AGENTS.md |

### Other classes (complete list by file; every hit is counted in the table above)

HD (75): fixtures/engine/kinds/engine_pool.py:48,54 (rendezvous limit 60 s). Hand loops with `HANG` or a local limit:
container_stop_e2e.rs:224,230,231; create_e2e.rs:483,485,486; egress_e2e.rs:516,519,522,851,852 (851 ends silently at
60 s, rows then fail);
gateway_e2e.rs:268,272,275,310,315,318,510,512,513,961,964,967; supervision_gates_e2e.rs:226,233,237,312,315,319,397,403,407;
guard_evaluate_job.rs:322,334,335; guard_job_orchestrate.rs:201 (bounded by the job ending);
guard_job_runtime.rs:166,171,176,272,278,279; guard_supervise.rs:197,549,553,939,954,955;
guard_engine.rs:1118 (NO deadline: if the evaluator never starts, `join!` waits forever and the default profile has no
`terminate-after`; add a limit); support/job_evaluate.rs:315,320,323; support/session_rig.rs:507,515,518 (20 s, below the
30 s rule); support/supervision_gates.rs:108,111,114; candler guard_cli_evaluate.rs:485,491,494,1192,1198,1201;
guard_cli_kill_live.rs:242,247,248,306,313,318,452,462,463.

SB (13): engine_pool.py:31,37,47,56; tls_upstream.py:97; gateway_e2e.rs:819 (listener thread poll);
opencode_stop_e2e.rs:115 (the 300 s decoy); guard_container_record.rs:1311 (`stub.py` sleeps 30 s); guard_job_store.rs:160
(`HOLD_FOR` dwell of a holder); guard_session.rs:1272 (`rig::sleep(30.0)`); support/session_rig.rs:45 (trace stamp),
:57 (stub `sleep` step), :127 (the builder `pub fn sleep`).
Shell fixtures outside the regex, all stub behaviour: client/late.sh `sleep 0.9`, ready.sh `sleep 0.3`, hang.sh and
cancel.sh `sleep 10`, supervise/tree.sh `sleep 60`/`0.05`, docker/fake-docker `.delay` and the release loop, candler
support/cli_run.rs:140 `sleep 1`.

PI (6): guard_protocol_client.rs:134 (`cancel_after_ms` row); the recorded command text `time.sleep(30)` in
candler-harness-claude-code/tests/fixtures/PROVENANCE.toml:253, README.md:55, candler-harness-opencode/tests/fixtures/
PROVENANCE.toml:198, streams/shell_exit_stderr_timeout/export.json:135, stdout.jsonl:6.

DG (4): egress_e2e.rs:452,1101 and candler agent_config_e2e.rs:278,412 (wall time printed with `eprintln!`, never asserted).

Not tests but the one implementation of the wait: candler-testkit/src/lib.rs:141-149 (`poll`) and
candler-core/src/testing/template.rs:165-170 (a 180 s lock wait with `thread::sleep(100ms)`, hang deadline; core cannot
use testkit as a normal dependency, so a second loop is defensible, say so in its doc).

## Q4 Seams

- session_timing x stop_timing: `rig::run`/`run_controlled`/`execute_controlled` now take `Option<(JobCause, &str)>` /
  `(JobCause, String, PathBuf)`. All callers agree: `guard_session.rs:1029` passes the marker, `guard_controls.rs:513,527`,
  `guard_session` and `guard_container_record.rs:1320` (`guard_container_record` via `execute_controlled`) pass `None`. Holds.
- `HANG` is not used consistently. Core guards of stop_timing (supervise, wiring, container_record, job_runtime) use it;
  everything else spells its own limit: `guard_evaluate_job` 30/60/120/180 s, `guard_engine` 120 s, `guard_cli_evaluate`
  `JOB_LIMIT` 120 s, `guard_cli_surface` `JOB_LIMIT` 90 s, `guard_cli_run`/`observe`/`registry`/`seam` 60/90/120 s,
  e2e `PATIENCE` 30, `READY_LIMIT` 120 and 60, `KILL_LIMIT` 120, `SWEEP_LIMIT` 90, `BODY_LIMIT` 5 min, and two limits
  below the 30 s floor: `supervision_gates_e2e.rs:51 GONE_LIMIT` 15 s and `session_rig.rs:515` 20 s. No candler-crate guard
  imports `HANG`. (minor; the 15 s and 20 s limits contradict `until`'s own doc and AGENTS.md:78.)
- e2e_tier groups. `.config/nextest.toml:20` selects `test(/^guard_cli_e2e::/)`, which also captures two non-ignored,
  fake-docker tests of `candler/tests/it/guard_cli_e2e.rs:598 mod shim_refusals`
  (`the_shim_refuses_a_destroy_of_an_id_outside_the_allowlist`, `the_shim_with_no_allowlist_refuses_every_destroy`):
  in the default run they join the serial group and its 720 s ceiling. Harmless in cost (two fast tests) but it is a group
  that captures a guard outside the e2e tier. Fix: filter on `kill_e2e|i8_e2e|graded_trace_e2e|agent_config_e2e` or move the
  shim tests out of the `guard_cli_e2e` namespace. The re-exec entry `supervisor_child`
  (`supervision_gates_e2e.rs:60`) is also under `^guard_container_e2e::` but returns at once; same remark.
  No guard outside `guard_container_e2e`/`guard_cli_e2e` is captured.
- F14 (minor) `.config/e2e-guards.txt:3` says the `# filter:` line is "the one place the e2e filter is written", but
  `.config/nextest.toml:20` writes it again and no check ties them. Edit one and the group silently stops matching.
  Same for the `b08_`/`b09_` names on `nextest.toml:15`.
- The Gates step (`ci.yml` "Check the real-Docker guard list") compares `nextest list` output with the file; header lines
  are kept by `grep '^#'`; the `b09` Linux-only line is documented. Reads correct. `container-e2e.yml` and `ci.yml` share
  cache key `workspace`; the e2e job only restores.

## Q5 AGENTS.md section Tests against the tip

No line is false; three are incomplete and one is contradicted by the code.
- :76-78 "No test ... sleeps to synchronise ... A hang deadline (`candler_testkit::until`, at least 30 s)": true of the
  wording, contradicted by S1-S9 and by the two sub-30 s limits (Q4). It does not name `HANG` (the constant every new
  caller should use), nor `poll` (now "act before failing" only, its doc matches: no caller asserts a negative, checked:
  no `!poll` remains outside `guard_container_record.rs:508`, which acts first).
- Missing for a depth-2 reader: one clause for the release-gated fake (`Until::Release`, `Rig::release`, `Graced::with_grace`;
  and the fake model's `release` file for i8), which the depth-0 seam review already suggested.
- :83-84 "A helper that exists twice is a defect": F1, F6, F9, F10 are the standing counter-examples; fix F1 before the
  pull request, since the roadmap gate cites it.
- `candler_core::testing` description in `testing/mod.rs` and the testkit crate description both match the tip.

## Order of fixes
1. F1 (gate). 2. S1, S7, S8 and the `guard_engine.rs:1118` limit (cheap, remove or bound the waits the gate names).
3. F12, F11, F6, F14, the nextest filter: one commit each or one `test(test-suite)` commit.
4. The rest to campaign 2 with S2-S6, S9, F7-F10, F13.
