"""Guards of estimators.py on small cases computed by hand."""

import numpy as np
import pandas as pd
import pytest

import estimators as E

BASE, MD = E.ARMS


def frame(rows, **extra):
    """rows: (question, model, arm, value) -> an S5-like frame with one outcome `y`."""
    df = pd.DataFrame(rows, columns=["question", "model", "arm", "y"])
    df["integrity"] = "valid"
    for k, v in extra.items():
        df[k] = v
    return df


def test_question_sums_and_the_ratio_of_means():
    # q1: base 2,4  md 1,1 ; q2: base 6  md 3,3 -> means md 8/4 = 2, base 12/3 = 4
    df = frame([("q1", "m", BASE, 2), ("q1", "m", BASE, 4), ("q1", "m", MD, 1), ("q1", "m", MD, 1), ("q2", "m", BASE, 6), ("q2", "m", MD, 3), ("q2", "m", MD, 3)])
    s = E.question_sums(df, ["y"])
    assert s["S1"][:, 0].tolist() == [2, 6] and s["N1"][:, 0].tolist() == [2, 2]
    assert s["S0"][:, 0].tolist() == [6, 6] and s["N0"][:, 0].tolist() == [2, 1]
    assert np.exp(E._log_ratio(np.ones((1, 2)), s))[0, 0] == pytest.approx(0.5)
    # jackknife: without q1 (6/2)/(6/1) = 0.5, without q2 (2/2)/(6/2) = 1/3
    assert np.exp(E._log_ratio(E._jackknife_weights(2), s))[:, 0] == pytest.approx([0.5, 1 / 3])


def test_risk_difference_is_the_mean_over_blocks_and_drops_one_armed_blocks():
    df = frame(
        [("q1", "A", BASE, 0), ("q1", "A", BASE, 1), ("q1", "A", MD, 1), ("q1", "A", MD, 1), ("q1", "B", BASE, 0), ("q1", "B", MD, 0),
         ("q2", "A", BASE, 1), ("q2", "A", MD, 0), ("q2", "B", MD, 1)]
    )
    s = E.question_rd(df, "y")
    assert s["SRD"][:, 0].tolist() == [0.5, -1.0] and s["NB"][:, 0].tolist() == [2, 1]
    assert E.cluster_bootstrap_rd(df, "y", b=50, rng=np.random.default_rng(0))["est"] == pytest.approx(-0.5 / 3)


def test_bca_is_the_percentile_interval_without_bias_or_acceleration():
    boot = np.linspace(-1, 1, 10_001)
    out = E.bca(0.0, boot, np.array([-1.0, 0.0, 1.0]))
    assert out[0.95] == pytest.approx((-0.95, 0.95), abs=2e-3)
    assert out[0.90] == pytest.approx((-0.90, 0.90), abs=2e-3)


def test_bca_bias_correction_moves_the_interval():
    # theta at the 84.13th percentile: z0 = 1, so the 95 % levels become Phi(0.04) and Phi(3.96)
    boot = np.linspace(-1, 1, 10_001)
    theta = np.quantile(boot, 0.8413447)
    lo, hi = E.bca(theta, boot, np.array([-1.0, 0.0, 1.0]))[0.95]
    assert lo == pytest.approx(np.quantile(boot, 0.516), abs=3e-3) and hi == pytest.approx(0.9999, abs=3e-3)


def test_permutation_p_matches_the_enumeration_of_a_two_block_case():
    # blocks (q1,m) base 1 md 4 ; (q2,m) base 1 md 2 -> ratio 3. Swapping both blocks gives 1/3, the same |log|;
    # swapping one gives 5/3 or 3/5. 2 of the 4 label sets are as extreme: p = 0.5.
    df = frame([("q1", "m", BASE, 1), ("q1", "m", MD, 4), ("q2", "m", BASE, 1), ("q2", "m", MD, 2)])
    p = E.permutation_p(df, ["y"], p=20_000, rng=np.random.default_rng(1))["y"]
    assert p == pytest.approx(0.5, abs=0.02)


def test_permutation_keeps_the_arm_counts_of_every_block():
    # one block with 3 + 1 runs: the permuted treated sum can only take the 4 values y_i
    df = frame([("q1", "m", BASE, 1), ("q1", "m", BASE, 1), ("q1", "m", BASE, 1), ("q1", "m", MD, 100)])
    assert E.permutation_p(df, ["y"], p=2000, rng=np.random.default_rng(2))["y"] == pytest.approx(0.25, abs=0.04)


