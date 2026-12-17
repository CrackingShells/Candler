# Pub inventory (v0)

Leaf `pub_inventory`, branch `test/interlude-inventory`, taken on the integration tip `f8c5d499` (both depth-0 merges in). Read-only on code: only this report and its CSV change.

## Verdict

- 2351 narrowable `pub` items in five library crates, plus `candler` (a binary: no outside user is possible). **544 are test-only**: their only users outside the crate are tests. That is evidence, not a verdict: whether each belongs to its crate's API is campaign 2's design call, and the visibility column says what its crate-internal users would allow; 42 more are test-only but named by a README or `__design__/architecture.md` and stay; 530 have no user outside their crate (counted, listed in the CSV, not proposed); 186 are macro-generated and could not be resolved.
- The compile probe narrowed all 544 at once (the visibilities below, `pub use` re-exports rewritten): `cargo check --workspace --lib --bins` passes. `--all-targets` fails as expected: 123 test files break (listed per row).
- Classification is by the compiler, not by name matching (see Method): the script's counts disagreed with it for about a third of the items, almost all in the direction the compiler reveals (a value of a type used without naming it).

## Counts per crate

Classes (items = functions, structs, enums, traits, consts, type aliases, inherent `pub` methods and associated consts reachable through a public path; the first row of each cell is the compiler's class):

| crate | items | product (used by non-test code outside the crate) | test-only | unused (no user outside the crate) | re-export (`pub use`) | ambiguous / unresolved (macro-generated) | not classed: modules, enum variants, pub fields |
|---|---:|---:|---:|---:|---:|---:|---|
| candler-core | 1212 | 311 | 517 | 384 | 47 | 0 | 139 mods, 483 variants, 782 fields |
| candler-schemas | 948 | 594 | 53 | 117 | 5 | 184 | 20 mods, 274 variants, 364 fields |
| candler-harness | 159 | 140 | 10 | 9 | 0 | 0 | 7 mods, 110 variants, 54 fields |
| candler-harness-claude-code | 20 | 2 | 5 | 12 | 0 | 1 | 5 mods, 0 variants, 0 fields |
| candler-harness-opencode | 12 | 2 | 1 | 8 | 0 | 1 | 3 mods, 0 variants, 0 fields |
| candler (binary) | 118 fns/types/consts (+ impl methods) | 0 (no library target: nothing can import it) | 0 | all | 0 | 0 | 19 modules, 57 pub fields |
| **total (libraries)** | 2351 | 1049 | 586 | 530 | 52 | 186 | |

R04 F8 counted about 2,600 `pub` items by line count; this inventory counts what rustdoc reaches through a public path (items, not fields/variants/modules, no `pub(crate)`), hence the smaller figure. The leaf's five classes map as: used by product code outside the crate = *product*; *test-only*; *unused*; *re-export*; *ambiguous* = the script's first-pass class, resolved by the compiler (next table) except the macro-generated remainder.

First-pass (name matching) class against the compiler's verdict, all libraries:

| script class | compiler: product | test-only | unused | unresolved (generated) |
|---|---:|---:|---:|---:|
| product (744) | 705 | 3 | 6 | 30 |
| test-only (80) | 40 | 39 | 1 | 0 |
| unused (858) | 72 | 365 | 346 | 75 |
| ambiguous (669) | 232 | 179 | 177 | 81 |

Test-only by crate, and the visibility their crate-internal users allow:

| crate | test-only | stays (documented) | narrow: private | pub(super) | pub(crate) | no crate-internal product user (delete or `cfg(test)`) | dropped at the final probe |
|---|---:|---:|---:|---:|---:|---:|---:|
| candler-core | 517 | 36 | 68 | 109 | 260 | 44 | 0 |
| candler-schemas | 53 | 2 | 5 | 0 | 8 | 38 | 0 |
| candler-harness | 10 | 0 | 5 | 0 | 2 | 3 | 0 |
| candler-harness-claude-code | 5 | 3 | 0 | 0 | 2 | 0 | 0 |
| candler-harness-opencode | 1 | 1 | 0 | 0 | 0 | 0 | 0 |

## Test-only items (the visibility their crate-internal users allow)

Proposed visibility sets by crate-internal users: *private* = no non-test user outside the item's module tree; *pub(super)* = users only in the parent module's tree; *pub(crate)* = users in other branches; *delete or cfg(test)* = the compiler's `dead_code` fires once narrowed, so no non-test code in the crate uses it (visibility column then shows the probe's `pub(crate)`). "+use" = a `pub use` re-export of the name must be narrowed or removed with it. Test users are the files whose compilation breaks (compiler), with the script's use count where it saw one.

