# analysis-factors

How an experiment's factors travel from the file through the run record into analysis, and why analysis keeps getting them wrong. The topic started from the htn-creator-eval P2 bug: `analyze --experiment` refuses a treatment A/B whose levels differ only in `tag`.

## Status
Open. No fix landed: a path-based fix was built and scrapped on 2026-12-03 because it contradicted the file's ownership model. The `--experiment` refusal stays, and plain `analyze` is the workaround. The next step is a plan-mode session that redesigns what the run record keeps about factors. Start from the open questions.

## Documents

### Round 00 (2026-12-03), all latest
| Report | What it holds |
|:--|:--|
| [00-findings_probe_factor_shapes_v0.md](00-findings_probe_factor_shapes_v0.md) | Five factor shapes run through the binary on main, with what each verb does. Three of the five break |
| [00-findings_factor_ownership_v0.md](00-findings_factor_ownership_v0.md) | The concepts (owner, factor, level, block, verdict, treatment) as the file defines them. The record drops ownership, and six readers rebuild it, each breaking a shape. What the scrapped attempt got wrong |
| [00-open_question_factor_record_v0.md](00-open_question_factor_record_v0.md) | What the manifest must record so analysis reads instead of rebuilding: four options |
| [00-open_question_treatment_term_v0.md](00-open_question_treatment_term_v0.md) | Whether "treatment" names the skill checkout or the design-of-experiments condition |
