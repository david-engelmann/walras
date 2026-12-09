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


def test_ghodsi_drf_example_at_drf_budgets() -> None:
    market = walras.FisherMarket({"cpu": 9.0, "ram": 18.0}, max_iter=100_000, tol=1e-10)
    eq = market.clear_leontief(
        [
            walras.AgentDemand("user1", 1.0, {"cpu": 1.0, "ram": 4.0}),
            walras.AgentDemand("user2", 2.0, {"cpu": 3.0, "ram": 1.0}),
        ]
    )
    assert math.isclose(eq.utilities["user1"], 3.0, abs_tol=1e-6)
    assert math.isclose(eq.utilities["user2"], 2.0, abs_tol=1e-6)
    assert math.isclose(eq.prices["cpu"], 1.0 / 3.0, abs_tol=1e-6)
    assert abs(eq.prices["ram"]) <= 1e-9


def test_leontief_equal_budgets_fisher_point() -> None:
    market = walras.FisherMarket({"cpu": 9.0, "ram": 18.0}, max_iter=100_000, tol=1e-10)
    eq = market.clear_leontief(
        [
            walras.AgentDemand("user1", 1.0, {"cpu": 1.0, "ram": 4.0}),
            walras.AgentDemand("user2", 1.0, {"cpu": 3.0, "ram": 1.0}),
        ]
    )
    assert math.isclose(eq.utilities["user1"], 45.0 / 11.0, abs_tol=1e-6)
    assert math.isclose(eq.utilities["user2"], 18.0 / 11.0, abs_tol=1e-6)


def test_arrow_debreu_symmetric_closed_form() -> None:
    agents = [
        walras.ExchangeAgent("A", {"g1": 1.0, "g2": 0.0}, {"g1": 0.5, "g2": 0.5}),
        walras.ExchangeAgent("B", {"g1": 0.0, "g2": 1.0}, {"g1": 0.5, "g2": 0.5}),
    ]
    eq = walras.clear_arrow_debreu(agents, max_iter=200_000, tol=1e-10)
    assert math.isclose(eq.prices["g1"] / eq.prices["g2"], 1.0, abs_tol=1e-4)
    for a in ("A", "B"):
        assert math.isclose(eq.allocations[a]["g1"], 0.5, abs_tol=1e-4)
        assert math.isclose(eq.allocations[a]["g2"], 0.5, abs_tol=1e-4)
    assert eq.envy_free


def test_linear_budget_exhaustion_and_clearing() -> None:
    market = walras.FisherMarket({"x": 10.0, "y": 4.0}, max_iter=200_000, tol=1e-9)
    buyers = [
        walras.AgentDemand("b1", 30.0, {"x": 2.0, "y": 1.0}),
        walras.AgentDemand("b2", 20.0, {"x": 1.0, "y": 3.0}),
    ]
    eq = market.clear_linear(buyers)
    for b in buyers:
        spent = sum(eq.prices[r] * eq.allocations[b.id][r] for r in ("x", "y"))
        assert math.isclose(spent, b.budget, rel_tol=1e-4)
    for r, s in (("x", 10.0), ("y", 4.0)):
        total = sum(eq.allocations[b.id][r] for b in buyers)
        assert math.isclose(total, s, rel_tol=1e-4)
    assert abs(eq.walras_law_residual) <= 1e-3


def test_validation_errors() -> None:
    with pytest.raises(ValueError):
        walras.FisherMarket({}, max_iter=10, tol=1e-6)
    with pytest.raises(ValueError):
        walras.FisherMarket({"x": 0.0}, max_iter=10, tol=1e-6)
    with pytest.raises(ValueError):
        walras.FisherMarket({"x": 1.0}, max_iter=0, tol=1e-6)
    with pytest.raises(ValueError):
        walras.AgentDemand("", 1.0, {"x": 1.0})
    with pytest.raises(ValueError):
        walras.AgentDemand("a", 0.0, {"x": 1.0})
    with pytest.raises(ValueError):
        walras.AgentDemand("a", 1.0, {"x": 0.0})
    with pytest.raises(ValueError):
        walras.ExchangeAgent("a", {"x": 0.0}, {"x": 1.0})
    market = walras.FisherMarket({"cpu": 9.0}, max_iter=10, tol=1e-6)
    with pytest.raises(ValueError):
        market.clear_linear([walras.AgentDemand("a", 1.0, {"gpu": 1.0})])
    with pytest.raises(ValueError):
        walras.clear_arrow_debreu([], max_iter=10, tol=1e-6)


