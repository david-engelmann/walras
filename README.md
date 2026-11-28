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

`benchmarks/bench_full_agent_economy.py` runs all **11** Agent Economics libraries (`walras`, `pigou`, `kantor`, `weitzman`, `vickrey`, `kamenica`, `deror`, `brierbook`, `assize`, `myerson`, `ville`) together across 300 live multi-stage tasks with a 12% deceptive failure tail:

```text
walras Full-Stack 11-Crate Autonomous Economy Benchmark (N = 300 multi-stage tasks)
Runtime: 21.62 ms | Fisher DRF envy_free=True | Ville SLA alarm=False
----------------------------------------------------------------------------------------
Architecture                      Total Spend    Exploits    Realized Net Utility
----------------------------------------------------------------------------------------
11-Crate Walrasian Economy             3428.1           0                +13521.9
Unpriced Heuristic Stack               4875.0          32                 +3490.0
----------------------------------------------------------------------------------------
Compute & verification spend reduced: 29.68%
```

---

## The Agent Economics Suite

| Library | Mechanism | Production Problem Solved |
| :--- | :--- | :--- |
| [**`assize`**](https://github.com/david-engelmann/assize) | Costly State Verification & Bellman Cascades | Routes noisy inspection tiers & Stackelberg spot audits (`-75.0%` cost vs. static cutoff). |
| [**`ville`**](https://github.com/david-engelmann/ville) | Anytime-Valid Betting E-Processes & A/B | Sequential evals, drift detectors & `e-BH` FDR (`-63.6%` samples, valid $\alpha \le 5\%$). |
| [**`brierbook`**](https://github.com/david-engelmann/brierbook) | Cholesky Correlation LMSR & Truth Serum | Discounts correlated LLM judge clones + small-$N$ RBTS (`82.2%` vs. `63.0%` majority vote). |
| [**`kantor`**](https://github.com/david-engelmann/kantor) | Picard Min-Cut & Shadow-Price Context Compiler | Exact DAG ancestor closures with KV-cache & spam pricing (`100.3%` util @ `19.0%` cost). |
| [**`deror`**](https://github.com/david-engelmann/deror) | Karma Clearinghouse, Bundles & Cycle Netting | Non-monetary Gale-Shapley / Walrasian locks & deadlock swaps (`1.0 ep` p99, `0` lockouts). |
| [**`pigou`**](https://github.com/david-engelmann/pigou) | EIP-1559 Congestion Tolls & Naor Admission | Multi-resource token base-fees & queue tolls (`0` HTTP 429 storms, live `kantor` $\lambda_t$). |
| [**`weitzman`**](https://github.com/david-engelmann/weitzman) | Pandora's Box Optimal Sequential Search | Exact reservation-price Best-of-$N$ & DAG probing (`>55%` compute saved vs. fixed Best-of-$N$). |
| [**`myerson`**](https://github.com/david-engelmann/myerson) | Counterfactual DAG Shapley & Agent Pruning | Order-ideal Harsanyi attribution, synergy matrices & deadweight subagent pruning. |
| [**`vickrey`**](https://github.com/david-engelmann/vickrey) | Second-Score Auctions, VCG & Escrows | Multi-attribute subagent procurement & Holmström–Laffont anti-shirking bonds. |
| [**`kamenica`**](https://github.com/david-engelmann/kamenica) | Rational Inattention & Persuasion Auditing | Blahut–Arimoto telemetry compression & selective-disclosure sycophancy detection. |
| **`walras`** *(this repo)* | Fisher DRF & Arrow–Debreu General Equilibrium | Multi-resource Eisenberg–Gale / Leontief DRF shadow prices & 11-crate full-stack clearing. |

---

## License

MIT License — Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
