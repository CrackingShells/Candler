"""The study battery of analysis-plan.md, vectorised. The known-truth run and the real run call these functions unchanged.

The unit is the question. Every interval comes from one resampling of questions (a B x Q matrix
of resample counts, drawn once and shared by all estimands of one call): a question keeps all its
models, arms and replicates. An estimand is a ratio of two linear forms in the question weights,
so one matrix product gives all B bootstrap replicates, and the same product with a
leave-one-question-out weight matrix gives the jackknife for BCa.

Results are dicts ``{"est", "ci90", "ci95", "method"}`` on the natural scale (a ratio, or a risk
difference as a fraction), with ``ci90`` and ``ci95`` the two-sided BCa intervals (bootstrap).
"""

from __future__ import annotations

import numpy as np
import pandas as pd
from scipy import stats

from export import ARMS, EVENT_KEYS, column

B_DEFAULT = 10_000
SESOI = {"q1": 0.85, "q3": 0.90, "q4": 0.90, "q5": 0.90}
NI_MARGIN = {"q2": -0.05, "q6": -0.10}
RATIO_OUTCOMES = ["file_reads", "tokens", "md_chars_read", "whole_md_reads", "turns", "wall_ms", "search_calls", "read_tool_reads", "cache_aware"]
CACHE_WEIGHTS = {"tok_in": 1.0, "tok_out": 5.0, "tok_cache_creation": 1.25, "tok_cache_read": 0.1}  # price ratios (plan)


# ------------------------------------------------------------------------------- derived


def derive(df: pd.DataFrame) -> pd.DataFrame:
    """Derived measures of the plan, computed once from S5's primitive columns and never stored twice.

    ``file_reads`` is the sum of the 12 event counts, ``whole_md_reads`` the md whole events,
    ``md_chars_read`` the characters of md shown by the read role, ``read_tool_reads`` the events of
    the Read tool (LightOn's measure). ``tokens`` is input + output, ``cache_aware`` weights the four
    token kinds 1 / 5 / 1.25 / 0.1. Role-source shares are the part of the calls labelled by the
    table, the classifier or left unparsed. Rows with a missing primitive get a missing derived value.
    """
    out = df.copy()
    events = [column("ev", k) for k in EVENT_KEYS]
    out["file_reads"] = out[events].sum(axis=1, skipna=False)
    out["whole_md_reads"] = out["ev_read_tool_md_whole"] + out["ev_bash_md_whole"]
    out["md_chars_read"] = out["chars_read_md"]
    out["read_tool_reads"] = out[[e for e in events if e.startswith("ev_read_tool")]].sum(axis=1, skipna=False)
    out["tokens"] = out["tok_in"] + out["tok_out"]
    out["cache_aware"] = sum(out[c] * w for c, w in CACHE_WEIGHTS.items())
    labelled = out[["rolesrc_table", "rolesrc_classifier", "rolesrc_unparsed"]].sum(axis=1, skipna=False).replace(0, np.nan)
    for source in ("table", "classifier", "unparsed"):
        out[f"rolesrc_share_{source}"] = out[f"rolesrc_{source}"] / labelled
    return out


# ------------------------------------------------------------------------------- sums per question


def _valid(df: pd.DataFrame) -> pd.DataFrame:
    return df[df["integrity"] == "valid"]


def question_sums(df: pd.DataFrame, outcomes: list[str]) -> dict[str, np.ndarray]:
    """Per-question arm sums and counts of valid, non-missing runs: ``S1, N1, S0, N0``, each Q x K.

    Arm 1 is the treatment (``colgrep-with-md-matches``), arm 0 the control. Questions are in sorted order.
    """
    d = _valid(df)
    codes, names = pd.factorize(d["question"], sort=True)
    treated = (d["arm"] == ARMS[1]).to_numpy()
    q = len(names)
    out = {k: np.zeros((q, len(outcomes))) for k in ("S1", "N1", "S0", "N0")}
    for j, name in enumerate(outcomes):
        y = d[name].to_numpy(dtype=float)
        ok = ~np.isnan(y)
        for arm, tag in ((treated, "1"), (~treated, "0")):
            m = ok & arm
            out["S" + tag][:, j] = np.bincount(codes[m], weights=y[m], minlength=q)
            out["N" + tag][:, j] = np.bincount(codes[m], minlength=q)
    return out


