# colgrep markdown sections: verification checks v0

Base `c6c091d` (Release 1.8.5). Branch `b4d9494` (colgrep: index markdown by heading section). Host `colgrep --version`: 1.8.5+cs.1 at start and at end.
Entry point under test: `colgrep::parser::extract_units(relpath, source, detect_language(full_path))`, called as the indexer does (`src/index/mod.rs`, ~line 1047). The brief's "public entry point" exists; no workaround needed.

## Corpus

68 git repositories (a `.git` directory, depth <= 4) under `<src>`; tracked, regular, <= 2 MB, no NUL in the first 8 KB, valid UTF-8. 53,646 files. Per-repo counts: `repos_and_file_counts.tsv`. Repos with files: repo-13 (10663), repo-16 (35), repo-22 (1722), repo-67 (352), repo-28 (21), repo-58 (19), repo-51 (30), repo-62 (107), repo-33 (1189), repo-02 (3098), repo-04 (3), repo-55 (125), repo-27 (111), repo-03 (285), repo-05 (358), repo-08 (369), repo-18 (36), repo-61 (26), repo-44 (1), repo-46 (134), repo-11 (1201), repo-41 (416), repo-37 (67), repo-10 (25), repo-20 (232), repo-26 (17571), repo-07 (28), repo-31 (199), repo-64 (63), repo-54 (97), repo-29 (197), repo-63 (1254), repo-56 (565), repo-39 (61), repo-47 (7), repo-06 (169), repo-50 (30), repo-35 (67), repo-12 (249), repo-66 (3921), repo-40 (206), repo-14 (1025), repo-30 (4), repo-19 (2187), repo-09 (40), repo-15 (130), repo-48 (176), repo-42 (559), repo-01 (24), repo-45 (11), repo-59 (82), repo-52 (230), repo-53 (58), repo-21 (362), repo-68 (140), repo-24 (102), repo-60 (205), repo-38 (62), repo-17 (144), repo-57 (32), repo-25 (314), repo-23 (7), repo-32 (527), repo-49 (68), repo-43 (112), repo-65 (152), repo-34 (1584).

53,646 files: 6,969 have no colgrep language (skipped by the indexer), 7,842 are markdown (7,188 `.md`, 654 `.mdx`, 0 `.markdown`), 38,835 are other files. Language of the first unit of the 38,835 files:
Json 18494 | Python 5451 | Cpp 4105 | C 3279 | Rust 1814 | TypeScript 1512 | Text 1250 | Shell 316 | Yaml 309 | Toml 294 | Cuda 280 | Cmake 264 | Glsl 188 | Css 142 | Go 123 | Xml 113 | Sql 81 | JavaScript 69 | Html 58 | Ini 43 | Latex 32 | Markdown 28 | ObjectiveC 25 | Powershell 24 | Dockerfile 23 | Svelte 21 | Swift 15 | Makefile 12 | Nix 6 | Assembly 3 | Proto 3 | R 2 | AsciiDoc 1

(`Markdown 28` are `.ipynb` notebooks; their markdown cells are read by `notebook.rs`.) One repository (`repo-26`) holds 17,571 of the files. A fork copy of next-plaid (`repo-40`) is included.
Also checked: 9 `.md` files in `<papers>/`.

## Check 1: no regressions outside markdown

| | base | branch |
|---|---:|---:|
| files in dump | 53,646 | 53,646 |
| non-markdown files compared (a language exists) | 38,835 | 38,835 |
| byte-identical unit lines (path, language, unit_type, name, qualified_name, parent_class, signature, line, end_line, sha256 of code) | 38,835 | 38,835 |
| non-markdown differences | 0 | |
| panics in the base build | 0 | |
| dump lines, all files (units plus skip/empty markers) | 519,728 | 629,459 |

Regressions found: 0.

Markdown files (7,842):

| | base | branch |
|---|---:|---:|
| Document units | 7,832 | 0 |
| Section units | 0 | 117,563 |
| files with no unit (empty files) | 10 | 10 |
| total units | 7,832 | 117,563 |

Dump sizes and hashes (dumps deleted after the run): base.jsonl 328,606,461 bytes sha256 `3905424c49a3b5ae45bb03aff5ced98a627cc3ecbc8b9a51f4d29df3a22c59c5`; branch.jsonl 386,550,120 bytes sha256 `09eacaf4d088fed5b367f5d17f381f1bc33165d70910834a60f5773452ad8990`; list.tsv sha256 `f003869a3baf95a370e689737f7066bd237633a832e7e66bf56a1f80ed8bf17b`.

## Check 2: markdown extractor robustness (branch build)

Over the 7,842 corpus markdown files plus 9 files from `<papers>`:

| invariant | corpus (7,842 files, 117,563 units) | papers (9 files, 445 units) |
|---|---:|---:|
| panics (catch_unwind per file) | 0 | 0 |
| non-blank line in no unit (gap) | 0 | 0 |
| line in more than one unit (overlap) | 0 | 0 |
| unit with empty name | 0 | 0 |
| unit range outside the file | 0 | 0 |
| unit over 60 lines or 4000 chars | 9 | 0 |
| of those, over the cap on more than one line | 0 | 0 |
| total parse+check time | 0.33 s | 0.004 s |
| max time, one file | 4.6 ms (`rustive-svg/profiling_results/profiling_complex_scene.md`) | 1.4 ms |

