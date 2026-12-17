# Leaf report: classify the test-only `pub` items of `analysis` (v0, joints 1 and 2)

Branch `test/pub-class-analysis`, base `test/pub-classification` at `3a680342`. Basis for every
verdict: `__design__/architecture.md`, "What a crate exposes". A caller count or a test never
decides a row.

## Method

Every `pub fn`, `struct`, `enum`, `const` and method under `crates/candler-core/src/analysis/` was
narrowed to `pub(crate)` locally (reverted before this commit). `cargo check --workspace
--all-targets` then listed the outside users. Pass 1 gave the non-test users, the whole of them:
`candler analyze` and `candler inspect` use 13 items, and `candler-test-core::fixtures::analysis`
uses `RunView`, `RunFacts` and `RunFacts::new`. Those were restored and pass 2 listed what only
tests reach. `cargo check` also named the types the kept-`pub` fields and functions mention
(`private_interfaces` warnings), and the `dead_code` warnings of the lib build named the items no
production code calls.

Items a consumer needs today, by a non-test user outside `analysis` (not rows, all stay `pub`):
`record::analysis_report`, `refusal::ReportError`, `report::{Report, Report::build, ReportInput,
RunView, Unsealed, check_factors, choose_evaluator}`, `tally::{RunFacts, RunFacts::new}`,
`spend::{Spend, spend_of}`. Their clauses: C1 for the inputs, the result, the record and the
error of `analyze` (and `Spend` and `spend_of` for `inspect`, which §Operation API lists beside
`show`).

## Table

Guard ids: G1 `guard_stats` t1 tests (wilson, edges, fisher x2, newcombe, holm: 6 tests), G2
`guard_stats` t3 tests (5), G3 `guard_stats_blocking` (4), G4 `guard_stats_cmh` (5), G5
`guard_stats_exact` (2), G6 `guard_stats_resampling` (5), G7 `guard_known_truth` (5), G8
`guard_analysis_report` (23), G9 `guard_analysis_summary` (2). All under
`crates/candler-core/tests/it/`. `guard_analyze.rs` of `candler` reaches no narrowed item.

D1 and D2 are doubts, set out below the table. "D1" rows are API (C4) if `Report` keeps its public
fields and internal if it does not.

