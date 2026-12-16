# Test-suite review: verdicts per test (v0)

Date: 2026-12-16

---
type: findings
topic: test_suite_review
date: 2026-12-16
version: v0
prior-version: none
key-metric: tests with a non-keep verdict: about 150 of 862 (prior: N/A, delta: N/A)
decision-required: confirm
---

## Headline Result

metric: tests or groups whose verdict is not "keep as is"
value: about 150, in about 70 rows below
unit: tests
prior: N/A
direction: new

This file is the evidence behind
[00-findings_suite_review_v0.md](00-findings_suite_review_v0.md) and the backlog for campaign 2.

**How to read the tables:**
- **Camp.** names the campaign that acts on the row. "1" is the roadmap in
  [02](02-architecture_consolidation_plan_v0.md). "2" is the backlog planned after it.
- **Verdicts:** keep / merge into X / rewrite (event or ordering fact) / move scope / delete.
- A file whose tests are all sound guards gets one "keep" row.
- **Verify before acting** marks a claim a reviewer made from doc comments or names, without reading
  the body. The leaf that acts checks it first.
- Each removed guard's commit must name the guard that still covers its fact.

**Roles:** *guard* holds an expected behaviour; *confirm* checked one step and outlived it; *probe*
answered a question and should have been recorded, not kept. "Re-exec entry" marks a `#[test]` that
only serves as a child process: it is not a guard.

## Results Tables

### Timing sites (all crates)

| Site | Kind | Replacement | Camp. |
|---|---|---|---|
| `controls.rs::verdict` close window, `least_yield_ms`, `CLOSE_TOLERANCE_MS`, `C1_JOB_MS` | product verdict on mixed clocks | delete. `turns`, `nothing_pending`, `end == closed` and `close_forced == false` remain. The idle wait stays held by `session_close_follows_the_turns`. | 1 |
| `guard_controls::controls_refuse_a_broken_harness_only`, rows "c2 closes 1.5 s late" and "c2 closes before idle_s"; the c1 row's `yielded_at_ms: 400` | rows pinning the window | delete the two rows and keep the `close_forced` row, which carries the real Bite | 1 |
| `guard_session::session_close_wired_through_the_run_loop` (9.2 s) | elapsed bound 1.0–1.4 s | ordering fact: `result` before EOF, EOF once, never while pending, never under `none`, with `idle_s` 0 or 1 | 1 |
| `guard_session::session_measures_by_how_the_session_ended` (20.6 s) | 11 serial rows; the "closed" row has `yielded < floor + 2000` | one test per row, no window, event-gated stub steps, short wall | 1 |
| `guard_supervise::the_deadline_counts_from_the_spawn` | `after_call < 1.7 s` | spawn with the deadline, never `wait`, poll `gone(pid)`; then `wait` returns `Ended::Deadline` at once | 1 |
| `guard_supervise::a_grandchild_holding_the_pipe_does_not_hold_wait` | `took < 4 s` | assert `wait` returned while the grandchild is alive; keep `took >= 1.5 s` | 1 |
| `guard_supervise::a_sweeper_that_overruns_the_grace_is_not_waited_for` (`Slow`, 2 s sleep) | sleep-sync plus elapsed bound | a latch released after `stop` returns; the oracle is the "timed out" outcome | 1 |
| `guard_engine::e2_one_evaluator_slot_serialises_requests_and_two_overlap` | overlap inside `@SLEEP@ 1.0` | rendezvous between the two evaluators; judge the one-slot arm by line order | 1 |
| `guard_container_record::stop_that_races_the_clients_own_exit_is_still_a_stop` (4.6 s) | fake exits 2 s after the cancel | release file written after the cancel | 1 |
| Python `test_guard_isolation.py::late_select` | `time.sleep(0.5)` | wait for the child's exit before returning `[]` | 1 |
| `guard_ingest::i4_a_killed_ingest_resumes_to_the_fresh_store` (9.7 s), `i4_nothing_half_written_is_a_record` | kill timed against progress | delete. Covered by `guard_run_exec::b30_sealed_layout_and_done_last`, `guard_run_plan::b26_resume_deletes_nothing_and_numbers_attempts` and `guard_ingest::i4_an_unsealed_run_is_replaced` | 1 |
| `container_run_e2e::b08_self_expiry` | `took < 40 s` | exit code 124 only | 1 |
| `i8_e2e::i8_canary_never_reaches_the_agent` (106 s) | 100 s hold plus `arrived.elapsed() < DELAY_SECS - 5` | release file, on the precedent of `exit_on_done_file`, touched after the end seek | 1 |
| `support/job_runtime.rs::all_gone`, `guard_supervise::all_gone` | 5 s hang deadline after a kill | raise to 30 s (returns at once on success) | 1 |
| `guard_protocol_client` deadlines, `cli_kill_live` bounds, e2e `until_running`/`wait_ready`, `wait_for` helpers, `guard_ingest::killed_store` | hang deadlines or product inputs | keep | — |

