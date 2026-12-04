"""The four pre-specified figures of analysis-plan.md, rendered from an S5 frame (simulated or real) with matplotlib.

Palette and marks follow the dataviz skill's reference instance (light mode): categorical slot 1
blue for the treated arm, slot 2 orange for the control; thin marks, a legend for two series,
recessive grid, text in text inks. Every pre-specified outcome is shown, nulls included. A
two-level interval: thick = 90 %, thin = 95 % (of the battery's primary interval).

    figures.py --scenario h0 --seed 1 --out out/       render the four figures on a simulated dataset
"""

from __future__ import annotations

import argparse
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402
import pandas as pd  # noqa: E402

import estimators as E  # noqa: E402

BLUE, ORANGE = "#257de0", "#f47230"  # categorical slots 1 and 2
INK, MUTED, GRID, BAND = "#191919", "#666666", "#e4e4e4", "#ececec"
ROWS = [("q1", "file reads (Q1)", "file_reads"), ("q3", "tokens (Q3)", "tokens"), ("q4", "md characters read (Q4)", "md_chars_read"), ("q5", "whole md reads (Q5)", "whole_md_reads"), (None, "turns", "turns"), (None, "wall time", "wall_ms"), (None, "search ops", "search_calls")]
SESOI_OF = {"file_reads": 0.85, "tokens": 0.90, "md_chars_read": 0.90, "whole_md_reads": 0.90}


def _style(ax) -> None:
    ax.grid(axis="x", color=GRID, lw=0.6)
    ax.set_axisbelow(True)
    for side in ("top", "right", "left"):
        ax.spines[side].set_visible(False)
    ax.spines["bottom"].set_color(MUTED)
    ax.tick_params(colors=MUTED, length=0, labelsize=9)


def _interval(ax, y: float, r: dict, color: str = BLUE, alpha: float = 1.0) -> None:
    ax.plot(r["ci95"], [y, y], color=color, lw=1.2, solid_capstyle="round", alpha=alpha)
    ax.plot(r["ci90"], [y, y], color=color, lw=3.5, solid_capstyle="round", alpha=alpha)
    ax.plot([r["est"]], [y], "o", ms=6, mfc=color, mec="white", mew=1.5, alpha=alpha)


READING = {"benefit": "wholly below SESOI", "small_benefit": "below 1, above SESOI", "damage": "above 1", "equivalent": "inside the SESOI band", "inconclusive": "inconclusive"}


def reading(r: dict, sesoi: float | None) -> str:
    """Plain reading of a ratio row: the pattern table's own rule (`estimators.reads_state`); rows with no SESOI have none."""
    return "no SESOI: interval shown" if sesoi is None else READING[E.reads_state(r, sesoi)]


def forest_ratios(ratios: dict[str, dict], path: Path, title: str) -> None:
    """Figure 1: the ratios of means (log axis), SESOI marks per row, reading at the right (the pattern table's rule)."""
    fig, ax = plt.subplots(figsize=(8.4, 4.2), dpi=150)
    for i, (_, label, name) in enumerate(ROWS):
        y = len(ROWS) - i
        s = SESOI_OF.get(name)
        if s:
            ax.plot([s, s], [y - 0.3, y + 0.3], color=MUTED, lw=1, ls=(0, (3, 2)))
            ax.plot([1 / s, 1 / s], [y - 0.3, y + 0.3], color=MUTED, lw=1, ls=(0, (3, 2)))
        _interval(ax, y, ratios[name])
        ax.text(1.02, y, reading(ratios[name], s), transform=ax.get_yaxis_transform(), va="center", fontsize=8, color=MUTED)
    ax.axvline(1, color=INK, lw=0.8)
    ax.set_xscale("log")
    ax.set_xticks([0.6, 0.7, 0.85, 1, 1.2, 1.5], ["0.6", "0.7", "0.85", "1", "1.2", "1.5"])
    ax.set_xlim(0.55, 1.7)
    ax.set_yticks(range(len(ROWS), 0, -1), [r[1] for r in ROWS], color=INK, fontsize=9)
    ax.set_xlabel("ratio of means, md sections over base (dashed: SESOI and its inverse)", color=MUTED, fontsize=9)
    ax.set_title(title, loc="left", fontsize=10, color=INK)
    _style(ax)
    fig.subplots_adjust(right=0.74, left=0.22, bottom=0.16, top=0.9)
    fig.savefig(path)
    plt.close(fig)


