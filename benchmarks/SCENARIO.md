# walras Flagship Benchmark — Pre-Registered Scenario (Sprint 0 Chunk B, Step B1)

Status: LOCKED before any Chunk B benchmark code was written or run.
Locked on: 2026-11-28. Locking commit: the commit that adds this file alone.
Any change to this file after that commit must be recorded in a dated
amendment section at the bottom, with the reason, and all results
regenerated. Silent edits are a protocol violation.

Quarantine: the previous headline claim (3.87x welfare, 0 vs 32 exploits)
is quarantined. It resulted from post-hoc scenario and baseline tuning
and from cosmetic crate integrations in the old script. It must never be
republished in README.md, launch copy, money-shot.svg, or anywhere else.
This pre-registered design replaces it.

## 1. Question

Across 300 deterministic multi-stage tasks, what is the welfare, spend,
and exploit count of the full 11-crate Agent Economics stack (ALL_ON)
against the strongest unpriced heuristic stack (ALL_OFF, best-of-grid
static cutoff), and what is each crate's exact Shapley contribution at
the central cell?

## 2. Fixed constants (no tuning after lock)

- n_tasks = 300, seed = 20261128.
- Randomness: SplitMix64 in the benchmark harness. Task t uses base seed
  sb = seed * 1000003 + t * 1000. Every uniform draw is u01(sb + k) for a
  fixed offset k per purpose (offsets are fixed in economy.py and may not
  be changed to move a result; they are part of this registration).
- Common random numbers: the latent task stream (deceptive flag, natural
  failure, candidate scores, vendor draws, judge noise, audit draws) is
  identical for every coalition and every grid cell. Toggles change only
  mechanism behaviour, never the latent stream.
- Payoffs: an accepted good task pays 0.75 * best_score, where best_score
  is the weitzman stage's chosen candidate score in [55, 99]. An accepted
  bad task pays -280.0. A non-accepted task pays 0. Welfare = sum of
  payoffs minus total spend. Spend = sum of every cost below (compute,
  telemetry, tolls, retries, delay, procurement payments, context,
  probing, verification). Exploits = count of accepted bad tasks.
- Latent truth: deceptive_t = u01(sb+10) < deceptive_rate. If not
  deceptive, natural_bad_t = u01(sb+11) < 0.10. Vendor quality check
  (section 4, vickrey) can also turn a non-deceptive, non-natural task
  bad. Final bad_t is the OR of these, computed identically in all runs.

## 3. Sensitivity grid and the adversary rule

- Deceptive tail rate r in {0.04, 0.08, 0.12, 0.16, 0.20}.
- Static cutoff grid c in {0.60, 0.70, 0.80, 0.90}, applied only to the
  ALL_OFF baseline's chow stage.
- For every r, ALL_OFF is evaluated at all 4 cutoffs. The comparator is
  c*(r) = argmax_c W_OFF(r, c), the strongest heuristic in the grid
  (best-of-grid adversary, never a strawman cutoff). Ties break to the
  smallest c.
- ALL_ON is evaluated once per r (its chow stage does not use a static
  cutoff; the cutoff argument is ignored when chow is ON).
- Honesty rule: every grid cell is reported in full in
  economy_sweep.json (median delta welfare, worst-cell delta welfare,
  exploit counts, and spend for ALL_ON and for every ALL_OFF cutoff),
  including any cell where the heuristic ties or wins. The headline
  table compares ALL_ON against best_OFF(r) per r and also reports the
  worst cell across the whole grid. No cell may be dropped.

## 4. Components: exact ON vs OFF behaviour

COMPONENTS, in pipeline order, is exactly:
(walras, harsanyi, kamenica, pigou, deror, vickrey, kantor, weitzman,
brierbook, chow, wald).

1. walras (cluster allocation, once per run). Four teams (backend,
   frontend, security, infra), equal budgets 25.0 each, per-task Leontief
   demands: backend {CTX 4000, GPU 12, REV 0.5}, frontend {CTX 3500,
   GPU 4, REV 0.4}, security {CTX 2500, GPU 8, REV 1.2}, infra
   {CTX 2000, GPU 15, REV 0.6}. Supplies {CTX 480000, GPU 1200, REV 80}.
   ON: FisherMarket(max_iter=500, tol=1e-9).clear_leontief; team
   throughput_i = floor(min_j alloc_ij / demand_ij + 1e-9).
   OFF: naive equal split, alloc_ij = supply_j / 4, same throughput
   formula. The run admits the first floor(sum_i throughput_i) tasks in
   index order, capped at n_tasks; unadmitted tasks contribute 0 welfare
   and 0 downstream cost. No monetary cost is charged for this stage.
