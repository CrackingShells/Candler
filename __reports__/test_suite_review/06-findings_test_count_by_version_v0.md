# How the number of tests grew, version by version

**For:** the maintainer, to decide whether to cull the suite again.
**State:** measured on 2026-12-26 at every release tag and on `refactor/m7b-operation-layer`
(`a6b86b1b`). No test was changed.

## Answer

The suite is not made of guards only. It was culled once, at v0.15.0 (874 tests down to 776), and
had grown back to 874 by v0.21.0. The review of 2026-12-16 judged more tests redundant and left 42
removals or merges to a second campaign. That campaign never ran: at least 28 of the 42 still name
tests that exist.

![Tests at each release, by crate, and tests per 1,000 production lines](figures/test_count_by_version.png)

## What the numbers say

- **The count follows the code.** Since v0.7.0 there have been 9.8 to 11.5 tests per 1,000 production
  lines. The cull brought the ratio from 11.2 to 9.9. This branch is at 11.5, the highest since then.
- **Four releases made most of the later growth:** v0.7.0 (the command line, +171), v0.8.0 (+69),
  v0.13.0 (paired statistics, +71) and v0.21.0 (agent configuration by reference, +61).
- **This branch adds 45 and removes none,** the largest rise since v0.21.0.

## Where a cull would start

| Group | Tests | Why it is suspect |
|---|---|---|
| Removals and merges already judged, in [01](01-findings_per_test_verdicts_v0.md), marked campaign 2 | 42 verdicts, some over several tests | judged tautological, duplicated or superseded; some say "verify before acting" |
| `candler-schemas` tests with no statement of what they guard | 101 of its 193 | the rule is that a test states its guard; the crate had 150 of its tests at v0.1.0 already. Most are in `primitives` (38), `outcome` (27) and `generate` (18) |
| The new "prints the record of the operation" tests in `guard_op_parity` | 12 | see below |
| Functions that only re-run the test binary as a child process | 11 | not tests: the test runner counts them because of how a child is started |

In the whole workspace, 826 of 935 test functions have a `Guards:` line and 635 a `Bite:` line. The
lines show intent, not that the test deserves its place.

### The 45 tests of this branch

- **12 parity tests** compare what a verb prints with the record its operation returns. They were
  needed while the logic moved. Now `guard_api_only` stops the binary from building a record or
  writing JSON of its own, so most of what is left to catch is an argument that the verb passes on
  wrongly. Where a guard of the verb already checks that, the parity test is confirmatory.
- **4 are child-process entries,** not tests.
- **The other 29** state a behaviour each: zombie processes, a second Ctrl-C, relative paths,
  partial failures, and the boundary itself. They have not been judged for overlap with older guards.

## Recommendation

1. Run the second campaign on the 42 verdicts, and add the 12 parity tests and the 101 unstated
   schema tests to its scope.
2. Make each milestone's closing review answer one more question: which of the tests added here
   were only needed while building? The cull of v0.15.0 did not last because nothing asked it.

No target number is proposed. A guard that can fail for its own reason stays, whatever the count.

## How it was counted

A test is a function under `#[test]` or `#[tokio::test]`, read from the sources at each tag, so
Docker tests and tests of another platform count too. On this branch that gives 936, and
`cargo nextest` lists 932 on macOS. Production lines are lines of Rust outside test files, test
helper crates, `test_support` and inline test modules, comments included. Whether a judged test
still exists was decided by its name, so a renamed test counts as gone.

## Data

Patch releases are in the figure only.

| Version | Date | Tests | core | binary | schemas | drivers, helpers | Per 1,000 lines |
|---|---|---|---|---|---|---|---|
| 0.1.0 | 2026-10-29 | 150 | 0 | 0 | 150 | 0 | 45.9 |
| 0.2.0 | 2026-11-05 | 269 | 75 | 0 | 183 | 11 | 11.6 |
| 0.3.0 | 2026-11-09 | 318 | 119 | 2 | 183 | 14 | 7.7 |
| 0.4.0 | 2026-11-09 | 358 | 147 | 12 | 185 | 14 | 7.6 |
| 0.5.0 | 2026-11-10 | 376 | 157 | 18 | 187 | 14 | 7.9 |
| 0.6.0 | 2026-11-11 | 442 | 189 | 41 | 198 | 14 | 9.0 |
| 0.7.0 | 2026-11-12 | 627 | 265 | 138 | 210 | 14 | 10.3 |
| 0.8.0 | 2026-11-13 | 696 | 302 | 141 | 210 | 43 | 10.0 |
| 0.9.0 | 2026-11-16 | 712 | 314 | 141 | 214 | 43 | 10.1 |
| 0.10.0 | 2026-11-17 | 743 | 341 | 145 | 214 | 43 | 10.3 |
| 0.11.0 | 2026-11-17 | 745 | 343 | 145 | 214 | 43 | 10.3 |
| 0.12.0 | 2026-11-17 | 751 | 344 | 145 | 214 | 48 | 10.4 |
| 0.13.0 | 2026-11-18 | 847 | 416 | 156 | 223 | 52 | 11.3 |
| 0.14.0 | 2026-11-23 | 874 | 434 | 163 | 225 | 52 | 11.2 |
| 0.15.0 | 2026-11-24 | 776 | 376 | 154 | 206 | 40 | 9.9 |
| 0.16.0 | 2026-11-25 | 769 | 378 | 173 | 171 | 47 | 9.9 |
| 0.17.0 | 2026-11-25 | 808 | 399 | 178 | 173 | 58 | 10.1 |
| 0.18.0 | 2026-11-25 | 814 | 402 | 179 | 175 | 58 | 10.2 |
| 0.19.0 | 2026-12-01 | 811 | 402 | 176 | 175 | 58 | 10.1 |
| 0.20.0 | 2026-12-01 | 813 | 405 | 176 | 175 | 57 | 10.1 |
| 0.21.0 | 2026-12-04 | 874 | 429 | 190 | 194 | 61 | 10.7 |
| 0.22.0 | 2026-12-07 | 862 | 418 | 190 | 193 | 61 | 10.6 |
| 0.23.0 | 2026-12-16 | 868 | 427 | 187 | 193 | 61 | 10.5 |
| 0.24.0 | 2026-12-17 | 873 | 431 | 187 | 193 | 62 | 11.0 |
| 0.25.0 | 2026-12-18 | 885 | 440 | 186 | 193 | 66 | 11.1 |
| 0.26.0 | 2026-12-23 | 890 | 443 | 188 | 193 | 66 | 11.2 |
| 0.26.2 | 2026-12-24 | 891 | 444 | 188 | 193 | 66 | 11.2 |
| this branch | 2026-12-26 | 936 | 452 | 225 | 193 | 66 | 11.5 |
