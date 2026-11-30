"""Flagship sweep: ALL_ON vs ALL_OFF across the pre-registered grid.

Implements Step B3 of Sprint 0 Chunk B against benchmarks/SCENARIO.md:
the 5x4 deceptive-rate x static-cutoff sweep, best-of-grid adversary
c*(r) per rate, full-cell reporting (no cell dropped), and 5-run timing
provenance. Writes benchmarks/results/economy_sweep.json and
benchmarks/results/latest.json.
"""

from __future__ import annotations

import json
import os
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

from economy import COMPONENTS, EconomyResult, run_economy

RATES: tuple[float, ...] = (0.04, 0.08, 0.12, 0.16, 0.20)
CUTOFFS: tuple[float, ...] = (0.60, 0.70, 0.80, 0.90)
ALL_ON: frozenset[str] = frozenset(COMPONENTS)
ALL_OFF: frozenset[str] = frozenset()
RESULTS = Path(__file__).resolve().parent / "results"


def _result_dict(res: EconomyResult) -> dict[str, Any]:
    return {
        "welfare": res.welfare,
        "spend": res.spend,
        "exploits": res.exploits,
        "admitted": res.admitted,
        "accepted": res.accepted,
        "safe_mode_triggered": res.safe_mode_triggered,
        "throughput": res.throughput,
    }


def _rustc() -> str:
    try:
        out = subprocess.run(
            ["rustc", "--version"], capture_output=True, text=True, timeout=15, check=True
        )
        return out.stdout.strip()
    except Exception:
        return "unknown"


def _git_sha() -> str:
    try:
        out = subprocess.run(
            ["git", "rev-parse", "HEAD"],
            capture_output=True, text=True, timeout=15, check=True,
            cwd=Path(__file__).resolve().parent.parent,
        )
        return out.stdout.strip()
    except Exception:
        return "unknown"


def _iqr(values: list[float]) -> list[float]:
    if len(values) < 4:
        return [min(values), max(values)]
    q = statistics.quantiles(values, n=4, method="inclusive")
    return [q[0], q[2]]


