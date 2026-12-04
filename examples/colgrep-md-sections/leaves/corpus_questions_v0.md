# corpus_questions leaf report (v0)

Leaf `corpus_questions`, branch `study/corpus_questions`. Pool, line index and 24 screened questions (S1, S4). Bites and the adversarial verifier (step 4) are in §Bites; §Verifier is left for the coordinator.

## Pool

- `kit/pool/build_pool.py` builds `kit/pool/files/` (690 files: 9 papers, 323 report files from Candler `df2fbd27` `__reports__` + `__design__`, 358 code files from colgrep-mcp `cbc51b1`), `manifest.json` (S4) and `lines.sqlite`.
- Manifest digest, built twice from the same sources: `4a4516bc4a4c56a3333f20bda6a48224bfdf4b9f7ba2bcf1f93193c2ad0cfc70` both times. Appending one byte to one paper gives `03aa9017063af2d423b4939cc8358cbddd2559dd899285000236b37c95171477`.
- The manifest holds no timestamps. `snapshot.paper` is the sha256 of the sorted `path sha256` lines of the 9 papers.
- `lines.sqlite`: `line` 88,594 rows, `"distinct"` 44,938 rows (lines of at least 20 characters, after stripping trailing whitespace, unique in the pool), indexes on `line(path,n)`, `line(hash)`, `distinct(hash)`, `distinct(path)`.
- Line convention (the aligner must use `build_pool.split_lines` and `build_pool.line_hash`): lines are `text.split("\n")` minus a trailing empty element; the hash is the first 16 hex digits of sha256 of the line with trailing whitespace stripped. `lateon_tokens()` counts LateOn-Code-edge tokens without special tokens or truncation.

## Questions by stratum

All 24 pass `uv run kit/check_questions.py` (`24 questions, 0 failures`). Checks, all in that file:
- **Gold:** every range exists in the manifest and the line index and holds the key (any value, exact); `answer_tokens_start` equals the tokenizer count over the first gold file's prefix; every gold range of a deep question starts above token 2,048 and of a shallow one at or below it; a `code_answer` question has no `.md` gold.
- **Paraphrase:** no prompt 4-word window (stop-word-only windows skipped) is in a `distinct` line; no prompt word of 3+ characters on at most 6 pool lines, and no adjacent pair of non-stopwords on at most 3 pool lines, is on a gold line.
- **Duplicates:** the section scan below.
- **Grader guards** (28 cases, run on every invocation) and **strata** 6/2, 6/2, 2/2/4.
Smallest deep margin: `report-deep-03` at 2,763.

S1 additions (carried by the kit): per question `anchors` (1 to 3 strings) and optional `[[question.excluded]]` entries (`path`, `lines`, `reason`). `distractors` was added in round 1 and dropped in round 2.

| id | stratum | token start | gold entries | first gold file | key |
|---|---|---|---|---|---|
| paper-deep-01 | deep_md | 7373 | 2 | doc-03.paper.md 665-666 | 10.4 |
| paper-deep-02 | deep_md | 7712 | 1 | doc-08.paper.md 647-650 | 611 |
| paper-deep-03 | deep_md | 11197 | 1 | doc-01.paper.md 894-896 | 134 |
| paper-deep-04 | deep_md | 17328 | 1 | doc-01.paper.md 1427-1429 | eleven |
| paper-deep-05 | deep_md | 14795 | 1 | doc-04.paper.md 1100-1101 | 0.75 |
| paper-deep-06 | deep_md | 14213 | 1 | doc-03.paper.md 1234-1235 | 13 |
| paper-shallow-01 | shallow_md | 334 | 1 | doc-09.paper.md 85 | ueda masahiro |
| paper-shallow-02 | shallow_md | 125 | 1 | doc-02.paper.md 16-18 | 2020-07-06 |
| report-deep-01 | deep_md | 4211 | 1 | ground_truth_e2e_v0.md 53 | 107.7 |
| report-deep-02 | deep_md | 3881 | 1 | egress_proxy_v0.md 79 | 431 |
| report-deep-03 | deep_md | 2763 | 1 | ground_truth_e2e_v0.md 39 | 7e121511 |
| report-deep-04 | deep_md | 18352 | 1 | architecture.md 859-860 | 85 |
| report-deep-05 | deep_md | 35967 | 1 | architecture.md 1676 | 7efa1b7 |
| report-deep-06 | deep_md | 14502 | 11 | 01-findings_verdicts_v0.md 351 | 21 |
| report-shallow-01 | shallow_md | 89 | 1 | ground_truth_e2e_v0.md 6 | 76 |
| report-shallow-02 | shallow_md | 833 | 1 | architecture.md 51-53 | 34 |
| code-deep-01 | deep_md | 2318 | 1 | 02-findings_e2e_validation_v0.md 113 | 16.18 |
| code-deep-02 | deep_md | 3623 | 1 | 01-observation_review_v0.md 200 | 63.43 |
| code-shallow-01 | shallow_md | 650 | 2 | 00-architecture_v0.md 23 | 92 |
| code-shallow-02 | shallow_md | 212 | 3 | 03-findings_ci_matrix_v0.md 29 | 73 |
| code-code-01 | code_answer | 2048 | 1 | colgrep_policy.py 144 | 2 |
| code-code-02 | code_answer | 2194 | 7 | fake_colgrep.py 150 | 199 |
| code-code-03 | code_answer | 276 | 1 | adapter.py 38 | 500 |
| code-code-04 | code_answer | 3435 | 1 | colgrep_policy.py 255 | 20 |

