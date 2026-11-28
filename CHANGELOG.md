# Changelog

All notable changes to `walras` are documented in this file.

## [0.1.0] - 2026-11-28

### Added
- Exact Eisenberg–Gale (1959) Linear Fisher Market solver (`FisherMarket.clear_linear`) via accelerated Zhang proportional response dynamics with KKT bang-per-buck and weighted envy-freeness verification.
- Exact Cover (1984) Leontief complementary Fisher Market solver (`FisherMarket.clear_leontief`) generalizing Dominant Resource Fairness (DRF) to unequal budgets with exact shadow prices.
- Arrow–Debreu (1954) Cobb–Douglas multi-endowment exchange solver (`clear_arrow_debreu`) + end-to-end 11-crate autonomous agent economy benchmark (`benchmarks/bench_full_agent_economy.py`).