| item (path) | kind | outside users today (files) | verdict | clause | route | guards affected | note / doubt |
|---|---|---|---|---|---|---|---|
| `error::StatsError` | enum | guard_stats, guard_stats_cmh; `candler` analyze.rs (error of `Report::build`) | API | C1, C4 | none | G1, G4 | the error of `analyze` (`Report::build`) and in `z_two_sided` |
| `bca::jackknife_acceleration` | fn | guard_stats_resampling | internal | none | A | G6 | step of the BCa interval |
| `bca::stratified_bca` | fn | guard_stats_resampling | internal | none | A | G6 | step |
| `blocking::Design` (doc-named) | enum | guard_known_truth, guard_stats_blocking | internal | none | A (G7), B (G3) | G3, G7 | input of the private choice of test |
| `blocking::Stratum` (doc-named) | struct | guard_known_truth, guard_stats_blocking, guard_stats_cmh, guard_stats_exact | internal | none | A (G4, G5, G7), B (G3) | G3, G4, G5, G7 | one block's 2x2 counts, input of cmh, mid-p, exact |
| `blocking::OutcomeKind` | enum | guard_stats_blocking | internal | none | B | G3 | input of `choose` |
| `blocking::choose` | fn | guard_stats_blocking | internal | none | B | G3 | `Tested.battery` shows the choice |
| `blocking::test_blocked` | fn | guard_known_truth, guard_stats_blocking | internal | none | A (G7), B (G3) | G3, G7 | G7 runs it 1000s of times at "the statistic" |
| `blocking::holm_groups` | fn | guard_stats_blocking | internal | none | B | G3 | `Tested.p_holm` shows it |
| `blocking::holm_rejects` | fn | guard_stats_blocking | internal | none | B | G3 | `Tested.reject` shows it; "descriptive never rejected" |
| `blocking::Battery` | enum | guard_analysis_report, guard_stats_blocking | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 if `Tested.battery` stays pub | none (X) / B (Y) | G3, G8 | named by `Tested.battery` |
| `cmh::CmhResult` | struct | guard_stats_cmh | internal | none | A | G4 | result of a step; the report keeps only the numbers |
| `cmh::cmh` | fn | guard_stats_blocking, guard_stats_cmh | internal | none | A (G4) | G4 | vector rows are tables, no store per row |
| `exact_strata::exact_conditional` | fn | guard_stats_blocking, guard_stats_exact | internal | none | A (G5) | G5 | step |
| `midp::midp_two_sided` | fn | guard_stats_blocking, guard_stats_exact | internal | none | A (G5) | G5 | step |
| `fisher::fisher_two_sided` | fn | guard_stats | internal (D2: deleted) | none | A if kept | G1 | no production caller (`dead_code` once narrowed) |
| `holm::holm` | fn | guard_stats | internal | none | A | G1 | step |
| `holm::rejected` (doc-named) | fn | guard_stats | internal | none | A | G1 | step |
| `newcombe::newcombe_difference` | fn | guard_stats | internal | none | A | G1 | step |
| `newcombe::Difference` (doc-named; `diff`, `lo`, `hi`) | struct | guard_stats (methods) | internal | none | A | G1 | `Tested` keeps `diff`, `diff_lo`, `diff_hi` as plain `f64` |
| `permutation::UnitBlock` | struct | guard_known_truth, guard_stats_resampling | internal | none | A | G6, G7 | input of the permutation and BCa steps |
| `permutation::PermResult` | struct | guard_stats_resampling | internal | none | A | G6 | step result |
| `permutation::stratified_permutation` | fn | guard_stats_resampling | internal | none | A | G6 | step |
| `report::PERMUTATION_SEED` | const | guard_known_truth | internal | none | A | G7 | the report's fixed seed; the record does not carry it |
| `splitmix::SplitMix64` (doc-named; `new`, `next_u64`) | struct | guard_known_truth (non-test: `runner::order`, in-crate) | internal | none | A | G7 | G7 uses it as its simulation RNG; rustdoc links to it from `bca`, `permutation`, `runner::order` |
| `tally::tally` | fn | guard_stats | internal | none | B | G2 | the counts show in `ArmReport` through `Report::build` |
| `tally::ExpectationTally::wilson` | method | guard_stats | internal | none | A | G1 | `ExpectationReport.wilson` already holds the same value |
| `wilson::wilson` | fn | guard_stats | internal | none | A | G1 | step |
| `wilson::Counts::new` | method | guard_stats | internal | none | A | G1, G2 | a consumer reads a `Counts`, never builds one |
| `ALPHA` (`analysis/mod.rs`) | const | guard_stats | internal | none | A | G1 | the record carries its value and source (`alpha`) |
| `report::ArmReport` | struct | guard_analysis_report | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none (X) / B (Y) | G8 | element of `Report.arms` |
| `report::ExpectationReport` | struct | guard_analysis_report | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G8 | element of `ArmReport.expectations` |
| `report::StatusTotals` | struct | guard_analysis_report | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G8 | field of `ArmReport` |
| `report::Comparison` | struct | guard_analysis_report, guard_analysis_summary, guard_known_truth | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G7, G8, G9 | element of `Report.comparisons` |
| `report::Entry` (`id`) | enum | guard_analysis_report, guard_analysis_summary, guard_known_truth | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G7, G8, G9 | element of `Comparison.entries` |
| `report::Tested` | struct | guard_analysis_report, guard_known_truth | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G7, G8 | variant payload of `Entry` |
| `report::PairVerdict` | enum | guard_analysis_report | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G8 | field of `Comparison` |
| `report::OmitReason` (`as_str`) | enum | guard_analysis_report, guard_analysis_summary | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G8, G9 | field of `Entry::Omitted` |
| `report::Reading::as_str` | method | guard_analysis_report | internal (D2: deleted) | none | A if kept | G8 | no production caller; `Reading` itself is not a row (used by `Tested`, no test names it) |
| `tally::ArmTally` (`rate`) | struct | guard_stats | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G2 | field of `ArmReport` |
| `tally::ExpectationTally` (`units`, `counts`) | struct | guard_analysis_report, guard_stats | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G2, G8 | field of `ExpectationReport` |
| `tally::Omitted` (`as_str`) | enum | guard_analysis_report, guard_stats | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G2, G8 | error of `ExpectationTally::counts`, field of `ExpectationReport.wilson` |
| `tally::Rate` (doc-named; `num`, `den`) | struct | guard_analysis_report | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G8 | `ArmReport.gate`, `quality` |
| `wilson::Counts` (`k`, `n`) | struct | guard_analysis_report, guard_stats | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G2, G8 | `Tested.a`, `Tested.b` |
| `wilson::Interval` (`lo`, `hi`) | struct | guard_analysis_report, guard_stats | internal (D1: `Report` opaque), deferred to the later campaign or M7b | C4 | none / B | G2, G8 | `ExpectationReport.wilson` |

