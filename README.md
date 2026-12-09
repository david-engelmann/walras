<div align="center">

![walras, market clearing for shared GPU, context, and review budgets](https://raw.githubusercontent.com/david-engelmann/walras/main/assets/banner.jpg)

# walras

**Allocate shared GPU, token, and review budgets across agent teams using Fisher market equilibrium**

[![CI](https://github.com/david-engelmann/walras/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/walras/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/walras?style=flat-square&color=F59E0B)](https://crates.io/crates/walras)
[![docs.rs](https://img.shields.io/docsrs/walras?style=flat-square)](https://docs.rs/walras)
[![PyPI](https://img.shields.io/pypi/v/walras?style=flat-square&color=3776AB)](https://pypi.org/project/walras/)
[![Python 3.9+](https://img.shields.io/badge/python-3.9%2B%20(abi3)-3776AB?style=flat-square&logo=python&logoColor=white)](https://github.com/david-engelmann/walras/blob/main/crates/walras-py/pyproject.toml)
[![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-10B981?style=flat-square&logo=rust)](https://github.com/david-engelmann/walras/blob/main/crates/walras/src/lib.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-F59E0B?style=flat-square)](https://github.com/david-engelmann/walras/blob/main/LICENSE)

[**The Problem**](#the-problem) · [**Did It Work?**](#did-it-actually-work) · [**Quickstart**](#30-second-quickstart) · [**Docs**](#install--docs)

</div>

---

## The Problem

Giving every agent team an equal static split of GPU seconds, context tokens, and human review slots wastes resources: a team gated by review slots leaves extra GPU time sitting idle, while another team starves on context tokens.

`walras` clears multi-resource markets cleanly (Linear, Leontief DRF, CES complements, and Arrow-Debreu exchange) and attaches machine-checked equilibrium certificates (`envy_free`, `walras_law_residual`, `kkt_gap`). It is also the integration host benchmark for all 11 libraries working together.

## Did It Actually Work?

**Yes: +43% task throughput on market clearing alone, and +1,659.5 median net welfare with zero safety exploits across the full 11-library stack.**

![walras full-stack benchmark and crate contributions](https://raw.githubusercontent.com/david-engelmann/walras/main/assets/money-shot.svg)

| Deceptive Task Rate (300 tasks) | Full Stack ON Welfare | Best Static Cutoff Welfare | Net Gain | Exploits (Stack ON) |
| :--- | :--- | :--- | :--- | :--- |
| `4%` adversarial | **2,900.4** | 1,090.2 (`c*=0.8`) | **+1,810.2** | **0** |
| `12%` (central cell) | **2,361.9** | 702.4 (`c*=0.8`) | **+1,659.5** | **0** |
| `20%` adversarial | **1,738.6** | 405.4 (`c*=0.8`) | **+1,333.2** | **0** |

**What the 2,048-subset ablation revealed:**
- **Positive drivers (`crate_ablation.json` at `12%`):** Market resource clearing (`walras +875.1`), judge aggregation (`brierbook +259.6`), procurement (`vickrey +227.2`), DAG pruning (`harsanyi +219.4`), search (`weitzman +164.8`), context packing (`kantor +114.7`), and lock matching (`deror +104.2`).
- **Safety costs in this scenario:** `wald` stayed idle on clean tasks (`0.0`), while `chow` (`-15.2`) and `pigou` (`-293.9`) charged real verification/congestion safety taxes that reduce raw clean-task throughput in exchange for `0` exploits.

## 30-Second Quickstart

```sh
pip install walras   # Python 3.9+ (prebuilt wheels)
cargo add walras   # Rust
```

**Rust:**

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

**Python:**

```python
import walras

market = walras.FisherMarket({"tokens": 480_000.0, "gpu_sec": 1_200.0, "review_slots": 80.0})
eq = market.clear_leontief([
    walras.AgentDemand("backend", budget=60.0, weights={"tokens": 4000.0, "gpu_sec": 12.0, "review_slots": 0.5}),
    walras.AgentDemand("security", budget=40.0, weights={"tokens": 2500.0, "gpu_sec": 8.0, "review_slots": 1.2}),
])
assert eq.converged and eq.envy_free and eq.walras_law_residual < 1e-9
```

<details>
<summary>Terminal session recording</summary>

![walras live terminal session](https://raw.githubusercontent.com/david-engelmann/walras/main/assets/demo.svg)

</details>

## Install & Docs

**Rust** (`crates/walras`):

```sh
cargo add walras
```

Or in `Cargo.toml`:

```toml
[dependencies]
walras = "0.4"
```

**Python 3.9+** (`crates/walras-py`):

```sh
pip install walras
```

Prebuilt wheels for Linux (`x86_64`, `aarch64`), macOS (`x86_64`, `aarch64`), and Windows (`x64`) are also attached to [GitHub Releases](https://github.com/david-engelmann/walras/releases/latest). Or build from source:

```sh
python3 -m venv .venv
./.venv/bin/pip install maturin
./.venv/bin/maturin develop --release --manifest-path crates/walras-py/Cargo.toml
```

**Documentation:**
- [How it works](https://github.com/david-engelmann/walras/blob/main/docs/how-it-works.md): How Fisher, CES, and Arrow-Debreu clearing work in practice
- [Math spec](https://github.com/david-engelmann/walras/blob/main/docs/math.md): Eisenberg-Gale convex programs and KKT certificates
- [API reference](https://github.com/david-engelmann/walras/blob/main/docs/api.md): All Rust & Python solvers, certificates, and error types
- [Sweep & ablation JSON](https://github.com/david-engelmann/walras/blob/main/benchmarks/results/economy_sweep.json): Full 5-rate stack comparison and 2,048-subset Shapley data

## The Agent Economics Suite

| Library | What it does |
| :--- | :--- |
| [`chow`](https://github.com/david-engelmann/chow) | Decide when to trust, verify, or block agent actions using tiered verification thresholds and spot audits |
| [`wald`](https://github.com/david-engelmann/wald) | Early stopping for AI evals and drift monitors using anytime-valid sequential e-processes |
| [`brierbook`](https://github.com/david-engelmann/brierbook) | Aggregate AI judge scores using Brier scoring, correlation discounting, and Bayesian Truth Serum |
| [`kantor`](https://github.com/david-engelmann/kantor) | Pack high-value chunks into an LLM context budget using shadow pricing, dependency closure, and deduplication |
| [`deror`](https://github.com/david-engelmann/deror) | Schedule shared locks across AI agents using karma credits, stable matching, and deadlock cycle netting |
| [`pigou`](https://github.com/david-engelmann/pigou) | Prevent 429 retry storms across AI agent fleets using priority admission and dynamic congestion pricing |
| [`weitzman`](https://github.com/david-engelmann/weitzman) | Order model and tool calls and stop early using Weitzman's Pandora's Box reservation prices |
| [`harsanyi`](https://github.com/david-engelmann/harsanyi) | Attribute credit and prune deadweight steps in multi-agent DAGs using Shapley values |
| [`vickrey`](https://github.com/david-engelmann/vickrey) | Pick the best agent bid and verify delivery using truthful VCG auctions and refundable deposits |
| [`kamenica`](https://github.com/david-engelmann/kamenica) | Compress agent telemetry and audit misleading summaries using rational inattention and Bayesian persuasion |
| **`walras`** *(this repo)* | Allocate shared GPU, token, and review budgets across agent teams using Fisher market equilibrium |
| [`scalepan`](https://github.com/david-engelmann/scalepan) | Pre-registered benchmark suite comparing agent-economics libraries against strong simple baselines on shared random streams |

## License

MIT. Copyright (c) 2026 David Engelmann. See [LICENSE](https://github.com/david-engelmann/walras/blob/main/LICENSE).
