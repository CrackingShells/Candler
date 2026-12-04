"""Simulator of the known-truth run: S5 datasets from a generator that is not the analysis model.

Counts are lognormal-Poisson mixtures with zero inflation; question difficulty is heavy tailed
(t with 3 df on the log scale for counts, on the logit scale for success), clipped at 4 on the log
scale so that its mean exists; the arm effect enters as a multiplier that is mean-one noisy
across questions; models have fixed effects; success is Bernoulli with question and model effects
on the logit scale. The analysis resamples questions and never assumes any of this.

Every simulated quantity has a TRUE value computed from the generator's parameters, not from
a large simulation (``truth``). Baseline sizes below are placeholders until the dry run
replaces them; the single calibrated parameter is the question-by-arm spread of the token
family (``NOISE[...]["tau"]["tokens"]``), set so that the SE of the token ratio is about 0.059 at 24 questions:
LightOn HF post, 24.6 % [16, 32] at 52 questions x 3 runs, SE = 8 / 2 = 4 points, times
sqrt(52 / 24) = 0.059 (analysis-plan.md, assumptions table).
"""

from __future__ import annotations

from functools import cache

import numpy as np
import pandas as pd
from scipy import optimize, special, stats

from export import ARMS, ROLE_SOURCES, SHOWN_KEYS, column, columns

MODELS = ["Qwen/Qwen3.8-27B", "google/gemma-4-26B-A4B-it", "deepseek-ai/DeepSeek-V4-Flash", "nvidia/NVIDIA-Nemotron-3.5-Super-VL-120B-A12B", "XiaomiMiMo/MiMo-V2.6-Pro-RL"]
REPLICATES = 3
STRATA_24 = {("paper", "deep_md"): 6, ("paper", "shallow_md"): 2, ("report", "deep_md"): 6, ("report", "shallow_md"): 2, ("code", "deep_md"): 2, ("code", "shallow_md"): 2, ("code", "code_answer"): 4}  # analysis-plan.md strata
STRATUM_NAMES = ["deep_md", "shallow_md", "code_answer"]
DEPTH_TAG = {"deep_md": "deep", "shallow_md": "shallow", "code_answer": "code"}

# --- parameters. SOURCE for each: "plan" = analysis-plan.md; "assumed" = a placeholder for the dry run to replace.
MODEL_SHARE = np.array([0.30, 0.20, 0.20, 0.15, 0.15])  # assumed: model 0 carries 30 % of the reads (one-model scenario)
MODEL_MULT = MODEL_SHARE * len(MODELS)  # count multipliers, mean 1
SIGMA_QUESTION = 0.45  # assumed: sd of the log difficulty of a question (t3, clipped at 4)
CLIP = 4.0
SIGMA_BLOCK = 0.30  # assumed: sd of the log effect of a (question, model) block, shared by both arms and all replicates
# Noise sets (run-level log sd, question x arm log sd, zero-inflation share), per family. "lighton" is the primary set: the
# token ratio is calibrated to SE 0.059 at 24 questions (see the docstring), and the event and md-character families to the
# same SE (0.059 and 0.059 by trial at 24 questions); the md whole reads are a small count whose Poisson floor is above it
# (about 0.08). "heavy" is the sensitivity set: rougher counts (SE of the read ratio about 0.082, md characters 0.14).
NOISE = {
    "lighton": dict(
        sigma_run={"events": 0.3, "chars": 0.3, "tokens": 0.30, "search": 0.4, "roles": 0.3},
        tau={"events": 0.18, "chars": 0.10, "tokens": 0.195, "search": 0.20, "roles": 0.0},
        zi={"events": 0.10, "chars": 0.10, "tokens": 0.0, "search": 0.05, "roles": 0.10},
    ),
    "heavy": dict(
        sigma_run={"events": 0.5, "chars": 0.6, "tokens": 0.30, "search": 0.4, "roles": 0.3},
        tau={"events": 0.25, "chars": 0.30, "tokens": 0.195, "search": 0.20, "roles": 0.0},
        zi={"events": 0.20, "chars": 0.25, "tokens": 0.0, "search": 0.05, "roles": 0.10},
    ),
}
SUCCESS_ALPHA = {"deep_md": 0.2, "shallow_md": 1.1, "code_answer": 1.4}  # assumed baseline logits (p about 0.55 / 0.75 / 0.80)
SUCCESS_MODEL = np.array([0.5, -0.5, 0.3, 0.0, -0.3])  # assumed
SIGMA_SUCCESS = 1.2  # assumed: sd of the question effect on the logit scale (t3)
SIGMA_QUESTION_ARM = 0.5  # assumed, conservative: sd of the question x arm effect on the logit scale (sections help some questions and hurt others)
SUCCESS_MODEL_ARM = np.array([0.3, -0.3, 0.2, -0.2, 0.0])  # assumed, sums to zero: the model x arm effect on the logit scale (the treated arm suits some models better)
ATTRITION = 0.03  # assumed share of invalid runs (dry run pending)