All 9 exceedances are one-line units: a single physical line longer than 4000 chars, which cannot be cut between lines (line lengths 4,135 to 9,640 chars):
- repo-33:__threads__/adb-profiling/cycles/cycle-003/HANDOFF.md: lines  26..26 (1 lines, 4368 chars, Section) sig="work-depth: Depth clearly matches the co"
- repo-33:__threads__/adb-profiling/cycles/cycle-003/HANDOFF.md: lines  60..60 (1 lines, 4366 chars, Section) sig="work-depth: Depth clearly matches the co"
- repo-03:__statera__/user_words.md: lines  28..28 (1 lines, 4681 chars, Section) sig="So let's use the remaining budget for so"
- repo-54:ROADMAP.md: lines  392..392 (1 lines, 9640 chars, Section) sig="*Living document — update as plans evolv"
- repo-34:__reports__/p53-mdm2/README.md: lines  55..55 (1 lines, 4322 chars, Section) sig="- [15-cycle008_findings_v0.md](15-cycle0"
- repo-34:__reports__/p53-mdm2/README.md: lines  57..57 (1 lines, 4338 chars, Section) sig="- [15-results_consumption_boundary_v0.md"
- repo-34:__roadmap__/p53-mdm2-v2/p6_results_consumption/README.md: lines  4..4 (1 lines, 5027 chars, Section) sig="Answers the PI's 2026-07-29 workstream q"
- repo-34:__threads__/p53-mdm2/cycles/cycle-008/HANDOFF.md: lines  8..8 (1 lines, 4143 chars, Section) sig="next_decision: 'Cycle-008 found the 2026"
- repo-34:__threads__/p53-mdm2/cycles/cycle-008/HANDOFF.md: lines  15..15 (1 lines, 4135 chars, Section) sig="Next decision: Cycle-008 found the 2026-"

## Fuzz

Seeded xorshift generator, 1 to 150 lines per case drawn from 40 fragments (ATX/setext headings, empty headings, `#tag`, ``` and ~~~ fences of several lengths, unterminated fences, list/quote nesting, `- ```sh`, `> ```` ``, tables with and without delimiter rows, front matter, CJK and emoji, lines of 5,000 to 6,000 chars, CRLF in a third of the cases, missing final newline in a quarter). Same invariants as above.

| seed | cases | units | panics | gaps/overlaps/empty names | cap exceedances | of those on more than one line |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1,500 | 18,088 | 0 | 0 | 5,310 | 0 |
| 3 | 1,500 | 18,246 | 0 | 0 | 5,446 | 0 |
| 5 | 1,500 | 18,787 | 0 | 0 | 5,705 | 0 |
| 7 | 1,500 | 18,335 | 0 | 0 | 5,475 | 0 |
| total | 6,000 | 73,456 | 0 | 0 | 27,936 | 0 |

Cap exceedances in fuzz are the generator's single lines of 5,000 to 6,000 chars. Each cap exceedance is a one-line unit. Seed 2 was discarded: the generator ORs the seed with 1, so seeds 2 and 3 are the same stream.

## cargo test -p colgrep -j 4 (debug profile, shared target dir, run after the builds)

| commit | lib tests | bin tests | doc tests | failures |
|---|---|---|---|---|
| branch `b4d9494` | 1,021 passed, 0 failed, 1 ignored | 75 passed, 0 failed, 0 ignored | 0 | none |
| base `c6c091d` | 1,012 passed, 0 failed, 1 ignored | 75 passed, 0 failed, 0 ignored | 0 | none |

## Timings and build

Release build with `CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` (same flags for both commits; the repo's release profile uses LTO and one codegen unit). Base example build 3 m 09 s; branch 1 m 05 s. Dump of 53,646 files, base and branch run in parallel: 51.7 s wall each (44 CPU-s). Three files (OpenUSD, llama.cpp) hit the existing "AST nesting exceeded max depth" skip in both builds. Timings are of a non-LTO build.

## Caveats

- The harness adds `sha2 = 0.10` as a dev-dependency and one example file in the scratch worktrees only. The base binary was built before the harness got the `MULTI` exceedance classification (check and fuzz modes); its `dump` mode, the only mode used on base, is unchanged.
- The "language" of a file in the dump is the language of its first unit; the comparison covers all fields of every unit of every file.
- `list_corpus.py` skips non-UTF-8 files because the indexer reads with `read_to_string` and skips them too.
- Check 1 compares units extracted from files, not search quality.

## Reproduce

`run_checks.sh` in this directory (needs the two scratch worktrees described at its top). Scripts: `list_corpus.py` (corpus), `harness/md_checks.rs` (dump / check / fuzz), `compare.py` (comparison). Raw outputs kept here: `compare_output.txt`, `md_check_corpus.json`, `fuzz_output.jsonl`, `repos_and_file_counts.tsv`.

## Cleanup

Removed: scratch worktrees `<worktrees>/next-plaid/dump-base` and `.../dump-branch` (`git worktree remove --force`; each held only the uncommitted harness edit to `colgrep/Cargo.toml`, `Cargo.lock` and `colgrep/examples/md_checks.rs`); `<scratch>/colgrep-md-checks/` (dumps, list, binaries, test logs). Not removed: build artefacts in the shared target dir `<worktrees>/next-plaid/target`, which grew from 9.5 GB to 13 GB (debug test build and release example build of both commits); it is shared and the brief said to reuse it. Host `colgrep --version`: 1.8.5+cs.1 before and after. Test logs were deleted with the scratch directory; the pass/fail counts above are from them.