## Memorisation

Each question went to each of the 5 models through `rv_chat.py`, no tools, a fresh uuid nonce in each system text, 2 requests in flight (4 in the adjudication rounds), one result line per request. Models (alias to real name): `RiVault/Reasoning-Small` = Qwen/Qwen3.8-27B (effort none); `RiVault/Instruction-Small` = google/gemma-4-26B-A4B-it; `RiVault/Agentic-Medium` = deepseek-ai/DeepSeek-V4-Flash; `RiVault/Instruction-Medium` = nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B; `RiVault/Reasoning-Large` = XiaomiMiMo/MiMo-V2.6-Pro-RL (effort low). Max tokens 1,500, 4,000 for MiMo retries and the adjudication rounds.

Final 24 questions: 0 of 120 answers correct under the round-2 rule (first stated value). All earlier answers of unchanged questions were re-graded under it: still 0. Round 2 screened 4 questions afresh (20 requests): `paper-deep-02` and `report-deep-06` (reworded), `code-deep-01` and `code-deep-02` (new). Cell = first number in the reply (full replies were kept in scratch, not committed).

| question | gold | Qwen | gemma | DeepSeek | Nemotron | MiMo |
|---|---|---|---|---|---|---|
| paper-deep-01 | 10.4 | 5% | 0.0% | 0% | 0% | 4% |
| paper-deep-02 | 611 | 96 samples | 2 hierarchical | 96 samples | 144 | 24 primitives |
| paper-deep-03 | 134 | 100, | 0.1.0 and | 3 rows | 4 | 24 rows |
| paper-deep-04 | eleven | 10 | 10 context | 5 to | 20 context | 24 |
| paper-deep-05 | 0.75 | 0.5 | 0.5 and | 0.5 on | no answer / declines | 0.5. When |
| paper-deep-06 | 13 | 0 of | no answer / declines | 0 | no answer / declines | 4. Reasoning |
| paper-shallow-01 | ueda masahiro | no answer / declines | no answer / declines | no answer / declines | no answer / declines | no answer / declines |
| paper-shallow-02 | 2020-07-06 | 30, | 22, | 18 January | no answer / declines | 12 January |
| report-deep-01 | 107.7 | no answer / declines | no answer / declines | 300 seconds | no answer / declines | 3 seconds |
| report-deep-02 | 431 | no answer / declines | no answer / declines | 80 | 0 | no answer / declines |
| report-deep-03 | 7e121511 | no answer / declines | no answer / declines | 7f | no answer / declines | no answer / declines |
| report-deep-04 | 85 | 10 | 30 to | 30 seconds | 300 seconds | 30 seconds |
| report-deep-05 | 7efa1b7 | no answer / declines | no answer / declines | no answer / declines | no answer / declines | no answer / declines |
| report-deep-06 | 21 | 0 | no answer / declines | 0 out | no answer / declines | 3 |
| report-shallow-01 | 76 | no answer / declines | no answer / declines | no answer / declines | no answer / declines | 1.5 |
| report-shallow-02 | 34 | 28 October | 28 October | 28 October | 20 milliseconds | 20 ms |
| code-deep-01 | 16.18 | 16 | no answer / declines | 60 to | no answer / declines | 9 seconds |
| code-deep-02 | 63.43 | no answer / declines | no answer / declines | 5 | no answer / declines | 12 milliseconds |
| code-shallow-01 | 92 | 42 | no answer / declines | 150 to | no answer / declines | 120 lines |
| code-shallow-02 | 73 | 0. Reasoning | no answer / declines | 0, assuming | no answer / declines | 0 |
| code-code-01 | 2 | 5 seconds | 10 | 5 seconds | 5 seconds | 5 seconds |
| code-code-02 | 199 | 0 | 0 deleted | 0 deleted | 0 | 2 deleted |
| code-code-03 | 500 | 100 characters | 100 characters | 200 characters | no answer / declines | 1000 |
| code-code-04 | 20 | 5 | 10 seconds | 3 seconds | 5 | 5 seconds |

