# Leaf report: classify the test-only `pub` items of `supervise` (v0, joints 1 and 2)

Branch `test/pub-class-supervise`, base `test/pub-classification` at `1df6faac`. Basis for every
verdict: `__design__/architecture.md`, "What a crate exposes" (C1-C4), and the campaign rulings of
the brief. A caller count or a test never decides a row. Joint 1 changes no product code.

## Method

Every `pub` item under `crates/candler-core/src/supervise/` (items, methods, struct fields; the
`pub mod` lines stayed) was narrowed to `pub(crate)` locally, and reverted before this commit.
`signal/` is already `pub(crate) mod`: its `pub` items are not reachable from outside the crate
and are not rows.

- Pass 1, `cargo check --workspace --keep-going` (no tests): the non-test users outside the crate
  are `candler` (`Supervisor`, `Supervisor::new`, `EventSink`, `Supervisor::reap`, `ReapReport` and
  its five fields) and `candler-test-core` (`SpawnRequest`, `SuperviseError`, `Exit`, `EventSink`,
  `Supervisor`). Those were restored; they are not rows.
- `private_interfaces` warnings after pass 1 (C4 facts, `supervise` types that other groups' `pub`
  signatures name): `OutputSpec`, `StdinSpec`, `StopHook`, `HookError`, `StopHandle`, `Child`,
  `Captured`, `StepRecord`, `ReapRefusal`. On Linux, with the `supervise` signatures themselves
  restored, the lint adds `Ended` (`Exit::ended`) and names `Child`, `StdinSpec`, `OutputSpec`,
  `StopHook`, `Captured` in `Supervisor::spawn`, `run_captured` and the builder.
- Pass 2, `--all-targets`: the items only tests reach. Rustc stops at the first unresolved
  `Supervisor::spawn`, so a third pass restored `spawn`, `run_captured`, the builder and the `Exit`
  fields (all C1, see the table) to let the other errors surface (`Child::{stop, wait, stop_handle,
  take_stdin, record}`, `Ended`, `OutputSpec`, `StdinSpec`, `FrameObserver`, `StepRecord` fields,
  `Captured` fields, `Exit::new`, `process_start`, `liveness`, `Liveness`, `ReapRefusal`,
  `is_loopback`, `ProcStat`, `ProcFile`, `read_proc_checked`, `SpawnRequestBuilder`).
- `dead_code` (macOS and `x86_64-unknown-linux-gnu`): `http::is_loopback` (both), `Child::record` (API, see the table)
  and the variant `OutputSpec::File` (both: no production caller or constructor). The procfs
  items of `platform` (`ProcStat`, `ProcStatus`, `ProcFile`, `parse_proc_stat`,
  `CROSS_CHECK_READS`, `read_proc_checked`, `read_proc_stat`) are dead on macOS only: Linux's
  `signal::read` and the stat reader call them.

`Child::stop_handle` and `Child::wait` (manual check asked by the inventory): both are declared in
`supervise/stop.rs` (`impl Child`, lines 760 and 780), not in `spawn.rs`, which is why the
inventory's name check missed them. `Child::stop` is there too (line 909). Production callers:
`runner::exec` (`RunStopper::new`, `Started`) and `isolation`/`jobs` paths in the crate; test
users: `create_e2e` (`stop_handle`, `wait`, `stop`, `take_stdin`), `mcp_tools_e2e` and
`guard_seams` (`wait`), `guard_supervise` (`wait` 8, `stop` 12), `support/job_runtime`
(`stop`, `record`), `support/supervision_gates` (`record`).

## Reading of the criterion applied (see D1)

README §Public modules names `Supervisor` and `EventSink` (C2, C3). `Supervisor` is the documented
entry point, and design §Process supervision documents what it does: spawn a child in its own
group with a record, the stop request's hook, escalation, reaping from a record, the exit status
and the liveness check. So its methods are its use (C1/C2), the types they take and return are
C1/C4, and what a consumer implements (`StopHook`, `FrameObserver`, `StraySweeper`) is C3.
What stays internal is a step of those operations: git archive, http call, frame pumps, the procfs
parse, the record file write, the constructors of results.

## Table

