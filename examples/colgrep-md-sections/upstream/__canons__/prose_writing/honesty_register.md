# Honesty register

Claims and their exact scoping. Not negotiable in trims or reviews; a change goes to Eliott.

| Claim | Scoping that must stay |
|---|---|
| Q1, file reads | Ratio 0.958, 90 % CI [0.895, 1.025] inside the equivalence band [0.85, 1/0.85]: reads **changed by less than 15 %**. Never called a reduction or a trend |
| Q2, answers correct | +2.6 points, 90 % CI [+0.9, +4.4], 95 % CI [+0.6, +4.7]: non-inferior and superior **under a 40-turn budget**. Fewer runs hit the cap (64 base vs 42 md); among runs that finished, correctness is equal (97.6 % vs 97.5 %) |
| Q1 and Q2 | The only confirmatory results (powered, pre-registered SESOIs). Everything else is descriptive and is labelled so where it appears |
| Q3–Q7, splits | Descriptive, shown with their exceptions: Nemotron and MiMo do not improve (95.1 → 93.8 %, 99.3 → 98.6 %); wall time 1.027; `line_jaccard` −0.007; Q7 flat (0.997), so the deep-md mechanism is not shown (`mechanism_unexplained`) |
| Q4, Q5 | Markdown characters read 0.863 [0.762, 0.977] and whole-file markdown reads 0.786 [0.691, 0.894] are descriptive even though their intervals exclude 1 |
| Scope | 5 RiVault-served models (real names), Claude Code 2.1.311, one pool of 690 files (88,594 lines), 48 questions, encoder LateOn-Code-edge. Not Sonnet or Opus |
| LightOn comparison | Their HF-post benchmark answers a different question (colgrep vs no colgrep, Sonnet, judge-graded); the design mimics parts of it and is only partly comparable |
| Overall reading | The evidence is coherent with unexplained parts; enough to show the change is worth integrating, possibly with changes the maintainers want; not proof of a mechanism |
| How colgrep was offered | Through the files `colgrep --install-claude-code --hook-mode colgrep` writes, identical in both arms; no steering sentence in the system or user prompt. Never "no hook" (the error in `04-findings_v0.md`) |