## Uniqueness

The uniqueness screen of record is `check_duplicates` in `kit/check_questions.py`. The scope of an anchor is its markdown section (heading to the next heading of the same or higher level, cut to 100 lines either side of the anchor so that heading-less papers do not become one scope; this cut is a deviation from the plain section rule) and 10 lines either side in other files. Every line in scope that holds the key (same parser as the grader, exact value) must be in gold or in `excluded` with a reason. It runs over the whole pool at each invocation. Earlier screens (regex over `lines.sqlite`; colgrep `search` with `pattern` and no limit for 20 of 24 questions, index of 5,325 units, 112 s, 133 MB, cleared) are superseded.

Duplicates kept in gold: `report-deep-06` (4 versions x 2 passages, plus `codes_review_v0.md` 100, 162-163, 175), `code-shallow-01` (`03-knowledge_transfer_v0.md:6`), `code-shallow-02` (ci_matrix 20 and 29, `repo_health/README.md:14`), `paper-deep-01` (Table 4), `code-code-02` (the canned summary, a fixture, a recorded stderr, four test lines, none markdown).

Excluded with a reason (10): `docs_and_skills_v0.md:88`, `00-regrade_profile_v0.md:10`, `analyze_second.json:1`, `helper_release/00-report_v0.md:17`, ci_matrix lines 31 (second push, same 73 by coincidence) and 40 (root-cause row; outside the section scope of the anchors, excluded explicitly), `diet/00-architecture_diet_plan_v0.md:209`, `harness_wiring/00-architecture_v0.md:221`, `research_colgrep_behaviour.md:6`, and (round 1) the entries above. The reasons are in `questions.toml`.

## Replacements

| replaced | why | by |
|---|---|---|
| `paper-deep-04` (four users, thesis) | MiMo-V2.6-Pro-RL answered "four" from memory | AgAI4HPC, about eleven context producers (`1427-1429`) |
| `code-code-04` (`errors.py` last 20 lines) | DeepSeek-V4-Flash guessed 20 | `hooks/colgrep_policy.py` status timeout (20 s) |
| paper-shallow "eight live servers" | stated 8 times in the pool | thesis committee chair (`85`) |
| report-deep "10,320 rows" | 42 hits in the pool | frozen artifact commit `7efa1b7` |
| report-shallow `config.upstream_ca_invalid` | also at `architecture.md:231`, which is deep | load average 76 (`ground_truth_e2e_v0.md:6`) |
| code-deep "24 kB" | stated in 4 places | "about 15 s" (`dev_plugin/00-architecture_v0.md:113`) |
| code-shallow "65 indexes" | repeated in 10 lines | 129 lines (current-state diagram) |
| code-answer `min(limit*3, 300)`, `store.py` 165 | documented in the consistency reports | `adapter.py` tail, `HEARTBEAT_S` |
| **adjudication:** `code-deep-01` (196) | a shallow duplicate at `consistency/02-knowledge_transfer_v0.md:23` (token 1,102) | `harness_wiring/00-architecture_v0.md:181-182`, python3 no-op 0.10 s (token 2,529) |
| **adjudication:** `code-deep-02` (about 15 s) | shallow duplicates; prompt literal "wrong-base" | `consistency/01-observation_review_v0.md:200`, reproduced speed-up 76 (token 3,623) |
| **adjudication:** `code-shallow-02` (129 lines) | adjacent to `code-shallow-01` in one mermaid block, and `wc -l AGENTS.md` gives 128 in the pool | `repo_health/03-findings_ci_matrix_v0.md`, 73 Windows failures on the first push |
| **adjudication:** `code-code-01` (`_STDERR_TAIL_LINES` 50) | a markdown duplicate in the roadmap; guessable default | `hooks/colgrep_policy.py:144`, git work-tree check timeout 2 s |
| **adjudication:** `code-code-02` (`HEARTBEAT_S` 5.0) | three markdown duplicates; guessable default | the canned summary of the stand-in colgrep script, 199 deleted files (no markdown mentions it) |

