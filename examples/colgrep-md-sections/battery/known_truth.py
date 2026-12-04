"""The known-truth run: the real battery on simulated S5 datasets whose truth is set (analysis-plan.md, section Known-truth run).

For every (scenario, number of questions, noise set) cell it simulates N datasets, validates each
against the study contract (in-process: ``study_contract.main(["check", ...])``), runs
``estimators.run_battery`` on it and tallies rejection rates, coverage, the pattern-table rows and
the SE of each ratio, each rate with its Wilson 95 % Monte Carlo interval. Results go to
``out/known_truth.json`` (git-ignored); ``--report`` prints them as the tables of the leaf report.

    known_truth.py --scenario h0 --n 200            one cell, printed
    known_truth.py --all [--workers 3]               the planned cells, resumable
    known_truth.py --report                          tables from out/known_truth.json
    known_truth.py --variance dry --all              the same cells with the dry run's spread at its upper confidence limit
                                                     (out/known_truth_dry.json; reads dry/dry_run.csv); --variance dry-point: the point estimates
"""

from __future__ import annotations

import argparse
import contextlib
import io
import json
import os
import time
import zlib
from multiprocessing import Pool
from pathlib import Path

import numpy as np
import pandas as pd
from scipy import stats

import estimators
import simulate
from export import write_csv

HERE = Path(__file__).resolve().parent
OUT = HERE / "out" / "known_truth.json"
MANIFEST = HERE / "contract" / "manifest.json"
N_SIMS = 2000
SWEEP_SIMS = 1000
PERMUTATIONS = 1000
RATIOS, RDS = ("q1", "q3", "q4", "q5", "q7"), ("q2", "q6")
RATES = ["q1_reject", "q1_below", "benefit", "q2_ni", "q2_superior", "q2_inferior", "raw_q3", "raw_q4", "raw_q5", "q3_reject", "q4_reject", "q5_reject", "q6_ni", "q6_harm"]
NULL_SCENARIOS = {"h0", "h0_margin"}
RATIO_SWEEP = {1.00: "h0", 0.95: "sweep_r95", 0.90: "sweep_r90", 0.85: "sweep_r85", 0.80: "sweep_r80", 0.75: "sweep_r75", 0.70: "sweep_r70"}
RD_SWEEP = {0.05: "sweep_rd+5", 0.03: "sweep_rd+3", 0.02: "sweep_rd+2", 0.0: "sweep_rd+0", -0.02: "sweep_rd-2", -0.05: "h0_margin"}


DRY_DATA = HERE / "dry" / "dry_run.csv"
DRY_FAMILIES = {"events": "file_reads", "chars": "md_chars_read", "tokens": "tokens", "search": "search_calls"}  # NOISE families and the derived column each is read from
DRY_LEVEL = 0.95  # one-sided confidence of the upper limits