### Doubts for the maintainer

**D1. Is `Report` an opaque handoff, or a result a consumer reads field by field?** The criterion
says C1 covers "its result or record". §Operation API gives `analyze` the output "tables (JSON or
CSV), intervals, tests", which is the `AnalysisReport` record of `candler-schemas`, and
`analysis_report(&Report)` produces it. The CLI never reads a `Report` field: it passes the
`Report` to `analysis_report` and renders the record. `Report` has 8 `pub` fields, and their types
(the 15 D1 rows, plus `Family`, `RunRow`, `Summary`, `Decision`, `Omitted`, `InstrumentError`,
`Spend`) are what C4 would keep nameable.
- X: `Report` keeps its public fields. The D1 rows stay `pub` by C4 with the accessors that read
  them (`num`, `k`, `lo`, `as_str`, `id`, ...), each documented. G8 and G9 stay as they are.
- Y: `Report` is opaque (fields `pub(crate)`, `analysis_report` is how a consumer reads it). The
  D1 rows become internal; G8 and G9 (25 tests, about 1900 lines) go route B through the record, a
  large rewrite; `u1_units_in_deterministic_order` (reads `units()`, not in the record) goes A.
My reading of the criterion favours Y (the record is the documented result, the CLI proves a
consumer needs nothing else), but the criterion does not decide it. I applied neither.

