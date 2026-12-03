"""Sweep CES substitution from substitutes to Leontief complements and inspect KKT certificates."""

from __future__ import annotations

import pickle

import walras


def main() -> None:
    supplies = {"tokens": 1000.0, "gpu_sec": 100.0}
    market = walras.FisherMarket(supplies, max_iter=5000, tol=1e-11)
    w_coder = {"tokens": 4.0, "gpu_sec": 1.0}
    w_prover = {"tokens": 1.0, "gpu_sec": 4.0}

    lin = market.clear_linear(
        [
            walras.AgentDemand("coder", 60.0, w_coder),
            walras.AgentDemand("prover", 40.0, w_prover),
        ]
    )
    print(
        f"linear       p_tok={lin.prices['tokens']:.4f} p_gpu={lin.prices['gpu_sec']:.4f} "
        f"u=({lin.utilities['coder']:.2f}, {lin.utilities['prover']:.2f}) "
        f"iter={lin.iterations:3d} kkt_gap={lin.kkt_gap:.2e}"
    )

    for rho in (0.5, 0.0, -1.0, -4.0):
        eq = market.clear_ces(
            [
                walras.CesAgentDemand("coder", 60.0, w_coder, rho),
                walras.CesAgentDemand("prover", 40.0, w_prover, rho),
            ]
        )
        print(
            f"ces rho={rho:+.1f} p_tok={eq.prices['tokens']:.4f} p_gpu={eq.prices['gpu_sec']:.4f} "
            f"u=({eq.utilities['coder']:.2f}, {eq.utilities['prover']:.2f}) "
            f"iter={eq.iterations:3d} kkt_gap={eq.kkt_gap:.2e}"
        )

    leo = market.clear_leontief(
        [
            walras.AgentDemand("coder", 60.0, w_coder),
            walras.AgentDemand("prover", 40.0, w_prover),
        ]
    )
    print(
        f"leontief     p_tok={leo.prices['tokens']:.4f} p_gpu={leo.prices['gpu_sec']:.4f} "
        f"u=({leo.utilities['coder']:.2f}, {leo.utilities['prover']:.2f}) "
        f"iter={leo.iterations:3d} kkt_gap={leo.kkt_gap:.2e}"
    )

    capped = walras.FisherMarket(supplies, max_iter=1, tol=1e-11).clear_ces(
        [
            walras.CesAgentDemand("coder", 60.0, w_coder, -2.0),
            walras.CesAgentDemand("prover", 40.0, w_prover, -2.0),
        ]
    )
    print(f"capped(1)    converged={capped.converged} kkt_gap={capped.kkt_gap:.4f}")

    raw = market.to_bytes()
    restored = pickle.loads(pickle.dumps(market))
    re_eq = restored.clear_leontief(
        [
            walras.AgentDemand("coder", 60.0, w_coder),
            walras.AgentDemand("prover", 40.0, w_prover),
        ]
    )
    print(
        f"snapshot     header={raw[:4].decode('ascii')} len={len(raw)} "
        f"prices_match={re_eq.prices == leo.prices}"
    )


if __name__ == "__main__":
    main()
