# How walras works, with numbers

This page works the README quickstart markets by hand and shows how substitutable (`clear_linear`), fixed-proportion (`clear_leontief`), and endowment-exchange (`clear_arrow_debreu`) solvers price the same capacities differently. The Python block at the end prints each result. The solver code is in [`crates/walras/src/lib.rs`](../crates/walras/src/lib.rs).

## 1. Linear Fisher market (substitutable capacities)

A cluster supplies `100,000` `tokens` and `600` `gpu_sec`. Two buyers bring fixed currency or priority budgets:

| Buyer | Budget $B_i$ | Token value $v_{i,\text{tok}}$ | GPU value $v_{i,\text{gpu}}$ | Marginal rate $v_{\text{gpu}} / v_{\text{tok}}$ |
| :--- | ---: | ---: | ---: | ---: |
| `coder` | `60` | `1` | `20` | `20.0` |
| `researcher` | `40` | `3` | `2` | `0.667` |

`coder` values GPU seconds 20 times as much as tokens, while `researcher` values tokens more than GPU seconds. Because total GPU supply is small (`600` seconds), `coder`'s budget (`60`) buys the entire `600` GPU seconds and still has budget left over to buy tokens alongside `researcher`.

For `coder` to buy both goods willingly at equilibrium, its bang per dollar on both goods must tie:

$$\frac{20}{p_{\text{gpu}}} = \frac{1}{p_{\text{tok}}} \implies p_{\text{gpu}} = 20 \, p_{\text{tok}}$$

Walras's Law requires total resource value to equal total buyer budgets (`60 + 40 = 100`):

$$100{,}000 \, p_{\text{tok}} + 600 \, (20 \, p_{\text{tok}}) = 112{,}000 \, p_{\text{tok}} = 100 \implies p_{\text{tok}} = \frac{1}{1{,}120} \approx 0.00089286, \quad p_{\text{gpu}} = \frac{1}{56} \approx 0.01785714$$

At those prices:
- `coder` spends $600 \times \frac{1}{56} = \frac{75}{7} \approx 10.71$ on all `600` `gpu_sec`, and the remaining $\frac{345}{7}$ on $\frac{345}{7} \times 1{,}120 = 55{,}200$ `tokens`, reaching utility $55{,}200 \times 1 + 600 \times 20 = 67{,}200$.
- `researcher` spends all `40` on $40 \times 1{,}120 = 44{,}800$ `tokens` (`0` `gpu_sec`, since its GPU bang-per-buck $2 / (1/56) = 112$ is far below its token bang-per-buck $3 \times 1{,}120 = 3{,}360$), reaching utility $44{,}800 \times 3 = 134{,}400$.
- Tokens sum to $55{,}200 + 44{,}800 = 100{,}000$, GPU seconds sum to `600`, and neither buyer envies the other's budget-scaled bundle (`envy_free = True`).

## 2. Leontief Fisher market (weighted Dominant Resource Fairness)

Now interpret the exact same weights `(1, 20)` and `(3, 2)` as fixed-proportion task recipes: one `coder` task needs `1` token and `20` GPU seconds, while one `researcher` task needs `3` tokens and `2` GPU seconds.

- `gpu_sec` (`600` total) is the sole bottleneck; `tokens` (`100,000` available) has abundant slack.
- Complementary slackness sets $p_{\text{tok}} = 0$ on the slack resource, so `gpu_sec` absorbs the entire `100` budget: $p_{\text{gpu}} = \frac{100}{600} = \frac{1}{6} \approx 0.16666667$.
- `coder` (`60` budget) affords $60 / (1/6) = 360$ `gpu_sec`, running $360 / 20 = 18.0$ tasks (consuming `18` tokens).
- `researcher` (`40` budget) affords $40 / (1/6) = 240$ `gpu_sec`, running $240 / 2 = 120.0$ tasks (consuming `360` tokens).
- The dual Pairwise Frank-Wolfe gap is `0.0` (`kkt_gap = 0.0`).

## 3. Arrow-Debreu exchange (`clear_arrow_debreu`)