EVENT_BASE = {  # assumed mean read events per run in the control arm, by stratum
    "deep_md": {"md_whole": 2.2, "md_partial": 0.9, "code_whole": 0.5, "code_partial": 0.4, "other_whole": 0.3, "other_partial": 0.1},
    "shallow_md": {"md_whole": 1.2, "md_partial": 0.8, "code_whole": 0.5, "code_partial": 0.4, "other_whole": 0.3, "other_partial": 0.1},
    "code_answer": {"md_whole": 0.5, "md_partial": 0.3, "code_whole": 1.6, "code_partial": 1.2, "other_whole": 0.3, "other_partial": 0.1},
}
TOOL_SHARE = {"read_tool": 0.55, "bash": 0.45}  # assumed split of each event kind between the two tools
CHARS_BASE = {  # assumed mean characters shown per run, control arm: (md, code, other) for read, search, list
    "deep_md": {"read": (60000, 6000, 1000), "search": (3000, 3000, 500), "list": (200, 200, 200)},
    "shallow_md": {"read": (20000, 6000, 1000), "search": (2000, 3000, 500), "list": (200, 200, 200)},
    "code_answer": {"read": (5000, 20000, 1000), "search": (500, 8000, 500), "list": (200, 200, 200)},
}
TOKEN_BASE = {  # assumed mean per run, control arm: in, out, cache creation, cache read; then turns, wall ms, search calls, cost usd
    "deep_md": dict(tok_in=160000, tok_out=9000, tok_cache_creation=40000, tok_cache_read=600000, turns=20, wall_ms=150000, search_calls=6, cost_usd=0.9),
    "shallow_md": dict(tok_in=120000, tok_out=7000, tok_cache_creation=30000, tok_cache_read=450000, turns=16, wall_ms=120000, search_calls=5, cost_usd=0.7),
    "code_answer": dict(tok_in=110000, tok_out=6000, tok_cache_creation=30000, tok_cache_read=400000, turns=16, wall_ms=120000, search_calls=5, cost_usd=0.7),
}
ROLE_BASE = {"table": 12.0, "classifier": 1.5, "unparsed": 0.3}  # assumed

# --- scenarios. Targets are POOLED ratios (the estimands) or risk differences; effects sit where `where` says.
DEFAULT = dict(reads=None, tokens=None, chars=None, whole=None, where="deep", rd_deep=0.0, rd_shallow=0.0, rd_code=0.0, ceiling=False)
SCENARIOS: dict[str, dict] = {
    "h0": {},
    "h0_margin": dict(rd_deep=-0.04, rd_shallow=-0.04, rd_code=-0.10),  # RD exactly on both margins: -5 pp overall, -10 pp on code answers
    "sesoi_q1": dict(reads=0.85),
    "sesoi_q3": dict(tokens=0.90),
    "sesoi_q4": dict(chars=0.90),
    "sesoi_q5": dict(whole=0.90),
    "sesoi_all": dict(reads=0.85, tokens=0.90, chars=0.90, whole=0.90),
    "uniform": dict(reads=0.85, where="uniform"),  # same pooled Q1, no deep-md concentration (Q7 reads 1)
    "one_model": dict(reads=0.82, where="model0"),  # the whole effect in one model, 30 % of the reads
    "displacement": dict(reads=0.80, rd_code=-0.15),  # fewer reads, and code answers lose 15 pp
    "ceiling": dict(reads=0.80, ceiling=True),  # success near 0.98 in both arms
}
for _r in (0.95, 0.90, 0.80, 0.75, 0.70):
    SCENARIOS[f"sweep_r{int(round(_r * 100))}"] = dict(reads=_r, tokens=_r, chars=_r, whole=_r)  # all four ratios at the same value
SCENARIOS["sweep_r85"] = SCENARIOS["sesoi_all"]
for _d in (5, 3, 2, 0, -2):  # the same true RD in every stratum, percentage points
    SCENARIOS[f"sweep_rd{_d:+d}"] = dict(rd_deep=_d / 100, rd_shallow=_d / 100, rd_code=_d / 100)


def spec(name: str) -> dict:
    return {**DEFAULT, **SCENARIOS[name]}


# ------------------------------------------------------------------------------- design


