//! Phase 2 v0.4.0 oracles for `walras`: the `kkt_gap` equilibrium
//! certificate on every solver family, and CES clearing via
//! proportional response checked against the independent closed-form
//! CES demand system (given the returned prices, each buyer's demand
//! is recomputed from the KKT conditions and must reproduce the
//! returned allocation while clearing the market).

use std::collections::BTreeMap;
use walras::{clear_arrow_debreu, AgentDemand, CesAgentDemand, ExchangeAgent, FisherMarket};

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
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

/// Closed-form CES demand of one buyer at given prices:
/// x*_j = B * alpha_j^sigma * p_j^-sigma / sum_k alpha_k^sigma p_k^(1-sigma),
/// with sigma = 1 / (1 - rho). Independent of the solver's dynamics.
fn ces_demand_closed_form(
    weights: &BTreeMap<String, f64>,
    rho: f64,
    budget: f64,
    prices: &BTreeMap<String, f64>,
) -> BTreeMap<String, f64> {
    let sigma = 1.0 / (1.0 - rho);
    let mut denom = 0.0_f64;
    for (res, &a) in weights {
        if a > 0.0 {
            denom += a.powf(sigma) * prices[res].powf(1.0 - sigma);
        }
    }
    let mut out = BTreeMap::new();
    for (res, &a) in weights {
        let x = if a > 0.0 {
            budget * a.powf(sigma) * prices[res].powf(-sigma) / denom
        } else {
            0.0
        };
        out.insert(res.clone(), x);
    }
    out
}

#[test]
fn ces_matches_closed_form_demand_and_clears() {
    let mut rng = SplitMix64(0xCE50_0001);
    let rho_choices = [-2.0_f64, -0.5, 0.0, 0.5, 0.9];
    for case in 0..30 {
        let n = 3;
        let supplies = map(&[("cpu", 10.0), ("gpu", 4.0), ("ram", 20.0)]);
        let market = FisherMarket::new(supplies.clone(), 100_000, 1e-11).unwrap();
        let mut buyers = Vec::new();
        for i in 0..n {
            let rho = rho_choices[(case + i) % rho_choices.len()];
            let weights = map(&[
                ("cpu", rng.range(0.1, 2.0)),
                ("gpu", rng.range(0.1, 2.0)),
                ("ram", rng.range(0.1, 2.0)),
            ]);
            buyers.push(
                CesAgentDemand::new(format!("agent{i}"), rng.range(5.0, 50.0), weights, rho)
                    .unwrap(),
            );
        }
        let eq = market.clear_ces(&buyers).unwrap();
        assert!(eq.converged, "case {case}: CES PR did not converge");
        assert!(
            eq.kkt_gap <= 1e-8,
            "case {case}: kkt_gap {} too large",
            eq.kkt_gap
        );
        // Independent oracle: closed-form demand at the returned prices
        // reproduces the returned allocation and clears every market.
        for buyer in &buyers {
            let want = ces_demand_closed_form(&buyer.weights, buyer.rho, buyer.budget, &eq.prices);
            for (res, &x_want) in &want {
                let x_got = eq.allocations[&buyer.id][res];
                assert!(
                    (x_got - x_want).abs() <= 1e-5 * (1.0 + x_want),
                    "case {case}: {} on {res}: got {x_got}, closed form {x_want}",
                    buyer.id
                );
            }
        }
        for (res, &supply) in &supplies {
            let used: f64 = buyers.iter().map(|b| eq.allocations[&b.id][res]).sum();
            assert!(
                (used - supply).abs() <= 1e-6 * supply,
                "case {case}: {res} used {used} vs supply {supply}"
            );
        }
    }
}

