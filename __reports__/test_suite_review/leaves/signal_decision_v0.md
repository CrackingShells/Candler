# Leaf report: signal_decision (v0)

Branch `test/interlude-signal`, cut from `claude/test-suite-interlude-clean` at f8c5d499.

## 1. The split

`crates/candler-core/src/supervise/signal/` holds the guard as a read, a decision and an act.

| File | Holds | Reads the system |
|---|---|---|
| `decide.rs` | `decide_register`, `decide_group`, `decide_marked`, `decide_adopted`, `adopted`, `started_no_earlier`; the fact types `Caller`, `Held`, `GroupFacts`, `StrayFacts`; the verdicts `GroupVerdict`, `StrayVerdict` | never |
| `read.rs` | `caller`, `read_facts`, `process_exists`, `group_exists`, `group_facts`, `stray_facts` | `/proc`, `kill(.., 0)`, `getpgrp`, `getpid`, the platform start time |
| `mod.rs` | `Signaller`, `OsSignaller`, `SignalError`, `ProcFacts`, `control_marker`, `Guard` (table, read, decide, act) | only through `read` |

A fact the reader cannot read is `None` (`StrayFacts.target`, `.caller_facts`, `.leader`) or a
start of `ProcessStart::Unavailable` (`Held.leader_start`); each rule that needs it refuses. The
refusal strings are today's, word for word.

The sweep (`jobs/runtime/sweep.rs`) reads the listed processes into `SweepFacts` and
`decide_sweep(marker, &facts)` chooses; the sweeper then signals each choice through
`Guard::signal_marked`, which reads and decides again. `ProcMarkerSweeper::with_listing` and its
`listing` field are gone: the sweeper hands `decide_sweep` the list it read.

## 2. Equivalence table

Today means the code at f8c5d499 (`signal.rs`, `sweep.rs`). Each row is one rule in today's order;
"branch" is the line of the new code that applies it.

### `Guard::register`

| # | Today | Branch | Guard (`signal/tests.rs`) |
|---|---|---|---|
| 1 | `pid_of(pid).is_none() \|\| pid <= 1` refuses "not a process group number a child can lead" | `decide_register`: `!names_a_process(pid)` | `the_guard_refuses_what_it_did_not_spawn_and_signals_nothing` (register rows) |
| 2 | `pid == own_group \|\| pid == own_pid` refuses "the caller's own process group or process id" | `decide_register`: second `if` | same |
| 3 | else insert | `Guard::register` inserts on `Ok` | `a_forgotten_group_is_refused_and_a_held_one_is_not` (`guard_signal`, real child) |

### `Guard::signal_group`

| # | Today | Branch | Guard |
|---|---|---|---|
| 1 | `pid_of(pgid).filter(pgid > 1)` is `None`: "not a process group number a child can lead" | `decide_group`: `!names_a_process` | `the_guard_refuses_what_it_did_not_spawn_and_signals_nothing` |
| 2 | `pgid == own_group`: "the caller's own process group" | `decide_group`: `facts.caller.group` | same |
| 3 | `pgid == own_pid`: "the caller's own process id" | `decide_group`: `facts.caller.pid` | same |
| 4 | table has no entry for `pgid`: "this supervisor did not spawn the group" | `facts.held` is `None` | same (never held) |
| 5 | `!alive(pid, start)` (id missing, start `Unavailable`, or start differs) and `process_exists(pid)`: "the leader's process id now names another process" | `spawned` is false and `held.leader_exists` | same (recycled, unavailable rows); `a_leader_whose_pid_names_another_live_process_is_refused_though_the_group_lives` |
| 6 | `!alive` and not `process_exists` and `!group_exists(pgid)`: `Gone` | `spawned` is false, no leader, `!held.group_populated` | `a_reaped_leader_reads_gone_when_its_group_is_empty_and_is_signalled_when_it_is_not` |
| 7 | `!alive`, leader gone, group has a member: send | `GroupVerdict::Send` | same |
| 8 | `alive`: send | `GroupVerdict::Send` | same ("the leader is the last member") |
| 9 | signaller `ESRCH` is `Gone`, any other error is `Failed` | unchanged act in `Guard::signal_group` | `a_group_that_is_gone_reads_gone_and_a_system_error_reads_failed` (`guard_signal`, real child) |

