"""Guards of simulate.py: the truth it states is the truth it generates, and figure 1 reads an inconclusive interval as such."""

import numpy as np
import pytest

import estimators as E
import figures
import simulate as S


def test_design_scales_to_36_and_refuses_other_sizes():
    assert S.design(24).stratum.value_counts().to_dict() == {"deep_md": 14, "shallow_md": 6, "code_answer": 4}
    assert S.design(36).stratum.value_counts().to_dict() == {"deep_md": 21, "shallow_md": 9, "code_answer": 6}
    with pytest.raises(ValueError):
        S.design(25)


def test_pooled_targets_are_met_by_the_multipliers():
    t = S.truth("sesoi_all", 24)
    assert (t["q1"], t["q3"], t["q4"], t["q5"]) == pytest.approx((0.85, 0.90, 0.90, 0.90))
    assert S.truth("h0_margin", 24)["q2"] == pytest.approx(-0.05)
    assert S.truth("one_model", 36)["q1"] == pytest.approx(0.82)


def test_generated_ratios_and_rd_match_the_stated_truth():
    # 60 datasets of the displacement scenario pooled: the ratio of means and the code RD land near the truth
    frames = [E.derive(S.simulate("displacement", 24, 100 + i)) for i in range(60)]
    big = np.mean([E.cluster_bootstrap_ratio(f, "file_reads", b=10, rng=np.random.default_rng(0))["est"] for f in frames])
    t = S.truth("displacement", 24)
    assert big == pytest.approx(t["q1"], abs=0.01)
    rd = np.mean([E.cluster_bootstrap_rd(f[f.stratum == "code_answer"], b=10, rng=np.random.default_rng(0))["est"] for f in frames])
    assert rd == pytest.approx(t["q6"], abs=0.03)


def test_h0_has_no_effect_in_any_column_family():
    t = S.truth("h0", 24)
    assert all(t[k] == pytest.approx(1.0) for k in ("q1", "q3", "q4", "q5", "q7")) and t["q2"] == 0 == t["q6"]


def _r(lo90, hi90, lo95, hi95):
    return {"est": 1.0, "ci90": (lo90, hi90), "ci95": (lo95, hi95), "method": "jt"}


def test_figure_one_reading_is_the_pattern_tables_rule():
    assert figures.reading(_r(0.84, 1.03, 0.817, 1.055), 0.85) == figures.READING["inconclusive"]
    assert figures.reading(_r(0.9, 1.19, 0.88, 1.25), 0.85) == figures.READING["inconclusive"]  # spans 1 and 1/SESOI = 1.176
    assert figures.reading(_r(0.75, 0.84, 0.72, 0.84), 0.85) == figures.READING["benefit"]
    assert figures.reading(_r(0.92, 1.08, 0.9, 1.1), 0.85) == figures.READING["equivalent"]
    assert figures.reading(_r(0.92, 1.08, 0.9, 1.1), None) == "no SESOI: interval shown"
    for ci in (_r(0.84, 1.03, 0.817, 1.055), _r(0.9, 1.19, 0.88, 1.25), _r(0.92, 1.08, 0.9, 1.1)):  # the table and the figure never disagree
        assert E.reads_state(ci, 0.85) == E.pattern_row(ci, _r(-0.02, 0.03, -0.02, 0.03))["reads"]


def test_success_heterogeneity_enters_the_truth(monkeypatch):
    # With question x arm and model x arm terms, a zero mean RD needs a non-zero logit shift (expit is
    # not linear); without them the shift is zero. A truth that ignored the terms fails the first assert.
    with_terms = S._success_shift("deep_md", 0.0, False)
    monkeypatch.setattr(S, "SIGMA_QUESTION_ARM", 0.0)
    monkeypatch.setattr(S, "SUCCESS_MODEL_ARM", S.SUCCESS_MODEL_ARM * 0.0)
    S._success_shift.cache_clear()
    try:
        without_terms = S._success_shift("deep_md", 0.0, False)
    finally:
        S._success_shift.cache_clear()
    assert abs(with_terms) > 1e-3
    assert without_terms == pytest.approx(0.0, abs=1e-9)
    assert S.truth("h0_margin", 24)["q6"] == pytest.approx(-0.10)
