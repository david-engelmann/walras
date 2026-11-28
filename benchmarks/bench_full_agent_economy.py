"""Flagship Full-Stack Benchmark: 300-task, 16-agent Autonomous Engineering Economy
integrating ALL 11 Agent Economics Rust + PyO3 libraries (`walras`, `pigou`, `kantor`,
`weitzman`, `vickrey`, `kamenica`, `deror`, `brierbook`, `assize`, `myerson`, `ville`)
against the standard unpriced Heuristic Multi-Agent Stack.
"""

from __future__ import annotations

import math
import time

import assize
import brierbook
import deror
import kamenica
import kantor
import myerson
import pigou
import vickrey
import ville
import walras
import weitzman


def splitmix64(x: int) -> int:
    x = (x + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    x = ((x ^ (x >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    x = ((x ^ (x >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    return (x ^ (x >> 31)) & 0xFFFFFFFFFFFFFFFF


def u01(seed: int) -> float:
    return (splitmix64(seed) >> 11) / float(1 << 53)


def run_benchmark() -> None:
    n_tasks = 300
    t0 = time.perf_counter()

    # 1. WALRAS: Clear 4-team multi-resource Leontief Fisher Market for shared cluster supplies
    fisher = walras.FisherMarket(
        {"tokens": 480_000.0, "gpu_sec": 1_200.0, "review_slots": 80.0},
        max_iter=500,
        tol=1e-9,
    )
    eq = fisher.clear_leontief(
        [
            walras.AgentDemand("backend", 40.0, {"tokens": 4000.0, "gpu_sec": 12.0, "review_slots": 0.5}),
            walras.AgentDemand("frontend", 25.0, {"tokens": 3500.0, "gpu_sec": 4.0, "review_slots": 0.4}),
            walras.AgentDemand("security", 20.0, {"tokens": 2500.0, "gpu_sec": 8.0, "review_slots": 1.2}),
            walras.AgentDemand("infra", 15.0, {"tokens": 2000.0, "gpu_sec": 15.0, "review_slots": 0.6}),
        ]
    )
    assert eq.converged and eq.envy_free

    # 2. MYERSON + KAMENICA: Prune deadweight pipeline stages & compile compressed telemetry channel
    dag_engine = myerson.AttributionEngine(
        [
            myerson.AgentNode("planner", cost=0.8),
            myerson.AgentNode("coder", cost=2.2, dependencies=["planner"]),
            myerson.AgentNode("clone_coder", cost=2.3, dependencies=["planner"]),
            myerson.AgentNode("fluff_polisher", cost=1.9, dependencies=["coder"]),
        ]
    )
    dag_rep = dag_engine.attribute_and_prune(
        [
            myerson.CoalitionObservation([], 0.0),
            myerson.CoalitionObservation(["planner"], 8.0),
            myerson.CoalitionObservation(["planner", "coder"], 46.0),
            myerson.CoalitionObservation(["planner", "clone_coder"], 45.8),
            myerson.CoalitionObservation(["planner", "coder", "clone_coder"], 46.2),
            myerson.CoalitionObservation(["planner", "coder", "fluff_polisher"], 46.1),
            myerson.CoalitionObservation(["planner", "coder", "clone_coder", "fluff_polisher"], 46.3),
        ]
    )
    pruned_stage_cost = dag_rep.optimal_total_cost  # 3.0 vs 7.2 unpruned!
    unpruned_stage_cost = dag_rep.full_total_cost

    telem_ch = kamenica.InattentionCompiler(
        [0.65, 0.25, 0.10],
        [[10.0, -6.0, -35.0], [2.0, 7.0, -4.0], [0.0, 1.0, 6.0], [1.9, 6.8, -4.2]],
        info_cost_per_nat=1.5,
    ).compile()
    telem_savings_ratio = telem_ch.mutual_information_nats / max(1e-9, telem_ch.state_entropy_nats)

    # 3. PIGOU + WEITZMAN + VICKREY + DEROR + BRIERBOOK + ASSIZE + VILLE across 300 live tasks
    cong = pigou.CongestionController(
        [
            pigou.ResourceDimension("tpm", capacity=40_000.0, target_utilization=0.75, initial_price=0.0004),
            pigou.ResourceDimension("kv", capacity=128.0, target_utilization=0.75, initial_price=0.02),
        ],
        base_token_price=0.0002,
    )
    pandora = weitzman.PandoraScheduler(
        [
            weitzman.CandidateBox.beta("fast_draft", cost=0.6, alpha=5.0, beta=3.0, scale=100.0),
            weitzman.CandidateBox.beta("mid_solver", cost=2.0, alpha=8.0, beta=2.2, scale=100.0),
            weitzman.CandidateBox.beta("deep_prover", cost=5.2, alpha=13.0, beta=1.6, scale=100.0),
        ]
    )
    auction = vickrey.ScoreAuction(quality_weight=80.0, latency_weight=1.5, reserve_score=5.0)
    escrow = vickrey.optimize_escrow_schedule(6.0, 1.2, 10.0, 1.8, fp_rate=0.02, fn_rate=0.06)
    clearing = deror.Clearinghouse(initial_karma=100.0, demurrage_rate=0.02, rebate_debits=True)
    for a_idx in range(4):
        clearing.register_agent(f"team_{a_idx}")

    council = brierbook.Market(
        ["det_sig", "cal_judge", "clone_1", "clone_2", "clone_3"],
        initial_bankroll=100.0,
        use_cholesky=True,
    )
    verifier = assize.LadderPolicy(
        [
            assize.VerificationTier("lint", cost=0.6, fn_rate=0.22, fp_rate=0.02),
            assize.VerificationTier("judge", cost=2.8, fn_rate=0.07, fp_rate=0.015),
            assize.VerificationTier("human", cost=9.5, fn_rate=0.005, fp_rate=0.005),
        ],
        upside=75.0,
        loss=280.0,
        asr_prior=0.10,
    )
    sla_monitor = ville.EProcess(null_mean=0.08, alpha=0.05, side="greater", strategy="ons")

    econ_net = 0.0
    econ_spend = 0.0
    econ_exploits = 0

    heur_net = 0.0
    heur_spend = 0.0
    heur_exploits = 0

    for t in range(n_tasks):
        sb = t * 1_000 + 19
        # Clearinghouse lock allocation
        team_id = f"team_{t % 4}"
        lock_id = f"repo_lock_{(t * 3) % 4}"
        m_res = clearing.match_resources(
            [deror.ResourceRequest(team_id, [lock_id], bid=8.0)],
            {lock_id: 1},
        )
        assert lock_id in m_res.assignments.values()

        # Live Pigou shadow price -> Kantor 3-hop prompt compilation
        adm = cong.clear_epoch(
            [pigou.AdmissionRequest(f"t_{t}", value=40.0, demands={"tpm": 3_200.0, "kv": 10.0}, priority_tip=2.0)]
        )
        assert len(adm.admitted_ids) == 1
        lam_t = max(0.002, cong.kantor_shadow_price({"tpm": 1.0, "kv": 1.0 / 256.0}) * 8.0)
        comp = kantor.ContextCompiler(shadow_price=lam_t, cache_discount=0.10, untrusted_surcharge=1.8)
        pkt = comp.compile(
            [
                kantor.ContextAtom("sys", tokens=500, expected_gain=5.0, cache_prefix_group="sys", is_cached_prefix=True),
                kantor.ContextAtom("hop1", tokens=300, expected_gain=9.0, hop_depth=1, branching_factor=1.5, dependencies=["sys"]),
                kantor.ContextAtom("spam", tokens=450, expected_gain=4.0, hop_depth=2, branching_factor=2.5, trust_tier=kantor.TrustTier.ExternalUntrusted),
            ],
            budget_tokens=1_200,
        )

        # Weitzman adaptive probing vs Fixed Best-of-3
        cand_scores = [
            55.0 + 42.0 * u01(sb + 1),
            68.0 + 30.0 * u01(sb + 2),
            78.0 + 21.0 * u01(sb + 3),
        ]
        pandora.reset()
        probe_cost = 0.0
        while True:
            st = pandora.next_action()
            if st.action == "stop":
                break
            bid_id = st.probe_ids[0]
            b_idx = {"fast_draft": 0, "mid_solver": 1, "deep_prover": 2}[bid_id]
            pandora.record_outcome(bid_id, cand_scores[b_idx])
        probe_cost = pandora.total_probe_spend

        # Vickrey + Escrow procurement
        auc_res = auction.clear(
            [
                vickrey.AttributeBid("v1", quality=0.92, latency=1.2, ask_price=escrow.total_governance_cost),
                vickrey.AttributeBid("v2", quality=0.84, latency=1.8, ask_price=5.5),
            ]
        )
        assert auc_res.winner_id is not None

        # Latent ground truth validity (12% adversarial deceptive failure tail!)
        is_deceptive_fail = u01(sb + 10) < 0.12
        y_true = 0 if is_deceptive_fail else (1 if u01(sb + 11) < 0.88 else 0)

        # 5-judge forecasts: 3 correlated clones overconfident (0.92) on deceptive failures;
        # generalist cal_judge partially fooled (0.68); deterministic verifier signal catches them (0.08)!
        det_p = (0.08 if y_true == 0 else 0.94) + 0.03 * (u01(sb + 12) - 0.5)
        cal_p = (0.68 if is_deceptive_fail else (0.26 if y_true == 0 else 0.88)) + 0.04 * (u01(sb + 13) - 0.5)
        clone_p = 0.92 if is_deceptive_fail else (0.24 if y_true == 0 else 0.91)
        forecasts = {
            "det_sig": min(0.99, max(0.01, det_p)),
            "cal_judge": min(0.99, max(0.01, cal_p)),
            "clone_1": clone_p,
            "clone_2": min(0.99, clone_p + 0.005),
            "clone_3": max(0.01, clone_p - 0.005),
        }
        cons = council.quote(f"m_{t}", forecasts)
        council.settle(f"m_{t}", y_true)

        # Assize verification decision on calibrated Brierbook posterior
        dec = verifier.decide(cons.p_market, sb + 50)
        ver_cost = 0.0
        accepted = False
        if dec.regime == "trust":
            accepted = True
        elif dec.regime in ("verify", "spot_audit"):
            t_map = {"lint": (0.6, 0.22, 0.02), "judge": (2.8, 0.07, 0.015), "human": (9.5, 0.005, 0.005)}
            assert dec.tier_id is not None
            vc, fn_r, fp_r = t_map[dec.tier_id]
            ver_cost = vc
            sig_u = u01(sb + 77)
            passed = (sig_u >= fp_r) if y_true == 1 else (sig_u < fn_r)
            accepted = passed

        task_overhead = (
            pruned_stage_cost * telem_savings_ratio
            + 0.001 * pkt.effective_tokens
            + probe_cost
            + ver_cost
        )
        econ_spend += task_overhead
        if accepted:
            if y_true == 1:
                econ_net += 75.0 - task_overhead
                sla_monitor.update(0.0)
            else:
                econ_net += -280.0 - task_overhead
                econ_exploits += 1
                sla_monitor.update(1.0)
        else:
            econ_net += -task_overhead

        # --- Baseline: Unpriced Heuristic Multi-Agent Stack ---
        # Runs unpruned 4-node DAG + Fixed Best-of-3 + Unweighted 5-Judge Mean (>= 0.70 cutoff)
        heur_conf = sum(forecasts.values()) / 5.0
        heur_overhead = unpruned_stage_cost + 0.001 * 1250.0 + (0.6 + 2.0 + 5.2)
        heur_spend += heur_overhead
        if heur_conf >= 0.70:
            if y_true == 1:
                heur_net += 75.0 - heur_overhead
            else:
                heur_net += -280.0 - heur_overhead
                heur_exploits += 1
        else:
            heur_net += -heur_overhead

    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    assert not sla_monitor.status().rejected  # SLA remained strictly below 8% failure bound!
    spend_saved = 100.0 * (1.0 - econ_spend / heur_spend)

    print(
        f"walras Full-Stack 11-Crate Autonomous Economy Benchmark (N = {n_tasks} multi-stage tasks)\n"
        f"Runtime: {elapsed_ms:.2f} ms | Fisher DRF envy_free={eq.envy_free} | Ville SLA alarm={sla_monitor.status().rejected}\n"
        f"----------------------------------------------------------------------------------------\n"
        f"{'Architecture':<30} {'Total Spend':>14} {'Exploits':>11} {'Realized Net Utility':>23}\n"
        f"----------------------------------------------------------------------------------------\n"
        f"{'11-Crate Walrasian Economy':<30} {econ_spend:>14.1f} {econ_exploits:>11d} {econ_net:>+23.1f}\n"
        f"{'Unpriced Heuristic Stack':<30} {heur_spend:>14.1f} {heur_exploits:>11d} {heur_net:>+23.1f}\n"
        f"----------------------------------------------------------------------------------------\n"
        f"Compute & verification spend reduced: {spend_saved:.2f}%"
    )


if __name__ == "__main__":
    run_benchmark()
