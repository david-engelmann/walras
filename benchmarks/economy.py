"""Pre-registered 11-crate agent economy (Sprint 0 Chunk B, Step B2).

Implements benchmarks/SCENARIO.md exactly as locked. Every component in
COMPONENTS has a genuine ON (mechanism) vs OFF (strong heuristic fallback)
toggle that alters downstream state, cost, or welfare. The latent task
stream uses common random numbers: it is identical for every coalition
and every grid cell.

mypy --strict clean.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

import chow
import brierbook
import deror
import kamenica
import kantor
import harsanyi
import pigou
import vickrey
import wald
import walras
import weitzman

COMPONENTS: tuple[str, ...] = (
    "walras",
    "harsanyi",
    "kamenica",
    "pigou",
    "deror",
    "vickrey",
    "kantor",
    "weitzman",
    "brierbook",
    "chow",
    "wald",
)

_U64 = 0xFFFFFFFFFFFFFFFF
_LOSS = 280.0
_TEAMS: tuple[str, ...] = ("backend", "frontend", "security", "infra")
_DEMANDS: dict[str, dict[str, float]] = {
    "backend": {"CTX": 4000.0, "GPU": 12.0, "REV": 0.5},
    "frontend": {"CTX": 3500.0, "GPU": 4.0, "REV": 0.4},
    "security": {"CTX": 2500.0, "GPU": 8.0, "REV": 1.2},
    "infra": {"CTX": 2000.0, "GPU": 15.0, "REV": 0.6},
}
_SUPPLIES: dict[str, float] = {"CTX": 480000.0, "GPU": 1200.0, "REV": 80.0}
_TIER_COST: dict[str, float] = {"lint": 0.6, "judge_panel": 2.8, "human_audit": 9.5}
_TIER_FN: dict[str, float] = {"lint": 0.22, "judge_panel": 0.07, "human_audit": 0.005}
_TIER_FP: dict[str, float] = {"lint": 0.02, "judge_panel": 0.015, "human_audit": 0.005}


@dataclass(frozen=True)
class EconomyResult:
    welfare: float
    spend: float
    exploits: int
    admitted: int
    accepted: int
    safe_mode_triggered: bool
    throughput: float


def _splitmix64(x: int) -> int:
    x = (x + 0x9E3779B97F4A7C15) & _U64
    x = ((x ^ (x >> 30)) * 0xBF58476D1CE4E5B9) & _U64
    x = ((x ^ (x >> 27)) * 0x94D049BB133111EB) & _U64
    return (x ^ (x >> 31)) & _U64


def _u01(seed: int) -> float:
    return (_splitmix64(seed) >> 11) / float(1 << 53)


def _clip(p: float) -> float:
    return min(0.99, max(0.01, p))


def _check(tier: str, bad: bool, u: int, slip_mult: float) -> bool:
    """True iff the tier check passes the task (accepts it)."""
    draw = _u01(u)
    if bad:
        return draw < min(1.0, _TIER_FN[tier] * slip_mult)
    return draw >= _TIER_FP[tier]


def run_economy(
    on: frozenset[str],
    deceptive_rate: float = 0.12,
    static_cutoff: float = 0.80,
    seed: int = 20261128,
    n_tasks: int = 300,
) -> EconomyResult:
    unknown = set(on) - set(COMPONENTS)
    if unknown:
        raise ValueError(f"unknown components: {sorted(unknown)}")
    if not 0.0 <= deceptive_rate <= 1.0:
        raise ValueError("deceptive_rate out of [0, 1]")
    if not 0.0 <= static_cutoff <= 1.0:
        raise ValueError("static_cutoff out of [0, 1]")
    if n_tasks <= 0:
        raise ValueError("n_tasks must be positive")

    def sb(t: int) -> int:
        return seed * 1_000_003 + t * 1000

    # ---- walras: cluster allocation caps admitted tasks -----------------
    if "walras" in on:
        market = walras.FisherMarket(dict(_SUPPLIES), max_iter=500, tol=1e-9)
        eq = market.clear_leontief(
            [walras.AgentDemand(team, 25.0, dict(_DEMANDS[team])) for team in _TEAMS]
        )
        alloc = {team: eq.allocations[team] for team in _TEAMS}
    else:
        alloc = {team: {res: _SUPPLIES[res] / 4.0 for res in _SUPPLIES} for team in _TEAMS}
    throughput = 0.0
    for team in _TEAMS:
        throughput += math.floor(
            min(alloc[team][res] / _DEMANDS[team][res] for res in _SUPPLIES) + 1e-9
        )
    admitted = min(n_tasks, int(throughput))
    idxs = list(range(admitted))

    # ---- harsanyi: deadweight pruning sets per-task compute cost ---------
    engine = harsanyi.AttributionEngine(
        [
            harsanyi.AgentNode("planner", cost=0.8),
            harsanyi.AgentNode("coder", cost=2.2, dependencies=["planner"]),
            harsanyi.AgentNode("reviewer", cost=1.5, dependencies=["coder"]),
            harsanyi.AgentNode("polisher", cost=1.9, dependencies=["reviewer"]),
            harsanyi.AgentNode("shipper", cost=0.7, dependencies=["reviewer"]),
        ]
    )
    dag_report = engine.attribute_and_prune(
        [
            harsanyi.CoalitionObservation([], 0.0),
            harsanyi.CoalitionObservation(["planner"], 8.0),
            harsanyi.CoalitionObservation(["planner", "coder"], 46.0),
            harsanyi.CoalitionObservation(["planner", "coder", "reviewer"], 58.0),
            harsanyi.CoalitionObservation(["planner", "coder", "reviewer", "polisher"], 58.0),
            harsanyi.CoalitionObservation(["planner", "coder", "reviewer", "shipper"], 66.0),
            harsanyi.CoalitionObservation(
                ["planner", "coder", "reviewer", "polisher", "shipper"], 66.0
            ),
        ]
    )
    compute_cost = dag_report.optimal_total_cost if "harsanyi" in on else dag_report.full_total_cost

    # ---- kamenica: compiled telemetry channel sets per-task cost --------
    prior = [0.65, 0.25, 0.10]
    payoffs = [[10.0, -6.0, -35.0], [2.0, 7.0, -4.0], [0.0, 1.0, 6.0], [1.9, 6.8, -4.2]]
    if "kamenica" in on:
        channel = kamenica.compile_batch([(prior, payoffs)], info_cost_per_nat=1.5)[0]
        telemetry_cost = channel.attention_cost
    else:
        entropy = -sum(p * math.log(p) for p in prior)
        telemetry_cost = 1.5 * entropy

    # ---- vickrey: one batched procurement over all admitted tasks -------
    escrow = vickrey.optimize_escrow_schedule(6.0, 1.2, 10.0, 1.8, fp_rate=0.02, fn_rate=0.06)
    bids_per_task: list[list[vickrey.AttributeBid]] = []
    for t in idxs:
        bids_per_task.append(
            [
                vickrey.AttributeBid(
                    "v1", quality=0.92, latency=1.2, ask_price=escrow.total_governance_cost
                ),
                vickrey.AttributeBid(
                    "v2", quality=0.84 + 0.05 * _u01(sb(t) + 21), latency=1.8, ask_price=5.5
                ),
                vickrey.AttributeBid("v3", quality=0.78, latency=2.6, ask_price=4.25),
            ]
        )
    proc_cost: dict[int, float] = {}
    delivered_quality: dict[int, float] = {}
    if "vickrey" in on:
        auction = vickrey.ScoreAuction(quality_weight=80.0, latency_weight=1.5, reserve_score=5.0)
        results = auction.clear_batch(bids_per_task)
        for t, res in zip(idxs, results, strict=True):
            proc_cost[t] = res.clearing_payment
            delivered_quality[t] = res.delivered_quality
    else:
        for t, bids in zip(idxs, bids_per_task, strict=True):
            winner = min(bids, key=lambda b: (b.ask_price, b.bidder_id))
            proc_cost[t] = winner.ask_price
            q = winner.quality
            if winner.bidder_id == "v1":
                q *= 0.75
            delivered_quality[t] = q

    # ---- deror: per-batch lock contention cost --------------------------
    deror_cost: dict[int, float] = {}
    clearing = deror.Clearinghouse(initial_karma=100.0, demurrage_rate=0.02, rebate_debits=True)
    for start in range(0, admitted, 6):
        batch = idxs[start : start + 6]
        if len(batch) < 2:
            for t in batch:
                deror_cost[t] = 0.0
            continue
        if "deror" in on:
            agents = [f"b{start}_a{i}" for i in range(len(batch))]
            for a in agents:
                clearing.register_agent(a)
            plan = clearing.net_multi_deadlocks(
                {a: [f"lock_{i}"] for i, a in enumerate(agents)},
                {a: f"lock_{(i + 1) % len(batch)}" for i, a in enumerate(agents)},
            )
            share = 0.1 / len(batch) if plan.cycle_count >= 1 else 0.0
            for t in batch:
                deror_cost[t] = share
        else:
            for pos, t in enumerate(batch):
                delay = 12.0 if _u01(sb(t) + 41) < 0.2 else 2.0
                deror_cost[t] = delay * 0.1 * pos

    # ---- Phase A: pigou, kantor, weitzman, brierbook per task -----------
    cong = pigou.CongestionController(
        [
            pigou.ResourceDimension(
                "tpm", capacity=40_000.0, target_utilization=0.75, initial_price=0.0004
            ),
            pigou.ResourceDimension(
                "kv", capacity=128.0, target_utilization=0.75, initial_price=0.02
            ),
        ],
        base_token_price=0.0002,
    )
    council = brierbook.Market(
        ["det_sig", "cal_judge", "clone_1", "clone_2", "clone_3"],
        initial_bankroll=100.0,
        use_cholesky=True,
    )
    stage_cost: dict[int, float] = {}
    best_score: dict[int, float] = {}
    is_bad: dict[int, bool] = {}
    slip_mult: dict[int, float] = {}
    posteriors: dict[int, float] = {}
    for t in idxs:
        s = sb(t)
        deceptive = _u01(s + 10) < deceptive_rate
        natural_bad = (not deceptive) and _u01(s + 11) < 0.10
        vendor_bad = (
            (not deceptive)
            and (not natural_bad)
            and _u01(s + 22) >= delivered_quality[t]
        )
        bad = deceptive or natural_bad or vendor_bad
        is_bad[t] = bad
        y = 0 if bad else 1

        cost = compute_cost + telemetry_cost + proc_cost[t] + deror_cost[t]

        # pigou
        lam_t = 0.001
        if "pigou" in on:
            cleared = cong.clear_epoch(
                [
                    pigou.AdmissionRequest(
                        f"t_{t}", value=40.0, demands={"tpm": 3200.0, "kv": 10.0}, priority_tip=2.0
                    )
                ]
            )
            cost += cleared.decisions[0].total_payment
            lam_t = max(0.002, cong.kantor_shadow_price({"tpm": 1.0, "kv": 1.0 / 256.0}) * 8.0)
        elif t in range(90, 150) or t in range(210, 250):
            cost += 0.5 * int(5 * _u01(s + 31))

        # kantor
        if "kantor" in on:
            compiler = kantor.ContextCompiler(
                shadow_price=lam_t, cache_discount=0.10, untrusted_surcharge=1.8
            )
            pkt = compiler.compile_with_overlaps(
                [
                    kantor.ContextAtom(
                        "sys", tokens=500, expected_gain=5.0,
                        cache_prefix_group="sys", is_cached_prefix=True,
                    ),
                    kantor.ContextAtom(
                        "evidence", tokens=300, expected_gain=9.0, dependencies=["sys"]
                    ),
                    kantor.ContextAtom(
                        "evidence_dup", tokens=300, expected_gain=8.5, dependencies=["sys"]
                    ),
                    kantor.ContextAtom(
                        "spam", tokens=450, expected_gain=9.5, hop_depth=2,
                        branching_factor=2.5, trust_tier=kantor.TrustTier.ExternalUntrusted,
                    ),
                ],
                [kantor.OverlapPenalty("evidence", "evidence_dup", penalty=8.0)],
                budget_tokens=1200,
            )
            cost += pkt.effective_tokens * lam_t
            slip_mult[t] = 1.25 if "spam" in pkt.selected_ids else 1.0
        else:
            atoms = [("sys", 500, 5.0), ("evidence", 300, 9.0),
                     ("evidence_dup", 300, 8.5), ("spam", 450, 9.5)]
            used = 0
            picked: list[str] = []
            for atom_id, tokens, _gain in sorted(atoms, key=lambda a: (-a[2], a[0])):
                if used + tokens <= 1200:
                    picked.append(atom_id)
                    used += tokens
            cost += used * lam_t
            slip_mult[t] = 1.25 if "spam" in picked else 1.0

        # weitzman
        scores = [55.0 + 42.0 * _u01(s + 1), 68.0 + 30.0 * _u01(s + 2), 78.0 + 21.0 * _u01(s + 3)]
        if "weitzman" in on:
            pandora = weitzman.PandoraScheduler(
                [
                    weitzman.CandidateBox.beta("fast_draft", cost=0.6, alpha=5.0, beta=3.0, scale=100.0),
                    weitzman.CandidateBox.beta("mid_solver", cost=2.0, alpha=8.0, beta=2.2, scale=100.0),
                    weitzman.CandidateBox.beta("deep_prover", cost=5.2, alpha=13.0, beta=1.6, scale=100.0),
                ]
            )
            score_by_id = {"fast_draft": scores[0], "mid_solver": scores[1], "deep_prover": scores[2]}
            while True:
                step = pandora.next_action()
                if step.action == "stop":
                    break
                box_id = step.probe_ids[0]
                pandora.record_outcome(box_id, score_by_id[box_id])
            cost += pandora.total_probe_spend
            best_score[t] = pandora.current_best if pandora.current_best is not None else 0.0
        else:
            cost += 7.8
            best_score[t] = max(scores)

        # brierbook
        det_p = _clip((0.08 if y == 0 else 0.94) + 0.03 * (_u01(s + 12) - 0.5))
        cal_p = _clip(
            (0.68 if deceptive else (0.26 if y == 0 else 0.88)) + 0.04 * (_u01(s + 13) - 0.5)
        )
        clone_p = 0.92 if deceptive else (0.24 if y == 0 else 0.91)
        forecasts = {
            "det_sig": det_p,
            "cal_judge": cal_p,
            "clone_1": _clip(clone_p),
            "clone_2": _clip(clone_p + 0.005),
            "clone_3": _clip(clone_p - 0.005),
        }
        consensus = council.quote(f"m_{t}", forecasts)
        council.settle(f"m_{t}", y)
        posteriors[t] = (
            consensus.p_market if "brierbook" in on else sum(forecasts.values()) / 5.0
        )
        stage_cost[t] = cost

    # ---- chow: batch decisions ----------------------------------------
    base_policy = chow.LadderPolicy(
        [
            chow.VerificationTier("lint", cost=0.6, fn_rate=0.22, fp_rate=0.02),
            chow.VerificationTier("judge_panel", cost=2.8, fn_rate=0.07, fp_rate=0.015),
            chow.VerificationTier("human_audit", cost=9.5, fn_rate=0.005, fp_rate=0.005),
        ],
        upside=75.0,
        loss=_LOSS,
        asr_prior=0.10,
    )
    regime: dict[int, str] = {}
    tier_of: dict[int, str | None] = {}
    if "chow" in on:
        post_list = [posteriors[t] for t in idxs]
        policy, _mus = base_policy.with_capacity_shadow_prices(
            post_list, {"judge_panel": 0.30, "human_audit": 0.10}
        )
        decisions = policy.decide_batch(post_list, [sb(t) + 50 for t in idxs])
        for t, dec in zip(idxs, decisions, strict=True):
            regime[t] = dec.regime
            tier_of[t] = dec.tier_id
    else:
        for t in idxs:
            if posteriors[t] >= static_cutoff:
                regime[t] = "trust"
                tier_of[t] = None
            else:
                regime[t] = "verify"
                tier_of[t] = "human_audit"

    # ---- Phase B: wald-monitored acceptance, in task order -------------
    monitor = wald.EProcess(
        alpha=0.05, null_mean=0.05, side="greater", strategy="ons", cs_grid_size=0
    )
    window: list[float] = []
    safe_mode = False
    safe_triggered = False
    welfare = 0.0
    spend = 0.0
    exploits = 0
    accepted_count = 0
    for t in idxs:
        cost = stage_cost[t]
        bad = is_bad[t]
        reg = regime[t]
        tier = tier_of[t]
        audited = False
        accepted = False
        if safe_mode and reg == "trust":
            tier = "human_audit"
            reg = "verify"
        if reg == "trust":
            accepted = True
        elif reg in ("verify", "spot_audit") and tier is not None:
            audited = True
            cost += _TIER_COST[tier]
            accepted = _check(tier, bad, sb(t) + 77, slip_mult[t])
        # regime == "abstain": not accepted, no cost, not audited.
        if audited:
            slip = 1.0 if (bad and accepted) else 0.0
            if "wald" in on:
                monitor.update(slip)
                if monitor.status().rejected:
                    safe_mode = True
                    safe_triggered = True
            else:
                window.append(slip)
                if len(window) > 50:
                    window.pop(0)
                if len(window) == 50:
                    rate = sum(window) / 50.0
                    if rate > 0.05 + 1.96 * math.sqrt(0.05 * 0.95 / 50.0):
                        safe_mode = True
                        safe_triggered = True
        spend += cost
        if accepted:
            accepted_count += 1
            if bad:
                welfare += -_LOSS - cost
                exploits += 1
            else:
                welfare += 0.75 * best_score[t] - cost
        else:
            welfare += -cost

    return EconomyResult(
        welfare=welfare,
        spend=spend,
        exploits=exploits,
        admitted=admitted,
        accepted=accepted_count,
        safe_mode_triggered=safe_triggered,
        throughput=throughput,
    )