Two teams bring initial resource endowments rather than currency budgets:
- `team_a` holds `(80 gpu, 10 search)` and prefers `(0.4 gpu, 0.6 search)`.
- `team_b` holds `(20 gpu, 90 search)` and prefers `(0.6 gpu, 0.4 search)`.

Aggregate supplies are `100 gpu` and `100 search`. `clear_arrow_debreu` normalizes aggregate supply value to $\sum_j p_j S_j = 1.0$, so $100 p_{\text{gpu}} + 100 p_{\text{search}} = 1 \implies p_{\text{gpu}} + p_{\text{search}} = 0.01$. Market clearing on `gpu` equates Cobb-Douglas spending to supply value:

$$0.4(80 p_{\text{gpu}} + 10 p_{\text{search}}) + 0.6(20 p_{\text{gpu}} + 90 p_{\text{search}}) = 100 p_{\text{gpu}} \implies 56 p_{\text{gpu}} = 58 p_{\text{search}}$$

Solving the two linear equations gives $p_{\text{gpu}} = \frac{29}{5{,}700} \approx 0.00508772$ and $p_{\text{search}} = \frac{28}{5{,}700} \approx 0.00491228$, trading `team_a` to `(35.862 gpu, 55.714 search)` and `team_b` to `(64.138 gpu, 44.286 search)`.

## Check it yourself

With the environment from the README's [Python install](../README.md#python-build-from-a-clone) active, run:

```python
import walras

market = walras.FisherMarket({"tokens": 100_000.0, "gpu_sec": 600.0})
buyers = [
    walras.AgentDemand("coder", 60.0, {"tokens": 1.0, "gpu_sec": 20.0}),
    walras.AgentDemand("researcher", 40.0, {"tokens": 3.0, "gpu_sec": 2.0}),
]

lin = market.clear_linear(buyers)
print("linear prices:", {k: round(v, 8) for k, v in lin.prices.items()})
print("linear allocs:", {a: {k: round(v, 2) for k, v in b.items()} for a, b in lin.allocations.items()})
print("linear utils :", {a: round(v, 2) for a, v in lin.utilities.items()}, "envy_free:", lin.envy_free)

leo = market.clear_leontief(buyers)
print("leontief prices:", {k: round(v, 8) for k, v in leo.prices.items()})
print("leontief allocs:", {a: {k: round(v, 2) for k, v in b.items()} for a, b in leo.allocations.items()})
print("leontief utils :", {a: round(v, 2) for a, v in leo.utilities.items()}, "kkt_gap:", leo.kkt_gap)

ad = walras.clear_arrow_debreu([
    walras.ExchangeAgent("team_a", {"gpu": 80.0, "search": 10.0}, {"gpu": 0.4, "search": 0.6}),
    walras.ExchangeAgent("team_b", {"gpu": 20.0, "search": 90.0}, {"gpu": 0.6, "search": 0.4}),
])
print("arrow_debreu prices:", {k: round(v, 8) for k, v in ad.prices.items()})
print("arrow_debreu allocs:", {a: {k: round(v, 3) for k, v in b.items()} for a, b in ad.allocations.items()})
```

Output:

```text
linear prices: {'gpu_sec': 0.01785714, 'tokens': 0.00089286}
linear allocs: {'coder': {'gpu_sec': 600.0, 'tokens': 55200.0}, 'researcher': {'gpu_sec': 0.0, 'tokens': 44800.0}}
linear utils : {'coder': 67200.0, 'researcher': 134400.0} envy_free: True
leontief prices: {'gpu_sec': 0.16666667, 'tokens': 0.0}
leontief allocs: {'coder': {'gpu_sec': 360.0, 'tokens': 18.0}, 'researcher': {'gpu_sec': 240.0, 'tokens': 360.0}}
leontief utils : {'coder': 18.0, 'researcher': 120.0} kkt_gap: 0.0
arrow_debreu prices: {'gpu': 0.00508772, 'search': 0.00491228}
arrow_debreu allocs: {'team_a': {'gpu': 35.862, 'search': 55.714}, 'team_b': {'gpu': 64.138, 'search': 44.286}}
```