Guard ids (all under `crates/candler-core/tests/it/` unless noted): G1 `guard_supervise` (18
tests), G2 `guard_signal` (3), G3 `guard_seams` (3), G4 `guard_container_record` (12), G5
`guard_harness_facts` (10, `support/harness_facts.rs`), G6 `support/session_rig.rs` (guards
`guard_session`, `guard_run_plan`), G7 `support/job_runtime.rs` and `support/job_orchestrate.rs`
(rigs), G8 `guard_container_e2e/{create_e2e,mcp_tools_e2e,supervision_gates_e2e}.rs` (real Docker,
`#[ignore]`), G9 `candler/tests/it/guard_cli_{evaluate,kill_live,run}.rs`, G10 `src/test_support/
process.rs`.

Rows restored by pass 1 (not rows, stay `pub`): `SuperviseError` (C1 error of spawn), `EventSink`
(C3), `Supervisor`, `Supervisor::new` (C2), `SpawnRequest` (C1 input), `Exit` (C1 result),
`Supervisor::reap` (C1), `ReapReport` and its fields (C1 result).

| item (path) | kind | outside users today | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `Supervisor::spawn` | method | G1, G3, G4, G7, G8 | API | C1/C2 | none | | the entry point's main use; names `Child` |
| `Supervisor::run_captured` | method | G1, G8 | API | C1 | none | | runs a child to its end; result `Captured` |
| `Supervisor::with_sweeper` | method | G1, G4, G7, G8 | API | C3 | none | | installs the `StraySweeper` a consumer implements |
| `stop::StraySweeper` | trait | G1 | API | C3 | none | G1 | extension point ("injected by the isolation backend") |
| `spawn::SpawnRequest::builder` | method | G1, G3, G4, G6, G7, G8 | API | C1 | none | | how a consumer builds the input |
| `spawn::SpawnRequestBuilder` and `argv`, `env`, `marker`, `run`, `cwd`, `stdin`, `stdout`, `stderr`, `deadline`, `stop`, `stop_hook`, `record_dir`, `build` | struct + 13 methods | G1, G3, G4, G6, G7, G8 | API | C1, C4 | none | | the input's builder; `build` carries `MissingField` |
| `spawn::StdinSpec` | enum | G6 | API | C4 | none | | named by `SpawnRequestBuilder::stdin` |
| `spawn::OutputSpec`, `OutputSpec::framed`, `OutputSpec::with_observer` | enum + 2 methods | G1, G3, G4, G8 | API | C4 | none | | named by `stdout`/`stderr`; `File` has no non-test constructor, see D5 |
| `spawn::FrameObserver` | trait | G5 | API | C3 | none | | a consumer implements it to read frames live |
| `spawn::Child` (doc-named) | struct | G1, G3, G7, G8 | API | C1 | none | | result of `spawn`; `Drop` does not stop it, so `stop`/`wait` are its use |
| `Child::record` | method | G1, G7, G8 | API | C4 | none | | the only way to read the pid, pgid and start (R-AC converse); no production code calls it, which is not a clause |
| `Child::take_stdin` | method | G8 | API | C1 | none | | `StdinSpec::Pipe` is useless without it (`take_stdout`/`take_stderr` likewise, unused outside) |
| `Child::stop` | method | G1, G7, G8 | API | C1 | none | | in `stop.rs`; re-derived by hand |
| `Child::wait` | method | G1, G3, G8 | API | C1 | none | | in `stop.rs`; re-derived by hand |
| `Child::stop_handle` | method | G8 | API | C4 | none | | in `stop.rs`; `runner::exec::RunStopper::new` names `StopHandle` |
| `stop::StopHandle` and `StopHandle::request` | struct + method | G8 | API | C4, C1 | none | | |
| `stop::Ended` | enum | G1, G4, G8, G9 and 4 more | API | C4 | none | | named by `Exit::ended`, `StopHookCtx::ended` |
| `stop::StepRecord` and its fields | struct | G1, G4 | API | C4 | none | | named by `Exit::steps`, `ReapReport::steps`; `StepRecord::new` is below |
| `stop::Captured` and its fields | struct | G8 | API | C1 | none | | result of `run_captured` |
| `reap::ReapRefusal` | enum | G1 | API | C4 | none | | named by `ReapReport::refusal` |
| `hook::StopHook`, `StopHookCtx` (and its fields), `HookError` | trait, struct, enum | none outside (G4 earlier) | API | C3, C4 | none | | `SpawnRequestBuilder::stop_hook` names `StopHook`; design documents the request's stop hook |
| `platform::liveness`, `platform::Liveness` (doc-named) | fn, enum | G1, G6 and more | API | C2 | none | | design §Process supervision documents the liveness check of a record; see D3 |
| `platform::process_start` | fn | G1, G7, G8, G9, G10 | API | C2 | none | | README row: "`platform` reads process start times"; see D3 |
| `Exit::new` | method | G4 | doubt | C4? | none if API | G4 | D2 |
| `http::is_loopback` | fn | G1 (one test) | internal, delete | none | delete + the guard's dependent half | G1 | dead on both targets; `http::call` uses `loopback_target` directly, which stays |
| `platform::ProcStat` (fields, `parse`), `ProcFile`, `read_proc_checked` | struct, enum, fn | G2 | internal | none | A | G2 | procfs steps of the signal guard; Linux-only callers |
| `platform::ProcStatus` (fields, `parse`), `parse_proc_stat`, `read_proc_stat`, `CROSS_CHECK_READS` | struct, fns, const | none | internal | none | none | | same, no outside user |