### Cost without timing (grace-driven waits and rebuilt fixtures)

| Test or group | s | Cause | Verdict | Camp. |
|---|---|---|---|---|
| `guard_wiring::wiring_stop_execs_in_the_container_with_the_observed_id` | 87 | 4 serial rows, each a fake client (`sleep_s: 30`) stopped through `OpenCodeDriver`'s 10 s grace twice. **Verify before acting**: read the fake client script first. | split per row on the grace wrapper and a release-gated client; the child-session row is a pure driver rule and moves to the driver guard | 1 |
| `guard_container_record::stopped_run_has_its_agent_recorded_before_the_hook_sweeps` | 10.4 | one full stop with `sleep_s: 30` | same wrapper and client; event barrier | 1 |
| `guard_known_truth` (6 tests) | 1271 | Monte Carlo over full `Report` builds | split by layer (02 §Known truth); delete `kt_h0_one_block_nominal`; fix the binary Bite | 1 |
| `guard_stats::t2_family_wise_error_holds_under_h0` | 8.4 | simulates a theorem; `t1_holm_matches_the_second_engine` catches the identity Bite | delete | 1 |
| `guard_stats::t2_power_is_found` | <1 | oracle is `fisher_two_sided`, the code under test | delete, with `power.toml` | 1 |
| `guard_engine` (13), `support/job_evaluate::EvalRig`, candler `guard_cli::sync_environment`, `support/seam::sync_environment` | ≈ 50 | `uv sync` and a hand `ready` marker per test | env cache through the production preflight step (02 §Support) | 1 (support) |
| `guard_run_context` (12), `guard_comparability` (2), `guard_seams` (3) | ≈ 48 | mini corpus imported per test | template store, copied for tests that mutate it | 1 (support) |
| `guard_golden_design` `gd_comparisons_shape`, `gd_readings` | 26 | 240-run store seeded per test; both subsets of `gd_agrees_with_second_engine` | build once; fold in as asserts | 2 |
| `guard_run_context_files::the_file_rule_decides_the_paths_and_the_digest` | 18 | one `candler run` per case | one run leaving the union under per-case directories | 2 |
| `guard_cli_evaluate` (13) | 52 | `uv` env per world | the shared env cache; merge `e1_evaluate_of_a_failed_job…` into `r2_a_refusal_raised_in_the_job…` | 2 |
| `guard_cli_surface::u1_each_verb_runs_from_an_unrelated_directory` | 13.5 | a full world per verb row | lazy worlds; drop rows that duplicate `b35` and `e1` | 2 |
| `guard_image` a1, dockerfile edit, `t4_equal_locks_one_build`, `t4_distinct_locks_two_images` | 17 | full image service per key question | one pure table over the env-key function; keep `b05` | 2 |
| `primitives::name_and_session_classes_hold_exactly_the_characters_the_parser_refuses` | 14.6 | 1.1 M validator calls | one validation of the allowed string plus about 30 excluded code points | 2 |
| `guard_signal::no_control_call_parses_a_shared_marker_literal` | 2.6 | scans source text | private constructor or clippy `disallowed-methods`, then delete | 2 |
| `guard_reader` (claude-code) | 2.5 | 11 streams decoded per test | load once per binary | 2 |

### Docker e2e tier (container-e2e job)