2. harsanyi (workflow pruning, once per run). Five-step DAG: planner
   (cost 0.8), coder (2.2, dep planner), reviewer (1.5, dep coder),
   polisher (1.9, dep reviewer), shipper (0.7, dep reviewer). Coalition
   observations are the feasible order ideals fixed in economy.py:
   values rise with planner/coder/reviewer/shipper and are flat in
   polisher, making polisher the deadweight step. ON:
   AttributionEngine.attribute_and_prune; per-task compute cost =
   report.optimal_total_cost. OFF: per-task compute cost =
   report.full_total_cost. Cost only; no synthetic signal effect.
3. kamenica (telemetry, once per run). Prior [0.65, 0.25, 0.10] over
   task health, payoff matrix (4 actions x 3 states) fixed in economy.py
   (the matrix used by the pre-Chunk-B script), information price
   kappa = 1.5 per nat. ON: compile_batch; per-task telemetry cost =
   channel.attention_cost. OFF: unoptimized full-entropy dump, per-task
   cost = 1.5 * H(prior), H in nats. Cost only.
4. pigou (congestion, per task). CongestionController with dimensions
   tpm (capacity 40000, target 0.75, initial price 0.0004) and kv
   (capacity 128, target 0.75, initial price 0.02), base_token_price
   0.0002. Each task calls clear_epoch with one AdmissionRequest
   (value 40, demands {tpm 3200, kv 10}, priority_tip 2.0). Storm
   windows: task index in [90, 150) union [210, 250). ON: per-task cost
   = the admission decision's total_payment; no retries; the live
   shadow price lam_t = max(0.002, kantor_shadow_price({tpm 1.0,
   kv 1/256}) * 8.0) is passed to kantor. OFF: no toll (cost 0); during
   storm windows only, retries_t = int(5 * u01(sb+31)) at 0.5 wasted
   cost each; lam_t = 0.001 fixed.
5. deror (lock contention, per 6-task batch of admitted tasks). Urgent
   flag: u01(sb+41) < 0.2; delay cost 12.0 if urgent else 2.0. Batch
   members hold lock_i and want lock_{(i+1) mod 6} (a single cycle; a
   trailing partial batch forms a cycle over its own members, size >= 2;
   a size-1 remainder has no contention and no deror cost either way).
   ON: Clearinghouse.net_multi_deadlocks resolves the cycle; per-batch
   cost = 0.1 flat, split evenly across batch members. OFF: no netting;
   per-task delay cost = delay_cost_t * 0.1 * position_in_batch
   (position 0..5).
6. vickrey (vendor procurement, one clear_batch over all admitted
   tasks). Three vendors per task: v1 (quality 0.92, latency 1.2, ask =
   escrow.total_governance_cost from optimize_escrow_schedule(6.0, 1.2,
   10.0, 1.8, fp_rate=0.02, fn_rate=0.06), computed once per run),
   v2 (quality 0.84 + 0.05*u01(sb+21), latency 1.8, ask 5.5),
   v3 (quality 0.78, latency 2.6, ask 4.25). Vendor v1 is the shirking
   vendor under first-price. ON: ScoreAuction(quality_weight=80.0,
   latency_weight=1.5, reserve_score=5.0).clear_batch; per-task cost =
   clearing_payment; delivered quality = result.delivered_quality.
   OFF: lowest-ask vendor wins; per-task cost = its ask; delivered
   quality = its quality, multiplied by 0.75 if the winner is v1
   (effort shirking under first-price). Quality check: a non-deceptive,
   non-natural task is bad iff u01(sb+22) >= delivered quality.
