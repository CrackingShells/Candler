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

## Step 2: the rewrite

Edits to `__design__/architecture.md` (lines at the finished branch): the `ref:` sentence now reads "The prefix is valid in the experiment file."; the class table and the manifest table lose the `isolation.build.plugin` and `agent_environments` rows; the egress sentence ends at its digest rule; the agent's environment is "declared by the experiment: its requirements, the files it prunes and the import packages it records"; §Plug-in agent environments is gone, so §Plug-ins ends with the manifest table, the manifest-reading paragraph and "What the core knows of a domain"; Residuals opens "The experiment declares the domain dependencies, shared across arms, and the `ref:` sources read at each arm's pinned commit (N3)" and loses the `lock_split` bullet; the two Future-features rows (plug-in-derived value origin, `lock_split`) are gone. The box border (l.137) is unchanged: it already states the rule without an exception.

Rerun of the searches on the finished branch: no `isolation.build.plugin`, `plugin_environment`, `plugin fragment`, `lock_split`, `agent_environments` or derived-layer text remains.

Gate `git grep -n -i -E 'agent.environment|isolation\.build\.plugin|plugin environment|plugin fragment|lock_split' -- __design__` prints five lines, all the experiment's own agent environment (no plug-in involved): l.307 (the experiment's two `isolation` settings), l.309 and l.589 and l.606 (§Agent environment and secrets, the box the experiment declares), l.1824 (future feature "Environment kinds"). The hyphenated "plug-in environment" lines the gate's regex does not match, all the evaluator's own uv environment, stay: l.219 (preflight builds evaluator environments once per lock digest), l.1159 (`comparable` records the evaluator environment lock digests), l.1599 (I14, the core provisions the evaluator's environment from its manifest), l.1739 (`comparable.environments[]` of a legacy import). `[environment]` in the manifest table is untouched. l.1855-area "Plug-in sidecar services" stays by ruling.
