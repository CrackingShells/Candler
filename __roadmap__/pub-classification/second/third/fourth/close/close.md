# Close: gates, measure, PR body

**Goal**: Eliott finds the whole classification on one branch that passes every gate, its cost measured against this plan, and a PR body ready to push (supporting: no product change)
**Estimate**: coordinator, $3, cap $4.5. At the cap, stop and report what is left.
**Branch**: on `test/pub-classification` itself (coordinator)
**Pre-conditions**:
- [ ] `[cmd]` `for b in inputs data isolation_container evaluation_harness supervise jobs runner isolation_gateway isolation_model_image rigs; do git log --merges --format=%s test/pub-classification | grep -Fqx "merge(test-suite): keep only the API of $b public" || echo missing $b; done` prints nothing (A1)
- [ ] Every verifier's findings are fixed or ruled out
**Success Gates**:
- ✅ `[cmd]` `git fetch` done; if `origin/main` moved, it is merged in by a merge commit and every leaf filter re-ran
- ✅ `[run]` `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` and `cargo check --target x86_64-unknown-linux-gnu --workspace --all-targets` pass on the tip
- ✅ `[run]` One full `cargo nextest run --workspace` passes on the tip; the report gives passed and skipped counts against the base `ef50f66e` (836 passed, 31 skipped) and names the difference by leaf
- ✅ `[run]` Under the Docker lock, one `--run-ignored only` run passes of the `# filter:` of the edited `.config/e2e-guards.txt` over the lib and `it` binaries (A3)
- ✅ `[cmd]` The coordinator's CI edit (A3): `.config/e2e-guards.txt` lists every real-Docker guard, lib and `it`, under one `# filter:` that the serial override of `.config/nextest.toml` repeats; `ci.yml` and `container-e2e.yml` list and run `--lib --test it`; the Gates job's listing step, run locally, prints no difference (b09 aside on a Mac)
- ✅ `__reports__/test_suite_review/leaves/pub_class_campaign_close_v0.md` gives each leaf's spend measured from its transcripts with `__reports__/agent-token-costs/scripts/spend.py` against its estimate, the cost per row by route and for the Docker groups, the rows per verdict across the campaign, and what the campaign surfaced for its owners
- ✅ `__reports__/test_suite_review/README.md` has a row for each leaf report and a status line for the campaign
- ✅ `dirtree-rdm validate` passes on every README and leaf of this campaign
- ✅ No leaf worktree, leaf `target/`, Docker lock, campaign image or leaf branch is left
- ✅ The PR body covers the whole branch (interlude 2 and this campaign), speaks from outside (why, changes, hard parts, not covered, observations), has a title of at most 66 characters, and sits in the close report; it names the CI edit the branch makes (the e2e-guards lines, the nextest serial group, both workflows running the lib binary, which also brings the trace-context guard back under CI); nothing is pushed until Eliott says so
**References**: [pub_class_close_v0](../../../../../../__reports__/test_suite_review/leaves/pub_class_close_v0.md) — the interlude's measure and the projection this campaign is judged against; the leaf reports `__reports__/test_suite_review/leaves/pub_class_*_v0.md`; `__reports__/agent-token-costs/scripts/spend.py`
**Reuses**: the leaf reports and transcripts
**Removes**: the leaf worktrees, their `target/` dirs and branches
**Verifier**: none; the coordinator writes it from measured inputs.

Scope boundary: gates, the CI edit (A3), measurement, status and the PR body. No product or test code changes, except a fix a gate forces, which is reported.

## Step 1: Gate, measure and draft
**Goal**: The branch is proven once on its tip and its PR body is ready.
**Implementation Logic**:
Fetch and merge `origin/main` if it moved. Run the static gates, the full nextest run, and the e2e run under the Docker lock. Measure each leaf's and verifier's spend from the transcripts. Write the close report: spend table against estimates, cost per row and route, Docker cost, verdict counts, surfaced decisions, the PR body. Add the README rows. Remove what the campaign left. Validate the roadmap and mark it done.
**Deliverables**: `__reports__/test_suite_review/leaves/pub_class_campaign_close_v0.md` (spend table, per-row costs, verdict counts, surfaced decisions, PR body); `__reports__/test_suite_review/README.md` (rows and status line); the roadmap status
**Consistency Checks**: `cargo nextest run --workspace` (expected: PASS); the Gates job's listing step run locally, b09 aside on a Mac (expected: PASS)
**Commit**: `reports(test-suite): close the pub classification campaign`
