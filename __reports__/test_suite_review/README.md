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

Leaf reports are in [leaves/](leaves/), seam and leaf reviews in [reviews/](reviews/).

## Status

- Review done, read-only, at origin/main `c69fff62`.
- Campaign 1 (`__roadmap__/test-suite/`) landed by #92 and #93. Gates' default run went from 535 s to 164 s, container-e2e from 465 s to 379 s.
- Open from campaign 1: the synchronisation hits S2–S6 and S9 (see 03).
- Next: an interlude that moves test support out of candler-core into candler-testkit and audits test-only `pub` items, then campaign 2. Both are proposed in 03, waiting for the maintainer's review.