def question_rd(df: pd.DataFrame, outcome: str) -> dict[str, np.ndarray]:
    """Per-question sums of block risk differences: ``SRD`` and ``NB``, each Q x 1.

    A block is a (question, model) pair. Its difference is the treated mean minus the control mean
    over its replicates; a block lacking an arm is dropped. The estimand is the mean over blocks.
    """
    d = _valid(df).dropna(subset=[outcome])
    qcodes, names = pd.factorize(d["question"], sort=True)
    mcodes, models = pd.factorize(d["model"], sort=True)
    block = qcodes * len(models) + mcodes
    treated = (d["arm"] == ARMS[1]).to_numpy()
    y = d[outcome].to_numpy(dtype=float)
    size = len(names) * len(models)
    s1, n1 = np.bincount(block[treated], weights=y[treated], minlength=size), np.bincount(block[treated], minlength=size)
    s0, n0 = np.bincount(block[~treated], weights=y[~treated], minlength=size), np.bincount(block[~treated], minlength=size)
    both = (n1 > 0) & (n0 > 0)
    rd = np.where(both, s1 / np.maximum(n1, 1) - s0 / np.maximum(n0, 1), 0.0)
    per_q = lambda a: a.reshape(len(names), len(models)).sum(axis=1)  # noqa: E731
    return {"SRD": per_q(rd)[:, None], "NB": per_q(both.astype(float))[:, None]}


# ------------------------------------------------------------------------------- bootstrap and BCa


def draw_weights(q: int, b: int, rng: np.random.Generator) -> np.ndarray:
    """B x Q resample counts: row r says how many times each question enters resample r. Drawn once."""
    idx = rng.integers(0, q, size=(b, q))
    flat = (idx + q * np.arange(b)[:, None]).ravel()
    return np.bincount(flat, minlength=b * q).reshape(b, q).astype(float)


def _jackknife_weights(q: int) -> np.ndarray:
    return 1.0 - np.eye(q)


def _log_ratio(w: np.ndarray, s: dict[str, np.ndarray]) -> np.ndarray:
    """log of the ratio of arm means for weights ``w`` (R x Q): rows are resamples, columns outcomes."""
    with np.errstate(divide="ignore", invalid="ignore"):
        return np.log((w @ s["S1"]) / (w @ s["N1"])) - np.log((w @ s["S0"]) / (w @ s["N0"]))


def _rd(w: np.ndarray, s: dict[str, np.ndarray]) -> np.ndarray:
    with np.errstate(divide="ignore", invalid="ignore"):
        return (w @ s["SRD"]) / (w @ s["NB"])


def bca(theta: float, boot: np.ndarray, jack: np.ndarray, levels: tuple[float, ...] = (0.90, 0.95)) -> dict[float, tuple[float, float]]:
    """BCa two-sided intervals of ``theta`` from bootstrap replicates ``boot`` and jackknife values ``jack``.

    The bias correction ``z0`` is the normal score of the share of replicates below ``theta`` (ties
    count half, clipped to 1/(2B)); the acceleration comes from the third moment of the jackknife.
    Replicates that are NaN are dropped; infinite ones keep their rank.
    """
    boot = np.sort(boot[~np.isnan(boot)])
    b = len(boot)
    if b == 0 or not np.isfinite(theta):
        return {lv: (np.nan, np.nan) for lv in levels}
    share = (np.sum(boot < theta) + 0.5 * np.sum(boot == theta)) / b
    z0 = stats.norm.ppf(np.clip(share, 1 / (2 * b), 1 - 1 / (2 * b)))
    if np.all(np.isfinite(jack)) and np.ptp(jack) > 0:
        d = jack.mean() - jack
        acc = np.sum(d**3) / (6 * np.sum(d**2) ** 1.5)
    else:
        acc = 0.0
    out = {}
    for lv in levels:
        a = (1 - lv) / 2
        adjusted = []
        for z in (stats.norm.ppf(a), stats.norm.ppf(1 - a)):
            adjusted.append(stats.norm.cdf(z0 + (z0 + z) / (1 - acc * (z0 + z))))
        lo, hi = np.quantile(boot, adjusted, method="inverted_cdf")
        out[lv] = (float(lo), float(hi))
    return out


METHODS = ("jt", "bt", "bca", "t")  # jackknife-t, studentised bootstrap-t, BCa (LightOn's), geometric-mean t over questions
PRIMARY = "jt"  # set by the interval choice rule of the leaf report