def test_snapshot_roundtrip() -> None:
    market = walras.FisherMarket({"cpu": 9.0, "ram": 18.0}, max_iter=100_000, tol=1e-10)
    restored = walras.FisherMarket.from_bytes(market.to_bytes())
    assert restored.to_bytes() == market.to_bytes()
    buyers = [
        walras.AgentDemand("user1", 1.0, {"cpu": 1.0, "ram": 4.0}),
        walras.AgentDemand("user2", 2.0, {"cpu": 3.0, "ram": 1.0}),
    ]
    assert restored.clear_leontief(buyers).utilities == market.clear_leontief(buyers).utilities
    with pytest.raises(ValueError):
        walras.FisherMarket.from_bytes(b"junk")


def test_leontief_budget_monotonicity() -> None:
    market = walras.FisherMarket({"cpu": 9.0, "ram": 18.0}, max_iter=100_000, tol=1e-10)

    def run(b1: float, b2: float) -> dict[str, float]:
        return market.clear_leontief(
            [
                walras.AgentDemand("user1", b1, {"cpu": 1.0, "ram": 4.0}),
                walras.AgentDemand("user2", b2, {"cpu": 3.0, "ram": 1.0}),
            ]
        ).utilities

    base = run(1.0, 1.0)
    richer = run(2.0, 1.0)
    assert richer["user1"] >= base["user1"] - 1e-9
    assert richer["user2"] <= base["user2"] + 1e-9


def test_arrow_debreu_gains_from_trade_over_autarky() -> None:
    agents = [
        walras.ExchangeAgent("A", {"g1": 4.0, "g2": 1.0}, {"g1": 0.25, "g2": 0.75}),
        walras.ExchangeAgent("B", {"g1": 1.0, "g2": 4.0}, {"g1": 0.75, "g2": 0.25}),
        walras.ExchangeAgent("C", {"g1": 2.0, "g2": 2.0}, {"g1": 0.5, "g2": 0.5}),
    ]
    eq = walras.clear_arrow_debreu(agents, max_iter=200_000, tol=1e-9)
    assert eq.converged
    for a in agents:
        # Cobb-Douglas utility of the equilibrium bundle vs the endowment.
        alloc = eq.allocations[a.id]
        u_eq = math.prod(alloc[r] ** (a.preferences[r] / 1.0) for r in ("g1", "g2"))
        u_aut = math.prod(a.endowments[r] ** (a.preferences[r] / 1.0) for r in ("g1", "g2"))
        assert u_eq >= u_aut * (1.0 - 1e-6), f"{a.id}: trade utility {u_eq} < autarky {u_aut}"
    assert abs(eq.walras_law_residual) <= 1e-3


def test_ces_cobb_douglas_closed_form_and_certificate() -> None:
    market = walras.FisherMarket({"cpu": 9.0, "gpu": 6.0}, max_iter=100_000, tol=1e-12)
    buyers = [
        walras.CesAgentDemand("a", 30.0, {"cpu": 2.0, "gpu": 1.0}, 0.0),
        walras.CesAgentDemand("b", 12.0, {"cpu": 1.0, "gpu": 3.0}, 0.0),
    ]
    eq = market.clear_ces(buyers)
    assert eq.converged
    # Cobb-Douglas closed form: p_cpu = 23/9, p_gpu = 19/6.
    assert abs(eq.prices["cpu"] - 23.0 / 9.0) <= 1e-9
    assert abs(eq.prices["gpu"] - 19.0 / 6.0) <= 1e-9
    assert eq.kkt_gap <= 1e-10


def test_ces_complements_clear_and_linear_certificate() -> None:
    market = walras.FisherMarket({"cpu": 10.0, "gpu": 4.0}, max_iter=100_000, tol=1e-11)
    buyers = [
        walras.CesAgentDemand("a", 40.0, {"cpu": 1.0, "gpu": 1.0}, -2.0),
        walras.CesAgentDemand("b", 15.0, {"cpu": 2.0, "gpu": 0.5}, -0.5),
    ]
    eq = market.clear_ces(buyers)
    assert eq.converged
    assert eq.kkt_gap <= 1e-8
    for res, supply in (("cpu", 10.0), ("gpu", 4.0)):
        used = sum(eq.allocations[b.id][res] for b in buyers)
        assert abs(used - supply) <= 1e-6 * supply
    # The linear solver now exports its certificate too.
    lin = market.clear_linear(
        [
            walras.AgentDemand("a", 40.0, {"cpu": 1.0, "gpu": 1.0}),
            walras.AgentDemand("b", 15.0, {"cpu": 2.0, "gpu": 0.5}),
        ]
    )
    assert lin.converged
    assert lin.kkt_gap <= 1e-7


def test_ces_rho_validation() -> None:
    with pytest.raises(ValueError):
        walras.CesAgentDemand("a", 10.0, {"cpu": 1.0}, 1.0)
    with pytest.raises(ValueError):
        walras.CesAgentDemand("a", 10.0, {"cpu": 1.0}, float("nan"))

def test_version() -> None:
    import walras
    assert isinstance(walras.__version__, str)
    assert walras.__version__ == "0.4.1"
