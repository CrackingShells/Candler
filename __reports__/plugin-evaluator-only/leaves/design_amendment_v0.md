# design_amendment, report v0

Leaf: `__roadmap__/plugin-evaluator-only/design_amendment.md`. Document: `__design__/architecture.md`, lines as at the campaign branch head.

## Step 1: boundary table

Searched with colgrep (regex on agent environment, `isolation.build.plugin`, plug-in environment, plug-in fragment, `lock_split`, derived layer) and a single-file grep.

| Hit | Line | Goes or stays | Row |
|:--|:--|:--|:--|
| Box border | 137 | stays unchanged: it already states the rule without an exception | coordinator ruling (gate met as it stands) |
| `ref:` "in a plug-in fragment alike" | 345 | clause goes, rule stays | `ref:` row |
| `isolation.build.plugin` class row | 645 | goes | class row |
| egress "whether the experiment or a plug-in environment wrote it" | 655 | clause goes, rule stays | egress row |
| manifest-table row `agent_environments` | 996 | goes | coordinator ruling |
| "and by the plug-in environment it selects" | 1005 | clause goes | l.1005 row |
| §Plug-in agent environments | 1012-1040 | goes | section row |
| Residuals: plug-in environment domain deps, `lock_split` | 1519-1525 | goes | Residuals row |
| Future feature "Origin of a plug-in-derived value in a refusal" | 1873 | goes | coordinator ruling |
| Future feature `lock_split` | 1893 | goes | coordinator ruling |
| Future feature "Plug-in sidecar services" | 1855 | stays | coordinator ruling |
| Preflight "plug-in environments (built once per lock digest)" | 219 | stays: the evaluator's own environment | evaluator `[environment]` row |
| `comparable` "plug-in environment lock digests" | 1192, 1194 | stays: evaluator environments | evaluator `[environment]` row |
| I14 "Plug-in environments are provisioned by the core from their manifests" | 1634 | stays: the evaluator's uv environment | coordinator ruling |
| `comparable.environments[]` "legacy folder records no plug-in environment" | 1774 | stays: evaluator environments | coordinator ruling |