| Guard | Only the real thing answers | Verdict | Camp. |
|---|---|---|---|
| b06, b09, `agent_create_then_attach`, b17, b18, b37, b36, `egress_allowlist…`, `controls_e2e…`, `graded_run_sees_trace`, `opencode_real_binary…`, `experiment_environment_serves_live_mcp_tools`, `control_each_kind…`, x1 prune, `workspace_file_reads…`, `trace_context_gateway…` | kernel, network, TLS, real harness, or holding a fake to reality | keep | — |
| `b12_sweep_scope` | the same scoping `destroy_verifies_by_one_inspect` asserts with a sharper Bite | merge into `destroy_verifies` | 1 |
| `parity_one_installed_server_one_traced_call` | stamp origin, already asserted by `graded_run_sees_trace` on both harnesses | merge into `graded`, adding the `mcp.*` and rendered-file rows | 1 |
| `opencode_probe_reads_each_real_base_image_version` | same Bite as `control_each_kind` | merge as its `opencode` row | 1 |
| `egress_proxy_never_resolves_a_listed_host_to_itself` | docker's resolver; rebuilds the gateway image | merge as a row of the egress guard | 1 |
| `x1_env_image_without_requirements_has_only_seed_packages` | close to a uv self-test, but cheap | fold into x1 prune if they share a context | 2 |
| `b13_client_killed_container_gone` | little beyond `agent_create_then_attach`'s stop row. **Verify before acting.** | fold if the stop row runs the same hook | 2 |
| `b40_kill_all_destroys_lost_jobs_containers` | the CLI loop is not a daemon fact | keep the network-order and bystander rows; the loop moves to `guard_cli_kill` | 2 |
| `guard_harness_check_refuses` | each harness check on two payloads | run in the control container instead of four jobs | 2 |
| `guard_agent_config_e2e` (68 s) | harness loads the texts; hook blocks the shell | trim rows lower guards own; split per harness | 2 |
| `server_that_exits_refuses_the_job_in_docker` | docker's stdin semantics | keep; rename, since it guards the probe | 2 |
| `supervisor_child`, `kill_live` | re-exec entries | not guards; see the leave-level table | 2 |

The e2e CI changes in campaign 1:
- The 4 unlisted guards come into a guard list generated with `cargo nextest list` and diffed in
  Gates; the PASS-grep goes.
- The job gets a rust-cache.
- `i8` and `parity` move from global `docker ps -aq` diffs to label scope.
- Guards are grouped by resource: real-harness runs serial, core guards up to 3 at a time.

### Analysis, statistics, import (candler-core and CLI)

| Test or group | Verdict | Reason | Camp. |
|---|---|---|---|
| `guard_known_truth::kt_h0_binary_nominal` | rewrite at the statistic layer | its stated Bite (Fisher for the mid-p) is not on its 4-cell path | 1 |
| `kt_power_at_0_2` | statistic layer, with a real power bound | asserts only power > alpha | 1 |
| `kt_h0_weighted_nominal`, `kt_h0_weighted_continuous` | merge, 300–500 trials, one comparison | the tie rule is pinned exactly by `p_counts_the_observed_once`; the unused `plan.other` comparison doubles the cost | 1 |
| `kt_simpson_blocked_holds` | keep at report level, 100–300 trials | the only test that sees blocks assembled | 1 |
| guard_stats t1/t3, guard_stats_cmh, _exact, _resampling, _blocking | keep | independent second-engine and exact oracles | — |
| guard_analysis_report (23) | keep; parse `cmh.toml` once; merge `c6_reading_effect_or_inconclusive` into `c6_cmh_reading_follows_the_odds_ratio_interval` | assembly facts with hand counts | 2 |
| `guard_engine::e1_engine_emits_one_outcome_event_per_committed_record` | delete unless a distinct failure is named | `guard_evaluate_job::e1_…` holds it at the consumer's scope | 2 |
| `guard_import_mini` `mapping::the_mapped_records_are_the_oracle_rows`, `…runs` | merge into the store-level oracle test | one fact at three scopes | 2 |
| candler `guard_analyze` `a1_the_json…`, `a1_the_csv…`, `c6_json_and_csv_name_the_test_and_blocks` | one format test (keys, CSV columns, exit, cwd) | the numbers are held by core `a1_arms_equal_the_hand_counts` and `guard_stats` t1 | 2 |
| candler `guard_analyze` `a2_a_refused_pair…`, `a1_a_cell_in_two_classes…`, `g10_a_run_manifest_1_store_is_refused` | delete. **Verify before acting.** | held by core `a2_a_refused_pair_keeps_its_rates_and_cause`, `a2_a_cell_in_two_classes_is_tallied_per_class`, schemas `a_version_one_manifest_is_refused_with_the_way_out` | 2 |
| candler `guard_analyze` `a3_several_versions…`, `a3_a_bare_version…`, `r2_a_mixed_store_prints_as_a_record` | merge into one | one store, one refusal | 2 |
| candler `guard_analyze` `c6_one_factor_store_keeps_todays_output` | move the mid-p vector to core if missing, then delete | second-engine statistics through the binary | 2 |
| candler `guard_analyze` g2–g5 | move in-process to core (plan to treatment record to analysis) | the launcher and fake docker add nothing to the factor-shape claim | 2 |
| candler `guard_analyze` g1, g7, g5 with `guard_cli_run` t3, no-skill, reference × models | one run checked both ways | the same experiment is run twice | 2 |
| candler `guard_analyze_golden` A4 (ignored) | delete. **Verify before acting.** | re-derives core `guard_golden` facts; the oracle files may then have no consumer | 2 |
| `tests/vectors/stats/coverage.toml` | delete with its generator entry if orphaned. **Verify before acting.** | no Rust consumer found by name | 2 |