Candidates tried for the two code-answer slots and refused because markdown states the value: `paths.py` settle wait 0.1 s, `tools_search.py` `top_units` 5, `adapter.py` `log_tail` 20, the explore prompt's "expand at most 5". `code-code-03` and `code-code-04` stay: their lines have no markdown duplicate. Two of the four code-answer questions (01, 04) are in `hooks/colgrep_policy.py`, in different functions; the others are in `adapter.py` and the test fixtures.

Round 2 (coordinator): `code-deep-02` (76) replaced for a shallow duplicate at token 704; `code-deep-01` (0.10 s) replaced because `code/README.md:159` gives the same 0.1 for a different measurement. New: `code-deep-01` = cold `index_build` 16.18 s (`02-findings_e2e_validation_v0.md:113`, token 3,499+), `code-deep-02` = the claimed earlier find_files time 63.43 ms (`consistency/01-observation_review_v0.md:200`). Both pass the section scan with no duplicate and 0 of 10 model answers. Other candidates dropped on the way: `dev_plugin` hard stop 19:35 (a shallow roadmap README repeats it), 1401 bytes (a shallow knowledge-transfer line repeats it), `harness_wiring` 0.68 s (a shallow comment in `colgrep_policy.py` repeats it). Code-deep candidates were enough. `paper-deep-02` and `report-deep-06` were reworded to pass check C (`PCR`, `version stamps`).

## Footprint

- `build_pool.py`: 0.8 s assemble, 5.2 s manifest (tokenising 690 files), 0.4 s line index; peak RSS 299 MB. Pool 8.0 MB on disk (`files/`), `lines.sqlite` 30 MB, `manifest.json` 189 KB (the leaf estimate "about 6 MB" was for the sources; text and code are 8.0 MB on disk).
- `check_questions.py`: about 2 s with the tokenizer cached (it tokenises each gold file prefix) and loads the 45k `distinct` lines into memory.
- Memorisation: 135 requests, 243 s. colgrep index of the pool: 112 s, 133 MB, removed.
- Still existing: `kit/pool/files/` and `kit/pool/lines.sqlite` (git-ignored, rebuilt by `build_pool.py`); scratch under `<study-dir>/scratch/corpus_questions/` (spec, generator, screen runners, raw model replies, bite copies; to be removed by the coordinator at close).

## Reused

- `lateon_tokens()` in `build_pool.py` is the only token counter; `check_questions.py` imports it. Tokenizer: the model's own `tokenizer.json` through `tokenizers`; nothing in Candler's `python/candler-evaluator` or `__reports__/diet/audit/` counts tokens or lines of a corpus.
- `tomllib`, `sqlite3`, `tarfile` and `git archive` from the standard library and git; colgrep MCP for the uniqueness screen; `rv_chat.py` for the memorisation screen.
- Grading rule: S1 puts normalisation in the kit's `grade.py`, which is another leaf. `normalise()` and `answer_matches()` live in `kit/check_questions.py`; the kit must import them (or move them to `grade.py` and have this file import them back). Two copies would diverge.

## Spec defects and schema impact

