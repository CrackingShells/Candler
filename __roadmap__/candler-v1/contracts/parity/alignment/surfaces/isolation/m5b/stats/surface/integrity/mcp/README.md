# MCP server

## Context
Depth 10. M7, the first layer of an agent-friendly interface to Candler (MCP servers, skills that guide their tools, plugin packaging; hooks deferred), one level below M6c and above the second plug-in. Moved here by amendment A6 of `../../../../../README.md`, then one level down by A11 and one more by A12, under `diet/`, which A13 renamed `integrity/`. Amendment A14 deprecated the M7 leaf pending a re-evaluation after M6c Integrity's dogfooding pass; amendment A15 is that re-evaluation (`__reports__/m7-mcp-server/03-findings_m7_replan_v0.md`): the leaf stays blocked, and nine milestones replace it, M7a to M7i, one roadmap depth per step of their order.

## Goal
Anyone can install Candler, every consumer goes through its API, and LLM agents use all of it through MCP servers and skills packaged as one plugin.

## Pre-conditions
- [x] `../m6c_integrity.md` is `done`
- [x] The M6.5/M6d gaps campaign `__roadmap__/m6_gaps/` is `done` (PR #85)

## Success Gates
- ⬜ `m7a_publishable_crates.md` and `api/` are `done`
- ⬜ `m7_mcp_server.md` stays `blocked`: superseded by A15, never revived

## Gotchas

- Each milestone below is planned in its own plan-mode session, which Eliott starts with the milestone's reminder (list "Candler", id `candler-M7<x>`) and a link to its leaf. The gates in a leaf are where its plan starts; the plan may refine them, with Eliott's approval. Each milestone writes its own campaign `__roadmap__/<milestone>/`; none exists before its plan session.
- Execution model, for every campaign under this directory: a coordinator leads it, and every subagent runs Claude Sonnet, passed explicitly as `model: sonnet`. The coordinator does not verify its own dispatches. Verification goes by risk: `spec-verifier` on every leaf, M7i's adversarial leaf, one I8 pass per slice, and the seam reviews below; each review is one pass, never stacked. Fixes go back to the same agent through SendMessage.
- Integration: each leaf gets a worktree through `python3 scripts/worktree.py add`, on a branch cut from the campaign's integration branch, is rebased onto it and landed with `git merge --no-ff`; long commit messages are passed with `-F`. Implementer briefs say to report a spec defect rather than build on it, to read code with colgrep search and expand, and name the agent's own scratch subdirectory.
- Shared machine: `CARGO_TARGET_DIR=…/Candler/<campaign>-target/<leaf>` with `RUSTC_WRAPPER=sccache`, at most three builds at once, `df -h /System/Volumes/Data` before a build; a landed leaf deletes its target directory and the containers it made.
- Seam reviews, one pass each: M7a's package guard against M7b's moves, at M7b's close; M7d's design against M7b's records and M7c's pages, inside M7d's substrate findings; each slice against the design, at its close; budget and I8 together, in M7i.
- Design by reasoning from measured facts, never from staged failures (decision D6 of the source report): the model is colgrep-mcp, made by agents for agents. Every consumer goes through `candler-core`'s API, and every package is publishable (D7).
- Estimates are rough: M5 ran 4.5× over its estimate. Spend is measured per agent from transcripts. RiVault runs need no ask, and each run must be one the work needs.
- Nothing is pushed and no PR is opened without Eliott's go. The crates.io token and the first real publish are his; the evaluator helper goes to PyPI only on his go.

## Status
```mermaid
graph TD
    m7_mcp_server[M7 MCP server]:::blocked
    m7a_publishable_crates[M7a Publishable crates]:::amendment
    api[Operation layer and doc frictions]:::amendment
    classDef done       fill:#166534,color:#bbf7d0
    classDef inprogress fill:#854d0e,color:#fef08a
    classDef planned    fill:#374151,color:#e5e7eb
    classDef amendment  fill:#1e3a5f,color:#bfdbfe
    classDef blocked    fill:#7f1d1d,color:#fecaca
```

## Nodes
| Node | Type | Status |
|:-----|:-----|:-------|
| `m7_mcp_server.md` | 📄 Leaf Task | 🚫 Blocked |
| `m7a_publishable_crates.md` | 📄 Leaf Task | 🔵 Amendment |
| `api/` | 📁 Directory | 🔵 Amendment |

## Amendment Log
| ID | Date | Source | Nodes Added | Rationale |
|:---|:-----|:-------|:------------|:----------|
| A6 | 2026-11-16 | `__reports__/candler-v1-review/02-findings_amendment_a6_v0.md` | [ ] | M7 moves here from `isolation/` and gains a gate: agent skills for authoring plug-ins, driving runs and computing evals through the MCP server, wanted before M8 |
| A11 | 2026-11-23 | `__reports__/m7-mcp-server/README.md` (round 02: Eliott's rulings on `01-findings_agent_consumability_v1.md`) | [ ] | M7 moves one level down, under `surface/`, after M6b; its gates are starting points that its plan refines from M6b's verdicts, and its skills are self-contained |
| A12 | 2026-11-24 | `__reports__/diet/00-architecture_diet_plan_v0.md` (asked for by the milestone coordinator, for Eliott) | [ ] | M7 moves one level down, under `diet/`, after M6c; the MCP server wraps the dieted surface |
| A14 | 2026-11-24 | `__reports__/diet/04-architecture_cycle_plan_v2.md` (milestone coordinator's ruling, after the M6c Integrity roadmap) | [ ] | M7 is deprecated as a whole and `m7_mcp_server.md` is blocked: M7, including its pre-study rulings (A11), is re-evaluated after M6c Integrity, when the P7 dogfooding pass has shown what an agent consuming Candler actually lacks. The packaging question (skills and server packaged with spawning-agent-plugins, an unpushed amendment that is dropped, not landed) is part of that re-evaluation. Left stranded, not restructured: `plugin/` (M8, whose pre-condition is M7 `done`), and with it this directory's gate and candler-v1's end |
| A15 | 2026-12-01 | `__reports__/m7-mcp-server/03-findings_m7_replan_v0.md` (Eliott's decisions of 2026-12-01) | [ "m7a_publishable_crates", "api" ] | The M7 re-evaluation A14 called for: M7 becomes M7a Publishable crates, then M7b One operation layer and M7c P7 doc frictions in parallel (`api/`), then M7d Agent-first design (`api/design/`), then M7e Docs MCP server and M7f Tooling self-evaluation (`design/served/`), then the slices M7g authoring, M7h analysis and M7i plan, run and monitor (`served/authoring/…`); `plugin/` (M8) moves under `authoring/after/`, since it needs only M7g; `m7_mcp_server.md` stays blocked; supersedes the unpushed packaging amendment `9a639da8` |
| A16 | 2026-12-23 | `__reports__/m7-mcp-server/04-findings_m7a_boundaries_v0.md` (Eliott's decisions of 2026-12-23) | [ ] | The M7a plan session checked its spec against `main`: the Docker build contexts go to `candler-core`, not `candler`; the packaged build is the out-of-package guard; M7a lands in two merges around the first publish; the evaluator helper is prepared for PyPI; six crates with one advertised install. M7b's seam gate follows, and M7e decides whether the MCP server is an optional feature |

## Progress
| Node | Branch | Commits | Notes |
|:-----|:-------|:--------|:------|
| `m7_mcp_server.md` | -- | -- | blocked by A14: deprecated, re-evaluated after M6c Integrity's dogfooding pass |