| crate | path | kind | test users (files) | proposed |
|---|---|---|---|---|
| core | `analysis::ALPHA` | constant | 1: candler-core:guard_stats.rs | private |
| core | `analysis::bca::jackknife_acceleration` | function | 1: candler-core:guard_stats_resampling.rs | private |
| core | `analysis::bca::stratified_bca` | function | 1: candler-core:guard_stats_resampling.rs | pub(super) |
| core | `analysis::blocking::Battery` | enum | 2: candler-core:guard_analysis_report.rs, candler-core:guard_stats_blocking.rs | pub(super) |
| core | `analysis::blocking::Blocked` | struct | 2: candler-core:guard_known_truth.rs, candler-core:guard_stats_blocking.rs | pub(crate) |
| core | `analysis::blocking::OutcomeKind` | enum | 1: candler-core:guard_stats_blocking.rs | private |
| core | `analysis::blocking::choose` | function | 1: candler-core:guard_stats_blocking.rs | private |
| core | `analysis::blocking::holm_groups` | function | 1: candler-core:guard_stats_blocking.rs | private |
| core | `analysis::blocking::holm_rejects` | function | 1: candler-core:guard_stats_blocking.rs | private |
| core | `analysis::blocking::test_blocked` | function | 2: candler-core:guard_known_truth.rs, candler-core:guard_stats_blocking.rs | pub(super) |
| core | `analysis::cmh::CmhResult` | struct | 1: candler-core:guard_stats_cmh.rs | private (probe fell back to pub(crate)) |
| core | `analysis::cmh::cmh` | function | 2: candler-core:guard_stats_blocking.rs, candler-core:guard_stats_cmh.rs | pub(super) |
| core | `analysis::exact_strata::exact_conditional` | function | 2: candler-core:guard_stats_blocking.rs, candler-core:guard_stats_exact.rs | pub(super) |
| core | `analysis::fisher::fisher_two_sided` | function | 1: candler-core:guard_stats.rs | delete or cfg(test) |
| core | `analysis::holm::holm` | function | 1: candler-core:guard_stats.rs | pub(super) |
| core | `analysis::midp::midp_two_sided` | function | 2: candler-core:guard_stats_blocking.rs, candler-core:guard_stats_exact.rs | pub(super) |
| core | `analysis::newcombe::Difference::diff` | method | 1: candler-core:guard_stats.rs | pub(crate) |
| core | `analysis::newcombe::Difference::hi` | method | 1: candler-core:guard_stats.rs | pub(super) |
| core | `analysis::newcombe::Difference::lo` | method | 1: candler-core:guard_stats.rs | pub(super) |
| core | `analysis::newcombe::newcombe_difference` | function | 1: candler-core:guard_stats.rs | pub(super) |
| core | `analysis::permutation::PermResult` | struct | 1: candler-core:guard_stats_resampling.rs | private (probe fell back to pub(crate)) |
| core | `analysis::permutation::UnitBlock` | struct | 2: candler-core:guard_known_truth.rs, candler-core:guard_stats_resampling.rs | pub(super) |
| core | `analysis::permutation::stratified_permutation` | function | 1: candler-core:guard_stats_resampling.rs | pub(super) |
| core | `analysis::report::ArmReport` | struct | 1: candler-core:guard_analysis_report.rs | pub(super) |
| core | `analysis::report::Entry::id` | method | 2: candler-core:guard_analysis_report.rs, candler-core:guard_analysis_summary.rs | pub(crate) |
| core | `analysis::report::ExpectationReport` | struct | 1: candler-core:guard_analysis_report.rs | pub(super) |
| core | `analysis::report::OmitReason` | enum | 1: candler-core:guard_analysis_report.rs | pub(super) |
| core | `analysis::report::OmitReason::as_str` | method | 2: candler-core:guard_analysis_report.rs, candler-core:guard_analysis_summary.rs | pub(crate) |
| core | `analysis::report::PERMUTATION_SEED` | constant | 1: candler-core:guard_known_truth.rs | private |
| core | `analysis::report::PairVerdict` | enum | 1: candler-core:guard_analysis_report.rs | private (probe fell back to pub(crate)) |
| core | `analysis::report::Reading::as_str` | method | 1: candler-core:guard_analysis_report.rs | delete or cfg(test) |
| core | `analysis::report::StatusTotals` | struct | 2: /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:macros/mod.rs, candler-core:guard_analysis_report.rs | private (probe fell back to pub(crate)) |
| core | `analysis::splitmix::SplitMix64::new` | method | 1: candler-core:guard_known_truth.rs | pub(crate) |
| core | `analysis::splitmix::SplitMix64::next_u64` | method | 1: candler-core:guard_known_truth.rs | private |
| core | `analysis::tally::ArmTally` | struct | 1: candler-core:guard_stats.rs | pub(super) |
| core | `analysis::tally::ArmTally::rate` | method | 1: candler-core:guard_stats.rs | pub(super) |
| core | `analysis::tally::ExpectationTally` | struct | 3: /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:macros/mod.rs, candler-core:guard_analysis_report.rs, candler-core:guard_stats.rs | pub(super) |
| core | `analysis::tally::ExpectationTally::counts` | method | 2: candler-core:guard_analysis_report.rs, candler-core:guard_stats.rs | private |
| core | `analysis::tally::ExpectationTally::units` | method | 1: candler-core:guard_analysis_report.rs | pub(super) |
| core | `analysis::tally::ExpectationTally::wilson` | method | 1: candler-core:guard_stats.rs | pub(super) |
| core | `analysis::tally::Rate::den` | method | 1: candler-core:guard_analysis_report.rs | pub(crate) |
| core | `analysis::tally::Rate::num` | method | 1: candler-core:guard_analysis_report.rs | pub(crate) |
| core | `analysis::tally::tally` | function | 1: candler-core:guard_stats.rs | pub(crate) |
| core | `analysis::wilson::Counts::k` | method | 1: candler-core:guard_analysis_report.rs | pub(super) |
| core | `analysis::wilson::Counts::n` | method | 2: candler-core:guard_analysis_report.rs, candler-core:guard_stats.rs | pub(super) |
| core | `analysis::wilson::Counts::new` | method | 1: candler-core:guard_stats.rs | pub(crate) |
| core | `analysis::wilson::Interval::hi` | method | 2: candler-core:guard_analysis_report.rs, candler-core:guard_stats.rs | pub(super) |
| core | `analysis::wilson::Interval::lo` | method | 2: candler-core:guard_analysis_report.rs, candler-core:guard_stats.rs | pub(super) |
| core | `analysis::wilson::wilson` | function | 1: candler-core:guard_stats.rs | pub(super) |
| core | `evaluation::client::Client` | struct | 1: candler-core:guard_protocol_client.rs | pub(super) |
| core | `evaluation::client::Client::evaluate` | method | 1: candler-core:guard_protocol_client.rs | pub(super) |
| core | `evaluation::client::Client::new` | method | 1: candler-core:guard_protocol_client.rs | pub(crate) |
| core | `evaluation::client::Client::with_graces` | method | 1: candler-core:guard_protocol_client.rs | delete or cfg(test) |
| core | `evaluation::client::ClientError` | enum | 2: candler-core:guard_protocol_client.rs, candler-core:guard_refusal_codes.rs | pub(super) |
| core | `evaluation::client::ClientOutcome` | struct | 1: candler-core:guard_protocol_client.rs | delete or cfg(test) |
| core | `evaluation::client::EvaluatorCommand` | struct | 1: candler-core:guard_protocol_client.rs | pub(super) |
| core | `evaluation::client::EvaluatorCommand::cwd` | method | 1: candler-core:guard_protocol_client.rs | pub(crate) |
| core | `evaluation::client::EvaluatorCommand::env` | method | 1: candler-core:guard_protocol_client.rs | pub(crate) |
| core | `evaluation::client::EvaluatorCommand::new` | method | 1: candler-core:guard_protocol_client.rs | pub(crate) |
| core | `evaluation::client::ItemOutcome` | enum | 1: candler-core:guard_protocol_client.rs | pub(crate) +use |
| core | `evaluation::client::UnreportedReason` | enum | 1: candler-core:guard_protocol_client.rs | pub(super) (probe fell back to pub(crate)) +use |
| core | `evaluation::client::UnreportedReason::code` | method | 1: candler-core:guard_protocol_client.rs | pub(crate) |
| core | `evaluation::context::Assembled` | struct | 1: candler:guard_run_context_files.rs | pub(super) (probe fell back to pub(crate)) +use |
| core | `evaluation::context::ContextError` | enum | 2: candler-core:guard_refusal_codes.rs, candler-core:guard_run_context.rs | pub(super) |
| core | `evaluation::context::materialise` | function | 2: candler-core:guard_run_context.rs, candler:guard_run_context_files.rs | pub(crate) +use |
| core | `evaluation::context::union_needs` | function | 1: candler-core:guard_run_context.rs | pub(crate) +use |
| core | `evaluation::engine::EvaluateReport` | struct | 1: candler-core:guard_engine.rs | pub(crate) |
| core | `evaluation::engine::EvaluateReport::to_document` | method | 2: candler-core:guard_engine.rs, candler-core:support/job_evaluate.rs | pub(crate) |
| core | `evaluation::engine::EvaluateRequest` | struct | 1: candler-core:guard_engine.rs | pub(crate) |
| core | `evaluation::engine::EvaluatorSlots` | struct | 1: candler-core:guard_engine.rs | pub(crate) |
| core | `evaluation::engine::FailedRequest` | struct | 3: /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:macros/mod.rs, /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:panic.rs, candler-core:guard_engine.rs | private |
| core | `evaluation::engine::evaluate_reporting` | function | 1: candler-core:guard_engine.rs | pub(crate) |
| core | `evaluation::registry::CheckedEntry` | struct | 1: candler-core:guard_registry.rs | pub(crate) +use |
| core | `evaluation::registry::CheckedSuite` | struct | 1: candler-core:guard_registry.rs | pub(crate) +use |
| core | `evaluation::registry::CheckedSuite::entries` | method | 1: candler-core:guard_registry.rs | pub(crate) |
| core | `evaluation::registry::EnvironmentStep::with_path` | method | 1: candler-core:guard_registry.rs | delete or cfg(test) |
| core | `evaluation::registry::MANIFEST_NAMES` | constant | 1: candler-core:guard_registry.rs | pub(super) (probe fell back to pub(crate)) +use |
| core | `evaluation::registry::NeedError` | enum | 2: candler-core:guard_refusal_codes.rs, candler-core:guard_registry.rs | pub(crate) +use |
| core | `evaluation::registry::Registry::check_suite` | method | 1: candler-core:guard_registry.rs | pub(crate) |
| core | `evaluation::selection::diff::Equivalence::from_bytes` | method | 1: candler-core:guard_diff.rs | pub(crate) |
| core | `evaluation::selection::diff::Equivalence::sha256` | method | 1: candler-core:guard_diff.rs | delete or cfg(test) |
| core | `evaluation::selection::rates::CellKey::digest` | method | 1: candler-core:guard_selection.rs | delete or cfg(test) |
| core | `evaluation::selection::rates::CellKey::new` | method | 1: candler-core:guard_stats.rs | pub(crate) |
| core | `evaluation::selection::select::I4Key` | struct | 2: candler-core:guard_engine.rs, candler-core:guard_selection.rs | private (probe fell back to pub(crate)) |
| core | `evaluation::selection::select::I4Violation` | struct | 2: candler-core:guard_engine.rs, candler-core:guard_selection.rs | private (probe fell back to pub(crate)) |
| core | `evaluation::selection::select::Selection::violations` | method | 2: candler-core:guard_engine.rs, candler-core:guard_selection.rs | pub(crate) |
| core | `experiment::budget::RunCaps` | struct | 1: candler-core:guard_resolve_surface.rs | delete or cfg(test) |
| core | `experiment::budget::RunCaps::expiry` | method | 1: candler-core:guard_resolve_surface.rs | delete or cfg(test) |
| core | `experiment::budget::RunCaps::flags` | method | 1: candler-core:guard_resolve_surface.rs | delete or cfg(test) |
| core | `experiment::budget::to_caps` | function | 1: candler-core:guard_resolve_surface.rs | delete or cfg(test) |
| core | `frames::FrameReader::open` | method | 5: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_frames.rs … | pub(crate) |
| core | `frames::FrameWriter::create` | method | 1: candler-core:guard_frames.rs | pub(crate) |
| core | `frames::FrameWriter::finish` | method | 1: candler-core:guard_frames.rs | pub(crate) |
| core | `frames::FrameWriter::flush_tail` | method | 1: candler-core:guard_frames.rs | pub(crate) |
| core | `frames::FrameWriter::write` | method | 1: candler-core:guard_frames.rs | pub(crate) |
| core | `frames::FramesError` | enum | 1: candler-core:frames/mod.rs | pub(crate) |
| core | `frames::RawFileInfo` | struct | 1: candler-core:guard_seams.rs | pub(crate) |
| core | `frames::RawFileInfo::new` | method | 1: candler-core:guard_seams.rs | pub(crate) |
| core | `import::assets::TreeDiff` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::grading::map_grading` | function | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::manifest::MappedRun` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::manifest::map_runs` | function | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::raw::Streams` | struct | 1: candler:guard_ingest.rs | private |
| core | `import::raw::find_streams` | function | 1: candler:guard_ingest.rs | private |
| core | `import::raw::ingest_raw` | function | 1: candler:guard_ingest.rs | delete or cfg(test) |
| core | `import::read::LegacyCell` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::read::LegacyFolder` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::read::LegacyFolder::read` | method | 1: candler-core:guard_import_mini.rs | pub(crate) |
| core | `import::read::LegacyFolder::run` | method | 1: candler-core:guard_import_mini.rs | pub(crate) |
| core | `import::read::LegacyFolder::runs` | method | 1: candler-core:guard_import_mini.rs | pub(crate) |
| core | `import::read::LegacyRun` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::read::SourceFile` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::report::ImportReport::to_json` | method | 2: candler-core:guard_golden.rs, candler-core:guard_import_mini.rs | delete or cfg(test) |
| core | `import::report::InvalidRun` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::report::SkippedEntry` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `import::streams::TraceFailure` | struct | 3: /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:panic.rs, candler-core:guard_golden.rs, candler-core:guard_import_mini.rs | pub(super) |
| core | `import::streams::UsageDiff` | struct | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `isolation::EndFacts` | trait | 5: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_stop.rs … | pub(crate) |
| core | `isolation::IsolatedRequest::new` | method | 3: candler-core:guard_container_record.rs, candler-core:support/job_orchestrate.rs, candler-core:support/session_rig.rs | pub(crate) |
| core | `isolation::IsolatedRequest::with_container` | method | 1: candler-core:guard_container_record.rs | private |
| core | `isolation::RunOutputs::new` | method | 4: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_record.rs … | pub(crate) |
| core | `isolation::container::DockerDirs` | struct | 1: candler-core:guard_container_record.rs | pub(crate) |
| core | `isolation::container::DockerIsolation` | struct | 6: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_record.rs … | pub(crate) |
| core | `isolation::container::DockerIsolation::docker` | method | 1: candler-core:guard_container_e2e/create_e2e.rs | delete or cfg(test) |
| core | `isolation::container::DockerIsolation::new` | method | 3: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_record.rs | pub(crate) |
| core | `isolation::container::DockerIsolation::with_dirs` | method | 1: candler-core:guard_container_record.rs | pub(crate) |
| core | `isolation::container::DockerIsolation::with_recorder` | method | 3: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_record.rs | pub(crate) |
| core | `isolation::container::DockerIsolation::with_sweeper` | method | 1: candler-core:support/job_orchestrate.rs | pub(crate) |
| core | `isolation::container::exec::collect_spec` | function | 2: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_run.rs | pub(super) |
| core | `isolation::container::expiry::wrap_expiry` | function | 2: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs | pub(super) |
| core | `isolation::container::guard::ContainerGuard` | struct | 10: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | pub(crate) |
| core | `isolation::container::guard::ContainerGuard::destroy` | method | 3: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_container_guard.rs | pub(crate) |
| core | `isolation::container::guard::ContainerGuard::destroy_lost` | method | 3: candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:guard_container_guard.rs, candler:guard_cli_e2e.rs | delete or cfg(test) |
| core | `isolation::container::guard::ContainerGuard::destroy_many` | method | 1: candler-core:guard_container_guard.rs | pub(super) |
| core | `isolation::container::guard::ContainerGuard::destroy_network` | method | 3: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_container_guard.rs | pub(crate) |
| core | `isolation::container::guard::ContainerGuard::destroy_network_lost` | method | 3: candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:guard_container_guard.rs, candler:guard_cli_e2e.rs | pub(super) |
| core | `isolation::container::guard::ContainerGuard::new` | method | 10: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | pub(crate) |
| core | `isolation::container::guard::ContainerGuard::over_docker` | method | 1: candler-core:guard_container_guard.rs | pub(crate) |
| core | `isolation::container::guard::ContainerGuard::reader` | method | 1: candler-core:guard_container_e2e/container_run_e2e.rs | pub(crate) |
| core | `isolation::container::guard::Destroyed` | struct | 2: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_guard.rs | pub(super) (probe fell back to pub(crate)) |
| core | `isolation::container::guard::GuardError` | enum | 2: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_guard.rs | pub(crate) |
| core | `isolation::container::guard::GuardRefusal` | enum | 1: candler-core:guard_container_guard.rs | private (probe fell back to pub(crate)) |
| core | `isolation::container::guard::LostProof` | struct | 4: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:guard_container_guard.rs … | pub(crate) |
| core | `isolation::container::guard::LostProof::held` | method | 4: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:guard_container_guard.rs … | pub(crate) |
| core | `isolation::container::mounts::MountError` | enum | 2: candler-core:guard_harness_facts.rs, candler-core:guard_refusal_codes.rs | pub(crate) |
| core | `isolation::container::mounts::MountMode` | enum | 11: candler-core:guard_config_check.rs, candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/control_e2e.rs … | pub(crate) |
| core | `isolation::container::mounts::MountSpec::to_arg` | method | 1: candler-core:guard_container_e2e/preflight_e2e.rs | pub(super) |
| core | `isolation::container::run::RunArgvError` | enum | 4: candler-core:guard_container_run.rs, candler-core:guard_harness_facts.rs, candler-core:guard_refusal_codes.rs … | pub(crate) |
| core | `isolation::container::run::agent_argv` | function | 1: candler-core:support/harness_facts.rs | pub(super) |
| core | `isolation::container::run::build_start_request` | function | 2: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_run.rs | pub(super) |
| core | `isolation::container::run::create_argv` | function | 4: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_run.rs … | private |
| core | `isolation::container::run::start_argv` | function | 1: candler-core:guard_harness_facts.rs | private |
| core | `isolation::container::stop::ContainerStopHook` | struct | 3: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_container_stop.rs | pub(super) |
| core | `isolation::container::stop::ContainerStopHook::guard` | method | 1: candler-core:guard_container_guard.rs | delete or cfg(test) |
| core | `isolation::container::stop::ContainerStopHook::new` | method | 3: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `isolation::container::stop::ContainerStopHook::with_observer` | method | 1: candler-core:guard_container_guard.rs | pub(crate) |
| core | `isolation::container::sweeper::ContainerSweeper` | trait | 3: candler-core:guard_container_record.rs, candler-core:support/job_orchestrate.rs, candler-core:support/wiring.rs | pub(crate) |
| core | `isolation::container::sweeper::LabelSweeper` | struct | 6: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs … | pub(crate) |
| core | `isolation::container::sweeper::LabelSweeper::new` | method | 6: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs … | pub(crate) |
| core | `isolation::container::sweeper::LabelSweeper::sweep_lost_report` | method | 2: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs | private |
| core | `isolation::container::sweeper::LabelSweeper::sweep_report` | method | 2: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs | private |
| core | `isolation::container::sweeper::SweepError` | enum | 3: candler-core:guard_container_record.rs, candler-core:guard_refusal_codes.rs, candler-core:support/wiring.rs | pub(crate) |
| core | `isolation::container::sweeper::SweepReport` | struct | 4: /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:macros/mod.rs, /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:panic.rs, candler-core:guard_container_e2e/container_stop_e2e.rs … | private |
| core | `isolation::container::sweeper::UnreadableRecord` | struct | 1: candler-core:guard_container_guard.rs | private |
| core | `isolation::control::ControlSpec` | struct | 1: candler-core:guard_container_run.rs | pub(crate) |
| core | `isolation::control::ControlSpec::args` | method | 2: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_run.rs | pub(crate) |
| core | `isolation::docker::Call` | struct | 1: candler-core:guard_container_run.rs | pub(super) |
| core | `isolation::docker::Call::new` | method | 1: candler-core:guard_container_run.rs | pub(crate) |
| core | `isolation::docker::ClientEnv::from_pairs` | method | 1: candler-core:guard_container_run.rs | delete or cfg(test) |
| core | `isolation::docker::ClientEnv::pairs` | method | 2: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:support/supervision_gates.rs | private |
| core | `isolation::docker::DockerCli::binary` | method | 3: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/env_image_e2e.rs | pub(crate) |
| core | `isolation::docker::DockerCli::call` | method | 1: candler-core:guard_container_run.rs | pub(crate) |
| core | `isolation::docker::DockerCli::control` | method | 2: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_run.rs | pub(crate) |
| core | `isolation::docker::DockerCli::with_binary` | method | 6: candler-core:guard_container_guard.rs, candler-core:guard_container_run.rs, candler-core:guard_egress_proxy.rs … | pub(super) |
| core | `isolation::docker::DockerDestroyer` | struct | 5: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | private (probe fell back to pub(crate)) |
| core | `isolation::docker::ExecOutput::exited` | method | 1: candler-core:guard_config_check.rs | delete or cfg(test) |
| core | `isolation::gateway::ChildRecorder` | trait | 5: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs … | pub(crate) |
| core | `isolation::gateway::DockerGateway` | struct | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::DockerGateway::logs` | method | 1: candler-core:guard_container_e2e/gateway_e2e.rs | private |
| core | `isolation::gateway::DockerGateway::new` | method | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::EgressProxy` | struct | 1: candler-core:guard_egress_proxy.rs | pub(crate) |
| core | `isolation::gateway::EgressStart` | struct | 1: candler-core:guard_egress_proxy.rs | pub(crate) |
| core | `isolation::gateway::GatewayError` | enum | 4: candler-core:guard_egress_proxy.rs, candler-core:guard_refusal_codes.rs, candler-core:support/job_orchestrate.rs … | pub(crate) |
| core | `isolation::gateway::GatewaySignal` | enum | 4: candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_egress_proxy.rs, candler-core:support/job_orchestrate.rs … | delete or cfg(test) |
| core | `isolation::gateway::GatewayStart` | struct | 6: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `isolation::gateway::GatewayStatus` | enum | 4: candler-core:guard_egress_proxy.rs, candler-core:support/job_orchestrate.rs, candler-core:support/supervision_gates.rs … | pub(crate) |
| core | `isolation::gateway::NotReadyCause` | enum | 1: candler-core:guard_refusal_codes.rs | pub(super) |
| core | `isolation::gateway::SecretError` | enum | 5: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `isolation::gateway::SecretSource` | trait | 4: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `isolation::gateway::SecretValue` | struct | 4: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `isolation::gateway::SecretValue::new` | method | 4: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `isolation::gateway::UpstreamConfig` | struct | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::UpstreamConfig::builder` | method | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::UpstreamConfigBuilder` | struct | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | private (probe fell back to pub(crate)) |
| core | `isolation::gateway::UpstreamConfigBuilder::build` | method | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::UpstreamConfigBuilder::ca_pem` | method | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::UpstreamConfigBuilder::host` | method | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::UpstreamConfigBuilder::port` | method | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `isolation::gateway::census_context` | function | 2: candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_trace_context_start.rs | pub(crate) |
| core | `isolation::gateway::egress_create_args` | function | 1: candler-core:guard_container_e2e/egress_e2e.rs | private |
| core | `isolation::gateway::render_egress` | function | 1: candler-core:guard_egress_setting.rs | private |
| core | `isolation::image::BuildSetting` | struct | 8: candler-core:guard_container_e2e/env_image_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_declared_inputs.rs … | pub(crate) |
| core | `isolation::image::DockerImageService::base` | method | 2: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/controls_e2e.rs | delete or cfg(test) |
| core | `isolation::image::Extension` | struct | 1: candler-core:guard_container_e2e/mcp_tools_e2e.rs | pub(crate) |
| core | `isolation::image::ImageError` | enum | 6: candler-core:guard_declared_inputs.rs, candler-core:guard_harness_facts.rs, candler-core:guard_ref_context.rs … | delete or cfg(test) |
| core | `isolation::image::LockDigest` | struct | 8: candler-core:guard_container_e2e/env_image_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_declared_inputs.rs … | pub(crate) |
| core | `isolation::image::LockRequest` | struct | 7: candler-core:guard_container_e2e/env_image_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_declared_inputs.rs … | pub(crate) |
| core | `isolation::image::LockSource` | struct | 1: candler-core:guard_container_e2e/env_image_e2e.rs | pub(crate) |
| core | `isolation::image::PackageProbe` | struct | 3: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/env_image_e2e.rs, candler-core:guard_image.rs | pub(crate) |
| core | `isolation::image::PackageProbe::new` | method | 3: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/env_image_e2e.rs, candler-core:guard_image.rs | pub(crate) |
| core | `isolation::image::PackageProbe::read` | method | 3: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/env_image_e2e.rs, candler-core:guard_image.rs | pub(crate) |
| core | `isolation::image::PackageReading` | struct | 8: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/env_image_e2e.rs, candler-core:guard_egress_setting.rs … | private (probe fell back to pub(crate)) |
| core | `isolation::image::PackageReadings` | type_alias | 2: candler-core:support/job_orchestrate.rs, candler-core:support/wiring.rs | pub(crate) |
| core | `isolation::image::base_tag` | function | 3: candler-core:guard_build_context.rs, candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/controls_e2e.rs | pub(crate) |
| core | `isolation::image::compile_spec` | function | 1: candler-core:guard_container_run.rs | private |
| core | `isolation::image::package_name_ok` | function | 1: candler-core:guard_import_mini.rs | pub(crate) |
| core | `isolation::image::parse_packages` | function | 1: candler-core:guard_run_evidence.rs | private |
| core | `isolation::image::probe_env` | function | 1: candler-core:guard_container_e2e/control_e2e.rs | private |
| core | `isolation::image::probe_spec` | function | 2: candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_run.rs | private |
| core | `isolation::image::timeout_spec` | function | 1: candler-core:guard_container_run.rs | private |
| core | `isolation::model::ContainerRef::new` | method | 5: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `isolation::model::ContainerSweep` | struct | 3: candler-core:guard_container_guard.rs, candler-core:guard_container_record.rs, candler-core:support/wiring.rs | pub(crate) |
| core | `isolation::model::GatewayHandle` | struct | 7: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs … | pub(crate) |
| core | `isolation::model::GatewayHandle::agent_networks` | method | 1: candler-core:guard_container_e2e/egress_e2e.rs | pub(super) |
| core | `isolation::model::GatewayHandle::new` | method | 4: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_record.rs … | pub(crate) |
| core | `isolation::model::GatewayHandle::run_base_url` | method | 2: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_e2e/gateway_e2e.rs | pub(super) |
| core | `isolation::model::GatewayHandle::run_tag` | method | 2: candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:support/wiring.rs | pub(super) |
| core | `isolation::model::ImageId` | struct | 19: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | pub(crate) |
| core | `isolation::model::ImageRef` | struct | 21: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/controls_e2e.rs … | pub(crate) |
| core | `isolation::model::Inspect::new` | method | 4: candler-core:guard_declared_inputs.rs, candler-core:guard_run_exec.rs, candler-core:support/container_stop.rs … | pub(crate) |
| core | `isolation::model::InspectState` | struct | 5: candler-core:guard_container_record.rs, candler-core:guard_declared_inputs.rs, candler-core:guard_run_exec.rs … | pub(super) (probe fell back to pub(crate)) |
| core | `isolation::model::InspectState::new` | method | 5: candler-core:guard_container_record.rs, candler-core:guard_declared_inputs.rs, candler-core:guard_run_exec.rs … | pub(crate) |
| core | `isolation::model::Labels::get` | method | 2: candler-core:guard_container_e2e/gateway_e2e.rs, candler-core:guard_container_e2e/supervision_gates_e2e.rs | pub(crate) |
| core | `isolation::model::Labels::with` | method | 1: candler:support/../../../../candler-core:support/test_image.rs | pub(super) |
| core | `isolation::model::Limits` | struct | 9: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | pub(super) |
| core | `isolation::model::NetworkName::allow_for` | method | 3: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_egress_proxy.rs | pub(crate) |
| core | `isolation::model::NetworkName::belongs_to` | method | 1: candler-core:guard_egress_proxy.rs | pub(super) |
| core | `isolation::model::NetworkName::egress_for_job` | method | 1: candler:guard_cli_e2e.rs | pub(crate) |
| core | `isolation::model::NetworkName::for_job` | method | 1: candler:guard_cli_e2e.rs | pub(crate) |
| core | `isolation::model::UserSpec` | enum | 9: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/control_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | delete or cfg(test) |
| core | `jobs::dir::JobDir::children_dir` | method | 3: candler-core:guard_container_record.rs, candler-core:guard_evaluate_job.rs, candler-core:support/supervision_gates.rs | pub(super) |
| core | `jobs::dir::JobDir::control_dir` | method | 2: candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:support/supervision_gates.rs | pub(crate) |
| core | `jobs::dir::JobDir::new` | method | 1: candler:guard_cli_e2e.rs | pub(crate) |
| core | `jobs::events::JobEvents::append` | method | 3: candler:guard_cli_e2e.rs, candler:guard_cli_kill.rs, candler:guard_cli_observe.rs | pub(crate) |
| core | `jobs::lock::JobLock` | struct | 14: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:guard_container_guard.rs … | pub(crate) |
| core | `jobs::lock::JobLock::acquire` | method | 5: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:guard_container_guard.rs … | pub(crate) |
| core | `jobs::lock::JobLock::probe` | method | 9: candler-core:guard_evaluate_job.rs, candler-core:guard_job_runtime.rs, candler:guard_cli_evaluate.rs … | pub(crate) |
| core | `jobs::lock::LockState` | enum | 9: candler-core:guard_evaluate_job.rs, candler-core:guard_job_runtime.rs, candler:guard_cli_evaluate.rs … | pub(crate) |
| core | `jobs::lost::RecoverError` | enum | 1: candler-core:guard_refusal_codes.rs | delete or cfg(test) |
| core | `jobs::model::JobCause` | enum | 15: candler-core:guard_container_record.rs, candler-core:guard_controls.rs, candler-core:guard_declared_inputs.rs … | pub(crate) |
| core | `jobs::orchestrate::caps::LiveRuns` | struct | 1: candler-core:guard_job_orchestrate.rs | pub(super) |
| core | `jobs::orchestrate::caps::LiveRuns::enter` | method | 1: candler-core:guard_job_orchestrate.rs | pub(super) |
| core | `jobs::orchestrate::caps::LiveRuns::new` | method | 1: candler-core:guard_job_orchestrate.rs | pub(crate) |
| core | `jobs::orchestrate::caps::stop_live` | function | 1: candler-core:guard_job_orchestrate.rs | pub(super) |
| core | `jobs::orchestrate::config::ConfigCheckError` | enum | 1: candler-core:guard_refusal_codes.rs | pub(crate) |
| core | `jobs::orchestrate::controls::Control::idle_s` | method | 1: candler-core:guard_controls.rs | private |
| core | `jobs::orchestrate::controls::Control::turns` | method | 1: candler-core:guard_controls.rs | private |
| core | `jobs::orchestrate::controls::ControlRunner` | trait | 2: candler-core:guard_controls.rs, candler-core:guard_trace_context_start.rs | pub(super) |
| core | `jobs::orchestrate::controls::DockerControlRunner` | struct | 1: candler-core:guard_container_e2e/controls_e2e.rs | pub(super) |
| core | `jobs::orchestrate::controls::DockerControlRunner::new` | method | 1: candler-core:guard_container_e2e/controls_e2e.rs | pub(crate) |
| core | `jobs::orchestrate::controls::Measures` | struct | 1: candler-core:guard_controls.rs | private |
| core | `jobs::orchestrate::controls::Measures::from_manifest` | method | 1: candler-core:guard_controls.rs | pub(crate) |
| core | `jobs::orchestrate::controls::Scripted` | struct | 1: candler-core:guard_trace_context_start.rs | private |
| core | `jobs::orchestrate::controls::ensure` | function | 1: candler-core:guard_container_e2e/controls_e2e.rs | pub(crate) |
| core | `jobs::orchestrate::controls::fake_spec` | function | 1: candler-core:guard_container_run.rs | private |
| core | `jobs::orchestrate::gate_controls` | function | 1: candler-core:guard_controls.rs | private |
| core | `jobs::orchestrate::schedule::wall_clock` | function | 1: candler-core:support/job_orchestrate.rs | pub(super) |
| core | `jobs::orchestrate::session::JobSession` | struct | 1: candler-core:guard_egress_proxy.rs | pub(super) |
| core | `jobs::orchestrate::session::JobSession::close` | method | 1: candler-core:guard_egress_proxy.rs | pub(crate) |
| core | `jobs::orchestrate::session::JobSession::open` | method | 1: candler-core:guard_egress_proxy.rs | pub(crate) |
| core | `jobs::orchestrate::session::OrchestrateError` | enum | 7: candler-core:guard_container_record.rs, candler-core:guard_controls.rs, candler-core:guard_declared_inputs.rs … | pub(crate) |
| core | `jobs::orchestrate::session::allowlists_of` | function | 1: candler-core:guard_egress_proxy.rs | private |
| core | `jobs::orchestrate::session::cells_of` | function | 2: candler-core:guard_egress_setting.rs, candler-core:guard_session.rs | pub(super) |
| core | `jobs::orchestrate::teardown::TeardownReport` | struct | 1: candler-core:guard_egress_proxy.rs | private (probe fell back to pub(crate)) |
| core | `jobs::runtime::session::reap_lost_jobs` | function | 1: candler-core:guard_job_runtime.rs | private |
| core | `jobs::runtime::session::recover_job_dir_with` | function | 1: candler-core:guard_container_e2e/supervision_gates_e2e.rs | private |
| core | `jobs::runtime::sweep::ProcMarkerSweeper` | struct | 1: candler-core:guard_signal.rs | pub(super) |
| core | `jobs::runtime::sweep::ProcMarkerSweeper::new` | method | 1: candler-core:guard_signal.rs | pub(crate) |
| core | `jobs::slots::Holder` | struct | 3: candler-core:guard_engine.rs, candler-core:guard_job_store.rs, candler-core:support/session_rig.rs | pub(crate) |
| core | `jobs::slots::SlotError` | enum | 1: candler-core:guard_refusal_codes.rs | delete or cfg(test) |
| core | `jobs::slots::SlotInfo` | struct | 1: candler-core:guard_engine.rs | delete or cfg(test) |
| core | `jobs::slots::Slots` | struct | 5: candler-core:guard_container_e2e/controls_e2e.rs, candler-core:guard_engine.rs, candler-core:guard_job_runtime.rs … | pub(crate) |
| core | `jobs::slots::Slots::acquire` | method | 3: candler-core:guard_engine.rs, candler-core:guard_job_store.rs, candler-core:support/session_rig.rs | pub(crate) |
| core | `jobs::slots::Slots::held` | method | 1: candler-core:guard_engine.rs | delete or cfg(test) |
| core | `jobs::slots::Slots::open` | method | 5: candler-core:guard_container_e2e/controls_e2e.rs, candler-core:guard_engine.rs, candler-core:guard_job_runtime.rs … | pub(crate) |
| core | `jobs::slots::Slots::try_acquire` | method | 1: candler-core:guard_engine.rs | delete or cfg(test) |
| core | `jobs::slots::default_evaluator_slots` | function | 1: candler-core:guard_engine.rs | pub(super) |
| core | `jobs::slots::evaluator_slots_dir` | function | 1: candler-core:guard_engine.rs | pub(super) |
| core | `manifest::compare::ArmView` | struct | 2: candler-core:guard_census_gateway.rs, candler-core:guard_comparability.rs | pub(crate) |
| core | `manifest::compare::ArmView::from_manifest` | method | 2: candler-core:guard_census_gateway.rs, candler-core:guard_comparability.rs | pub(crate) |
| core | `manifest::compare::ArmView::is_imported` | method | 1: candler-core:guard_comparability.rs | private |
| core | `manifest::compare::Verdict` | enum | 2: candler-core:guard_census_gateway.rs, candler-core:guard_comparability.rs | pub(crate) |
| core | `manifest::compare::VerdictError` | enum | 2: candler-core:guard_census_gateway.rs, candler-core:guard_comparability.rs | pub(super) (probe fell back to pub(crate)) |
| core | `manifest::compare::class_verdict` | function | 2: candler-core:guard_census_gateway.rs, candler-core:guard_comparability.rs | pub(crate) |
| core | `resolve::config::ConfigEnv::new` | method | 2: candler-core:guard_resolve.rs, candler-core:guard_upstream_ca.rs | delete or cfg(test) |
| core | `resolve::config::ProjectConfig::discover` | method | 1: candler-core:guard_resolve.rs | private |
| core | `resolve::layers::Layered` | struct | 3: candler-core:guard_resolve.rs, candler-core:guard_run_plan.rs, candler-core:guard_silent_acceptance.rs | pub(super) |
| core | `resolve::layers::Layered::new` | method | 3: candler-core:guard_resolve.rs, candler-core:guard_run_plan.rs, candler-core:guard_silent_acceptance.rs | pub(crate) |
| core | `resolve::layers::Layered::resolve` | method | 3: candler-core:guard_resolve.rs, candler-core:guard_run_plan.rs, candler-core:guard_silent_acceptance.rs | pub(crate) |
| core | `resolve::paths::CONFIGURATION_PATHS` | constant | 2: candler:guard_driver_answers.rs, candler:support/contract_pages/config_pages.rs | private |
| core | `resolve::paths::Class::text` | method | 1: candler:support/contract_pages/config_pages.rs | delete or cfg(test) |
| core | `resolve::paths::ConfigFile` | enum | 1: candler:support/contract_pages/config_pages.rs | pub(super) |
| core | `resolve::paths::NO_PATH` | constant | 1: candler:guard_driver_answers.rs | delete or cfg(test) |
| core | `resolve::paths::PathRow` | struct | 2: candler:guard_driver_answers.rs, candler:support/contract_pages/config_pages.rs | delete or cfg(test) |
| core | `resolve::paths::Reach` | enum | 2: candler:guard_driver_answers.rs, candler:support/contract_pages/config_pages.rs | private |
| core | `resolve::paths::refuse_unanswered` | function | 2: candler-harness-claude-code:guard_claude_code_driver.rs, candler-harness-opencode:guard_opencode_driver.rs | pub(crate) |
| core | `resolve::paths::settings_set_by` | function | 1: candler-core:guard_silent_acceptance.rs | private |
| core | `resolve::preflight::CheckResult::new` | method | 1: candler-core:guard_resolve.rs | pub(crate) |
| core | `resolve::preflight::ResolveContext` | struct | 5: candler-core:guard_reference_pin.rs, candler-core:guard_resolve.rs, candler-core:guard_resolve_surface.rs … | pub(crate) |
| core | `resolve::preflight::ResolveContext::get` | method | 1: candler-core:guard_resolve.rs | pub(crate) |
| core | `resolve::preflight::StepReport::check` | method | 1: candler-core:guard_resolve.rs | pub(crate) |
| core | `resolve::preflight::StepReport::derive` | method | 5: candler-core:guard_reference_pin.rs, candler-core:guard_resolve.rs, candler-core:guard_resolve_surface.rs … | pub(super) |
| core | `resolve::preflight::StepReport::new` | method | 5: candler-core:guard_reference_pin.rs, candler-core:guard_resolve.rs, candler-core:guard_resolve_surface.rs … | pub(crate) |
| core | `resolve::reference::PinStore::held` | method | 1: candler-core:guard_reference_plan.rs | pub(crate) |
| core | `resolve::reference::Pinned` | struct | 1: candler-core:guard_reference_plan.rs | pub(crate) |
| core | `resolve::steps::egress::EgressRefusal` | enum | 2: candler-core:guard_egress_setting.rs, candler-core:guard_refusal_codes.rs | pub(crate) |
| core | `resolve::steps::egress::EgressRefusal::detail` | method | 1: candler-core:guard_egress_setting.rs | pub(crate) |
| core | `resolve::steps::egress::EgressStep` | struct | 1: candler-core:guard_egress_setting.rs | pub(super) |
| core | `resolve::steps::egress::EgressStep::new` | method | 1: candler-core:guard_egress_setting.rs | pub(crate) |
| core | `resolve::steps::egress::HostPort` | struct | 2: candler-core:guard_egress_proxy.rs, candler-core:guard_egress_setting.rs | pub(crate) |
| core | `resolve::steps::egress::settle` | function | 4: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `resolve::steps::ground_truth::GroundTruth::new` | method | 4: candler-core:guard_ground_truth_refusal.rs, candler-core:guard_ref_context.rs, candler-core:guard_reference_pin.rs … | delete or cfg(test) |
| core | `resolve::steps::ground_truth::GroundTruthRefusal` | enum | 1: candler-core:guard_refusal_codes.rs | pub(crate) |
| core | `resolve::steps::ground_truth::TruthFile` | struct | 4: candler-core:guard_ground_truth_refusal.rs, candler-core:guard_ref_context.rs, candler-core:guard_reference_pin.rs … | private |
| core | `resolve::steps::identity::HarnessIdentityStep` | struct | 1: candler-core:support/harness_facts.rs | pub(super) |
| core | `resolve::steps::identity::HarnessIdentityStep::new` | method | 1: candler-core:support/harness_facts.rs | pub(crate) |
| core | `resolve::steps::image::ImageIdStep` | struct | 6: candler-core:guard_declared_inputs.rs, candler-core:guard_image.rs, candler-core:guard_ref_context.rs … | pub(super) |
| core | `resolve::steps::image::ImageIdStep::new` | method | 6: candler-core:guard_declared_inputs.rs, candler-core:guard_image.rs, candler-core:guard_ref_context.rs … | pub(crate) |
| core | `resolve::steps::reference_pin::ReferencePinStep` | struct | 3: candler-core:guard_ground_truth_refusal.rs, candler-core:guard_ref_context.rs, candler-core:guard_reference_pin.rs | pub(super) |
| core | `resolve::steps::reference_pin::ReferencePinStep::new` | method | 3: candler-core:guard_ground_truth_refusal.rs, candler-core:guard_ref_context.rs, candler-core:guard_reference_pin.rs | pub(crate) |
| core | `resolve::steps::reference_pin::ReferenceRefusal` | enum | 2: candler-core:guard_reference_pin.rs, candler-core:guard_refusal_codes.rs | pub(crate) |
| core | `resolve::steps::register_reference_steps` | function | 1: candler-core:support/pins.rs | private |
| core | `resolve::steps::session::MODE_SESSION` | constant | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `resolve::steps::session::SessionModeStep` | struct | 1: candler-core:guard_session.rs | pub(super) |
| core | `resolve::steps::session::SessionModeStep::new` | method | 1: candler-core:guard_session.rs | pub(crate) |
| core | `resolve::steps::session::SessionRefusal` | enum | 1: candler-core:guard_refusal_codes.rs | pub(crate) |
| core | `resolve::steps::session::SessionRefusal::check` | method | 1: candler-core:guard_session.rs | pub(crate) |
| core | `resolve::steps::session::settle` | function | 4: candler-core:guard_container_e2e/egress_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_egress_proxy.rs … | pub(crate) |
| core | `runner::JobGateway` | struct | 3: candler-core:guard_container_e2e/controls_e2e.rs, candler-core:guard_job_runtime.rs, candler-core:support/job_orchestrate.rs | pub(crate) |
| core | `runner::JobMeter` | struct | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `runner::JobMeter::new` | method | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `runner::RunControl` | struct | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `runner::RunOutcome` | struct | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `runner::RunStatus` | enum | 1: candler-core:guard_job_orchestrate.rs | private |
| core | `runner::evidence::OutputDigest` | struct | 2: candler-core:guard_declared_inputs.rs, candler-core:guard_run_evidence.rs | pub(super) |
| core | `runner::evidence::census::CensusError` | enum | 1: candler-core:guard_harness_facts.rs | pub(crate) |
| core | `runner::evidence::census::census_instructions` | function | 2: candler-harness-claude-code:guard_claude_code_driver.rs, candler-harness-opencode:guard_opencode_driver.rs | pub(crate) |
| core | `runner::evidence::run::RunFacts::new` | method | 1: candler-core:support/harness_facts.rs | pub(crate) |
| core | `runner::evidence::run::run_values` | function | 1: candler-core:support/harness_facts.rs | pub(crate) |
| core | `runner::evidence::session::ControlRef` | struct | 2: candler-core:guard_controls.rs, candler-core:support/session_rig.rs | pub(crate) |
| core | `runner::evidence::tree::EvidenceError` | enum | 1: candler-core:guard_run_evidence.rs | pub(crate) |
| core | `runner::evidence::tree::tree_json` | function | 1: candler-core:guard_run_evidence.rs | pub(crate) |
| core | `runner::exec::apply_harness_env` | function | 1: candler-core:support/harness_facts.rs | private |
| core | `runner::exec::cell::CellRun` | struct | 4: candler-core:guard_controls.rs, candler-core:guard_egress_proxy.rs, candler-core:guard_reference_plan.rs … | pub(crate) +use |
| core | `runner::exec::cell::CellRun::new` | method | 4: candler-core:guard_controls.rs, candler-core:guard_egress_proxy.rs, candler-core:guard_reference_plan.rs … | pub(crate) |
| core | `runner::exec::cell::CellRun::with_control` | method | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `runner::exec::cell::ExecError` | enum | 2: candler-core:guard_refusal_codes.rs, candler-core:support/session_rig.rs | pub(crate) +use |
| core | `runner::exec::collect::RetryDecision` | enum | 1: candler-core:guard_run_exec.rs | delete or cfg(test) |
| core | `runner::exec::collect::retry_decision` | function | 1: candler-core:guard_run_exec.rs | delete or cfg(test) |
| core | `runner::exec::ends::EndInput` | struct | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::new` | method | 1: candler-core:guard_run_exec.rs | pub(crate) |
| core | `runner::exec::ends::EndInput::with_attempt` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_client_exit` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_collect_ok` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_container_started` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_deadline` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_gateway_failed` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_inspect` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_stop` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::EndInput::with_trace` | method | 1: candler-core:guard_run_exec.rs | pub(super) |
| core | `runner::exec::ends::Retry` | enum | 1: candler-core:guard_run_exec.rs | pub(crate) |
| core | `runner::exec::ends::TraceFacts` | enum | 1: candler-core:guard_run_exec.rs | delete or cfg(test) |
| core | `runner::exec::exec_run` | function | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `runner::exec::gather::collect_files` | function | 5: candler-core:guard_build_context.rs, candler-harness-claude-code:conformance.rs, candler-harness-opencode:conformance.rs … | private |
| core | `runner::exec::gather::collect_outputs` | function | 1: candler-core:guard_declared_inputs.rs | pub(super) |
| core | `runner::exec::mount_inputs` | function | 1: candler-core:guard_container_e2e/preflight_e2e.rs | private |
| core | `runner::exec::mounted_inputs` | function | 1: candler-core:guard_container_e2e/preflight_e2e.rs | pub(crate) |
| core | `runner::exec::seal::RawStreamFile::new` | method | 1: candler-core:guard_run_exec.rs | pub(crate) |
| core | `runner::exec::session::CloseRule` | struct | 1: candler-core:guard_session.rs | private |
| core | `runner::exec::session::CloseRule::due_at` | method | 1: candler-core:guard_session.rs | private |
| core | `runner::exec::session::CloseRule::new` | method | 1: candler-core:guard_session.rs | pub(crate) |
| core | `runner::exec::session::CloseRule::observe` | method | 1: candler-core:guard_session.rs | private |
| core | `runner::exec::session::Verdict` | enum | 2: candler-core:guard_census_gateway.rs, candler-core:guard_comparability.rs | pub(crate) |
| core | `runner::exec::spawn::LiveHandle` | struct | 1: candler-core:guard_harness_facts.rs | pub(super) |
| core | `runner::exec::spawn::LiveHandle::finish` | method | 1: candler-core:guard_harness_facts.rs | pub(crate) |
| core | `runner::exec::spawn::LiveHandle::observed` | method | 1: candler-core:guard_harness_facts.rs | pub(super) |
| core | `runner::exec::spawn::LiveObserver` | struct | 1: candler-core:guard_harness_facts.rs | private (probe fell back to pub(crate)) |
| core | `runner::exec::spawn::LiveTrace` | struct | 1: candler-core:guard_harness_facts.rs | private (probe fell back to pub(crate)) |
| core | `runner::exec::spawn::RunStopper` | struct | 2: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_stop.rs | pub(super) |
| core | `runner::exec::spawn::RunStopper::new` | method | 2: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `runner::exec::spawn::RunStopper::request` | method | 2: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `runner::exec::spawn::live_observer` | function | 1: candler-core:guard_harness_facts.rs | delete or cfg(test) |
| core | `runner::exec::stage_cell` | function | 1: candler-core:guard_reference_plan.rs | pub(crate) |
| core | `runner::plan::CellId` | type_alias | 2: candler-core:guard_egress_proxy.rs, candler-core:guard_run_plan.rs | pub(crate) |
| core | `runner::plan::ExperimentLock` | struct | 1: candler-core:guard_run_plan.rs | delete or cfg(test) |
| core | `runner::run_order` | function | 2: candler-core:guard_job_orchestrate.rs, candler-core:guard_run_plan.rs | pub(super) (probe fell back to pub(crate)) +use |
| core | `runner::seed_of` | function | 2: candler-core:guard_job_orchestrate.rs, candler-core:guard_run_plan.rs | pub(super) (probe fell back to pub(crate)) +use |
| core | `store::Store::blob_path` | method | 1: candler:guard_run_context_files.rs | private |
| core | `store::Store::next_attempt` | method | 1: candler-core:guard_store.rs | pub(crate) |
| core | `store::Store::put_blob` | method | 2: candler-core:guard_run_context.rs, candler-core:guard_store.rs | pub(crate) |
| core | `store::Store::put_blob_from_path` | method | 1: candler-core:guard_store.rs | pub(crate) |
| core | `store::Store::raw_path` | method | 1: candler-core:guard_seams.rs | pub(crate) |
| core | `store::Store::read_tree` | method | 2: candler-core:guard_run_context.rs, candler-core:guard_store.rs | pub(crate) |
| core | `store::Store::seal_interrupted` | method | 1: candler-core:guard_store.rs | pub(crate) |
| core | `store::layout::StoreLayout::blob` | method | 4: candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_e2e/preflight_e2e.rs, candler-core:guard_import_mini.rs … | pub(crate) |
| core | `store::layout::StoreLayout::blobs_dir` | method | 1: candler:guard_run_evaluate.rs | pub(super) |
| core | `store::layout::StoreLayout::manifest` | method | 1: candler:guard_analyze.rs | pub(crate) |
| core | `store::layout::StoreLayout::outcome` | method | 2: candler-core:guard_evaluate_job.rs, candler-core:guard_import_mini.rs | pub(crate) |
| core | `store::layout::StoreLayout::outcome_partial` | method | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `store::layout::StoreLayout::outcomes_dir` | method | 2: candler:guard_cli_evaluate.rs, candler:support/seam.rs | private |
| core | `store::layout::StoreLayout::raw` | method | 1: candler-core:guard_import_mini.rs | pub(crate) |
| core | `store::layout::StoreLayout::raw_dir` | method | 1: candler-core:guard_run_context.rs | pub(super) |
| core | `store::layout::StoreLayout::run_dir` | method | 1: candler-core:guard_run_context.rs | pub(crate) |
| core | `store::layout::StoreLayout::run_outcomes_dir` | method | 1: candler-core:guard_import_mini.rs | pub(super) |
| core | `store::layout::StoreLayout::runs_dir` | method | 3: candler:guard_cli_run.rs, candler:guard_input_seam.rs, candler:guard_run_evaluate.rs | pub(super) |
| core | `store::layout::StoreLayout::tree` | method | 1: candler-core:guard_import_mini.rs | pub(crate) |
| core | `store::outcome::OutcomeWriter` | struct | 8: candler-core:guard_engine.rs, candler-core:guard_seams.rs, candler-core:guard_store.rs … | pub(crate) |
| core | `store::outcome::OutcomeWriter::append` | method | 8: candler-core:guard_engine.rs, candler-core:guard_seams.rs, candler-core:guard_store.rs … | pub(crate) |
| core | `store::outcome::OutcomeWriter::commit` | method | 8: candler-core:guard_engine.rs, candler-core:guard_seams.rs, candler-core:guard_store.rs … | pub(crate) |
| core | `store::outcome::OutcomeWriter::create` | method | 8: candler-core:guard_engine.rs, candler-core:guard_seams.rs, candler-core:guard_store.rs … | pub(crate) |
| core | `store::run::RunWriter::done` | method | 3: candler-core:guard_run_context.rs, candler-core:guard_seams.rs, candler-core:guard_store.rs | pub(crate) |
| core | `store::run::RunWriter::manifest` | method | 1: candler:guard_analyze.rs | pub(crate) |
| core | `store::run::RunWriter::raw` | method | 2: candler-core:guard_seams.rs, candler-core:guard_store.rs | pub(crate) |
| core | `store::run::RunWriter::trace` | method | 2: candler-core:guard_seams.rs, candler-core:guard_store.rs | pub(crate) |
| core | `store::run::RunWriter::tree` | method | 2: candler-core:guard_run_context.rs, candler-core:guard_store.rs | pub(crate) |
| core | `supervise::Supervisor::guard` | method | 1: candler-core:guard_container_e2e/container_stop_e2e.rs | pub(crate) |
| core | `supervise::Supervisor::run_captured` | method | 2: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::Supervisor::spawn` | method | 9: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs … | pub(crate) |
| core | `supervise::Supervisor::with_sweeper` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::hook::HookError` | enum | 2: candler-core:guard_container_guard.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `supervise::hook::StopHook` | trait | 3: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `supervise::hook::StopHookCtx` | struct | 3: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `supervise::hook::StopHookCtx::new` | method | 3: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `supervise::http::is_loopback` | function | 1: candler-core:guard_supervise.rs | delete or cfg(test) |
| core | `supervise::platform::Liveness` | enum | 1: candler-core:guard_supervise.rs | pub(super) |
| core | `supervise::platform::ProcFile` | enum | 1: candler-core:guard_signal.rs | delete or cfg(test) |
| core | `supervise::platform::ProcStat` | struct | 1: candler-core:guard_signal.rs | delete or cfg(test) |
| core | `supervise::platform::ProcStat::parse` | method | 1: candler-core:guard_signal.rs | delete or cfg(test) |
| core | `supervise::platform::process_start` | function | 8: candler-core:guard_container_e2e/supervision_gates_e2e.rs, candler-core:guard_job_runtime.rs, candler-core:guard_signal.rs … | pub(crate) |
| core | `supervise::platform::read_proc_checked` | function | 1: candler-core:guard_signal.rs | delete or cfg(test) |
| core | `supervise::reap::ReapRefusal` | enum | 1: candler-core:guard_supervise.rs | private |
| core | `supervise::spawn::Child::record` | method | 5: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_supervise.rs … | delete or cfg(test) |
| core | `supervise::spawn::Child::stop` | method | 4: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_supervise.rs … | pub(crate) |
| core | `supervise::spawn::Child::stop_handle` | method | 2: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `supervise::spawn::Child::take_stdin` | method | 1: candler-core:guard_container_e2e/create_e2e.rs | pub(crate) |
| core | `supervise::spawn::Child::wait` | method | 6: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs … | pub(crate) |
| core | `supervise::spawn::FrameObserver` | trait | 1: candler-core:guard_harness_facts.rs | pub(crate) |
| core | `supervise::spawn::OutputSpec` | enum | 6: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_record.rs … | delete or cfg(test) |
| core | `supervise::spawn::OutputSpec::framed` | method | 6: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_e2e/mcp_tools_e2e.rs, candler-core:guard_container_record.rs … | pub(crate) |
| core | `supervise::spawn::SpawnRequest::builder` | method | 12: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder` | struct | 1: candler-core:guard_supervise.rs | private (probe fell back to pub(crate)) |
| core | `supervise::spawn::SpawnRequestBuilder::argv` | method | 12: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::build` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::deadline` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::env` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::marker` | method | 12: candler-core:guard_container_e2e/container_run_e2e.rs, candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs … | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::record_dir` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::run` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::stderr` | method | 5: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_record.rs, candler-core:guard_seams.rs … | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::stdin` | method | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::stdout` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::stop` | method | 1: candler-core:guard_supervise.rs | pub(crate) |
| core | `supervise::spawn::SpawnRequestBuilder::stop_hook` | method | 3: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_guard.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `supervise::spawn::StdinSpec` | enum | 1: candler-core:support/session_rig.rs | pub(crate) |
| core | `supervise::stop::Captured` | struct | 1: candler-core:guard_container_e2e/container_run_e2e.rs | pub(crate) |
| core | `supervise::stop::Ended` | enum | 6: candler-core:guard_container_e2e/container_stop_e2e.rs, candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_guard.rs … | pub(crate) |
| core | `supervise::stop::Exit::new` | method | 1: candler-core:guard_container_record.rs | pub(crate) |
| core | `supervise::stop::StepRecord` | struct | 2: candler-core:guard_container_record.rs, candler-core:guard_supervise.rs | pub(super) (probe fell back to pub(crate)) |
| core | `supervise::stop::StopHandle` | struct | 2: candler-core:guard_container_e2e/create_e2e.rs, candler-core:guard_container_stop.rs | pub(crate) |
| core | `supervise::stop::StraySweeper` | trait | 2: candler-core:guard_signal.rs, candler-core:guard_supervise.rs | pub(crate) |
| core | `trace::NormaliseError` | enum | 1: candler-core:guard_seams.rs | pub(crate) |
| core | `tree::BuildContext` | struct | 2: candler-core:guard_build_context.rs, candler-core:guard_ref_context.rs | pub(crate) |
| core | `tree::BuildContext::digest` | method | 2: candler-core:guard_build_context.rs, candler-core:guard_ref_context.rs | pub(crate) |
| core | `tree::BuildContext::of` | method | 1: candler-core:guard_build_context.rs | pub(crate) |
| core | `tree::BuildContext::read` | method | 2: candler-core:guard_build_context.rs, candler-core:guard_ref_context.rs | pub(crate) |
| core | `tree::BuildContext::walk` | method | 1: candler-core:guard_build_context.rs | pub(crate) |
| core | `tree::Listing` | struct | 1: candler-core:guard_build_context.rs | pub(crate) |
| core | `tree::Listing::stage` | method | 1: candler-core:guard_build_context.rs | pub(crate) |
| core | `tree::Walk` | struct | 1: candler-core:guard_build_context.rs | pub(crate) |
| core | `tree::Walk::list` | method | 1: candler-core:guard_build_context.rs | pub(crate) |
| core | `tree::WalkError` | enum | 1: candler-core:guard_build_context.rs | pub(crate) |
| harness | `spec::Action::http` | method | 1: candler-harness:support/mod.rs | delete or cfg(test) |
| harness | `spec::Action::with_session_id` | method | 1: candler-harness:conformance_shapes.rs | private |
| harness | `spec::Cell::get` | method | 1: candler-harness:support/mod.rs | pub(crate) |
| harness | `spec::CollectSpec::command` | method | 2: candler-harness:conformance_shapes.rs, candler-harness:support/mod.rs | delete or cfg(test) |
| harness | `spec::CommandSpec::uses_session_id` | method | 1: candler-harness-opencode:guard_opencode_driver.rs | private |
| harness | `spec::CommandSpec::with_session_id` | method | 1: candler-harness:guard_session_id.rs | private |
| harness | `spec::EffortLevel::from_text` | method | 1: candler-harness-opencode:guard_opencode_driver.rs | private |
| harness | `spec::EnvEntry::secret` | method | 1: candler-core:guard_container_run.rs | delete or cfg(test) |
| harness | `spec::HARNESS_IDS` | constant | 1: candler:guard_driver_answers.rs | pub(crate) |
| harness | `spec::PermissionMode::from_text` | method | 1: candler-harness-opencode:guard_opencode_driver.rs | private |
| harness-claude-code | `detect::init_version` | function | 1: candler:guard_ingest.rs | pub(crate) |
| harness-claude-code | `session::Tracker` | struct | 1: candler-core:guard_session.rs | pub(crate) |
| schemas | `canonical::from_text` | function | 1: candler-schemas:guard_jcs.rs | delete or cfg(test) |
| schemas | `evaluation::EvaluatorEnvironment` | struct | 1: candler-schemas:guard_evaluator_protocol.rs | private |
| schemas | `evaluation::LogParams` | struct | 1: candler-schemas:guard_evaluator_protocol.rs | private |
| schemas | `evaluation::OutcomeParams::builder` | method | 1: candler-schemas:guard_evaluator_protocol.rs | delete or cfg(test) |
| schemas | `evaluation::OutcomeParamsBuilder` | struct | 1: candler-schemas:guard_evaluator_protocol.rs | delete or cfg(test) |
| schemas | `evaluation::OutcomeParamsBuilder::build` | method | 1: candler-schemas:guard_evaluator_protocol.rs | delete or cfg(test) |
| schemas | `evaluation::OutcomeParamsBuilder::record` | method | 1: candler-schemas:guard_evaluator_protocol.rs | delete or cfg(test) |
| schemas | `evaluation::ProgressParams` | struct | 1: candler-schemas:guard_evaluator_protocol.rs | private |
| schemas | `evaluation::ProtocolVersion` | struct | 2: candler-schemas:guard_evaluator_protocol.rs, candler-schemas:guard_refusal.rs | private |
| schemas | `evaluation::ProtocolVersion::accepts` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `evaluation::ProtocolVersion::new` | method | 1: candler-schemas:guard_refusal.rs | pub(crate) |
| schemas | `evaluation::RequestCancelled` | struct | 1: candler-schemas:guard_evaluator_protocol.rs | delete or cfg(test) |
| schemas | `evaluation::RequestSide` | enum | 1: candler-schemas:guard_evaluator_protocol.rs | delete or cfg(test) |
| schemas | `evaluation::RunContext::artifacts` | method | 1: candler:guard_run_context_files.rs | delete or cfg(test) |
| schemas | `evaluation::RunContext::inputs` | method | 1: candler-core:guard_run_context.rs | delete or cfg(test) |
| schemas | `evaluation::RunContext::manifest` | method | 1: candler-core:guard_run_context.rs | delete or cfg(test) |
| schemas | `evaluation::RunContext::raw` | method | 1: candler-core:guard_run_context.rs | delete or cfg(test) |
| schemas | `evaluation::RunContext::trace` | method | 1: candler-core:guard_run_context.rs | delete or cfg(test) |
| schemas | `evaluation::SuiteFile::source` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `execution::Comparable::from_resolution` | method | 1: candler-schemas:guard_cell_digest.rs | delete or cfg(test) |
| schemas | `execution::EnvironmentRef::new` | method | 1: candler-schemas:guard_cell_digest.rs | delete or cfg(test) |
| schemas | `execution::EventPayload::kind` | method | 3: candler-schemas:guard_event_kinds.rs, candler-schemas:guard_execution_wire.rs, candler:guard_cli_kill_live.rs | delete or cfg(test) |
| schemas | `execution::EventPayload::unknown` | method | 1: candler-schemas:guard_event_kinds.rs | delete or cfg(test) |
| schemas | `execution::ExperimentInput::new` | method | 1: candler-core:guard_declared_inputs.rs | pub(crate) |
| schemas | `execution::ImportRecord::rules` | method | 1: candler-schemas:guard_cell_digest.rs | delete or cfg(test) |
| schemas | `execution::RunManifest::sources` | method | 1: candler-schemas:guard_cell_digest.rs | delete or cfg(test) |
| schemas | `generate::BLESS_ENV` | constant | 1: candler-schemas:schema_drift.rs | delete or cfg(test) |
| schemas | `generate::GeneratedSchema` | struct | 1: candler-schemas:guard_pattern_vectors.rs | delete or cfg(test) |
| schemas | `generate::GeneratedSchema::of` | method | 1: candler-schemas:guard_pattern_vectors.rs | delete or cfg(test) |
| schemas | `generate::SchemaFileError` | enum | 2: /rustc/b940084d7eb6a299eb4bfeb8e34901bc051e7ac4/library/core:panic.rs, candler-schemas:schema_drift.rs | delete or cfg(test) |
| schemas | `generate::check_or_bless` | function | 1: candler-schemas:schema_drift.rs | delete or cfg(test) |
| schemas | `generate::unexpected_files` | function | 1: candler-schemas:schema_drift.rs | delete or cfg(test) |
| schemas | `outcome::Cause::is_legacy` | method | 1: candler-schemas:outcome_properties.rs | pub(crate) |
| schemas | `outcome::Evidence::note` | method | 1: candler-core:guard_engine.rs | delete or cfg(test) |
| schemas | `outcome::Fraction::new` | method | 1: candler-schemas:outcome_properties.rs | pub(crate) |
| schemas | `outcome::OutcomeRecord::validate` | method | 2: candler-schemas:outcome_fixtures.rs, candler-schemas:outcome_properties.rs | private |
| schemas | `outcome::Probability::new` | method | 1: candler-schemas:outcome_properties.rs | pub(crate) |
| schemas | `outcome::Value::counts` | method | 1: candler-schemas:outcome_properties.rs | delete or cfg(test) |
| schemas | `outcome::Value::fraction` | method | 1: candler-schemas:outcome_properties.rs | delete or cfg(test) |
| schemas | `process::ProcessStart::linux` | method | 1: candler-core:guard_signal.rs | delete or cfg(test) |
| schemas | `refusal::RefusalCode::as_str` | method | 6: candler-harness-claude-code:guard_claude_code_driver.rs, candler-harness-opencode:guard_opencode_driver.rs, candler-schemas:guard_execution_wire.rs … | pub(crate) |
| schemas | `refusal::RefusalCode::new` | method | 1: candler-schemas:guard_refusal.rs | pub(crate) |
| schemas | `refusal::RefusalRecord::code` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `refusal::RefusalRecord::file` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `refusal::RefusalRecord::message` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `refusal::RefusalRecord::of` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `refusal::RefusalRecord::path` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `refusal::RefusalRecord::side` | method | 1: candler-schemas:guard_refusal.rs | delete or cfg(test) |
| schemas | `refusal::Side::as_str` | method | 3: candler-schemas:guard_refusal.rs, candler:commands/refusal.rs, candler:support/contract_pages/refusals.rs | pub(crate) |
| schemas | `trace::Session::model` | method | 1: candler-harness-opencode:guard_opencode_driver.rs | delete or cfg(test) |
| schemas | `trace::TraceFile::header` | method | 1: candler-core:guard_seams.rs | delete or cfg(test) |