def dry_noise(path: Path = DRY_DATA, level: float = DRY_LEVEL, point: bool = False) -> tuple[dict, dict]:
    """The `dry` noise set and its derivation: the dry run's spread per family, each at its one-sided upper confidence limit.

    On the log scale of the positive values, per family: ``sigma_run`` is the pooled within-cell sd between replicates (a cell is a
    question x model x arm; df = replicate pairs) and ``tau`` the sd across questions of the log ratio of the arms (the question x arm
    spread; df = questions - 1) after the run noise it contains (``sigma_run**2 / 2``) is taken out, floored at 0. The upper limit of a
    variance v on d df is ``v * d / chi2.ppf(1 - level, d)``; the run noise taken out of the tau limit is the point estimate. ``zi`` is
    the share of zeros. ``roles`` keeps the literature values (it feeds no test), as do the success parameters of ``simulate``.
    ``point`` takes the point estimates instead (the comparison that shows how much the limit costs). Returns (the NOISE entry, the derivation with point and upper values).
    """
    df = estimators.derive(pd.read_csv(path, na_values=["NA"]))
    df = df[df["integrity"] == "valid"]
    noise = {k: dict(v) for k, v in simulate.NOISE["lighton"].items()}
    info: dict = {"path": str(path.name), "runs": len(df), "questions": int(df["question"].nunique()), "level": level, "families": {}}
    for family, column in DRY_FAMILIES.items():
        pos = df[df[column] > 0].assign(logy=lambda t, c=column: np.log(t[c]))
        resid = pos.groupby(["question", "model", "arm"])["logy"].transform(lambda y: y - y.mean())
        dof = int(len(pos) - pos.groupby(["question", "model", "arm"]).ngroups)
        s2 = float((resid**2).sum() / dof)
        s2_up = s2 * dof / stats.chi2.ppf(1 - level, dof)
        by = pos.groupby(["question", "arm"])["logy"].mean().unstack("arm")
        d = (by[simulate.ARMS[1]] - by[simulate.ARMS[0]]).dropna()
        v, qdof = float(d.var(ddof=1)), len(d) - 1
        v_up = v * qdof / stats.chi2.ppf(1 - level, qdof)
        tau, tau_up = max(v - s2 / 2, 0.0) ** 0.5, max(v_up - s2 / 2, 0.0) ** 0.5
        sigma, spread = (s2**0.5, tau) if point else (s2_up**0.5, tau_up)
        noise["sigma_run"][family], noise["tau"][family], noise["zi"][family] = sigma, spread, float((df[column] == 0).mean())
        info["families"][family] = {"sigma_run": s2**0.5, "sigma_run_upper": s2_up**0.5, "sigma_run_df": dof, "tau": tau, "tau_upper": tau_up, "tau_df": qdof, "zero_share": noise["zi"][family]}
    return noise, info


def planned_cells(noise: str = "lighton", sweep_sims: int = SWEEP_SIMS, mde_only: bool = False) -> list[tuple[str, int, str, int]]:
    """(scenario, questions, noise, simulations): H0, the margin and the SESOI scenarios at 24 questions (2,000 each), the pattern scenarios (1,000), the sweeps at 24 and 36 (1,000)."""
    rule = ["h0", "h0_margin", "sesoi_q1", "sesoi_q3", "sesoi_q4", "sesoi_q5", "sesoi_all"]
    pattern = ["uniform", "one_model", "displacement", "ceiling"]
    sweeps = sorted({v for v in [*RATIO_SWEEP.values(), *RD_SWEEP.values()]} - {"h0", "h0_margin", "sesoi_all"} | {"sweep_r85"})
    if mde_only:  # only what the MDE tables read: the sweeps and the two nulls, at 24 and 36 questions
        return [(c, n, noise, sweep_sims) for n in (24, 36) for c in ("h0", "h0_margin", *sweeps)]
    cells = [(c, 24, noise, N_SIMS) for c in rule] + [(c, 24, noise, sweep_sims) for c in pattern]
    cells += [(c, n, noise, sweep_sims) for n in (24, 36) for c in sweeps]
    cells += [(c, 36, noise, sweep_sims) for c in ("h0", "h0_margin")]
    return cells


# ------------------------------------------------------------------------------- the contract, in process


