use std::collections::BTreeMap;

use walras::{clear_arrow_debreu, AgentDemand, ExchangeAgent, FisherMarket};

fn main() -> Result<(), walras::WalrasError> {
    let supplies = BTreeMap::from([("tokens".into(), 100_000.0), ("gpu_sec".into(), 600.0)]);
    let market = FisherMarket::new(supplies, 1_000, 1e-10)?;
    let buyers = vec![
        AgentDemand::new(
            "coder",
            60.0,
            BTreeMap::from([("tokens".into(), 1.0), ("gpu_sec".into(), 20.0)]),
        )?,
        AgentDemand::new(
            "researcher",
            40.0,
            BTreeMap::from([("tokens".into(), 3.0), ("gpu_sec".into(), 2.0)]),
        )?,
    ];
    let eq = market.clear_linear(&buyers)?;
    println!(
        "Linear Fisher prices: {:?} | envy_free={}",
        eq.prices, eq.envy_free
    );

    let ex = clear_arrow_debreu(
        &[
            ExchangeAgent::new(
                "team_a",
                BTreeMap::from([("gpu".into(), 80.0), ("search".into(), 10.0)]),
                BTreeMap::from([("gpu".into(), 0.4), ("search".into(), 0.6)]),
            )?,
            ExchangeAgent::new(
                "team_b",
                BTreeMap::from([("gpu".into(), 20.0), ("search".into(), 90.0)]),
                BTreeMap::from([("gpu".into(), 0.6), ("search".into(), 0.4)]),
            )?,
        ],
        500,
        1e-12,
    )?;
    println!("Arrow-Debreu prices: {:?}", ex.prices);
    Ok(())
}
