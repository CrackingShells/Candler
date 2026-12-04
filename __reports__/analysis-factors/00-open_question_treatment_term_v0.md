# Analysis factors — Open Question: what "treatment" names (v0)

Date: 2026-12-03

---
type: open-question
question: Should "treatment" keep naming the skill checkout, or take its design-of-experiments sense, with the checkout renamed or made optional?
domain: code
date-opened: 2026-12-03
status: open
spawned-from: __reports__/analysis-factors/00-findings_factor_ownership_v0.md (Eliott's review of the factor/treatment/block account, 2026-12-03)
closure-type: decision
---

## The Question
Should "treatment" name the skill checkout, or the manipulated condition of design of experiments, with the checkout renamed or made optional?

## Handoff Contract
- Receiving agent is asked to: lay out the cost of each option across the file, the manifest, the cell digest, the docs and the design, and bring Eliott the decision before [00-open_question_factor_record_v0.md](00-open_question_factor_record_v0.md) fixes any field name.
- Receiving agent must NOT: rename anything, or change the cell digest, before Eliott decides.

## Context

### The two senses
| Sense | Where | What it names |
|:--|:--|:--|
| Skill checkout | `[treatment]` in the file, typed root `treatment {name, tag?, commit?}` in `comparable` and the cell digest (A:1179), `request.treatment` as a factor (A:290), README "the treatment under test (for example a skill)" | one git checkout given to the agent |
| Design of experiments | I7 "Arms differ only in declared treatment factors" (A:1592); A:244 per-run caps are "a treatment condition, the same for every arm" | any manipulated condition: model, effort, prompt, skill version |

### Why it matters
- **Eliott's point (2026-12-03).** Candler is not always used to compare skills. When it compares models with one fixed skill, the skill is not a treatment in any experimental sense, yet the file calls it one. The design-of-experiments sense is the stronger and better established one.
- **Every experiment must name a skill checkout today.** Without `[treatment]` and without a `request.treatment` factor, the file is refused (`ExecutionError::MissingField { field: "treatment" }`, execution.rs:1322-1328). So an experiment with no skill under test cannot be written at all.
- The redesign of the factor record will add field names that touch the treatment factor. Fixing the term first avoids a second rename.

## Option Landscape

### Option A — Keep "treatment" for the checkout
- Description: the design text stops using "treatment" in the design-of-experiments sense (I7 says "declared factors", A:244 says "a condition the same for every arm").
- Benefit: no change to the file, the manifest or the digest.
- Cost: the word keeps a meaning that misleads anyone with experimental-design training, and it is wrong whenever the checkout is not under test.
- Unknown: whether consumers (htn-creator-eval) already rely on the word in their own analyses.

### Option B — Rename the checkout, and keep "treatment" for the design sense
- Description: the root becomes a neutral name (for example the checkout, or the skill), and `request.treatment` is renamed with it.
- Benefit: the word means what experimenters expect, and the file stops implying that the checkout is always under test.
- Cost: changes the file keys, the manifest, and the cell digest key. The 240 golden runs and the parity digests would need migration or a version line.
- Unknown: whether the digest can keep the old key under a new surface name without becoming a second reading.

### Option C — Make the checkout optional, and keep the current names
- Description: an experiment may name no checkout. "treatment" stays, but it only exists when something is under test.
- Benefit: comparisons without a skill become possible, with no rename.
- Cost: the overload of the word remains, and every reader of the typed root must handle its absence.
- Unknown: what the run path mounts and records when there is no checkout.

## Comparison

| Option | Digest / golden impact | Breaking for consumers | Fixes the meaning | Enables no-skill experiments |
|:--|:--|:--|:--|:--|
| A | none | none | partly (design text only) | no |
| B | key rename, migration | yes | yes | no, unless combined with C |
| C | none for existing cells | no | no | yes |

*What this table does not settle:* B and C combine. Whether no-skill experiments are in scope at all is Eliott's call, against the README purpose paragraph.

## What Would Close This Question
[Decision]: Eliott picks A, B, C, or B+C, and says whether experiments without a skill under test are in scope.

## Next Step to Reduce Uncertainty
Count where the root key `treatment` reaches the cell digest, the golden fixtures and the consumer repositories, so the cost of B is known before Eliott decides.
