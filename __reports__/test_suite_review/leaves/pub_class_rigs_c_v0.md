# pub classification, leaf `rigs` (joint 2, Agent C)

Share: D-R7 (process start oracle), R7, R8, the upward edge of the harness crates. R4 is not done (see Doubts).

## Made private (each in its own refactor commit with a BREAKING CHANGE footer)

| Item | Commit |
|---|---|
| `supervise::platform` (module) and `process_start` | 591a9e1e |
| `jobs::lock::LockState`, `JobLock::probe` | 4c6eb984 |
| `runner::exec::gather::collect_files`, `runner::evidence::OutputDigest` | d994c731 (see Doubts: it also carries the test split) |

## Left `pub`, with reason

- `ZombieTick`, `become_subreaper`, `sweep_orphans`: the red run of b33 needs Linux.
- `JobLock::acquire`, `JobDir::new`, `ContainerGuard`, `destroy_lost`, `destroy_network_lost`, `NetworkName::*`, `ClientEnv`, `recover_job_dir_with`: still named by files of Agents A and B (`guard_job_store`, `guard_run_plan`, `supervision_gates_e2e`, the `DockerGateway` family). My users are gone; the verdict is theirs after the merge.
- R4 `harness_facts` and its producers: not touched (Doubts).

## What replaced what

| Was | Now |
|---|---|
| `process_start` as oracle | `candler_test_std::start::of` (new): `/proc/<pid>/stat` field 22 and boot_id on Linux, `ps -o lstart=` plus `date` on macOS (whole seconds; `unsafe` is forbidden, so no libproc). Bridge to records: `src/test_support/start.rs` (T4). |
| `JobLock::probe` / `LockState` in guards | `candler_test_std::lock::is_held`: an `flock` try on the job's `lock` file. |
| `kill_e2e` cleanup through `ContainerGuard`, `LostProof`, `NetworkName` | exact ids from `docker`, networks named by the design's rule, removed by id on drop. |
| `interrupt()` in `guard_cli_evaluate` built a `ChildRecord` and used the Supervisor | `kill -INT`, as a terminal does. |
| Forged-group guard in `guard_supervise` (forged `pgid` on a template record) | a perl child that `setpgid`s into the test's group, so the true record has `pid == pgid` and the OS says another group. |
| Core `collect_files` in the three driver crates' conformance tests | candler-harness-claude-code and -opencode assert the file globs of `collect` as data; candler-harness guards the suite's own oracle with a 20-line stand-in collector; core guards the composition in a lib test with both real drivers (`gather::tests::collect_files_keeps_the_agents_files_under_each_real_driver`). The three driver crates lost `candler-core` from their dev-dependencies. |

`candler-test-driver` was not needed in a core lib test.

## Red runs (one mutation at a time, restored from a copy in scratch)

| Guard | Mutation | Result |
|---|---|---|
| `start::guard_start_ticks_come_from_field_22_after_the_last_paren` | `split_once` for `rsplit_once`; `nth(18)` | red, red |
| `start::guard_start_reads_a_live_process_and_no_other` | reader always returns a fixed `Start` | red |
| `lock::guard_lock_probe_reads_held_and_free` | `WouldBlock` read as free | red |
| `guard_supervise::reap_refuses_a_record_whose_group_the_process_does_not_lead` | `else if false && group_of(pid) != ...` in `reap.rs` | red (`None` for `Some(GroupMismatch)`) |
| `kill_e2e::b40_kill_all_destroys_lost_jobs_containers` (Docker) | `kill` loop takes the first target only | red at the container assertion; green before and after |
| `gather::collect_files_keeps_the_agents_files_under_each_real_driver` | `collect_files` ignores `!` globs | red |
| `guard_layout::opencode_collect_leaves_out_what_it_lays_out` | the driver drops the workspace exclusions | red |
| `conformance_shapes::conformance_refuses_a_broken_driver` | stand-in collector ignores exclusions | red at the `Keeps { leaves_out: true }` line |

## Docker

One guard, `b40_kill_all_destroys_lost_jobs_containers`, three runs under the campaign lock (green 15.6 s, red 3.2 s, green 15.1 s). The lock was released with `rmdir`; no container or network of mine remains.

## Merge points with Agent B

`tests/it/support/supervision_gates.rs` (`marked` takes `&[(u32, Start)]`) and `tests/it/guard_container_e2e/supervision_gates_e2e.rs` (`of(agent_client)`): minimal edits so the build holds after `process_start` went private.

## CI edits

None.

## Doubts

1. R4 (`harness_facts`, `guard_harness_facts`, 12 guards, `guard_run_evidence`'s two uses) is not done. The map sizes it medium-large: both guards link the claude-code driver and compare against values recorded at cf3de30; route B means rewriting each producer's guard (`agent_argv`, `census`, `run_values`) through `Isolation::create` and a run. That does not fit what is left of the budget; it is a leaf of its own. Options: (a) a later leaf for R4 alone; (b) hold `harness_facts` as the one rig that stays `pub`, since it names the driver crates that core dev-depends on.
2. Commit d994c731 carries both the test split of the harness crates and the narrowing, under a refactor subject. The first commit message was refused by the hook (73 characters), and the second `git add -A` took the whole tree. I did not amend, as told. The code is correct at each step that matters; only the split of the history is off.
3. `Setup::collector`, `Case::agent_wrote` and `harness_wrote` in candler-test-driver are now used only by the stand-in in candler-harness. They could be removed with that guard if the oracle check is judged not worth its stand-in.
