# colgrep: index markdown by heading section

colgrep indexes a markdown file as a single unit, so every markdown hit points at the whole file (`notes.md:1-N`), as #205 reports. A long file is also longer than what the encoder reads: LateOn-Code-edge embeds at most 2,048 tokens of a unit, so the rest of a long note can only be found by keyword.

This PR splits `.md`, `.markdown` and `.mdx` files by heading, the way #188 splits LaTeX. A hit now names the section that matched, and a section is usually short enough to be embedded whole. On a copy of colgrep's own README (988 lines), alone in a directory:

```
$ colgrep search "add an extra ignore pattern so a directory is skipped" . -k 3
README.md:507-541  Configuration.Custom Ignore & Force-Include
README.md:318-332  CLI Reference.Subcommands
README.md:246-268  CLI Reference.Search Options
```

On `main`, each of these hits is `README.md:1-988`.

#206 answers the same issue from the search side: in compact semantic-only output, it prints the line of a literal match inside the unit. The two do not overlap. #206 changes only `commands/search.rs`; this PR changes the parser, its tests and two README sections, and no file under `commands/` or `index/`. Either can be merged without the other, they cover different cases. The 14-line file in #205 has no heading, so this PR splits it only where it exceeds a chunk (60 lines or 4,000 bytes), at paragraph breaks; the exact line inside a unit is what #206 adds.

This PR covers files with headings or longer than a chunk, including queries that share no literal text with the passage and the part of a long file the encoder never read.

## How it maps onto the LaTeX extractor

| | LaTeX (`parser/latex.rs`) | Markdown (`parser/markdown.rs`, new) |
|---|---|---|
| Extraction | Textual scanner | Textual scanner [^scanner] |
| What opens a section | `\part` … `\paragraph`, beamer frames, abstract, appendix, bibliography | ATX (`## Title`) and setext (`Title` over `===` or `---`) headings [^headings] |
| Unit, name, parent | `Section` named after its title, with the enclosing heading as parent | Same |
| Text before the first heading | `preamble`, with the loaded packages as imports | A unit named after the file stem [^first] |
| Definitions | Multi-line macros become `Function` units | None: markdown defines nothing |
| Long sections | Cut at paragraph breaks into chunks of at most 60 lines and 4,000 bytes, by the shared `text::chunk_ranges` | Same caps, by its own chunker, so that a fenced code block or a table that fits a chunk is never cut. A larger one is cut between rows or lines, and each continuation takes the header row or the opening fence line as its signature |
| Tests | `tests/test_latex.rs` | `tests/test_markdown.rs`; the two tests in `test_core.rs` that pinned one unit per markdown file are rewritten |

[^scanner]: Unlike LaTeX, markdown has a maintained grammar, `tree-sitter-md` 0.5.4. It is not used because headings, fences and front matter are all the structure the split needs, and notebook markdown cells are already read textually in `notebook.rs`.
[^headings]: The exceptions are CommonMark's. A `#` line inside a fenced block or YAML front matter, a `#tag` without a space, an empty `#` and a `|` table row never open a section, and `---` is a setext underline only under paragraph text. A fence opened inside a list item or a block quote ends with it.
[^first]: `main` names its single markdown unit after the file stem, and the first unit keeps that name, so a file without headings is labelled as before.

## What changes for users

Markdown hits name a section, and there are more markdown units. On the document pool of the agent study below (690 files: papers, design reports and a small Python repository), 403 markdown files gave 403 units on `main` and 4,206 on this branch, while the 1,119 code units are the same. Over the 7,842 markdown files of the checks below, 7,832 units become 117,563, about 15 per file. Indexing cost grows with them: on that pool, in one run each, indexing took 45 s instead of 36 s, and the index took 56.4 MB instead of 27.6 MB.

`INDEX_FORMAT_VERSION` is not bumped. Its doc reserves it for incompatible changes, and a bump re-embeds every indexed project on the next run. An index built before this change stays valid: it keeps one unit per unchanged markdown file and splits a file once it is edited. The two READMEs say to run `colgrep clear` once (or `colgrep clear --all`) to re-index.

## Checks