def _wrap(est: float, ci90: tuple[float, float], ci95: tuple[float, float], method: str, exp: bool) -> dict:
    f = np.exp if exp else (lambda v: v)
    return {"est": float(f(est)), "ci90": tuple(float(f(v)) for v in ci90), "ci95": tuple(float(f(v)) for v in ci95), "method": method}


def _intervals(theta: float, boot: np.ndarray, jack: np.ndarray, se_hat: float | None, se_boot: np.ndarray | None, exp: bool) -> dict[str, dict]:
    """The candidate intervals of one estimand (on the log scale when ``exp``) from its replicates and jackknife.

    ``bca``: bias-corrected accelerated. ``jt``: ``theta`` +- t(n-1) x the jackknife SE over the n questions.
    ``bt``: percentile-t, t* = (theta* - theta) / SE* with SE* the delta-method SE of each replicate
    (``se_boot``), the interval ``theta - SE x`` the upper and lower t* quantiles; omitted when ``se_boot`` is None.
    """
    n = len(jack)
    out = {}
    cis = bca(theta, boot, jack)
    out["bca"] = _wrap(theta, cis[0.90], cis[0.95], "bca", exp)
    se_j = np.sqrt((n - 1) / n * np.sum((jack - jack.mean()) ** 2))
    half = {lv: stats.t.ppf(1 - (1 - lv) / 2, n - 1) * se_j for lv in (0.90, 0.95)}
    out["jt"] = _wrap(theta, (theta - half[0.90], theta + half[0.90]), (theta - half[0.95], theta + half[0.95]), "jt", exp)
    if se_boot is not None:
        with np.errstate(divide="ignore", invalid="ignore"):
            t = (boot - theta) / se_boot
        t = t[np.isfinite(t)]
        if len(t) and np.isfinite(se_hat):
            q = lambda lv: np.quantile(t, [(1 + lv) / 2, (1 - lv) / 2], method="inverted_cdf")  # noqa: E731
            out["bt"] = _wrap(theta, tuple(theta - se_hat * q(0.90)), tuple(theta - se_hat * q(0.95)), "bt", exp)
    if "bt" not in out:
        out["bt"] = _wrap(theta, (np.nan, np.nan), (np.nan, np.nan), "bt", exp)
    return out


def _se_ratio(w: np.ndarray, s: dict[str, np.ndarray], j: int) -> np.ndarray:
    """Delta-method SE of the log ratio of arm means for outcome ``j`` under weights ``w`` (R x Q): the cluster-robust SE of the weighted estimator."""
    with np.errstate(divide="ignore", invalid="ignore"):
        d1, d0 = w @ s["N1"][:, j], w @ s["N0"][:, j]
        m1, m0 = (w @ s["S1"][:, j]) / d1, (w @ s["S0"][:, j]) / d0
        infl = (s["S1"][None, :, j] - m1[:, None] * s["N1"][None, :, j]) / (d1 * m1)[:, None] - (s["S0"][None, :, j] - m0[:, None] * s["N0"][None, :, j]) / (d0 * m0)[:, None]
        return np.sqrt(np.sum(w * infl**2, axis=1))


def _se_rd(w: np.ndarray, s: dict[str, np.ndarray]) -> np.ndarray:
    with np.errstate(divide="ignore", invalid="ignore"):
        d = w @ s["NB"][:, 0]
        r = (w @ s["SRD"][:, 0]) / d
        infl = (s["SRD"][None, :, 0] - r[:, None] * s["NB"][None, :, 0]) / d[:, None]
        return np.sqrt(np.sum(w * infl**2, axis=1))


def bootstrap_ratios_all(df: pd.DataFrame, outcomes: list[str], w: np.ndarray | None = None, b: int = B_DEFAULT, rng: np.random.Generator | None = None) -> dict[str, dict[str, dict]]:
    """Ratio of arm means (treated over control) for several outcomes: every candidate interval, ``{outcome: {method: result}}``.

    One cluster resampling ``w`` (B x Q counts, drawn here if not given) serves all outcomes and methods.
    """
    s = question_sums(df, outcomes)
    q = s["S1"].shape[0]
    if w is None:
        w = draw_weights(q, b, rng or np.random.default_rng())
    ones = np.ones((1, q))
    est, boot, jack = _log_ratio(ones, s)[0], _log_ratio(w, s), _log_ratio(_jackknife_weights(q), s)
    return {name: _intervals(est[j], boot[:, j], jack[:, j], _se_ratio(ones, s, j)[0], _se_ratio(w, s, j), exp=True) for j, name in enumerate(outcomes)}


