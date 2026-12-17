# Leaf report: classify the test-only `pub` items of `data` (v0, joint 1)

Branch `test/pub-class-data`, base `test/pub-classification` at `aa3c6445`. Basis for every verdict:
`__design__/architecture.md`, "What a crate exposes" (C1-C4). A caller count or a test never decides a
row.

## Method

Every `pub fn`, `struct`, `enum`, `const`, `type`, `trait` and `use`, methods included, in
`crates/candler-core/src/{store,import,frames,trace}/` and `tree.rs` (175 items in 19 files) was narrowed
to `pub(crate)` locally (reverted before this commit). `cargo check --workspace --all-targets
--keep-going` then ran in a loop that restored the item each privacy error named (its "defined here"
span), type errors included (E0603, E0624, E0446, `private_interfaces`).

- Pass 1 (users outside the module that are not tests): `candler` `src/` (ingest, inspect, analyze, ls,
  run, evaluate, supervise, kill, ps, watch, common, drivers) and `candler-test-core` `fixtures::store`
  (fixtures, not a consumer, but compiled by every test; it needs `Store`, `Existing`, `RunWriter`,
  `RunWriter::create`, all API under C2). 59 items restored: `Store`, `StoreLayout` and its methods the
  CLI calls (`new`, `root`, `trace`, `done`, `job_dir`, `experiment_lock`), `Store::{init, open, layout,
  runs, read_manifest, read_trace, outcome_files, read_outcomes}`, `RunWriter`, `Existing`, `RunEntry`,
  `OutcomeFileRef`, `StoreError`, `import`, `ImportRules` and its builder (every rule type and method),
  `ImportReport`, `RawReport`, `Skipped`, `SkipReason`, `ImportError`, `RawIngestError`,
  `ingest_raw_with`, `Recognised` and `Recognised::new`, `ReaderFactory`, `TranscriptForm`,
  `render_transcript`. These are not rows; their clauses are C1 (`ingest`, `inspect`/`show`) and C4.
- Pass 2 (what only tests reach): 72 items, the rows. The same loop run over the tests restored each
  item a test names; the `private_interfaces` warnings (C4 facts) and the `dead_code` warnings of the
  lib build (items no production code calls) were read from the narrowed build.
- 41 of the 175 items have no user outside the crate at all, not even a test (the unused list, out of
  scope): among them `tree::{Links, Names, Screen, Kind, Entry, Refusal, Walk::new, Walk::screen,
  Listing::entries, tree_digest, BuildContext::to_json}` and `FrameReader::frames`.

Guard ids in the table: G-store `tests/it/guard_store.rs` (4 tests), G-run-exec `guard_run_exec.rs`
(`b29_ends_table`), G-import-mini `guard_import_mini.rs` (26), G-ingest `candler/tests/it/guard_ingest.rs`
(19), G-golden `guard_golden.rs` (2, ignored), G-build-context `guard_build_context.rs` (4).

## Table

73 rows: 44 API, 27 internal, 2 doubt (D2). Outside users are the files the compiler named while the
item was narrowed, plus the doc-named rows. `cli:` marks a test of the `candler` crate.