As in #188, units from `main` and from this branch were dumped over 53,646 files from 68 repositories. The 38,835 files that are not markdown and have a colgrep language gave identical units in both builds. The markdown extractor ran over the 7,842 markdown files, 9 long paper notes and 6,000 fuzzed inputs, with no panic, every non-blank line in exactly one unit, no overlap between units and no unit without a name. A unit is longer than 4,000 bytes only when it is a single line longer than that, which cannot be cut (9 of 117,563 units). `cargo test -p colgrep` passes 1,096 tests on this branch and 1,087 on `main`. Scripts and results: https://github.com/CrackingShells/Candler/tree/main/examples/colgrep-md-sections/upstream/checks.

## Effect on agents

Before proposing the change, we measured it with [Candler](https://github.com/CrackingShells/Candler), a runner for LLM-based agent experiments we are developing. The elements below are described and discussed in more detail in a two-page paper, along with the questions in its appendix, and the data and analysis reports at https://github.com/CrackingShells/Candler/tree/main/examples/colgrep-md-sections.

The agent system used in the experiments is Claude Code 2.1.311. Agents are asked to answer 48 questions about the 690-file pool above (88,594 lines; the Python repository is colgrep-mcp v0.7.1), with colgrep offered through the `--install-claude-code` hooks. Each question got three replicates on `main` and three on this branch across five open-weight models: `Qwen/Qwen3.8-27B`, `google/gemma-4-26B-A4B-it`, `deepseek-ai/DeepSeek-V4-Flash` (version of 31/07), `nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B` and `XiaomiMiMo/MiMo-V2.6-Pro-RL`.
This amounts to 1,440 runs in all. Each run had a budget of 40 turns, and a run that hit it without an answer **scored as wrong**.

The design mimics parts of [LightOn's colgrep-agent benchmark](https://huggingface.co/blog/lightonai/colgrep-agent), which asks a different question (colgrep against no colgrep, with Sonnet and a judge model), so the two are only partly comparable. Two questions were fixed as primary before any run: does this branch change how many files an agent reads, and does it make agents answer correctly less often? After a dry run and simulations, the number of questions and runs was set so that these two had power. Everything else is descriptive.

| Primary question | This branch vs `main` | Reading |
|---|---|---|
| Files read per run | ratio 0.958, 90 % CI [0.895, 1.025] | Changed by less than 15 %: the interval sits inside the equivalence band [0.85, 1/0.85] |
| Answers correct | +2.6 points, 90 % CI [+0.9, +4.4], 95 % CI [+0.6, +4.7] | Not worse (the 90 % interval clears the −5-point margin), and better (the 95 % interval excludes 0), under a 40-turn budget |

The 90 % intervals test equivalence and non-inferiority, one side at 5 % each; the 95 % interval tests superiority. Figure 1 of the paper linked above shows both.

The gain comes from runs that would otherwise stop at the budget: 42 of 720 runs (5.8 %) reached 40 turns on this branch against 64 of 719 (8.9 %) on `main` (difference −3.1 points, 95 % CI [−5.8, −0.3]). Among runs not stopped at the budget, `main` answered 97.6 % correctly and this branch 97.5 %. Under a higher budget, or none, the gain could shrink.

We performed other measurements, but they remain descriptive (ratios with 95 % CIs) as the experiment's run count was designed to only provide statistical power for the two primary questions regarding "Files read per run" and "Answers correct". They tend to support the positive effect of this branch's code, with a couple of unexplained results:
- Agents read fewer markdown characters, 0.863 [0.762, 0.977], and read a whole markdown file less often, 0.786 [0.691, 0.894].
- Tokens, 0.977 [0.924, 1.033], and wall time, 1.027 [0.927, 1.137], are unchanged.
- Turns, 0.953 [0.916, 0.992], and search calls, 0.926 [0.872, 0.982], are a little lower.
- Two models did not improve: Nemotron went from 95.1 % to 93.8 % correct, with 6 runs at the budget against 2, and MiMo from 99.3 % to 98.6 %.
- The gain is largest on questions answered in code (+7.5 points), not on the long-note passages past the encoder's reach, so why sections help is not established.

The study covers one pool, 48 questions and five open-weight models; Claude models were not tested.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
