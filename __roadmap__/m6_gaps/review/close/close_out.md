# Close out

**Goal**: The `fix/m6-gaps` tip passes the whole-workspace and container gates, one knowledge-transfer report closes O1, O11 and notice 04 and gives the measured spend, and the integration pull request's text is ready
**Estimate**: Sonnet, $2, cap $4 (the lead runs the gates; one Sonnet agent writes the report). At the cap, stop, commit what is written, and list what is left. Builds use `/Users/hacker/Documents/tmp/claude-worktrees/Candler/m6-gaps-target/close_out`, removed at the end.
**Pre-conditions**:
- [ ] `[cmd]` `git merge-base --is-ancestor fix/job-refusal-record fix/m6-gaps` and `git merge-base --is-ancestor fix/needs-batches fix/m6-gaps` succeed
- [ ] `[cmd]` `docker info` succeeds
**Success Gates**:
- ⬜ On the tip, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --workspace` and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` pass, and `git grep -n confirm_ -- crates python` prints nothing
- ⬜ `cargo nextest run -p candler-core -p candler --test it -E 'test(/^guard_container_e2e::/) | test(/^guard_cli_e2e::/)' --run-ignored only --no-fail-fast` passes locally, `opencode_real_binary_is_interrupted_by_the_stop_script` and `guard_harness_check_refuses` included; what it built is removed by id
- ⬜ `__reports__/m6_gaps/00-knowledge_transfer_v0.md` says what each gap was and what closed it (commits, guards, the bites that turned them red), the probes' answers, the review findings and what became of each, the version effect (core 0.20.0, no `schemas@` or `candler-evaluator@` release), the spend per leaf measured from transcripts against each estimate, and the observations found on the way
- ⬜ Notice 04's front matter says `status: accepted`, with Idea A narrowed and a link to the report; observation rounds 05 and 06 each get one line under O1 and O11 pointing at the report
- ⬜ The pull request text `merge(api): close three M6 gaps before M7` is written to the report's last section: its body says why, what changes, the hard parts, what is not covered and the observations, speaks from outside the project (no person's name, no one awaited), ends with the `Co-Authored-By:` trailer CONTRIBUTING.md §Branches and integration asks of an agent-authored body, and the pull request is not opened
- ⬜ Every leaf worktree and target dir the campaign made is removed, and no Docker image, container or network it made is left
**References**: [the campaign README](../../README.md) — the success gates this leaf checks; the leaf and review reports under `__reports__/m6_gaps/`; CONTRIBUTING.md §Branches and integration for the pull request's title and body.

## Step 1: Gates, report and pull request text
**Goal**: Everything the campaign promised is checked on the tip and written down once.
**Implementation Logic**:
The lead checks `df -h /System/Volumes/Data`, then runs the whole-workspace gates and the container selection on the tip, and keeps their output for the report. A timing guard from observation rounds 05 and 06 that fails under load is rerun alone and both runs are recorded. The lead measures each leaf's and review's spend from its transcript.

One Sonnet agent then writes the knowledge-transfer report from the leaf and review reports, the gate output and the spend, with the `writing-reports` skill, and updates notice 04 and the two observation rounds as the success gates say. The report's last section is the pull request text.

The lead removes every leaf worktree with `python3 scripts/worktree.py`, every target dir under `m6-gaps-target/`, and by id any Docker object the campaign made.
**Deliverables**: `__reports__/m6_gaps/00-knowledge_transfer_v0.md`; `__reports__/run-context/04-notice_batching_needs_v0.md` (status); `__reports__/agent_config/05-observation_level2_out_of_scope_v0.md` and `06-observation_level3_out_of_scope_v0.md` (one line each)
**Consistency Checks**: `git grep -n confirm_ -- crates python` prints nothing, and `grep -n '^status: accepted' __reports__/run-context/04-notice_batching_needs_v0.md` prints one line (expected: PASS)
**Commit**: `reports(api): close the M6 gaps campaign`