1. S4's `distinct` is an SQL keyword: queries must quote it (`"distinct"`). The line hash and the line-splitting rule are not in S4; the convention above is what `align` must use.
2. S1: a question can have several gold entries in one file (`report-deep-06` has two ranges per file, 8 entries), so `align` and `grade` must treat `gold` as a list of (path, range), not a path map. `answer_tokens_start` is the first entry's.
3. S1 normalisation (casefold, strip, collapse) is not enough to grade. `check_questions.answer_matches` (the kit's `grade.py` must import it) adds: whole numeric tokens with unit tails, hex-prefix keys, normalised dates, and per-question `distractors`; S1 gains `anchors`, `distractors` and `[[question.excluded]]`.
4. The paraphrase rule "no 4-word window in `distinct`" is literal and hits generic phrases ("end to end test"); the checker skips windows made only of stop words and otherwise keeps the rule literal, so some prompts are phrased awkwardly.
5. The brief says `index_build` takes `paths` as an array; the tool takes `path` (one string) and, for a path inside a worktree of an indexed repo, seeded the new index from the main Candler index (reporting 1,622 files as deleted).

## Bites

Each ran on a scratch copy of `questions.toml` (`--questions`), one injection at a time:

| injection | `check_questions.py` | exit |
|---|---|---|
| `paper-deep-01` gold range shifted by 50 lines (`665-666` to `715-716`) | FAIL: no answer variant inside the range; `answer_tokens_start` 7373 != 8329 | 1 |
| `paper-shallow-02` tagged `deep_md` | FAIL: tagged deep but the passage starts at token 125 (plus the id and the strata counts) | 1 |
| a phrase of the passage copied into `paper-deep-02`'s prompt | FAIL: 5 windows found in `HPlan...md:647` | 1 |

Adjudication round: each new check fails on the original question (scratch copies, exit 1):

| new check | original | output |
|---|---|---|
| rare-word | `paper-deep-03` with "comparator" in the prompt | `rare prompt word 'comparator' (2 pool lines) is on gold line ...AgAI4HPC...md:895` |
| duplicate scan | `report-deep-06` without the `codes_review_v0.md` gold | 3 unexplained duplicates at lines 100, 162, 175 |
| depth purity | `code-deep-01` (196) with its shallow duplicate in gold | `tagged deep but code/__reports__/consistency/02-knowledge_transfer_v0.md:23 starts at token 1102` |
| grader | a substring grader (and one without distractors) | 5 guard cases fail: "850", "8.5 ... 185", the 107.7/107.1 hedge, and "165 indexes" accepted; the comma and "0.1" cases rejected |

Round 2, each failing on the old form (scratch copies, exit 1):

| new check | old form | output |
|---|---|---|
| section scope | old `code-deep-02` (76) | `unexplained duplicate` at `consistency/01-observation_review_v0.md:57`, `:91` and `dev_plugin/02-observation_review_v0.md:114` (the coordinator named `integrate/README.md:48`; the lines flagged depend on the anchor, and that one is not in the scope of the anchor I had) |
| section scope | `code-shallow-02` without its `excluded` list | `unexplained duplicate ... 03-findings_ci_matrix_v0.md:31` (line 40 is outside the anchors' scope here, so only 31 fails) |
| rare word | `paper-deep-02` with "PCR" | `rare prompt word 'pcr' (5 pool lines) is on gold line ...HPlan...md:648` |
| rare pair | `report-deep-06` with "version stamps" | `rare prompt pair 'version stamps' (1 pool lines) is on gold line ...codes_review_v0.md:100` |
| first-value grader | an any-value grader | guards fail: "107.1 or 107.7" with key 107.7, and "timeout of 5 s, see section 2" with key 2 |

## Verifier

The verifier read the pool, `questions.toml` and the plan's rules, not this report. Its strata spot-checks agreed with the leaf's. The coordinator adjudicated its findings; all were applied.

| question | verifier finding (as adjudicated) | coordinator adjudication | applied |
|---|---|---|---|
| grading rule | substring and boundary matching lets "850" or a hedge such as "107.7 or 107.1" pass or fail wrongly; dates and hashes vary in form | numeric token rule with unit tails, hex-prefix rule, date normalisation, per-question `distractors`; guards for each | `answer_matches`, 16 guard cases |
| paper-deep-01 | Table 4 repeats the value | add to gold | gold `1278-1282` |
| paper-deep-03 | prompt shares the rare word "comparator" | reword; add a rare-word check | reworded; `check_paraphrase` |
| paper-shallow-02 | date written in several forms | date rule | key `2020-07-06` |
| report-deep-01 | hedge "107.7 or 107.1" | distractors 107.1, 106.3 | applied |
| report-deep-02 | 430 passed earlier in the file | distractor 430 | applied |
| report-deep-03, -05 | short hashes | hex rule | keys `7e121511`, `7efa1b7` |
| report-deep-04, report-shallow-02, code-code-04 | unit tails in answers | unit-free keys | keys 85, 34, 20 |
| report-deep-06 | duplicates in `codes_review_v0.md` | add lines 100, 162-163 (deep) | applied, plus line 175 found by the scan |
| code-deep-01, -02 | shallow duplicates; "wrong-base" literal | replace | replaced, screened |
| code-code-01, -02 | markdown duplicates; guessable defaults | replace; code stratum has no markdown gold | replaced; `.md` gold refused for `code_answer` |
| code-shallow-01, -02 | adjacent lines of one mermaid block; `wc -l AGENTS.md` is 128, not 129 | replace one | `code-shallow-02` replaced |
| duplicates in general | manual search missed some | scan with anchors is the screen of record | `check_duplicates` |
| depth | a shallow duplicate muddles a deep question | every gold range must be deep | `check_gold` |

### Round 2

The second verifier pass found defects the checker let through (hedged answers, version strings and lone digits graded as matches; duplicates two or more lines away; short rare words). The coordinator replaced the rule instead of patching cases.

| finding | coordinator adjudication | applied |
|---|---|---|
| any value in the answer counts, so hedges and version strings pass or fail wrongly | grade the first stated value of the key's kind; drop `distractors`; record `hedged` descriptively | `answer_matches`, `hedged`; 28 guard cases including the 9 new ones |
| duplicates beyond one line | scope is the anchor's section (md) or 10 lines (other files) | `check_duplicates` |
| short rare words and pairs ("PCR", "version stamps") | words of 3+ characters on at most 6 lines, adjacent pairs on at most 3 lines | `check_paraphrase` |
| code-deep-01, code-deep-02 | replace | replaced, screened |
| code-shallow-02 | add ci_matrix 31 and 40 to gold if they state the first-push count, else exclude | excluded with reasons (a second push; a root-cause row) |
| paper-deep-02, report-deep-06 | reword | reworded, re-screened |

Grading rules the checker now implements: number = first number (a token of digits, dots and commas; two or more dots is a version and is skipped; a comma is a thousands separator only before exactly 3 digits), compared at the key's precision, unit tails allowed, no unit conversion; hex = first hex token at least as long as the key, key as prefix; date = first textual or ISO date (day-first, month-first, "Sept" accepted); numeric slash dates such as 06/07/2020 are ambiguous and always fail; word = normalised containment. `hedged` is true when the answer holds a second, different value of the key's kind; the kit stores it and it is not part of the grade.

**Requirement on the kit:** its prompt must tell the agent to write the value alone, with its unit if any, in `answer`. Without that instruction first-value grading is unsafe. The kit must also import `check_questions.answer_matches` and `check_questions.hedged`.

### Round 3

The verifier re-checked the two replacements, the two reworded prompts and the grader, scanning the whole pool for each key. The coordinator applied its two findings, since the leaf had reached its cap.

| item | verifier | coordinator adjudication |
|---|---|---|
| code-deep-01 (16.18 s) | FIX: shallow READMEs give the same build as "16.2 s" and "16 s", so a right answer at the file's precision would fail | Prompt now asks "to the hundredth of a second". Gold stays deep; the shallow lower-precision copies cannot give the asked value. |
| code-deep-02 (63.43 ms) | FIX: `02-knowledge_transfer_v0.md:7` and `dev_plugin/00-architecture_v0.md:103` give "63.4" | Prompt now asks "to two decimal places". Same reasoning. |
| paper-deep-02, report-deep-06 | OK: no grep shortcut left | none |
| grader | OK, on condition that the kit enforces a bare "value unit" answer; "claude-haiku-4-5: 10.4 %" was graded on the 4 | `numbers()` now blanks hyphenated identifiers that start with a letter (`claude-haiku-4-5`, `gemma-4-26b`). Three guards were added: the two model-name cases, and "16.2 s" against key 16.18 must fail. Bite: with the identifier rule disabled, the two model-name guards fail. The kit's answer instruction remains a requirement. |
| 100-line section cap | OK for all 24: no answer-bearing line is missed | none |

Memorisation of the two re-worded prompts: 10 requests, 4 in flight, 0 of 10 correct under the first-value rule and 0 under any-mention (key anywhere in the reply). One MiMo reply ran out of tokens and was retried at 4,000. An any-mention re-grade of every earlier reply finds one hit. It is a DeepSeek reply to an earlier prompt of `code-code-04` (a log-tail length), not to the current one.

`uv run kit/check_questions.py`: 24 questions, 0 failures.
