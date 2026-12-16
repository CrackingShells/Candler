# Depth-1 seam fixes, v0

Fixes of `reviews/seam_depth1_v0.md`. Base `test/test-suite`; commits `8ff38f98` (duplicates and
limits), `e52d2749` (sleeps), `49b0185e` (CI config).

1. F1: `guard_supervise` imports `gone`, `all_gone` (with the zombie check) from `support/job_runtime.rs`; its pair is deleted; the four `settle` calls wrap `all_gone` in a closure.
2. S1: the 1.5 s sleep and the watcher thread are gone; the listener is non-blocking and is accepted once after `child.stop().await`.
   Bite: a `call` that connects to the URL's port before it returns `refused: not loopback` ->
   `guard_supervise.rs:667:5: a connection arrived` (three runs, red each time). The loopback table alone catches a missing userinfo check first (`"http://evil.com@127.0.0.1/" should not be loopback`), so the accept is the guard of "no call is made".
   S7: the 3 s sleep is `until("the proxy to resolve rebind.test anew", HANG, ..)`, probing `rebind.test:7003` until the decoy sink's received bytes stop growing (outside any row). Bite `EGRESS_RIG_BITE=pinned` (`valid=3600s`) ->
   `timed out after 60s waiting for the proxy to resolve rebind.test anew`; unbitten: PASS in 17.9 s.
   S8: `time.sleep(6)` is a loop on the first complete line of `/tmp/out.jsonl` (60 s limit, exits early if the run ended). Bite: read the session id with no wait ->
   `json.JSONDecodeError` at `opencode_stop_e2e.rs:169` (empty file); unbitten: PASS in 1.6 s.
3. `guard_engine`: the unbounded `while !marks.exists()` is `until(.., HANG, ..)` in `spawn_blocking`. No Bite run (a wait limit; the oracle is untouched).
4. F6: `Tree` and `read_tree` moved once into `support/job_runtime.rs`; `guard_supervise` and `guard_job_runtime` (b33) use them.
5. F12: `guard_session` uses `Graced::session(true).with_grace(..)`.
6. F11: `Rig::new()` has no parameter and no `run.delay` branch; 46 callers updated. One caller did not pass 0 (see below).
7. `nextest.toml` group and the `# filter:` line of `e2e-guards.txt` now read `test(/^guard_container_e2e::/) | (test(/^guard_cli_e2e::/) & !test(/^guard_cli_e2e::shim_refusals::/))`; `nextest show-config test-groups` lists the two shim tests under `@global`. The header names `nextest.toml`. The Gates step runs `grep -qF "filter = \"$filter\"" .config/nextest.toml`. The ignored-only list is unchanged (only `b09_host_uid_sealable` differs on a Mac).
8. `GONE_LIMIT` is removed (`HANG`); `session_rig.rs` trace wait uses `HANG`.
9. `until` in `guard_cli_observe` and `guard_cli_surface`; `ids::request` in `guard_cli` and `guard_cli_surface`.

## Deviation

Item 6 said all callers pass 0. `guard_job_orchestrate::b34_cap_stops_live_runs_only` passed 30 (the fake `run` sleeps 30 s so two runs stay live). It now writes `run.release` naming a gate that is never released, in the test itself: the run is held until the job stops it, with no fixed time. The guard passes.

## Left (campaign 2, as told)

S2-S6, S9, the local wait loops beside `until`, `wait_ready` twins, `CELL_HEX` copies, `tls_upstream.py /slow`, `engine_pool.py` stamps, the 30-180 s local constants.