def success_rd(q2: dict, q6: dict, path: Path, title: str, q6_clusters: int) -> None:
    """Figure 2: the success risk difference (all questions, and code answers) against the margins.

    Q6 rests on few clusters (the code-answer questions, df = clusters - 1): it is drawn hollow and
    labelled a descriptive safety signal. Its interval is the primary method's, so a t interval, not a degenerate quantile.
    """
    fig, ax = plt.subplots(figsize=(7.8, 2.9), dpi=150)
    for y, r, margin, hollow in ((2, q2, -0.05, False), (1, q6, -0.10, True)):
        ax.plot([margin, margin], [y - 0.3, y + 0.3], color=ORANGE, lw=1.5)
        ax.text(margin, y + 0.38, f"margin {100 * margin:.0f} pp", color=MUTED, fontsize=8, ha="center")
        _interval(ax, y, r, alpha=0.55 if hollow else 1.0)
    ax.text(0.01, 0.68, f"{q6_clusters} clusters, df = {q6_clusters - 1}: descriptive safety signal", transform=ax.get_yaxis_transform(), va="center", fontsize=8, color=MUTED)
    ax.axvline(0, color=INK, lw=0.8)
    ax.set_yticks([2, 1], ["all questions (Q2)", "code answers only (Q6)"], color=INK, fontsize=9)
    ax.set_ylim(0.5, 2.8)
    ax.xaxis.set_major_formatter(lambda v, _: f"{100 * v:.0f}")
    ax.set_xlabel("risk difference, percentage points (thick 90 %, thin 95 %)", color=MUTED, fontsize=9)
    ax.set_title(title, loc="left", fontsize=10, color=INK)
    _style(ax)
    fig.tight_layout()
    fig.savefig(path)
    plt.close(fig)


def forest_strata(df: pd.DataFrame, path: Path, title: str, rng: np.random.Generator) -> None:
    """Figure 3: the Q1 ratio per stratum, per source and per model (each its own question bootstrap)."""
    d = E.derive(df)
    groups = [("stratum", s) for s in ("deep_md", "shallow_md", "code_answer")] + [("source", s) for s in ("paper", "report", "code")] + [("model", m) for m in sorted(d["model"].unique())]
    fig, ax = plt.subplots(figsize=(8.4, 4.6), dpi=150)
    for i, (col, level) in enumerate(groups):
        y = len(groups) - i
        r = E.cluster_bootstrap_ratio(d[d[col] == level], "file_reads", rng=rng)
        _interval(ax, y, r)
    ax.axvline(1, color=INK, lw=0.8)
    ax.axvline(0.85, color=MUTED, lw=1, ls=(0, (3, 2)))
    ax.set_xscale("log")
    ax.set_xticks([0.4, 0.6, 0.85, 1, 1.5, 2.5], ["0.4", "0.6", "0.85", "1", "1.5", "2.5"])
    ax.minorticks_off()  # the log axis otherwise labels a minor tick "2 x 10^0"
    ax.set_yticks(range(len(groups), 0, -1), [f"{c}: {lv.split('/')[-1]}" for c, lv in groups], color=INK, fontsize=9)
    ax.set_xlabel("file reads, ratio of means (dashed: SESOI 0.85)", color=MUTED, fontsize=9)
    fig.suptitle(title, x=0.01, ha="left", fontsize=10, color=INK)  # long model labels push an axes title off the figure
    _style(ax)
    fig.tight_layout()
    fig.savefig(path)
    plt.close(fig)