| item (path) | kind | outside users today (files) | verdict | clause | route | guards affected | note / doubt |
|---|---|---|---|---|---|---|---|
| `store/blob::Store::blob_path` | fn | cli:guard_run_context_files, guard_declared_inputs, guard_import_mini, guard_run_context, guard_store | API | C2 (`blob`) | none | - | README: `blob` (write-once content); D1 |
| `store/blob::Store::put_blob` | fn | guard_run_context, guard_store | API | C2 (`blob`) | none | - | README: `blob` (write-once content); D1 |
| `store/blob::Store::put_blob_from_path` | fn | guard_store | API | C2 (`blob`) | none | - | README: `blob` (write-once content); D1 |
| `store/layout::StoreLayout::runs_dir` | fn | cli:guard_cli_run, cli:guard_input_seam, cli:guard_run_evaluate | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::run_dir` | fn | guard_run_context | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::manifest` | fn | cli:guard_analyze, guard_import_mini, guard_run_context | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::tree` | fn | guard_import_mini | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::raw_dir` | fn | guard_run_context | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::raw` | fn | guard_import_mini | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::blobs_dir` | fn | cli:guard_run_evaluate | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::blob` | fn | guard_container_e2e/mcp_tools_e2e, guard_container_e2e/preflight_e2e, guard_import_mini, guard_run_context | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::outcomes_dir` | fn | cli:guard_cli_evaluate, cli:support/seam | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::run_outcomes_dir` | fn | guard_import_mini | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::outcome` | fn | guard_evaluate_job, guard_import_mini | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/layout::StoreLayout::outcome_partial` | fn | guard_import_mini | API | C2 (`layout`) | none | - | README: `layout` (every path); the frozen on-disk layout a consumer reads; D1 |
| `store/outcome::OutcomeWriter` | struct | guard_engine | API | C2 (`outcome`) | none | - | README: `outcome` (outcome files, never replaced); D1 |
| `store/outcome::OutcomeWriter::create` | fn | cli:guard_analyze | API | C2 (`outcome`) | none | - | README: `outcome` (outcome files, never replaced); D1 |
| `store/outcome::OutcomeWriter::append` | fn | cli:guard_analyze | API | C2 (`outcome`) | none | - | README: `outcome` (outcome files, never replaced); D1 |
| `store/outcome::OutcomeWriter::commit` | fn | cli:guard_analyze | API | C2 (`outcome`) | none | - | README: `outcome` (outcome files, never replaced); D1 |
| `store/run::RunWriter::manifest` | fn | cli:guard_analyze | API | C2 (`run`) | none | - | README: `run` (a run written step by step and sealed by `run.done`); D1 |
| `store/run::RunWriter::tree` | fn | guard_run_context, guard_store | API | C2 (`run`) | none | - | README: `run` (a run written step by step and sealed by `run.done`); D1 |
| `store/run::RunWriter::raw` | fn | guard_seams, guard_store | API | C2 (`run`) | none | - | README: `run` (a run written step by step and sealed by `run.done`); D1 |
| `store/run::RunWriter::trace` | fn | guard_seams, guard_store | API | C2 (`run`) | none | - | README: `run` (a run written step by step and sealed by `run.done`); D1 |
| `store/run::RunWriter::done` | fn | guard_run_context, guard_seams, guard_store | API | C2 (`run`) | none | - | README: `run` (a run written step by step and sealed by `run.done`); D1 |
| `store/run::Store::next_attempt` | fn | guard_store | internal | none | A | G-store `a_run_stopped_after_step_k...` (both), G-run-exec `b29_ends_table` (seal_interrupted) | steps of resume and recovery; production callers `jobs::orchestrate::schedule`, `runner::plan`, `jobs::lost`, all in-crate |
| `store/run::Store::seal_interrupted` | fn | guard_store | internal | none | A | G-store `a_run_stopped_after_step_k...` (both), G-run-exec `b29_ends_table` (seal_interrupted) | steps of resume and recovery; production callers `jobs::orchestrate::schedule`, `runner::plan`, `jobs::lost`, all in-crate |
| `store/run::Store::read_tree` | fn | guard_run_context, guard_store | API | C2 (`run`) | none | - | reading side of the stored run, beside `read_manifest`, `read_trace` (kept, CLI `inspect`); D1 |
| `store/run::Store::raw_path` | fn | guard_seams | API | C2 (`run`) | none | - | reading side of the stored run, beside `read_manifest`, `read_trace` (kept, CLI `inspect`); D1 |
| `import/assets::TreeDiff` | struct | guard_import_mini | API | C4 | none | - | field type of `ImportReport.tree_diffs` (C1 result of `ingest`) |
| `import/grading::map_grading` | fn | guard_import_mini | internal | none | B | G-import-mini mapping tests (3) | step of `import`; the records show in the store through `read_outcomes` |
| `import/manifest::MappedRun` | struct | guard_import_mini | internal | none | B | G-import-mini mapping tests (5) | step of `import`; the manifests show through `read_manifest` |
| `import/manifest::map_runs` | fn | guard_import_mini | internal | none | B | G-import-mini mapping tests (5) | step of `import`; the manifests show through `read_manifest` |
| `import/raw::Streams` | struct | cli:guard_ingest | internal | none | B | G-ingest `i1_a_directory_with_no_stream_is_refused` | step of raw `ingest`; the refusal shows through `ingest_raw_with` |
| `import/raw::find_streams` | fn | cli:guard_ingest | internal | none | B | G-ingest `i1_a_directory_with_no_stream_is_refused` | step of raw `ingest`; the refusal shows through `ingest_raw_with` |
| `import/raw::ingest_raw` | fn | cli:guard_ingest | doubt D2 | none | B (via `ingest_raw_with`) | G-ingest i1_* (7 tests call it) | `ingest_raw_with` is the operation (kept); `ingest_raw` has no production caller (`dead_code` once narrowed) |
| `import/read::SourceFile` | struct | guard_import_mini | internal | none | B | G-import-mini mapping tests; `every_file_is_accounted_for_exactly_once` (SourceFile) | the typed folder; `import` takes the folder as a `&Path` (checked in `assemble::import`'s signature) |
| `import/read::LegacyRun` | struct | guard_import_mini | internal | none | B | G-import-mini mapping tests; `every_file_is_accounted_for_exactly_once` (SourceFile) | the typed folder; `import` takes the folder as a `&Path` (checked in `assemble::import`'s signature) |
| `import/read::LegacyCell` | struct | guard_import_mini | internal | none | B | G-import-mini mapping tests; `every_file_is_accounted_for_exactly_once` (SourceFile) | the typed folder; `import` takes the folder as a `&Path` (checked in `assemble::import`'s signature) |
| `import/read::LegacyFolder` | struct | guard_import_mini | internal | none | B | G-import-mini mapping tests; `every_file_is_accounted_for_exactly_once` (SourceFile) | the typed folder; `import` takes the folder as a `&Path` (checked in `assemble::import`'s signature) |
| `import/read::LegacyFolder::read` | fn | guard_import_mini | internal | none | B | G-import-mini mapping tests; `every_file_is_accounted_for_exactly_once` (SourceFile) | the typed folder; `import` takes the folder as a `&Path` (checked in `assemble::import`'s signature) |
| `import/read::LegacyFolder::runs` | fn | guard_import_mini | internal | none | B | G-import-mini mapping tests; `every_file_is_accounted_for_exactly_once` (SourceFile) | the typed folder; `import` takes the folder as a `&Path` (checked in `assemble::import`'s signature) |
| `import/read::LegacyFolder::run` | fn | guard_import_mini | internal | none | B | G-import-mini mapping tests; `every_file_is_accounted_for_exactly_once` (SourceFile) | the typed folder; `import` takes the folder as a `&Path` (checked in `assemble::import`'s signature) |
| `import/read::digest_of` | fn | cli:guard_ingest | internal | none | none | as above | the definition behind the re-export |
| `import/report::InvalidRun` | struct | guard_import_mini | API | C4 | none | - | field types of `ImportReport` (C1 result) |
| `import/report::SkippedEntry` | struct | guard_import_mini | API | C4 | none | - | field types of `ImportReport` (C1 result) |
| `import/report::ImportReport::to_json` | fn | guard_golden, guard_import_mini | doubt D2 | none (C1 only if a consumer renders the record this way) | A/B if kept | G-golden (2 ignored), G-import-mini `two_imports_of_one_corpus_give_one_store` | no production caller (`dead_code` once narrowed) |
| `import/streams::TraceFailure` | struct | guard_golden | API | C4 | none | - | field types of `ImportReport` (C1 result) |
| `import/streams::UsageDiff` | struct | guard_import_mini | API | C4 | none | - | field types of `ImportReport` (C1 result) |
| `frames/mod::FramesError` | enum | (none: named by a kept item) | API | C4 (error of `FrameReader::open`, `Iterator::Item`) | none | - |  |
| `frames/mod::RawFileInfo` | struct | guard_seams | API | C4 (result of `FrameWriter::finish`) | none | - | also named by pub signatures of `runner::exec`, `supervise::stop` (other groups) |
| `frames/mod::RawFileInfo::new` | fn | guard_seams | API | C4 (how a consumer builds a `RawFileInfo`, as `EffortLevel::from_text`) | none | - | D3 (a constructor with test users only) |
| `frames/mod::FrameWriter` | struct | guard_frames | API | C2 (README `frames`) | none | - | doc-named; real-Docker users: none |
| `frames/mod::FrameWriter::create` | fn | guard_frames | API | C2 (README `frames`) | none | - | doc-named; real-Docker users: none |
| `frames/mod::FrameWriter::write` | fn | guard_frames | API | C2 (README `frames`) | none | - | doc-named; real-Docker users: none |
| `frames/mod::FrameWriter::flush_tail` | fn | guard_frames | API | C2 (README `frames`) | none | - | doc-named; real-Docker users: none |
| `frames/mod::FrameWriter::finish` | fn | guard_frames | API | C2 (README `frames`) | none | - | doc-named; real-Docker users: none |
| `frames/mod::frame_bytes` | fn | guard_frames | API | C2 (README `frames`) | none | - | doc-named; no production caller, which the criterion does not weigh |
| `frames/mod::FrameReader` | struct | guard_container_e2e/create_e2e | API | C2 (README `frames`) | none | - | doc-named; real-Docker `create_e2e`, `mcp_tools_e2e` use it and stay untouched |
| `frames/mod::FrameReader::open` | fn | guard_container_e2e/create_e2e | API | C2 (README `frames`) | none | - | doc-named; real-Docker `create_e2e`, `mcp_tools_e2e` use it and stay untouched |
| `trace/mod::NormaliseError` | enum | guard_seams | API | C2 (README `trace`); C4 for the error | none | - | doc-named (`normalise`) |
| `trace/mod::normalise` | fn | guard_seams | API | C2 (README `trace`); C4 for the error | none | - | doc-named (`normalise`) |
| `tree::WalkError` | enum | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::Walk` | struct | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::Walk::list` | fn | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::Listing` | struct | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::Listing::stage` | fn | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::BuildContext` | struct | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::BuildContext::walk` | fn | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::BuildContext::read` | fn | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::BuildContext::of` | fn | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it |
| `tree::BuildContext::digest` | fn | guard_build_context | internal | none | A (B for the digest via `isolation::image::base_tag` if the isolation leaf keeps it API) | G-build-context (4 tests), `guard_ref_context` (BuildContext only as a type) | a step of the isolation build (`BuildContext` feeds the base image tag); no README row, no operation names it || `import::digest_of` (the re-export `import/mod.rs:15`; doc-named) | use | cli:guard_ingest | internal | none | none (helper, not a guard) | G-ingest uses it only to compute a digest | `design` §Dead public API says it goes with `Digest::of_bytes`; the row is `read::digest_of` above |
| `tree::Kind` (doc-named) | enum | none (not even tests; unused list) | internal | none | none | - | field of the internal `Entry`; follows the internal verdict of `tree`; narrowing the module declaration covers it (D3) |

### Doubts for the maintainer

**D1. How far does a README module row reach under C2?** The core README says `store` is "`Store` with
`layout` (every path), `blob` (write-once content), `run` (a run written step by step and sealed by
`run.done`) and `outcome` (outcome files, never replaced)". I read each such sub-module as a documented
entry point, so the items that realise what the row says (the path builders, the blob writers, the run
writer's steps and `read_*`, `OutcomeWriter`) are API by C2, and `next_attempt` and `seal_interrupted`,
which the row does not describe, are internal. 38 of the 44 API rows rest on this reading.
- X (my reading): the README rows stand for their items; the leaf documents each item.
- Y: the README names only `Store`; every `layout`/`blob`/`run`/`outcome` item reached only by tests is
  internal, and about 38 rows (14 layout, 3 blob, 4 outcome, 7 run, plus guards in `guard_store`,
  `guard_run_context`, `guard_seams`, `guard_import_mini`, `guard_cli_*`, two real-Docker) would go
  route B through `Store::open`, `RunWriter` and `read_*`. Under Y the two real-Docker guards
  (`mcp_tools_e2e`, `preflight_e2e` call `layout.blob` and `blob_path`) would have no route that does
  not touch a Docker guard, so Y is a doubt for Eliott.

**D2. Two items have no production caller.** `ImportReport::to_json` and `import::raw::ingest_raw`. Narrowed,
`dead_code` fires under `-D warnings`. `ingest_raw` is `ingest_raw_with` without the reader factory, which
the CLI passes; `to_json` pretty-prints the record `serde` already serialises. Delete them with their
guards' calls (G-ingest calls `ingest_raw_with`, G-golden and G-import-mini serialise with `serde_json`),
or keep one as an API item by C1 if a consumer is meant to render the report this way? I did not keep
either `pub`. Recommendation: delete both.

**D3. Module declarations and unused items.** After narrowing, `tree` holds no API item, so its declaration
becomes `pub(crate) mod tree`, which also covers the unused `tree` items (out of scope as items, in
scope as a module). `import::read` and `import::manifest` hold no API item either and become
`pub(crate) mod`; `import::{assets, streams, report, grading}` keep or lose theirs as the table says
(`grading` holds none and also becomes `pub(crate)`). Confirm that the unused items go with a module
declaration.

**D4. `RawFileInfo::new`** is a plain constructor with test users only. I kept it by C4, as `EffortLevel::from_text`
is kept in the criterion's example; say so if a constructor of a result type is rather internal.

**D5. Route B for `BuildContext` depends on another leaf.** The digest test could go through
`isolation::image::base_tag`, which the isolation leaves classify. Route A (a `tree/tests.rs` beside
`tree.rs`) holds whatever they decide.

### Guard routes

| guard | route | where it lands | what it needs |
|---|---|---|---|
| G-store `a_run_stopped_after_step_k_leaves_complete_files_and_can_be_retried_or_sealed` (`next_attempt`, `seal_interrupted`) | A | `store/run/tests.rs` (a `#[cfg(test)] mod tests;` in `run.rs`) | a manifest and a tree: `test_support::{digest, run_spec}` |
| G-run-exec `b29_ends_table` (`seal_interrupted` only, a runner guard) | A or B | stays; its call becomes the production path `runner::plan` if `runner` keeps it API, else a doubt for the `runner` leaf | the coordinator settles with the `runner` leaf |
| G-import-mini mapping tests (7: `a_package_name_is_a_field_path_segment`, `a_reference_row_stores_the_tag_and_nothing_else`, `two_reference_rows_import_side_by_side`, `a_reference_value_without_a_tag_is_refused`, `contaminated_runs_have_no_records_and_incomplete_runs_have_all`, `every_file_is_accounted_for_exactly_once`, `two_imports_of_one_corpus_give_one_store` for `to_json`) | B | stay in `tests/it/guard_import_mini.rs`, read the stored manifests and outcomes after `assemble::import` | the file already has `stored_rows`, `import_with_reader`; the property of each is observable in the store (a fallback to A would need the mini-corpus and the oracle inside the lib build, which are not there) |
| G-ingest `i1_a_directory_with_no_stream_is_refused` (`find_streams`) and the 7 `i1_*` tests that call `ingest_raw` | B | stay in `candler/tests/it/guard_ingest.rs`, call `ingest_raw_with` | none |
| G-golden (2, ignored; `to_json`) | B | stays; serialises the report itself (D2) | none |
| G-build-context (4 tests: `BuildContext::{read, walk, of}`, `Listing::stage`) | A (B for the digest, D5) | `tree/tests.rs` | the context writer `write_context` of the file; `isolation::image::base_tag` is a public item of the isolation leaf and the `guard_build_context` test uses it too |
| every API row's guards | none | stay | the verdict keeps them `pub`; the doc comments and the README rows are the only edit |