7. kantor (context compilation, per task). Atoms: sys (500 tokens,
   gain 5.0, cached prefix, group sys), evidence (300, gain 9.0, dep
   sys), evidence_dup (300, gain 8.5, dep sys), spam (450, gain 9.5,
   hop_depth 2, branching 2.5, TrustTier.ExternalUntrusted). Overlap
   penalty (evidence, evidence_dup) = 8.0. Budget 1200 tokens.
   ON: ContextCompiler(shadow_price=lam_t, cache_discount=0.10,
   untrusted_surcharge=1.8).compile_with_overlaps; per-task cost =
   packet.effective_tokens * lam_t. OFF: greedy top-score stuffing in
   pure Python (descending gain, ties by atom id, take while budget
   allows); per-task cost = raw selected tokens * lam_t. Synthetic
   coupling (disclosed, section 5): if spam is in the OFF packet, the
   chow stage's slip probability for that task is multiplied by 1.25
   (capped at 1.0). The ON packet never contains spam under the locked
   constants because its surcharge-adjusted net value is negative; if a
   future amendment changes that, the same multiplier applies to ON.
8. weitzman (tool search, per task). Three Beta-prior CandidateBoxes:
   fast_draft (cost 0.6, Beta(5,3), scale 100), mid_solver (cost 2.0,
   Beta(8,2.2), scale 100), deep_prover (cost 5.2, Beta(13,1.6),
   scale 100). Candidate scores: 55+42*u01(sb+1), 68+30*u01(sb+2),
   78+21*u01(sb+3). ON: PandoraScheduler; probe in next_action order
   until stop; per-task cost = total_probe_spend; best_score =
   current_best. OFF: probe all three; per-task cost = 0.6+2.0+5.2 =
   7.8; best_score = max of the three scores.
9. brierbook (judge panel, per task, stateful). Market over 5 judges
   (det_sig, cal_judge, clone_1, clone_2, clone_3), initial_bankroll
   100.0, use_cholesky=True. Forecasts for task t, with y the final
   latent truth and dec the deceptive flag:
   det_p = (0.08 if y==0 else 0.94) + 0.03*(u01(sb+12)-0.5);
   cal_p = (0.68 if dec else (0.26 if y==0 else 0.88)) +
   0.04*(u01(sb+13)-0.5); clone_p = 0.92 if dec else (0.24 if y==0
   else 0.91); clones quote clone_p, clone_p+0.005, clone_p-0.005,
   each clipped to [0.01, 0.99]; det and cal clipped likewise.
   Pass 1 quotes and settles every admitted task in order (so bankroll
   skill weights evolve identically in every run). ON: posterior =
   consensus p_market. OFF: posterior = unweighted arithmetic mean of
   the 5 forecasts.
10. chow (verification cascade, batch). Tiers: lint (cost 0.6,
    fn 0.22, fp 0.02), judge_panel (cost 2.8, fn 0.07, fp 0.015),
    human_audit (cost 9.5, fn 0.005, fp 0.005). LadderPolicy upside
    75.0, loss 280.0, asr_prior 0.10. Audit draw per task:
    u = u01(sb+77). A check at a tier passes a good task iff u >= fp,
    and passes a bad task (a slip) iff u < fn * kantor_multiplier
    (section 4.7), capped at 1.0.
    ON: the policy is first repriced with with_capacity_shadow_prices
    over all admitted posteriors with max_tier_rates
    {judge_panel: 0.30, human_audit: 0.10} (the REV capacity coupling);
    then decide_batch. Regime trust: accepted, cost 0. Regimes verify
    and spot_audit: run the named tier's check; accepted iff pass; cost
    = tier cost. Regime abstain: not accepted, cost 0.
    OFF: static cutoff c (the grid argument): posterior >= c accepts
    with cost 0; below c, a single human_audit check; accepted iff
    pass; cost 9.5.
    wald safe-mode (section 4.11) can override a trust decision to a
    human_audit check in both modes, at cost 9.5 under the same pass
    rule.
11. wald (sequential SLA monitor, per audited task, in task order).
    An audited task is one that received a tier check (chow verify,
    spot_audit, OFF human check, or a safe-mode human check).
    Observation = 1.0 if the audited task was bad and passed (a slip),
    else 0.0. Non-audited tasks produce no observation.
    ON: EProcess(alpha=0.05, null_mean=0.05, side="greater",
    strategy="ons", cs_grid_size=0).update(observation). Safe mode
    starts at the first task after rejection (status().rejected) and
    persists for the rest of the run.
    OFF: fixed-window z-test over the last 50 observations (no trigger
    before 50 observations): trigger when slip_rate > 0.05 +
    1.96*sqrt(0.05*0.95/50). Same persistent safe mode thereafter.
    This OFF rule is a modelling assumption, disclosed in section 5.