def bootstrap_ratios(df: pd.DataFrame, outcomes: list[str], w: np.ndarray | None = None, b: int = B_DEFAULT, rng: np.random.Generator | None = None, method: str = PRIMARY) -> dict[str, dict]:
    """``bootstrap_ratios_all`` read at one ``method``: ``{outcome: result}``."""
    return {k: v[method] for k, v in bootstrap_ratios_all(df, outcomes, w, b, rng).items()}


def cluster_bootstrap_ratio(df: pd.DataFrame, outcome: str, w: np.ndarray | None = None, b: int = B_DEFAULT, rng: np.random.Generator | None = None, method: str = PRIMARY) -> dict:
    """Ratio of mean ``outcome`` (treated over control) over questions, paired cluster bootstrap, interval of ``method``."""
    return bootstrap_ratios(df, [outcome], w, b, rng, method)[outcome]


def cluster_bootstrap_rd_all(df: pd.DataFrame, outcome: str = "answer_correct", w: np.ndarray | None = None, b: int = B_DEFAULT, rng: np.random.Generator | None = None) -> dict[str, dict]:
    """Risk difference (mean over blocks, treated minus control): every candidate interval, ``{method: result}``.

    Read ``ci90[0]`` against the margin for non-inferiority and ``ci95`` for superiority.
    """
    s = question_rd(df, outcome)
    q = s["SRD"].shape[0]
    if w is None:
        w = draw_weights(q, b, rng or np.random.default_rng())
    ones = np.ones((1, q))
    return _intervals(_rd(ones, s)[0, 0], _rd(w, s)[:, 0], _rd(_jackknife_weights(q), s)[:, 0], _se_rd(ones, s)[0], _se_rd(w, s), exp=False)


def cluster_bootstrap_rd(df: pd.DataFrame, outcome: str = "answer_correct", w: np.ndarray | None = None, b: int = B_DEFAULT, rng: np.random.Generator | None = None, method: str = PRIMARY) -> dict:
    """Risk difference of ``outcome``, interval of ``method``."""
    return cluster_bootstrap_rd_all(df, outcome, w, b, rng)[method]


def ratio_of_ratios(df: pd.DataFrame, outcome: str, deep: pd.Series, b: int = B_DEFAULT, rng: np.random.Generator | None = None) -> dict[str, dict]:
    """Q7: the ratio in the questions where ``deep`` holds over the ratio in the others (the negative controls).

    The two groups are resampled separately (stratified) and independently. Returns ``{"bca": ..., "jt": ...}``
    (BCa on the log ratio of ratios; the jackknife-t with df = questions - 1, leaving out one question of either group).
    """
    rng = rng or np.random.default_rng()
    sa, sb = question_sums(df[deep], [outcome]), question_sums(df[~deep], [outcome])
    qa, qb = sa["S1"].shape[0], sb["S1"].shape[0]
    est = _log_ratio(np.ones((1, qa)), sa)[0, 0] - _log_ratio(np.ones((1, qb)), sb)[0, 0]
    boot = _log_ratio(draw_weights(qa, b, rng), sa)[:, 0] - _log_ratio(draw_weights(qb, b, rng), sb)[:, 0]
    jack = np.concatenate(
        [
            _log_ratio(_jackknife_weights(qa), sa)[:, 0] - _log_ratio(np.ones((1, qb)), sb)[0, 0],
            _log_ratio(np.ones((1, qa)), sa)[0, 0] - _log_ratio(_jackknife_weights(qb), sb)[:, 0],
        ]
    )
    both = _intervals(est, boot, jack, None, None, exp=True)
    return {"bca": both["bca"], "jt": both["jt"]}


# ------------------------------------------------------------------------------- permutation and fallback