Real-Docker guards: `frames` rows `create_e2e`, `mcp_tools_e2e` use `FrameReader` (API); `store` rows
`mcp_tools_e2e` (`layout.blob`) and `preflight_e2e` (`blob_path`) use API items. Under X none of them is
edited, so none needs a Docker run.

Candidate `test_support` helpers: none a second moved guard needs; G-store and G-build-context share no
helper (the file writer of G-build-context stays with it).

## Counts

| verdict | rows |
|---|---|
| API | 44 |
| internal | 27 |
| doubt D2 | 2 |
| total | 73 |

| route | rows |
|---|---|
| none (API) | 44 |
| A | 12 (`next_attempt`, `seal_interrupted`, the 10 `tree` rows) |
| B | 12 (`map_grading`, `MappedRun`, `map_runs`, the 7 `read` rows, `Streams`, `find_streams`) |
| none (internal, no guard of its own) | 3 (`digest_of` twice, `tree::Kind`) |
| D2 | 2 (`to_json`, `ingest_raw`: B if kept) |

## Filter and base counts

Filter (`__reports__` filter of the leaf), on `test/pub-class-data` at the base:

```
(package(candler-core) & kind(lib) & test(/^(store|import|frames|trace|tree)::/))
| (package(candler-core) & kind(test) & test(/^guard_(store|import_mini|frames|build_context|seams|run_context|ref_context|run_exec|golden)::/))
| (package(candler) & kind(test) & test(/^guard_(ingest|golden_design)::/))
```

