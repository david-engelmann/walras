//! Phase 1 correctness hardening (brief §5, gates G1–G4) for `walras`.
//!
//! Oracles: the Ghodsi et al. (2011) DRF worked example reproduced
//! exactly through `clear_leontief`, KKT bang-per-buck conditions for
//! the linear Fisher solver on random markets, the Cobb–Douglas
//! expenditure-share identity and a symmetric 2x2 closed form for
//! `clear_arrow_debreu`, Walras's Law across 1,000 random markets,
//! and a 10,000-mutation `from_bytes` fuzz that must never panic.

use std::collections::BTreeMap;
use walras::{clear_arrow_debreu, AgentDemand, ExchangeAgent, FisherMarket};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % (n as u64)) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

fn map(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

#[test]
fn ghodsi_drf_worked_example() {
    // Ghodsi et al. 2011, §2: 9 CPUs and 18 GB RAM. User 1's task needs
    // <1 CPU, 4 GB>, user 2's needs <3 CPUs, 1 GB>. DRF equalizes
    // dominant shares: user 1 runs 3 tasks, user 2 runs 2 tasks, both
    // at dominant share 2/3; CPU binds, RAM has 4 GB slack.
    //
    // In this solver the DRF weights enter as Fisher budgets, and the
    // Ghodsi allocation is the Fisher equilibrium at budgets (1, 2):
    // supporting prices are p_cpu = 1/3, p_ram = 0 (RAM is slack).
    // At equal budgets (1, 1) the Fisher equilibrium is the distinct
    // point u = (45/11, 18/11) with both resources binding; both
    // points are pinned here so the semantics cannot drift silently.
    let market = FisherMarket::new(map(&[("cpu", 9.0), ("ram", 18.0)]), 100_000, 1e-10).unwrap();
    let mk = |b1: f64, b2: f64| {
        market
            .clear_leontief(&[
                AgentDemand::new("user1", b1, map(&[("cpu", 1.0), ("ram", 4.0)])).unwrap(),
                AgentDemand::new("user2", b2, map(&[("cpu", 3.0), ("ram", 1.0)])).unwrap(),
            ])
            .unwrap()
    };
    let eq = mk(1.0, 2.0);
    assert!(eq.converged, "DRF example did not converge");
    assert!(
        (eq.utilities["user1"] - 3.0).abs() <= 1e-6,
        "u1 = {}",
        eq.utilities["user1"]
    );
    assert!(
        (eq.utilities["user2"] - 2.0).abs() <= 1e-6,
        "u2 = {}",
        eq.utilities["user2"]
    );
    let a1 = &eq.allocations["user1"];
    let a2 = &eq.allocations["user2"];
    assert!((a1["cpu"] - 3.0).abs() <= 1e-6 && (a1["ram"] - 12.0).abs() <= 1e-6);
    assert!((a2["cpu"] - 6.0).abs() <= 1e-6 && (a2["ram"] - 2.0).abs() <= 1e-6);
    assert!((eq.prices["cpu"] - 1.0 / 3.0).abs() <= 1e-6);
    assert!(
        eq.prices["ram"].abs() <= 1e-9,
        "slack resource must be free"
    );
    // Dominant shares equalized at 2/3.
    let ds1 = (a1["ram"] / 18.0).max(a1["cpu"] / 9.0);
    let ds2 = (a2["cpu"] / 9.0).max(a2["ram"] / 18.0);
    assert!((ds1 - 2.0 / 3.0).abs() <= 1e-6 && (ds2 - 2.0 / 3.0).abs() <= 1e-6);
    // Equal budgets: the Fisher point (45/11, 18/11), both binding.
    let eq11 = mk(1.0, 1.0);
    assert!((eq11.utilities["user1"] - 45.0 / 11.0).abs() <= 1e-6);
    assert!((eq11.utilities["user2"] - 18.0 / 11.0).abs() <= 1e-6);
}

#[test]
fn leontief_kkt_on_random_markets() {
    let mut rng = SplitMix64(0xAE44_0005);
    for case in 0..200 {
        let m = 2 + rng.below(3);
        let resources: Vec<String> = (0..m).map(|j| format!("r{j}")).collect();
        let supplies: BTreeMap<String, f64> = resources
            .iter()
            .map(|r| (r.clone(), rng.range(2.0, 40.0)))
            .collect();
        let market = FisherMarket::new(supplies.clone(), 200_000, 1e-9).unwrap();
        let n = 2 + rng.below(4);
        let buyers: Vec<AgentDemand> = (0..n)
            .map(|i| {
                let weights: BTreeMap<String, f64> = resources
                    .iter()
                    .map(|r| (r.clone(), rng.range(0.2, 5.0)))
                    .collect();
                AgentDemand::new(format!("b{i}"), rng.range(0.5, 20.0), weights).unwrap()
            })
            .collect();
        let eq = market.clear_leontief(&buyers).unwrap();
        assert!(eq.converged, "case {case} leontief did not converge");
        for b in &buyers {
            let alloc = &eq.allocations[&b.id];
            // Utility is the Leontief min-ratio of the allocation.
            let u = resources
                .iter()
                .map(|r| alloc[r] / b.weights[r])
                .fold(f64::INFINITY, f64::min);
            assert!(
                (u - eq.utilities[&b.id]).abs() <= 1e-4 * u.max(1.0),
                "case {case} {}: min-ratio {u} vs reported {}",
                b.id,
                eq.utilities[&b.id]
            );
            // Budget exhaustion.
            let spent: f64 = resources.iter().map(|r| eq.prices[r] * alloc[r]).sum();
            assert!(
                (spent - b.budget).abs() <= 1e-3 * b.budget.max(1.0),
                "case {case} budget"
            );
        }
        for r in &resources {
            let total: f64 = buyers.iter().map(|b| eq.allocations[&b.id][r]).sum();
            assert!(
                total <= supplies[r] * (1.0 + 1e-6),
                "case {case} {r} over-allocated"
            );
            // Complementary slackness: slack supply implies zero price.
            if total < supplies[r] * 0.999 {
                assert!(
                    eq.prices[r] <= 1e-6,
                    "case {case} {r}: slack {} but price {}",
                    supplies[r] - total,
                    eq.prices[r]
                );
            }
        }
    }
}

#[test]
fn linear_fisher_kkt_bang_per_buck_on_random_markets() {
    let mut rng = SplitMix64(0xAE44_0001);
    for case in 0..300 {
        let m = 2 + rng.below(4);
        let resources: Vec<String> = (0..m).map(|j| format!("r{j}")).collect();
        let supplies: BTreeMap<String, f64> = resources
            .iter()
            .map(|r| (r.clone(), rng.range(1.0, 50.0)))
            .collect();
        let market = FisherMarket::new(supplies.clone(), 200_000, 1e-9).unwrap();
        let n = 2 + rng.below(5);
        let mut buyers = Vec::new();
        for i in 0..n {
            let weights: BTreeMap<String, f64> = resources
                .iter()
                .map(|r| {
                    (
                        r.clone(),
                        if rng.unit() < 0.25 {
                            0.0
                        } else {
                            rng.range(0.1, 10.0)
                        },
                    )
                })
                .collect();
            if weights.values().all(|&w| w == 0.0) {
                continue;
            }
            buyers.push(AgentDemand::new(format!("b{i}"), rng.range(1.0, 100.0), weights).unwrap());
        }
        if buyers.len() < 2 {
            continue;
        }
        // Every resource must be wanted by someone (engine requirement).
        if resources
            .iter()
            .any(|r| buyers.iter().all(|b| b.weights[r] == 0.0))
        {
            continue;
        }
        let eq = market.clear_linear(&buyers).unwrap();
        assert!(eq.converged, "case {case} did not converge");
        for b in &buyers {
            let alloc = &eq.allocations[&b.id];
            // Budget exhaustion.
            let spent: f64 = resources.iter().map(|r| eq.prices[r] * alloc[r]).sum();
            assert!(
                (spent - b.budget).abs() <= 1e-4 * b.budget.max(1.0),
                "case {case} {}: spent {spent} vs budget {}",
                b.id,
                b.budget
            );
            // Bang-per-buck KKT: the achieved utility must match the
            // best-response value B_i * max_j (v_ij / p_j) — the exact
            // optimality identity for linear Fisher — and any good
            // absorbing >1% of the budget must sit within 0.5% of the
            // best bang-per-buck (solver dust lives in tiny shares).
            let best_bpb = resources
                .iter()
                .map(|r| b.weights[r] / eq.prices[r])
                .fold(0.0_f64, f64::max);
            let u_achieved: f64 = resources.iter().map(|r| b.weights[r] * alloc[r]).sum();
            let u_best = b.budget * best_bpb;
            assert!(
                u_achieved >= u_best * (1.0 - 1e-3),
                "case {case} {}: utility {u_achieved} vs best-response {u_best}",
                b.id
            );
            for r in &resources {
                if eq.prices[r] * alloc[r] > 0.01 * b.budget {
                    let bpb = b.weights[r] / eq.prices[r];
                    assert!(
                        bpb >= best_bpb * (1.0 - 5e-3),
                        "case {case} {}: buys {r} at bpb {bpb} < best {best_bpb}",
                        b.id
                    );
                }
            }
            // Utility recomputes from the allocation.
            let u: f64 = resources.iter().map(|r| b.weights[r] * alloc[r]).sum();
            assert!((u - eq.utilities[&b.id]).abs() <= 1e-4 * u.max(1.0));
        }
        // Market clearing: every good fully allocated.
        for r in &resources {
            let total: f64 = buyers.iter().map(|b| eq.allocations[&b.id][r]).sum();
            assert!(
                (total - supplies[r]).abs() <= 1e-4 * supplies[r],
                "case {case}: {r} allocated {total} vs supply {}",
                supplies[r]
            );
        }
        assert!(
            eq.max_excess_demand <= 1e-3,
            "case {case} excess {}",
            eq.max_excess_demand
        );
    }
}

#[test]
fn arrow_debreu_cobb_douglas_expenditure_shares() {
    let mut rng = SplitMix64(0xAE44_0002);
    for case in 0..300 {
        let m = 2 + rng.below(3);
        let resources: Vec<String> = (0..m).map(|j| format!("g{j}")).collect();
        let n = 2 + rng.below(4);
        let mut agents = Vec::new();
        for i in 0..n {
            let endow: BTreeMap<String, f64> = resources
                .iter()
                .map(|r| {
                    (
                        r.clone(),
                        if rng.unit() < 0.3 {
                            0.0
                        } else {
                            rng.range(0.5, 10.0)
                        },
                    )
                })
                .collect();
            let prefs: BTreeMap<String, f64> = resources
                .iter()
                .map(|r| (r.clone(), rng.range(0.1, 5.0)))
                .collect();
            if endow.values().all(|&e| e == 0.0) {
                continue;
            }
            agents.push(ExchangeAgent::new(format!("a{i}"), endow, prefs).unwrap());
        }
        if agents.len() < 2 {
            continue;
        }
        if resources.iter().any(|r| {
            agents
                .iter()
                .all(|a| a.endowments.get(r).copied().unwrap_or(0.0) == 0.0)
        }) {
            continue;
        }
        let eq = clear_arrow_debreu(&agents, 200_000, 1e-9).unwrap();
        assert!(eq.converged, "case {case} AD did not converge");
        for a in &agents {
            let wealth: f64 = resources
                .iter()
                .map(|r| eq.prices[r] * a.endowments.get(r).copied().unwrap_or(0.0))
                .sum();
            let pref_sum: f64 = a.preferences.values().sum();
            for r in &resources {
                // Cobb-Douglas demand identity: p_j x_ij = alpha_ij * wealth.
                let alpha = a.preferences[r] / pref_sum;
                let spend = eq.prices[r] * eq.allocations[&a.id][r];
                assert!(
                    (spend - alpha * wealth).abs() <= 1e-3 * wealth.max(1.0),
                    "case {case} {} {r}: spend {spend} vs alpha*wealth {}",
                    a.id,
                    alpha * wealth
                );
            }
        }
        // Market clearing against total endowment.
        for r in &resources {
            let supply: f64 = agents
                .iter()
                .map(|a| a.endowments.get(r).copied().unwrap_or(0.0))
                .sum();
            let total: f64 = agents.iter().map(|a| eq.allocations[&a.id][r]).sum();
            assert!(
                (total - supply).abs() <= 1e-3 * supply.max(1.0),
                "case {case} {r} clearing"
            );
        }
        assert!(
            eq.walras_law_residual.abs() <= 1e-3,
            "case {case} walras residual {}",
            eq.walras_law_residual
        );
    }
}

#[test]
fn arrow_debreu_symmetric_2x2_closed_form() {
    // A endowed with good 1 only, B with good 2 only, both with
    // symmetric Cobb-Douglas prefs: p1 = p2 and each consumes (1/2, 1/2).
    let agents = vec![
        ExchangeAgent::new(
            "A",
            map(&[("g1", 1.0), ("g2", 0.0)]),
            map(&[("g1", 0.5), ("g2", 0.5)]),
        )
        .unwrap(),
        ExchangeAgent::new(
            "B",
            map(&[("g1", 0.0), ("g2", 1.0)]),
            map(&[("g1", 0.5), ("g2", 0.5)]),
        )
        .unwrap(),
    ];
    let eq = clear_arrow_debreu(&agents, 200_000, 1e-10).unwrap();
    assert!(eq.converged);
    let ratio = eq.prices["g1"] / eq.prices["g2"];
    assert!((ratio - 1.0).abs() <= 1e-4, "price ratio {ratio}");
    for a in ["A", "B"] {
        assert!((eq.allocations[a]["g1"] - 0.5).abs() <= 1e-4);
        assert!((eq.allocations[a]["g2"] - 0.5).abs() <= 1e-4);
    }
    assert!(eq.envy_free, "symmetric equilibrium must be envy-free");
}

#[test]
fn walras_law_across_1000_random_fisher_markets() {
    let mut rng = SplitMix64(0xAE44_0003);
    let mut checked = 0usize;
    for _ in 0..1_000 {
        let m = 2 + rng.below(3);
        let resources: Vec<String> = (0..m).map(|j| format!("r{j}")).collect();
        let supplies: BTreeMap<String, f64> = resources
            .iter()
            .map(|r| (r.clone(), rng.range(1.0, 30.0)))
            .collect();
        let market = FisherMarket::new(supplies, 200_000, 1e-9).unwrap();
        let n = 2 + rng.below(4);
        let buyers: Vec<AgentDemand> = (0..n)
            .map(|i| {
                let weights: BTreeMap<String, f64> = resources
                    .iter()
                    .map(|r| (r.clone(), rng.range(0.1, 8.0)))
                    .collect();
                AgentDemand::new(format!("b{i}"), rng.range(1.0, 50.0), weights).unwrap()
            })
            .collect();
        let eq = market.clear_linear(&buyers).unwrap();
        assert!(eq.converged);
        // Walras's Law: the value of aggregate excess demand is zero.
        assert!(
            eq.walras_law_residual.abs() <= 1e-3,
            "walras residual {}",
            eq.walras_law_residual
        );
        assert!(eq.max_excess_demand <= 1e-3);
        checked += 1;
    }
    assert_eq!(checked, 1_000);
}

#[test]
fn leontief_dominant_share_monotonicity() {
    // Doubling user1's budget share weakly raises user1's utility and
    // weakly lowers user2's, with dominant shares ordered by budget.
    let market = FisherMarket::new(map(&[("cpu", 9.0), ("ram", 18.0)]), 100_000, 1e-10).unwrap();
    let mk = |b1: f64, b2: f64| {
        market
            .clear_leontief(&[
                AgentDemand::new("user1", b1, map(&[("cpu", 1.0), ("ram", 4.0)])).unwrap(),
                AgentDemand::new("user2", b2, map(&[("cpu", 3.0), ("ram", 1.0)])).unwrap(),
            ])
            .unwrap()
    };
    let base = mk(1.0, 1.0);
    let richer = mk(2.0, 1.0);
    assert!(richer.utilities["user1"] >= base.utilities["user1"] - 1e-9);
    assert!(richer.utilities["user2"] <= base.utilities["user2"] + 1e-9);
}

#[test]
fn from_bytes_mutation_fuzz_never_panics() {
    let mut rng = SplitMix64(0xAE44_0004);
    let market = FisherMarket::new(map(&[("cpu", 9.0), ("ram", 18.0)]), 1_000, 1e-6).unwrap();
    let original = market.to_bytes();
    assert!(FisherMarket::from_bytes(&original).is_ok());
    for _ in 0..10_000 {
        let mut mutated = original.clone();
        match rng.below(3) {
            0 => {
                let pos = rng.below(mutated.len());
                mutated[pos] ^= 1u8 << rng.below(8);
            }
            1 => {
                let cut = rng.below(mutated.len());
                mutated.truncate(cut);
            }
            _ => {
                let pos = rng.below(mutated.len());
                mutated[pos] = rng.next_u64() as u8;
            }
        }
        let _ = FisherMarket::from_bytes(&mutated);
    }
    for len in 0..48 {
        let junk: Vec<u8> = (0..len).map(|_| rng.next_u64() as u8).collect();
        let _ = FisherMarket::from_bytes(&junk);
    }
}

#[test]
fn snapshot_roundtrip_preserves_clearing() {
    let market = FisherMarket::new(map(&[("cpu", 9.0), ("ram", 18.0)]), 100_000, 1e-10).unwrap();
    let restored = FisherMarket::from_bytes(&market.to_bytes()).unwrap();
    assert_eq!(restored.to_bytes(), market.to_bytes());
    let buyers = vec![
        AgentDemand::new("user1", 1.0, map(&[("cpu", 1.0), ("ram", 4.0)])).unwrap(),
        AgentDemand::new("user2", 1.0, map(&[("cpu", 3.0), ("ram", 1.0)])).unwrap(),
    ];
    assert_eq!(
        market.clear_leontief(&buyers).unwrap().utilities,
        restored.clear_leontief(&buyers).unwrap().utilities
    );
}

#[test]
fn validation_errors_are_structured() {
    assert!(FisherMarket::new(BTreeMap::new(), 10, 1e-6).is_err());
    assert!(FisherMarket::new(map(&[("x", 0.0)]), 10, 1e-6).is_err());
    assert!(FisherMarket::new(map(&[("x", 1.0)]), 0, 1e-6).is_err());
    assert!(FisherMarket::new(map(&[("x", 1.0)]), 10, 1.0).is_err());
    assert!(AgentDemand::new("", 1.0, map(&[("x", 1.0)])).is_err());
    assert!(AgentDemand::new("a", 0.0, map(&[("x", 1.0)])).is_err());
    assert!(AgentDemand::new("a", 1.0, map(&[("x", 0.0)])).is_err());
    assert!(AgentDemand::new("a", 1.0, map(&[("x", -1.0)])).is_err());
    assert!(ExchangeAgent::new("a", map(&[("x", 0.0)]), map(&[("x", 1.0)])).is_err());
    let market = FisherMarket::new(map(&[("cpu", 9.0)]), 10, 1e-6).unwrap();
    let alien = vec![AgentDemand::new("a", 1.0, map(&[("gpu", 1.0)])).unwrap()];
    assert!(market.clear_linear(&alien).is_err());
    let dup = vec![
        AgentDemand::new("a", 1.0, map(&[("cpu", 1.0)])).unwrap(),
        AgentDemand::new("a", 2.0, map(&[("cpu", 1.0)])).unwrap(),
    ];
    assert!(market.clear_linear(&dup).is_err());
    assert!(clear_arrow_debreu(&[], 10, 1e-6).is_err());
}
