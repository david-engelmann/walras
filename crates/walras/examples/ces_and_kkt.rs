use std::collections::BTreeMap;

use walras::{AgentDemand, CesAgentDemand, FisherMarket};

fn main() -> Result<(), walras::WalrasError> {
    let supplies = BTreeMap::from([("tokens".to_owned(), 1000.0), ("gpu_sec".to_owned(), 100.0)]);
    let market = FisherMarket::new(supplies.clone(), 5_000, 1e-11)?;

    let w_coder = BTreeMap::from([("tokens".to_owned(), 4.0), ("gpu_sec".to_owned(), 1.0)]);
    let w_prover = BTreeMap::from([("tokens".to_owned(), 1.0), ("gpu_sec".to_owned(), 4.0)]);

    let linear = market.clear_linear(&[
        AgentDemand::new("coder", 60.0, w_coder.clone())?,
        AgentDemand::new("prover", 40.0, w_prover.clone())?,
    ])?;
    println!(
        "linear       p_tok={:.4} p_gpu={:.4} u=({:.2}, {:.2}) iter={:3} kkt_gap={:.2e}",
        linear.prices["tokens"],
        linear.prices["gpu_sec"],
        linear.utilities["coder"],
        linear.utilities["prover"],
        linear.iterations,
        linear.kkt_gap
    );

    for rho in [0.5, 0.0, -1.0, -4.0] {
        let eq = market.clear_ces(&[
            CesAgentDemand::new("coder", 60.0, w_coder.clone(), rho)?,
            CesAgentDemand::new("prover", 40.0, w_prover.clone(), rho)?,
        ])?;
        println!(
            "ces rho={:+.1} p_tok={:.4} p_gpu={:.4} u=({:.2}, {:.2}) iter={:3} kkt_gap={:.2e}",
            rho,
            eq.prices["tokens"],
            eq.prices["gpu_sec"],
            eq.utilities["coder"],
            eq.utilities["prover"],
            eq.iterations,
            eq.kkt_gap
        );
    }

    let leontief = market.clear_leontief(&[
        AgentDemand::new("coder", 60.0, w_coder.clone())?,
        AgentDemand::new("prover", 40.0, w_prover.clone())?,
    ])?;
    println!(
        "leontief     p_tok={:.4} p_gpu={:.4} u=({:.2}, {:.2}) iter={:3} kkt_gap={:.2e}",
        leontief.prices["tokens"],
        leontief.prices["gpu_sec"],
        leontief.utilities["coder"],
        leontief.utilities["prover"],
        leontief.iterations,
        leontief.kkt_gap
    );

    let capped = FisherMarket::new(supplies, 1, 1e-11)?.clear_ces(&[
        CesAgentDemand::new("coder", 60.0, w_coder, -2.0)?,
        CesAgentDemand::new("prover", 40.0, w_prover, -2.0)?,
    ])?;
    println!(
        "capped(1)    converged={} kkt_gap={:.4}",
        capped.converged, capped.kkt_gap
    );

    let raw = market.to_bytes();
    let restored = FisherMarket::from_bytes(&raw)?;
    println!(
        "snapshot     header={} len={} equal={}",
        std::str::from_utf8(&raw[..4]).unwrap_or("?"),
        raw.len(),
        restored == market
    );
    Ok(())
}