## Test-only items that stay (documented library API)

Named in a crate README or `__design__/architecture.md` (the check is by name inside backticks: a human should confirm in campaign 2).

| crate | path | kind | test users |
|---|---|---|---|
| core | `analysis::blocking::Design` | enum | 2 |
| core | `analysis::blocking::Stratum` | struct | 4 |
| core | `analysis::holm::rejected` | function | 1 |
| core | `analysis::newcombe::Difference` | struct | 2 |
| core | `analysis::splitmix::SplitMix64` | struct | 1 |
| core | `analysis::tally::Rate` | struct | 3 |
| core | `evaluation::client::Unreported` | struct | 1 |
| core | `evaluation::context::assemble` | function | 2 |
| core | `evaluation::engine::evaluate` | function | 1 |
| core | `frames::FrameReader` | struct | 5 |
| core | `frames::FrameWriter` | struct | 1 |
| core | `frames::frame_bytes` | function | 1 |
| core | `import::read::digest_of` | function | 1 |
| core | `isolation::control::outcome` | function | 1 |
| core | `isolation::gateway::Gateway` | trait | 9 |
| core | `isolation::gateway::GatewayLogs` | struct | 1 |
| core | `isolation::gateway::GatewayLogs::read_since` | method | 1 |
| core | `isolation::gateway::census_of` | function | 4 |
| core | `isolation::image::context_digest` | function | 3 |
| core | `jobs::orchestrate::controls::Control` | enum | 1 |
| core | `jobs::orchestrate::controls::Identity` | struct | 1 |
| core | `jobs::orchestrate::session::record_packages` | function | 1 |
| core | `jobs::slots::Slot` | struct | 3 |
| core | `resolve::paths::Class` | enum | 1 |
| core | `resolve::paths::Kind` | enum | 1 |
| core | `resolve::steps::env::check` | function | 1 |
| core | `runner::evidence::Inputs` | struct | 7 |
| core | `runner::evidence::census::census` | function | 3 |
| core | `runner::evidence::leak::input_leak` | function | 2 |
| core | `runner::evidence::session::Idle` | enum | 1 |
| core | `runner::exec::ends::End` | struct | 1 |
| core | `runner::exec::ends::classify_end` | function | 1 |
| core | `supervise::platform::liveness` | function | 1 |
| core | `supervise::spawn::Child` | struct | 10 |
| core | `trace::normalise` | function | 1 |
| core | `tree::Kind` | enum | 1 |
| harness-claude-code | `ClaudeCodeReader` | struct | 8 |
| harness-claude-code | `ClaudeCodeReader::new` | method | 8 |
| harness-claude-code | `supported` | function | 1 |
| harness-opencode | `supported` | function | 1 |
| schemas | `canonical::check` | function | 1 |
| schemas | `generate::generated_schemas` | function | 1 |

