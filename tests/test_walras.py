"""Tests for walras Linear/Leontief Fisher markets and Arrow-Debreu exchange equilibrium."""

from __future__ import annotations

import math
import pickle

import pytest

import walras


def test_linear_and_leontief_fisher_walras_law_and_envy_freeness() -> None:
    market = walras.FisherMarket({"cpu": 100.0, "ram": 200.0}, max_iter=800, tol=1e-10)
    buyers = [
        walras.AgentDemand("a", budget=50.0, weights={"cpu": 1.0, "ram": 4.0}),
        walras.AgentDemand("b", budget=50.0, weights={"cpu": 3.0, "ram": 1.0}),
    ]
    lin = market.clear_linear(buyers)
    assert lin.converged and lin.envy_free
    assert lin.walras_law_residual < 1e-8
    assert lin.max_excess_demand < 1e-6

    leo = market.clear_leontief(buyers)
    assert leo.converged and leo.envy_free
    assert leo.walras_law_residual < 1e-8

    restored = pickle.loads(pickle.dumps(market))
    assert math.isclose(
        restored.clear_leontief(buyers).nash_social_welfare,
        leo.nash_social_welfare,
        abs_tol=1e-9,
    )


def test_arrow_debreu_exchange_pareto_gains_and_validation() -> None:
    agents = [
        walras.ExchangeAgent("gpu_rich", {"gpu": 100.0, "api": 5.0}, {"gpu": 0.3, "api": 0.7}),
        walras.ExchangeAgent("api_rich", {"gpu": 5.0, "api": 100.0}, {"gpu": 0.7, "api": 0.3}),
    ]
    eq = walras.clear_arrow_debreu(agents)
    assert eq.converged and eq.envy_free
    assert eq.utilities["gpu_rich"] > 55.0
    assert eq.utilities["api_rich"] > 55.0

    with pytest.raises(ValueError):
        walras.FisherMarket({"cpu": -10.0})
    with pytest.raises(ValueError):
        walras.AgentDemand("bad", budget=10.0, weights={"cpu": 0.0})
