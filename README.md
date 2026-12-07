<div align="center">

![walras: Multi-Resource Fisher DRF & Walrasian General Equilibrium](./assets/banner.jpg)

# walras

**Eisenberg-Gale Linear, Leontief (weighted Dominant Resource Fairness), and CES Fisher markets, plus Arrow-Debreu multi-endowment exchange equilibrium for multi-agent clusters.**

[![CI](https://github.com/david-engelmann/walras/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/walras/actions/workflows/ci.yml)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](./crates/walras-py/pyproject.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](./crates/walras/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](./LICENSE)

[**Quickstart**](#quickstart) · [**11-Crate Flagship Benchmark**](#flagship-benchmark-full-stack-11-crate-autonomous-economy) · [**Mathematical Spec**](#mathematical-specification) · [**API Reference**](#api-reference) · [**Agent Economics Suite**](#the-agent-economics-suite)

</div>

---

`walras` clears multi-resource Linear, Leontief (weighted Dominant Resource Fairness), and Constant Elasticity of Substitution (`CES`) Fisher markets alongside Arrow-Debreu Cobb-Douglas exchange economies, returning equilibrium resource prices, Pareto-optimal allocations, Walras's Law residuals, weighted envy-freeness (`CEEIF`) checks, and a relative KKT optimality certificate (`kkt_gap`).

## Run It

From a fresh clone, with a stable Rust toolchain:

```sh
git clone https://github.com/david-engelmann/walras
cd walras
cargo run -q -p walras --example quickstart
```

Output:

```text
Linear Fisher prices: {"gpu_sec": 0.01785714285761759, "tokens": 0.0008928571428542943} | envy_free=true
Arrow-Debreu prices: {"gpu": 0.005087719298245517, "search": 0.004912280701754484}
```

The example is [`crates/walras/examples/quickstart.rs`](./crates/walras/examples/quickstart.rs) (with matching Python example [`examples/quickstart.py`](./examples/quickstart.py)). It clears a two-resource (`tokens`, `gpu_sec`) Linear Fisher market between a GPU-intensive `coder` (`budget = 60`) and a token-intensive `researcher` (`budget = 40`), verifying weighted envy-freeness (`CEEIF`), and then clears a two-team Arrow-Debreu Cobb-Douglas exchange economy over `gpu` and `search` endowments.

## Scope

| In scope | Entry point |
| :--- | :--- |
| Eisenberg-Gale Linear Fisher market clearing via Zhang (2011) proportional response | `FisherMarket::new`, `FisherMarket::clear_linear`, `AgentDemand::new` |
| Exact Leontief Fisher market clearing (weighted Dominant Resource Fairness) via Pairwise Frank-Wolfe dual simplex steps | `FisherMarket::clear_leontief`, `AgentDemand::new` |
| Constant Elasticity of Substitution (`CES`, $\rho_i < 1$, including the $\rho_i = 0$ Cobb-Douglas limit) Fisher market clearing via damped proportional response | `FisherMarket::clear_ces`, `CesAgentDemand::new` |
| Multi-endowment Arrow-Debreu Cobb-Douglas general-equilibrium exchange clearing | `clear_arrow_debreu`, `ExchangeAgent::new` |
| Equilibrium diagnostics and relative KKT / duality optimality certificates (`0.0` at exact equilibrium; large when iteration-capped) | `MarketEquilibrium` (`prices`, `allocations`, `utilities`, `nash_social_welfare`, `max_excess_demand`, `walras_law_residual`, `envy_free`, `max_envy_ratio`, `converged`, `kkt_gap`) |
| Deterministic binary snapshots (`WL01`) and Python `pickle` support | `FisherMarket::to_bytes`, `FisherMarket::from_bytes` |
| Pre-registered full-stack 11-crate autonomous economy simulation & exact $2^{11} = 2{,}048$-coalition Shapley ablation | [`benchmarks/SCENARIO.md`](./benchmarks/SCENARIO.md), [`benchmarks/bench_full_agent_economy.py`](./benchmarks/bench_full_agent_economy.py), [`benchmarks/bench_crate_ablation.py`](./benchmarks/bench_crate_ablation.py) |
| Python `abi3` bindings with full `.pyi` type stubs | `crates/walras-py` |

| Out of scope | Notes |
| :--- | :--- |
| Non-convex indivisible bundle auctions or integer bin packing | Goods in `walras` are divisible continuous capacities (token rates, GPU-seconds, slot shares); see [`deror`](https://github.com/david-engelmann/deror) for discrete slot matching and bundle locks |
| Online per-request congestion controllers between batch clearings | Pair `walras` equilibrium shadow prices with [`pigou`](https://github.com/david-engelmann/pigou) for real-time EIP-1559 toll updates |
| Container orchestration, OS cgroups, or RPC transport | `walras` is a pure mathematical solver (`serde` + `thiserror` only) |

## Related Repos

- [`deror`](https://github.com/david-engelmann/deror) clears discrete resource slots, atomic bundles, and deadlock swap cycles using non-monetary karma.
- [`pigou`](https://github.com/david-engelmann/pigou) adjusts streaming multi-resource congestion tolls and Naor queue admission thresholds between `walras` clearings.
- [`kantor`](https://github.com/david-engelmann/kantor) consumes token shadow prices to compile dependency-closed RAG and schema context packets.
- [`harsanyi`](https://github.com/david-engelmann/harsanyi) computes exact and Owen-sampled Shapley attributions (used to cross-check `walras`'s 2,048-coalition ablation to $2.3 \times 10^{-12}$).
- [`scalepan`](https://github.com/david-engelmann/scalepan) benchmarks `walras` per-decision against static equal splits and max-min fair water-filling (`Q12`).

## Docs

- [docs/README.md](./docs/README.md) is the docs index.
- [docs/api.md](./docs/api.md) covers every public type, solver, parameter default, equilibrium field, and error condition.
- [docs/how-it-works.md](./docs/how-it-works.md) works the quickstart Linear, Leontief DRF, and Arrow-Debreu equilibria by hand.
- [examples/README.md](./examples/README.md) indexes every runnable Rust and Python example with real outputs.
- [benchmarks/SCENARIO.md](./benchmarks/SCENARIO.md) is the locked pre-registration for the 11-crate full-stack economy sweep and 2,048-coalition ablation.
- [CHANGELOG.md](./CHANGELOG.md) lists changes by release (`0.1.0` through `0.4.0`).
- [CONTRIBUTING.md](./CONTRIBUTING.md) lists the local Rust and Python checks.
- [SECURITY.md](./SECURITY.md) covers reporting a vulnerability.

---

## Why `walras` Exists

Single-resource schedulers fail when agent teams simultaneously demand **complementary bundles** of LLM input tokens, GPU sandbox seconds, tool rate-limit slots, and human review bandwidth ($\min_j x_{ij} / a_{ij}$). Static per-resource quotas strand bottleneck-coupled slack, while sequential single-resource auctions miss cross-resource general-equilibrium shadow prices.

Named after **Léon Walras** (1874), `walras` solves exact **Eisenberg-Gale (1959) Linear, Leontief, and CES Fisher Markets** (including weighted **Dominant Resource Fairness**, Ghodsi et al. 2011) via Pairwise Frank-Wolfe simplex drop steps and damped proportional response, plus **Arrow-Debreu (1954) Cobb-Douglas exchange**, guaranteeing Pareto optimality, exact Walras's Law ($\sum_j p_j S_j = \sum_i B_i$), weighted envy-freeness (`CEEIF`), and an explicit KKT optimality gap (`kkt_gap`).

![walras 11-crate general equilibrium money shot](./assets/money-shot.svg)

---

## Live Terminal Session

![walras live terminal session](./assets/demo.svg)

This image is the flagship sweep's real output. [`docs/demo/capture.py`](./docs/demo/capture.py) runs the command and draws what it prints, so the image can be refreshed after a change. With all 11 sibling crates installed in the virtual environment (as in [`.github/workflows/ci.yml`](./.github/workflows/ci.yml)), run:

```sh
python docs/demo/capture.py --out assets/demo.svg --title "walras 11-crate full-stack economy sweep" --shown-command "python benchmarks/bench_full_agent_economy.py" -- python benchmarks/bench_full_agent_economy.py
```

---

## Installation

The `walras` crate and the `walras` Python package are not published on crates.io or PyPI yet. Install from the repository instead.

### Rust (from git, zero Python dependencies)

```bash
cargo add walras --git https://github.com/david-engelmann/walras
```

### Python (build from a clone)

```bash
git clone https://github.com/david-engelmann/walras
cd walras
python3 -m venv .venv
source .venv/bin/activate
pip install maturin
maturin develop --release --manifest-path crates/walras-py/Cargo.toml
```

The bindings compile as `abi3` wheels targeting Python 3.9 and newer.

---

## Quickstart

### Python

```python
import walras

market = walras.FisherMarket({"tokens": 480_000.0, "gpu_sec": 1_200.0, "review_slots": 80.0})
eq = market.clear_leontief([
    walras.AgentDemand("backend", budget=60.0, weights={"tokens": 4000.0, "gpu_sec": 12.0, "review_slots": 0.5}),
    walras.AgentDemand("security", budget=40.0, weights={"tokens": 2500.0, "gpu_sec": 8.0, "review_slots": 1.2}),
])
assert eq.converged and eq.envy_free and eq.walras_law_residual < 1e-9 and eq.kkt_gap < 1e-9

# Complementary CES Fisher clearing (rho = -1.0 harmonic-mean complements)
ces = market.clear_ces([
    walras.CesAgentDemand("backend", budget=60.0, weights={"tokens": 4000.0, "gpu_sec": 12.0, "review_slots": 0.5}, rho=-1.0),
    walras.CesAgentDemand("security", budget=40.0, weights={"tokens": 2500.0, "gpu_sec": 8.0, "review_slots": 1.2}, rho=-1.0),
])
assert ces.converged and ces.kkt_gap < 1e-8
```

### Rust

```rust
use std::collections::BTreeMap;
use walras::{AgentDemand, CesAgentDemand, FisherMarket};

fn main() -> Result<(), walras::WalrasError> {
    let supplies = BTreeMap::from([("tokens".into(), 480_000.0), ("gpu_sec".into(), 1_200.0)]);
    let market = FisherMarket::new(supplies, 1_000, 1e-10)?;

    let leontief = market.clear_leontief(&[
        AgentDemand::new("backend", 60.0, BTreeMap::from([("tokens".into(), 4_000.0), ("gpu_sec".into(), 12.0)]))?,
        AgentDemand::new("security", 40.0, BTreeMap::from([("tokens".into(), 2_500.0), ("gpu_sec".into(), 8.0)]))?,
    ])?;
    assert!(leontief.converged && leontief.envy_free && leontief.kkt_gap < 1e-9);

    let ces = market.clear_ces(&[
        CesAgentDemand::new("backend", 60.0, BTreeMap::from([("tokens".into(), 4_000.0), ("gpu_sec".into(), 12.0)]), -1.0)?,
        CesAgentDemand::new("security", 40.0, BTreeMap::from([("tokens".into(), 2_500.0), ("gpu_sec".into(), 8.0)]), -1.0)?,
    ])?;
    assert!(ces.converged && ces.kkt_gap < 1e-8);
    Ok(())
}
```

---

## Mathematical Specification

1. **Eisenberg-Gale Convex Program (Linear, Leontief DRF & CES Fisher Markets):**
   Given resource supplies $S_j > 0$ and buyer budgets $B_i > 0$, competitive Fisher equilibrium maximizes budget-weighted Nash Social Welfare:
   $$\max_{x \ge 0} \sum_{i=1}^n B_i \ln u_i(x_i) \quad \text{s.t.} \quad \sum_{i=1}^n x_{ij} \le S_j \;\;\forall j$$
   - **Linear (`clear_linear`):** $u_i(x_i) = \sum_j v_{ij} x_{ij}$, solved via Zhang (2011) proportional response $b_{ij}^{(t+1)} = B_i \frac{v_{ij} x_{ij}^{(t)}}{u_i(x_i^{(t)})}$.
   - **Leontief / Weighted DRF (`clear_leontief`):** $u_i(x_i) = \min_{j : a_{ij} > 0} \frac{x_{ij}}{a_{ij}}$, solved via Pairwise Frank-Wolfe with exact line search and away/drop steps on the dual price simplex ($p_j = 0$ on non-bottleneck slack resources).
   - **CES (`clear_ces`):** $u_i(x_i) = \big(\sum_j \alpha_{ij} x_{ij}^{\rho_i}\big)^{1/\rho_i}$ for $\rho_i < 1$ (with the $\rho_i \to 0$ limit reducing smoothly to Cobb-Douglas), solved via geometrically damped proportional response so strongly complementary regimes ($\rho_i \le -1$) converge cleanly without period-2 oscillation.
2. **Arrow-Debreu Cobb-Douglas Exchange (`clear_arrow_debreu`):**
   Each agent $i$ brings initial endowment $\omega_{ij} \ge 0$ ($S_j = \sum_i \omega_{ij} > 0$) and preference shares $\alpha_{ij}$ ($\sum_j \alpha_{ij} = 1$). Equilibrium prices satisfy the spending-power fixed point $p = M^T p$ normalized to $\sum_j p_j S_j = 1$, yielding $x_{ij}^* = \alpha_{ij} \frac{\sum_k p_k \omega_{ik}}{p_j}$.
3. **Walras's Law, Weighted Envy-Freeness (`CEEIF`) & `kkt_gap`:**
   Every equilibrium verifies $|\sum_j p_j S_j - \sum_i B_i|$ (`walras_law_residual`), budget-normalized envy ratios $\max_{i \ne k} \frac{u_i(x_k \cdot B_i / B_k)}{u_i(x_i)} \le 1 + \epsilon$ (`envy_free`), and a relative KKT / duality optimality certificate `kkt_gap` (`0.0` at exact optimum).

---

## API Reference

| Type / Function | Signature | Description |
| :--- | :--- | :--- |
| `AgentDemand` | `(id, budget, weights)` | Buyer budget $B_i > 0$ and resource valuations/recipe weights $w_{ij} \ge 0$ for Linear and Leontief Fisher markets. |
| `CesAgentDemand` | `(id, budget, weights, rho)` | Buyer budget $B_i > 0$, positive weights $\alpha_{ij}$, and substitution parameter $\rho_i < 1$ for CES Fisher markets. |
| `ExchangeAgent` | `(id, endowments, preferences)` | Agent endowment vector $\omega_i$ and Cobb-Douglas preference weights $\alpha_i$ for Arrow-Debreu exchange. |
| `FisherMarket` | `(supplies, max_iter=1000, tol=1e-10)` | Multi-resource Fisher market solver (`to_bytes` / `from_bytes` / `pickle`). |
| `market.clear_linear` | `(buyers) -> MarketEquilibrium` | Eisenberg-Gale Linear Fisher equilibrium via proportional response. |
| `market.clear_leontief` | `(buyers) -> MarketEquilibrium` | Exact Leontief / weighted Dominant Resource Fairness (`DRF`) equilibrium via Pairwise Frank-Wolfe. |
| `market.clear_ces` | `(buyers) -> MarketEquilibrium` | Constant Elasticity of Substitution ($\rho_i < 1$) Fisher equilibrium via damped proportional response. |
| `clear_arrow_debreu` | `(agents, max_iter=600, tol=1e-12) -> MarketEquilibrium` | Multi-endowment Cobb-Douglas Walrasian exchange equilibrium. |
| `MarketEquilibrium` | result struct / class | Exposes `prices`, `allocations`, `utilities`, `nash_social_welfare`, `max_excess_demand`, `walras_law_residual`, `envy_free`, `max_envy_ratio`, `iterations`, `converged`, and `kkt_gap`. |

---

## Flagship Benchmark: Full-Stack 11-Crate Autonomous Economy

[`benchmarks/bench_full_agent_economy.py`](./benchmarks/bench_full_agent_economy.py) runs all **11** Agent Economics mechanism libraries (`walras`, `harsanyi`, `kamenica`, `pigou`, `deror`, `vickrey`, `kantor`, `weitzman`, `brierbook`, `chow`, `wald`) together across 300 multi-stage tasks. The design is locked in [`benchmarks/SCENARIO.md`](./benchmarks/SCENARIO.md) (`seed = 20261128`, common random numbers); the `ALL_OFF` baseline is an adversary that picks its best static cutoff $c^*(r)$ per deceptive rate from the full grid $\{0.60, 0.70, 0.80, 0.90\}$, so every comparison is against the strongest static baseline rather than a strawman:

```text
walras Full-Stack 11-Crate Autonomous Economy — Pre-Registered Sweep (N = 300 tasks)
     r   c*(r)         W_ON    W_bestOFF           dW   Expl_ON  Expl_OFF    Spend_ON   Spend_OFF
  0.04    0.80       2900.4       1090.2       1810.2         0         0      3758.5      2537.1
  0.08    0.80       2690.9       1008.5       1682.3         0         0      3766.2      2546.6
  0.12    0.80       2361.9        702.4       1659.5         0         0      3763.2      2584.6
  0.16    0.80       2129.5        547.2       1582.3         0         0      3722.8      2603.6
  0.20    0.80       1738.6        405.4       1333.2         0         0      3719.2      2622.6
Median dW vs best_OFF across rates: +1659.5 | Worst-cell dW: +1333.2
```

<!-- bench-provenance:start -->
> **Library / wall time (central `r = 0.12` cell):** median **104.04 ms** (IQR 95.73 to 111.12 ms) over 5 runs · Linux x86_64 (shared VM) · Python 3.12.3 · measured at parent `115d3d3` · outcome lines verified identical across all runs · [raw sweep](./benchmarks/results/economy_sweep.json) · [ablation](./benchmarks/results/crate_ablation.json) · [latest.json](./benchmarks/results/latest.json)
<!-- bench-provenance:end -->

| Deceptive rate | `ALL_ON` welfare | Best `OFF` welfare ($c^* = 0.80$) | $\Delta W$ | Exploits `ON` / best `OFF` |
| :--- | ---: | ---: | ---: | :--- |
| 4% | +2900.4 | +1090.2 | +1810.2 | 0 / 0 |
| 8% | +2690.9 | +1008.5 | +1682.3 | 0 / 0 |
| 12% | +2361.9 | +702.4 | +1659.5 | 0 / 0 |
| 16% | +2129.5 | +547.2 | +1582.3 | 0 / 0 |
| 20% | +1738.6 | +405.4 | +1333.2 | 0 / 0 |

Median $\Delta W$ across rates: **+1659.5**. Worst cell: **+1333.2**. `ALL_ON` wins at every rate, clears 136 of 300 tasks against the `OFF` stack's 95, and records zero exploits at every rate (the exploit-heavy `OFF` cells sit at lower cutoffs that the best-of-grid adversary rejects, down to welfare `-5275.1` with 21 exploits at $c = 0.60, r = 20\%$). The priced stack spends more on verification than the baseline (`3763.2` vs. `2584.6` at $r = 12\%$) and wins on net welfare anyway.

[`benchmarks/bench_crate_ablation.py`](./benchmarks/bench_crate_ablation.py) evaluates all **$2^{11} = 2{,}048$ coalitions** of the 11 crates at the central rate: $W(\text{ALL\_ON}) = +2361.9$, $W(\text{ALL\_OFF}) = +702.4$, Shapley efficiency error $5.2 \times 10^{-12}$, cross-checked against [`harsanyi`](https://github.com/david-engelmann/harsanyi)'s own Shapley engine to $2.3 \times 10^{-12}$. Largest Shapley values: `walras` `+875.1`, `brierbook` `+259.6`, `vickrey` `+227.2`, `harsanyi` `+219.4`. `pigou` is honestly negative in this economy (`-293.9`): its congestion tolls cost more than the contention they prevent at this load. Strongest pairwise synergy: `brierbook` + `chow` (`+465.8`). Every number traces directly to [`benchmarks/results/economy_sweep.json`](./benchmarks/results/economy_sweep.json) and [`benchmarks/results/crate_ablation.json`](./benchmarks/results/crate_ablation.json).

---

## Equilibrium Certificates and CES Clearing (0.4.0)

Every solver exports a `kkt_gap` certificate on `MarketEquilibrium`: a relative KKT residual at the returned state, where `0.0` is an exact equilibrium. For the Fisher solvers it is the worst buyer's relative bang-per-buck / duality gap (no buyer could gain more than that fraction by re-optimizing at the returned prices); for Arrow-Debreu it is the final fixed-point share movement. A run that hits its iteration cap reports a large `kkt_gap` instead of silently passing, and [`crates/walras/tests/phase2_ces.rs`](./crates/walras/tests/phase2_ces.rs) asserts the certificate is small exactly when the solver converges and large when iteration-capped.

`FisherMarket.clear_ces` clears CES Fisher markets, $u_i(x) = (\sum_j \alpha_{ij} x_j^{\rho_i})^{1/\rho_i}$ with per-buyer $\rho_i < 1$ ($\rho_i = 0$ is the Cobb-Douglas limit, whose closed-form prices the test suite checks to machine precision), via damped proportional response. Raw proportional response enters a limit cycle on strongly complementary markets (at $\rho = -2$ its gap stalls at `0.297` forever), whereas the geometrically damped update shares the exact same fixed point and converges in tens of iterations.

---

## The Agent Economics Suite

Each library implements one mechanism for one decision an autonomous agent system makes repeatedly.

| Library | Mechanism |
| :--- | :--- |
| [`chow`](https://github.com/david-engelmann/chow) | Costly state verification, Bellman cascades, and spot-audit scheduling |
| [`wald`](https://github.com/david-engelmann/wald) | Anytime-valid betting e-processes, confidence sequences, and drift detectors |
| [`brierbook`](https://github.com/david-engelmann/brierbook) | Correlation-discounted judge markets, calibration reports, and Bayesian Truth Serum |
| [`kantor`](https://github.com/david-engelmann/kantor) | Shadow-priced, dependency-closed context compilation and submodular overlap discounting |
| [`deror`](https://github.com/david-engelmann/deror) | Non-monetary karma clearinghouse, matching, advance locks, and deadlock netting |
| [`pigou`](https://github.com/david-engelmann/pigou) | Multi-resource congestion tolls, per-tenant budget caps, and queue admission pricing |
| [`weitzman`](https://github.com/david-engelmann/weitzman) | Pandora's Box reservation prices, conjugate prior updates, and sequential search |
| [`harsanyi`](https://github.com/david-engelmann/harsanyi) | Counterfactual DAG Shapley credit attribution, Owen sampling, and step pruning |
| [`vickrey`](https://github.com/david-engelmann/vickrey) | Second-score procurement auctions, optimal reserve scores, VCG, and escrows |
| [`kamenica`](https://github.com/david-engelmann/kamenica) | Rational-inattention channel frontier compression and persuasion auditing |
| **`walras`** *(this repo)* | Fisher, CES, and Arrow-Debreu general equilibrium clearing with KKT certificates |
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Pre-registered benchmarks comparing each mechanism against strong baselines |

---

## License

MIT License. Copyright (c) 2026 David Engelmann. See [LICENSE](./LICENSE).
