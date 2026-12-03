# walras API reference

All items live in [`crates/walras/src/lib.rs`](../crates/walras/src/lib.rs). Every fallible Rust call returns `Result<_, WalrasError>`, and the Python bindings in [`crates/walras-py`](../crates/walras-py/src/lib.rs) raise `ValueError` with the same message. Python parameter defaults below match [`__init__.pyi`](../crates/walras-py/python/walras/__init__.pyi).

## Buyer and exchange agent inputs

### `AgentDemand::new(id, budget, weights)`

Specifies one buyer in a Linear or Leontief Fisher market:
- `id`: unique non-whitespace buyer identifier.
- `budget`: finite positive budget $B_i > 0$.
- `weights`: map from resource name to finite non-negative valuation/recipe weight $w_{ij} \ge 0$, with at least one strictly positive entry on a market resource.

### `CesAgentDemand::new(id, budget, weights, rho)`

Specifies one buyer in a CES Fisher market, $u_i(x_i) = (\sum_j \alpha_{ij} x_{ij}^{\rho_i})^{1/\rho_i}$:
- `id`, `budget`, `weights`: validated identically to `AgentDemand::new`.
- `rho`: finite substitution exponent strictly below `1.0` ($\rho_i < 1.0$). Values near `0.0` ($|\rho_i| < 10^{-7}$) evaluate the exact Cobb–Douglas limit; negative values ($\rho_i < 0$) model complementary bundles approaching Leontief as $\rho_i \to -\infty$.

### `ExchangeAgent::new(id, endowments, preferences)`

Specifies one participant in an Arrow–Debreu Cobb–Douglas exchange economy:
- `id`: unique non-whitespace agent identifier.
- `endowments`: map from resource name to finite non-negative initial endowment $\omega_{ij} \ge 0$ (with positive total value across goods).
- `preferences`: map from resource name to finite non-negative preference weight $\alpha_{ij} \ge 0$ (internally normalized to sum to `1.0`; at least one entry must be `> 0`).

## Fisher markets

### `FisherMarket::new(supplies, max_iter, tol)`

Constructs a multi-resource Fisher market solver:
- `supplies`: non-empty map from non-whitespace resource ID to finite strictly positive supply $S_j > 0$.
- `max_iter`: maximum solver iterations (`> 0`, Python default `1000`).
- `tol`: convergence tolerance (`finite, > 0`, Python default `1e-10`).

Across all three Fisher solvers, buyer IDs must be unique, every positive weight must reference a resource in `supplies`, and every resource in `supplies` must be positively desired by at least one buyer (`WalrasError::UndesiredResource` otherwise).

### `FisherMarket::clear_linear(buyers)`

Clears an Eisenberg–Gale Linear Fisher market ($u_i(x_i) = \sum_j w_{ij} x_{ij}$) via Zhang (2011) proportional response.

### `FisherMarket::clear_leontief(buyers)`

Clears an Eisenberg–Gale Leontief Fisher market ($u_i(x_i) = \min_{j : w_{ij} > 0} x_{ij} / w_{ij}$, weighted Dominant Resource Fairness) via Pairwise Frank–Wolfe with away/drop simplex steps and exact step-size line search on the dual objective. Resources that are not saturated at equilibrium receive price `0.0`, while scarce bottleneck resources absorb all buyer budgets.

### `FisherMarket::clear_ces(buyers)`

Clears a heterogeneous-$\rho_i$ CES Fisher market via geometrically damped proportional response, avoiding the period-2 oscillations of raw proportional response when $\rho_i < -1$.

## Arrow–Debreu exchange

### `clear_arrow_debreu(agents, max_iter, tol)`

Clears a multi-endowment Cobb–Douglas exchange economy (Python defaults `max_iter=600`, `tol=1e-12`). Requires at least one agent, unique agent IDs, positive aggregate supply on every referenced good, and positive aggregate demand on every supplied good. Normalizes equilibrium prices to $\sum_j p_j S_j = 1.0$.

## Equilibrium output

### `MarketEquilibrium`

Returned by `clear_linear`, `clear_leontief`, `clear_ces`, and `clear_arrow_debreu`:
- `prices`: equilibrium unit price $p_j \ge 0$ per resource.
- `allocations`: nested map `buyer_id -> {resource_id -> quantity}`.
- `utilities`: realized utility $u_i(x_i)$ per buyer/agent.
- `nash_social_welfare`: budget-weighted log-utility objective $\sum_i B_i \ln u_i(x_i)$ (or endowment-income-weighted in Arrow–Debreu).
- `max_excess_demand`: worst-case positive excess demand $\max_j (\sum_i x_{ij} - S_j)^+$ across resources.
- `walras_law_residual`: $|\sum_j p_j S_j - \sum_i B_i|$ in Fisher markets, or $|\sum_j p_j (\sum_i x_{ij} - \sum_i \omega_{ij})|$ in Arrow–Debreu.
- `envy_free` and `max_envy_ratio`: whether budget-normalized envy ratio $\max_{i \ne k} u_i(x_k \cdot B_i / B_k) / u_i(x_i) \le 1 + 10^{-5}$ (in Arrow–Debreu, whether every agent prefers its own bundle to any other bundle affordable at its endowment income).
- `iterations` and `converged`: iteration count taken and whether the solver met `tol` within `max_iter`.
- `kkt_gap`: relative KKT / duality optimality residual at the returned state (`0.0` at exact equilibrium; strictly small when `converged == true`, and large when `max_iter` cut convergence short).

## Snapshots and errors

`FisherMarket::to_bytes()` and `FisherMarket::from_bytes(bytes)` serialize and validate the `WL01` binary snapshot (`supplies`, `max_iter`, `tol`); corrupt or truncated bytes return `WalrasError::CorruptedSnapshot`. Python `FisherMarket` supports `pickle.dumps` and `pickle.loads`. `WalrasError` covers empty or non-positive supplies, invalid solver tolerances, empty/duplicate buyers, unknown or undesired resources, and corrupt snapshots.