### Resolution, planning, configuration, context (candler-core)

| Test or group | Verdict | Reason | Camp. |
|---|---|---|---|
| `guard_harness_facts::harness_env_claude_code_argv_equals_cf3de30`, `harness_census_equals_cf3de30_on_every_fixture`, `harness_resolution_comparable_equals_cf3de30` with `fixtures/harness_baseline/` | delete, or rewrite the argv row with a hand oracle | migration confirms; the oracle was "recorded at cf3de30 by the same producer" | 2 |
| `guard_build_context::guard_build_context` | rewrite with an independent literal, or delete | snapshot "taken from the code before the walkers merged" | 2 |
| `guard_run_plan::t3_a_file_plans_the_bodies_it_always_planned`, guard_seams `cell_digest.toml`, schemas `guard_cell_digest` | one owner of the cell-digest literals | pinned in three places | 2 |
| `guard_resolve_surface::b20_budget_split_and_expiry` | digest half merges into guard_resolve; `to_caps` half becomes a unit test in `experiment/budget.rs`; file deleted | duplicate plus wrong scope | 2 |
| `job_caps_and_replicates_are_settings…`, `settings_out_of_cell_fixed_setting…`, the `is_setting` assertion | one setting-against-value table | one behaviour, three tests | 2 |
| four declared-input leak tests | one test at run-evidence scope | overlap each other and `guard_run_evidence::b24_digest_equal_output_is_a_leak` | 2 |
| `guard_run_plan::b3_other_seed_other_order` | merge into `b3_plan_runs_uses_the_experiment_seed` | same behaviour | 2 |
| `guard_egress_setting::plan_render_*` | move to guard_egress_proxy; cite the nginx doc for the literal | proxy rendering, not the setting | 2 |
| `guard_build_context::opencode_collect_stores_the_files_the_agent_wrote` | move to the harness-wiring guards | unrelated to the build context | 2 |
| guard_session's 6 resolve and plan tests (`session_resolve_table`, `…settles_each_cell`, `…cannot_honour`, `an_unnamed_effort_or_mode…`, `every_claude_code_permission_mode…`, `session_profiles_table…`) | move to guard_resolve, guard_agent_config, guard_harness_facts | the consumer is `plan_runs`, not the run loop | 2 |
| `guard_refusal_codes::r1_every_variant_code_equals_its_row`, schemas `c2_codes_stay_stable…`, CLI `r1_the_binary_rows_equal_codes_toml`, `contract_pages/refusals.rs` readers | one `codes.toml` reader and one comparator in candler-core | three readers against the single-reader rule | 2 |
| `r1_every_error_enum_is_coded_or_internal` | move the classification into `codes.toml` | reads `__roadmap__/m3-lean-cli/refusal_scope.tsv`, so a guard depends on a frozen roadmap | 2 |
| `wrapped_cases()` (about 500 lines) | a check in the `refusal_table!` macro | grows with every `delegate` row | 2 |
| guard_run_context (12), guard_declared_inputs (4), guard_resolve (4) | add the missing Bite lines | no Bite stated | 2 |
| labels "gate 1/4/5", R1/R2, G2, C45–C59 in doc comments | reword to behaviour | roadmap references | 2 |
| `tests/vectors/platform_inventory.toml` | restore its guard or mark the file as documentation | its guard was deleted in 4986d268 | 2 |
| two files named `guard_registry` (core and CLI) | rename one | ambiguous | 2 |
| all other files of the slice | keep | sound guards, hand oracles | — |

