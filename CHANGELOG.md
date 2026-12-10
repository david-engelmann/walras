# Changelog

All notable changes to `walras` are documented in this file.

## [0.4.3] - 2026-12-10

### Changed
- Updated `README.md` (`Did It Actually Work`) and `assets/money-shot.svg` with strong-baseline `scalepan` v0.5 margins, multi-seed spreads, and honest verdicts.
- Removed the redundant `package.homepage` key from `crates/walras/Cargo.toml` to eliminate the Cargo manifest warning.

## [Unreleased]

### Fixed
- `FisherMarket::clear_ces`: stabilized utility, KKT gap, and proportional-response weights in log-space with spectral damping `eta_i = 1 / max(2, 1 - rho_i)` and closed-form demand verification so deep complements (`rho <= -3`) and large resource supplies converge without oscillation or `f64` underflow.

### Changed
- Launch-readiness packaging & polish: `crates/walras/LICENSE` for clean `.crate` archives, Python package `__version__`, live CI badge in `README.md`, automated GitHub Release artifact upload in `release.yml`, `wasm32`-safe `usize::try_from` length decoding in `from_bytes`.
- Upgraded `walras-py` Python bindings from `pyo3 0.24` to `pyo3 0.30.1` (`abi3-py39`), added `docs/` API reference and index, refreshed `assets/demo.svg` via `docs/demo/capture.py`, cleaned former-name references in `benchmarks/SCENARIO.md`, and normalized Markdown prose punctuation.

### Added
- Phase 1 correctness hardening (brief §5, gates G1-G4):
  `crates/walras/tests/phase1_oracles.rs` (10 tests) pins the Ghodsi
  et al. DRF worked example (in this solver the DRF weights enter as
  Fisher budgets; the Ghodsi allocation u = (3, 2) is the equilibrium
  at budgets (1, 2) with supporting prices p_cpu = 1/3, p_ram = 0,
  while equal budgets (1, 1) give the distinct Fisher point
  u = (45/11, 18/11) - both pinned so the semantics cannot drift),
  KKT bang-per-buck and budget-exhaustion identities for the linear
  solver on 300 random markets, Leontief KKT (min-ratio utility,
  clearing, complementary slackness) on 200 random markets, the
  Cobb-Douglas expenditure-share identity p_j x_ij = alpha_ij (p . e_i)
  on 300 random exchange economies, a symmetric 2x2 closed form,
  Walras's Law across 1,000 random markets, and a 10,000-mutation
  `from_bytes` fuzz that must never panic. Test counts: **12 Rust**
  (2 unit + 10 integration), **10 Python**.

## [0.4.2] - 2026-12-09

### Documentation
- Added one-line `pip install walras` and `cargo add walras` install commands to the top of the `README.md` quickstart, `docs/README.md`, and `docs.rs` crate docs.

## [0.4.1] - 2026-12-08

### Fixed
- Switched relative `README.md` asset and documentation links to canonical GitHub URLs so images and links render on `crates.io` and PyPI.

### Changed
- Added `homepage` metadata to `crates/walras/Cargo.toml` and updated `Cargo.lock` (`serde` / `serde_core` `1.0.230`).

## [0.4.0] - 2026-11-30

### Added
- `kkt_gap` equilibrium certificate on `MarketEquilibrium` (all solver
  families, `#[serde(default)]` so pre-0.4.0 payloads still load). For
  the Fisher solvers it is the relative bang-per-buck / duality gap at
  the returned state - the linear solver's internal convergence metric
  and the Leontief solver's exact dual gap `max_j g_j - 1`, now
  exported and recomputed at the terminal state; for Arrow-Debreu it
  is the final fixed-point share movement of the expenditure-share
  iteration. A run that exhausts its iteration cap now reports a large
  certificate instead of an unqualified result.
- CES Fisher clearing: `FisherMarket.clear_ces` with per-buyer
  `CesAgentDemand { rho }` ($\rho < 1$; $\rho = 0$ is the Cobb-Douglas
  limit), solved by proportional response with geometric (log-space,
  eta = 1/2) damping. The damping is load-bearing: raw proportional
  response enters a limit cycle on strongly complementary markets
  (measured: at $\rho = -2$ the gap stalls at 0.297 through 2,000,000
  iterations), while the damped update has the same fixed point and
  converges in tens of iterations. New error variant
  `WalrasError::InvalidCesRho`; `clear_ces` re-validates hand-assembled
  demands so a struct built without `CesAgentDemand::new` cannot smuggle
  an invalid $\rho$ past the solver.
- Oracles (`crates/walras/tests/phase2_ces.rs`, 6 tests): CES
  allocations on 30 random mixed-$\rho$ markets reproduce the
  independent closed-form CES demand system at the returned prices and
  clear every market; $\rho = 0$ reproduces the Cobb-Douglas closed-form
  prices exactly; symmetric CES buyers split evenly; certificates are
  $\le 10^{-7}$ on converged linear/Leontief/Arrow-Debreu equilibria
  and $> 10^{-3}$ on a deliberately non-converged run (the certificate
  must be able to fail); $\rho$ validation in Rust and Python.
  Benchmark refreshed: the Chunk B sweep reproduces exactly (median
  $\Delta W$ +1659.5, worst cell +1333.2) and `latest.json` gains a
  `fisher_ces` block ($\rho = -1$ clearing of the flagship market,
  kkt_gap 8.5e-12) plus the Leontief certificate. Test counts:
  **18 Rust** (2 unit + 16 integration, plus 1 doc test), **13 Python**.

## [0.1.0] - 2026-11-28

### Added
- Exact Eisenberg-Gale (1959) Linear Fisher Market solver (`FisherMarket.clear_linear`) via accelerated Zhang proportional response dynamics with KKT bang-per-buck and weighted envy-freeness verification.
- Exact Cover (1984) Leontief complementary Fisher Market solver (`FisherMarket.clear_leontief`) generalizing Dominant Resource Fairness (DRF) to unequal budgets with exact shadow prices.
- Arrow-Debreu (1954) Cobb-Douglas multi-endowment exchange solver (`clear_arrow_debreu`) + end-to-end 11-crate autonomous agent economy benchmark (`benchmarks/bench_full_agent_economy.py`).