def _contract_module():
    """`study_contract.py` of the designing-tests skill, imported (its `main` is its public entry); STUDY_CONTRACT overrides the path."""
    import importlib.util

    path = os.environ.get("STUDY_CONTRACT")
    if not path:
        found = sorted(Path.home().glob(".claude/plugins/cache/*/designing-tests/*/skills/designing-tests/scripts/study_contract.py"))
        path = str(found[-1])
    spec = importlib.util.spec_from_file_location("study_contract", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


_STATE: dict = {}


def _init(scratch: str, extra_noise: dict | None = None) -> None:
    simulate.NOISE.update(extra_noise or {})  # a spawned worker starts without the `dry` set
    _STATE["contract"] = _contract_module()
    _STATE["dir"] = Path(scratch) / f"worker-{os.getpid()}"
    _STATE["dir"].mkdir(parents=True, exist_ok=True)


def check_dataset(df: pd.DataFrame, scenario: str, seed: int) -> tuple[bool, str]:
    """Write ``df`` and a manifest for it, run the contract check in process; (passed, first problem lines)."""
    d = _STATE["dir"]
    write_csv(df, d / "data.csv")
    manifest = json.loads(MANIFEST.read_text())
    ds = manifest["datasets"][0]
    ds.update(
        path="data.csv",
        origin="simulated-null" if scenario in NULL_SCENARIOS else "simulated-effect",
        dictionary=str(MANIFEST.parent / "dictionary.json"),
        provenance={"instrument": f"simulate.py scenario {scenario}", "dates": {"start": "2026-12-03", "end": "2026-12-03"}, "seeds": [seed]},
    )
    (d / "manifest.json").write_text(json.dumps(manifest))
    buffer = io.StringIO()
    with contextlib.redirect_stdout(buffer):
        code = _STATE["contract"].main(["check", str(d / "manifest.json")])
    lines = buffer.getvalue().splitlines()
    return lines[0] == "RESULT=OK" and code == 0, "; ".join(lines[:3])


# ------------------------------------------------------------------------------- one simulation


def seeds(scenario: str, questions: int, noise: str, i: int) -> tuple[int, int]:
    """(data seed, battery seed) of simulation ``i`` of a cell: independent streams from one SeedSequence."""
    seq = np.random.SeedSequence([zlib.crc32(f"{scenario}|{noise}".encode()), questions, i])
    a, b = seq.generate_state(2)
    return int(a), int(b)


def _flat(result: dict) -> dict:
    out: dict = {"methods": {}}
    for m, r in result["by_method"].items():
        out["methods"][m] = {
            "results": {key: [v["est"], *v["ci90"], *v["ci95"], v["method"]] for key, v in r["results"].items()},
            "decisions": r["decisions"],
            "pattern": r["pattern"],
        }
    out["perm"] = result.get("permutation_p")
    return out


def one(task: tuple[str, int, str, int, bool]) -> dict:
    """Simulate, check, run the battery with every candidate interval: one record. The permutation p only in the 24-question H0 cell."""
    scenario, questions, noise, i, check = task
    data_seed, battery_seed = seeds(scenario, questions, noise, i)
    df = simulate.simulate(scenario, questions, data_seed, noise)
    ok, why = check_dataset(df, scenario, data_seed) if check else (True, "")
    perm = PERMUTATIONS if (scenario == "h0" and questions == 24) else 0
    record = _flat(estimators.run_battery(df, np.random.default_rng(battery_seed), p=perm))
    record.update(checked=check, contract_ok=ok, contract_why="" if ok else why)
    return record


# ------------------------------------------------------------------------------- tallies


def wilson(k: int, n: int, level: float = 0.95) -> tuple[float, float, float]:
    """(rate, lower, upper) of a proportion with the Wilson interval, the Monte Carlo interval of every rate here."""
    z = stats.norm.ppf(1 - (1 - level) / 2)
    p = k / n
    centre = (p + z**2 / (2 * n)) / (1 + z**2 / n)
    half = z * np.sqrt(p * (1 - p) / n + z**2 / (4 * n**2)) / (1 + z**2 / n)
    return p, float(centre - half), float(centre + half)


def summarise(records: list[dict], scenario: str, questions: int) -> dict:
    """Per method: rates, coverage, SE, widths, pattern rows of one cell, each rate with its Monte Carlo interval."""
    n = len(records)
    true = simulate.truth(scenario, questions)
    r9 = {k: round(v, 9) for k, v in true.items()}  # 0.85 must not read as 0.8499999
    expected = estimators.pattern_row(*({"est": r9[k], "ci90": (r9[k],) * 2, "ci95": (r9[k],) * 2, "method": "truth"} for k in ("q1", "q2")))["row"]
    out: dict = {"n": n, "truth": true, "methods": {}}
    for m in estimators.METHODS:
        recs = [r["methods"][m] for r in records]
        o: dict = {"rates": {}, "coverage": {}, "se_log": {}, "mean_est": {}, "width95": {}}
        for name in RATES:
            o["rates"][name] = wilson(sum(bool(r["decisions"].get(name)) for r in recs), n)
        for key in (*RATIOS, *RDS):
            est = np.array([r["results"][key][0] for r in recs])
            lo, hi = np.array([r["results"][key][3] for r in recs]), np.array([r["results"][key][4] for r in recs])
            o["coverage"][key] = wilson(int(np.sum((lo <= true[key]) & (true[key] <= hi))), n)
            o["mean_est"][key] = float(np.mean(est))
            o["se_log"][key] = float(np.std(np.log(est), ddof=1)) if key in RATIOS else float(np.std(est, ddof=1))
            o["width95"][key] = float(np.mean(hi - lo))
        rows: dict[str, int] = {}
        mods: dict[str, int] = {}
        for r in recs:
            rows[r["pattern"]["row"]] = rows.get(r["pattern"]["row"], 0) + 1
            for mod in r["pattern"]["modifiers"]:
                mods[mod] = mods.get(mod, 0) + 1
        o["pattern"] = {"expected": expected, "share_expected": wilson(rows.get(expected, 0), n), "rows": rows, "modifiers": mods}
        out["methods"][m] = o
    if records[0].get("perm"):
        for k, name in zip(("q1", "q3", "q4", "q5"), ("file_reads", "tokens", "md_chars_read", "whole_md_reads"), strict=True):
            out.setdefault("perm_rates", {})[k] = wilson(sum(r["perm"][name] < 0.05 for r in records), n)
    out["contract"] = {"checked": sum(r["checked"] for r in records), "ok": sum(r["contract_ok"] for r in records if r["checked"]), "first_problem": next((r["contract_why"] for r in records if not r["contract_ok"]), "")}
    return out


def run_cell(pool, scenario: str, questions: int, noise: str, n: int, check: bool = True) -> dict:
    """One cell: ``n`` simulations in ``pool``; wall time and the pool's peak memory are recorded by the caller."""
    start = time.time()
    records = pool.map(one, [(scenario, questions, noise, i, check) for i in range(n)], chunksize=10)
    out = summarise(records, scenario, questions)
    out["seconds"] = time.time() - start
    return out


def run_scenarios(cells: list[tuple[str, int, str, int]], workers: int = 3, out: Path = OUT, check: bool = True, extra_noise: dict | None = None) -> dict:
    """Run ``cells`` in one pool (the battery imported once per worker); resumable, written after every cell to ``out`` (git-ignored)."""
    out.parent.mkdir(parents=True, exist_ok=True)
    done = json.loads(out.read_text()) if out.exists() else {"meta": {}, "cells": {}}
    scratch = str(out.parent / "scratch")
    with Pool(workers, initializer=_init, initargs=(scratch, extra_noise)) as pool:
        for scenario, questions, noise, n in cells:
            key = f"{scenario}|n{questions}|{noise}"
            if key in done["cells"] and done["cells"][key]["n"] >= n:
                continue
            done["cells"][key] = run_cell(pool, scenario, questions, noise, n, check)
            out.write_text(json.dumps(done))
            print(f"{key}: {n} simulations in {done['cells'][key]['seconds']:.0f} s", flush=True)
    return done


# ------------------------------------------------------------------------------- tables


def _pct(t: tuple[float, float, float]) -> str:
    return f"{100 * t[0]:.1f} [{100 * t[1]:.1f}, {100 * t[2]:.1f}]"


def mde_from(curve: list[tuple[float, float]], target: float = 0.8) -> float | None:
    """The effect at which a monotone power curve crosses ``target``, by linear interpolation between grid points; None when it never does."""
    pts = sorted(curve)
    for (x0, p0), (x1, p1) in zip(pts, pts[1:], strict=False):
        if (p0 - target) * (p1 - target) <= 0 and p0 != p1:
            return x0 + (target - p0) * (x1 - x0) / (p1 - p0)
    return None


RULE_SCENARIOS = ["h0", "sesoi_q1", "sesoi_q3", "sesoi_q4", "sesoi_q5", "sesoi_all"]


def choose(done: dict, noise: str = "lighton") -> dict[str, dict]:
    """The interval choice rule: per method, the raw H0 rates whose interval misses 0.05 and the coverages below 93 % (Q1 to Q5, H0 and each SESOI scenario)."""
    cells, out = done["cells"], {}
    for m in estimators.METHODS:
        bad_rate = [k for k in ("q1_reject", "raw_q3", "raw_q4", "raw_q5") if not (cells[f"h0|n24|{noise}"]["methods"][m]["rates"][k][1] <= 0.05 <= cells[f"h0|n24|{noise}"]["methods"][m]["rates"][k][2])]
        bad_cov = [f"{scn} {q} {100 * cells[f'{scn}|n24|{noise}']['methods'][m]['coverage'][q][0]:.1f}" for scn in RULE_SCENARIOS for q in ("q1", "q3", "q4", "q5") if cells[f"{scn}|n24|{noise}"]["methods"][m]["coverage"][q][0] < 0.93]
        out[m] = {"passes": not bad_rate and not bad_cov, "bad_rate": bad_rate, "bad_coverage": bad_cov}
    return out


def _mde_row(cells: dict, nq: int, method: str, noise: str = "lighton") -> dict[str, float | None]:
    """MDE per test from the sweeps: ratio tests at 80 % power (the ratio), non-inferiority (the true RD, may be positive)."""
    out: dict[str, float | None] = {}
    series = {"q1": "q1_reject", "q3 raw": "raw_q3", "q3 gated": "q3_reject", "q4 raw": "raw_q4", "q4 gated": "q4_reject", "q5 raw": "raw_q5", "q5 gated": "q5_reject"}
    for label, rate in series.items():
        out[label] = mde_from([(r, cells[f"{scn}|n{nq}|{noise}"]["methods"][method]["rates"][rate][0]) for r, scn in RATIO_SWEEP.items() if f"{scn}|n{nq}|{noise}" in cells])
    for label, rate in (("q2 NI", "q2_ni"), ("q6 NI", "q6_ni")):
        out[label] = mde_from([(x, cells[f"{scn}|n{nq}|{noise}"]["methods"][method]["rates"][rate][0]) for x, scn in RD_SWEEP.items() if f"{scn}|n{nq}|{noise}" in cells])
    return out


def _fmt_mde(label: str, v: float | None) -> str:
    if v is None:
        return "not reached"
    return f"{100 * v:+.1f} pp" if "NI" in label else f"{v:.3f}"


def mde_tables(cells: dict, primary: str = estimators.PRIMARY, noise: str = "lighton") -> list[str]:
    """The MDE tables of the sweeps present in ``cells`` (24 and 36 questions), for the primary interval and for BCa."""
    out: list[str] = []
    for m in dict.fromkeys([primary, "bca"]):
        out += [f"### MDE at 80 % power, {m}: ratio (closer to 1 is a smaller detectable effect); NI rows: the true RD at which non-inferiority is shown with 80 % power", "", "| Questions | " + " | ".join(_mde_row(cells, 24, m, noise)) + " |", "|---|" + "---|" * 9]
        for nq in (24, 36):
            if f"sweep_r70|n{nq}|{noise}" in cells:
                out.append(f"| {nq} | " + " | ".join(_fmt_mde(k, v) for k, v in _mde_row(cells, nq, m, noise).items()) + " |")
        out.append("")
    return out


def report(done: dict, primary: str = estimators.PRIMARY, noise: str = "lighton") -> str:
    """Markdown tables of the leaf report from ``done``: the rule's verdicts, rates, coverage, power and MDE, pattern rows, cells."""
    cells, out = done["cells"], []
    verdict = choose(done, noise)
    out += ["### The rule applied (Q1 to Q5; H0 raw rates and coverage in H0 and each SESOI scenario)", "", "| Method | meets both gates | raw H0 rates whose interval misses 0.05 | coverage below 93 % (scenario, test, %) |", "|---|---|---|---|"]
    out += [f"| {m} | {'yes' if v['passes'] else 'no'} | {', '.join(v['bad_rate']) or 'none'} | {'; '.join(v['bad_coverage']) or 'none'} |" for m, v in verdict.items()]
    out.append("")
    h0 = cells[f"h0|n24|{noise}"]
    names = ["q1_reject", "raw_q3", "raw_q4", "raw_q5", "benefit", "q2_superior", "q2_inferior"]
    out += ["### H0 (ratios 1, RD 0), 24 questions, 2,000 simulations; rate in %, Monte Carlo 95 % interval", "", "| Test | " + " | ".join(estimators.METHODS) + " |", "|---|" + "---|" * len(estimators.METHODS)]
    out += [f"| {n} | " + " | ".join(_pct(h0["methods"][m]["rates"][n]) for m in estimators.METHODS) + " |" for n in names]
    if "perm_rates" in h0:
        out.append("| sharp-null permutation p < 0.05 (Q1 / Q3 / Q4 / Q5), descriptive | " + " / ".join(_pct(h0["perm_rates"][q]) for q in ("q1", "q3", "q4", "q5")) + " | | | |")
    out.append("")
    mg = cells[f"h0_margin|n24|{noise}"]
    out += ["### RD on the margins (-5 pp overall, -10 pp on code answers), 24 questions: non-inferiority rejection, %", "", "| Test | " + " | ".join(estimators.METHODS) + " |", "|---|" + "---|" * len(estimators.METHODS)]
    out += [f"| {n} | " + " | ".join(_pct(mg["methods"][m]["rates"][n]) for m in estimators.METHODS) + " |" for n in ("q2_ni", "q6_ni")]
    out.append("")
    for m in estimators.METHODS:
        out += [f"### 95 % interval coverage, %, {m}, 24 questions", "", "| Scenario | n | Q1 | Q3 | Q4 | Q5 | Q7 | Q2 | Q6 |", "|---|---|---|---|---|---|---|---|---|"]
        for key, c in cells.items():
            scn, nq, _ = key.split("|")
            if nq == "n24" and not scn.startswith("sweep"):
                out.append(f"| {scn} | {c['n']} | " + " | ".join(f"{100 * c['methods'][m]['coverage'][k][0]:.1f}" for k in ("q1", "q3", "q4", "q5", "q7", "q2", "q6")) + " |")
        out.append("")
    out += ["### SE of the log ratio under H0, 24 questions (calibration check)", "", "| Q1 | Q3 | Q4 | Q5 | Q7 |", "|---|---|---|---|---|", "| " + " | ".join(f"{h0['methods'][primary]['se_log'][k]:.3f}" for k in ("q1", "q3", "q4", "q5", "q7")) + " |", ""]
    out += [f"### Power in the SESOI and pattern scenarios, 24 questions, %: {primary} [MC interval]", "", "| Scenario | Q1 reject | benefit (Q1 below 1 and Q2 NI) | Q3 raw | Q4 raw | Q5 raw | Q3 gated | Q4 gated | Q5 gated |", "|---|---|---|---|---|---|---|---|---|"]
    for scn in ("sesoi_q1", "sesoi_q3", "sesoi_q4", "sesoi_q5", "sesoi_all", "uniform", "one_model", "displacement", "ceiling"):
        c = cells.get(f"{scn}|n24|{noise}")
        if c:
            r = c["methods"][primary]["rates"]
            out.append(f"| {scn} | " + " | ".join(_pct(r[k]) for k in ("q1_reject", "benefit", "raw_q3", "raw_q4", "raw_q5", "q3_reject", "q4_reject", "q5_reject")) + " |")
    out.append("")
    out += mde_tables(cells, primary, noise)
    out += [f"### Pattern rows, 24 questions: expected row (from the truth) and the share of simulations that give it, % ({primary} / bca)", "", "| Scenario | expected row | share primary | share bca | rows of the primary (count of N); modifiers |", "|---|---|---|---|---|"]
    for scn in ("h0", "h0_margin", "sesoi_q1", "sesoi_all", "uniform", "one_model", "displacement", "ceiling"):
        c = cells.get(f"{scn}|n24|{noise}")
        if c:
            pat, pb = c["methods"][primary]["pattern"], c["methods"]["bca"]["pattern"]
            rows = ", ".join(f"{k} {v}" for k, v in sorted(pat["rows"].items(), key=lambda kv: -kv[1]))
            mods = ", ".join(f"{k} {v}" for k, v in pat["modifiers"].items())
            out.append(f"| {scn} | {pat['expected']} | {_pct(pat['share_expected'])} | {_pct(pb['share_expected'])} | {rows}; {mods or 'no modifiers'} (N = {c['n']}) |")
    out += ["", "### Cells", "", "| Cell | simulations | wall seconds (3 workers) |", "|---|---|---|"]
    out += [f"| {k} | {c['n']} | {c['seconds']:.0f} |" for k, c in cells.items()]
    ok = sum(c["contract"]["ok"] for c in cells.values())
    chk = sum(c["contract"]["checked"] for c in cells.values())
    out += ["", f"Contract check, in process: {ok} of {chk} simulated datasets printed RESULT=OK."]
    return "\n".join(out)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--scenario", choices=sorted(simulate.SCENARIOS))
    parser.add_argument("--n", type=int, default=200, help="simulations of --scenario")
    parser.add_argument("--questions", type=int, default=24)
    parser.add_argument("--noise", default="lighton", choices=sorted(simulate.NOISE))
    parser.add_argument("--workers", type=int, default=3)
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--report", action="store_true")
    parser.add_argument("--no-check", action="store_true", help="skip the contract check (timing only)")
    parser.add_argument("--variance", default="literature", choices=("literature", "dry", "dry-point"), help="dry: the spread of dry/dry_run.csv at its upper confidence limit (noise set `dry`); dry-point: its point estimates (`dry-point`)")
    parser.add_argument("--mde", action="store_true", help="with --all: only the cells the MDE tables read")
    parser.add_argument("--sweep-sims", type=int, default=SWEEP_SIMS)
    args = parser.parse_args(argv)
    extra, out_all = None, OUT
    if args.variance != "literature":
        point = args.variance == "dry-point"
        noise_set, derivation = dry_noise(point=point)
        extra, args.noise, out_all = {args.variance: noise_set}, args.variance, HERE / "out" / f"known_truth_{args.variance.replace('-', '_')}.json"
        simulate.NOISE.update(extra)
        print("dry variance:", json.dumps(derivation["families"]))
    if args.report and args.mde:
        print("\n".join(mde_tables(json.loads(out_all.read_text())["cells"], noise=args.noise)))
        return 0
    if args.report:
        print(report(json.loads(out_all.read_text()), noise=args.noise))
        return 0
    if args.all:
        run_scenarios(planned_cells(args.noise, args.sweep_sims, args.mde), args.workers, out_all, extra_noise=extra)
        return 0
    out = HERE / "out" / f"cell-{args.scenario}-{args.questions}-{args.noise}.json"
    done = run_scenarios([(args.scenario, args.questions, args.noise, args.n)], args.workers, out, check=not args.no_check, extra_noise=extra)
    c = done["cells"][f"{args.scenario}|n{args.questions}|{args.noise}"]
    for m in estimators.METHODS:
        print(m, " ".join(f"{name}={_pct(t)}" for name, t in c["methods"][m]["rates"].items() if name in ("q1_reject", "raw_q3", "raw_q4", "raw_q5")))
    p = c["methods"][estimators.PRIMARY]["rates"]["q1_reject"]
    verdict = "PASS" if p[1] <= 0.05 <= p[2] else "FAIL"
    print(f"contract ok {c['contract']['ok']}/{c['contract']['checked']}; q1 rate interval contains 0.05: {verdict}")
    return 0 if verdict == "PASS" or args.scenario not in NULL_SCENARIOS else 1


if __name__ == "__main__":
    raise SystemExit(main())
