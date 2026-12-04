# Gap analysis: the colgrep markdown-sections study needs 48 questions, not 24

2026-12-03. Source of roadmap amendment A1 (`assemble/dry_run/questions_48.md`). Decided by Eliott on
2026-12-03 at the dry-run gate.

## Problem statement

Q1 is the primary read-count estimand, with a SESOI of 0.85. With 24 questions it is not powered at
that SESOI. The dry run and the literature-based known-truth run agree on this. Questions are the
units of the study, so more questions are the lever. Replicates help less.

## Evidence

MDE at 80 % power, from the dry-run leaf (`leaves/dry_run_v0.md` §MDE; jackknife-t, frozen
battery):

| Noise set | Questions | Q1 MDE | Q2 NI: true RD needed |
|---|---|---|---|
| literature | 24 | 0.794 | +4.1 pp |
| literature | 36 | 0.838 | +2.3 pp |
| dry point estimates | 24 | 0.805 | +4.1 pp |
| dry point estimates | 36 | 0.853 | +2.0 pp |

The MDE was scaled as 1/√questions on the log scale. On that scaling, Q1 reaches 0.85 at about
35–48 questions. Q3–Q5 would need about 90–170 questions at their SESOI of 0.90, which is more than
this pool and budget can carry.

The dry-run leaf's sweep at 36, 48, 60 and 80 questions, with H0 at 48, replaces these
extrapolations once it is committed.

## Root cause

The plan sized n from the budget and reported the MDE. It left the 24 → 36 lever to the dry-run
gate. The dry run's own spread between questions rests on 3 questions (2 degrees of freedom), so
it cannot narrow the planning value. The literature value stands.

## Decisions (Eliott, 2026-12-03)

- 48 questions, which doubles each stratum: paper 12 deep / 4 shallow, report 12 / 4, code
  4 deep / 4 shallow / 8 code-answer. 5 models × 3 replicates × 2 arms gives 1,440 runs.
- Q1 and Q2 are the co-primary claim. Q3–Q5 are descriptive, with estimates and intervals but no
  claim. Q6 stays a descriptive safety signal (8 code-answer questions).
- The 40-turn cap stays. Capped runs are scored as in LightOn's paper: the files the agent inspected
  are its fallback submission, and an empty answer scores zero.
- No prompt sentence steering agents to colgrep, and no turn-reminder hook. The experiment first
  establishes a baseline under the hooks as LightOn ran them.

## Impact

- Scope: 24 new questions, through the same inclusion rules, screens and adversarial verification
  as the first 24. The existing 24 are unchanged.
- Dependencies: `full/` waits for this leaf as well as for `dry_run`. The kit's experiment files and
  the battery's strata follow `kit/questions.toml`.
- Risk: the deep strata may run short of candidate passages. That is reported, never solved by
  relaxing the 2,048-token threshold. The full run is about 9 h expected, and about 16 h if every
  model is as slow as the slowest one, so it may take two nights.