Grouped unused items (no outside user at all, no clause, narrowed to the smallest visibility their
in-crate users need; the four modules lose their last `pub` item and become `pub(crate) mod`):

| group | items | note |
|---|---|---|
| `git` (whole module) | `ARCHIVE_LIMIT`, `READ_DEADLINE`, `ARCHIVE_DEADLINE`, `RecordDir` (+ `temp`, `at`, `path`), `ProbeError`, `Probe` (+6 fields), `run_probe`, `GitError`, `GitOutput` (+2 fields), `run_git`, `archive_argv`, `tree_at_commit`, `mark_executable` | steps of the pin/skill checkout; no `candler_core::supervise::git` path in any test or crate. Its unit tests fold onto `test_support::events::Silent` |
| `http` | (`is_loopback` above) | the module keeps only `pub(crate)` items |
| `output` | `TAIL_LIMIT` | the frame pump |
| `record` | `record_path`, `write_record` | steps of `spawn` and `wait` (README "writes its child record" is a step) |
| `spawn` | `DEFAULT_GRACE`, `SpawnRequest::with_stop` | default of the grace; a modifier of an input whose builder has `stop` |
| constructors of results | `StopHookCtx::new`, `StepRecord::new`, `Captured::new`, `ReapReport::new`, `ReapRefusal::guard` | a consumer receives these, never builds them (ruling on C4 constructors); production callers exist, so `pub(crate)` |

## Doubts

- **D1, the whole surface.** The criterion's C1 lists operations by §Operation API, where `spawn`
  and `stop` are not an operation, and the README's `supervise` row names two items and describes
  the others as steps. I read the README's `Supervisor` and the design's §Process supervision as
  the documented entry point, and everything the entry point takes, returns or asks a consumer to
  implement as C1/C3/C4. The strict reading (only `Supervisor` and `EventSink` are API) would make
  `Child`, the builder, the specs, `Exit` and the hooks internal, and then guards that live in
  `candler`'s tests and in the `tests/it` rigs (G7, G9) cannot move into the lib: they would be
  "held: rigs" or hold the crate-boundary. I ask the coordinator to confirm the wide reading.
- **D2, `Exit::new`.** `Exit` is a result, but `Isolation::collect_and_destroy(&self, .., exit:
  &Exit, ..)` takes it as an input, and `guard_container_record` builds one by hand to call it.
  Whether a consumer builds an `Exit` depends on the `isolation` verdict for that trait method.
  Until then it stays `pub` as a doubt; if internal, route A or B through `collect_and_destroy`.
- **D3, `process_start`, `liveness`, `Liveness`.** I rest them on C2 (README names reading start
  times; the design documents the liveness check), not on the nine test files that use
  `process_start`. If those are judged step descriptions (ruling on README rows), they become
  internal and G7, G8, G9, G10 would have to read a start from `Child::record().start()` or hold.
- **D4, `Child`, `Captured`, `StopHandle`, `StdinSpec`, `Ended` as C4 of other groups.** I rest
  each on a `supervise` signature (C1/C4), not on the `runner`, `isolation` or `jobs` items that
  also name them, so no verdict depends on a `jobs` item or on another leaf's choice.
- **D5, `OutputSpec::File`.** Declared with docs, constructed by no production code on either
  target and by no test I found. A variant cannot be narrowed; I report it and delete nothing
  without a ruling (delete with its builder test? none).

## Guard routes and candidate helpers

