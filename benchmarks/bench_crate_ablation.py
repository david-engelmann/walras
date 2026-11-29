"""Exact 2^11 = 2048-coalition Shapley ablation (Step B4).

At the central pre-registered cell (deceptive_rate = 0.12, baseline
cutoff c*(0.12) taken from economy_sweep.json, recomputed if absent),
evaluates run_economy(S) for every coalition S of COMPONENTS, computes
exact Shapley values by the subset formula, cross-checks them against
harsanyi's AttributionEngine fed the same 2048 coalition values, verifies
efficiency to < 1e-6, and reports leave-one-out drops plus the top-5
pairwise Shapley-Taylor interaction terms. Writes
benchmarks/results/crate_ablation.json.
"""

from __future__ import annotations

import itertools
import json
import math
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

import harsanyi
from economy import COMPONENTS, run_economy

RESULTS = Path(__file__).resolve().parent / "results"
CENTRAL_RATE = 0.12
CUTOFFS: tuple[float, ...] = (0.60, 0.70, 0.80, 0.90)


def _c_star() -> float:
    sweep_path = RESULTS / "economy_sweep.json"
    if sweep_path.exists():
        sweep = json.loads(sweep_path.read_text())
        for cell in sweep["cells"]:
            if abs(float(cell["deceptive_rate"]) - CENTRAL_RATE) < 1e-12:
                return float(cell["c_star"])
    best_c = CUTOFFS[0]
    best_w = float("-inf")
    for c in CUTOFFS:
        w = run_economy(frozenset(), deceptive_rate=CENTRAL_RATE, static_cutoff=c).welfare
        if w > best_w:
            best_w = w
            best_c = c
    return best_c


def main() -> None:
    n = len(COMPONENTS)
    c_star = _c_star()
    values: dict[int, float] = {}
    for mask in range(1 << n):
        subset = frozenset(COMPONENTS[i] for i in range(n) if mask & (1 << i))
        res = run_economy(subset, deceptive_rate=CENTRAL_RATE, static_cutoff=c_star)
        values[mask] = res.welfare
        if mask % 256 == 0:
            print(f"coalition {mask}/{1 << n}", flush=True)

    w_all = values[(1 << n) - 1]
    w_empty = values[0]

    # Exact Shapley by the subset formula.
    fact = [float(math.factorial(k)) for k in range(n + 1)]
    shapley: dict[str, float] = {}
    for i, name in enumerate(COMPONENTS):
        total = 0.0
        others = [j for j in range(n) if j != i]
        for r in range(n):
            weight = fact[r] * fact[n - 1 - r] / fact[n]
            for combo in itertools.combinations(others, r):
                mask = sum(1 << j for j in combo)
                total += weight * (values[mask | (1 << i)] - values[mask])
        shapley[name] = total

    efficiency_error = abs(sum(shapley.values()) - (w_all - w_empty))

    # Cross-check against harsanyi's AttributionEngine on the same game.
    engine = harsanyi.AttributionEngine(
        [harsanyi.AgentNode(name, cost=0.0) for name in COMPONENTS]
    )
    observations = [
        harsanyi.CoalitionObservation(
            [COMPONENTS[i] for i in range(n) if mask & (1 << i)], values[mask]
        )
        for mask in range(1 << n)
    ]
    report = engine.attribute_and_prune(observations)
    crosscheck_max_abs_diff = max(
        abs(report.shapley_values[name] - shapley[name]) for name in COMPONENTS
    )

    loo = {
        name: w_all - values[((1 << n) - 1) ^ (1 << i)]
        for i, name in enumerate(COMPONENTS)
    }

    # Pairwise Shapley-Taylor interaction terms.
    interactions: list[dict[str, Any]] = []
    for i, j in itertools.combinations(range(n), 2):
        rest = [k for k in range(n) if k not in (i, j)]
        total = 0.0
        for r in range(n - 1):
            weight = fact[r] * fact[n - 2 - r] / fact[n - 1]
            for combo in itertools.combinations(rest, r):
                mask = sum(1 << k for k in combo)
                total += weight * (
                    values[mask | (1 << i) | (1 << j)]
                    - values[mask | (1 << i)]
                    - values[mask | (1 << j)]
                    + values[mask]
                )
        interactions.append(
            {"pair": [COMPONENTS[i], COMPONENTS[j]], "interaction": total}
        )
    interactions.sort(key=lambda d: abs(float(d["interaction"])), reverse=True)
    top_synergies = interactions[:5]

    out = {
        "bench_script": "benchmarks/bench_crate_ablation.py",
        "scenario": "benchmarks/SCENARIO.md",
        "deceptive_rate": CENTRAL_RATE,
        "c_star": c_star,
        "n_coalitions": 1 << n,
        "w_all_on": w_all,
        "w_all_off": w_empty,
        "shapley_values": shapley,
        "efficiency_error": efficiency_error,
        "efficiency_ok": efficiency_error < 1e-6,
        "harsanyi_crosscheck_max_abs_diff": crosscheck_max_abs_diff,
        "leave_one_out_drops": loo,
        "top5_shapley_taylor_interactions": top_synergies,
        "all_pairwise_interactions": interactions,
        "coalition_values_by_bitmask": {str(k): v for k, v in sorted(values.items())},
        "component_order": list(COMPONENTS),
    }
    RESULTS.mkdir(parents=True, exist_ok=True)
    (RESULTS / "crate_ablation.json").write_text(
        json.dumps(out, indent=2, sort_keys=True) + "\n"
    )
    print(f"c*(0.12) = {c_star:.2f}")
    print(f"W(ALL_ON) = {w_all:+.4f}  W(ALL_OFF) = {w_empty:+.4f}  delta = {w_all - w_empty:+.4f}")
    for name in COMPONENTS:
        print(f"  phi[{name}] = {shapley[name]:+.4f}  LOO drop = {loo[name]:+.4f}")
    print(f"efficiency error = {efficiency_error:.3e} (must be < 1e-6)")
    print(f"harsanyi cross-check max |diff| = {crosscheck_max_abs_diff:.3e}")
    for entry in top_synergies:
        pair = entry["pair"]
        print(f"  synergy {pair[0]} + {pair[1]}: {entry['interaction']:+.4f}")
    if efficiency_error >= 1e-6:
        raise SystemExit("EFFICIENCY CHECK FAILED")


if __name__ == "__main__":
    main()
