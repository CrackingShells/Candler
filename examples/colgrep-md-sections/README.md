# colgrep markdown sections

This study asks whether indexing markdown by heading section helps or hurts Claude Code agents that
use colgrep. It compares two builds:
- **`colgrep-base`:** stock 1.8.5, lightonai/next-plaid c6c091d;
- **`colgrep-with-md-matches`:** fork `1.8.5+cs.1`, CrackingShells/next-plaid
  `install/markdown-sections` 7f1e855.

It runs them across 5 RiVault models and 48 questions (24 until amendment A1), with Candler measuring the runs. It also
records how Candler held up in use.

This folder is the public copy of the study's working directory, which lived at
`__reports__/colgrep-md-sections/` on a local branch; the reports still name paths as they were
there. Its roadmap, `__roadmap__/colgrep_md_sections/`, is not included. Local paths and the model
endpoint are replaced by placeholders such as `<study-dir>` and `<llm-endpoint>`, and the paper files of
the document pool by `doc-NN.paper.md`. The per-run table of the full run is
[`battery/full/full_run.csv`](battery/full/full_run.csv); the Candler stores with the raw traces
(4.9 GB) are archived outside the repository.

## Documents

### Round 00
- [`00-architecture_v0.md`](00-architecture_v0.md) (superseded by v1). It fixes what is reused,
  one home per piece, the interfaces S1–S5, the efficiency choices, what stays study-local, and
  five adjustments that Candler's surface forces (A1–A5).

### Round 01
- [`01-architecture_v1.md`](01-architecture_v1.md) (superseded by v2). It applies the verifier's review:
  the battery reads `inspect`, not `show`. It adds A6–A8 (the uv environment, evaluator inputs and
  metadata, the classifier cache) and gives the role labels one home.

### Round 02
- [`02-architecture_v2.md`](02-architecture_v2.md) (latest). It writes the L1 leaves' answers into
  the schemas: where Candler really puts call inputs, output, metadata, inputs and the arm (A2, A6,
  A7, S5), the S1 v2 grading rule, the kit requirements K1–K4 (cache hook, index copy, answer
  prompt, model record) and the rule that chooses the battery interval.

### Round 03
- [`03-gap_more_questions_v0.md`](03-gap_more_questions_v0.md) (latest). The gap analysis behind
  amendment A1: why Q1 needs 48 questions, and Eliott's decisions at the dry-run gate (Q1 and Q2
  co-primary, Q3–Q5 descriptive, the 40-turn cap with LightOn's fallback scoring, no steering
  sentence or hook).

### Round 04
- [`04-findings_v0.md`](04-findings_v0.md) (superseded by v1). Findings of the 1,440-run full run: pattern
  `success_benefit`, modifier `mechanism_unexplained`. File reads equivalent (0.958), answers correct
  +2.6 pp (superior), whole-md reads 0.786; the success gain comes from fewer runs capped at 40 turns.
- [`04-findings_dogfooding_v0.md`](04-findings_dogfooding_v0.md) (latest). Candler in use: D1–D59
  grouped by kind with a proposed change each; no entry blocked the study.

### Round 05
- [`05-findings_v1.md`](05-findings_v1.md) (latest). Corrects v0's "no hook": colgrep's own
  `--install-claude-code` hooks ran in both arms; no steering sentence or extra hook. No number changes.

### Living documents
- [`analysis-plan.md`](analysis-plan.md). The statistical design and its evolution log. The
  SESOIs were agreed on 2026-12-03.
- [`dogfood-log.md`](dogfood-log.md). Frictions with Candler, appended by every leaf.

## Status
- **2026-12-03.** The plan was approved and the architecture report written, then reviewed and
  revised to v1. The L1 leaves are authored.
- **2026-12-03, later.** All five L1 leaves are merged. Architecture v2 records what they changed.
  The kit moved under this directory. The battery's interval gate is not met by any candidate
  (jackknife-t is the best, at 5.9–6.6 % under H0); it goes to Eliott at the dry-run gate. The L2
  experiment kit has started. No study run has happened yet.
- **2026-12-03, at the dry-run gate.** The dry run's first pass is done. Eliott chose 48 questions
  (amendment A1, leaf `assemble/dry_run/questions_48`), so the full run is 1,440 runs. Q1 and Q2 are
  co-primary and Q3–Q5 descriptive. The 40-turn cap stays, and capped runs are scored as LightOn did.
  Bare `candler analyze` compares the arms in this experiment; `--experiment` is a known bug. The dry
  run is applying these decisions and an independent read-count sample. The full run waits for both
  leaves and for Eliott's yes.
- **2026-12-04.** The full run is done: 1,440 runs in 6 h 43 m, evaluated, analysed and cross-checked
  against Candler's own `analyze`. Round 04 reports the findings and Candler's use. Nothing is pushed;
  the store is kept until Eliott has read the reports.
- **2026-12-04, later.** Eliott approved the upstream PR body and the paper (`upstream/`). Round 05
  corrects the hook wording of the findings. The study data are archived; nothing is pushed.
