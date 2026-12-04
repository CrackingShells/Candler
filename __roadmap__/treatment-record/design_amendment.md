# Design amendment

**Goal**: The architecture document states configuration by reference and the treatment record as the design, so every later leaf implements a written contract and Eliott reviews it before any code (D12) (critical)
**Estimate**: Sonnet, $2, cap $4. At the cap, stop, commit what is written, and list what is left in the leaf report. No build.
**Branch**: `docs/treatment-record-design`, worktree from `feat/treatment-record`
**Pre-conditions**:
- [ ] `[cmd]` `git -C <worktree> merge-base --is-ancestor feat/treatment-record HEAD` succeeds
**Success Gates**:
- ⬜ `__design__/architecture.md` has a §Terms section (factor, level, footprint/owns, treatment, reference, pin, block, cell) and a §Configuration by reference section (the form, local sources only, the pin and what it hashes, the driver layout contract, the refusals, the `ref:` grammar, and the seam remote sources will use); the old §Treatment and "Treatment as a factor" text is gone, not kept beside it
- ⬜ Every row of the plan's amendment table (below) is applied at its source, and each statement exists once: a later section points to §Configuration by reference or §Terms instead of restating them
- ⬜ I6, I7 and I8 read: I6 "the configuration under test is pinned"; I7 "arms differ only in their treatment: every differing leaf is owned by a declared factor whose levels differ"; I8 "ground truth never reaches the agent, through any referenced tree or file"
- ⬜ The README's "What it is" line names the agent's configuration (skills, instructions, hooks, MCP servers) as what is under test, and the README's purpose paragraph is unchanged byte for byte
- ⬜ Eliott's go on the amendment is recorded in the leaf report (date and his words) before depth 2 is dispatched; each finding he raises is fixed on this branch first
**References**: [R05](../../__design__/architecture.md) — the sections listed below; [R02](../../__reports__/analysis-factors/00-findings_factor_ownership_v0.md) — the concepts as the file defines them; [R04](../../__reports__/analysis-factors/00-open_question_treatment_term_v0.md) — the two meanings of "treatment"; the campaign README's Context — the design in short
**Reuses**: the existing section structure and anchors of `architecture.md`; existing invariant numbering (no renumbering)
**Removes**: §Treatment as a factor, the `[treatment]` section description, the `treatment:<path>` prefix and its rejected alternative, `SkillTree` in the harness section, `factors[]` in §Run manifest
**Verifier**: none; Eliott reviews (D12)

Scope boundary: documents only. No contract page under `docs/contract/` changes here (the code leaves regenerate them); `__reports__/` is not edited.

## Step 1: Terms and configuration by reference
**Goal**: The vocabulary and the reference form are stated once, where the old treatment text was.
**Implementation Logic**:
Add §Terms near line 182, with one or two sentences per term. Treatment now has the design-of-experiments meaning: what a run receives under the design, its level of each declared factor. Replace the `[treatment]` description (lines near 137, 262 and 279–297) with §Configuration by reference, covering:
- the table `{source, path?, tag?, commit?}`;
- local sources only, with a URL refused as `config.reference_source_not_local`;
- the pin `{path, digest, commit?, tag?}`, hashed, with `source` in `sources[]` outside the digest;
- a reference is one leaf;
- pinned and extracted once per distinct reference per plan;
- the driver layout contract, and the refusal of a reference with no layout;
- the seam: the resolver hands every reader a local git directory, and the remote-source feature extends that function.

Lines 298–310 state how references relate to `[[inputs]]`: inputs are task material mounted for the agent or the evaluator, references are agent configuration laid out by the driver, and both pin by content digest. Lines 312–333 and 1860 change `treatment:<path>` to `ref:<config path>/<subpath>`, valid in plug-in fragments, and withdraw the rejected alternative. The class table (610–626) loses `request.treatment` and the typed root `treatment`, and names the paths that take a reference (`skills.<name>`, `instructions.global.<harness>`, `instructions.workspace`). Hooks, MCP server trees and agent plug-ins refuse a reference until their own campaign (D10). Lines 758–760 change `SkillTree` to `HarnessDriver::layout`, with `collect()` exclusions taken from it. Line 244 changes "a treatment condition" to "a condition, the same for every arm".
**Deliverables**: `__design__/architecture.md` (§Terms, §Configuration by reference, the class table, the harness section)
**Consistency Checks**: `grep -c '^## Terms\|^## Configuration by reference\|^### Configuration by reference' __design__/architecture.md` prints at least 2, and `grep -n 'treatment:<\|SkillTree\|\[treatment\]' __design__/architecture.md` prints only lines that describe the retired form as refused (expected: PASS)
**Commit**: `docs(design): configure agents by reference`

## Step 2: The record, the verdict and its readers
**Goal**: The run manifest, I7, blocks, comparisons, the importer and evaluators are described over the record.
**Implementation Logic**:
§Run manifest (1157–1210): `factors[]` becomes `treatment: [{factor, owns, level}]`. `level` holds values as resolved, so a reference's level is its pin. The record sits outside the cell digest, its single producer is `ExperimentFile::treatment_of`, the format is `run-manifest/2`, `/1` is refused with `format.schema_tag_mismatch` and the way out, and `sources[]` holds the path (the URL later). Blocks and comparisons (1253, 1383–1398, 1462–1490, 1720–1745) read `record.level` and `owns`. The importer's `[[reference]] {path, pointer}` rule produces a per-leaf record, and a reference factor owns the value leaves that map one to one onto it; an imported reference has a tag but no commit or digest, the import's stated limit.

Evaluators (1033–1135) reach pins through `needs.metadata` (for example `skills.htn-creator.tag`) and the record through `needs.manifest`, with no protocol change. Invariants I6, I7 and I8 (1591–1623) are worded as in the gates, and I8 scans every referenced tree and file. Kept I7 rules, over `owns`: `isolation.image`, `inputs` and `environments` are explained when an owned reference differs and a `ref:` build entry reads it; `census.init_tools` is explained when an owned `tools.*` or `mcp.*` leaf differs. The error model lists the new codes (`config.reference_not_laid_out`, `config.reference_source_not_local`, `config.reference_absent`, `analysis.treatment_records_disagree`, and the refusal of the retired `[treatment]` form) and the lifted ones (`analysis.factor_broader_than_variation`, `jobs.treatment_unset`). The names are proposals, and the code leaves align them to `codes.toml`.
**Deliverables**: `__design__/architecture.md` (§Run manifest, §Analysis, §Import, §Evaluators, invariants, error model)
**Consistency Checks**: `grep -n 'factors\[\]\|run-manifest/1' __design__/architecture.md` prints only the refusal of `/1` (expected: PASS)
**Commit**: `docs(design): record what each run receives as its treatment`

## Step 3: README line and Eliott's review
**Goal**: The README names what is under test, and Eliott's go is on record.
**Implementation Logic**:
In the README's "What it is", change "the treatment under test (for example a skill)" to "the agent's configuration (skills, instructions, hooks, MCP servers)". The purpose paragraph does not change. Write the leaf report, listing each amendment row and where it landed. Hand it to the coordinator, who sends Eliott the diff and the report and waits. Fix each finding on this branch, then record his go and its date in the report.
**Deliverables**: `README.md` (one line); `__reports__/treatment-record/leaves/design_amendment_v0.md` (rows applied, Eliott's go)
**Consistency Checks**: `git diff feat/treatment-record -- README.md | grep -c '^[-+][^-+]'` prints 2 (expected: PASS)
**Commit**: `docs(readme): name the agent's configuration as what is under test`
