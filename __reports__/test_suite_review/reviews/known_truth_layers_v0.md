# Verification: known_truth_layers (v0)

Verdict: merge (VERIFY_COMPLETE). Two minor findings, none blocking.

Mutations applied and restored (git status clean after each):
- blocking.rs multi-block path, p = 0.01: kt_h0_binary_nominal red (rate 1.0000); kt_power stays green (expected).
- same, p = 1.0: kt_h0_binary_nominal red (0.0000), kt_power_at_0_2 red (0.0000 < 0.27).
- blocking.rs weighted p = 0.01: kt_h0_weighted_nominal red (tied 1.0000); p = 1.0: red (continuous 0.0000).
- report.rs:1123 `declared: &[]` (analyze pools): kt_simpson_blocked_holds red (146/200), kt_h0_unequal_blocks_nominal red (0.42).
- pooled table inside test_blocked (statistic layer): kt_h0_binary_nominal red (0.0369, midp on a pooled table is conservative), kt_power red (0.2552), plus guard_stats_blocking::many_blocks_use_cmh and cmh_falls_back_to_exact_when_mantel_fleiss_fails.
- Fisher p on the one-block path: guard_analysis_report a2_*, c6_holm_* red; one_block_uses_midp asserts p == midp to 1e-12.
Seed sweep (8 seeds, 20 000 trials): H0 0.0490 to 0.0503, power 0.304 to 0.323; no seed near an edge.
Runs: leaf filter 57/57 pass; candler guard_analyze 19/19 pass; clippy --all-targets on both crates clean; cargo metadata --locked OK.
