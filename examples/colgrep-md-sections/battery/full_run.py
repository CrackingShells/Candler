"""Full-run battery driver: the frozen battery and figures on the export, then two sensitivity rows.

usage (from battery/): uv run [--extra glmm] python full_run.py full/full_run.csv out [--glmm]
Writes <out>/real.json and <out>/real_fig{1..4}.png (committed copies: ../leaves/full_run_*). Adds descriptive rows
outside the family: the other success measures, terminations, per-stratum ratios and per-model success.
"""
import json, sys, time
from pathlib import Path

import numpy as np
import pandas as pd

sys.path.insert(0, ".")
import estimators as E  # noqa: E402
import figures as F  # noqa: E402

# (question, model, arm, replicate) of the 7 retried wall kills and the 1 replicate with no valid run (leaf §Run)
WALL_KILLS = [
    ("code-code-02", "google/gemma-4-26B-A4B-it", "colgrep-base", 3),
    ("report-deep-08", "google/gemma-4-26B-A4B-it", "colgrep-base", 2),
    ("code-shallow-01", "google/gemma-4-26B-A4B-it", "colgrep-base", 2),
    ("paper-deep-03", "google/gemma-4-26B-A4B-it", "colgrep-base", 3),  # both attempts killed: no valid run
    ("code-deep-02", "google/gemma-4-26B-A4B-it", "colgrep-with-md-matches", 3),
    ("code-shallow-01", "google/gemma-4-26B-A4B-it", "colgrep-with-md-matches", 2),
]


def jsonable(o):
    if isinstance(o, dict):
        return {str(k): jsonable(v) for k, v in o.items()}
    if isinstance(o, (list, tuple)):
        return [jsonable(v) for v in o]
    if isinstance(o, (np.floating, np.integer)):
        return o.item()
    if isinstance(o, np.bool_):
        return bool(o)
    if isinstance(o, np.ndarray):
        return jsonable(o.tolist())
    return o


def wall_kills_as_failures(df: pd.DataFrame) -> tuple[pd.DataFrame, int]:
    d = df.copy()
    hit = 0
    for q, m, arm, rep in WALL_KILLS:
        sel = (d["question"] == q) & (d["model"] == m) & (d["arm"] == arm) & (d["replicate"] == rep)
        assert sel.sum() == 1, (q, m, arm, rep, int(sel.sum()))
        if d.loc[sel, "integrity"].iloc[0] != "valid":  # no valid run: a failure with no counts, so Q1/Q3-Q5 are untouched
            prim = [c for c in d.columns if c.startswith(("ev_", "chars_", "tok_", "rolesrc_"))] + ["search_calls", "turns", "wall_ms", "cost_usd", "file_f1", "line_jaccard"]
            d.loc[sel, prim] = np.nan  # derive() rebuilds every ratio outcome from these primitives
            d.loc[sel, "integrity"] = "valid"
        d.loc[sel, ["answer_correct", "located_file"]] = 0
        hit += 1
    return d, hit


def main() -> int:
    export, out = Path(sys.argv[1]), Path(sys.argv[2])
    df = pd.read_csv(export, na_values=["NA"])
    t0 = time.time()
    res = F.render_all(df, out, "real", "full run, 48 questions, 1,440 runs", seed=0)
    t1 = time.time()
    res["permutation_p"] = E.permutation_p(E.derive(df), ["file_reads", "tokens", "md_chars_read", "whole_md_reads"], E.B_DEFAULT, np.random.default_rng(1))
    sens, n = wall_kills_as_failures(df)
    s = E.run_battery(sens, np.random.default_rng(0))
    res["sensitivity_wall_kills"] = {"rows_changed": n, "q2": s["results"]["q2"], "q6": s["results"]["q6"], "decisions": s["decisions"], "pattern": s["pattern"]}
    res["sensitivity_read_tool_reads"] = res.get("descriptive", {}).get("read_tool_reads")
    d = E.derive(df)
    v = d[d["integrity"] == "valid"]
    # descriptive, outside the family: the other success measures, and where the success difference comes from
    d["capped"] = d["termination"].fillna("").str.startswith("capped").astype(float)
    res["descriptive_success_rd"] = {o: E.cluster_bootstrap_rd(d, o, rng=np.random.default_rng(0)) for o in ("located_file", "file_f1", "line_jaccard", "capped")}
    res["descriptive_success_rd"].update({f"answer_correct_{st}": E.cluster_bootstrap_rd(d[d["stratum"] == st], "answer_correct", rng=np.random.default_rng(0)) for st in ("deep_md", "shallow_md", "code_answer")})
    res["correct_when_not_capped"] = d[(d["integrity"] == "valid") & (d["capped"] == 0)].groupby("arm")["answer_correct"].mean().to_dict()
    res["termination"] = {t: {a: {"runs": int(len(g)), "correct": float(g["answer_correct"].mean())} for a, g in tg.groupby("arm")} for t, tg in v.groupby("termination")}
    res["by_stratum"] = {st: {o: E.cluster_bootstrap_ratio(d[d["stratum"] == st], o, rng=np.random.default_rng(0)) for o in ("file_reads", "whole_md_reads", "md_chars_read", "tokens", "turns")} for st in ("deep_md", "shallow_md", "code_answer")}
    res["by_model_correct"] = {m: g.groupby("arm")["answer_correct"].mean().to_dict() for m, g in v.groupby("model")}
    if "--glmm" in sys.argv:
        res["sensitivity_nb_glmm"] = E.nb_glmm(df)
    res["timing_s"] = {"battery_and_figures": round(t1 - t0, 1), "total": round(time.time() - t0, 1)}
    (out / "real.json").write_text(json.dumps(jsonable(res), indent=1))
    print("RESULT=OK", res["pattern"], res["timing_s"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