def test_t_fallback_uses_n_minus_one_degrees_of_freedom():
    rows = []
    for i, lr in enumerate([0.1, 0.2, 0.3, 0.4]):
        rows += [(f"q{i}", "m", BASE, 100.0), (f"q{i}", "m", MD, 100.0 * np.exp(lr))]
    out = E.t_fallback(frame(rows), "y")
    half = 3.182446 * np.std([0.1, 0.2, 0.3, 0.4], ddof=1) / 2
    assert out["est"] == pytest.approx(np.exp(0.25)) and out["ci95"][1] == pytest.approx(np.exp(0.25 + half), rel=1e-4)


def _ci(lo, hi):
    return {"est": (lo + hi) / 2, "ci90": (lo, hi), "ci95": (lo, hi), "method": "bca"}


def test_gatekeeping_tests_q4_only_after_q3_rejects():
    res = {"q1": _ci(0.7, 0.8), "q2": _ci(-0.01, 0.01), "q3": _ci(0.95, 1.05), "q4": _ci(0.5, 0.7), "q5": _ci(0.5, 0.7), "q6": _ci(-0.1, 0.1)}
    d = E.gatekeep(res)
    assert d["q3_reject"] is False and d["q4_tested"] is False and d["q4_reject"] is False
    assert d["raw_q4"] is True and d["raw_q5"] is True and d["q5_tested"] is False
    res["q3"] = _ci(0.8, 0.9)
    d = E.gatekeep(res)
    assert d["q4_reject"] and d["q5_reject"]


def test_ni_reads_the_90_percent_lower_bound_not_the_95():
    q2 = {"est": -0.02, "ci90": (-0.04, 0.0), "ci95": (-0.06, 0.02), "method": "bca"}
    res = {"q1": _ci(0.7, 0.8), "q2": q2, "q3": _ci(1, 1.1), "q4": _ci(1, 1.1), "q5": _ci(1, 1.1)}
    assert E.gatekeep(res)["q2_ni"] is True
    assert E.gatekeep(res)["benefit"] is True  # Q1 below 1 and Q2 non-inferior


def test_pattern_rows():
    ni = _ci(-0.02, 0.03)
    assert E.pattern_row(_ci(0.70, 0.80), ni)["row"] == "benefit"
    assert E.pattern_row(_ci(0.80, 0.95), ni)["row"] == "small_benefit"
    assert E.pattern_row(_ci(0.90, 1.10), ni)["row"] == "evidence_against"
    assert E.pattern_row(_ci(1.05, 1.30), ni)["row"] == "damage_reads"
    assert E.pattern_row(_ci(0.70, 1.20), ni)["row"] == "inconclusive_reads"  # spans 1 and the 0.85 line
    assert E.pattern_row(_ci(0.7, 0.8), _ci(-0.10, -0.01))["row"] == "damage_success"
    assert E.pattern_row(_ci(0.7, 0.8), _ci(-0.10, 0.08))["row"] == "inconclusive_safety"
    assert E.pattern_row(_ci(0.9, 1.1), _ci(0.01, 0.09))["row"] == "success_benefit"
    mods = E.pattern_row(_ci(0.7, 0.8), ni, q3=_ci(1.05, 1.2), q6=_ci(-0.5, -0.1), q7=_ci(0.9, 1.1))["modifiers"]
    assert set(mods) == {"tokens_up", "docs_benefit_code_damage", "mechanism_unexplained"}


def test_derive_computes_the_plans_measures_from_primitives():
    from export import EVENT_KEYS, column

    row = {column("ev", k): 0 for k in EVENT_KEYS}
    row.update(ev_read_tool_md_whole=2, ev_bash_md_whole=1, ev_bash_code_partial=4, ev_read_tool_code_partial=3, chars_read_md=700,
               tok_in=1000, tok_out=100, tok_cache_creation=400, tok_cache_read=2000, rolesrc_table=3, rolesrc_classifier=1, rolesrc_unparsed=0)
    out = E.derive(pd.DataFrame([row])).iloc[0]
    assert (out.file_reads, out.whole_md_reads, out.read_tool_reads, out.md_chars_read) == (10, 3, 5, 700)
    assert out.tokens == 1100 and out.cache_aware == pytest.approx(1000 + 500 + 500 + 200)
    assert out.rolesrc_share_classifier == pytest.approx(0.25)


def test_same_seed_same_intervals():
    rows = [(f"q{i}", "m", a, float(x)) for i, (b0, m0) in enumerate([(5, 4), (8, 7), (3, 3), (6, 4), (9, 8)]) for a, x in ((BASE, b0), (MD, m0))]
    df = frame(rows)
    r = [E.cluster_bootstrap_ratio(df, "y", b=500, rng=np.random.default_rng(5)) for _ in range(2)]
    assert r[0] == r[1] and r[0]["ci95"][0] < r[0]["est"] < r[0]["ci95"][1]


