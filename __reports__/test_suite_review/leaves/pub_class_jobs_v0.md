# Leaf report: classify the test-only `pub` items of `jobs` (v0, joint 1)

Branch `test/pub-class-jobs`, base `test/pub-classification` at `1df6faac`. Basis for every verdict:
`__design__/architecture.md`, "What a crate exposes" (C1-C4, internal). A caller count or a test never
decides a row. Rulings applied: A1 (an item with no clause is narrowed, unused ones included), D2
(a real-Docker guard that builds internals by hand may move into the lib), the README-row ruling
(a row that names an item makes it C2), the accessor ruling and the constructor ruling.

## Method

Every `pub fn`, `struct`, `enum`, `const`, `type`, `trait` and method of `crates/candler-core/src/jobs/`
(not `tests.rs`) was narrowed to `pub(crate)` locally (105 to 108 items, reverted before this commit).
`jobs` is the group's only `pub` item kind that matters; the `pub mod` lines, `pub use` and struct fields were left.

- Pass 1: `cargo check -p candler --keep-going` (the CLI is the one non-test consumer; `candler-test-core`
  and the `tests/` are tests). Errors E0603, E0624 and "type/trait is private" were restored by the
  declaration the compiler named, until the run was clean. First run: `supervise_entry` (a `pub use`
  re-export) was also restored. What stayed `pub` after pass 1 is what the CLI needs: not rows.
- Pass 2: `cargo check --workspace --all-targets --keep-going` from the pass 1 state, restoring in the
  same way until it was clean. What pass 2 restored is what only tests reach: **52 rows**, as the
  inventory counted. A first run of pass 1 over `--workspace` also compiled `candler-test-core`'s
  library, which is test support, and so hid three rows (`view::*`); `-p candler` fixed that.
- What neither pass needed is the **unused list** (56 items, no user outside the module at all). A1
  narrows them; the table at the end groups them.
- `private_interfaces` warnings (C4 facts) and `dead_code` warnings (items with no production caller)
  come from `cargo check -p candler-core` on the pass 1 state, with the rows narrowed too.