### Runtime, supervision, isolation without Docker (candler-core)

| Test or group | Verdict | Reason | Camp. |
|---|---|---|---|
| `guard_session::session_hooks_leave_the_run_as_it_is` (8.2 s) | shrink: small `idle_s`, no 4 s wall | a file-tree difference | 1 |
| `a_linked_hook_log_is_not_archived`, `an_oversized_hook_log_is_not_archived` (4.1 s each), with `session_census_names_the_instruction_files_the_hooks_saw` | the two refusals become one table; keep census | one rig, different injected log | 1 |
| `guard_supervise::the_ladder_signals_exactly_the_group_it_spawned` (4.7 s) | delete after a mutation check | likely subsumed by `a_stopped_child_reports_each_step_in_order` and `reap…` | 2 |
| `supervise/platform.rs` unit tests `proc_stat_reads_field_22_after_the_last_paren`, `proc_stat_refuses_a_line_that_is_not_a_stat_line` | delete | strict subset of `guard_signal::s4_proc_stat_reads_every_field_for_any_command_name` | 2 |
| `guard_job_orchestrate::t3_spec_has_no_levels_key`, `t3_a_spec_with_one_resolution_is_refused`, `t3_an_old_spec_holding_levels_is_refused` | delete; keep at most the `levels` one | a struct snapshot, and compat for no consumer | 2 |
| `guard_census_gateway::census_gateway_denied_shell_is_offered_in_no_request` | move to the OpenCode harness, or delete | its Bite swaps a fixture, not code | 2 |
| `census_gateway_verdict_never_takes_a_gateway_list_for_another_source` | move to guard_comparability | a comparability verdict | 2 |
| `jobs/orchestrate/session.rs::the_configured_ca_reaches_the_upstream_and_unset_leaves_the_system_bundle` | delete | close to a mock echo; `guard_upstream_ca` holds the fact | 2 |
| `guard_container_record::env_reaches_the_harness_process` | move to guard_harness_facts or guard_wiring | plan-to-process environment | 2 |
| guard_container_record destroy-on-failure cases | one table | same fake, different failing step | 2 |
| `guard_container_run::control_kind_flags_and_limits` | keep; say in the doc that the oracle is a hand-copied argv | only `--read-only` and `HOME` are backed by e2e | 2 |
| `fixtures/README.md` "never an argv oracle" | correct the README | several guards use the argv log as their oracle | 2 |
| guard_controls `controls_record_is_reused…`, `controls_never_model_reaches_the_verdict`, `controls_recorded_on_the_session_run` | keep | unaffected by the window | — |
| guard_supervise (other 14), guard_signal (others), guard_container_guard, guard_container_stop, guard_run_exec, guard_detach, guard_secrets_step, guard_upstream_ca, guard_assert_clean, guard_egress_proxy | keep | real OS facts or hand oracles with positive controls | — |

### Schemas and harness crates

