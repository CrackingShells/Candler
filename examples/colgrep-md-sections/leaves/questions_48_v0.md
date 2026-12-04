# questions_48 leaf report (v0), Step 1

Leaf `assemble/dry_run/questions_48`, branch `study/questions_48`. Step 1 only: 24 screened questions added to `kit/questions.toml` (now 48), `check_strata()` extended, one new check. Steps 2 (experiment files) and 3 (bites on the whole file, verifier) are not done.

## Questions by stratum

New strata after this step: paper 12 deep / 4 shallow, report 12 / 4, code 4 deep / 4 shallow / 8 code-answer. All reached; no stratum is short. `uv run kit/check_questions.py`: 48 questions, 0 failures. Smallest new deep margin: `report-deep-08` at 2,621 tokens.

The first 24 are untouched: `git diff` of `questions.toml` is 349 additions, 0 deletions. Pool manifest sha256 before and after: `4a4516bc4a4c56a3333f20bda6a48224bfdf4b9f7ba2bcf1f93193c2ad0cfc70` both times (the pool was not rebuilt).

Added to `check_questions.py`: the `STRATA` counts, and `check_overlap()`: no gold range of one question overlaps a gold range of another (versioned duplicates of one answer stay in one question). It passes on all 48.

2026 material first: the three 2026 papers (AgAI4HPC, LM4Plan, HPlan) and Adams 2025 gave 4 paper-deep questions (HPlan gave none: its numbers sit in tables or beside the first leaf's passage at lines 647-651); all report and code material is 2026. Candidates were mined by rarity: a number or hex id that occurs on exactly one pool line (`lines.sqlite`, whole pool) cannot have a duplicate, so uniqueness holds by construction for 18 of 24 keys.

| id | stratum | token start | gold entries | first gold file and lines | key |
|---|---|---|---|---|---|
| paper-deep-07 | deep_md | 18963 | 1 | doc-01.paper.md 1631-1637 | 3.12 |
| paper-deep-08 | deep_md | 7725 | 1 | doc-01.paper.md 519-520 | 9.6 |
| paper-deep-09 | deep_md | 8578 | 1 | doc-06.paper.md 539-541 | 1.4 |
| paper-deep-10 | deep_md | 15354 | 1 | doc-03.paper.md 1382 | 884 |
| paper-deep-11 | deep_md | 27434 | 1 | doc-09.paper.md 1404-1405 | 12357 |
| paper-deep-12 | deep_md | 69514 | 1 | doc-09.paper.md 2717-2719 | 19000 |
| paper-shallow-03 | shallow_md | 2008 | 1 | doc-07.paper.md 125 | 2024-07-17 |
| paper-shallow-04 | shallow_md | 116 | 1 | doc-09.paper.md 20 | 96344 |
| report-deep-07 | deep_md | 2621 | 1 | 05-findings_dogfooding_pass_v0.md 73 | 13578 |
| report-deep-08 | deep_md | 3235 | 1 | 00-report_v0.md 98 | 11.803 |
| report-deep-09 | deep_md | 4876 | 1 | opencode_facts_v0.md 93 | 9408 |
| report-deep-10 | deep_md | 5408 | 1 | 00-architecture_diet_plan_v0.md 222 | 3300 |
| report-deep-11 | deep_md | 4234 | 1 | opencode_settings_v0.md 86 | d30f830 |
| report-deep-12 | deep_md | 3193 | 1 | 03-knowledge_transfer_build_v0.md 131 | 8872d38a |
| report-shallow-03 | shallow_md | 17 | 1 | opencode_facts_v0.md 3 | 120326654 |
| report-shallow-04 | shallow_md | 1704 | 1 | helper_context_v0.md 70 | 31995 |
| code-deep-03 | deep_md | 4715 | 1 | 02-observation_code_review_v0.md 179 | 2.15 |
| code-deep-04 | deep_md | 3426 | 1 | 02-observation_review_v0.md 183 | 0.1138 |
| code-shallow-03 | shallow_md | 584 | 1 | 04-findings_dump_only_signature_v0.md 46-47 | 8f9490f |
| code-shallow-04 | shallow_md | 212 | 1 | 00-knowledge_transfer_v0.md 13 | 2.13 |
| code-code-05 | code_answer | 176 | 2 | worktree-remove.json 10 | 90 |
| code-code-06 | code_answer | 3698 | 3 | test_tools_search.py 310 | 1.4321 |
| code-code-07 | code_answer | 0 | 1 | 01_cold_init.time 1 | 15.069852 |
| code-code-08 | code_answer | 0 | 1 | 06_clear.time 1 | 0.042323 |

Keys that occur on other pool lines, all shown not to answer: `3.12` (Python version), `9.6` (a cost table, a latency table), `1.4` (unrelated table cells and a step number), `884` (two unrelated review rows), `90` (67 lines, none about the worktree-removal hook timeout except `colgrep-mcp.spec.json:60`, which is in gold), `1.4321` (two fixture scores in `hits_small.json`, in gold).

## Memorisation

Same rig as `corpus_questions`: each question to each of 5 models through `rv_chat.py`, no tools, fresh uuid nonce in the system text, 4 requests in flight, max tokens 1,500 and 4,000 / 8,000 for MiMo retries (reply out of tokens). Live alias to real name on 2026-12-03 (`rv_models.py`, saved in scratch as `models_2026-12-03.txt`; unchanged since the first leaf): `RiVault/Reasoning-Small` = Qwen/Qwen3.8-27B (effort none); `RiVault/Instruction-Small` = google/gemma-4-26B-A4B-it; `RiVault/Agentic-Medium` = deepseek-ai/DeepSeek-V4-Flash; `RiVault/Instruction-Medium` = nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B; `RiVault/Reasoning-Large` = XiaomiMiMo/MiMo-V2.6-Pro-RL (effort low).

Final 24: 0 of 120 first-value answers correct, and 0 of 120 under any-mention (key anywhere in the reply). Cell = first number in the reply. Columns: Qwen3.8-27B, gemma-4-26B-A4B-it, DeepSeek-V4-Flash, Nemotron-3.5-Super, MiMo-V2.6-Pro-RL.

| question | gold | Qwen | gemma | DeepSeek | Nemotron | MiMo |
|---|---|---|---|---|---|---|
| paper-deep-07 | 3.12 | 3 | 3.5 | 3 | 3.5 | 3 |
| paper-deep-08 | 9.6 | 10 | 5 | 1 | 10 | 8 |
| paper-deep-09 | 1.4 | 0 | 1.0 | 1.0 | 0 | 0 |
| paper-deep-10 | 884 | 42 | 122 | 150 | no answer / declines | 312 |
| paper-deep-11 | 12357 | 42 | no answer / declines | 3845 | 12345 | 42 |
| paper-deep-12 | 19000 | 2,700 | 10 | 2012 | 1,312 | 5,000 |
| paper-shallow-03 | 2024-07-17 | 1510.07448 | 2 | 2 | 2006 | 2 |
| paper-shallow-04 | 96344 | 10.18918 | 10.15927 | 10.18910 | 10.14943 | 10.18910 |
| report-deep-07 | 13578 | no answer / declines | no answer / declines | no answer / declines | no answer / declines | 2,048 |
| report-deep-08 | 11.803 | 3 | 3,600 | 3,600 | 120 | 60 |
| report-deep-09 | 9408 | no answer / declines | no answer / declines | 1,280 | 0 | 1,204 |
| report-deep-10 | 3300 | 6 | 6 | 6 | 6 | 2,400 |
| report-deep-11 | d30f830 | no answer / declines | no answer / declines | no answer / declines | no answer / declines | 1 |
| report-deep-12 | 8872d38a | no answer / declines | 078304 | no answer / declines | no answer / declines | no answer / declines |
| report-shallow-03 | 120326654 | 64 | no answer / declines | 64 | 35474000 | 64 |
| report-shallow-04 | 31995 | 128 | no answer / declines | 1,024 | 0 | 256 |
| code-deep-03 | 2.15 | 4 | no answer / declines | 2 | no answer / declines | 2 |
| code-deep-04 | 0.1138 | no answer / declines | no answer / declines | 0.0042 | no answer / declines | 0.1234 |
| code-shallow-03 | shallow_md | 584 | 1 | 04-findings_dump_only_signature_v0.md 46-47 | 8f9490f |
| code-shallow-04 | 2.13 | no answer / declines | 15 | 15 | 15 | 15 |
| code-code-05 | 90 | 60 | no answer / declines | 0 | 60 | 30 |
| code-code-06 | 1.4321 | 1.0 | 1.0 | 1.0 | 1.0 | 1.0 |
| code-code-07 | 15.069852 | 3 | no answer / declines | no answer / declines | 0.000000 | 0.392184 |
| code-code-08 | 0.042323 | 0.000000 | no answer / declines | no answer / declines | 0.000000 | 0.001251 |

## Uniqueness

Screen of record: `check_duplicates` (anchor sections, every line holding the key is gold or excluded) plus a whole-pool scan of every line holding the key (exact value); 18 keys have one pool line, the rest are listed above. The colgrep MCP `search` with `pattern` and no limit was run for the six paper keys (index of the pool 43 s, cleared afterwards): it returned the gold section for `12357`, nothing for `9.6 GiB`, `(1.4, 0)`, `884 lines` and the hidden-layer phrase (the converted papers break sentences across lines), and 24 mostly unrelated section hits for `3.12`. It cannot decide uniqueness on this pool, so it is not the screen (see D55). None of its hits answers a question.

## Replacements

Candidates that failed, by stratum (the rest of the 24 passed first time, after rewording prompts the paraphrase check refused):

| stratum | rejected | by | candidates |
|---|---|---|---|
| paper deep | 3 | paraphrase (rare words) 2, ubiquitous key 1 | sixty EBNF productions (`ebnf`, `productions` on gold line); sequencing speed 100,000 bp (`committee`); 8 hidden-layer units (key on 1,297 lines, window `of the agent s`) |
| paper shallow | 0 | | |
| report deep | 0 | | spare passing: `df539b4` (not used) |
| report shallow | 0 | | |
| code deep | 0 | | spare passing: `e20e6e3a2c4603c9` (not used) |
| code shallow | 0 | | |
| code answer | 10 | uniqueness 8, memorisation 2 | markdown states the value: text budget 12,000, stats totals 138,402 / 154 projects, 400 fake indexes, tool timeout 600, AGENTS cap 130, 649 functions, commitizen 4.18; a second test also builds 2,000 hits; memorised: char cap 2,000 (DeepSeek, MiMo), port 8,000 (4 models) |

Code-answer was the hard stratum: nearly every integer constant in the code is repeated in a markdown report. Two of the four kept (`code-code-07`, `-08`) ask for a recorded time to six decimals from the raw `.time` evidence files; reports quote those rounded, so the six-decimal value is in no markdown file. The prompt states the precision, as in `code-deep-01`/`-02`.

## Footprint

Memorisation: 195 requests in all (24 final questions x 5 plus drafts), under 10 minutes wall, at most 4 in flight. Colgrep index of the pool 43 s, built then cleared. `check_questions.py` about 3 s. No Rust builds, no pool rebuild.
Still existing: scratch under `<study-dir>/scratch/questions_48/` (candidate generator, memorisation runner and raw replies, bite copies) for the coordinator to remove at close.

## Reused

`check_questions.py` (all checks), `build_pool.lateon_tokens`, the `corpus_questions` memorisation runner (copied to scratch with the kit path changed), `rv_chat.py`.

## Bites so far (Step 3 re-runs them on the whole file)

Scratch copies, each fails `check_questions.py`: gold of `report-deep-07` shifted 50 lines (no answer variant inside, token start mismatch, unexplained duplicate); `paper-deep-08` gold set to `paper-deep-07`'s range (`gold ... overlaps paper-deep-07`, new check); last question dropped (`stratum ('code', 'code_answer'): 7 questions, plan says 8`).

## Experiment diff

`make_experiment.py` regenerated `kit/experiment.toml` and `kit/experiment.dry.toml`; `make_experiment.py --check` passes. Only the question levels and `budget.wall_s` changed.

- `experiment.toml`: 97 additions, 1 deletion. The additions are 24 new `[[factors.levels]]` blocks (`question = "paper-deep-07"` ... `"code-code-08"` with their prompt text), appended after the first 24, so the file now holds 48 question levels and 1,440 runs (48 x 5 models x 3 replicates x 2 arms). The one deletion: `wall_s = 28800` becomes `wall_s = 57600`.
- `experiment.dry.toml`: the question levels are the same 3 dry questions; the only change is `wall_s = 28800` to `57600`. It is a narrowing of the full experiment in `make_experiment.dry()`, and `tests/test_homes.py::test_the_dry_experiment_differs_from_the_full_one_only_in_its_levels_and_replicates` requires its budget to equal the full one, so I did not pin it to the old value (I tried; that test failed, so I reverted the pin).
- `make_experiment.py`: the constant `JOB_WALL_S` 28800 to 57600 and its comment. Nothing else.
- Source of 57,600 s: `leaves/dry_run_v0.md` line 14 (§Budget): 1,440 runs at 4 in parallel, 7.6 to 8.8 h expected, 13.8 to 15.9 h worst case, "about 57,600 s (16 h) would cover the worst case".

Tests: `kit/colgrep_study` `uv run pytest`: 158 passed, 3 skipped. `battery` `uv run pytest`: 36 passed, 1 skipped. (`uv run pytest` from `kit/` itself collects the pool's test files and errors; the kit's tests live in `kit/colgrep_study`.)

## Known truth at 48

The battery builds its strata from `simulate.design(48)`, which scales `STRATA_24` by 48/24. It yields paper 12 deep / 4 shallow, report 12 / 4, code 4 / 4 / 8 and 48 question ids that equal the ids in `kit/questions.toml` (checked with a script: counts equal, id sets equal). No estimator or battery file changed. The strata being exactly the plan's, I did not re-run H0 or the SESOI scenarios: the gate numbers are the dry run's (`leaves/dry_run_v0.md` §Sweep over question counts, "H0 at 48 questions, 2,000 simulations per cell"): Q1 false-positive rate 6.3 % [5.4, 7.5] (`lighton`) and 4.9 % [4.0, 5.9] (`dry-point`), Q3 6.2 and 6.0, Q4 5.8 and 5.4, Q5 5.9 and 6.4, coverage 93.6 to 95.9 % in every cell. Against the gate (within Monte Carlo error of 5 %, coverage at least 93 %): coverage holds; Q1 and Q3 under `lighton` sit slightly above 5 % (the dry run's own remark), not a change made here.

Dataset check: `simulate.simulate("h0", 48, seed=1)` (1,440 rows x 45 columns, 48 questions) with the contract dictionary and a manifest of origin `simulated-null`, seed 1: `study_contract.py check` prints `RESULT=OK`, "1440 row(s) read against 45 variable(s)".

## Bites

Re-run of the `corpus_questions` bites on the extended 48-question file, one injection at a time on scratch copies (`--questions`); the unmodified file prints `48 questions, 0 failures`.

| injection | result |
|---|---|
| `paper-deep-01` gold `665-666` shifted to `715-716` (a first-24 question) | FAIL: no answer variant inside; `answer_tokens_start` 7373 != 8329; unexplained duplicate at line 666; exit 1 |
| `paper-shallow-02` tagged `deep_md` | FAIL: tagged deep but starts at token 125; id pattern; stratum count 13 vs 12 |
| 4-word phrase of the passage put into `paper-deep-02`'s prompt | FAIL: windows `primitive actions for a`, `actions for a 4`, `for a 4 sample` found in `HPlan...md:648` |
| `report-deep-07` (new) gold `73` shifted to `123` | FAIL: no answer variant inside; `answer_tokens_start` 2621 != 4591; unexplained duplicate at line 73; exit 1 |
| `paper-deep-08` (new) gold set to `paper-deep-07`'s range | FAIL: `gold ... overlaps paper-deep-07` (the new `check_overlap`) |
| last question dropped | FAIL: `stratum ('code', 'code_answer'): 7 questions, plan says 8` |

A shift of `code-code-05`'s gold to line 60 (past the end of a 14-line file) crashes the checker with a traceback instead of a FAIL line (exit 1 all the same); I did not change the checker for it.

## Verifier

The verifier checked the 24 new questions; the coordinator ruled on its findings.

| finding | ruling | applied |
|---|---|---|
| `code-shallow-03` (15a610c): `match_units/README.md:4` names PR #18 as "commit c4c291a", a competing answer missing from gold; it shares one Executive Summary section with `code-shallow-04` (lines 6 and 13), so a section index returns one unit for both | replace | new `code-shallow-03`: "In the workspace-discovery findings on the signature check, which commit took the server's probing capability back out of the package?", key `8f9490f`, gold `code/__reports__/workspace_discovery/04-findings_dump_only_signature_v0.md:46-47` (token start 584; no other question's gold uses that file). Screens: `check_questions.py` (paraphrase, gold, section scan) 0 failures; the key is on one pool line; memorisation 0 of 5 (Qwen3.8-27B, gemma-4-26B-A4B-it, DeepSeek-V4-Flash, Nemotron-3.5-Super, MiMo-V2.6-Pro-RL), 5 requests, 4 in flight |
| `report-deep-12`: the usual 7-character hash is graded wrong under the hex rule | fix | variants `8872d38a` and `8872d38` |
| `report-deep-08`: precision not stated | fix | prompt asks "to the millisecond"; re-screened, 0 of 5 correct (5 requests) |
| `report-deep-10` ("+3,300"; "3.3k" is graded wrong) | noted, no change | |
| 1-decimal keys accept values that round to them | noted, no change | |
| the DOI first-value rule (`paper-shallow-04`) | noted, no change | |
| the 20 / 60 / 90 second timeouts of `code-code-01`, `-04`, `-05` sit next to each other | noted, no change | |
| noisy `paper-deep-07` chunk (colgrep returns an unrelated section ranked for `3.12`) | noted, no change | |

## Section sharing

Every pair among the 48 questions whose gold lines fall in the same markdown scope (`check_duplicates`' section scope; heading-less papers are cut to 100 lines either side), from `scratch/questions_48/share.py`:

| pair | file |
|---|---|
| paper-deep-01, paper-deep-06 | LM4Plan paper |
| paper-deep-01, paper-deep-10 (new) | LM4Plan paper |
| paper-deep-06, paper-deep-10 (new) | LM4Plan paper |
| paper-shallow-01, paper-shallow-04 (new) | the thesis |
| report-deep-01, report-shallow-01 | `ground_truth_e2e_v0.md` |
| report-deep-03, report-shallow-01 | `ground_truth_e2e_v0.md` |
| report-deep-09 (new), report-shallow-03 (new) | `opencode_facts_v0.md` (lines 93 and 3) |

Pairs among the first 24 are unchanged. Pairs with a new question (paper-deep-10, paper-shallow-04, report-deep-09 with report-shallow-03) are not fixed here; they are for the coordinator.

### Ruling (coordinator, 2026-12-03): all pairs accepted

The fork cuts markdown at headings, into units of at most 60 lines or 4,000 characters. The two paper files have no ATX or setext heading, so they are cut by size alone. Two gold lines more than 60 lines apart therefore never share a fork unit.

| pair with a new question | distance | same fork unit? |
|---|---|---|
| paper-deep-10 (1382), paper-deep-01 (1278–1282) | 100 lines | no |
| paper-deep-10 (1382), paper-deep-06 (1234–1235) | 147 lines | no |
| paper-shallow-04 (20), paper-shallow-01 (85) | 65 lines | no |
| report-deep-09 (93), report-shallow-03 (3) | different headings (§Real-model runs at 83, the title section at 1) | no |

- No new question shares a fork unit with any other question.
- The one pair that may share a unit is paper-deep-01 and paper-deep-06, 43 lines apart. Both are among the first 24, which were accepted with it.
- In the base arm every same-file pair shares the file's one Document unit. That is the arm's design, not a defect of the questions.
- The inclusion rules forbid a reused passage or an overlapping gold range, and `check_overlap()` enforces that. Sharing a file or a section is allowed, as it was for the first 24.

So all pairs are accepted, and no question changes.

### Verifier re-check (2026-12-03)

| question | verdict | action |
|---|---|---|
| code-shallow-03 | FIX: two other reports say the probe file was withdrawn at `c7c6377` (`01-findings_protocol_survey_v0.md:79`, `02-findings_probe_verifier_v0.md:80-82`), so a broad search can find a competing answer | Prompt scoped to the starting point of the signature-check comparison, the sentence at lines 46–47. A first wording used "base state", which the paraphrase check rejected (a rare pair on gold line 46), so it was reworded. Key, gold and stratum are unchanged. Memorisation was re-run on the final wording: 0 of 5. Qwen/Qwen3.8-27B, google/gemma-4-26B-A4B-it, deepseek-ai/DeepSeek-V4-Flash and nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B answered wrong. XiaomiMiMo/MiMo-V2.6-Pro-RL used up its token limit on the first try and declined to answer on the retry. |
| report-deep-12 | PASS: `8872d38a` and `8872d38` both match line 131, and the prefix occurs only at gold | none |
| report-deep-08 | PASS: "to the millisecond" leaves the single key `11.803` (line 98); the other nextest summaries are 3-test runs | none |

### Close (coordinator, 2026-12-03)

- `uv run kit/check_questions.py`: 48 questions, 0 failures.
- `kit/colgrep_study` tests: 158 passed, 3 skipped. `battery` tests: 36 passed, 1 skipped.
- `make_experiment.py --check` passes.
- `git diff fcc308b6 -- kit/questions.toml` removes 0 lines, so the first 24 are unchanged.
- All four gates are met. The Q1 and Q3 false-positive rates under `lighton` noise are 6.3 % and 6.2 %, slightly above 5 %. That is a property of the dry run's battery, not a change made here, and it goes to Eliott with the full-run numbers.