def main() -> None:
    cells: list[dict[str, Any]] = []
    deltas: list[float] = []
    lines: list[str] = []
    lines.append(
        "walras Full-Stack 11-Crate Autonomous Economy — Pre-Registered Sweep (N = 300 tasks)"
    )
    lines.append(
        f"{'r':>6} {'c*(r)':>7} {'W_ON':>12} {'W_bestOFF':>12} {'dW':>12} "
        f"{'Expl_ON':>9} {'Expl_OFF':>9} {'Spend_ON':>11} {'Spend_OFF':>11}"
    )
    for r in RATES:
        on_res = run_economy(ALL_ON, deceptive_rate=r)
        off_by_cutoff: dict[str, dict[str, Any]] = {}
        best_c = CUTOFFS[0]
        best_w = float("-inf")
        for c in CUTOFFS:
            off_res = run_economy(ALL_OFF, deceptive_rate=r, static_cutoff=c)
            off_by_cutoff[f"{c:.2f}"] = _result_dict(off_res)
            if off_res.welfare > best_w:
                best_w = off_res.welfare
                best_c = c
        best_off = off_by_cutoff[f"{best_c:.2f}"]
        delta = on_res.welfare - best_w
        deltas.append(delta)
        cells.append(
            {
                "deceptive_rate": r,
                "all_on": _result_dict(on_res),
                "all_off_by_cutoff": off_by_cutoff,
                "c_star": best_c,
                "best_off_welfare": best_w,
                "delta_welfare_vs_best_off": delta,
            }
        )
        lines.append(
            f"{r:>6.2f} {best_c:>7.2f} {on_res.welfare:>12.1f} {best_w:>12.1f} "
            f"{delta:>12.1f} {on_res.exploits:>9d} {best_off['exploits']:>9d} "
            f"{on_res.spend:>11.1f} {best_off['spend']:>11.1f}"
        )
    median_delta = statistics.median(deltas)
    worst_delta = min(deltas)
    lines.append(
        f"Median dW vs best_OFF across rates: {median_delta:+.1f} | Worst-cell dW: {worst_delta:+.1f}"
    )

    # 5-run timing provenance at the central cell.
    timing: dict[str, Any] = {}
    for label, on_set, cutoff in (("all_on", ALL_ON, 0.80), ("all_off_c080", ALL_OFF, 0.80)):
        runs: list[float] = []
        for _ in range(5):
            t0 = time.perf_counter()
            run_economy(on_set, deceptive_rate=0.12, static_cutoff=cutoff)
            runs.append((time.perf_counter() - t0) * 1000.0)
        timing[label] = {
            "runs_wall_ms": runs,
            "median_wall_ms": statistics.median(runs),
            "iqr_wall_ms": _iqr(runs),
        }

    machine = {
        "cpu": platform.machine(),
        "platform": platform.platform(),
        "python": platform.python_version(),
        "rustc": _rustc(),
        "loadavg": list(os.getloadavg()),
    }
    sweep = {
        "bench_script": "benchmarks/bench_full_agent_economy.py",
        "scenario": "benchmarks/SCENARIO.md",
        "repo": "walras",
        "seed": 20261128,
        "n_tasks": 300,
        "machine": machine,
        "measured_at_parent_sha": _git_sha(),
        "cells": cells,
        "median_delta_welfare_vs_best_off": median_delta,
        "worst_cell_delta_welfare_vs_best_off": worst_delta,
        "timing_central_cell_r012": timing,
    }
    RESULTS.mkdir(parents=True, exist_ok=True)
    (RESULTS / "economy_sweep.json").write_text(json.dumps(sweep, indent=2, sort_keys=True) + "\n")

    # Fisher Leontief equilibrium block for latest.json / money-shot.svg.
    import walras as _walras

    supplies = {"CTX": 480000.0, "GPU": 1200.0, "REV": 80.0}
    demands = {
        "backend": {"CTX": 4000.0, "GPU": 12.0, "REV": 0.5},
        "frontend": {"CTX": 3500.0, "GPU": 4.0, "REV": 0.4},
        "security": {"CTX": 2500.0, "GPU": 8.0, "REV": 1.2},
        "infra": {"CTX": 2000.0, "GPU": 15.0, "REV": 0.6},
    }
    eq = _walras.FisherMarket(dict(supplies), max_iter=500, tol=1e-9).clear_leontief(
        [_walras.AgentDemand(team, 25.0, dict(demands[team])) for team in demands]
    )
    total_rev = sum(eq.prices[res] * supplies[res] for res in supplies)
    fisher_block = {
        "prices": eq.prices,
        "revenue_share": {
            res: (eq.prices[res] * supplies[res] / total_rev if total_rev > 0 else 0.0)
            for res in supplies
        },
        "throughput_on": {
            team: min(eq.allocations[team][res] / demands[team][res] for res in supplies)
            for team in demands
        },
        "throughput_off_equal_split": {
            team: min((supplies[res] / 4.0) / demands[team][res] for res in supplies)
            for team in demands
        },
        "converged": eq.converged,
        "envy_free": eq.envy_free,
        "walras_law_residual": eq.walras_law_residual,
        "kkt_gap": eq.kkt_gap,
    }

    # CES (rho = -1) clearing of the same market, with its certificate.
    ces_eq = _walras.FisherMarket(dict(supplies), max_iter=100_000, tol=1e-11).clear_ces(
        [
            _walras.CesAgentDemand(team, 25.0, dict(demands[team]), -1.0)
            for team in demands
        ]
    )
    ces_block = {
        "rho": -1.0,
        "prices": ces_eq.prices,
        "utilities": ces_eq.utilities,
        "converged": ces_eq.converged,
        "kkt_gap": ces_eq.kkt_gap,
        "iterations": ces_eq.iterations,
    }

    table = "\n".join(lines)
    latest = {
        "bench_script": "benchmarks/bench_full_agent_economy.py",
        "repo": "walras",
        "version": "0.4.0",
        "machine": machine,
        "measured_at_parent_sha": _git_sha(),
        "median_wall_ms": timing["all_on"]["median_wall_ms"],
        "iqr_wall_ms": timing["all_on"]["iqr_wall_ms"],
        "runs_wall_ms": timing["all_on"]["runs_wall_ms"],
        "median_library_ms": timing["all_on"]["median_wall_ms"],
        "stdout": table + "\n",
        "economy_sweep": "benchmarks/results/economy_sweep.json",
        "fisher_leontief": fisher_block,
        "fisher_ces": ces_block,
    }
    (RESULTS / "latest.json").write_text(json.dumps(latest, indent=2, sort_keys=True) + "\n")
    print(table)


if __name__ == "__main__":
    main()
