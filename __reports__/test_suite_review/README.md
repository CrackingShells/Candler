# Test-suite review

A review of every test target in the workspace and the CI that runs them, done under the
`designing-tests` rules after PR #90's container-e2e failure. It also holds the plan to consolidate
the suite.

## Documents

| # | Document | Latest | What it is |
|---|---|---|---|
| 00 | [00-findings_suite_review_v0.md](00-findings_suite_review_v0.md) | v0 | the findings: measured cost, the controls defect, the kinds of fault |
| 01 | [01-findings_per_test_verdicts_v0.md](01-findings_per_test_verdicts_v0.md) | v0 | verdicts per test or group, and the campaign that acts on each |
| 02 | [02-architecture_consolidation_plan_v0.md](02-architecture_consolidation_plan_v0.md) | v0 | the consolidation design: two campaigns, the test-support foundation, the roadmap |
| 03 | [03-knowledge_transfer_campaign1_v0.md](03-knowledge_transfer_campaign1_v0.md) | v0 | campaign 1 measured against R01, the remaining timing hits, spend per agent, the proposed interlude and campaign 2 |
| 04 | [04-architecture_interlude_v0.md](04-architecture_interlude_v0.md) | v0 | the interlude design: three test crates named for their layer, the signal guard as a pure decision, per-seam verdicts, the S2/S3 seam, the baseline boundary map |
| 05 | [05-architecture_pub_classification_v0.md](05-architecture_pub_classification_v0.md) | v0 | the second interlude: the API-or-internal criterion, the crate-internal test-support module, the `analysis` pilot, two decisions surfaced for their owner |

Leaf reports are in [leaves/](leaves/), seam and leaf reviews in [reviews/](reviews/).

## Status

- Review done, read-only, at origin/main `c69fff62`.
- Campaign 1 (`__roadmap__/test-suite/`) landed by #92 and #93. Gates' default run went from 535 s to 164 s, container-e2e from 465 s to 379 s.
- Open from campaign 1: the synchronisation hits S2–S6 and S9 (see 03).
- The interlude designed in 04 (roadmap `__roadmap__/test-suite-interlude/`) landed on branch `claude/test-suite-interlude-clean`, not yet pushed: test support lives in `candler-test-std`, `candler-test-driver` and `candler-test-core`; candler-core's `test-support` feature, its dev-dependency on itself and the items gated on them are gone; the schema drift tooling is compiled only for tests; the signal guard decides over read facts; the test-only supervisor seams are deleted. The close report is `leaves/interlude_close_v0.md`.
- The interlude landed on main by #95 (`6e3e8cc4`).
- Open from the interlude: the `pub` items whose only users outside their crate are tests (`leaves/pub_inventory_v0.md`) are design input, not defects. The second interlude designed in 05 (roadmap `__roadmap__/test-suite-interlude-2/`) landed on branch `test/pub-classification`, not yet pushed. The criterion is in architecture.md "What a crate exposes". candler-core has a `cfg(test)` `test_support` module whose files are one source for the crate, its integration tests and candler-test-core. `analysis` is classified: 27 items private, 2 dead items deleted, 15 `Report` field types ruled internal and deferred (D1). Execution cost ≈ $8.9 against $29 estimated. The close report `leaves/pub_class_close_v0.md` measures the cost per row and shapes the later campaign (462 core rows, 16 harness rows, an `isolation` pilot, the `Report` opacity leaf with M7b).
- Next: the later classification campaign shaped in `leaves/pub_class_close_v0.md`, and campaign 2 as proposed in 03.