#[test]
fn ces_rho_zero_matches_cobb_douglas_closed_form() {
    // At rho = 0 the Fisher equilibrium is the textbook Cobb-Douglas
    // one: p_j = sum_i B_i * alpha_ij / S_j with normalized weights.
    let supplies = map(&[("cpu", 9.0), ("gpu", 6.0)]);
    let market = FisherMarket::new(supplies.clone(), 100_000, 1e-12).unwrap();
    let buyers = vec![
        CesAgentDemand::new("a", 30.0, map(&[("cpu", 2.0), ("gpu", 1.0)]), 0.0).unwrap(),
        CesAgentDemand::new("b", 12.0, map(&[("cpu", 1.0), ("gpu", 3.0)]), 0.0).unwrap(),
    ];
    let eq = market.clear_ces(&buyers).unwrap();
    // p_cpu = (30 * 2/3 + 12 * 1/4) / 9 = 23/9; p_gpu = (30/3 + 12 * 3/4) / 6 = 19/6.
    assert!((eq.prices["cpu"] - 23.0 / 9.0).abs() <= 1e-9);
    assert!((eq.prices["gpu"] - 19.0 / 6.0).abs() <= 1e-9);
    assert!(eq.kkt_gap <= 1e-10);
}

#[test]
fn ces_symmetric_buyers_split_evenly() {
    let supplies = map(&[("cpu", 10.0), ("gpu", 10.0)]);
    let market = FisherMarket::new(supplies, 100_000, 1e-11).unwrap();
    let w = map(&[("cpu", 1.0), ("gpu", 2.0)]);
    let buyers = vec![
        CesAgentDemand::new("a", 25.0, w.clone(), -1.0).unwrap(),
        CesAgentDemand::new("b", 25.0, w, -1.0).unwrap(),
    ];
    let eq = market.clear_ces(&buyers).unwrap();
    for res in ["cpu", "gpu"] {
        assert!((eq.allocations["a"][res] - eq.allocations["b"][res]).abs() <= 1e-9);
        assert!((eq.allocations["a"][res] - 5.0).abs() <= 1e-7);
    }
    assert!((eq.utilities["a"] - eq.utilities["b"]).abs() <= 1e-9);
}

#[test]
fn certificates_are_small_on_converged_equilibria() {
    let mut rng = SplitMix64(0xCE27_1F1E);
    // Linear Fisher markets.
    for case in 0..25 {
        let supplies = map(&[
            ("cpu", rng.range(2.0, 30.0)),
            ("gpu", rng.range(2.0, 30.0)),
            ("ram", rng.range(2.0, 30.0)),
        ]);
        let market = FisherMarket::new(supplies, 100_000, 1e-10).unwrap();
        let buyers: Vec<AgentDemand> = (0..3)
            .map(|i| {
                AgentDemand::new(
                    format!("lin{i}"),
                    rng.range(5.0, 40.0),
                    map(&[
                        ("cpu", rng.range(0.05, 3.0)),
                        ("gpu", rng.range(0.05, 3.0)),
                        ("ram", rng.range(0.05, 3.0)),
                    ]),
                )
                .unwrap()
            })
            .collect();
        let eq = market.clear_linear(&buyers).unwrap();
        assert!(eq.converged, "linear case {case} did not converge");
        assert!(
            eq.kkt_gap <= 1e-7,
            "linear case {case}: kkt_gap {}",
            eq.kkt_gap
        );
    }
    // Leontief (the Ghodsi DRF worked example shape).
    let supplies = map(&[("cpu", 9.0), ("ram", 18.0)]);
    let market = FisherMarket::new(supplies, 100_000, 1e-11).unwrap();
    let buyers = vec![
        AgentDemand::new("u1", 1.0, map(&[("cpu", 1.0), ("ram", 2.0)])).unwrap(),
        AgentDemand::new("u2", 2.0, map(&[("cpu", 2.0), ("ram", 1.0)])).unwrap(),
    ];
    let eq = market.clear_leontief(&buyers).unwrap();
    assert!(eq.kkt_gap <= 1e-8, "leontief kkt_gap {}", eq.kkt_gap);
    // Arrow-Debreu exchange.
    let agents = vec![
        ExchangeAgent::new(
            "x",
            map(&[("cpu", 4.0), ("gpu", 1.0)]),
            map(&[("cpu", 1.0), ("gpu", 2.0)]),
        )
        .unwrap(),
        ExchangeAgent::new(
            "y",
            map(&[("cpu", 1.0), ("gpu", 5.0)]),
            map(&[("cpu", 3.0), ("gpu", 1.0)]),
        )
        .unwrap(),
    ];
    let eq = clear_arrow_debreu(&agents, 100_000, 1e-12).unwrap();
    assert!(eq.converged);
    assert!(eq.kkt_gap <= 1e-10, "AD kkt_gap {}", eq.kkt_gap);
}

