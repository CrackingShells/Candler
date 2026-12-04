# Prose config: the upstream package for colgrep markdown sections

Documents: `../../pr_body.md` (the PR body for lightonai/next-plaid), the short paper (LaTeX), the slides.

| Item | Value |
|---|---|
| Signer | Eliott Jacopin |
| Audience | A final-year bachelor or master student in computing: knows what a test, a confidence interval and an embedding are; not a statistics or IR specialist. Balance conciseness, correctness and teaching |
| PR body | Implementation-led; opens from issue lightonai/next-plaid#205; states its relation to PR #206 and leaves the choice to the maintainer; no section of questions |
| Paper | 1 page targeted, 2 at most (gate owner: Eliott; waiver: his word). Page 1 carries the confirmatory results; page 2 the descriptive ones. Appendix lists the 48 questions |
| Slides | Made last, condensed from the paper; main result first; one plot, one result |
| Authorities, in order | `../04-findings_v0.md` (numbers), `../analysis-plan.md` (design and its evolution log), `../leaves/full_run_real.json` (raw estimates), the fork commit b4d9494 message and `markdown.rs` module docs (implementation reasons) |
| Author doctrine | `~/.config/writing-prose/` (scope `~/**`) |

Protection: the honesty register (`honesty_register.md`) binds every document here; no trim or review may change a qualifier it lists.
Hosting: RiVault (RIKEN's endpoint) is not named in the PR, paper or slides unless Eliott asks; models are named by their own ids.
