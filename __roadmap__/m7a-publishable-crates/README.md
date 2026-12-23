# M7a publishable crates

## Context
The campaign of milestone M7a ([spec](../candler-v1/contracts/parity/alignment/surfaces/isolation/m5b/stats/surface/integrity/mcp/m7a_publishable_crates.md), corrected by amendment A16). Today nobody can install Candler or depend on it: every crate says `publish = false`, and the binary embeds Docker files from outside its own package. M7b (one operation layer) waits for this campaign and moves `run` into `candler-core`; nothing decided here should have to be undone there.
- **What users install.** `cargo install candler` is the one advertised install: the core, the CLI and both drivers. The other five crates are published because cargo requires every dependency of a published crate to be published. Nothing is optional ([R02](../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md), decisions E4 and E5).
- **Order.** Depth gives it. Level 1: `assets_in_core.md` and `evaluator_package.md`, which share no file except `CONTRIBUTING.md`, which only the second edits. Level 2: `packaging/package_gate.md`. Level 3: `installed_binary_job.md` and `release_rehearsal.md`; only the first edits `.github/workflows/ci.yml` on the integration branch. Level 4: the first merge to `main`. Level 5: the first publish, with the maintainer. Level 6: the second merge. Level 7: close-out.
- **Two merges.** `release-plz` cannot be set to publish before the crates exist on crates.io, and a crate's first version cannot come from CI. So the first merge makes every crate publishable, the maintainer publishes, and the second merge switches CI to publishing.

## Reference Documents
- [R01 Architecture](../../__design__/architecture.md) — §Workspace and §What a crate exposes: the crates, their release lines, and which items may be `pub`
- [R02 M7a boundaries](../../__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md) — the evidence against the first spec, decisions E1 to E5, and who names each crate
- [R03 CONTRIBUTING](../../CONTRIBUTING.md) — commit types and scopes, the three release lines, the rule that a releasing commit on `candler-schemas` is scoped `schemas` and touches no other crate
- [R04 Leaf template](../leaf_template.md) — the conventions every leaf here follows

## Goal
Anyone can install Candler and depend on it, and CI proves on each change that they still can.

## Pre-conditions
- [x] `[nl]` The maintainer approved the plan, its decisions E1 to E5 and its cap (2026-12-23)
- [x] `[cmd]` `git merge-base --is-ancestor 937ca0be feat/m7a-publishable-crates` succeeds (the corrected spec is on `main`)
- [ ] `[cmd]` Before a leaf is dispatched, in its worktree and with its environment, `cargo metadata --format-version 1 --no-deps | jq -r '.workspace_root, .target_directory'` prints that worktree and that leaf's target dir
- [ ] `[cmd]` `df -h /System/Volumes/Data` shows at least 40 GiB free before each level, and `docker info` succeeds before level 3 (it did not on 2026-12-23: Docker was not running)

## Success Gates
- ⬜ On `main`, CI builds the six shipped crates from their tarballs in dependency order, and the same job was seen red with an out-of-package read put back
- ⬜ On `main`, a CI job with no checkout runs one fake-model job with a `candler` installed from those tarballs
- ⬜ With no repository present, `cargo install candler` and `pip install candler-evaluator` work from the public registries, and each installed program does its job once
- ⬜ CI has published one release to crates.io with no stored token
- ⬜ `crates/candler-core/assets/docker/` holds the Docker build contexts, and a library user reaches them through one documented function
- ⬜ Every leaf is `done`, with a report under `__reports__/m7a-publishable-crates/leaves/` that records each guard seen red and then green

## Gotchas
- **Execution model.** The coordinator leads and does not implement. Each build leaf goes to one subagent with `model: "sonnet"` passed explicitly. `land_publishable`, `first_publish`, `publish_switch` and `close_out` stay with the coordinator. `spec-verifier` makes one pass on each build leaf; one seam review reads the whole diff before the pull request, M7b's needs included. Reviews are never stacked, and fixes go back to the same agent.
- **Branches.** The integration branch is `feat/m7a-publishable-crates`, cut from `937ca0be`. A leaf branch is made with `python3 scripts/worktree.py add <path> <branch> --base feat/m7a-publishable-crates`, rebased onto it, and merged with `git merge --no-ff`. Long messages go through `-F`. Never use a bare `git stash`.
- **Nothing is pushed**, no pull request opened, no tag cut and nothing published without the maintainer's go for that action. The maintainer types every credential; no session sees one.
- **Shared machine.** Every build sets `CARGO_TARGET_DIR=/Users/hacker/Documents/tmp/claude-worktrees/Candler/m7a-target/<leaf>` and `RUSTC_WRAPPER=sccache` in its own command. At most two builds run at once here, since other sessions build too. Never export `TMPDIR` around a sccache cargo command. Each leaf deletes its target dir, scratch and the containers and images it made by id. Docker is never pruned or stopped.
- **Tests.** Load `designing-tests` before writing one. A guard is seen red, on the base or under its named bite, before it is green, and carries a `Guards: / Oracle: / Bite:` comment. A leaf runs the tests its change touches; the full suite runs in CI.
- **`actionlint`** runs with `-shellcheck=`: with shellcheck on, `ci.yml` already reports a quoting note on the base.
- **Code reading** is by colgrep `search` and `expand`. A brief names the agent's own scratch subdirectory. An agent that finds a spec defect reports it instead of building on it.
- **Reports.** `__reports__/m7a-publishable-crates/leaves/<leaf>_v0.md`, short: what was seen red, what was measured, what surprised.
- **Spend.** Estimate $40 for the leaves and $10 for coordination, cap $100, measured from transcripts and reported at each merge.

## Status
```mermaid
graph TD
    assets_in_core[Docker contexts in the core]:::inprogress
    evaluator_package[Evaluator helper package]:::inprogress
    packaging[Packaging]:::planned
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `assets_in_core.md` | 📄 Leaf Task | 🔄 In Progress |
| `evaluator_package.md` | 📄 Leaf Task | 🔄 In Progress |
| `packaging/` | 📁 Directory | ⬜ Planned |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