def design(n_questions: int) -> pd.DataFrame:
    """One row per question: id, source, stratum, scaled from the 24-question strata."""
    scale = n_questions / 24
    rows = []
    for (source, stratum), n in STRATA_24.items():
        k = n * scale
        if k != int(k):
            raise ValueError(f"{n_questions} questions do not scale the strata to whole numbers")
        rows += [(f"{source}-{DEPTH_TAG[stratum]}-{i + 1:02d}", source, stratum) for i in range(int(k))]
    return pd.DataFrame(rows, columns=["question", "source", "stratum"])


@cache
def _clip_t_norm(sigma: float) -> float:
    """E[exp(sigma * clip(T3))], by midpoint quantiles: the normaliser that makes the difficulty mean one."""
    u = stats.t.ppf((np.arange(40000) + 0.5) / 40000, 3)
    return float(np.exp(sigma * np.clip(u, -CLIP, CLIP)).mean())


# ------------------------------------------------------------------------------- effects and truth


def _hit(where: str, stratum: str, model: int) -> bool:
    return stratum == "deep_md" if where == "deep" else model == 0 if where == "model0" else True


def _ratio(n: dict[str, int], where: str, parts: list[tuple[dict[str, float], float]], strata: tuple[str, ...] = tuple(STRATUM_NAMES)) -> float:
    """Pooled treated-over-control ratio of a measure made of ``parts``: (baseline by stratum, multiplier inside the touched cells)."""
    num = den = 0.0
    for s in strata:
        for m, w in enumerate(MODEL_SHARE):
            for base, mult in parts:
                num += n[s] * w * base[s] * (mult if _hit(where, s, m) else 1.0)
                den += n[s] * w * base[s]
    return num / den


def _rho(n: dict[str, int], where: str, base: dict[str, float], ratio: float) -> float:
    """The multiplier inside the touched cells that gives the POOLED ratio ``ratio`` for a one-part measure (ratio is linear in it)."""
    at_zero = _ratio(n, where, [(base, 0.0)])
    rho = (ratio - at_zero) / (1 - at_zero)
    if rho <= 0:
        raise ValueError(f"pooled ratio {ratio} cannot be reached with the effect at {where!r}")
    return rho


def _strata_n(n_questions: int) -> dict[str, int]:
    return design(n_questions)["stratum"].value_counts().to_dict()


def _event_parts(whole_mult: float, other_mult: float) -> list[tuple[dict[str, float], float]]:
    whole = {s: EVENT_BASE[s]["md_whole"] for s in STRATUM_NAMES}
    other = {s: sum(v for k, v in EVENT_BASE[s].items() if k != "md_whole") for s in STRATUM_NAMES}
    return [(whole, whole_mult), (other, other_mult)]


def multipliers(name: str, n_questions: int) -> dict[str, float]:
    """The multipliers inside the touched cells: ``events_md_whole``, ``events_other``, ``tokens``, ``chars_md``.

    ``whole`` (the md whole reads) is solved first; ``reads`` then fixes the multiplier of the other
    read events so that the pooled ratio of all read events is as asked. With ``reads`` alone every read event gets the same multiplier.
    """
    sc, n, where = spec(name), _strata_n(n_questions), spec(name)["where"]
    out = {"events_md_whole": 1.0, "events_other": 1.0, "tokens": 1.0, "chars_md": 1.0}
    whole = {s: EVENT_BASE[s]["md_whole"] for s in STRATUM_NAMES}
    if sc["whole"] is not None:
        out["events_md_whole"] = _rho(n, where, whole, sc["whole"])
    if sc["reads"] is not None:
        other_at_zero = _ratio(n, where, _event_parts(out["events_md_whole"], 0.0))
        other_at_one = _ratio(n, where, _event_parts(out["events_md_whole"], 1.0))
        if sc["whole"] is None:
            out["events_md_whole"] = out["events_other"] = _rho(n, where, {s: sum(EVENT_BASE[s].values()) for s in STRATUM_NAMES}, sc["reads"])
        else:
            out["events_other"] = (sc["reads"] - other_at_zero) / (other_at_one - other_at_zero)
    if sc["tokens"] is not None:
        out["tokens"] = _rho(n, where, {s: TOKEN_BASE[s]["tok_in"] + TOKEN_BASE[s]["tok_out"] for s in STRATUM_NAMES}, sc["tokens"])
    if sc["chars"] is not None:
        out["chars_md"] = _rho(n, where, {s: CHARS_BASE[s]["read"][0] for s in STRATUM_NAMES}, sc["chars"])
    return out


