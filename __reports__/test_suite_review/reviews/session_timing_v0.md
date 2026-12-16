# Review: session_timing v0 (branch test/test-suite-session)

Verdict: merge, with three minor items best fixed in the same pass (none blocks).
Clippy (-D warnings, all targets): clean. Filter: 27 passed, slowest 2.46 s (controls_recorded_on_the_session_run), then a_refused_hook_log_is_not_archived 2.46 s, session_hooks_leave_the_run_as_it_is 2.23 s, session_close_wired_through_the_run_loop 2.03 s.

## Findings
1. minor, guard_session.rs:~1060-1070 (session_hooks_leave_the_run_as_it_is), :~1100 (census), :~1130 (a_refused_hook_log_is_not_archived), report "Hooks": these scripts end with replay_of(...) and no rig::exit(0); the report says "end on the stub's exit", which is not so. c2_script/c1_script end with wait_eof + exit(0). The ~1 s extra per run is most likely the stub: at end of script it reaches interpreter shutdown with its daemon stdin-reader thread blocked in read() while the core holds stdin open (idle none), and CPython waits ~1 s for that lock at finalisation. Evidence: each hooks/refusal run ~1.1 s, session_ends_when_the_harness_leaves_first (has exit) <0.65 s. Not run as an experiment. Fix: push rig::exit(0) after those scripts, or make the stub os._exit(0) after its loop (session_rig.rs STUB, last line `log("end")`). Not a core grace/poll (POLL is 50 ms, Graced grace 1 s only counts after a close/stop).
2. minor, session_rig.rs:~418: `marker.to_owned()` has no `// BORROW:` on the line (Grit).
3. minor, guard_session.rs stopped_by/ended: the canceller fires on the stub's `out result` trace entry, which proves the stub wrote the line, not that the core has read it; `ended` then asserts session.turns >= 1. Small race (core read vs 20 ms poll + stop), previously a fixed delay hid it. Low flake risk; accept or assert nothing on turns for the stopped rows.
4. minor, walls: wall rows (at_the_wall, both incomplete, wired `none` row) keep a 1 s wall; spec says a few hundred ms where the wall is the point. Shortening raises flake risk (incomplete rows assert turns >= 1 inside the wall), so 1 s is defensible; the wired `none` row could end by a stub marker cancel instead and save 1 s.
5. minor, Bite text vs seen-red: several Bite clauses were never run red (wired: "never close" would hang, not go red, because idle_s 0 has no wall; closed row "yield before the result"; turn-limit "last result only"; incomplete "lost Stop as settled"; forced "wait without a stop"; hooks "install in workspace"; census "scope user"). The text states them as bites; either run them or trim to the seen ones. "No row hears eof" for never-close should read "the run hangs".
6. info, session_close_wired false-green window: the c1 stub holds the second turn 0.5 s (wait_eof(Some(0.5))); a buggy early close later than 0.5 s after the first result would not show. POLL is 50 ms, so only under extreme load; never a false red.

## The two judged points
- "Closes twice": claim true. control() (runner/exec/session.rs:~607-627) closes once by `Verdict::Close if stdin.is_some()` then sets stdin = None; the stub's eof thread reads to EOF once, so a second `eof` cannot appear whatever the loop does. The exact-vector assertions ([result, eof], [result, result, eof], [result]) are still the right guard: they pin last result before EOF, exactly one eof, none while pending, none under none. The roadmap gate "seen red when it closes twice" is unattainable and the report says so honestly; the gate text should be amended by the lead, not the code.
- 2 s hooks/refusal guards: see finding 1.

## Other checks
- No helper duplicating the foundation: heard() is new, Ran::at reused, Graced reused; canceller poll loop in execute_controlled is async (testkit until/poll are sync std::thread::sleep), so keeping a loop there is acceptable (pre-existing shape).
- No elapsed-time assertion (only `yielded >= floor`, an ordering fact); sleeps left: rig::sleep(30) in the forced row is the stub's own pause.
- No roadmap/plan wording or dead/commented code in the added lines; last_at and the 10 ms stub pauses removed; session_close_follows_the_turns untouched.
- Guards/Oracle/Bite text of the wired guard and the refusal table is accurate to the code.
