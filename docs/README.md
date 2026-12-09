# walras docs

This folder documents the `walras` crate, its Python bindings, and its full-stack 11-crate general-equilibrium simulation. Every page names the types and functions in [`crates/walras/src/lib.rs`](../crates/walras/src/lib.rs) that implement each solver.

## Install

```sh
pip install walras   # Python 3.9+ (prebuilt wheels)
cargo add walras   # Rust
```

| Page | What it covers |
| :--- | :--- |
| [api.md](./api.md) | Every public type and solver, its parameters, defaults, equilibrium fields, `kkt_gap` certificates, and errors |
| [how-it-works.md](./how-it-works.md) | The quickstart Linear, Leontief DRF, and Arrow-Debreu markets worked by hand, with a runnable check |
| [../examples/README.md](../examples/README.md) | Runnable Python and Rust examples (`quickstart`, `ces_and_kkt`) with captured outputs |
| [../README.md](../README.md) | Overview, reproducible `cargo run` quickstart, scope table, math specification, and 11-crate benchmark |
| [../benchmarks/SCENARIO.md](../benchmarks/SCENARIO.md) | Pre-registered experimental protocol for the 11-crate economy sweep and $2^{11} = 2{,}048$-coalition Shapley ablation |
| [../crates/walras/examples/quickstart.rs](../crates/walras/examples/quickstart.rs) | The Rust quickstart shown in the README |
| [../examples/quickstart.py](../examples/quickstart.py) | The matching flow through the Python `abi3` bindings |
| [../crates/walras/tests/phase1_oracles.rs](../crates/walras/tests/phase1_oracles.rs) | Oracle tests checking KKT optimality, Walras's Law, weighted envy-freeness (`CEEIF`), and 10k snapshot fuzzing |
| [../crates/walras/tests/phase2_ces.rs](../crates/walras/tests/phase2_ces.rs) | Closed-form Cobb-Douglas ($\rho = 0$) and CES demand verification plus `kkt_gap` convergence certificates |
| [../benchmarks/bench_full_agent_economy.py](../benchmarks/bench_full_agent_economy.py) | 5x4 deceptive-rate sweep ([../benchmarks/results/economy_sweep.json](../benchmarks/results/economy_sweep.json), [../benchmarks/results/latest.json](../benchmarks/results/latest.json)) |
| [../benchmarks/bench_crate_ablation.py](../benchmarks/bench_crate_ablation.py) | Exact 2,048-coalition Shapley value and pairwise interaction matrix ([../benchmarks/results/crate_ablation.json](../benchmarks/results/crate_ablation.json)) |
| [demo/capture.py](./demo/capture.py) | Renders a real command's stdout to an SVG, used for [../assets/demo.svg](../assets/demo.svg) |
| [../CHANGELOG.md](../CHANGELOG.md) | Release history from `0.1.0` through `0.4.0` |
| [../CONTRIBUTING.md](../CONTRIBUTING.md) | Local formatting, clippy, rustdoc, stubtest, mypy, and test checks |
| [math.md](./math.md) | Formal equations, decision rules, and theoretical guarantees |

Running `cargo doc --no-deps -p walras --open` builds the full Rust API reference locally from source comments.

## The three parts

1. **Fisher markets (`clear_linear`, `clear_leontief`, `clear_ces`).** Buyers bring positive currency or priority budgets $B_i$ and resource weights over fixed cluster supplies $S_j$. `clear_linear` solves substitutable utilities via Zhang (2011) proportional response; `clear_leontief` solves fixed-proportion bottleneck recipes (weighted Dominant Resource Fairness) via Pairwise Frank-Wolfe on the dual simplex; `clear_ces` bridges the two across $\rho_i < 1$ via damped proportional response. See [api.md](./api.md#fisher-markets).
2. **Arrow-Debreu exchange (`clear_arrow_debreu`).** When multi-agent teams bring distinct initial resource endowments $\omega_{ij}$ rather than scalar budgets, `clear_arrow_debreu` computes competitive Cobb-Douglas market-clearing prices and trades so every team maximizes utility within the value of its endowment. See [api.md](./api.md#arrow-debreu-exchange).
3. **Equilibrium verification (`MarketEquilibrium` and `kkt_gap`).** Every solver checks Walras's Law, excess demand, budget-normalized envy ratios, and a relative KKT / duality optimality certificate `kkt_gap` so non-converged or iteration-capped runs never pass silently. See [api.md](./api.md#equilibrium-output).
