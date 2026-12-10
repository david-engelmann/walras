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

**Verdict: Loss on raw task count vs exact Integer Program (`136` vs `160` tasks; `-24`), and Tie on full-stack welfare once equal-split starvation and synthetic OFF penalties are removed (`+127.6`, range `-190.9` to `+760.9`, signs `-+-+-`). Role: reference / teaching implementation of Fisher equilibrium.**

![walras vs exact integer program and clean stack baseline](https://raw.githubusercontent.com/david-engelmann/walras/main/assets/money-shot.svg)

> **Quarantine note:** The legacy `3.87x` welfare headline (`0` vs `32` exploits) is permanently quarantined suite-wide and must not be cited.

In the pre-registered [`scalepan` v0.5 audit](https://github.com/david-engelmann/scalepan/blob/main/docs/results.md) (5 fixed SplitMix64 seeds `[20261129..20261204]`, `walras/benchmarks/economy.py` data):

| Comparison (Strongest Simple Baseline) | `walras` | Strongest Baseline | Margin (5-Seed Spread) | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| **Task Allocation Throughput** vs Exact IP | 136 tasks (`33+56+27+20`) | **160 tasks** (`0+104+48+8`) | **`-24` tasks** (`-24` to `-24`, `-----`) | **Loss** |
| **Stack Welfare (Isolated, `r=0.12`)** vs IP-160 + every check | +3,030.6 | +2,903.0 *(strongest of IP check / OFF)* | **`+127.6`** (`-190.9` to `+760.9`, `-+-+-`) | **Tie** |
| **Stack Welfare (With Sec 5 synthetic penalties, `r=0.12`)** vs 95-task OFF | +3,030.6 | +1,500.8 *(equal-split 95 tasks)* | `+1,529.8` (`+1,191.5` to `+1,896.6`, `+++++`) | Conditional |

**Why the old stack margin collapsed (Assumptions):**
- **Fairness vs throughput trade-off:** `walras` enforces equal-budget Leontief fairness across all 4 teams (`136` tasks vs `95` for equal resource quarter-split), whereas an unconstrained Integer Program packs `160` tasks by zeroing `backend` (`+24` tasks).
- **Synthetic baseline penalties (`walras` SCENARIO Section 5):** The previous `+1,659.5` stack gap relied on starving `ALL_OFF` to `95` equal-split tasks AND charging OFF synthetic penalties (`0.75x` shirking, `1.25x` spam, congestion retries, lock delay). With clean isolated costs and an IP-160 allocator running unconditional checks on every task, the margin flips sign on `2/5` seeds (`-+-+-`).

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