@cache
def _logit_grid(sigma: float) -> np.ndarray:
    return sigma * stats.t.ppf((np.arange(4000) + 0.5) / 4000, 3)


@cache
def _success_shift(stratum: str, target_rd: float, ceiling: bool) -> float:
    """The logit shift of the treated arm that makes the stratum's mean risk difference equal ``target_rd``.

    The mean is taken over the t3 question effect, the normal question x arm effect (Gauss-Hermite
    nodes) and the five models with their fixed model and model x arm effects.
    """
    base = SUCCESS_ALPHA[stratum] + (3.0 if ceiling else 0.0)
    nodes, weights = np.polynomial.hermite_e.hermegauss(41)
    weights = weights / weights.sum()
    eta0 = base + SUCCESS_MODEL[:, None, None] + _logit_grid(SIGMA_SUCCESS)[None, :, None] + 0 * nodes[None, None, :]
    inter = SUCCESS_MODEL_ARM[:, None, None] + SIGMA_QUESTION_ARM * nodes[None, None, :]
    w = np.broadcast_to(weights[None, None, :], eta0.shape)
    p0 = special.expit(eta0)
    return float(optimize.brentq(lambda shift: np.average(special.expit(eta0 + inter + shift) - p0, weights=w) - target_rd, -12, 12))


RD_KEY = {"deep_md": "rd_deep", "shallow_md": "rd_shallow", "code_answer": "rd_code"}


def truth(name: str, n_questions: int) -> dict[str, float]:
    """True values of the estimands under the generator: ``q1``, ``q3``, ``q4``, ``q5`` ratios, ``q2``, ``q6`` risk differences, ``q7``."""
    sc, n, mult = spec(name), _strata_n(n_questions), multipliers(name, n_questions)
    where = sc["where"]
    reads = lambda strata: _ratio(n, where, _event_parts(mult["events_md_whole"], mult["events_other"]), strata)  # noqa: E731
    whole = {s: EVENT_BASE[s]["md_whole"] for s in STRATUM_NAMES}
    out = {
        "q1": reads(tuple(STRATUM_NAMES)),
        "q3": _ratio(n, where, [({s: TOKEN_BASE[s]["tok_in"] + TOKEN_BASE[s]["tok_out"] for s in STRATUM_NAMES}, mult["tokens"])]),
        "q4": _ratio(n, where, [({s: CHARS_BASE[s]["read"][0] for s in STRATUM_NAMES}, mult["chars_md"])]),
        "q5": _ratio(n, where, [(whole, mult["events_md_whole"])]),
        "q7": reads(("deep_md",)) / reads(("shallow_md", "code_answer")),
        "q2": sum(n[s] * sc[RD_KEY[s]] for s in STRATUM_NAMES) / sum(n.values()),
        "q6": sc["rd_code"],
    }
    return out


# ------------------------------------------------------------------------------- generator


def _lognormal_mean_one(rng: np.random.Generator, sigma: float, size) -> np.ndarray:
    return np.exp(rng.normal(-sigma**2 / 2, sigma, size)) if sigma else np.ones(size)


