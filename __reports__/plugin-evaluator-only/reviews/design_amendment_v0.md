# design_amendment: review v0

**Verdict:** PASS, one pass by `spec-verifier` (Sonnet) on `docs/plugin-evaluator-only-design` at 1366ff17.

## Coordinator rulings applied before the review
The implementer stopped at Step 1 on hits no boundary row covered. Rulings:
- The box border (l.137 at the base) already stated its rule without an exception; it stays unchanged.
- Goes as well: the manifest-table row `agent_environments`, the future-feature rows "Origin of a plug-in-derived value in a refusal" and `lock_split`.
- Stays: "Plug-in sidecar services", I14 and `comparable.environments[]` (the evaluator's own uv environment).
- The gate's `agent.environment` term also matches the experiment's own §Agent environment and secrets; those lines stay, and the gate is judged by its intent.

## What the verifier attacked
| Target | Result |
|:--|:--|
| Plug-in agent-environment text anywhere in `__design__/` | none; remaining hits are the evaluator's environment (l.219, l.1159, l.1599, l.1739), sidecar services (l.1820) and the experiment's own agent environment (l.307, 309, 589, 606, 1824) |
| The evaluator's own environment altered | untouched |
| History wording or a campaign link | none in the added lines |
| A rule changed beyond the removal | none; the `ref:`, egress and box-border rules keep their codes and requirements |
| Sentences cut mid-thought, dangling §-references | none |
| Files touched | `__design__/architecture.md` and the leaf report only |

## Notes
- The leaf report's line numbers for I14 and `comparable.environments[]` are the base's, not the branch's. Cosmetic.
- Some new line breaks (l.654, l.1002–1003) are ragged. Cosmetic.