def permutation_p(df: pd.DataFrame, outcomes: list[str], p: int = B_DEFAULT, rng: np.random.Generator | None = None) -> dict[str, float]:
    """Two-sided stratified permutation p of the ratio of arm means, one per outcome.

    Strata are the blocks (model x question): the arm labels are shuffled within each block, so
    every block keeps its number of runs per arm. The statistic is ``|log ratio|``; the p is
    (1 + #{permuted >= observed}) / (P + 1). Runs missing any of ``outcomes`` are dropped.
    """
    rng = rng or np.random.default_rng()
    d = _valid(df).dropna(subset=outcomes).sort_values(["question", "model"])
    block = pd.factorize(d["question"] + "|" + d["model"])[0]
    treated = (d["arm"] == ARMS[1]).to_numpy().astype(float)
    y = d[outcomes].to_numpy(dtype=float)
    # Keys: the block id dominates, the uniform draw orders runs inside a block, so the
    # within-block shuffles of all permutations come from one argsort.
    order = np.argsort(block + rng.random((p, len(block))), axis=1)
    labels = treated[order]
    n1, n0 = treated.sum(), len(treated) - treated.sum()
    total = y.sum(axis=0)

    def stat(lab: np.ndarray) -> np.ndarray:
        s1 = lab @ y
        with np.errstate(divide="ignore", invalid="ignore"):
            return np.abs(np.log((s1 / n1) / ((total - s1) / n0)))

    observed, perm = stat(treated[None, :])[0], stat(labels)
    tol = 1e-12
    return {name: float((1 + np.sum(perm[:, j] >= observed[j] - tol)) / (p + 1)) for j, name in enumerate(outcomes)}


def t_fallback(df: pd.DataFrame, outcome: str, kind: str = "ratio") -> dict:
    """The plan's fallback: a t interval over question-level values, df = (number of questions) - 1 = 23 at 24.

    ``kind="ratio"``: the values are log ratios of the question's arm means (a pseudo-count of half
    the smallest positive question-arm mean replaces zeros, so the estimate is a geometric mean of
    question ratios, not the ratio of means). ``kind="rd"``: the question-level risk differences.
    """
    if kind == "rd":
        s = question_rd(df, outcome)
        keep = s["NB"][:, 0] > 0
        v = s["SRD"][keep, 0] / s["NB"][keep, 0]
    else:
        s = question_sums(df, [outcome])
        m1, m0 = s["S1"][:, 0] / np.maximum(s["N1"][:, 0], 1), s["S0"][:, 0] / np.maximum(s["N0"][:, 0], 1)
        positive = np.concatenate([m1[m1 > 0], m0[m0 > 0]])
        h = positive.min() / 2 if (np.any(m1 == 0) or np.any(m0 == 0)) and len(positive) else 0.0
        v = np.log((m1 + h) / (m0 + h))
    n = len(v)
    centre, se = v.mean(), v.std(ddof=1) / np.sqrt(n)
    f = np.exp if kind == "ratio" else (lambda x: x)
    ci = lambda level: tuple(float(f(centre + sgn * stats.t.ppf(1 - (1 - level) / 2, n - 1) * se)) for sgn in (-1, 1))  # noqa: E731
    return {"est": float(f(centre)), "ci90": ci(0.90), "ci95": ci(0.95), "method": "t"}


# ------------------------------------------------------------------------------- decisions


def _excludes_one(ci: tuple[float, float]) -> bool:
    return bool(ci[0] > 1 or ci[1] < 1)


def gatekeep(results: dict[str, dict]) -> dict[str, object]:
    """The confirmatory decisions of the plan from the intervals of Q1 ... Q6 (keys ``q1`` ... ``q6``).

    * Q1: two-sided, rejects when the 95 % interval excludes 1.
    * Q2: non-inferior when the 90 % lower bound exceeds -5 pp; superior when the 95 % lower bound
      exceeds 0; inferior when the 95 % upper bound is below 0.
    * Benefit: the intersection-union of Q1 (rejecting below 1) and Q2 non-inferior; each at
      its own level, so no correction.
    * Serial gatekeeping on the primary claim: Q3 is tested only if the benefit conjunction rejected,
      Q4 only if Q3 rejected, Q5 only if Q4 rejected (the coordinator's reading, to be confirmed by Eliott).
      ``raw_*`` is the rejection of each test alone (for calibration only).
    * Q6: non-inferior when the 90 % lower bound exceeds -10 pp; ``q6_harm`` when the 95 % upper bound is below 0.
    """
    d: dict[str, object] = {}
    d["q1_reject"] = _excludes_one(results["q1"]["ci95"])
    d["q1_below"] = bool(results["q1"]["ci95"][1] < 1)
    q2 = results["q2"]
    d["q2_ni"] = bool(q2["ci90"][0] > NI_MARGIN["q2"])
    d["q2_superior"] = bool(q2["ci95"][0] > 0)
    d["q2_inferior"] = bool(q2["ci95"][1] < 0)
    d["benefit"] = d["q1_below"] and d["q2_ni"]
    tested = bool(d["benefit"])  # serial gatekeeping on the primary claim (coordinator's reading of "secondary, gated")
    for name in ("q3", "q4", "q5"):
        raw = _excludes_one(results[name]["ci95"])
        d[f"raw_{name}"] = raw
        d[name + "_tested"] = tested
        d[name + "_reject"] = tested and raw
        tested = tested and raw
    if "q6" in results:
        d["q6_ni"] = bool(results["q6"]["ci90"][0] > NI_MARGIN["q6"])
        d["q6_harm"] = bool(results["q6"]["ci95"][1] < 0)
    return d