def simulate(name: str, n_questions: int = 24, seed: int = 0, noise: str = "lighton") -> pd.DataFrame:
    """One S5 dataset (the columns of ``export.columns()``) of scenario ``name``: 5 models x 2 arms x 3 replicates per question."""
    nz = NOISE[noise]
    sc, mult = spec(name), multipliers(name, n_questions)
    rng = np.random.default_rng(seed)
    qs = design(n_questions)
    nq, nm = len(qs), len(MODELS)
    grid = pd.MultiIndex.from_product([range(nq), range(nm), range(2), range(1, REPLICATES + 1)], names=["q", "m", "arm", "replicate"]).to_frame(index=False)
    q, m, arm = grid["q"].to_numpy(), grid["m"].to_numpy(), grid["arm"].to_numpy()
    stratum = qs["stratum"].to_numpy()[q]
    s_idx = np.array([STRATUM_NAMES.index(s) for s in qs["stratum"]])[q]
    treated = arm == 1
    touched = np.array([_hit(sc["where"], st, mi) for st, mi in zip(stratum, m)]) & treated
    n_run = len(grid)

    difficulty = np.exp(SIGMA_QUESTION * np.clip(rng.standard_t(3, nq), -CLIP, CLIP)) / _clip_t_norm(SIGMA_QUESTION)
    z = {f: rng.normal(size=nq) for f in nz["tau"]}  # the question x arm standard normal, per family
    block = {f: _lognormal_mean_one(rng, SIGMA_BLOCK, (nq, nm)) for f in nz["tau"]}

    def draw(family: str, mean: np.ndarray, count: bool = True, shared: np.ndarray | None = None) -> np.ndarray:
        """Zero-inflated lognormal-Poisson (or lognormal) draws with the given mean per run, effect multipliers already in."""
        tau = nz["tau"][family]
        inter = np.where(treated, np.exp(tau * z[family][q] - tau**2 / 2), 1.0)
        eps = shared if shared is not None else _lognormal_mean_one(rng, nz["sigma_run"][family], n_run)
        mu = mean * MODEL_MULT[m] * difficulty[q] * block[family][q, m] * eps * inter
        if not count:
            return mu
        pi = nz["zi"][family]
        return np.where(rng.random(n_run) < pi, 0, rng.poisson(mu / (1 - pi)))

    out: dict[str, np.ndarray] = {}
    for tool, tshare in TOOL_SHARE.items():
        for kind in ("md", "code", "other"):
            for extent in ("whole", "partial"):
                base = np.array([EVENT_BASE[s][f"{kind}_{extent}"] for s in STRATUM_NAMES])[s_idx] * tshare
                factor = np.where(touched, mult["events_md_whole"] if (kind, extent) == ("md", "whole") else mult["events_other"], 1.0)
                out[column("ev", f"{tool}.{kind}.{extent}")] = draw("events", base * factor)
    for key in SHOWN_KEYS:
        role, kind = key.split(".")
        k = ("md", "code", "other").index(kind)
        base = np.array([CHARS_BASE[s][role][k] for s in STRATUM_NAMES])[s_idx]
        factor = np.where(touched, mult["chars_md"], 1.0) if key == "read.md" else 1.0
        out[column("chars", key)] = draw("chars", base * factor)
    shared_tokens = _lognormal_mean_one(rng, nz["sigma_run"]["tokens"], n_run)
    factor = np.where(touched, mult["tokens"], 1.0)
    for col in ("tok_in", "tok_out", "tok_cache_creation", "tok_cache_read", "turns", "wall_ms"):
        base = np.array([TOKEN_BASE[s][col] for s in STRATUM_NAMES])[s_idx]
        out[col] = draw("tokens", base * factor, shared=shared_tokens)
    out["cost_usd"] = np.round(draw("tokens", np.array([TOKEN_BASE[s]["cost_usd"] for s in STRATUM_NAMES])[s_idx] * factor, count=False, shared=shared_tokens), 4)
    out["search_calls"] = draw("search", np.array([TOKEN_BASE[s]["search_calls"] for s in STRATUM_NAMES])[s_idx])
    for src in ROLE_SOURCES:
        out[f"rolesrc_{src}"] = draw("roles", np.full(n_run, ROLE_BASE[src]))

    shift = {s: _success_shift(s, sc[RD_KEY[s]], sc["ceiling"]) for s in STRATUM_NAMES}
    u = SIGMA_SUCCESS * rng.standard_t(3, nq)
    qa = SIGMA_QUESTION_ARM * rng.normal(size=nq)
    eta = np.array([SUCCESS_ALPHA[s] + (3.0 if sc["ceiling"] else 0.0) for s in STRATUM_NAMES])[s_idx] + SUCCESS_MODEL[m] + u[q] + np.where(treated, np.array([shift[s] for s in STRATUM_NAMES])[s_idx] + SUCCESS_MODEL_ARM[m] + qa[q], 0.0)
    correct = (rng.random(n_run) < special.expit(eta)).astype(int)
    out["answer_correct"] = correct
    out["located_file"] = (rng.random(n_run) < special.expit(eta + 1.5)).astype(int)
    out["file_f1"] = np.where(correct == 1, rng.beta(8, 2, n_run), rng.beta(2, 6, n_run)).round(4)
    out["line_jaccard"] = np.where(correct == 1, rng.beta(5, 3, n_run), rng.beta(1.5, 6, n_run)).round(4)
    out["hedged"] = np.zeros(n_run, dtype=int)  # S3 v2 descriptive column; no draw, so every simulated result is unchanged
    out["termination"] = np.full(n_run, "submitted")  # descriptive column, no draw: every simulated result is unchanged

    df = pd.DataFrame(out)
    df.insert(0, "question", qs["question"].to_numpy()[q])
    df.insert(1, "model", np.array(MODELS)[m])
    df.insert(2, "arm", np.array(ARMS)[arm])
    df.insert(3, "replicate", grid["replicate"].to_numpy())
    df.insert(4, "stratum", stratum)
    df.insert(5, "source", qs["source"].to_numpy()[q])
    df.insert(6, "integrity", np.where(rng.random(n_run) < ATTRITION, "invalid", "valid"))
    return df[columns()]
