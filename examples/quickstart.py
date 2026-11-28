"""Minimal quickstart for walras general-equilibrium Fisher and Arrow-Debreu markets."""

from __future__ import annotations

import walras


def main() -> None:
    market = walras.FisherMarket({"tokens": 100_000.0, "gpu_sec": 600.0})
    buyers = [
        walras.AgentDemand("coder", budget=60.0, weights={"tokens": 1.0, "gpu_sec": 20.0}),
        walras.AgentDemand("researcher", budget=40.0, weights={"tokens": 3.0, "gpu_sec": 2.0}),
    ]
    eq = market.clear_linear(buyers)
    print(f"Fisher prices: { {k: round(v, 5) for k, v in eq.prices.items()} } | envy_free={eq.envy_free}")

    leo = market.clear_leontief(buyers)
    print(f"Leontief DRF utilities: { {k: round(v, 3) for k, v in leo.utilities.items()} }")

    ad = walras.clear_arrow_debreu(
        [
            walras.ExchangeAgent("team_a", {"gpu": 80.0, "api": 10.0}, {"gpu": 0.4, "api": 0.6}),
            walras.ExchangeAgent("team_b", {"gpu": 20.0, "api": 90.0}, {"gpu": 0.6, "api": 0.4}),
        ]
    )
    print(f"Arrow-Debreu prices: { {k: round(v, 5) for k, v in ad.prices.items()} }")


if __name__ == "__main__":
    main()