def test_nb_glmm_recovers_a_planted_rate_ratio():
    pytest.importorskip("bambi")
    rng = np.random.default_rng(0)
    u, rows = rng.normal(0, 0.5, 16), []
    for q in range(16):
        for m in ("A", "B"):
            for arm, r in ((BASE, 1.0), (MD, 0.6)):
                for _ in range(2):
                    mu = 8 * np.exp(u[q]) * r * (1.5 if m == "B" else 1)
                    rows.append((f"q{q}", m, arm, rng.negative_binomial(5, 5 / (5 + mu)), "valid"))
    df = pd.DataFrame(rows, columns=["question", "model", "arm", "file_reads", "integrity"])
    out = E.nb_glmm(df, draws=300, tune=300, chains=2)
    assert out["ci95"][0] < 0.6 < out["ci95"][1]


def test_jackknife_t_of_a_mean_equals_the_textbook_t_interval_with_n_minus_one_df():
    # 5 questions, one run per arm, md - base = 1, 0, 0, 1, 0: the RD is a plain mean, whose jackknife SE is sd / sqrt(n)
    rows = []
    for i, (b0, m0) in enumerate([(0, 1), (1, 1), (0, 0), (0, 1), (1, 1)]):
        rows += [(f"q{i}", "m", BASE, b0), (f"q{i}", "m", MD, m0)]
    out = E.cluster_bootstrap_rd(frame(rows), "y", b=200, rng=np.random.default_rng(0), method="jt")
    half = 2.776445 * np.std([1, 0, 0, 1, 0], ddof=1) / np.sqrt(5)
    assert out["est"] == pytest.approx(0.4) and out["ci95"] == pytest.approx((0.4 - half, 0.4 + half), rel=1e-4)


def test_bootstrap_t_interval_is_finite_and_contains_the_estimate():
    rows = [(f"q{i}", "m", a, float(x)) for i, (b0, m0) in enumerate([(5, 4), (8, 7), (3, 3), (6, 4), (9, 8), (7, 5)]) for a, x in ((BASE, b0), (MD, m0))]
    out = E.cluster_bootstrap_ratio(frame(rows), "y", b=2000, rng=np.random.default_rng(3), method="bt")
    assert np.all(np.isfinite(out["ci95"])) and out["ci95"][0] < out["est"] < out["ci95"][1] and out["method"] == "bt"


def test_q3_is_tested_only_when_the_benefit_conjunction_rejected():
    res = {"q1": _ci(0.9, 1.1), "q2": _ci(-0.01, 0.01), "q3": _ci(0.8, 0.9), "q4": _ci(0.8, 0.9), "q5": _ci(0.8, 0.9)}
    d = E.gatekeep(res)
    assert d["benefit"] is False and d["q3_tested"] is False and d["q3_reject"] is False and d["raw_q3"] is True
    res["q1"] = _ci(0.7, 0.8)
    assert E.gatekeep(res)["q3_reject"] is True


def test_modifiers_apply_to_the_success_benefit_row_too():
    out = E.pattern_row(_ci(0.9, 1.1), _ci(0.01, 0.09), q6=_ci(-0.5, -0.1), q7=_ci(0.9, 1.1))
    assert out["row"] == "success_benefit" and set(out["modifiers"]) == {"docs_benefit_code_damage", "mechanism_unexplained"}


def test_bca_agrees_with_scipy_on_a_question_level_case():
    # the same 24 paired question-level sums, BCa on the log ratio: scipy.stats.bootstrap (paired) against ours, one resampling each
    from scipy.stats import bootstrap

    rng = np.random.default_rng(11)
    a = rng.lognormal(2.0, 0.6, 24) * np.exp(rng.normal(0, 0.2, 24))
    b = rng.lognormal(2.0, 0.6, 24)
    rows = [(f"q{i}", "m", arm, float(v)) for i in range(24) for arm, v in ((MD, a[i]), (BASE, b[i]))]
    ours = E.cluster_bootstrap_ratio(frame(rows), "y", b=9999, rng=np.random.default_rng(1), method="bca")
    ref = bootstrap((a, b), lambda x, y, axis: np.log(x.sum(axis=axis) / y.sum(axis=axis)), paired=True, vectorized=True, method="BCa", n_resamples=9999, random_state=2).confidence_interval
    assert ours["ci95"] == pytest.approx(tuple(np.exp([ref.low, ref.high])), abs=0.03)