- G2 `guard_signal` (3 tests, Linux procfs parse, no spawn): route A, into `supervise/platform/
  tests.rs` (a sibling `tests.rs` of `platform.rs`, one `#[cfg(test)] mod tests;` line). The table
  data stays as data. Bite lines kept.
- G1: only the loopback test (lines ~590-600) goes, with `is_loopback`. The rest of `guard_supervise`
  reaches API items and is not touched.
- `git.rs` unit tests: replace their own `struct Silent` by `test_support::events::Silent`.
- No real-Docker guard is edited, so no Docker run and no `.config/` or workflow edit is needed
  (all items G8 uses stay API). No row is "held: rigs": G6 and G7 use only API items.

## Filter and base counts

`test(/^supervise::/) | (binary(it) & test(/^guard_(supervise|signal|seams|container_record|
harness_facts|job_runtime|job_store|run_plan|evaluate_job|run_exec|session)::/)) | (binary(it) &
test(/^guard_cli_(evaluate|kill_live|run)::/))`, base counts by `cargo nextest list`: candler-core
lib 16, candler-core `it` 91, candler `it` 27, total 134 (`guard_container_e2e`, 16 ignored, is
outside the filter; `create_e2e`, `mcp_tools_e2e` and `supervision_gates_e2e` stay as they are).
Expected difference on the tip: the deleted `is_loopback` test (-1); the three `guard_signal` tests
move to `supervise::platform::tests::` (lib +3, `it` -3).

# Joint 2: adjudication, narrowing and guards

## Adjudication (coordinator, after joint 1)

D1 confirmed (wide reading). D2: `Exit::new` internal (R-CTOR), route B. D3: `process_start`,
`liveness`, `Liveness` internal (R-C2README). D4: `OutputSpec::File` is API (live arm in
`spawn.rs`, a consumer can build it); observation for the close: no caller constructs it.
`Child::record` is API, not dead (R-AC converse).

## What the code does now

Narrowed to `pub(crate)` (the module lines of `git`, `http`, `output`, `record` too): all of `git`,
`output::TAIL_LIMIT`, `record::{record_path, write_record}`, `spawn::{DEFAULT_GRACE,
SpawnRequest::with_stop}`, `StopHookCtx::new`, `StepRecord::new`, `Captured::new`, `Exit::new`,
`ReapReport::new`, `ReapRefusal::guard`, `platform::{liveness, Liveness, ProcStat (+fields,
parse), ProcStatus (+fields, parse), ProcFile, parse_proc_stat, read_proc_checked,
read_proc_stat, CROSS_CHECK_READS}`. Deleted: `http::is_loopback` (dead; `http::call` uses the
live `loopback_target`, which has a guard now). The procfs items are `#[cfg(any(target_os =
"linux", test))]` (`read_proc_stat`: linux), because they are dead on macOS outside tests. Their
`#[expect(clippy::exhaustive_*)]` went with the `pub`. `DEFAULT_GRACE`'s intra-doc link in the
builder's `stop` doc became "five seconds".

**Held: rigs.** `platform::process_start` stays `pub`, no clause, only for these users, which cannot
reach a crate-private item and cannot read a start from `Child::record()` (they ask the start of a
pid the supervisor did not spawn, or hand-build a record of a pid of their own):
`src/test_support/process.rs` (included by `tests/it/support/process.rs`; its `KillGroups` and
`Bystander`), `support/job_runtime.rs` (`gone`, tree readers; job rig), `guard_job_runtime.rs`,
`guard_evaluate_job.rs` (strays), `guard_container_e2e/supervision_gates_e2e.rs` (real Docker, not
edited), `candler/tests/it/guard_cli_{evaluate,kill_live,run}.rs` (they build a job directory with
a hand-made record of a process their own test spawned; the same job-record wiring as
`guard_cli_e2e`) and `guard_supervise.rs` (stray trees; uses `process_start(pid)` for detached
pids). The `rigs` leaf rewrites these (a `Child::record()` or a spawn through the `Supervisor`
for each of them where the pid is the test's own, a shared helper in `test_support` for the
detached ones). **Deviation:** the coordinator's ruling named the job rigs and `guard_cli_e2e` for
the hold; the three `guard_cli_*` files and `guard_evaluate_job` are not rigs by name, and I held
them for the same reason rather than rewrite the candler crate's tests here.

## Guard routes and red runs

