<div align="center">

![walras — Multi-Resource Fisher DRF & Walrasian General Equilibrium](./assets/banner.jpg)

# walras

**Eisenberg–Gale Linear & Leontief Fisher markets (weighted Dominant Resource Fairness) and Arrow–Debreu multi-endowment exchange equilibrium for multi-agent clusters.**

[![Crates.io](https://img.shields.io/crates/v/walras.svg?style=flat-square&logo=rust)](https://crates.io/crates/walras)
[![PyPI](https://img.shields.io/pypi/v/walras.svg?style=flat-square&logo=python&logoColor=white)](https://pypi.org/project/walras/)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](https://pypi.org/project/walras/)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/walras/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

</div>

---

## Why `walras` Exists

Single-resource schedulers fail when agent teams simultaneously demand **complementary bundles** of LLM input tokens, GPU sandbox seconds, tool rate-limit slots, and human review bandwidth (`min_j x_{ij} / a_{ij}`). Static per-resource quotas strand bottleneck-coupled slack, while sequential single-resource auctions miss cross-resource general-equilibrium shadow prices.

Named after **Léon Walras** (1874), `walras` solves exact **Eisenberg–Gale (1959) Linear and Leontief Fisher Markets** (weighted **Dominant Resource Fairness**, Ghodsi et al. 2011) via Pairwise Frank–Wolfe simplex drop steps and Zhang (2011) proportional response, plus **Arrow–Debreu (1954) Cobb–Douglas exchange**, guaranteeing Pareto optimality, exact Walras's Law (`sum_j p_j S_j = sum_i B_i`), and weighted envy-freeness (`CEEIF`).

![walras 11-crate general equilibrium money shot](./assets/money-shot.svg)

---

## Live Terminal Session

![walras live terminal session](./assets/demo.svg)

---

## Installation

### Python (`PyPI` — prebuilt `abi3` wheels)

```bash
pip install walras
# or with uv:
uv add walras
```

### Rust (`crates.io` — zero Python dependencies)

```bash
cargo add walras
```

---

## Quickstart

```python
import walras

market = walras.FisherMarket({"tokens": 480_000.0, "gpu_sec": 1_200.0, "review_slots": 80.0})
eq = market.clear_leontief([
    walras.AgentDemand("backend", budget=60.0, weights={"tokens": 4000.0, "gpu_sec": 12.0, "review_slots": 0.5}),
    walras.AgentDemand("security", budget=40.0, weights={"tokens": 2500.0, "gpu_sec": 8.0, "review_slots": 1.2}),
])
assert eq.converged and eq.envy_free and eq.walras_law_residual < 1e-9
```

---

## Flagship Benchmark: Full-Stack 11-Crate Autonomous Economy

`benchmarks/bench_full_agent_economy.py` runs all **11** Agent Economics libraries (`walras`, `harsanyi`, `kamenica`, `pigou`, `deror`, `vickrey`, `kantor`, `weitzman`, `brierbook`, `chow`, `wald`) together across 300 multi-stage tasks. The design is locked in `benchmarks/SCENARIO.md` (seed 20261128, common random numbers); the OFF stack is an adversary that picks its best static cutoff per deceptive rate from the full grid, so every comparison is against the strongest baseline, not a strawman.

| Deceptive rate | ALL_ON welfare | Best OFF welfare (c* = 0.80) | ΔW | Exploits ON / best OFF |
| :--- | ---: | ---: | ---: | :--- |
| 4% | +2900.4 | +1090.2 | +1810.2 | 0 / 0 |
| 8% | +2690.9 | +1008.5 | +1682.3 | 0 / 0 |
| 12% | +2361.9 | +702.4 | +1659.5 | 0 / 0 |
| 16% | +2129.5 | +547.2 | +1582.3 | 0 / 0 |
| 20% | +1738.6 | +405.4 | +1333.2 | 0 / 0 |

Median ΔW across rates: **+1659.5**. Worst cell: **+1333.2**. ALL_ON wins at every rate, clears 136 of 300 tasks against the OFF stack's 95, and records zero exploits at every rate (the exploit-heavy OFF cells sit at low cutoffs the adversary rejects, down to welfare −5275.1 with 21 exploits at c = 0.60, r = 20%). The priced stack spends more on verification than the baseline (3763.2 vs 2584.6 at r = 12%) and wins on welfare anyway.

`benchmarks/bench_crate_ablation.py` evaluates all **2,048 coalitions** of the 11 crates at the central rate: W(ALL_ON) = +2361.9, W(ALL_OFF) = +702.4, Shapley efficiency error 5.2e-12, cross-checked against the `harsanyi` crate's own Shapley engine to 2.3e-12. Largest Shapley values: `walras` +875.1, `brierbook` +259.6, `vickrey` +227.2, `harsanyi` +219.4. `pigou` is honestly negative in this economy (−293.9): its congestion tolls cost more than the contention they prevent at this load. Strongest synergy: `brierbook` + `chow` (+465.8). Every number above traces to `benchmarks/results/economy_sweep.json` and `benchmarks/results/crate_ablation.json`.

```

---

## Equilibrium Certificates and CES Clearing (0.4.0)

Every solver now exports a `kkt_gap` certificate on `MarketEquilibrium`: a relative KKT residual at the returned state, where `0.0` is an exact equilibrium. For the Fisher solvers it is the worst buyer's relative bang-per-buck / duality gap (no buyer could gain more than that fraction by re-optimizing at the returned prices); for Arrow–Debreu it is the final fixed-point share movement. A run that hits its iteration cap reports a large `kkt_gap` instead of silently passing, and the Phase 2 oracle suite asserts the certificate is small exactly when the solver claims convergence, and large when it cannot converge.

`FisherMarket.clear_ces` clears CES Fisher markets, $u_i(x) = (\sum_j \alpha_{ij} x_j^{\rho_i})^{1/\rho_i}$ with per-buyer $\rho_i < 1$ ($\rho_i = 0$ is the Cobb–Douglas limit, whose closed-form prices the test suite checks exactly), via damped proportional response. The damping matters: raw proportional response enters a limit cycle on strongly complementary markets (at $\rho = -2$ its gap stalls at 0.297 forever), while the geometrically damped update has the same fixed point and converges in tens of iterations. Returned allocations are verified in tests against the independent closed-form CES demand system at the returned prices. The benchmark's `fisher_ces` block in `benchmarks/results/latest.json` records the $\rho = -1$ clearing of the flagship market with its certificate.

---

## The Agent Economics Suite

| Library | Mechanism | Production Problem Solved |
| :--- | :--- | :--- |
| [**`chow`**](https://github.com/david-engelmann/chow) | Costly State Verification & Bellman Cascades | Routes noisy inspection tiers & Stackelberg spot audits (`-75.0%` cost vs. static cutoff). |
| [**`wald`**](https://github.com/david-engelmann/wald) | Anytime-Valid Betting E-Processes & A/B | Sequential evals, drift detectors & `e-BH` FDR (`-63.6%` samples, valid $\alpha \le 5\%$). |
| [**`brierbook`**](https://github.com/david-engelmann/brierbook) | Cholesky Correlation LMSR & Truth Serum | Discounts correlated LLM judge clones + small-$N$ RBTS (`82.2%` vs. `63.0%` majority vote). |
| [**`kantor`**](https://github.com/david-engelmann/kantor) | Picard Min-Cut & Shadow-Price Context Compiler | Exact DAG ancestor closures with KV-cache & spam pricing (`100.3%` util @ `19.0%` cost). |
| [**`deror`**](https://github.com/david-engelmann/deror) | Karma Clearinghouse, Bundles & Cycle Netting | Non-monetary Gale-Shapley / Walrasian locks & deadlock swaps (`1.0 ep` p99, `0` lockouts). |
| [**`pigou`**](https://github.com/david-engelmann/pigou) | EIP-1559 Congestion Tolls & Naor Admission | Multi-resource token base-fees & queue tolls (`0` HTTP 429 storms, live `kantor` $\lambda_t$). |
| [**`weitzman`**](https://github.com/david-engelmann/weitzman) | Pandora's Box Optimal Sequential Search | Exact reservation-price Best-of-$N$ & DAG probing (`>55%` compute saved vs. fixed Best-of-$N$). |
| [**`harsanyi`**](https://github.com/david-engelmann/harsanyi) | Counterfactual DAG Shapley & Agent Pruning | Order-ideal Harsanyi attribution, synergy matrices & deadweight subagent pruning. |
| [**`vickrey`**](https://github.com/david-engelmann/vickrey) | Second-Score Auctions, VCG & Escrows | Multi-attribute subagent procurement & Holmström–Laffont anti-shirking bonds. |
| [**`kamenica`**](https://github.com/david-engelmann/kamenica) | Rational Inattention & Persuasion Auditing | Blahut–Arimoto telemetry compression & selective-disclosure sycophancy detection. |
| **`walras`** *(this repo)* | Fisher DRF & Arrow–Debreu General Equilibrium | Multi-resource Eisenberg–Gale / Leontief DRF shadow prices & 11-crate full-stack clearing. |

---

## License

MIT License — Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