Base: 82 tests: 1 lib (`import::manifest::tests::two_references_do_not_own_one_input_list`), 56 core `it` run
and 2 core `it` ignored (G-golden), 23 `candler` `it` (19 ingest, 4 golden_design). `guard_run_context` and
`guard_seams` name `Store`/`RunWriter`/`blob` items that stay `pub` and are in the filter as guards of
the group, not edited.

## Estimate of joint 2

Under X: narrowing in `import/{read,manifest,grading,raw,report}.rs`, `import/mod.rs`, `store/run.rs`,
`tree.rs` (about 40 items plus 2 module declarations); doc comments for the API rows (44 items, most
already documented); README rows `frames`, `trace`, `store` and `import` kept, `tree` has none;
G-import-mini 7 tests rewritten (B), G-store 1 test moved (A), G-build-context 4 tests moved (A),
G-ingest 8 call sites, 2 deletions (D2). Each of the 20 or so touched guards seen red once. About
$3-4 of the $6.

## Joint 2: what was done

Adjudication (coordinator): reading X of D1 with the rule "a README row makes an item API when it names
it or describes it as something a consumer uses; a row describing steps does not"; D2 delete; D3 yes
and unused items narrowed too; D4 conditional; D5 route A.

### Commits

- `0e29b2df` `refactor(test-suite): remove the unused import helpers` (D2): `ImportReport::to_json`
  and `import::raw::ingest_raw` deleted; `ingest_raw`'s doc moved onto `ingest_raw_with`; `guard_ingest`
  has a local `ingest_raw` helper over `ingest_raw_with`, its `find_streams` check now drives
  `ingest_raw` on a missing path; `guard_import_mini` and `guard_golden` (ignored, compiled only, not
  run) serialise with `serde_json`.