## Candidates dropped

No candidate was dropped at the final probe.

First-pass test-only items that the compiler showed to have a product user outside the crate (never candidates): 40. Cause in the cases looked at: the user is a macro expansion (`$crate::…` in an exported macro) or the item is the type of a value returned by a public function and used without being named. Full list in the probe data kept in scratch; not repeated here.

Visibility fallbacks in the final probe (proposed private/pub(super) that the compiler refused, widened to pub(crate)): 24 (shown as "probe fell back" in the table).

## Method

1. `RUSTC_BOOTSTRAP=1 cargo rustdoc -p <crate> --lib -- -Zunstable-options --output-format json` through the shared wrapper, without the `test-support` feature, public items only; `candler` is a binary (no library target), counted from `--bin --document-private-items` JSON.
2. A script walks each JSON from the crate root through public modules and `pub use` re-exports (globs included) and collects every function, struct, enum, trait, const, static, type alias and inherent method/associated const; trait impls, blanket impls, fields, variants and modules are only counted. Items reachable only through a private module are not listed.
3. A second pass tokenises every `.rs` file under `crates/*` (comments and string contents stripped), splits out `#[cfg(test)]` regions and `cfg(test)`-declared module files (these, `tests/` directories, `tests.rs` and the three test crates are "tests"), and records per file the identifiers, `::` paths, `use` trees and method calls. An outside file counts as a strong user when a path starting at a `candler_*` crate ends in the item's name (or `Type::method`, or a unique-name call), weak when only the bare name matches. This is the first-pass class; it is only a cross-check.
4. **The compiler is the oracle.** On a scratch branch every item is narrowed to `pub(crate)` at once (re-exports rewritten), `cargo check --workspace --lib --bins --keep-going --message-format=json` is run, and every privacy error (E0603, E0624, E0364/5, "type is private") is mapped through its "defined here" note to the item, which is un-narrowed; repeated until the build passes (24 rounds). Items left narrowed have no non-test user outside the crate. An item is **product** if the compiler refused it, else it is **test-only** if the same state, checked with `--workspace --all-targets` (repeated, un-narrowing hit items, until stable), breaks a test file, else **unused**. This resolves the ambiguity of name matching (shared names, calls on values of unnamed types) for every item, not only the candidates.
5. Visibility proposals come from the crate-internal non-test users (step 3) and the `dead_code` warnings of the all-`pub(crate)` state; a final probe applies the proposals and falls back to `pub(crate)` where the compiler refuses.
6. Items whose declaration is produced by a derive or macro (e.g. `derive_builder` accessors) have no editable `pub` and are reported as unresolved, not guessed.

