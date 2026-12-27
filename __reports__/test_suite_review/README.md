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
| 06 | [06-findings_test_count_by_version_v0.md](06-findings_test_count_by_version_v0.md) | v0 | the number of tests at each release, what made it grow, and where a second cull would start |

Leaf reports are in [leaves/](leaves/), seam and leaf reviews in [reviews/](reviews/).

### The pub classification campaign (`__roadmap__/pub-classification/`)

| Leaf report | What it classifies |
|---|---|
| [pub_class_inputs_v0.md](leaves/pub_class_inputs_v0.md) | `resolve`, `experiment`, `manifest` |
| [pub_class_data_v0.md](leaves/pub_class_data_v0.md) | `store`, `import`, `frames`, `tree`, `trace` |
| [pub_class_isolation_container_v0.md](leaves/pub_class_isolation_container_v0.md) | `isolation::container`, the pilot that sized the isolation leaves |
| [pub_class_evaluation_harness_v0.md](leaves/pub_class_evaluation_harness_v0.md) | `evaluation`, candler-harness and the two drivers |
| [pub_class_supervise_v0.md](leaves/pub_class_supervise_v0.md) | `supervise` |
| [pub_class_jobs_v0.md](leaves/pub_class_jobs_v0.md) | `jobs` |
| [pub_class_runner_v0.md](leaves/pub_class_runner_v0.md) | `runner` |
| [pub_class_isolation_gateway_v0.md](leaves/pub_class_isolation_gateway_v0.md) | `isolation::{gateway, docker, control}` |
| [pub_class_isolation_model_image_v0.md](leaves/pub_class_isolation_model_image_v0.md) | `isolation::{model, image}` and the top-level items |
| [pub_class_amendment_a1_v0.md](leaves/pub_class_amendment_a1_v0.md) | A1: the rigs leaf, the D2 ruling that let e2e guards move into the lib |
| [pub_class_rigs_v0.md](leaves/pub_class_rigs_v0.md) | the `tests/it` job rigs and the items held for them: the map, agent A and the final passes |
| [pub_class_rigs_b_v0.md](leaves/pub_class_rigs_b_v0.md) | rigs agent B: the real-Docker guards into the lib |
| [pub_class_rigs_c_v0.md](leaves/pub_class_rigs_c_v0.md) | rigs agent C: the start-time reader and the harness crates' edge to core |
| [pub_class_campaign_close_v0.md](leaves/pub_class_campaign_close_v0.md) | the close: spend against the plan, cost per row, the CI edit, surfaced decisions, the PR body |

## Status

- Review done, read-only, at origin/main `c69fff62`.
- Campaign 1 (`__roadmap__/test-suite/`) landed by #92 and #93. Gates' default run went from 535 s to 164 s, container-e2e from 465 s to 379 s.
- Open from campaign 1: the synchronisation hits S2–S6 and S9 (see 03).
- The interlude designed in 04 (roadmap `__roadmap__/test-suite-interlude/`) landed on branch `claude/test-suite-interlude-clean`, not yet pushed: test support lives in `candler-test-std`, `candler-test-driver` and `candler-test-core`; candler-core's `test-support` feature, its dev-dependency on itself and the items gated on them are gone; the schema drift tooling is compiled only for tests; the signal guard decides over read facts; the test-only supervisor seams are deleted. The close report is `leaves/interlude_close_v0.md`.
- The interlude landed on main by #95 (`6e3e8cc4`).
- Open from the interlude: the `pub` items whose only users outside their crate are tests (`leaves/pub_inventory_v0.md`) are design input, not defects. The second interlude designed in 05 (roadmap `__roadmap__/test-suite-interlude-2/`) landed on branch `test/pub-classification`, not yet pushed. The criterion is in architecture.md "What a crate exposes". candler-core has a `cfg(test)` `test_support` module whose files are one source for the crate, its integration tests and candler-test-core. `analysis` is classified: 27 items private, 2 dead items deleted, 15 `Report` field types ruled internal and deferred (D1). Execution cost ≈ $8.9 against $29 estimated. The close report `leaves/pub_class_close_v0.md` measures the cost per row and shapes the later campaign (462 core rows, 16 harness rows, an `isolation` pilot, the `Report` opacity leaf with M7b).
- The later classification campaign (roadmap `__roadmap__/pub-classification/`) is done on branch `test/pub-classification`, not yet pushed: every test-only `pub` row of candler-core and the harness crates has a verdict; candler-core's public declarations fall from 1,362 to 713 and 23 dead items are deleted; candler-core's real-Docker guards live in lib `tests::e2e` modules and the CI files list and run them; the harness crates no longer dev-depend on candler-core. Spend and the PR body: `leaves/pub_class_campaign_close_v0.md`.
- Next: campaign 2 as proposed in 03; 06 counts what is still open and widens its scope.
