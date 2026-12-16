# Review: stop_timing v0 (branch test/test-suite-stop)

Verdict: fix first (one guard half is toothless, one anchor is wrong; both small). Everything else merges.
Run: clippy (core, candler, testkit, --all-targets) clean; core filter 53/53 green (13.7 s); guard_ingest 19/19 green.
Not run: pytest, the cfg(linux) guard (this is a Mac).

## Findings

1. BLOCKING guard_engine.rs:741-834 (e2, one-slot half). With peers=1 the rendezvous evaluator
   writes `start` and `end` within microseconds, so `one_at_a_time` cannot go red for a pool that
   lets two requests run (they would have to overlap within that gap). The holder sampling
   (`most <= count`, `most >= 1`, 25 ms poll on a current-thread runtime shared with the engine)
   is also chance: the slot is now held only for the evaluator's start-up. The old 1 s window
   made the one-slot half deterministic. The Guards text ("with one slot ... each request ends
   before the next starts") claims more than the oracle can show, the report admits the order
   does not catch it, and the Bite text lists only the two-slot mutation (cap at 1) and "no slot"
   (holder file), never a pool that admits too many. No bite seen red for "serialises".
   Also `most >= 1` can flake the other way (slot held for ms, sampled every 25 ms).
   Fix: give the one-slot case a dwell the stub owns (the `interval` kind with its own sleep_s is
   a stub pause, allowed) or a `hold` kind released by a gate file the test writes once the
   holder file names the job and the second request is queued; then assert order. Reword
   Guards/Bite to what is seen red.

2. MINOR (flake only under >350 ms spawn latency) guard_supervise.rs `the_deadline_counts_from_the_spawn`:
   `spawned` is taken BEFORE `supervisor.spawn`; the product takes its deadline AFTER
   `command.spawn()` (spawn.rs:665). The test's loop therefore ends spawn-latency earlier than
   the product deadline, and the comment ("so that the deadline cannot fall before it") has the
   direction backwards. The 400 ms gate window then absorbs the latency; a loaded fork/exec
   over ~350 ms turns green into `Exited`. Fix: take `spawned` right after `spawn` returns.
   Then the deadline is past at `wait`'s first poll.
   Declared point 1: Child::wait (stop.rs:772-800) has no await before its biased select, so
   with the anchor fixed the exit is decided on the first poll and any later gate write works.
   400 ms is robust on the bite side (buggy deadline 1 s from the call) but not minimal:
   `tokio::task::yield_now().await` before writing the gate gives the same order with no clock.
   The `while spawned.elapsed() < DEADLINE { sleep 20 ms }` waits on the product's clock, acceptable.

3. MINOR `const HANG: Duration = 60 s` is defined four times in the same `it` binary, with three
   wordings: guard_wiring.rs:25, guard_container_record.rs:64, guard_supervise.rs:209,
   guard_job_runtime.rs:48. The foundation (`candler_testkit`, next to `until`'s "at least 30 s"
   rule) is the one home; later campaigns will copy a fifth. Put it in testkit (or support/mod.rs)
   once. Same shape in guard_container_record.rs:570, 692, 850: "poll record, else cancel and
   panic" written three times; one local helper.

4. MINOR guard_wiring.rs wiring_stop_execs_in_the_container_with_the_observed_id: the Bite says
   "or that targets another container"; only the id mutation was seen red (report section 3).
   Drop the clause or see it red. STOP_GRACE = 2 s bounds the pre-stop `docker exec`; fine, but a
   loaded runner that takes over 2 s for the fake exec reads "exec failed" (comment acknowledges).

5. MINOR guard_ingest.rs:1-5: the module doc was spliced onto one line over 100 columns
   ("... replaced by the next ingest. Streams are written ... the binary is the real one,").
   Rewrap.

6. NOTE guard_supervise.rs doc of `the_deadline_counts_from_the_spawn` and the sweeper guard keep
   "and the leaf" (pre-existing). Nothing added mentions roadmap or plan in source comments.

## Declared points
- Point 1: see finding 2 (robust on the bite side; wrong anchor; not minimal).
- Point 2: `rendezvous` is not a copy of `interval` (it orders by presence, `interval` by clock);
  `interval` stays in use (guard_engine 1074, guard_evaluate_job 370, guard_cli_evaluate 443, 911).
  Home is one (engine_pool.py, README row updated, one toml). No deadlock: a missing peer makes
  the waiter raise after RENDEZVOUS_LIMIT_S = 60 s (>= 30 s); the report's capped-at-1 run shows
  it (62 s). The guard is red only after that 60 s, acceptable for a bite.
- Point 3: the `cfg(linux)` tree guard (guard_job_runtime.rs b33) still guards its fact: if
  the group kill also took the detached process, `sweep_orphans` could not name it
  (`swept ... any(pid == detached)` fails), and "tree gone after the sweep" follows. The removed
  `!poll` was a 200 ms window that proved less. Never run here (Mac); compiles per report.

## Foundation extensions: each once, each used
`Graced::with_grace` (driver.rs:61, via `Scenario::with_grace`, wiring.rs), `Scenario::with_grace`
(wiring rows), `Rig::release` + `AGENT_RELEASE` (container_record x3), `Until::After` removed
(no reference left, `start.delay` unused but `run.delay`/`build.delay` still used elsewhere), fake
docker release ceiling (1200 ticks), `poll` doc, `harness_facts` on `testing::ids::digest_of`.
No dead code, no leftover suite files; `intervals`/`overlap` deleted. No elapsed assertion and no
sleep-as-sync found (the engine watcher's 25 ms sleep is a sampler, see finding 1).