C4 facts (`private_interfaces`, rows narrowed): `JobControl::cancel` names `JobCause`;
`JobHost::gateway` names `OrchestrateError`; `JobHost::controls` (and `DockerHost`'s) names
`ControlRunner`; `EvaluateError::Slots(SlotError)` (evaluation); `runner::Runtime::slots` names
`Slots` (runner); `runner::exec::exec_run` names `Slot` (runner); `LostProof::held` names `JobLock`
(isolation); `ContainerGuard::new` and `over_docker` name `JobView` (isolation). Not warned, but by
the same clause: `JobHost::clock` names the alias `Clock`.

Items the CLI needs today (pass 1, not rows, stay `pub`): `JobDir` (`create`, `open`, `path`,
`record`, `set_supervisor`), `JobError`, `JobEvents` (`open`, `tail`), `Tail`, `TailPos`,
`JobLiveness`, `classify`, `has_started`, `RecoverOutcome`, `RecoverReport`, `recover_job_dir`,
`JobSpec`, `JobSpecFile`, `EvaluateSpec`, `JobControl`, `JobBody`, `JobOutcome`, `DetachArgs`,
`DetachedJob`, `detach`, `mint_job_id`, `own_identity`, `spec_digest`, `reap_one`, `read_spec`,
`supervise_entry`, `JobEntry`, `JobServices`, `RuntimeError`, `supervise_evaluate`, `EvaluateEntry`,
`EvaluateJobOutcome`, `TEARDOWN_BOUND`, `START_DEADLINE`, `SPEC_FILE`, `REPORT_FILE`, `REFUSAL_FILE`,
`orchestrate_with`, `JobHost`, `DockerHost` (`with_controls`, `without_controls`, `with_upstream_ca`),
`EnvSecrets`, `ControlContexts`. Their clauses: C1 (the inputs, results and records of
`run`/`evaluate`/`jobs`/`events`/`cancel` and the job body that carries them), C4 for the types
their signatures name. **Gap to fill in joint 2**: the README has no `jobs` row; these need one, and
each needs a doc comment saying what a consumer uses it for (the leaf's gate counts the API rows).

## Guard ids

Core `tests/it/` unless prefixed `cli:` (`crates/candler/tests/it/`). Real-Docker (`#[ignore]`) ones
marked (D).

| id | file | note |
|---|---|---|
| g_rec | `guard_container_record.rs` | job directory records through a fake host |
| g_ctl | `guard_controls.rs` | `gate_controls` over a fake `JobHost` and `ControlRunner` |
| g_decl | `guard_declared_inputs.rs` | rig `wiring` |
| g_egp | `guard_egress_proxy.rs` | `JobSession::open`/`close`, `allowlists_of`, fake gateway |
| g_egs | `guard_egress_setting.rs` | `cells_of` |
| g_eng | `guard_engine.rs` | evaluator slots (shared with `evaluation_harness`) |
| g_evj | `guard_evaluate_job.rs` | evaluate job directory, `probe` |
| g_jor | `guard_job_orchestrate.rs` | rig `job_orchestrate`; `LiveRuns` |
| g_jrt | `guard_job_runtime.rs` | `reap_lost_jobs` (re-exec), `probe`, `Slots` |
| g_jst | `guard_job_store.rs` | rig `job_store`; `Slots`, `JobLock` |
| g_rpl | `guard_run_plan.rs` | rig `run_plan`; `JobLock::acquire(&JobDir::new(..))` |
| g_ref | `guard_refusal_codes.rs` | shared by every group: codes of error enums |
| g_evi | `guard_run_evidence.rs`, `guard_run_exec.rs`, `guard_session.rs`, `guard_wiring.rs` | name `JobCause`, `OrchestrateError`, `record_packages`, `cells_of` |
| g_soc | `guard_settings_out_of_cell.rs` | `record_packages` |
| e_ctl (D) | `guard_container_e2e/controls_e2e.rs` | built on rigs `job_orchestrate`, `run_plan`, `gateway`, and `ClaudeCodeDriver` |
| e_sup (D) | `guard_container_e2e/supervision_gates_e2e.rs` | rigs `job_store`, `gateway`; no driver crate |
| e_gw (D) | `guard_container_e2e/gateway_e2e.rs` | names `ChildEntry` and `Control` |
| cli:* | `guard_cli_{e2e,evaluate,kill,kill_live,observe,run,surface}.rs`, `guard_registry.rs`, `support/seam.rs` | `JobLock`, `LockState`, `JobDir::new`, `recover_job_dir_with` |
| lib | `jobs/orchestrate/controls/tests.rs` (trace-context, `#[ignore]`, stays), `jobs/runtime/sweep/tests.rs` | in-crate |

## Table

"held: rigs <rig>" means the guard that needs the row builds on that rig; the row keeps `pub` for the
`rigs` leaf. "B possible" says an operation or entry point (route B) can reach the property, for the
`rigs` leaf to use. D1-D6 are doubts, below the table.

| item (path under `jobs/`) | kind | outside users (tests) | verdict | clause | route | guards | note |
|---|---|---|---|---|---|---|---|
| `dir::JobDir::new` | const fn | cli:e2e, g_rpl, `isolation::container` e2e (lib) | internal | none | held: rigs (`run_plan`, `guard_cli_e2e`); B possible (`JobDir::create`/`open`) | g_rpl, cli:e2e | `JobDir` is API (C1); a consumer gets one from `create`/`open`; `new` is for the hand-built directory of a fake lost job |
| `dir::JobDir::children_dir` | method | g_rec, g_evj, support `supervision_gates` | internal | none | B | g_rec, g_evj, `supervision_gates` | the layout of `children/` given by `path()` plus a name `JobDir::create` documents; expected name as data |
| `dir::JobDir::control_dir` | method | e_sup, support `supervision_gates` | internal | none | held: rigs (`job_store`, via e_sup); B possible | e_sup | same |
| `events::JobEvents::append` | method | cli:e2e, cli:observe, cli:evaluate, g_jrt, g_detach, e_sup (the name collides: verify in joint 2) | internal | none | B (`JobEvents` is an `EventSink`: `emit` appends) | those | the supervisor's write; a consumer reads (`tail`) and cancels, it never appends |
| `lock::LockState` | enum | cli:{evaluate,kill_live,observe,run,surface,registry}, g_evj, g_jrt, `seam` | internal (D2) | none; C4 only through `LostProof::held` | B (`classify` gives `Live`/`Lost`/`Ended`) | the cli:* above | a test reads "is the lock held" to see liveness; `classify` is the consumer's read of it |
| `lock::JobLock` | struct | those, plus e_sup, g_jst, g_rpl, cli:e2e, `container_stop_e2e` (lib) | internal (D2) | none; C4 only through `LostProof::held` | held: rigs (`job_store`, `run_plan`, `guard_cli_e2e`) for the holders; B for probes | as above | the supervisor takes it inside `supervise_entry`; no consumer holds one |
| `lock::JobLock::acquire` | method | g_rpl, g_jst, cli:e2e, e_sup, `container_stop_e2e` | internal (D2) | none | held: rigs; A for the lib e2e (already in-crate) | as above | tests hold a lock to play a live supervisor |
| `lock::JobLock::probe` | method | the `LockState` users | internal (D2) | none | B (`classify`) | as above | |
| `lost::RecoverError` | enum | g_ref | internal (D3) | none (codes.toml names it, not generated by it) | A | g_ref | no API signature names it: `recover_job_dir` gives `String`; its code is read from the refusal record |
| `model::JobCause` | enum | 15 files (g_*, cli:kill_live, supports) | **API** | C4 (`JobControl::cancel`) | none | all | document: why a job is stopped, the value a consumer's cancel sends |
| `orchestrate::caps::LiveRuns` | struct | g_jor | internal | none | A (`caps/tests.rs`) | g_jor (enter/stop table) | step of the cap |
| `caps::LiveRuns::new` | method | g_jor | internal | none | A | g_jor | |
| `caps::LiveRuns::enter` | method | g_jor, g_evi | internal | none | A | g_jor | |
| `caps::stop_live` | fn | g_jor | internal | none | A | g_jor | |
| `orchestrate::config::ConfigCheckError` | enum | g_ref | internal (D3) | none | A | g_ref | `check_config` has no outside user |
| `controls::Control` (doc-named) | enum | g_ctl, e_gw | **API** (D1) | C4 (`ControlRunner::run`) | none | g_ctl | with `ALL`, `name`: stay `pub` with it (unused list below) |
| `controls::Control::idle_s` | const fn | g_ctl, session rig | **API** (D1) | C4 accessor: information a `ControlRunner` needs | none | g_ctl | with `turns`, `name`, `ALL` |
| `controls::Control::turns` | const fn | g_ctl | **API** (D1) | C4 accessor | none | g_ctl | |
| `controls::Measures` | struct | g_ctl | **API** (D1) | C4 (`ControlRunner::run` result), fields `pub` | none | g_ctl | |
| `controls::Measures::from_manifest` | method | g_ctl | internal | none (constructor; the fields are `pub`) | B (literal fields as data) | g_ctl | reads a sealed manifest: a step |
| `controls::Identity` (doc-named) | struct | g_ctl | **API** (D1) | C4 (`ControlRunner::identify` result) | none | g_ctl | |
| `controls::ControlRunner` | trait | g_ctl, `guard_trace_context_start` | **API** (D1) | C4 (`JobHost::controls`) | none | g_ctl | |
| `controls::ensure` | fn | e_ctl | internal | none | held: rigs (`controls_e2e_runs`, `job_orchestrate`, driver crate) | e_ctl | step of `gate_controls` |
| `controls::DockerControlRunner` | struct | e_ctl | internal | none | held: rigs | e_ctl | built by `DockerHost`; no consumer builds it |
| `controls::DockerControlRunner::new` | method | e_ctl | internal | none | held: rigs | e_ctl | takes `ControlContexts` (API, a CLI input) |
| `orchestrate::gate_controls` | fn | g_ctl | internal | none | A (the guard drives it with a fake host: sibling `controls/tests.rs`) | g_ctl (7 tests) | B would run a whole job; `orchestrate_with` reaches it with a fake `JobHost` |
| `schedule::Clock` | type | g_rec, g_decl, rigs | **API** | C4 (`JobHost::clock`) | none | | document |
| `schedule::wall_clock` | fn | rig `job_orchestrate` | internal | none | held: rigs (`job_orchestrate`) | | default of `JobHost::clock` |
| `session::OrchestrateError` | enum | g_rec, g_ctl, g_decl, g_egp, g_ref, rigs | **API** | C4 (`JobHost::gateway`) | none | | document; its codes are also in `codes.toml` |
| `session::record_packages` (doc-named) | fn | g_soc, g_evi, rig `harness_facts` | internal | none (the design names the setting `isolation.record_packages`, not the function) | A (g_soc); held: rigs (`harness_facts`) | g_soc | step; B possible through the cell's `provenance.packages` in a manifest |
| `session::JobSession` | struct | g_egp | internal | none | A | g_egp | |
| `session::JobSession::open` | method | g_egp | internal | none | A | g_egp | |
| `session::cells_of` | fn | g_egs, g_egp, g_ses | internal | none | A (or B through `orchestrate_with` with a fake host) | g_egs, g_egp | step |
| `session::allowlists_of` | fn | g_egp | internal | none | A | g_egp | leaves `HostPort` without a `jobs` anchor (D5) |
| `teardown::TeardownReport` | struct | g_egp (ignored result) | internal | none | A | g_egp | |
| `teardown::JobSession::close` (found here, not in `session`) | method | g_egp | internal | none | A | g_egp | step |
| `runtime::session::recover_job_dir_with` | fn | e_sup, cli:evaluate | internal (D2) | none (doc says "a caller that fits the guard"; no consumer is named by the README or the design) | held: rigs (`job_store`, `gateway`, via e_sup); cli:evaluate A or B | e_sup, cli:evaluate | anchor of `ContainerGuard` |
| `runtime::session::reap_lost_jobs` | fn | g_jrt (B42, re-exec) | internal | none | A (lib re-exec) or B via `supervise_entry` | g_jrt | step of the supervisor |
| `slots::evaluator_slots_dir` | fn | g_eng | internal | none | A (`slots/tests.rs`) | g_eng | named in a doc comment of `evaluation::engine`: not a clause |
| `slots::default_evaluator_slots` | fn | g_eng | internal | none | A | g_eng | |
| `slots::SlotError` | enum | g_ref | **API** | C4 (`EvaluateError::Slots`, evaluation: C1 error) | none | g_ref | document |
| `slots::Holder` | struct | g_eng, g_jst, `session_rig` | internal | none (only `Slots::acquire`, internal, names it) | A (g_eng); held: rigs (`job_store`, `session_rig`) | | |
| `slots::Slot` (doc-named) | struct | g_eng, `session_rig` | **API provisional** (D4) | C4 (`runner::exec::exec_run`) | none | | the runner leaf decides `exec_run` |
| `slots::SlotInfo` | struct | g_eng | internal | none (only `held`, which never runs outside tests) | A or delete with `held` (D6) | g_eng | `dead_code` once narrowed |
| `slots::Slots` | struct | g_eng, g_jrt, g_jst, g_ref, e_ctl, rig `job_orchestrate` | **API provisional** (D4) | C4 (`Runtime::slots`) | none | | the runner leaf decides the field; no method of it is API |
| `slots::Slots::open` | method | those | internal | none | held: rigs (`job_orchestrate`, `job_store`, e_ctl); A (g_eng, g_jrt) | | built by core only |
| `slots::Slots::acquire` | method | g_eng, g_jst, g_jrt | internal | none | A / held: rigs | | |
| `slots::Slots::try_acquire` | method | g_eng, g_jst | internal | none | A / held: rigs (`job_store`) | | `dead_code` once narrowed |
| `slots::Slots::held` | method | g_eng | internal | none | A or delete (D6) | g_eng | `dead_code` once narrowed |
| `view::JobView` | trait | gateway_e2e, e_sup, `FakeJobView` (`test_support/docker_fakes`) | **API provisional** (D2) | C4 (`ContainerGuard::new`, `over_docker`; isolation) | none | | stays while `ContainerGuard` does |
| `view::ChildEntry` | enum | e_gw, `FakeJobView` | **API provisional** (D2) | C4 (`JobView::children`) | none | | |
| `view::JobViewError` | enum | `FakeJobView` | **API provisional** (D2) | C4 (`JobView` methods) | none | | variant in `codes.toml` as internal |

Counts: 52 rows. API 4 (`JobCause`, `Clock`, `OrchestrateError`, `SlotError`); API under D1 6
(`Control`, `idle_s`, `turns`, `Measures`, `Identity`, `ControlRunner`); API provisional 5 (`Slot`,
`Slots`, `JobView`, `ChildEntry`, `JobViewError`); internal 37. Of the 37 internal rows, about 15
are held: rigs (some also B possible), the rest A or B as the table says.

### Unused list (A1: no outside user at all, narrowed, not rows)

Narrowed to the smallest visibility the module needs; those marked (dead) fire `dead_code` once
narrowed and are deleted in their own `refactor` commit (names the live code):

| module | items |
|---|---|
| `dir` | `JobDir::set_state`, `JobDir::write_child` |
| `events` | `JobEvents::health` (dead) |
| `lock` | `JobLock::job` (dead) |
| `lost` | `RecoverReport::{not_lost, starting, already_ended}`, `recover` |
| `orchestrate::caps` | `RunStop`, `LiveRuns::{leave, keys (dead)}`, `CapKind`, `CapKind::stops_live`, `Totals`, `Totals::of`, `caps_crossed` |
| `orchestrate::config` | `check_config` |
| `orchestrate::controls` | `Control::{ALL, name}` (stay API with `Control`, D1), `verdict`, `control_digest`, `is_session`, `fake_spec`, `Scripted` |
| `orchestrate` | `orchestrate` (dead; duplicates `orchestrate_with(.., DockerHost::default())`, the CLI uses `orchestrate_with`; no guard) |
| `orchestrate::schedule` | `Schedule`, `Scheduler`, `Scheduler::{new, live_runs}` (dead), `with_clock`, `run` |
| `orchestrate::servers` | `SERVER_START_WAIT`, `ServerCheckError`, `check_servers` |
| `orchestrate::session` | `image_of` |
| `orchestrate::teardown` | `TEARDOWN_ALLOWANCE`, `TeardownReport::complete` (dead) |
| `runtime::evaluate` | `CancelBridge`, `cancel_bridge` |
| `runtime::reap` | `REAP_BOUND`, `reap_by_pid` |
| `runtime::refusal` | `write_refusal`, `end_job` |
| `runtime::session` | `detach_session`, `become_subreaper`, `ZombieTick`, `ZombieTick::start` |
| `runtime::signals` | `SignalWatch`, `SignalWatch::install` |
| `runtime::sweep` | `ProcMarkerSweeper`, `::{new, with_events}`, `reap_zombies`, `reap_confirmed`, `sweep_orphans` |
| `slots` | `Slots::count` (dead), `read_holder` (dead), the field `Slot::index` is never read |

Also `dead_code`: the variants `lost::RecoverError::Unavailable` and `slots::SlotError::Unavailable`
are never built (`codes.toml` lists them as internal codes); they are not touched.

## Doubts for the maintainer

**D1. Is the `JobHost` closure API?** The CLI's job body calls `orchestrate_with(rt, spec, ctl, host)`
with a `DockerHost`; `JobHost` is C4 through it. Its methods name `OrchestrateError`, `ControlRunner`
and `Clock`, and `ControlRunner` names `Identity`, `Control`, `Measures`, so all are C4. My reading:
API, documented (the criterion's example `EffortLevel`). `JobHost`'s own doc says "the binary builds
the production host; a test builds one over fakes", so no consumer implements it: not C3. If you rule
that `orchestrate_with` is the CLI's private job body and no operation, the whole closure (11 rows)
goes internal and `guard_controls` and the `job_orchestrate`, `wiring` rigs bind to it by A or rigs.
I applied C4.

**D2. The two carry-over anchors (A1).** `recover_job_dir` is the entry point (API, C1 as the
composition of `ps`/`kill`/`watch`: result `RecoverReport`, error `String`). `recover_job_dir_with`
has no consumer and the README and the design do not name it: I find no clause, so it is internal.
Consequences: `RecoverError` has no API signature (D3), so it is no anchor of `SweepError`; but
`SweepError` is named by the isolation README row (C2: "`ContainerSweeper` with its error
`SweepError`"), and `ContainerSweeper::sweep` returns it: it stays unless that row is rewritten.
`ContainerGuard` loses its anchor once `recover_job_dir_with` is narrowed; the README row names it as
"the guard a recovery names", which is the same anchor. Its other API signatures: `JobView`,
`ChildEntry`, `JobViewError`, `LostProof::held`/`JobLock` hang on it. Question: do you want
`ContainerGuard`, `JobView` (3 items), `LostProof`, `JobLock`, `LockState` narrowed with their anchor
(isolation group edit and its README row)? Held in any case: `recover_job_dir_with` is needed by
e_sup (rigs). I narrow nothing of these until you rule.

**D3. Refusal-code guard.** `RecoverError` and `ConfigCheckError` are named only by `guard_refusal_codes`,
which checks every error enum of every group against `docs/contract/codes.toml`. The registry names
the enum (`enum = "RecoverError"`), but the page is hand-kept, not generated by the item: I read it as
no C2. If internal, the guard needs a per-enum unit test beside each enum with the codes as data,
splitting a shared guard across leaves. Who owns the split and the order of the leaves' edits? I
touch only my enums' rows.

**D4. Provisional on `runner`.** `Slots` (named by `Runtime::slots`) and `Slot` (`exec_run`) are C4
only while the runner leaf keeps those. I leave them `pub`, with no docs, until the runner leaf runs;
`Slots`'s methods are internal either way.

**D5. `HostPort`.** `jobs::orchestrate::session::allowlists_of` was its only `jobs` anchor and it is
internal. Remaining anchors are `isolation::gateway` items (the `isolation_gateway` leaf) and
`resolve::steps::egress`'s own: the provisional C4 verdict stands or falls with that leaf.

**D6. Test-only code that is dead outside tests.** `Slots::held`, `Slots::try_acquire`, `SlotInfo`
have a production-free caller set (`guard_engine`, `guard_job_store`). After narrowing they fire
`dead_code` unless `#[cfg(test)]`. Options: A (guard moves in, items `#[cfg(test)]`), or delete the
three with the pool-full assertions. `try_acquire` is held by `job_store` (rigs). I take A unless you
say delete.

## Guard routes and candidate `test_support` helpers

| guards | route | where | needs |
|---|---|---|---|
| g_jor (`LiveRuns`) | A | `orchestrate/caps/tests.rs` | none |
| g_ctl (`gate_controls`) | A | `orchestrate/controls/tests.rs` (exists) | the fake `Host`/`Fake` of `guard_controls` (shared with `controls/tests.rs`'s `World`) |
| g_egp (`JobSession`, `allowlists_of`) | A | `orchestrate/session/tests.rs` | `test_support::docker_fakes`, a `cells_of` builder |
| g_egs (`cells_of`) | A or B | `orchestrate/session/tests.rs` | |
| g_soc (`record_packages`) | A | `orchestrate/session/tests.rs` | |
| g_eng (slots, 2 fns, `try_acquire`, `held`) | A | `slots/tests.rs` | shared with the `evaluation_harness` leaf (it edits `guard_engine.rs`): the coordinator settles it at the merge |
| g_jrt (`reap_lost_jobs`) | A | `runtime/session/tests.rs` (re-exec) | `support/job_runtime.rs` helpers |
| g_rec, g_evj (`children_dir`) | B | stay | `path().join("children")` as data |
| LockState/probe users (cli:*, g_evj, g_jrt) | B | stay | `classify` |
| e_ctl, e_sup, `JobLock::acquire` holders, `JobDir::new`, `wall_clock`, `Slots::open` of the rigs | held: rigs | stay | named in the table |
| g_ref (`RecoverError`, `ConfigCheckError`) | A | D3 | |

Candidate helper: the `Host`/`Fake` pair of `guard_controls` and `World` of `controls/tests.rs`
(`ControlWorld` of `controls_e2e.rs` repeats it: not folded here, it is a rig guard).

## Filter and base counts

Name: `jobs-leaf`. Selects every lib test of `jobs::` and every `it` test of the files that name a row.

```
(package(=candler-core) & kind(lib) & test(/^jobs::/))
| (package(=candler-core) & binary(=it) & test(/^(guard_container_record|guard_controls|guard_declared_inputs|guard_egress_proxy|guard_egress_setting|guard_engine|guard_evaluate_job|guard_job_orchestrate|guard_job_runtime|guard_job_store|guard_refusal_codes|guard_run_evidence|guard_run_exec|guard_run_plan|guard_session|guard_settings_out_of_cell|guard_wiring|guard_container_e2e::(controls_e2e|supervision_gates_e2e))::/))
| (package(=candler) & binary(=it) & test(/^(guard_cli_e2e|guard_cli_evaluate|guard_cli_kill|guard_cli_kill_live|guard_cli_observe|guard_cli_run|guard_cli_surface|guard_registry)::/))
```

Base (`1df6faac`, `cargo nextest list`): **605** tests: 102 lib, 325 `candler-core::it`, 178
`candler::it`; 31 of them `#[ignore]` (5 lib, 18 core `it`, 8 `candler::it`). `jobs::runtime::sweep`
and `jobs::orchestrate::controls` account for the lib ones.

## Estimate of joint 2

The narrowing is mechanical for 56 + 34 items (about 20 files). The cost is the guards: 18 route A
(8 files into `tests.rs`), 8 route B edits across `candler`'s CLI guards, and 15 rows held for the
rigs. Real Docker: none of my edited guards moves (e_ctl and e_sup are held), so no Docker run is
needed unless D2 or D3 rulings change that.

---

# Joint 2: what was done

Commits on `test/pub-class-jobs`: `598e4d54` (R-DEAD), `9e8a8a53` (narrowing, with the
`BREAKING CHANGE:` footer listing the items), the one-line restore of `lost::recover` and this report.

## Dead code deleted (own `refactor` commit)

| Item | Live code it duplicated |
|---|---|
| `orchestrate::orchestrate` | `orchestrate_with(.., DockerHost::default())`, which `candler supervise` calls |
| `JobLock::job` | `JobLock::dir().job()` |
| `LiveRuns::keys`, `Scheduler::live_runs` | none: no reader of the table's keys or of the scheduler's table existed |
| `Scheduler::new` | `Scheduler::with_clock(.., wall_clock())`, which the only caller uses |
| `TeardownReport::complete`, `Slots::count`, `JobEvents::health` | none (no caller anywhere, tests included) |

`read_holder` is not dead: `Slots::held` calls it, and `held` stays (see below).

## Guards moved or rewritten, each seen red once

| Guard | Route | Now | Red run (Bite) |
|---|---|---|---|
| `b34_run_entering_after_a_stop_hears_it` | A | `jobs::orchestrate::caps::tests`, key from `test_support::ids::run_key` | `LiveRuns::enter` seeds the channel with `None`: FAIL; restored: PASS |
| `e2_default_evaluator_slots_follow_the_cpu_count` | A | `jobs::slots::tests` | `cpus / 2` replaced by `cpus`: FAIL; restored: PASS |
| `ConfigCheckError` cases of `r1_every_wrapper_answers_...` | A (D3) | `jobs::refusal::tests::a_config_check_error_answers_with_its_own_code_or_the_wrapped_one`, expected codes as data | the `Check` row's code changed: FAIL; restored: PASS. A first mutation (`config_answer` returning the wrapper) did not bite, because the `Refusal` impl of the macro answers the same way; the Bite line now names the mutations that do |
| `guard_detach` (`JobEvents::append`) | B | calls `EventSink::emit` | `emit` returns at once: `e1_detach_reports_a_job_that_ends_at_once_as_started` FAIL; restored: PASS |
| `children_dir` users (3 files) | B | `path().join("children")` | none (a path join; the layout is asserted where the directory is read) |

`guard_refusal_codes.rs` keeps every other group's cases; its `delegates` loop skips `ConfigCheckError`
with a comment naming the new unit test. `RecoverError`'s cases stay in it (D3: internal once the rigs
leaf narrows it; the supervisor said D2 narrows none of the chain here).

## Narrowed

About 50 items went from `pub` to `pub(crate)`/`pub(super)` (the footer of `9e8a8a53` lists them). The
oracle was the compiler over `--workspace --all-targets` on macOS and on `x86_64-unknown-linux-gnu`.

## Held (stay `pub`)

"held: rigs", each with the rig and whether route B could reach the property:

| Rows | Rig | Route B reaches it? |
|---|---|---|
| `gate_controls`, `JobSession::{open,close}`, `allowlists_of`, `TeardownReport`, `cells_of`, `record_packages`, `ensure`, `DockerControlRunner(+new)`, `wall_clock` | `job_orchestrate` (`Rig`, `FakeHost`, `FakeGateway`), `run_plan::Facts`, `session_rig` | the rigs build a `JobSession` by hand to put a fake host under a real job: only the rig can; `orchestrate_with` takes the host, but each guard asserts one step of it, so an end-to-end rewrite would be the rigs leaf's rebuild |
| `JobDir::new`, `control_dir`, `Slots::open`, `acquire`, `try_acquire`, `Slot`, `Slots::held`, `SlotInfo` | `job_store`, `gateway`, `session_rig`, and `guard_engine`'s watcher of the engine's slot files | `held` is read by a guard that watches a live `evaluate` from outside; moving it into the lib needs the engine rig, which is another leaf's |
| `ZombieTick`(+`start`), `become_subreaper`, `sweep_orphans` | `guard_job_runtime` b33, Linux-only (`cfg(target_os = "linux")`), which I cannot run here | no |
| `lost::recover` | none: kept `pub` because the public docs of `ContainerSweeper` (isolation, not mine to edit) link to it, and `cargo doc -D warnings` fails otherwise | n/a |

"held: runner": `Slots`, `Slot` (D4), kept `pub` and undocumented; the runner signatures of
`evaluation` name them.

D2 chain, one block for the rigs leaf (nothing narrowed, `isolation` not edited): `recover_job_dir_with`,
`RecoverError`, `ContainerGuard`, `JobView`, `ChildEntry`, `JobViewError`, `LostProof::held`, `JobLock`,
`LockState`, anchored by `supervision_gates_e2e` through the `job_store` and `gateway` rigs.
`SweepError` stays API.

## Docs and README

The API rows (`JobCause`, `Clock`, `OrchestrateError`, `SlotError`, `Control`, `Measures`, `Identity`,
`ControlRunner`) already carried doc comments; `cargo doc -D warnings` passes. `crates/candler-core/README.md`
§Public modules has a `jobs` row for what the CLI needs.

## Observation: `JobHost` is a test seam in the signature of an operation

`orchestrate_with(rt, spec, ctl, host)` is the job operation (C1). Its last argument, the `JobHost`
closure, exists so tests can put a fake docker under a real job, and the signature makes it a public
type (C4). This is a design note, not a change: if the seam were a cfg(test) entry beside a host-less
public operation, `JobHost` and its closure type could become private.

## Counts

Filter `jobs-leaf` (unchanged), 606 tests at the tip against 605 at the base:

| Binary | Base | Tip | Why |
|---|---|---|---|
| `candler-core` lib | 102 | 105 | +`b34`, +`e2` (moved in), +`a_config_check_error_...` (new, split out of a case table) |
| `candler-core::it` | 325 | 323 | -`b34`, -`e2` (moved out) |
| `candler::it` | 178 | 178 | |

31 ignored on both. The run at the tip: 185 selected non-ignored tests, 182 passed, 3 failed
(`guard_wiring::wiring_stop_*`, "exec timed out" under the load of other agents' builds); all four
`wiring_stop` tests passed when run alone.

## Gates

`cargo check --workspace --all-targets` clean; clippy `-D warnings` clean; `RUSTDOCFLAGS="-D warnings"
cargo doc -p candler-core --no-deps` clean; `cargo check --target x86_64-unknown-linux-gnu --workspace
--all-targets` clean; `git diff test/pub-classification -- .config/ .github/` empty.

## Deviations

- `Slots::held`, `SlotInfo` and `try_acquire` are not `#[cfg(test)]` and not deleted (D6): a guard outside the
  lib reads `held`, and `try_acquire` is used by the slots guards of `guard_engine`; moving them is the
  rigs-or-engine leaf's. I did not check whether `try_acquire` duplicates `acquire`: left for that leaf.
- `lost::recover` stays `pub` for the reason above.
- Route A for `gate_controls`, `JobSession`, `cells_of`, `record_packages`, `reap_lost_jobs` was not done:
  their guards are built on the rigs.

## CI edits for Eliott

None: no real-Docker guard moved, so `.config/nextest.toml`, `.config/e2e-guards.txt` and
`.github/workflows/container-e2e.yml` need no edit.

---

# Joint 2, verifier nits

- **Bite of the moved `ConfigCheckError` test.** Neither route alone bites: the `Driver` arm of
  `config_answer` answering with the wrapper (`Driver(_) => error`) leaves the test green, because the
  wrapper's own `Refusal` impl is a `delegate` row and gives the wrapped code; making the `Driver` row a
  coded row alone is green too, because `config_answer` hands the walk the wrapped error. Both together are red.
  Also red alone: the code of the `Check` row changed, and the side of the `Check` row changed to
  `Experiment`. The Bite line says so.
- **Registry check restored.** The test now reads `docs/contract/codes.toml` as data and asserts, before the hand-written
  expectations, that the `(code, side)` pair the walk finds is a row of it. With the `Check` row's side changed
  to `Experiment` it is red (`jobs.config_check_failed (experiment) is no row of codes.toml`).
- **`JobEvents::append`** is `pub(crate)`. It had outside callers, all tests: the three `candler` CLI guards
  (`guard_cli_e2e`, `guard_cli_kill`, `guard_cli_observe`) now write their events through `EventSink::emit` (route B).
- **`JobEvents.failure` deleted** (R-DEAD): write-only state since `health` went. `emit` now drops a failed write
  (`let _written = ...`), which is what it observably did; nothing read the failure.
- **README `jobs` row** now names `launch` (`mint_job_id`, `own_identity`, `spec_digest`), `TEARDOWN_BOUND`,
  `DockerHost`, `EnvSecrets`, `JobEntry` and `JobServices`; `JobLock` and `LockState` are left out (held internal).
- **`Measures::from_manifest`: held: rigs.** Its only outside user is `guard_controls.rs:99`, the `Fake`
  `ControlRunner` of the `job_orchestrate`/`guard_controls` rig, which builds a `Measures` as a runner would. Route A
  would move the rig; route B cannot reach it, since core builds `Measures` only inside `DockerControlRunner`, which
  needs Docker. Kept `pub` for the rigs leaf (R-CTOR: a consumer never builds one, so it is internal once the rig goes).