| Test or group | Verdict | Reason | Camp. |
|---|---|---|---|
| the serde round-trip clause of `primitives::assert_accepts` | delete the clause | set-then-get for every row of every `text_type!` | 2 |
| `generate::serde_json_keeps_keys_sorted` | delete | framework self-test; drift catches a flip | 2 |
| `primitives::run_key_counters_state_their_32_bit_limit_in_the_schema` | delete | a `$comment` literal the drift test holds | 2 |
| `outcome_cause_kind_names_the_wire_key` | delete | accessor against its literal | 2 |
| `generate.rs` bless-helper message and order tests (6) | delete, or fold into one tempdir test | any wrong order flips the byte-for-byte drift test | 2 |
| `generate::generated_schema_validates_what_a_writer_emits` | delete | superseded by the differentials | 2 |
| `primitives::every_text_pattern_ends_with_the_engine_neutral_anchor` | merge into `no_published_pattern_depends_on_the_regex_engine` | one fact, three tests | 2 |
| "list form refused" in `primitives`, `guard_wire_shapes`, `guard_execution_wire` (250 lines), `guard_trace_wire`, `outcome_properties`, `outcome.rs`, `guard_evaluator_protocol` | one registry-driven test of `object_only!` | one macro, seven guards | 2 |
| four "read line, write line, equal" event-kind tests | one table | one shape | 2 |
| `outcome_a_mutated_generated_record_is_refused…` proptest (2.2 s) | delete | re-applies the hand `MUTATIONS` list | 2 |
| valid-record proptest | about 32 cases | the generator is the independent oracle | 2 |
| `outcome.rs` units duplicating `outcome_properties` (unknown fields, list form, null, integer literal) | delete the units | `it` covers both readers | 2 |
| 19 synthetic outcome fixtures and their two coverage tests | generated per-variant records | the fixtures exist to be covered | 2 |
| `guard_refusal::c4_the_sample_rows_hold` | delete | checks the oracle with a copy of the oracle | 2 |
| `guard_refusal::c3_*` (3 places), `c1_sides_and_codes_are_written…` | keep the differential; fold the rest | one fact | 2 |
| `guard_mcp_server` | shared vector file replayed by the schema and by `candler_harness::mcp::read`; delete the accepts subset | claims both readers agree but never calls `read` | 2 |
| golden corpus "exactly six apply to with_skill" | delete | the source hash is pinned; the count follows | 2 |
| `patterns/probe.py`, `probe.mjs` | record their verdicts in `cases.toml` or delete | probe outputs never recorded | 2 |
| `jcs/doubles.tsv` 2000 rows | about 200 structured and random rows | the structured rows carry the failures | 2 |
| `conformance_shapes::conformance_refuses_a_broken_driver` (350 lines, 25 sections) | table that collects every failing row | first red section hides the rest | 2 |
| `command_spec_refuses_empty_argv_and_duplicate_variables`; the 230-line inline `Fake` | move to the spec tests; move the fake to `support/` | misplaced | 2 |
| claude-code `b21_reference_command_line` | copy the flags into fixtures with provenance | reads `__roadmap__/m2b-execution-parity/feature_map/reference_flags.txt` | 2 |
| claude-code `b24_stop_is_term…`, `conformance_claude_gateway_names_are_the_cores_names` | delete | constants against constants copied from a commit | 2 |
| claude-code `b23_output_discovery_exclusions`, `a_laid_out_tree_and_file_are_not_collected` | merge | same behaviour | 2 |
| claude-code `PROVENANCE.toml` hashes | restore `guard_fixture_provenance` or drop the hashes and the README claim | the README promises a guard that does not exist. **Verify before acting.** | 2 |
| opencode `opencode_stop_terms_after_the_interrupt…` | fail hard on CI when `python3` is missing | it skips silently | 2 |
| opencode `guard_layout::both_drivers_lay_out_the_same_paths_in_their_own_places` | move to candler-harness | covers both drivers | 2 |
| other schemas and harness guards | keep | hand cross-field rules, second engines, RFC literals | — |

### CLI crate (candler), beyond analysis

