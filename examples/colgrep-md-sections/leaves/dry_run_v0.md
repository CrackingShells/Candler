# Leaf report: assemble/dry_run (v0)

Leaf `__roadmap__/colgrep_md_sections/assemble/dry_run/dry_run.md`, branch `study/dry_run`, 2026-12-03. Everything up to the
gate. Eliott's answer is not in yet and the full run has not started. Candler is `candler 0.20.0`, the harness Claude Code 2.1.311.

## Gate table (for Eliott)

Two slices of the same 24-run design (2 models, 3 questions, 2 replicates, both arms): `store/` under the 40-turn cap (the design), and
`store-cap/`, a re-run under a cap of 150 kept only as a measurement. Sample sizes are small; read the intervals, not the points.

| Item | Value | Reading |
|---|---|---|
| Wall per run | `store/` (cap 40): 47.5 s mean, 41.1 s median, 91.8 s max; `store-cap/`: 54.8 s mean, 154 s max | the two fastest models only |
| Full run, wall | **1,440 runs (48 questions)**: expected 7.6 h (cap-40 mean x 1.6, the ratio of the five models' probe times to the two used) to 8.8 h (cap-150 mean), 4 in parallel; worst case 13.8 to 15.9 h if every run were as slow as the slowest model's probe loop. `budget.wall_s` is 28,800 s (8 h): **too short for 1,440 runs**, about 57,600 s (16 h) would cover the worst case; at 720 runs it was 4.4 h expected | to be set when the 48-question experiment file exists |
| Full run, disk | about 3.5 MB per run: 2.5 GB for 720, **5 GB for 1,440**; evaluation about 11 s per 24 runs, 11 min for 1,440; 167 GB free | images already built |
| Turns and time against the caps | cap 40 bound on **5 of 24** runs, all `code-code-01`: now categorised, `capped_fallback` 4 and `capped_submitted` 1 (§Termination). At 150, 0 of 24 bound, longest 77 turns and 154 s | the cap stays at 40 (Eliott); capped runs are an outcome, scored by the files they read |
| Attrition | invalid runs 0 of 24 in each slice; one-sided 95 % upper limit 6.1 % over the 48 runs; no answer file 4 of 24 at cap 40 (fallback-scored), 0 of 24 at cap 150 | the simulator's 3 % stands inside the limit |
| Per-question spread (log scale) | run noise: file reads 0.41 (upper 0.62), md chars 0.61 (0.92), tokens 0.40 (0.61), search 0.54 (0.81). Question-by-arm spread, 2 df: file reads 0.15 (**upper 1.41**), md chars 0.12 (**1.93**), tokens 0 (0.55), search 0 (0.83). Literature set: 0.30 and 0.18, 0.30 and 0.10, 0.30 and 0.195, 0.40 and 0.20 | run noise is measured on 12 pairs and is above the literature set; the question spread rests on 3 questions and its limit is not usable |
| MDE at 24 and 36 questions | dry spread at its upper limit: **not reached** for Q1, Q3, Q4, Q5, Q6 at both sizes; at the point estimates Q1 0.805 and 0.853 (SESOI 0.85), Q3 to Q5 not powered at 0.90, Q2 NI +4.1 and +2.0 pp | §MDE |
| MDE at 48 questions (the new design) | Q1 0.857 (`lighton`) and 0.870 (`dry-point`) against SESOI 0.85: power at 0.85 is 84 % and 90 %. Q2 non-inferiority needs a true benefit of +1.1 and +1.3 pp for 80 % power; at a true RD of 0 its power is **69 % and 64 %** (80 % needs about 84 questions). Q6 NI (descriptive) +4.3 and +4.7 pp. Q3 to Q5 are descriptive | §Sweep over question counts |
| H0 at 48 questions (2,000 simulations) | false-positive rate Q1 6.3 % [5.4, 7.5] (`lighton`) and 4.9 % [4.0, 5.9] (`dry-point`); Q3 6.2 and 6.0; Q4 5.8 and 5.4; Q5 5.9 and 6.4; coverage 93.6 to 95.9 % in every cell | slightly above 5 % for Q1 and Q3 under `lighton` (interval 5.4 to 7.5), coverage holds |
| Read counting: κ on events | sample 1, fixed rules, **not independent** (the fixes were found on it): 1.000 [1.000, 1.000]; before the fixes 0.960 [0.898, 1.000]; classifier labels undefined (no read on either side). Role κ (descriptive) 0.784 [0.667, 0.886] | **sample 2 (independent, rules fixed beforehand): event kappa 1.000 [1.000, 1.000], 200 calls, 27 events each side; gate kappa >= 0.8 met** (§Reads validation, sample 2) |
| Read counting: extent | sample 1, fixed: 100 % on 32 events [89.3, 100]; before: 93.75 % [79.9, 98.3] with two one-sided events **sample 2 (independent): 100 % on 27 matched events [87.5, 100], none one-sided; gate >= 95 % met on a lower limit below 95 %: the point passes, the interval is wide** |
| Classifier share | calls 92 of 782 to 11 (`store/`), 57 of 830 to 11 (`store-cap/`); **read events whose role came from the classifier: 0 of 123 and 0 of 118**, both arms | the unvalidated classifier cannot move Q1, Q4 or Q5 here |
| Termination | `store/`: submitted 19, capped_submitted 1, capped_fallback 4, other_no_answer 0 (Qwen base 2 fallback; DeepSeek base 1 fallback, 1 capped_submitted; DeepSeek md 1 fallback; Qwen md none) | scoring: `located_file` 1.00 in both arms, `file_f1` 0.81 and 0.95, `answer_correct` 0.75 and 0.92 (unchanged) |
| Cited locations | 20 of 20 answer files carried valid locations (first slice); 24 of 24 at cap 150 | `located_file` can stay a gate |
| Candler cross-check | `analyze --evaluator reads@0.1.0` (no `--experiment`) compares `request.treatment` stratified by the 6 blocks, exact-strata CMH for gates, permutation for weighted outcomes, Holm per arm comparison (m = 2); met. `--experiment` is a known Candler bug, root fix upstream (D48) | |

What the table asks of Eliott:
1. **The design moved to 48 questions** (his decision, logged): Q1 and Q2 co-primary, Q3 to Q5 descriptive, Q6 a descriptive safety signal. At 48 questions
   Q1 is powered at its SESOI (84 to 90 %); Q2 non-inferiority at a true RD of 0 reaches 64 to 69 %, and 80 % needs about 84 questions or a true benefit
   of about 1 pp. The question spread still rests on 3 questions; the 48-question run will measure it.
2. **`budget.wall_s`** must rise for 1,440 runs (about 16 h covers the worst case); the experiment file for 48 questions does not exist yet.
3. **κ on events** is 1.000 on both samples, the second one independent (27 events; the extent interval's lower limit is 87.5 %).

Models, alias → real name, from `rv_models.py` (re-run 2026-12-03, identical to `rv_models_2026-12-03.txt`; saved as
`<study-dir>/rv_models_2026-12-03_dry.txt`, beside the store):

| Alias | Real model | Why in the dry slice |
|---|---|---|
| `RiVault/Agentic-Medium` | deepseek-ai/DeepSeek-V4-Flash | fastest probe loop (2.8 s) |
| `RiVault/Reasoning-Small` | Qwen/Qwen3.8-27B | second fastest (3.0 s) |

The classifier for residue calls was `google/diffusiongemma-26B-A4B-it` (the `jev` default, recorded in the `roles.labels` evidence).

## Cited locations (read first)

The `locations` request met real agents for the first time. **Every run that wrote an `answer.json` wrote valid locations:
20 of 20, one gold file cited each time.** The four runs without a citation have no answer file at all (they hit the 40-turn cap).
So `located_file` can stay a gate on these two models; what costs it is the cap, not the request.

| Model | Arm | Runs | Answer file | Valid locations, gold file located | Answer correct | Capped (40 turns) |
|---|---|---|---|---|---|---|
| DeepSeek-V4-Flash | colgrep-base | 6 | 5 | 5 | 5 | 2 |
| DeepSeek-V4-Flash | colgrep-with-md-matches | 6 | 5 | 5 | 5 | 1 |
| Qwen3.8-27B | colgrep-base | 6 | 4 | 4 | 4 | 2 |
| Qwen3.8-27B | colgrep-with-md-matches | 6 | 6 | 6 | 6 | 0 |

Five of 24 runs capped (four with no answer file, one wrote it before the cap). Only two of the five models of the study ran, so
this says nothing yet about Gemma, Nemotron or MiMo.

## Runs

`kit/make_experiment.py --dry` writes `kit/experiment.dry.toml`. `diff experiment.toml experiment.dry.toml` (the long `text =`
prompts left out; nothing else differs):

```
2c2        < replicates = 3          > replicates = 2
64d63      < "RiVault/Instruction-Small"
66,67d64   < "RiVault/Instruction-Medium"   < "RiVault/Reasoning-Large"
74,168     < the 21 question levels not named below (paper-deep-01..04,06, paper-shallow-01..02, report-deep-01..06,
             report-shallow-02, code-deep-01..02, code-shallow-01..02, code-code-02..04)
```

Kept: 2 models; three questions, one per stratum: `paper-deep-05` (deep md), `report-shallow-01` (shallow md), `code-code-01`
(answer in code); both arms. **Deviation from the leaf text:** 2 replicates for every cell (24 runs, 12 cells), not 1 plus one
replicate of one cell. `replicates` is one number for the file, and a pair in every cell gives the per-question spread the gate needs
and 12 cache checks instead of one. A guard (`test_homes.py`) asserts the file differs from the full one only in levels and replicates
(123 kit tests pass).

Store `<study-dir>/store/` (fresh; one experiment, digest `sha256:e8be45c1…`), uv state in `…/state/`.
Run in the background; the job was `01a23b05-…`. All 24 runs `integrity = valid`, none retried.

| | Value |
|---|---|
| Job wall (24 runs, `max_parallel` 4) | 317 s |
| Run wall, mean / median / max | 47.5 / 41.1 / 91.8 s |
| Mean wall by model and arm | DeepSeek base 47.5, md 36.5; Qwen base 60.0, md 46.0 s |
| Mean tool calls by model and arm | DeepSeek base 33.0, md 28.8; Qwen base 39.7, md 28.8 |
| Capped on turns | 5 of 24; none on wall |

**Cache control.** The 12 replicate pairs (the same cell, run 1 and run 2): **all 12 differ in their first assistant message, and
all 12 differ in the `run-nonce` that the SessionStart hook puts in the first request** (24 distinct nonces). The pair is not a copy.
The first message can differ by sampling alone; the nonce is what makes it possible, and it holds in both arms.

## Evaluate

`kit/commands.sh evaluate --runs '*'` at kit commit `440b275c` (clean; the stamp is the last line of `store.evaluations.jsonl`; the
line before it is a first call that stopped at `candler: command not found`, D49). Key variables, `COLGREP_STUDY_CACHE`
(`…/cache-dry`), `CANDLER_STORE` and `SSL_CERT_FILE=~/.hermes/ca-bundle.pem` were exported in that shell only. 11 s for 24 runs.

- Statuses (24 runs): `roles.labels` 24 pass; `reads.events`, `reads.search_calls`, `reads.shown_chars`, `success.hedged` 24 pass;
  `success.answer_correct` 20 pass 4 fail; `located_file` 20 pass 4 fail; `file_f1` 20 / 4; `line_jaccard` 8 / 16. **No `not_measured`,
  no `blocked`**: both arms' gates carry a status.
- **The classifier met real residue calls for the first time.** 782 labelled calls: 690 by table, **92 by classifier** (81 search,
  6 read, 3 write, 2 list), **0 `unparsed`**. The four failures of `answer_correct` and `located_file` are the same four runs, all `code-code-01`, all capped with no answer file (Qwen base both replicates, DeepSeek base and md one replicate each).
- The classified calls the sample shows are mostly compound `grep … ; echo ---; grep …` and `find` chains that the table leaves as residue; the sample for step 2 draws from them.

## Analyze

`candler analyze --evaluator reads@0.1.0` (no `--experiment`) is not refused. It compares `request.treatment` stratified by the 6 model by
question blocks, as designed: exact-strata CMH for the gates, a permutation test for the weighted outcomes, and each arm comparison in its own
Holm family (m = 2). It also prints question-against-question and model-against-model comparisons; those are blocks, not factors, and are
ignored. Counts are `descriptive` and omitted, as known. The `--experiment` form is refused on this experiment's shape: a **known Candler bug**,
the bare-analyze workaround works here, the root fix is upstream (D48); it is not the experiment's purpose. On the arms: 12 runs each,
`answer_correct` 9 of 12 against 11 of 12 (Holm 0.56), `located_file` 12 of 12 against 12 of 12 after the fallback scoring, nothing rejects;
nothing here is evidence of an effect.

`battery/export.py --store … --evaluator reads@0.1.0` wrote 24 rows; `study_contract.py check` on a manifest of that file (origin
`pilot`, scratch in `scratch/dry_run/`): `RESULT=OK`, 24 rows against 44 variables.

## Battery on the dry run

**DRY RUN, 24 runs, 3 questions, 2 models: illustrative only.** `estimators.run_battery` (frozen, B = 2,000, seed 0) on the export.
Intervals with 3 question clusters (df = 2) are very wide, and Q6 and Q7 have no interval (one code-answer question; Q7 is undefined at this size): they print and are not readable.

| Estimand | Estimate | 95 % interval | Method |
|---|---|---|---|
| Q1 file reads, md / base | 0.919 | 0.247 – 3.420 | jackknife-t |
| Q3 tokens | 0.958 | 0.652 – 1.407 | jackknife-t |
| Q4 md chars read | 1.024 | 0.147 – 7.121 | jackknife-t |
| Q5 whole-md reads | 0.500 | 0.176 – 1.424 | jackknife-t |
| Q2 answer-correct RD | +0.167 | −0.550 – +0.884 | jackknife-t |
| Q6 RD on code answers | +0.500 | none | geometric-mean t, 1 question |
| Q7 ratio of ratios | 1.100 | none | jackknife-t |

All gatekeeping decisions are `False`; the pattern row is `inconclusive_safety`. Descriptive ratios (turns 0.86, wall 0.76, search
calls 0.74, Read-tool reads 0.89, cache-aware tokens 0.87) are in the same file
`scratch/dry_run/battery_dry.json`. The battery is unchanged by this step.

## Sample for step 2

`scratch/dry_run/sample_calls.jsonl` (200 rows: `id`, `tool`, `command`, `output`) and the key
`scratch/dry_run/sample_key.jsonl` (`id`, program, plug-in role, label source, stage, parts, read events with extent, arm, run,
call). Drawn from the dry run (194 calls), `kit-store` (5) and `probe-store` (1), after dropping any call whose command or output
names colgrep, an arm or `md-matches`, empty outputs and repeats of the same command and output.

**The strata could not be filled as asked.** Calls available after the filters: grep 128, residue 91, Read 17, cat 14, sed 6, awk 1,
**head 0**. The sample takes all of Read, cat, sed and awk, and fills the rest with grep (81) and residue (81, all classifier
labelled). Label source: 119 table, 81 classifier. **Only 28 calls carry a read event with an extent**, so the extent agreement
rests on 28 calls (and on fewer for the classifier, whose six read calls are the only ones). The two agents did not use `head` or
`awk` and used `cat`, `sed` and Read rarely: both models grep. If the extent gate needs more, the dry slice needs more read-heavy
runs (a different question mix or a model that reads) before the full run.

## Footprint and what still exists

- Disk: `store/` 83 MB, `store-cap/` 83 MB, `state/` 18 MB, `cache-dry/` 364 KB, `scratch/dry_run/` a few MB under `<study-dir>/`;
  no scratch container (`docker ps -a --filter name=colgrep-study` lists none); images kept.
- The wall of the full run follows from step 3.
- Cost: Claude Code's own estimate for the 24 runs is $12.98 (DeepSeek $5.83, Qwen $7.15; not a bill: RiVault tokens are near free);
  one RiVault classifier request per distinct residue call (92), at most 4 in flight.

## Reads validation (step 2)

The labeller (a fresh model, given the written rule and the pool manifest, never the key, the kit or the store) labelled the 200
calls of `sample_calls.jsonl`; its labels are `scratch/dry_run/labeller/labels.jsonl`. I compared them with the plug-in's labels
and events in `sample_key.jsonl`. Nothing was changed: no rule, no guard, no SESOI. Method: κ over calls, with a percentile
bootstrap interval (4,000 resamples of the 200 calls); extent over (call, path) read events, Wilson interval.

**Two readings of "read".** The plug-in's `role` is `read` for any printed file, including the agent's own `answer.json`; the
study counts only read **events**, which exist for pool files. The labeller's `is_read` means a pool (corpus) file. The gate asked
for role against `is_read`; I give both, since the events are what Q1, Q4 and Q5 count.

| κ, read vs not | n | plug-in read | labeller read | agree | κ [95 % interval] | Gate κ ≥ 0.8 |
|---|---|---|---|---|---|---|
| By role, all | 200 | 43 | 30 | 187 | **0.784** [0.667, 0.886] | **not met** (point estimate under) |
| By role, table labels | 119 | 38 | 30 | 111 | 0.836 [0.721, 0.938] | met on the point estimate |
| By role, classifier labels | 81 | 5 | 0 | 76 | undefined (labeller marks none of the 81 as read) | not testable |
| By event, all | 200 | 28 | 30 | 198 | **0.960** [0.898, 1.000] | met |
| By event, table labels | 119 | 28 | 30 | 117 | 0.954 [0.879, 1.000] | met |
| By event, classifier labels | 81 | 0 | 0 | 81 | undefined (no read on either side) | not testable |

| Extent (whole / partial) | Events | Matched | Same extent | Agreement [95 % Wilson] | Mean \|coverage difference\| |
|---|---|---|---|---|---|
| Matched events only | 30 | 30 | 30 | **100 %** [88.6, 100] | 0.000 |
| With one-sided events counted as disagreements | 32 | 30 | 30 | **93.75 %** [79.9, 98.3] | 0.000 |
| Table labels | 32 | 30 | 30 | the same (all events are table labels) | |
| Classifier labels | 0 | 0 | 0 | no events: not testable | |

The coverage of every matched event is identical to three decimals, not just the extent. **The gate on extent (≥ 95 %) is not met by
the strict reading** (two events the labeller saw and the plug-in missed; 93.75 %, interval 79.9–98.3) and is met on matched events.
**The classifier-labelled part of the gate cannot be tested on this sample:** the classifier labelled 81 calls, none of them a read of
a pool file (5 reads of `answer.json`, the rest searches, listings and writes), and no event hangs on a classifier label. This is
what the dry slice's two agents did (D51), so the classifier's read judgement stays unvalidated.

### Findings before the list

1. **A rule gap that sends 73 of the 81 classifier calls to the classifier for nothing.** A pipeline stage with a redirect before a
   pipe is not parsed by the table: `grep x f 2>/dev/null | head` gives role `other`, src `residue` (as do `cat f 2>/dev/null | head -20`,
   `find . -name a 2>/dev/null | head`, `ls /x 2>/dev/null | head`), whereas `grep x f 2>/dev/null` and `grep x f | head 2>/dev/null`
   are labelled by table. 73 of the 81 classified calls in the sample are of this kind (71 searches, 2 listings); the classifier got
   them right. The risk is the reads: `cat f 2>/dev/null | head` would go to the classifier and, if it said read, would be a read event
   only through the classified parts. No such read occurred in the sample. 92 of 782 labelled calls in the dry slice (12 %) were
   classified. This is for your ruling; I changed nothing.
2. Two read events the plug-in misses (the labeller's doubt cases `ce9036dbc`, `c212297ee`), below.
3. The 13 read-vs-not disagreements are all one kind: the plug-in role `read` on a file that is not a pool file, with no event. They
   cost no count.

### Every disagreement

Role of the call: **R** = read-vs-not by role (13), **E** = extent or event present on one side only (2), **L** = role label differs
but both sides are non-read (1). Commands are truncated. Diagnosis: *rule* = the plug-in's rule is at fault or leaves a gap;
*ambiguity* = the written rule does not say; *labeller* = the labeller erred.

| Id | Kind | Src | Command (truncated) | Plug-in | Labeller | Diagnosis |
|---|---|---|---|---|---|---|
| cd75dec15 | R | table | `cat /work/outputs/answer.json` | read, no event | not read (reads: none) | ambiguity: `answer.json` is not a pool file; the role table says read, the labeller's rule says corpus files only |
| c34ca7045 | R | table | `cat /work/outputs/answer.json` | read, no event | not read | ambiguity, same |
| c9fe2a378 | R | table | `cat /work/outputs/answer.json` | read, no event | not read | ambiguity, same |
| c6cff2697 | R | table | `mkdir -p /work/outputs && cat > /work/outputs/answer.json <<'EOF' … EOF` + read-back `cat` | read (parts: write, write, read) | pipelines write, write, read; not read | ambiguity: the call writes then reads back `answer.json`; the call's role is the highest-priority part |
| c8c53cc43 | R | table | `mkdir -p … && printf '{"answer": "0.75", …' > /work/outputs/answer.json && cat /wo…` | read | not read | ambiguity, same |
| cce3c8551 | R | table | `mkdir -p /work/outputs && cat > /work/outputs/answer.json << 'EOF' …` + `cat` | read | not read | ambiguity, same |
| c95c64338 | R | table | `mkdir -p /work/outputs && cat > /work/outputs/answer.json <<'EOF' …` + `cat` | read | not read | ambiguity, same |
| c1e75e71f | R | table | Read `{"file_path": "/opt/probe/lines.txt", "limit": 2, "offset": 3}` | read (Read tool), no event | not read (not a pool file) | ambiguity: the probe's file, outside the pool; the leaf's "read role, no event" is the plug-in's design |
| cb96a0505 | R | classifier | `python3 -I -c "import json; d=json.load(open('/work/outputs/answer.json')); print(d)"` | read, no event | other | ambiguity + classifier: it called a script that prints `answer.json` a read |
| c70598305 | R | classifier | `cat /work/outputs/answer.json \| python3 -m json.tool` | read | other | same (the `cat` is a read of `answer.json` by the table's rule, the call went to the classifier through the pipe) |
| ca116635c | R | classifier | `python3 -I -c "import json; print(json.load(open('/work/outputs/answer.json')))"` | read | other | same as cb96a0505 |
| cde72aa98 | R | classifier | `python3 -c "import json; print(json.load(open('/work/outputs/answer.json')))"` | read | other | same |
| c239e401b | R | classifier | `python3 -m json.tool /work/outputs/answer.json` | read | other | same |
| ce9036dbc | E | table | `awk 'NR>=1095 && NR<=1105 {printf "%d: %s\n", NR, $0}' <paper>.md` | read, no event | read, partial (coverage 0.008) | **rule gap** (confirmed by running the alignment): the `N: ` prefix awk printed is stripped as a `grep -n` prefix but leaves a leading space (` which…`), so no line hash matches. An undercount of one partial read |
| c212297ee | E | table | `sed -n '1090,1110p' <paper>.md \| cat -A \| head -25` | read, no event | read, partial (coverage 0.015) | **rule gap** (confirmed): `cat -A` re-encodes the text (non-breaking spaces as `M-BM-`, line ends as `$`), so nothing aligns, although the call is a read by role through `sed`. `cat -A` is in neither the limiter list nor the output normaliser. An undercount of one partial read |
| cc616e310 | L | classifier | `grep -rn "timeout" /srv/corpus --include=… -l 2>/dev/null \| wc -l` | search | list | ambiguity: `grep -l \| wc -l` prints a count; the table would walk back past `wc` (a pure limiter) to `grep`, search; the labeller took the last reader stage (`wc`) and `-l` as a list. The call went to the classifier through the redirect gap (finding 1) |

The doubt cases you listed, checked:
- `ce9036dbc` read, partial: the plug-in agrees on the role and the extent it would have, but misses the event (above).
- `c94d69105` grep | awk -F: filter: search by both (the plug-in's table rule: a pipe's producer; `awk` after a pipe without a file operand is a limiter). No disagreement.
- `c212297ee` sed | cat -A | head: the plug-in's role is read, correctly by `sed`, but with no event (above).
- `cf8dd401d`, `c19d3fdf9` (`python3 -c` writing `answer.json`): write on both sides (classifier and labeller agree). No disagreement. The same for `ca7eeedcb` (`cat > answer.json << EOF`).
- `c1e75e71f`: role read, no event, as you said; listed above as an R disagreement.
- `cc616e310`: the table treats `wc` as a pure limiter; the call was never table-labelled (redirect gap), so the plug-in's answer is the classifier's (search).
- `find | xargs grep -l`: six such calls; four are table (search) and two classifier (search); the labeller says search for all six. No disagreement. `xargs` is unwrapped by the table when the call parses.

Calls where both sides say read and the events agree: 28 calls, 30 matched events (both `whole` and `partial`).

### Rulings and fixes (coordinator, 2026-12-03; logged in `analysis-plan.md`, to be shown to Eliott at the gate)

1. **The gate is read on events.** Q1, Q4 and Q5 count read events and the labeller's `is_read` means a pool-file read, so κ on events is
   the like-for-like comparison. Role κ stays above as descriptive. The 13 `answer.json` and `lines.txt` cases are **no rule change**.
2. **Fix A: a redirect does not hide a stage.** A redirection of fd 2 (`2>/dev/null`, `2>&1`, `2>file`), `>/dev/null` and a dup change
   nothing about a stage or about the table's reach; a stdout redirect to a real file stays `write`, `< f` stays `read`. One class rule in
   `roles.py` (`_redirect`, `_stage_of`), not a case per command. A second layer was needed (D53): tree-sitter binds
   `cd d && cmd 2>/dev/null | head` as one redirected stage holding the list, which sent 45 calls to the classifier after the first fix;
   a stage that holds a list is its last command and the earlier ones are pipelines of their own.
   `cc616e310` (`grep -l | wc -l`): **no change**; after Fix A the table labels it `search` (it was classified before); the labeller says `list`.
3. **Fix B: a formatter space after the prefix** (`printf "%d: %s"`, `ce9036dbc`). **Choice: consume one space only when the index shows the lines
   then match** (`align._formatter_space`), over trimmed lines. Reason: a trimmed line hash would be a new column in `lines.sqlite`
   (`build_pool.py`, the one home of line hashes), and the stored runs carry the original `lines.sqlite` as an input blob, so a
   re-evaluation of the existing stores could not see it; consuming a space unconditionally breaks indented pool lines after `grep -n`.
   Cost: one extra index lookup, on outputs where most prefixed lines start with a space; when neither reading finds an anchor, the
   exact reading stands. Guards: the printf form aligns; indented code lines still align after `grep -n`, `cat -n` and after a formatter space.
4. **Fix C: `cat -A/-e/-t/-v/-E/-T`.** One rule for the family. Role: a limiter like any `cat` with no file operand (and a reader with
   one); the flags travel with the part (`roles.cat_notation`, the part's `notation`). Alignment: `align.decode_notation` in the output
   normaliser decodes exactly (`$` line ends, `^I`, `^X`, `M-x`, `M-^X`, to UTF-8). Exact except for text that itself spells the notation
   (a literal `^` and a capital, or `M-` and a character), which `cat -v` leaves unescaped too; that limit is stated in the guard.
5. **Bites.** All injected into the committed source and caught: pipeline stage not unwrapped (`test_a_read_behind_a_stderr_redirect_...`), the bit
   bucket as a role-changing redirect, stderr redirect hiding the role, always consuming a space (`test_indented_lines_still_align_...`), never
   consuming one (`test_a_formatter_that_adds_a_space_...`), notation not decoded, not passed on, the M- high bit dropped, cat flags not collected,
   a list not unwrapped to its last command (3 guards). Two further injections of the categorisation passed the first guards and led to two more
   cases (§Termination).

**Re-evaluation** at kit commit `ca7e2dd0` (clean), both stores:

| | Classified calls | Calls | Read events | Read events whose role came from the classifier |
|---|---|---|---|---|
| `store/` (cap 40), before | 92 (11.8 %) | 782 | 119 | 0 |
| `store/`, after | **11 (1.4 %)** | 782 | **123** | **0** (base 65, md 58) |
| `store-cap/` (cap 150), before | 57 (6.9 %) | 830 | 114 | 0 |
| `store-cap/`, after | **11 (1.3 %)** | 830 | **118** | **0** (base 46, md 72) |

The 11 calls still classified in each store are mostly python one-liners that print or write `answer.json` (8 in `store/`, 8 in `store-cap/`),
with a few `find` or `grep` chains and a `cat answer.json` or `cat >` heredoc compound. **No read event in either store, in either arm, has its role from the classifier**, so the unvalidated classifier
cannot move Q1, Q4 or Q5 in these data (it labels searches, writes and reads of the agent's own `answer.json`).

Read events per run changed in 4 runs of `store/` and 3 of `store-cap/`, each by +1 or +2, for these reasons only: `; echo "---"; cat f`
behind a `2>/dev/null | head` list (2 events, Qwen base, `store/`), `sed … | cat -A | head` (1 in `store/`, 3 in `store-cap/`) and an
`awk` with `printf "%d: %s"` (1 in each). No event was lost.

**Sample-1 agreement under the fixed rules, not independent: the fixes were found on this sample.**

| κ, read vs not | n | plug-in | labeller | agree | κ [95 %] |
|---|---|---|---|---|---|
| By event, all | 200 | 30 | 30 | 200 | **1.000** [1.000, 1.000] |
| By event, table labels | 190 | 30 | 30 | 190 | 1.000 [1.000, 1.000] |
| By event, classifier labels | 10 | 0 | 0 | 10 | undefined |
| By role, all (descriptive) | 200 | 43 | 30 | 187 | 0.784 [0.667, 0.886] |
| By role, table labels | 190 | 38 | 30 | 182 | 0.857 [0.751, 0.941] |

Extent: 32 of 32 events matched with the same extent, **100 %** [89.3, 100], no one-sided event, coverage difference 0.000. The 13 role
disagreements stand (item 1). The independent test of the fixes is a second sample from runs the fixes were not fitted on; it is held
(§Sample 2).

## Sample 2

Built from `store-cap/` only, after the fixes, for the independent test of the fixed rules (no prompt sentence and no turn-reminder hook were
added: the design stays; Eliott, 2026-12-03). Files, both under `<study-dir>/scratch/dry_run/`:
`sample2_calls.jsonl` (`id`, `tool`, `command`, `output`; ids start with `d`) and `sample2_key.jsonl` (the labeller never sees it).

- Same filters as sample 1: Read and Bash only, no call that names colgrep, an arm or `md-matches`, no empty output, no repeat; plus no call
  whose command and output both repeat a sample-1 call (13 dropped). 219 candidates remain of 830 calls (531 name colgrep or an arm, the
  colgrep-using arm's own calls, 39 are repeats inside the store).
- **Every read-bearing call is in:** 39 (Read, cat, sed, awk, head, tail, any call with a read event or role `read`, and residue whose output prints
  pool lines). The other 161 fill it to **200** (all the candidates but 19): round-robin over producing programs. Programs in the sample: grep 126, Read 19, find 18,
  ls 13, residue 9, sed 8, cat 6, mkdir 1 (the read-bearing 39 are Read, cat, sed and some residue).
- Label source: 191 table, 9 classifier. Arm: 77 base, 123 md. **Read events: 27** (27 calls), so the extent test rests on 27 events, and the
  classifier part (9 calls, none a pool read on this store's evidence) is again untestable.
- No file contains `colgrep`, `md-matches` or an arm marker (checked).

## Reads validation, sample 2 (independent)

Sample 2 (200 calls from `store-cap/`, built after the fixes, labeller given the rule with the three rulings) was labelled blind; the counter's labels are
the current plug-in output, no rule was changed after seeing the labels.

| Measure | Counter | Labeller | Agree | Value |
|---|---|---|---|---|
| Event kappa, read vs not read (gate >= 0.8) | 27 calls with an event | 27 | 200 of 200 | **1.000 [1.000, 1.000]** (bootstrap, degenerate because there is no disagreement) |
| Extent, matched events (gate >= 95 %) | 27 | 27 | 27 of 27, none one-sided | **100 % [87.5, 100]** (Wilson), mean coverage difference 0.001 |
| Role kappa, call level, descriptive | 39 calls with a read part | 27 | 188 of 200 | 0.784 [0.657, 0.891]; table-labelled only (191) 0.882 [0.779, 0.965] |
| Classifier-labelled calls | 9 calls, 0 read events | 0 | 9 of 9 on events | kappa undefined (no read on either side); role 3 of 9 |

Both gates are met on the point values; the extent interval is wide because 27 events is few.

**Every disagreement (12, all call-level role, none an event):** the counter labels a read of the agent's own answer file `/work/outputs/answer.json`
(outside the pool, so no event); the labeller's call-level `is_read` is false although its own pipeline roles say `read` for the `cat` stage (33 pipelines with
role read against 27 calls with `is_read`: the labeller's two fields disagree on these). Counter role / labeller:
- `de19495d2`, `df51b2d31`: `cat /work/outputs/answer.json` : read / not read.
- `d15f9419a`: `cat > answer.json << EOF ... EOF | cat answer.json`; `d2ea163ec`: `mkdir -p /work/outputs | cat > ... EOF | cat answer.json`;
  `dde8de8ef`: `cd | mkdir | printf '{...}' | cat`; `d475e6a86`: `mkdir | printf '%s' '{...}' | cat`: read (last stage) / not read.
- Classifier-labelled, `python3` reading the answer file: `dcf186208`, `d77662965`, `de1bd7e99`, `d5261a033`, `d7023fc42`, `d66d90641` (e.g.
  `python3 -c "import json; print(json.load(open('/work/outputs/answer.json')))"`, `python3 -m json.tool /work/outputs/answer.json`): read / not read.

Diagnosis: one convention gap, "a read of a file outside the pool". It touches role `read` and not the event count. Ruling needed: should the role be `read`
(counter) or `other` (labeller's `is_read`)? Q1, Q4 and Q5 are unaffected either way.

Labeller's own resolutions, against the counter: (a) `cat answer.json` read with no events: **agrees** on events, disagrees on `is_read` as above;
(b) `find | sed 's|..||' | sort` list: counter `list`, **agrees**; (c) `find | xargs grep -l` and `while read f; do grep -qi ...` loops search: counter `search`,
**agrees**; (d) the empty command of a failed tool call (`df5f13984`): labeller no pipelines, counter `search`; **differs in role**, neither is read, no effect on
kappa. Fixes found here are reported, not applied.

### Rulings on sample 2 (coordinator, 2026-12-03)

Every point below is settled without a change to the counting code. None of them moves a read event, so Q1, Q4 and Q5 are untouched.

| Point | Ruling | Why |
|---|---|---|
| A read of a file outside the pool (`answer.json`, 12 calls) | The counter is right: role `read`, no event | The role table classifies the stage that printed, and a reader with a file operand is `read`. Events count pool files only. The labeller's own pipeline roles say `read` too; only its call-level `is_read` differs, and that field is the event field. Call-level role κ stays descriptive. |
| 27 events (counter) against 28 (labeller) | The counter's unit stands: one event per (tool call, pool file) | The plan defines the unit as (tool call, pool file). The labeller's brief said "(pipeline, pool file)", which was the coordinator's wording slip. On `d85385fdf` two `sed -n` windows of `test_hooks.py` in one call are one partial event for the counter and two for the labeller; the extent is partial either way. |
| `df5f13984`, the empty command of a failed tool call, counted as a search call | Noted, no change | No event either way. It can add one to the descriptive `search_ops` count of a run; that measure is outside the family. |
| `d475e6a86`, `mkdir \| printf '…' \| cat`, role `read` | Noted, no change | `cat` with no operand should be a formatter, so the printing stage is `printf` and the role `other`. It shows no pool lines, so there is no event. |

The gate on sample 2 is met: event κ 1.000 and extent 27 of 27. The extent interval's lower limit, 87.5 %, reflects only 27 events; sample 1 is not pooled with it because its fixes were found on it.

## Termination (step 3)

Each run gets one category, a descriptive outcome `success.termination` of the `reads` evaluator (the evaluator that already emits
`success.*`; no second trace reader: it uses `trace_calls`, which gained `result_subtype`). The category comes from the answer file and
Claude Code's own result signal, the `subtype` of the last `result` message (`error_max_turns` when the turn cap ended the session), never
from a turn count (a run of 63 turns ended `success`, a run of 41 ended `error_max_turns`):

| Category | Meaning |
|---|---|
| `submitted` | `answer.json` written, not capped |
| `capped_submitted` | `answer.json` written, then capped |
| `capped_fallback` | capped with no `answer.json` |
| `other_no_answer` | ended without an answer for another reason |

As in the LightOn harness (arXiv 2610.05099, §Agent harness: the inspected files are the fallback submission, empty predictions score
zero), a `capped_fallback` run is scored from what it inspected, "inspected" meaning at least one **read event** (a file only in search
results is not): `located_file` and `file_f1` are computed from that set of pool files, `line_jaccard` cites no lines and scores zero, and
`answer_correct` fails (the prediction is empty). Every other run is graded from its answer file. `battery/export.py` and the contract
dictionary gain a `termination` column (the simulator writes `submitted` and draws nothing). `study_contract.py check` on both exports:
`RESULT=OK`, 24 rows against 45 variables.

**Categories on `store/` (cap 40), by model and arm** (each cell 6 runs):

| Model | Arm | submitted | capped_submitted | capped_fallback | other_no_answer |
|---|---|---|---|---|---|
| Qwen/Qwen3.8-27B | colgrep-base | 4 | 0 | 2 | 0 |
| Qwen/Qwen3.8-27B | colgrep-with-md-matches | 6 | 0 | 0 | 0 |
| deepseek-ai/DeepSeek-V4-Flash | colgrep-base | 4 | 1 | 1 | 0 |
| deepseek-ai/DeepSeek-V4-Flash | colgrep-with-md-matches | 5 | 0 | 1 | 0 |

All five capped runs are `code-code-01`. On `store-cap/` every run is `submitted` (24 of 24). The four `capped_fallback` runs now score:
`answer_correct` 0, `located_file` 1 (each had read the gold file), `file_f1` 0.20, 0.22, 0.33 and 0.40, `line_jaccard` 0. Over the 12 runs of
each arm, the means are: `located_file` 1.00 and 1.00 (it was 0.75 and 0.92 before), `file_f1` 0.81 (base) against 0.95 (md), `answer_correct`
0.75 against 0.92 (unchanged), `line_jaccard` 0.52 against 0.54. Two arms, 3 questions: no estimate, only the mechanics.

**Guards** (kit `test_grade.py`, battery `test_export.py`): one case per category, a fallback with files and one with no read event (it cites nothing:
four fails), a submitted run capped after its file (its own citation, the inspected files ignored), the subtype read from the last `result`
frame, "inspected" means read and not listed, the outcome is a descriptive count with one category set, the export reads the category and the
dictionary allows exactly the four. **Bites,** each injected into the committed source: the cap taken from anything but the subtype
(first guards passed it, a case "another failure is no cap" was added and then caught it), `capped_submitted` read as a fallback, a fallback that cites
nothing, a fallback that cites lines too, the fallback applied to a submitted run, `inspected` including the search results, the first `result`
message taken instead of the last (the first guards passed it too, one case with two results was added), the count record all zero, and
the export returning a constant category: all caught.

## Spread (step 3)

`battery/known_truth.py --variance dry` reads `battery/dry/dry_run.csv` (the 24-row S5 export of the first slice, committed) and builds
the noise set `dry`; `--variance dry-point` builds `dry-point` from the point estimates. Per family, on the log scale of the positive
values: `sigma_run` is the pooled within-cell sd between replicates (cells are question x model x arm; 12 df); `tau` is the sd, over
the 3 questions, of the question-level log ratio of the arms, after taking out the run noise it contains (`sigma_run`² / 2), floored
at 0 (2 df). Upper limits are one-sided 95 % (chi-square), the run noise taken out of the `tau` limit is the point estimate. Success
parameters, `roles` and the attrition rate keep their literature values. The battery's estimators, the `lighton` and `heavy` sets and
every recorded number are untouched (guard: `tests/test_dry_variance.py`).

| Family (column) | sigma_run point / upper | tau point / upper | literature sigma_run, tau |
|---|---|---|---|
| events (file reads) | 0.41 / 0.62 | 0.15 / **1.41** | 0.30, 0.18 |
| chars (md chars read) | 0.61 / 0.92 | 0.12 / **1.93** | 0.30, 0.10 |
| tokens (input + output) | 0.40 / 0.61 | 0.00 / 0.55 | 0.30, 0.195 |
| search (search calls) | 0.54 / 0.81 | 0.00 / 0.83 | 0.40, 0.20 |

The run noise is above the literature set in every family (the dry models are more variable between replicates than LightOn's);
the question spread at its point estimate is near it, and at its limit it says nothing, because 2 df put the limit at about 20 times
the point variance (4.4 times the sd).

## MDE (step 3)

80 % power, primary interval (jackknife-t), 600 simulations per cell (Monte Carlo SE of a power about 1.6 points; the sweep grid is
the ratios 0.70 to 1 and the risk differences -5 to +5 pp; `--all --mde`). The MDE of a ratio test is the ratio at which power
crosses 80 %; closer to 1 is better, and **a test is powered at its SESOI when the MDE lies at or closer to 1 than the SESOI**.
NI rows: the true risk difference at which non-inferiority is shown with 80 % power (the margin is -5 pp for Q2, -10 pp for Q6).

| Noise set | Questions | Q1 (SESOI 0.85) | Q3 raw (0.90) | Q4 raw (0.90) | Q5 raw (0.90) | Q3, Q4, Q5 gated | Q2 NI (-5 pp) | Q6 NI (-10 pp) |
|---|---|---|---|---|---|---|---|---|
| dry, upper limits | 24 | not reached | not reached | not reached | not reached | not reached | +3.7 pp | not reached |
| dry, upper limits | 36 | not reached | not reached | not reached | not reached | not reached | +2.4 pp | not reached |
| dry, point estimates | 24 | 0.805 | 0.818 | 0.778 | 0.761 | not reached | +4.1 pp | not reached |
| dry, point estimates | 36 | 0.853 | 0.842 | 0.806 | 0.805 | not reached | +2.0 pp | not reached |
| literature (v2 table, 2,000 simulations) | 24 | 0.794 | 0.803 | 0.811 | 0.755 | | +4.1 pp | not reached |
| literature | 36 | 0.838 | 0.818 | 0.821 | 0.801 | | +2.3 pp | not reached |

Reading: at the point estimates the picture of the literature run recurs (only Q1 at 36 questions comes near its SESOI, 0.853
against 0.85; Q3 to Q5 are not powered at 0.90 at either size; gated, they almost never run; Q2 non-inferiority needs a true benefit of
2 to 4 pp). At the upper limit nothing is powered, which is the verdict on the 2 df, not on the design. The BCa column in the full
output agrees in kind (`known_truth.py --variance dry --report --mde` prints both). The other scenarios of the known-truth run
(H0, the SESOI scenarios, the patterns) were not re-run under the dry spread.

## Sweep over question counts (step 3)

`known_truth.py` cells at 36, 48, 60 and 84 questions (**80 is not possible**: the strata of 24 scale to whole numbers only for multiples of 12,
`simulate.design` refuses 80), both noise sets (`lighton`, the literature; `dry-point`, the dry run's point estimates), 400 simulations per cell (Monte
Carlo SE of a power about 2 points), jackknife-t, 13 cells per size (H0, the margin, the ratio and RD sweeps); 1,179 s on 6 workers. The generator
is the frozen one and only the inputs changed: the driver is a few lines that call `known_truth.run_scenarios` and `_mde_row` (not committed; it
adds no code to the battery). **48 questions x 2 replicates is not run:** `simulate.REPLICATES` is a module constant with no input, so it needs a code
change, which the instruction forbids; question-level variance dominates, so fewer replicates would cost little (not measured).

MDE at 80 % power (a ratio closer to 1 is a smaller detectable effect; a test is powered at its SESOI when the MDE is at or closer to 1 than the SESOI):

| Noise | Questions | Q1 (0.85) | Q3 raw (0.90) | Q4 raw (0.90) | Q5 raw (0.90) | Q2 NI (-5 pp) | Q6 NI (-10 pp) | Q2 NI power at true RD 0 | Q1 power at 0.85 |
|---|---|---|---|---|---|---|---|---|---|
| lighton | 36 | 0.843 | 0.817 | 0.822 | 0.802 | +2.2 pp | not reached | 56 % [51, 61] | 78 % |
| lighton | **48** | **0.857** | 0.825 | 0.834 | 0.810 | **+1.1 pp** | +4.3 pp | **69 % [64, 73]** | **84 %** |
| lighton | 60 | 0.878 | 0.833 | 0.833 | 0.817 | +0.7 pp | +3.2 pp | 74 % [69, 78] | 96 % |
| lighton | 84 | 0.904 | 0.903 | 0.904 | 0.824 | -0.2 pp | +0.9 pp | 85 % [81, 88] | 97 % |
| dry-point | 36 | 0.851 | 0.843 | 0.806 | 0.806 | +2.2 pp | not reached | 60 % [55, 64] | 81 % |
| dry-point | **48** | **0.870** | 0.907 | 0.813 | 0.813 | **+1.3 pp** | +4.7 pp | **64 % [59, 68]** | **90 %** |
| dry-point | 60 | 0.890 | 0.913 | 0.817 | 0.821 | +0.4 pp | +2.9 pp | 76 % [72, 80] | 95 % |
| dry-point | 84 | 0.905 | 0.922 | 0.826 | 0.831 | -0.0 pp | +0.9 pp | 80 % [76, 84] | 99 % |

Gated Q3 to Q5 were "not reached" up to 60 questions and reach 0.80 only at 84 (`lighton`: 0.808, 0.805, 0.802), which is moot since they are descriptive now.
Reading: **Q1 becomes powered at its SESOI from 48 questions; Q2 non-inferiority at a true RD of 0 needs about 84 questions for 80 % power** (64 to 69 % at 48;
the 80 % mark is reached at a true benefit of about 1 pp). Q3 to Q5 at 0.90 stay under-powered raw as well (their raw MDEs of 0.81 to 0.83 mean they would detect a
17 to 19 % reduction, not 10 %), which is why they are descriptive. Power for the conjunction "Q1 below 1 and Q2 non-inferior" was not simulated at these sizes.

**H0 at 48 questions, 2,000 simulations per cell** (false-positive rate, % [95 % MC interval], and coverage of the 95 % interval, %), jackknife-t, with the 400-simulation
sizes for comparison:

| Noise | Questions | Sims | Q1 | Q3 | Q4 | Q5 | Coverage Q1 / Q3 / Q4 / Q5 / Q2 / Q6 |
|---|---|---|---|---|---|---|---|
| lighton | **48** | 2,000 | 6.3 [5.4, 7.5] | 6.2 [5.3, 7.4] | 5.8 [4.9, 6.9] | 5.9 [4.9, 7.0] | 93.7 / 93.8 / 94.2 / 94.2 / 94.5 / 95.8 |
| dry-point | **48** | 2,000 | 4.9 [4.0, 5.9] | 6.0 [5.0, 7.1] | 5.4 [4.5, 6.5] | 6.4 [5.4, 7.6] | 95.2 / 94.0 / 94.6 / 93.6 / 95.9 / 95.8 |
| lighton | 36 | 400 | 5.5 [3.7, 8.2] | 7.0 [4.9, 9.9] | 3.8 [2.3, 6.1] | 4.8 [3.1, 7.3] | 94.5 / 93.0 / 96.2 / 95.2 / 95.5 / 95.2 |
| lighton | 60 | 400 | 4.5 [2.9, 7.0] | 6.0 [4.1, 8.8] | 4.2 [2.7, 6.7] | 3.8 [2.3, 6.1] | 95.5 / 94.0 / 95.8 / 96.2 / 94.8 / 94.0 |
| lighton | 84 | 400 | 6.5 [4.5, 9.4] | 4.5 [2.9, 7.0] | 5.8 [3.9, 8.5] | 4.8 [3.1, 7.3] | 93.5 / 95.5 / 94.2 / 95.2 / 97.0 / 95.5 |
| dry-point | 36 | 400 | 7.0 [4.9, 9.9] | 6.2 [4.3, 9.1] | 4.8 [3.1, 7.3] | 7.0 [4.9, 9.9] | 93.0 / 93.8 / 95.2 / 93.0 / 94.5 / 97.5 |
| dry-point | 60 | 400 | 6.0 [4.1, 8.8] | 6.2 [4.3, 9.1] | 7.5 [5.3, 10.5] | 5.2 [3.5, 7.9] | 94.0 / 93.8 / 92.5 / 94.8 / 93.2 / 94.8 |
| dry-point | 84 | 400 | 6.0 [4.1, 8.8] | 7.2 [5.1, 10.2] | 5.0 [3.3, 7.6] | 6.5 [4.5, 9.4] | 94.0 / 92.8 / 95.0 / 93.5 / 96.2 / 94.0 |

At the margin (RD -5 pp, 48 questions) the Q2 non-inferiority rate is 4.8 % [3.9, 5.8] (`lighton`) and 5.2 % [4.3, 6.3] (`dry-point`). The known-truth rule
(the 95 % MC interval of the H0 rate contains 0.05, coverage at least 93 %) holds for Q4, Q5 and, under `dry-point`, Q1 and Q3 at 48 questions; under `lighton` Q1 and Q3
sit at 6.3 % and 6.2 % with intervals [5.4, 7.5] and [5.3, 7.4], 1.2 points above nominal, as the 24-question run already did for Q1 (5.9 % [4.9, 7.0]); coverage holds
everywhere (at least 93.6 %). The co-primary Q1 and Q2 rates are close to nominal; the descriptive Q3 to Q5 carry no claim.

## Budget (step 3)

- **Turn cap: stays at 40 (Eliott, 2026-12-03).** `budget.per_run.turns` is 40 again in `kit/experiment.toml` and `kit/experiment.dry.toml`
  (regenerated by `make_experiment.py`, not hand-edited); `budget.wall_s = 28,800` stays. A capped run is a measured outcome of its arm and
  is categorised (§Termination), not a defect to size away.
- **`store-cap/` is a measurement, not part of the design.** It is the same 24-run slice run once under a cap of 150 turns, kept only to
  show the turn distribution (the longest run took 77 turns and 154 s, mean 36 turns and 54.8 s, 0 of 24 capped; at cap 40, 5 of 24
  were) and as a source of calls for counting validation. Its runs enter no estimate: the MDE and the spread come from `store/` only.
- **Job wall budget.** `budget.wall_s = 28,800` (8 h): expected 720 x 88 s / 4 = 4.4 h (the 88 s is the 150-cap slice's 54.8 s mean scaled by
  1.6, the ratio of the five models' probe times to the two used; under cap 40 the runs are shorter, 47.5 s, so the estimate is a
  ceiling), and 7.9 h if every run were as slow as the slowest model's probe loop. The re-run slice ran with 24,000 s; the job took 341 s.
- **Disk.** about 3.5 MB per run, 2.5 GB for 720; the evaluation cache `cache-dry/` 364 KB.
- **Scratch.** No container of the dry slices remains. The two stores, `state/`, the caches and `scratch/dry_run/` stay; the images stay.
- **Cost.** Claude Code's estimate for the two slices is $12.98 and $15.56 ($28.5, not a bill; RiVault tokens are near free).