#[test]
fn certificate_is_large_when_not_converged() {
    // The certificate must be able to fail: one PR iteration from the
    // proportional start is not an equilibrium.
    let supplies = map(&[("cpu", 10.0), ("gpu", 3.0)]);
    let market = FisherMarket::new(supplies, 1, 1e-12).unwrap();
    let buyers = vec![
        CesAgentDemand::new("a", 40.0, map(&[("cpu", 3.0), ("gpu", 0.2)]), 0.5).unwrap(),
        CesAgentDemand::new("b", 10.0, map(&[("cpu", 0.2), ("gpu", 3.0)]), 0.5).unwrap(),
    ];
    let eq = market.clear_ces(&buyers).unwrap();
    assert!(!eq.converged);
    assert!(
        eq.kkt_gap > 1e-3,
        "certificate should expose the non-equilibrium, got {}",
        eq.kkt_gap
    );
}

#[test]
fn ces_rho_validation() {
    for bad in [1.0_f64, 1.5, f64::NAN, f64::INFINITY] {
        let err = CesAgentDemand::new("a", 10.0, map(&[("cpu", 1.0)]), bad).unwrap_err();
        assert!(
            matches!(err, walras::WalrasError::InvalidCesRho { .. }),
            "rho {bad}: {err:?}"
        );
    }
    // A hand-assembled struct bypassing `new` is still refused by clear_ces.
    let market = FisherMarket::new(map(&[("cpu", 5.0)]), 1_000, 1e-9).unwrap();
    let rogue = CesAgentDemand {
        id: "rogue".to_string(),
        budget: 10.0,
        weights: map(&[("cpu", 1.0)]),
        rho: 2.0,
    };
    assert!(matches!(
        market.clear_ces(&[rogue]),
        Err(walras::WalrasError::InvalidCesRho { .. })
    ));
}

#[test]
fn ces_deep_complements_and_large_supplies_converge_to_closed_form() {
    // Regression test for rho <= -3 (where fixed eta = 0.5 exits the unit circle)
    // and large supply scales (where naive x^rho underflows f64).
    let supplies = map(&[("tokens", 480_000.0), ("gpu_sec", 1_200.0), ("rev", 80.0)]);
    let market = FisherMarket::new(supplies.clone(), 50_000, 1e-10).unwrap();
    for rho in [-3.0_f64, -4.0, -10.0, -25.0] {
        let buyers = vec![
            CesAgentDemand::new(
                "backend",
                60.0,
                map(&[("tokens", 4000.0), ("gpu_sec", 12.0), ("rev", 0.5)]),
                rho,
            )
            .unwrap(),
            CesAgentDemand::new(
                "security",
                40.0,
                map(&[("tokens", 2500.0), ("gpu_sec", 8.0), ("rev", 1.2)]),
                rho,
            )
            .unwrap(),
        ];
        let eq = market.clear_ces(&buyers).unwrap();
        assert!(eq.converged, "rho={rho} did not converge");
        assert!(eq.kkt_gap <= 1e-8, "rho={rho} kkt_gap={}", eq.kkt_gap);
        for b in &buyers {
            assert!(
                eq.utilities[&b.id].is_finite() && eq.utilities[&b.id] > 0.0,
                "rho={rho} utility underflowed for {}: {}",
                b.id,
                eq.utilities[&b.id]
            );
            let want = ces_demand_closed_form(&b.weights, b.rho, b.budget, &eq.prices);
            for (res, &x_want) in &want {
                let x_got = eq.allocations[&b.id][res];
                assert!(
                    (x_got - x_want).abs() <= 1e-5 * (1.0 + x_want),
                    "rho={rho} {} on {res}: got {x_got} vs closed form {x_want}",
                    b.id
                );
            }
        }
    }
}