| Test or group | Verdict | Reason | Camp. |
|---|---|---|---|
| `guard_cli_refusal` r2/r3 rows, `guard_cli_run` refusal tests, `o1_resolve_*` parity (5) | one table: args, code, side, pointer | the surface's one Bite is "the verb lost the code or side"; keep `r3_factor_refusal_precedes_docker` as the no-docker row | 2 |
| `guard_cli::rules_without_entry_params_are_refused_naming_the_key` | delete | same fixture as `guard_ingest::i1_a_rules_file_that_does_not_parse…` | 2 |
| `guard_ingest` i1 refusal rows | keep one set | duplicates `guard_cli_refusal::r2_ingest_refusals…` | 2 |
| `guard_cli_surface` u5 (3) | one table | one equivalence class | 2 |
| `guard_inspect_mcp_config` (3 runs) | one run | three claims on one launch | 2 |
| `guard_eval_infra::a_proven_identity_is_read_back_as_exported` | delete if it is set-then-get. **Verify before acting.** | possible mirror | 2 |
| `contract_pages::d4_a_stale_version_is_refused` | delete, or keep knowingly | a spent confirm | 2 |
| contract version blocks | one writer: `scripts/contract_versions.py` or the Rust generator | two writers of one state | 2 |
| `support/contract_pages` `exit_codes()` via `syn` | expose `EXIT_CODES` | parses a source file | 2 |
| `guard_cli_observe::o3_ps_*`, `guard_inspect::i3_*` planted job directories; `guard_analyze::ran` setting `integrity` | build through the job writer, or a fake agent that emits a stream | second producers | 2 |
| `guard_cli`, `guard_cli_kill`, `guard_registry`, `guard_inspect`, `guard_driver_answers`, `guard_mcp_origin`, `guard_ground_truth_cli`, `guard_run_evaluate`, `guard_input_seam`, `b35`, contract `d1`–`d4` | keep | surface behaviour or consumer journeys | — |

### Leave-level debt (support, fixtures, helpers)

| Item | Verdict | Camp. |
|---|---|---|
| `support/{comparability,container_run,experiment_resolution,image,run_evidence,run_exec}.rs` (one doc line each, unreferenced) | delete | 1 (support) |
| hand `run-manifest/2` JSON in `guard_known_truth`, `guard_analysis_report`, `guard_store`, `support/run_plan.rs`, `guard_run_exec`, candler `guard_cli`, `guard_cli_surface`, `guard_golden_design`, `guard_cli_observe` | a builder over `RunManifest::builder()` | 1 (support), callers migrated in 1 or 2 |
| `support/run_plan.rs` dummy-digest round trip and faked killed supervisor | `plan_runs`, `RunWriter`, `seal_run` | 1 (support) |
| `support/pins.rs::resolve_references` | call the production composition | 1 (support) |
| event sinks `Silent`/`Quiet` (≥ 9), `Recorder` (3), id builders (4–5), `facts()` (5) | one shared copy each | 1 (support) |
| `session_rig::Driver`, `wiring::WiringDriver` | one generic driver wrapper with a grace override | 1 (support) |
| `fp`/`js` (10), `digest_text` (7), `config` (4), `git` (2), experiment TOML scaffold (12), store seeders (5–6) | shared copies; migrated in the leaf that next touches each file | 2 |
| re-exec `#[test]` entries: `supervisor_child`, `reap_child`, `evaluate_child`, `recover_child`, `evaluate_spec_file_child`, `kill_live` | helper binaries (`harness = false`) or a marker, so they stop counting as passing tests | 2 |

## Observations

| Signal | Baseline / Expected | Observed [source] | Interpretation |
|---|---|---|---|
| Bites written down | every guard states one | missing in guard_run_context (12), guard_declared_inputs (4), guard_resolve (4), most of `outcome_*` | a Bite nobody wrote cannot be checked as plausible |
| Fakes held to the real thing | each fake paired with a CI guard (AGENTS.md) | `RecordingDocker` is held by name only; the PATH-fake `Fakery` and `ScriptedDocker` are held by a static docker 29.9.2 recording [reviewer C1] | met in spirit; naming the pairing in each doc comment closes it |
| Ignored guards | run somewhere named | `guard_golden` and `guard_analyze_golden` A4 need a corpus nobody provides in CI [reviewers B1, D] | manual migration checks; mark them as such or delete the duplicate |

## Steering Questions

- [now] Accept campaign 1's rows as listed. Every other row waits for campaign 2's plan.
- [next run] Rows marked **verify before acting** are checked by the leaf that acts on them, before
  it acts.
- [later] Campaign 2 is cut from these tables after campaign 1 closes. Should it be one campaign or
  per crate?

## Pointers

- [00-findings_suite_review_v0.md](00-findings_suite_review_v0.md)
- [02-architecture_consolidation_plan_v0.md](02-architecture_consolidation_plan_v0.md)
- `.github/workflows/container-e2e.yml`, `.config/nextest.toml`