**D2. Two items have no production caller at all.** `fisher::fisher_two_sided` (production uses
the mid-p; the design says the exact test uses its mid-p instead of Fisher's) and
`report::Reading::as_str`. Narrowed, `dead_code` fires under `-D warnings`. They fit no clause and
are no step of any operation. Delete them with their guards (G1 fisher x2; the `as_str` lines of
G8), or keep each under `#[cfg(test)]` as a test oracle? I did not keep either `pub`.

### Notes that are not doubts

- **No outside user at all** (out of scope, not rows): `ALPHA` aside, `alpha_source`, `z_two_sided`,
  `blocking::{REPLICATES, LEVEL, blocks_of, unit_blocks_of, unit_block_keys, holm_families,
  Design::kind, Design::blocks, Blocked, BlockEffect (field type of Tested, D1 closure)}`,
  `fisher::TIE_TOLERANCE`, `record::spent`, `report::{role_name, UNKNOWN_CLASS, compare_pairs,
  Pairs, Entry::role, PairVerdict::causes}`, `splitmix::{below, index_below, shuffle_within}` (used
  by `runner::order`), `summary::*`.
- **Module declarations.** After narrowing, `bca`, `cmh`, `exact_strata`, `fisher`, `holm`, `midp`,
  `newcombe`, `permutation`, `splitmix` hold no `pub` item and are `pub mod`; joint 2 makes them
  `pub(crate) mod` (or `mod`), which the rows above do not cover.
- **Fixtures reach core by its public path.** `fixtures::analysis` names `RunView`, `RunFacts`
  and `RunFacts::new`, all API; no narrowing breaks it.
- **Moved guards need the fixtures inside the lib test build.** G7 (and any other moved guard
  that builds a `Report`) uses `candler_test_core::fixtures::analysis`; a lib test build links a
  different `candler_core` than that crate does, so the types differ. The foundation's T4 route
  (one file included by `#[path]` in both builds, naming core only as `candler_core::`) is the way;
  joint 2 does it once.

### Guard routes

| guard | route | where it lands | what it needs |
|---|---|---|---|
| G1 `guard_stats` t1: wilson, edges | A | `analysis/wilson/tests.rs` | vector loader, `close` |
| G1 t1: fisher x2 | A or deleted (D2) | `analysis/fisher/tests.rs` | vector loader |
| G1 t1: newcombe | A | `analysis/newcombe/tests.rs` | vector loader, `close` |
| G1 t1: holm | A | `analysis/holm/tests.rs` | vector loader, `close` |
| G2 `guard_stats` t3 x5 | B | stays `tests/it/guard_stats.rs`, through `Report::build` and the fixtures | its private `record`, `gate`, `valid` duplicate `fixtures::analysis`; use those |
| G3 `guard_stats_blocking` x4 | B (A fallback) | stays under `tests/it/`, stores built with the fixtures; `Tested.battery`, `fallback`, `reject`, `p_holm` observe the same property | the hand `stratum(...)` rows must become runs; this is the costly one |
| G4 `guard_stats_cmh` x5 | A | `analysis/cmh/tests.rs` | vector loader, `close`, `stratum` |
| G5 `guard_stats_exact` x2 | A | `analysis/exact_strata/tests.rs` (mid-p also via `analysis/midp/tests.rs`) | vector loader, `agrees`, `stratum` |
| G6 `guard_stats_resampling` x5 | A | `analysis/permutation/tests.rs` (BCa tests beside `bca`) | vector loader, `close` |
| G7 `guard_known_truth` x5 | A | `analysis/tests.rs` (spans blocking, permutation and the report) | SplitMix64 RNG, `fixtures::analysis` by T4 |
| G8, G9 | none (X) or B (Y) | `tests/it/` | D1 |

Candidate helpers for `src/test_support/`, each needed by at least two moved guards: the vector
loader (`Vectors<R>`, `vector`; written in G1, G5, G6, and a variant in G4), the tolerance check
(`close` in G1, G4, G6; `agrees` in G5), the `stratum(a, b)` builder (G4, G5 and G3's).
G7's simulation helpers are used by G7 only and stay with it.

## Counts

| verdict | rows |
|---|---|
| API | 1 (`StatsError`) |
| internal | 27 |
| doubt D1 | 15 |
| doubt D2 | 2 |
| total | 45 (plus 6 doc-named items inside those: Design, Stratum, rejected, Difference, SplitMix64, Rate) |

| route | rows |
|---|---|
| A | 19 |
| A for some guards, B for others (`Design`, `Stratum`, `test_blocked`) | 3 |
| A if kept (D2) | 2 |
| B | 5 (`OutcomeKind`, `choose`, `holm_groups`, `holm_rejects`, `tally`) |
| none (API 1, D1 under X 15) | 16 |

Guards: 57 `it` tests. Under X: 23 move (A: G1 t1 6, G4 5, G5 2, G6 5, G7 5), 9 are rewritten (B: G2 5,
G3 4), 25 stay (G8, G9). Under Y the last 25 are rewritten too.

## Base filter counts

On this base, `cargo nextest list -p candler-core -E 'test(/analysis::/) | (binary(it) &
test(/guard_stats|guard_analysis|guard_known_truth/))'` selects 58 tests: 1 lib
(`analysis::report::tests::a_level_the_file_does_not_write_differs`) and 57 `it`, as the spec
states.

## Estimate of joint 2

- `analysis/*.rs`: narrowing in 13 files, plus `mod.rs` (9 `pub mod` to `pub(crate) mod`, `ALPHA`).
  Doc comments for the API rows and the `analysis` row of `crates/candler-core/README.md`.
- 7 new `tests.rs` files (wilson, fisher or none, newcombe, holm, cmh, exact_strata with midp,
  permutation with bca) plus `analysis/tests.rs` for G7; 2 helper files in `src/test_support/`
  (vectors and tolerance, stratum) and the T4 fixture include.
- Guards: delete `guard_stats_cmh.rs`, `guard_stats_exact.rs`, `guard_stats_resampling.rs`,
  `guard_known_truth.rs`; shrink `guard_stats.rs` to the 5 t3 tests; rewrite `guard_stats_blocking.rs`
  through `Report::build`. 23 moved, 9 rewritten, each seen red once under its Bite (32 mutations).
- Cost: X is the planned leaf, inside $12. Y adds about 1900 lines of rewrite for G8 and G9 and
  would need its own budget decision.
- Risks: `private_intra_doc_links` for `SplitMix64` (linked from `runner::order`, a pub module) under
  `RUSTDOCFLAGS="-D warnings"`; the lib-build `dead_code` of D2 items; G3's rewrite may fall back to A.

## Joint 2: what was done

### Rulings

- D1 (maintainer, 2026-12-17): `Report` is opaque by design, the change deferred. The 15 D1 rows stay
  `pub`, get no docs, and keep their modules `pub`; G8 and G9 are not rewritten.
- D2 (coordinator): `fisher::fisher_two_sided` and `report::Reading::as_str` deleted with their
  guards. The fisher tie guard's Bite (`TIE_TOLERANCE = 0`) turns the existing mid-p guard
  `midp_matches_scipy_hypergeom` red, so no new midp guard was needed. `TIE_TOLERANCE` moved into
  `midp.rs` as a private const and `fisher.rs` is gone.
- Route B reads the record (coordinator): G2 and G3 go through `Report::build` into
  `record::analysis_report`. The record carried every count the Bites need.

### Guards

| Guard | Route | Red under |
|---|---|---|
| wilson t1 | A | `z = 1.96`; Wald centre |
| newcombe t1 | A | Wald difference interval |
| holm t1 | A | no step-down maximum |
| edges t1 | A | `rejected` with `<=`; unclamped lower limit |
| cmh x5 | A | `n^3` variance; inverted OR; `max` for Mantel-Fleiss; `K` degrees of freedom; no empty-blocks return |
| midp | A | `TIE_TOLERANCE = 0`; the half dropped |
| exact_strata | A | last block left out |
| permutation x3 | A | `p = extreme / B`; blocks pooled |
| bca x2 | A | acceleration 0; degenerate check removed |
| known_truth x5 | A | cmh `p` constant 0.01 or 1.0; weighted `p` 0.01; blocks pooled in `Report::build` (the mid-p-only mutant leaves `kt_power_at_0_2` green, which uses the CMH path) |
| t3 x5 (G2) | B | `current()` for `outcomes()`; `not_applicable` as fail; invalid skip removed; zero-weight return removed; blocked left out; unlisted-run refusal removed in `Report::build` and in `tally` (both refuse) |
| one_block, many_blocks, fallback (G3) | B | `choose` gives Cmh for one block; mid-p on the first block of many; Mantel-Fleiss condition removed |
| descriptive_is_never_rejected (G3) | A | `holm_rejects` ignores the role |

`descriptive_is_never_rejected` is route A: `analyze` leaves a descriptive expectation out before Holm,
so the record holds no test of it and the role branch is unreachable through the record. The
weighted `choose` case is covered by G8's weighted tests.

### Moved into `test_support`

`digest`, `run_spec`, `analysis_fixtures` (from `candler-test-core`, included back there by `#[path]`),
`vectors` (`vector`, `close`, `close_relative`, `agrees`, used by at least 2 guards) and `design`
(`Design`, generic over the block type because `test_support` cannot build `Counts` or `UnitBlock`).

### Counts, tip against base

Base 58 (1 lib + 57 it). Tip 56: the two fisher tests are deleted. The other 56 are the same tests,
moved from `it` to `analysis::*::tests` (lib) or rewritten in place; `descriptive_is_never_rejected`
moved from `it` to `analysis::blocking::tests`.

### Deviations

- Forced narrowings beyond the table: `blocks_of`, `unit_blocks_of`, `summarise`, `validate`
  (their signatures name narrowed types).
- `ALPHA` made private; `SplitMix64` is `pub(crate)` because `runner::order` uses it.
- G8 got a `reading_text` helper (the `as_str` deletion forced it; not a rewrite).
- `candler-test-core`'s `ids.rs` and `manifest.rs` split their shared pieces into `test_support`.
- Doc links to now-private items became plain backticks in `blocking.rs`, `report.rs`, `mod.rs`,
  `runner/order.rs`.

## Verification (one Sonnet `spec-verifier` pass)

No defect. (a) No narrowed item is C1–C4: the CLI's analyze and inspect verbs import only the items that stay `pub`, and `cargo check` gives no `private_interfaces` warning. (b) 16 mutants on route A and route B guards each turned their guard red, and each restore turned it green; route B guards read `AnalysisReport` fields only. (c) Four nits, three fixed by the coordinator before the merge:

- `midp_matches_scipy_hypergeom`'s `Bite:` now also names `TIE_TOLERANCE = 0`, the Bite of the deleted plain-Fisher tie guard.
- The "four parallel block lists → `Vec<Stratum>`" mapper, written twice (`cmh/tests.rs`, `exact_strata/tests.rs`), is one `analysis::tests::strata`. It cannot live in `test_support`, since `Stratum` is `pub(super)`.
- `guard_stats.rs` uses `guard_analysis_report::evaluator` instead of its own copy.
- Kept: `cmh/tests.rs`'s own `close` (relative plus absolute floor, over `Option<f64>`) differs in contract from `test_support::vectors::{close, close_relative, agrees}`, and has one user.

Out of scope and noted for the later campaign: `blocking::{unit_block_keys, holm_families, REPLICATES, LEVEL}` and `analysis::z_two_sided` are `pub` with no user outside the crate at all (the unused list), and `z_two_sided`'s doc now names the private `ALPHA`.