All red runs are on macOS, by `cargo nextest run -E 'test(<name>)'`, mutated in place, restored
from a copy in the scratch dir and `touch`ed.

| guard | route | mutation (the Bite) | red | green after |
|---|---|---|---|---|
| `supervise::platform::tests::s4_proc_stat_reads_every_field_for_any_command_name` (from `guard_signal`) | A, moved | `.rfind(')')` to `.find(')')` in `ProcStat::parse` | failed | yes |
| `supervise::platform::tests::s4_cross_check_refuses_files_that_name_another_pid` (from `guard_signal`) | A, moved | `if stat.pid != pid \|\| status.pid != pid` to `if false` | failed | yes |
| `supervise::platform::tests::a_forged_record_does_not_read_alive` (from `guard_supervise`) | A, moved: its property is the liveness check itself | drop the start comparison in `alive` (`process_start(pid) == *start` to `true`) | failed | yes |
| `supervise::http::tests::only_loopback_urls_are_targets` (the URL table of `guard_supervise::only_loopback_urls_are_called`, which keeps the listener half) | A, new beside `loopback_target` | drop all three userinfo refusals of `loopback_target` (username, password, `@` in the authority); one alone stays green, each is caught by another | failed | yes |
| `guard_container_record::create_collect_destroys_the_runs_own_container` | B: its `Exit` now comes from a real `true` child through `Supervisor::spawn` and `Child::wait` | read the id from anything but the run's own container: `.get("x")` in place of the run-key lookup in `collect_and_destroy` (the verifier's mutation; my own, `unknown: true` to `false` in its no-container answer, also failed it) | failed | yes |
| `guard_supervise::reap_signals_nothing_for_a_record_it_cannot_verify` (its `liveness` asserts now read `support::job_runtime::gone`) | edited, stays | `was_alive = liveness(record)==Alive` to `process_exists(pid)` (skip the start check) | failed | yes |

The first red run of the forged-record test, with the Bite I first wrote ("ignore `Unavailable`"),
stayed green: that arm is redundant with the start comparison for a live pid. The Bite line now
names the start comparison, and that mutation turns it red. The three other `guard_signal` and
`guard_supervise` tests that mention rows are untouched. `guard_signal` keeps the source scan
(one test). `Exit::new` found a real-process route (`true`, code 0 and `Ended::Exited`), so
"held: isolation" is not needed.

## Docker

No real-Docker guard was edited (every item `create_e2e`, `mcp_tools_e2e` and `supervision_gates_e2e`
use stays `pub`), so no Docker run, no lock taken, and Eliott has no edit to make to
`.config/e2e-guards.txt`, `.config/nextest.toml` or the container workflow. `git diff
test/pub-classification -- .config/ .github/` is empty.

## Filter counts

Base 134 (candler-core lib 16, `it` 91, candler `it` 27) on the filter named above; tip 135, all
pass: lib 20 (+3 moved from `guard_signal` and `guard_supervise`: two `s4_*` and
`a_forged_record_does_not_read_alive`, +1 new `only_loopback_urls_are_targets`), core `it` 88
(-2 `guard_signal`, -1 `guard_supervise`), candler `it` 27. `guard_container_e2e` (16 ignored) was
not run. Also green: `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D
warnings" cargo doc -p candler-core --no-deps`, `cargo check --target x86_64-unknown-linux-gnu
--workspace --all-targets`, `cargo clippy --target x86_64-unknown-linux-gnu -p candler-core
--all-targets -- -D warnings`, `cargo fmt --check`.

## Helpers, files, observations

- `test_support::events::Silent` replaces the `struct Silent` of the `git.rs` unit tests;
  `test_support::process::KillGroups` is reused by the moved forged-record test. No helper is
  written twice: `at` and `only_record` now live once in `test_support/process.rs`, used by
  `platform/tests.rs` and `guard_supervise.rs`.
- Files: `crates/candler-core/src/supervise/{git,hook,http,mod,output,platform,record,reap,spawn,
  stop}.rs`, new `supervise/http/tests.rs` and `supervise/platform/tests.rs`, `tests/it/
  {guard_signal,guard_supervise,guard_container_record}.rs`, the core README (the `supervise` row
  and the `guard_signal` row).
- Observation for the close: no production code constructs `OutputSpec::File`; no production code
  calls `Child::record` (both API).
- `supervise::signal`'s `pub` items sit in a `pub(crate)` module and were not touched.
