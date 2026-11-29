# Changelog

All notable changes to `walras` are documented in this file.

## [Unreleased]

### Added
- Phase 1 correctness hardening (brief §5, gates G1–G4):
  `crates/walras/tests/phase1_oracles.rs` (10 tests) pins the Ghodsi
  et al. DRF worked example (in this solver the DRF weights enter as
  Fisher budgets; the Ghodsi allocation u = (3, 2) is the equilibrium
  at budgets (1, 2) with supporting prices p_cpu = 1/3, p_ram = 0,
  while equal budgets (1, 1) give the distinct Fisher point
  u = (45/11, 18/11) — both pinned so the semantics cannot drift),
  KKT bang-per-buck and budget-exhaustion identities for the linear
  solver on 300 random markets, Leontief KKT (min-ratio utility,
  clearing, complementary slackness) on 200 random markets, the
  Cobb–Douglas expenditure-share identity p_j x_ij = alpha_ij (p . e_i)
  on 300 random exchange economies, a symmetric 2x2 closed form,
  Walras's Law across 1,000 random markets, and a 10,000-mutation
  `from_bytes` fuzz that must never panic. Test counts: **12 Rust**
  (2 unit + 10 integration), **10 Python**.

## [0.1.0] - 2026-11-28

### Added
- Exact Eisenberg–Gale (1959) Linear Fisher Market solver (`FisherMarket.clear_linear`) via accelerated Zhang proportional response dynamics with KKT bang-per-buck and weighted envy-freeness verification.
- Exact Cover (1984) Leontief complementary Fisher Market solver (`FisherMarket.clear_leontief`) generalizing Dominant Resource Fairness (DRF) to unequal budgets with exact shadow prices.
- Arrow–Debreu (1954) Cobb–Douglas multi-endowment exchange solver (`clear_arrow_debreu`) + end-to-end 11-crate autonomous agent economy benchmark (`benchmarks/bench_full_agent_economy.py`).