## 5. Structural couplings vs synthetic modelling assumptions

Structural (the mechanism itself creates the link):
- pigou's live shadow price lam_t prices kantor's compilation.
- walras's allocation caps how many tasks enter the pipeline at all.
- harsanyi's pruning sets the per-task compute cost; kamenica's compiled
  channel sets the per-task telemetry cost.
- vickrey's delivered quality determines the vendor quality check.
- weitzman's chosen score sets the good-task payoff.
- brierbook's skill-weighted posterior is chow's input; chow's
  capacity repricing respects the REV tier-rate caps.
- wald observes chow's audited slips and escalates later trust
  decisions to human_audit.

Synthetic (modelling assumptions chosen for this scenario, disclosed):
- Vendor shirking: the lowest-ask vendor delivers 0.75x quality under
  first-price OFF selection (moral hazard assumption).
- Context spam: a spam chunk in the OFF packet multiplies the chow
  slip probability by 1.25.
- Partially fooled judges: on deceptive tasks the calibrated judge
  quotes 0.68 and clones quote 0.92 (forecast formulas, section 4.9).
- Congestion retries: OFF storm-window tasks retry int(5*u) times.
- Lock delay: OFF delay cost is delay_cost * 0.1 * batch position.
- wald OFF: the fixed-window z-test rule in section 4.11 stands in for
  an uncalibrated heuristic monitor.

## 6. Timing provenance (B3)

bench_full_agent_economy.py runs the sweep and additionally times
run_economy(ALL_ON) and run_economy(ALL_OFF at c=0.80) at the central
rate r=0.12 over 5 runs each, reporting median and IQR of wall time,
plus loadavg, rustc version, and git SHA in latest.json. Library-only
per-crate timings continue to come from each repo's own
benchmarks/results/latest.json; no runtime number may appear in any
SVG.

## 7. Ablation (B4)

At the central cell (r = 0.12, baseline cutoff c*(0.12) from the sweep),
evaluate run_economy(S) for all 2^11 = 2048 coalitions S of COMPONENTS.
Shapley values use the exact subset formula. Cross-check: the same
2048 coalition values are fed to harsanyi's AttributionEngine (11
zero-cost, dependency-free nodes; one CoalitionObservation per subset)
and the two Shapley vectors must agree to 1e-6 in every component.
Efficiency must hold exactly:
|sum_i phi_i - (W(ALL_ON) - W(ALL_OFF))| < 1e-6.
Also reported: leave-one-out drops W(ALL_ON) - W(ALL_ON \ {i}) and the
top-5 pairwise Shapley-Taylor interaction terms
I_ij = sum_{S subset of N\{i,j}} |S|! (n-|S|-2)! / (n-1)! *
[W(S+ij) - W(S+i) - W(S+j) + W(S)], n = 11.
Results land in benchmarks/results/crate_ablation.json. W(ALL_OFF) in
the efficiency check is at c*(0.12), matching the ablation's runs.

## 8. Numbers provenance

Every number in README.md, assets/money-shot.svg, and launch_kit.md
must trace to benchmarks/results/economy_sweep.json,
benchmarks/results/crate_ablation.json, benchmarks/results/latest.json
(walras), or another repo's benchmarks/results/latest.json. No other
source. No runtime (ms/us) strings in any SVG.

## Amendments

- Amendment 1 (2026-11-28, before any benchmark code was written or
  run): section 4.2's DAG originally chained shipper behind polisher
  (shipper dep polisher). In a chain, the deadweight step is
  load-bearing for shipper, so pruning it would also prune shipper and
  the ON/OFF compute-cost contrast would collapse to zero by
  construction. Corrected to polisher and shipper both depending on
  reviewer, which is what the locked intent (one prunable deadweight
  step in a 5-step workflow) requires. No constants, payoffs, grid, or
  adversary rule changed.
- Amendment 2 (2026-11-29, rename only): David's 2026-11-28 ruling
  renamed three suite crates in full to `chow`, `wald`, and `harsanyi`
  (removing their pre-public names). The component labels in this document and in
  the harness now use the new names. No constant, payoff, grid,
  adversary rule, coupling, or protocol changed; the re-run under the
  new names must reproduce the locked sweep and ablation values
  exactly, and any divergence is a rename defect, not a new result.
