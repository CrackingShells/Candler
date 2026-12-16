# Leaf report: session timing (v0)

Leaf `session_timing`, branch `test/test-suite-session`, cut from `test/test-suite` e5bdc7c7.
Files: `crates/candler-core/tests/it/guard_session.rs`, `support/session_rig.rs`. No production code.

## Shape

- Wired close: the guard reads the stub's trace reduced to `result` and `eof` in the order the
  stub saw them: `[result, eof]`, `[result, result, eof]` (c1, a task pending after the first
  turn) and `[result]` under `idle_s = none`. It runs with `idle_s` 0 (the none row has a 1 s
  wall). The c1 pause that held the second turn back is `wait_eof(0.5)`: a close that comes too
  early ends the wait and shows in the order.
- Measures: eleven guards over the helper `ended`, one per way of ending. Wall rows and the turn
  limit row end on the script's own wait for the input's end (`turns_script`), with a wall of
  1 s; the experimenter's stops wait for the stub's trace entry `out result` (the rig's `cancel`
  takes a trace marker, not seconds); the grace of the forced row is 300 ms.
- Hooks: the two runs of `session_hooks_leave_the_run_as_it_is`, the census run and the refusal
  runs end on a `rig::exit(0)` at the end of their script (no wall); the two refusals are one table, `a_refused_hook_log_is_not_archived`,
  whose link target is a temporary directory instead of a file in `temp_dir`.
- Stub: the 10 ms pause between a Stop line and its result is gone from `replay_of` and from the
  scripts; `last_at` (unused) is gone.

## Bites seen red (failing assertion; left is the run's value)

Mutations of `runner/exec/session.rs` and `gather.rs`, reverted after each build.

| Mutation | Guard red | Assertion |
|---|---|---|
| quiet ignores pending work | `session_close_wired_through_the_run_loop` | `a task pending after the first turn: what the stub heard, in order` left `[result, eof, result]` right `[result, result, eof]` |
| `Idle::Never` due at once | the wired guard | `idle_s none: what the stub heard, in order` left `[result, eof]` right `[result]` |
| turn limit with `>=` | `session_goes_on_when_its_turns_equal_the_limit` | `run.ended_by` left cap turns, right completed |
| turn limit ignored | `session_ends_at_the_turn_limit` | `run.ended_by` left completed, right cap turns |
| `close_forced` never set | `session_close_is_forced_on_a_harness_that_outlives_its_grace` | `session.close_forced` left false, right true |
| last result's usage as the sum | `session_totals_span_every_turn_of_c1` | `input tokens summed` left 100, right 300 |
| `hooks_incomplete` false | both `session_is_incomplete_*` | `run.ended_by` left cap wall, right unknown |
| closed recorded as cap; harness exit as closed; wall as closed | `session_ends_closed_after_its_turn`, `session_ends_when_the_harness_leaves_first`, `session_ends_at_the_wall` | `session.end` left cap / closed / closed |
| `own_end` ignored | kill and budget guards | `session.end` left closed, right none |
| log opened following links | `a_refused_hook_log_is_not_archived` | `a linked log` census left two files, right none |
| log length unchecked | the same | `an oversized log` census left one file, right none |
| hook log never drained | `session_census_names_the_instruction_files_the_hooks_saw` | census left none |
| hooked stream loses its tool call | `session_hooks_leave_the_run_as_it_is` | `run.tool_calls` left `{}`, right `{"Bash": 1}` |

## Filter

`cargo nextest run -p candler-core --test it --no-tests=fail -E 'test(/^guard_session::/) | test(/^guard_controls::/)'`:
27 passed in 2.4 s; the slowest is `guard_controls::controls_recorded_on_the_session_run` at
2.4 s, the slowest of `guard_session` is `session_close_wired_through_the_run_loop` at 2.1 s. Baseline
20.6 s. Six repeated runs of the session guards: no failure.

## Findings

- "Closed twice" cannot be shown by the stub: the close is dropping the stdin handle, so the
  stub's input ends once whatever the loop does. The guard still asserts the trace holds one
  `eof`; no mutation makes it hold two.
- The stray-frame row of the wired guard left: a frame after the turn's end moves a close only in
  elapsed time, which `session_close_follows_the_turns` (injected clock) already guards.
- Without `rig::exit(0)` the stub's interpreter waits about 1 s at finalisation on its blocked
  stdin reader; the hook, census and refusal scripts end with the exit for that reason.
- The job-stop rows fire on the stub's `out result` entry, which shows what the stub wrote and
  not what the core read, so those rows assert no turn count and no init-tool census.
- The wired `idle_s = none` row keeps its 1 s wall: its fact is an absence of a close over time,
  which a stop at the result would not show.