`alive(pid, start)` was `!Unavailable(start) && process_exists(pid) && process_start(pid) == start`;
the decision compares `held.leader_start == held.recorded` itself, and the reader supplies
`process_exists` and `process_start` (`Unavailable` when unreadable).

### `Guard::signal_marked` (rules in today's order)

| # | Today | Branch | Guard |
|---|---|---|---|
| 1 | `stray_target`: number 0, 1 or beyond a process id: "not a process id a stray can have" | `marked`: `stray_target` | `signal_marked_refuses_all_but_the_verified_process` |
| 2 | `pid == own_pid`: "the caller's own process id" | `stray_target` | same |
| 3 | `pid == own_group`: "the caller's own process group" | `stray_target` | same |
| 4 | facts of `pid` unreadable: "the process cannot be inspected" | `same_process`: `facts.target` is `None` | same (unreadable) |
| 5 | start `Unavailable` or `facts.start != start`: "the process id now names another process" | `same_process` | same |
| 6 | marker not exactly `marker`: "the process does not carry the marker" | `marked` | same (forged-marker rows) |
| 7 | facts of the caller unreadable: "the caller cannot be inspected" | `marked`: `facts.caller_facts` is `None` | same (blind caller) |
| 8 | uid differs: "the process belongs to another user" | `marked` | same |
| 9 | deliver to the process; `ESRCH` is `Gone`, other errors `Failed` | `Guard::deliver_process` | `a_group_that_is_gone...` family in `guard_signal` for the act |

### `Guard::signal_adopted`

| # | Today | Branch | Guard |
|---|---|---|---|
| 1-5 | the same `stray_target`, unreadable target and start rules as `signal_marked` 1-5 | `orphan`: `stray_target`, `same_process` | `signal_adopted_refuses_all_but_a_verified_orphan_and_its_verified_group` |
| 6 | caller unreadable: "the caller cannot be inspected" | `orphan` | same |
| 7 | `adopted`: parent is not the caller | `adopted` | same |
| 8 | `adopted`: `!started_no_earlier(start, caller start)` | `adopted`, `started_no_earlier` | same; `signal_adopted_orders_linux_starts_by_boot_and_ticks` |
| 9 | `adopted`: marker absent or not a `Marker` | `adopted` | same |
| 10 | `adopted`: uid differs | `adopted` | same |
| 11 | group: `facts.group > 1`, not the caller's group, not the caller's pid | `decide_adopted`: first `filter` | same (own group, own pid, 0 and 1 rows) |
| 12 | group: the group is the process itself, or its leader's facts pass `adopted` (an unreadable leader fails) | second `filter` | same (foreign, unmarked, unreadable and passing leaders) |
| 13 | group: `pid_of(group)` is `Some` | third `filter` and `pid_of` in `Guard::signal_adopted` | same |
| 14 | deliver to the process first and return its error; then signal the group and ignore its result | `Guard::signal_adopted` | act: unchanged |

### The sweep (`ProcMarkerSweeper::sweep`)

| # | Today | Branch | Guard (`sweep/tests.rs`) |
|---|---|---|---|
| 1 | the caller's facts unreadable: nothing is swept | `decide_sweep`: `caller_uid` is `None` | `a_sweep_chooses_only_the_processes_of_its_marker_and_user` |
| 2 | `pid <= 1 \|\| pid == own_pid`: skipped | `decide_sweep` first `if` | same |
| 3 | facts of `pid` unreadable: skipped | `let Some(read)` | same |
| 4 | marker is not exactly the sweep's: skipped | `carries` | same |
| 5 | uid differs: skipped | `read.uid != uid` | same |
| 6 | `facts.group == own_group`: skipped | `read.group == facts.caller.group` | same |
| 7 | `guard.holds(facts.group)`: skipped | `facts.held.contains(&read.group)`, with `held` read after the processes | `a_sweep_never_signals_a_live_child_of_the_caller` |
| 8 | else `signal_marked(pid, &start, marker, KILL)`; a refusal is recorded, `Gone` is not a kill | `sweep` loops over the choice; `killed` unchanged | the rules of `signal_marked` above |

`zombies`, `reap_zombies`, `reap_confirmed` and `sweep_orphans` had no override and keep their
rules in place; they now read through `signal::caller()` and `signal::read_facts`.