- the narrowing commit `refactor(test-suite): keep only the API of data public`.

### Guards and red runs

| Guard | Route | Red under |
|---|---|---|
| `guard_ingest::i1_a_directory_with_no_stream_is_refused` (missing path) | B | `find_streams` returns an empty `Streams` for an unreadable path |
| `store::run::tests::an_unsealed_run_is_sealed_interrupted_and_the_next_attempt_is_one_higher` (split from `guard_store`'s step-k guard) | A | `next_attempt` returns the highest attempt; `seal_interrupted` writes `Killed`; `seal_interrupted` ignores `run.done` |
| `store::run::tests::a_finished_run_is_refused_a_seal` | A | `seal_interrupted` ignores `run.done`; `next_attempt` returns the highest |
| `tree::tests::guard_build_context` (`git mv` from `tests/it/guard_build_context.rs`) | A | `BuildContext::walk` skips links |
| `tree::tests::a_staged_copy_has_the_digest_of_its_listing` | A | `link` does nothing |

The two moved tree tests had no `Bite:` line; I added one each. A first Bite for the digest (sorting by
path components) did not turn it red: the digest sorts its own input. The recorded one is the link
mutation. `guard_store`'s step-k guard keeps its files check and its retry; its sealing lines moved to
the two unit tests, which seal a run that holds a manifest only (the step-k variants k=1..3 are not
repeated: the seal reads the manifest alone). `guard_run_exec::b29_ends_table` names `seal_interrupted`
only in a comment, so it needed no edit: nothing to tell the runner leaf. `guard_ref_context`'s fake
image builder called `BuildContext::read` for a digest; it now takes `Digest::of_bytes` of the module
text it already reads (the property, equal trees give one digest, is the same).

### D4

`RawFileInfo` is an input of an API item (`trace::normalise` takes `&RawFileInfo`), so
`RawFileInfo::new` is API by C4; documented.

### Rows left (not done)

The 13 `import` mapping rows stay `pub`, with `pub mod read`, `manifest`, `grading`, and
`read::JsonFile`: `map_grading`, `MappedRun`, `map_runs`, `LegacyFolder`, `LegacyRun`, `LegacyCell`,
`SourceFile`, `LegacyFolder::{read, runs, run}`. The 12 tests of `mod mapping` in `guard_import_mini.rs`
(about 1000 lines) read the folder and its mapped runs directly (`Imported`), with the oracle and
`support::legacy_import`. Route B means rebuilding `Imported` over `import` and the store readers, and
the cell name and run number of a mapped run are known only from the folder; the faults and the
"every file accounted for" tests observe the typed folder itself. Route A needs the oracle and the
mini-corpus support inside the lib build. Either is a rewrite of that module, not the narrowing; it
needs a decision (route, and the budget) and is left as a follow-up. The README `import` row already
says these are internal steps.

### The unused items narrowed (41, none called outside the crate, not even by a test)

| module | items | verdict, clause |
|---|---|---|
| `frames` | `FrameWriter::{frames (deleted, dead), discard}`, `FrameWriter::header` | internal, none |
| `import::assets` | `ImportedAssets`, `new`, `put_sources`, `import_assets`, `plan_assets` | internal, none |
| `import::raw` | `Found` (`Recogniser`, `OfflineReaders` stay: C4 of `ingest_raw_with`) | internal, none |
| `import::read` | `as_str`, `relative` (`SkipReason` stays, re-exported by `report`: C4 of `SkippedEntry`; `JsonFile` stays with the rows left) | internal, none |
| `import::report` | the three `new` | internal, none |
| `import::streams` | two `new`, `frame_streams`, `usage_diffs` | internal, none |
| `store::layout` | `marker`, `replaced_dir`, `evaluator_dir` | internal, none (not documented as a consumer's; the README `layout` row says "every path", a reading the coordinator may prefer) |
| `store::outcome` | `new` | internal, none |
| `store::run` | `RunWriter::{key (deleted, dead), output, raw_streams}` | internal, none |
| `tree` | `Links`, `Names`, `Screen`, `Kind`, `Entry`, `Refusal`, `Walk::{new, screen}`, `Listing::{root (deleted, dead), entries}`, `BuildContext::to_json`, `tree_digest` | internal, none |

### Counts, tip against base

Base 82 (80 run, 2 ignored `guard_golden`). Tip 82 run, 2 ignored. Differences: `store::run::tests` +2
(the split of the step-k guard), `tree::tests` +4 and `it` -4 (`guard_build_context` moved), the lib
count 1 to 7; the `it` count 56 to 52; `candler` 23 unchanged. Verified on the tip: filter 82/82 pass,
`cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc -p
candler-core --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets`.
No real-Docker guard was edited, so no Docker run.

Other edits: the doc link to `BuildContext` in `isolation::image::context_digest` became plain
backticks (a private-item link).

## Joint 3: the 13 import mapping rows (route A)

Commits: `e8f85f2b` (the chain) and `391050c1` (the move and the narrowing).

- **Chain.** `tests/it/oracle.rs`, `support/legacy_rules.rs` and `support/legacy_import.rs` moved by
  `git mv` to `src/test_support/legacy/{oracle,rules,import}.rs` under one `mod.rs`
  (`pub mod import; pub mod oracle; pub mod rules;`). The files reach one another as `super::`
  siblings, name the core only as `candler_core::` and use only its public items (T4/T5 of
  `test_support/mod.rs`). `mini_copy` and `mini_copy_into` need `CARGO_TARGET_TMPDIR` (set only for
  an integration binary) and `candler_test_core`, so they stayed in `tests/it/support/legacy_import.rs`
  beside `pub use crate::legacy::import::*`. No type identity problem appeared: the chain never takes a
  `candler_core` type from `candler_test_core`.
- **How a lib test includes it.** In the core, `test_support/mod.rs` declares
  `pub(crate) mod legacy;` (with `#[expect(dead_code)]`, since a unit test uses part of what the
  integration binary shares). A lib test writes
  `use crate::test_support::legacy::{import, oracle, rules};` (for example
  `use crate::test_support::legacy::import::{SYNTHETIC, V3, V6, field, mini, project, text_of};`).
  The integration binary declares `#[path = "../../src/test_support/legacy/mod.rs"] mod legacy;` in
  `tests/it/main.rs`, plus `use legacy::oracle;` and `pub use crate::legacy::rules as legacy_rules;`
  in `support/mod.rs`, so no guard changed its paths. The inputs leaf reuses the same module for
  `manifest::compare`; the oracle exposes `ExpectedRow`, `expected_rows`, `expected_runs`.
- **Move.** `mod mapping` (11 tests, not 12) moved by line range to `src/import/tests/mapping.rs`
  (declared by `src/import/tests.rs`); only imports and the one `candler_core::import::rules` path
  changed. Names, Guards, Oracle and Bite lines are unchanged.
- **Narrowed.** `import::{read, manifest, grading}` are `pub(crate) mod`; `LegacyFolder`,
  `LegacyCell`, `LegacyRun`, `SourceFile`, `JsonFile`, `Skipped`, `LegacyFolder::{read, runs, run}`,
  `MappedRun`, `map_runs`, `map_grading` are `pub(crate)`. `SkipReason` stays `pub` via
  `import::report`. No constructor needed `#[cfg(test)]`.

### Red runs (lib filter `import::tests::mapping`, mutation reverted after each)

| Mutation | Red |
|---|---|
| `RunKey::new(.., run.number + 1, 1)` | `the_mapped_identity_is_the_oracle_vectors` |
| a reference row stores an extra `commit` key | `a_reference_row_stores_the_tag_and_nothing_else`, `the_mapped_identity_is_the_oracle_vectors` |
| `tag.is_empty()` never true | `a_reference_value_without_a_tag_is_refused` |
| only the first `[[reference]]` row is mapped | `two_reference_rows_import_side_by_side`, `a_reference_value_without_a_tag_is_refused` |
| `takes_reference` check removed in `rules.rs` | `a_reference_row_at_a_path_that_takes_none_is_refused` |
| `contaminated` mapped to `Integrity::Valid` | `contaminated_runs_have_no_records_and_incomplete_runs_have_all`, `the_mapped_records_are_the_oracle_rows`, `the_mapped_runs_are_the_oracle_runs`, `every_fault_is_refused_naming_its_file_and_run` |
| `zero_weight` cause replaced | `the_mapped_records_are_the_oracle_rows`, `unusual_grades_get_the_causes_the_leaf_names` |
| harness versions of a cell not compared | `every_fault_is_refused_naming_its_file_and_run` |
| skipped entries not recorded | `every_file_is_accounted_for_exactly_once` |

All eleven were red at least once. A first mutation (`split_once('#')` in `name_and_tag`) stayed green
and was replaced by the extra-key one.

### Counts, original filter on the tip

Base 82. Tip 82 (lib 7 to 18, core `it` 52 to 41, `candler` `it` 23): the 11 mapping tests moved.
With `guard_comparability` and `guard_engine` added (users of the chain) the run is 101 of 101 passed.
`guard_oracle_mini` no longer exists; the core README row naming it is stale (not touched).
