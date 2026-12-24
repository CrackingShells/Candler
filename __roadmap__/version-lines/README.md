# Version lines

## Context
Below 1.0 a feature and a breaking change both move the middle number, a refactor alone makes a release, and five crates share one number, so a new version tells its reader nothing. This campaign changes what moves a number and which crates share one. Releases stay automatic on each merge to `main` ([R02](../../CONTRIBUTING.md) §Versioning).
- **When and what are two rules.** `release-plz` applies `release_commits` to each crate separately, so narrowing it would hold back a refactor of a library while a dependent that needs it is published: 4 of the 32 releases that the new rule keeps, of the last 40, had that shape. A script decides **when** (is a release due?); without `release_commits`, `release-plz` ships **every** crate whose package changed.
- **Lines.** `candler` and `candler-core` share one number. `candler-harness`, `candler-harness-claude-code`, `candler-harness-opencode` and `candler-schemas` each have their own. Libraries require siblings by two numbers; `candler` requires them by three, so any sibling's release releases it, which is how a fix reaches `cargo install --locked candler`.
- **The control key.** A session-control record is reused under a key that names the crate version in place of the code that judges the controls. The key names the running executable instead.
- **Order.** Level 1: `release_rule.md` and `control_key.md`; both edit `__design__/architecture.md`, each its own paragraphs. Level 2: `rehearsal.md` and `adversarial_review.md`, which write no product file. Level 3: `landing.md`.

## Reference Documents
- [R01 Architecture](../../__design__/architecture.md) — §Workspace (crates and release lines) and the session-controls paragraph
- [R02 CONTRIBUTING](../../CONTRIBUTING.md) — §Versioning, §Enforcement, §Contract pages
- [R03 First publish](../../__reports__/m7a-publishable-crates/02-findings_first_publish_v0.md) — how the first CI release failed and recovered
- [R04 Leaf template](../leaf_template.md) — the conventions every leaf follows

## Goal
A version number tells its reader whether their code still works, and whether the crate changed at all.

## Pre-conditions
- [x] `[nl]` The maintainer approved the plan (2026-12-24)
- [x] `[cmd]` In each leaf's worktree, `cargo metadata --format-version 1 --no-deps | jq -r '.workspace_root, .target_directory'` prints that worktree and a target dir inside it
- [x] `[cmd]` `df -h /System/Volumes/Data` shows at least 40 GiB free before each level

## Success Gates
- ✅ With `release-plz` 0.4.3 in a scratch clone, every case of `prove/rehearsal.md` moves exactly the crates and numbers its table says
- ✅ The case "a refactor in a library, then a feature that uses it" releases the library; under a narrowed `release_commits` it does not
- ✅ Two builds of Candler never share a session-control record; the same build reuses its own (one limit, stated in `controls.rs`: two builds of one uncommitted tree, one replacing the other as a job starts)
- ✅ No document, manifest, CI step or contract page states the old rules

## Gotchas
- **Execution model.** The coordinator leads and does not verify its own dispatches. Each level 1 leaf goes to one subagent with `model: "sonnet"` passed explicitly, and fixes go back to the same agent. One review pass, never stacked.
- **Branches.** The integration branch is `claude/version-rules-f69b28`, cut from `77c68616`. A leaf branch is made with `python3 scripts/worktree.py add <path> <branch> --base claude/version-rules-f69b28`, rebased onto it, and merged with `git merge --no-ff`. Long messages go through `-F`. Never use a bare `git stash`.
- **M7b may run at the same time** and edits the core and shared documents: fetch and rebase onto `origin/main` before landing.
- **Nothing is pushed**, no pull request opened and no tag cut without the maintainer's go for that action. No session sees a credential, and none runs `cargo publish` without `--dry-run` or `release-plz release` at all.
- **Names CI trust depends on.** crates.io trusts the workflow file `ci.yml` and the environment `crates-io`: rename neither. A dependency that only tests need stays by path, with no version.
- **Tag names.** `release-plz` skips a crate whose tag for its version exists. A harness crate on the template `v{{ version }}` would meet the old `v0.26.x` tags and never publish.
- **Shared machine.** One target dir per worktree, inside it; at most two builds at once; each leaf deletes its scratch and target at its merge.
- **Spend.** Estimate $20 for the leaves, cap $40.

## Status
```mermaid
graph TD
    release_rule[Release rule and version lines]:::done
    control_key[Control key by executable]:::done
    prove[Prove]:::done
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `release_rule.md` | 📄 Leaf Task | ✅ Done |
| `control_key.md` | 📄 Leaf Task | ✅ Done |
| `prove/` | 📁 Directory | ✅ Done |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