def reads_state(r: dict, sesoi: float) -> str:
    """Reading of a ratio interval against its SESOI line, the one rule (pattern table and figures).

    First match: ``benefit`` (95 % CI wholly below the SESOI), ``small_benefit`` (wholly below 1),
    ``damage`` (wholly above 1), ``equivalent`` (90 % CI inside [SESOI, 1/SESOI]), else ``inconclusive``
    (it spans 1 and a SESOI line).
    """
    lo95, hi95 = r["ci95"]
    lo90, hi90 = r["ci90"]
    if hi95 < sesoi:
        return "benefit"
    if hi95 < 1:
        return "small_benefit"
    if lo95 > 1:
        return "damage"
    if lo90 >= sesoi and hi90 <= 1 / sesoi:
        return "equivalent"
    return "inconclusive"


def pattern_row(q1: dict, q2: dict, q3: dict | None = None, q6: dict | None = None, q7: dict | None = None) -> dict[str, object]:
    """Reading of the intervals as a row of the plan's pattern table, plus its modifiers.

    Success axis (first match): ``inferior`` (95 % UB < 0), ``superior`` (95 % LB > 0),
    ``non_inferior`` (90 % LB > -5 pp), else ``neither``.
    Reads axis: ``reads_state`` of Q1 against 0.85.
    Row: ``damage_success`` if inferior; ``inconclusive_safety`` if neither; otherwise the reads row
    (``benefit``, ``small_benefit``, ``evidence_against``, ``damage_reads``, ``inconclusive_reads``),
    with ``success_benefit`` replacing ``evidence_against`` and ``inconclusive_reads`` when superior.
    """
    reads = reads_state(q1, SESOI["q1"])
    if q2["ci95"][1] < 0:
        success = "inferior"
    elif q2["ci95"][0] > 0:
        success = "superior"
    elif q2["ci90"][0] > NI_MARGIN["q2"]:
        success = "non_inferior"
    else:
        success = "neither"
    reads_row = {"benefit": "benefit", "small_benefit": "small_benefit", "damage": "damage_reads", "equivalent": "evidence_against", "inconclusive": "inconclusive_reads"}[reads]
    if success == "inferior":
        row = "damage_success"
    elif success == "neither":
        row = "inconclusive_safety"
    elif success == "superior" and reads_row in ("evidence_against", "inconclusive_reads"):
        row = "success_benefit"
    else:
        row = reads_row
    modifiers = []
    if q3 is not None and q3["ci95"][0] > 1 and reads in ("benefit", "small_benefit"):
        modifiers.append("tokens_up")
    if q6 is not None and q6["ci95"][1] < 0 and row in ("benefit", "small_benefit", "success_benefit"):
        modifiers.append("docs_benefit_code_damage")
    if q7 is not None and row in ("benefit", "small_benefit", "success_benefit") and q7["ci95"][0] <= 1 <= q7["ci95"][1]:
        modifiers.append("mechanism_unexplained")
    return {"success": success, "reads": reads, "row": row, "modifiers": modifiers}


# ------------------------------------------------------------------------------- the battery