Limits: privacy errors that an earlier error hides in the same crate only show in a later round, hence the loops; a name-only fallback maps an error without a "defined here" note to every item of that name (it can only over-drop, never add a candidate); users compiled only under features (`test-support`, e2e) are invisible; the one doctest in `candler-schemas/src/refusal.rs` is not checked; the `candler` binary's own `pub` items are not narrowed here (nothing outside the crate can reach them).

## Scope notes

- The `test-support` and `cfg(any(test, feature))` items (the seams that `signal_decision` and `supervisor_seams` rule on: `Guard::with_*`, `Inspector`, `ProcMarkerSweeper::with_listing`, `holds_group`, `with_signaller`/`Signaller`, `kill_all`/`signal_all`, `destroyer_for_tests`, `DockerControlRunner::run_in`, `GatewayHandle::secret_hex`) are not in this inventory: the rustdoc build is without the feature. They are depth 1's.
- Taken before those seams change: campaign 2 re-checks each row against its tip.
- Unused items are counted, not proposed. The full list is in `pub_inventory_unused_v0.csv` (crate, path, kind, defined at, whether a crate-internal non-test user exists).

## Coordinator re-check against the tip before depth 2

Re-checked on the integration tip `8ec7a44f` (depth 1 merged): every one of the 517 candler-core test-only rows still names an item declared at its module, except three whose declaration the name check did not find at the listed module (`jobs::orchestrate::session::JobSession::close`, `supervise::spawn::Child::stop_handle`, `supervise::spawn::Child::wait`); campaign 2 re-checks those by hand. **No row is resolved by depth 1**: the seams `signal_decision` and `supervisor_seams` deleted were all `cfg(feature = "test-support")`-gated, so this inventory (built without the feature) never listed them. Depth 1 did change the test users of rows in `supervise`, `jobs::runtime` and `isolation`: the "test users" column is stale there, the class is not.

Items still gated on the tip, outside this inventory, for `narrow_core`: `supervise::signal` (`pub` under the feature, `supervise/mod.rs:31-36`), `Guard::signal_all` (`signal/mod.rs:203`, no caller), `DockerControlRunner::run_in` (`controls.rs:604`, `cfg(any(test, feature))`), the feature itself (`candler-core/Cargo.toml:15`, self dev-dependency `:46`), `candler/Cargo.toml:29`, and the README §Feature paragraph. `tests/it/guard_signal.rs` is the last user of the feature-public `Signaller` and `Guard::new`.