def paired_dots(df: pd.DataFrame, path: Path, title: str) -> None:
    """Figure 4: every question, mean file reads in each arm joined by a line, questions grouped by stratum."""
    d = E.derive(df)
    d = d[d["integrity"] == "valid"]
    m = d.groupby(["stratum", "question", "arm"])["file_reads"].mean().unstack("arm").reset_index()
    m["order"] = m["stratum"].map({"deep_md": 0, "shallow_md": 1, "code_answer": 2})
    m = m.sort_values(["order", "question"]).reset_index(drop=True)
    fig, ax = plt.subplots(figsize=(9.6, 3.6), dpi=150)
    x = np.arange(len(m))
    for xi, a, b in zip(x, m[E.ARMS[0]], m[E.ARMS[1]], strict=True):
        ax.plot([xi, xi], [a, b], color=GRID, lw=1.5, zorder=1)
    ax.scatter(x, m[E.ARMS[0]], s=28, color=ORANGE, edgecolor="white", linewidth=1, zorder=2, label="colgrep-base")
    ax.scatter(x, m[E.ARMS[1]], s=28, color=BLUE, edgecolor="white", linewidth=1, zorder=3, label="colgrep-with-md-matches")
    for edge in np.flatnonzero(np.diff(m["order"]) != 0):
        ax.axvline(edge + 0.5, color=MUTED, lw=0.6)
    ax.set_xticks(x, [q.replace("-", " ") for q in m["question"]], rotation=90, fontsize=7, color=MUTED)
    ax.set_ylabel("mean file reads per run", color=MUTED, fontsize=9)
    ax.set_title(title, loc="left", fontsize=10, color=INK)
    ax.legend(frameon=False, fontsize=8, loc="upper right")
    _style(ax)
    ax.grid(axis="x", visible=False)
    ax.grid(axis="y", color=GRID, lw=0.6)
    fig.tight_layout()
    fig.savefig(path)
    plt.close(fig)


def render_all(df: pd.DataFrame, out: Path, prefix: str, label: str, seed: int = 0) -> dict:
    """Run the battery on ``df`` and write the four figures as ``<prefix>_fig{1..4}.png``; returns the battery result."""
    out.mkdir(parents=True, exist_ok=True)
    rng = np.random.default_rng(seed)
    res = E.run_battery(df, rng, descriptive=True)
    ratios = {**{v: res["results"][k] for k, v in (("q1", "file_reads"), ("q3", "tokens"), ("q4", "md_chars_read"), ("q5", "whole_md_reads"))}, **res["descriptive"]}
    forest_ratios(ratios, out / f"{prefix}_fig1.png", f"Ratios of means, {label}")
    success_rd(res["results"]["q2"], res["results"]["q6"], out / f"{prefix}_fig2.png", f"Success risk difference, {label}", q6_clusters=int(df.loc[df["stratum"] == "code_answer", "question"].nunique()))
    forest_strata(df, out / f"{prefix}_fig3.png", f"File reads by stratum, source and model, {label}", rng)
    paired_dots(df, out / f"{prefix}_fig4.png", f"Every question, {label}")
    return res


def main(argv: list[str] | None = None) -> int:
    import simulate

    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--scenario", default="h0", choices=sorted(simulate.SCENARIOS))
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--out", type=Path, default=Path(__file__).parent / "out")
    args = parser.parse_args(argv)
    df = simulate.simulate(args.scenario, 24, args.seed)
    res = render_all(df, args.out, args.scenario, f"simulated {args.scenario}, seed {args.seed}", args.seed)
    print(args.scenario, res["pattern"], {k: (round(v["est"], 3), [round(x, 3) for x in v["ci95"]]) for k, v in res["results"].items()})
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