def run_battery(df: pd.DataFrame, rng: np.random.Generator, b: int = B_DEFAULT, p: int = 0, descriptive: bool = False, primary: str = PRIMARY) -> dict:
    """The whole battery on one S5 frame (valid runs only): estimands, decisions, pattern row.

    Q1, Q3, Q4, Q5 (and the descriptive ratios when ``descriptive``) share one resampling of
    the questions; Q2 uses its own weights matrix over the same questions, Q6 one over the
    code-answer questions only, Q7 stratified draws. Every candidate interval is computed
    (``by_method``); the top-level ``results``, ``decisions`` and ``pattern`` are those of
    ``primary``. An interval that is not finite is replaced by the geometric-mean t interval.
    ``p > 0`` adds the permutation p of Q1, Q3, Q4, Q5 (a sharp-null p, descriptive only).
    """
    df = derive(df)
    ratios = ["file_reads", "tokens", "md_chars_read", "whole_md_reads"] + (RATIO_OUTCOMES[4:] if descriptive else [])
    q = df.loc[df["integrity"] == "valid", "question"].nunique()
    found = bootstrap_ratios_all(df, ratios, draw_weights(q, b, rng))
    code = df[df["stratum"] == "code_answer"]
    q2, q6 = cluster_bootstrap_rd_all(df, "answer_correct", draw_weights(q, b, rng)), cluster_bootstrap_rd_all(code, "answer_correct", rng=rng, b=b)
    q7 = ratio_of_ratios(df, "file_reads", df["stratum"] == "deep_md", b=b, rng=rng)
    kinds = {"q1": ("file_reads", "ratio"), "q3": ("tokens", "ratio"), "q4": ("md_chars_read", "ratio"), "q5": ("whole_md_reads", "ratio"), "q2": ("answer_correct", "rd"), "q6": ("answer_correct", "rd")}
    geometric = {key: t_fallback(code if key == "q6" else df, outcome, kind) for key, (outcome, kind) in kinds.items()}
    by_method = {}
    for m in METHODS:
        res = {"q1": found["file_reads"], "q3": found["tokens"], "q4": found["md_chars_read"], "q5": found["whole_md_reads"]}
        res = {k: v[m] if m != "t" else geometric[k] for k, v in res.items()}
        res["q2"], res["q6"] = (q2[m], q6[m]) if m != "t" else (geometric["q2"], geometric["q6"])
        res["q7"] = q7["jt"] if m == "jt" else q7["bca"]
        for key in kinds:
            if not np.all(np.isfinite(res[key]["ci95"] + res[key]["ci90"])):
                res[key] = geometric[key]
        by_method[m] = {"results": res, "decisions": gatekeep(res), "pattern": pattern_row(res["q1"], res["q2"], res["q3"], res["q6"], res["q7"])}
    out = {**by_method[primary], "by_method": by_method}
    if descriptive:
        out["descriptive"] = {k: v[primary] for k, v in found.items() if k in RATIO_OUTCOMES[4:]}
    if p:
        out["permutation_p"] = permutation_p(df, ["file_reads", "tokens", "md_chars_read", "whole_md_reads"], p, rng)
    return out


# ------------------------------------------------------------------------------- sensitivity


def nb_glmm(df: pd.DataFrame, outcome: str = "file_reads", draws: int = 1000, tune: int = 1000, chains: int = 4, seed: int = 0) -> dict:
    """Sensitivity analysis: negative-binomial GLMM, a random intercept per question, fixed effects for model.

    Fitted with ``bambi`` (on PyMC, optional dependency ``glmm``): ``y ~ arm + model + (1|question)``.
    Returns the conditional rate ratio of the treated arm with its 95 % highest-density interval. A
    conditional rate ratio is not the ratio of means the claim is about, hence a sensitivity analysis only.
    """
    import bambi as bmb

    d = _valid(df if outcome in df else derive(df)).dropna(subset=[outcome]).copy()
    d["treated"] = (d["arm"] == ARMS[1]).astype(int)
    d["y"] = d[outcome].astype(int)
    model = bmb.Model("y ~ treated + C(model) + (1|question)", d, family="negativebinomial")
    fit = model.fit(draws=draws, tune=tune, chains=chains, cores=1, random_seed=seed, progressbar=False)
    post = np.sort(np.exp(fit.posterior["treated"].to_numpy().ravel()))
    k = int(np.ceil(0.95 * len(post)))  # shortest interval holding 95 % of the draws
    i = int(np.argmin(post[k - 1 :] - post[: len(post) - k + 1]))
    lo, hi = post[i], post[i + k - 1]
    return {"est": float(np.median(post)), "ci95": (float(lo), float(hi)), "method": "nb_glmm"}
