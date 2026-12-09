#![forbid(unsafe_code)]
#![warn(missing_docs)]
//! Léon Walras's (1874) general-equilibrium price tâtonnement, Eisenberg-Gale (1959) linear &
//! Leontief Fisher market clearing (weighted Dominant Resource Fairness with exact shadow prices),
//! and Arrow–Debreu (1954) multi-endowment exchange equilibrium for autonomous agent fleets.
//!
//! # Install
//!
//! ```sh
//! cargo add walras
//! ```
//!
//! Python bindings are available via `pip install walras` (`import walras`).
//!
//! # Quickstart
//!
//! ```rust
//! use std::collections::BTreeMap;
//! use walras::{AgentDemand, FisherMarket};
//!
//! let supplies = BTreeMap::from([
//!     ("tokens".into(), 100_000.0),
//!     ("gpu_sec".into(), 600.0),
//! ]);
//! let market = FisherMarket::new(supplies, 1_000, 1e-10).unwrap();
//! let buyers = vec![
//!     AgentDemand::new("coder", 60.0, BTreeMap::from([("tokens".into(), 1.0), ("gpu_sec".into(), 20.0)])).unwrap(),
//!     AgentDemand::new("researcher", 40.0, BTreeMap::from([("tokens".into(), 3.0), ("gpu_sec".into(), 2.0)])).unwrap(),
//! ];
//! let eq = market.clear_linear(&buyers).unwrap();
//! assert!(eq.converged && eq.envy_free);
//! ```

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

const SNAP_WALRAS: &[u8; 4] = b"WL01";
const TIE_EPS: f64 = 1e-10;

/// Typed errors returned by `walras` general-equilibrium solvers.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum WalrasError {
    /// `supplies` was empty.
    #[error("market requires at least one resource with finite positive supply")]
    EmptySupplies,
    /// A resource id is empty or only whitespace.
    #[error("resource id must be non-empty")]
    EmptyResourceId,
    /// Resource `id` has a supply `value` that is not finite and positive.
    #[error("invalid supply for '{id}': {value} (must be finite and > 0)")]
    InvalidSupply {
        /// Resource id.
        id: String,
        /// Supply value given.
        value: f64,
    },
    /// No buyers or exchange agents were passed to a solver.
    #[error("market requires at least one participating agent")]
    EmptyAgents,
    /// An agent id is empty or only whitespace.
    #[error("agent id must be non-empty")]
    EmptyAgentId,
    /// Two agents in one call share this id.
    #[error("duplicate agent id: '{0}'")]
    DuplicateAgentId(String),
    /// Agent `agent_id` named a resource `res_id` that is not in the market's supplies.
    #[error("unknown resource id '{res_id}' referenced by agent '{agent_id}'")]
    UnknownResource {
        /// Agent id.
        agent_id: String,
        /// Unknown resource id.
        res_id: String,
    },
    /// Agent `id` has a budget `value` that is not finite and positive.
    #[error("invalid budget for agent '{id}': {value} (must be finite and > 0)")]
    InvalidBudget {
        /// Agent id.
        id: String,
        /// Budget value given.
        value: f64,
    },
    /// This agent has no strictly positive resource weight (or endowment in Arrow-Debreu).
    #[error("agent '{0}' must have strictly positive weight/requirement on at least one resource")]
    ZeroAgentWeights(String),
    /// Agent `agent_id` gave a weight or endowment `value` on `res_id` that is negative or not finite.
    #[error("invalid valuation/weight for agent '{agent_id}' on '{res_id}': {value} (must be finite and >= 0)")]
    InvalidWeight {
        /// Agent id.
        agent_id: String,
        /// Resource id.
        res_id: String,
        /// Weight or endowment value given.
        value: f64,
    },
    /// This market resource has zero total demand or zero total endowment across all agents.
    #[error("resource '{0}' has zero total demand/endowment across all agents")]
    UnwantedOrZeroEndowmentResource(String),
    /// Solver limits require `max_iter >= 1` and `tol` finite in `(0, 1)`.
    #[error("invalid solver parameters: max_iter={max_iter}, tol={tol}")]
    InvalidSolverParams {
        /// Iteration cap given.
        max_iter: usize,
        /// Convergence tolerance given.
        tol: f64,
    },
    /// Agent `id` has a CES substitution parameter `value` that is not finite or not `< 1.0`.
    #[error("invalid CES rho for agent '{id}': {value} (must be finite and < 1)")]
    InvalidCesRho {
        /// Agent id.
        id: String,
        /// Substitution exponent given.
        value: f64,
    },
    /// Bytes passed to [`FisherMarket::from_bytes`] could not be decoded. Holds the reason.
    #[error("corrupted binary state snapshot: {0}")]
    CorruptedSnapshot(&'static str),
}

/// Budget-endowed agent demand profile for [`FisherMarket`] (linear valuations or Leontief bundle recipes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentDemand {
    /// Unique, non-empty buyer id.
    pub id: String,
    /// Strictly positive budget `B_i` spent across resources.
    pub budget: f64,
    /// Non-negative per-resource valuation weights (linear) or bundle recipe requirements (Leontief).
    pub weights: BTreeMap<String, f64>,
}

impl AgentDemand {
    /// Construct and validate a buyer demand profile (`budget > 0`, at least one positive weight).
    pub fn new(
        id: impl Into<String>,
        budget: f64,
        weights: BTreeMap<String, f64>,
    ) -> Result<Self, WalrasError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(WalrasError::EmptyAgentId);
        }
        if !budget.is_finite() || budget <= 0.0 {
            return Err(WalrasError::InvalidBudget { id, value: budget });
        }
        let mut has_pos = false;
        for (res_id, &w) in &weights {
            if !w.is_finite() || w < 0.0 {
                return Err(WalrasError::InvalidWeight {
                    agent_id: id,
                    res_id: res_id.clone(),
                    value: w,
                });
            }
            if w > 0.0 {
                has_pos = true;
            }
        }
        if !has_pos {
            return Err(WalrasError::ZeroAgentWeights(id));
        }
        Ok(Self {
            id,
            budget,
            weights,
        })
    }
}

/// CES (constant elasticity of substitution) demand profile for
/// [`FisherMarket::clear_ces`]: utility
/// $u_i(x) = (\sum_j \alpha_{ij} x_j^{\rho_i})^{1/\rho_i}$ for
/// $\rho_i \ne 0$, with $\rho_i = 0$ read as the Cobb–Douglas limit.
/// $\rho_i < 1$ keeps the utility concave (an equilibrium exists and
/// proportional response converges to it); $\rho_i \to 1$ approaches
/// the linear case and $\rho_i \to -\infty$ the Leontief case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CesAgentDemand {
    /// Unique, non-empty buyer id.
    pub id: String,
    /// Strictly positive budget `B_i` spent across resources.
    pub budget: f64,
    /// Non-negative CES resource weights `\alpha_{ij}` (at least one strictly positive).
    pub weights: BTreeMap<String, f64>,
    /// Substitution exponent `\rho_i < 1.0` (`0.0` is the Cobb-Douglas limit).
    pub rho: f64,
}

impl CesAgentDemand {
    /// Construct and validate a CES buyer demand profile (`budget > 0`, `rho < 1.0`).
    pub fn new(
        id: impl Into<String>,
        budget: f64,
        weights: BTreeMap<String, f64>,
        rho: f64,
    ) -> Result<Self, WalrasError> {
        let id = id.into();
        // Budget and weight validation is shared with AgentDemand.
        AgentDemand::new(&id, budget, weights.clone())?;
        if !rho.is_finite() || rho >= 1.0 {
            return Err(WalrasError::InvalidCesRho { id, value: rho });
        }
        Ok(Self {
            id,
            budget,
            weights,
            rho,
        })
    }
}

/// Endowment-bearing agent in an Arrow–Debreu [`ExchangeAgent`] barter economy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExchangeAgent {
    /// Unique, non-empty agent id.
    pub id: String,
    /// Initial resource endowments `\omega_{ij} >= 0` brought to the market (at least one `> 0`).
    pub endowments: BTreeMap<String, f64>,
    /// Cobb-Douglas preference weights `\alpha_{ij} >= 0` (at least one `> 0`, normalized internally).
    pub preferences: BTreeMap<String, f64>,
}

impl ExchangeAgent {
    /// Construct and validate an Arrow-Debreu exchange agent.
    pub fn new(
        id: impl Into<String>,
        endowments: BTreeMap<String, f64>,
        preferences: BTreeMap<String, f64>,
    ) -> Result<Self, WalrasError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(WalrasError::EmptyAgentId);
        }
        let mut has_endow = false;
        for (r, &e) in &endowments {
            if r.trim().is_empty() {
                return Err(WalrasError::EmptyResourceId);
            }
            if !e.is_finite() || e < 0.0 {
                return Err(WalrasError::InvalidWeight {
                    agent_id: id,
                    res_id: r.clone(),
                    value: e,
                });
            }
            if e > 0.0 {
                has_endow = true;
            }
        }
        let mut has_pref = false;
        for (r, &w) in &preferences {
            if r.trim().is_empty() {
                return Err(WalrasError::EmptyResourceId);
            }
            if !w.is_finite() || w < 0.0 {
                return Err(WalrasError::InvalidWeight {
                    agent_id: id,
                    res_id: r.clone(),
                    value: w,
                });
            }
            if w > 0.0 {
                has_pref = true;
            }
        }
        if !has_endow || !has_pref {
            return Err(WalrasError::ZeroAgentWeights(id));
        }
        Ok(Self {
            id,
            endowments,
            preferences,
        })
    }
}

/// Competitive general-equilibrium outcome (`prices`, `allocations`, welfare & envy-freeness metrics).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarketEquilibrium {
    /// Equilibrium unit price `p_j >= 0` per resource.
    pub prices: BTreeMap<String, f64>,
    /// Equilibrium bundle `x_{ij}` allocated to each agent `i` on each resource `j`.
    pub allocations: BTreeMap<String, BTreeMap<String, f64>>,
    /// Realized utility `u_i(x_i)` per agent at the returned allocation.
    pub utilities: BTreeMap<String, f64>,
    /// Budget-weighted (or endowment-income-weighted) Nash social welfare `\sum_i B_i \ln u_i(x_i)`.
    pub nash_social_welfare: f64,
    /// Worst positive excess demand `\max_j (\sum_i x_{ij} - S_j)^+` across resources.
    pub max_excess_demand: f64,
    /// Absolute Walras's Law residual (`|\sum_j p_j S_j - \sum_i B_i|` in Fisher markets).
    pub walras_law_residual: f64,
    /// Whether budget-normalized envy ratios are at most `1 + 1e-5` (or endowment-affordable envy-free in Arrow-Debreu).
    pub envy_free: bool,
    /// Largest budget-normalized (or endowment-scaled) envy ratio across ordered agent pairs.
    pub max_envy_ratio: f64,
    /// Number of iterations executed by the solver.
    pub iterations: usize,
    /// Whether the solver met `tol` before exhausting `max_iter`.
    pub converged: bool,
    /// Equilibrium certificate: the solver family's KKT residual at the
    /// returned state, on a relative scale where `0.0` is an exact
    /// equilibrium. For the Fisher solvers (linear, Leontief, CES) this
    /// is the relative bang-per-buck / duality gap: no buyer could gain
    /// more than this fraction by re-optimizing at the returned prices.
    /// For Arrow–Debreu it is the final fixed-point share movement of
    /// the expenditure-share iteration. `#[serde(default)]` keeps
    /// pre-0.4.0 payloads loadable (they read back as `0.0`).
    #[serde(default)]
    pub kkt_gap: f64,
}

/// Eisenberg–Gale Fisher Market solver supporting both Linear substitutable utilities and
/// Leontief fixed-proportion complementary task recipes (weighted Dominant Resource Fairness).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FisherMarket {
    supplies: BTreeMap<String, f64>,
    res_names: Vec<String>,
    res_vals: Vec<f64>,
    max_iter: usize,
    tol: f64,
}

impl FisherMarket {
    /// Construct a multi-resource Fisher market solver (`supplies > 0`, `max_iter >= 1`, `tol in (0, 1)`).
    pub fn new(
        supplies: BTreeMap<String, f64>,
        max_iter: usize,
        tol: f64,
    ) -> Result<Self, WalrasError> {
        if supplies.is_empty() {
            return Err(WalrasError::EmptySupplies);
        }
        if max_iter == 0 || !tol.is_finite() || tol <= 0.0 || tol >= 1.0 {
            return Err(WalrasError::InvalidSolverParams { max_iter, tol });
        }
        let mut res_names = Vec::with_capacity(supplies.len());
        let mut res_vals = Vec::with_capacity(supplies.len());
        for (id, &s) in &supplies {
            if id.trim().is_empty() {
                return Err(WalrasError::EmptyResourceId);
            }
            if !s.is_finite() || s <= 0.0 {
                return Err(WalrasError::InvalidSupply {
                    id: id.clone(),
                    value: s,
                });
            }
            res_names.push(id.clone());
            res_vals.push(s);
        }
        Ok(Self {
            supplies,
            res_names,
            res_vals,
            max_iter,
            tol,
        })
    }

    fn parse_demands(&self, buyers: &[AgentDemand]) -> Result<(Vec<f64>, Vec<f64>), WalrasError> {
        if buyers.is_empty() {
            return Err(WalrasError::EmptyAgents);
        }
        let n = buyers.len();
        let m = self.res_names.len();
        let mut res_map = BTreeMap::new();
        for (j, name) in self.res_names.iter().enumerate() {
            res_map.insert(name.as_str(), j);
        }

        let mut seen = BTreeSet::new();
        let mut budgets = Vec::with_capacity(n);
        let mut mat = vec![0.0_f64; n * m];

        for (i, b) in buyers.iter().enumerate() {
            AgentDemand::new(&b.id, b.budget, b.weights.clone())?;
            if !seen.insert(b.id.clone()) {
                return Err(WalrasError::DuplicateAgentId(b.id.clone()));
            }
            budgets.push(b.budget);
            for (r_id, &w) in &b.weights {
                let Some(&j) = res_map.get(r_id.as_str()) else {
                    return Err(WalrasError::UnknownResource {
                        agent_id: b.id.clone(),
                        res_id: r_id.clone(),
                    });
                };
                mat[i * m + j] = w;
            }
        }
        Ok((budgets, mat))
    }

    /// Solve exact Linear Fisher Market equilibrium ($u_i(x_i) = \sum_j v_{ij} x_{ij}$) via
    /// Zhang (2011) Proportional Response Dynamics with monotone Eisenberg–Gale extrapolation.
    #[allow(clippy::needless_range_loop)]
    pub fn clear_linear(&self, buyers: &[AgentDemand]) -> Result<MarketEquilibrium, WalrasError> {
        let (budgets, v_mat) = self.parse_demands(buyers)?;
        let n = buyers.len();
        let m = self.res_names.len();

        for j in 0..m {
            let col_sum: f64 = (0..n).map(|i| v_mat[i * m + j]).sum();
            if col_sum <= 0.0 {
                return Err(WalrasError::UnwantedOrZeroEndowmentResource(
                    self.res_names[j].clone(),
                ));
            }
        }

        // Initialize proportional bids b[i * m + j] = B_i * v_{ij} / sum_k v_{ik}
        let mut bids = vec![0.0_f64; n * m];
        for i in 0..n {
            let row_sum: f64 = v_mat[i * m..(i + 1) * m].iter().sum();
            for j in 0..m {
                bids[i * m + j] = budgets[i] * (v_mat[i * m + j] / row_sum);
            }
        }

        let mut prices = vec![0.0_f64; m];
        let mut next_bids = vec![0.0_f64; n * m];
        let mut extrap_bids = vec![0.0_f64; n * m];
        let mut converged = false;
        let mut iterations = 0usize;

        let eg_objective = |b_cand: &[f64]| -> f64 {
            let mut col_b = vec![0.0_f64; m];
            for i in 0..n {
                for j in 0..m {
                    col_b[j] += b_cand[i * m + j];
                }
            }
            let mut obj = 0.0_f64;
            for i in 0..n {
                let mut ui = 0.0_f64;
                for j in 0..m {
                    if col_b[j] > 0.0 {
                        let x_ij = self.res_vals[j] * (b_cand[i * m + j] / col_b[j]);
                        ui += v_mat[i * m + j] * x_ij;
                    }
                }
                obj += budgets[i] * ui.max(1e-300).ln();
            }
            obj
        };

        for it in 1..=self.max_iter {
            iterations = it;
            prices.fill(0.0);
            for i in 0..n {
                for j in 0..m {
                    prices[j] += bids[i * m + j];
                }
            }
            for j in 0..m {
                prices[j] /= self.res_vals[j];
            }

            // KKT bang-per-buck gap: every buyer spends exclusively on max_k (v_{ik} / p_k).
            let mut max_kkt_gap = 0.0_f64;
            let mut l1_diff = 0.0_f64;

            for i in 0..n {
                let mut ui = 0.0_f64;
                let mut best_bpb = 0.0_f64;
                for j in 0..m {
                    let p_j = prices[j].max(1e-300);
                    let bpb = v_mat[i * m + j] / p_j;
                    if bpb > best_bpb {
                        best_bpb = bpb;
                    }
                    let x_ij = bids[i * m + j] / p_j;
                    ui += v_mat[i * m + j] * x_ij;
                }
                // Under optimal bang-per-buck, buyer i would achieve utility B_i * best_bpb!
                let ideal_ui = budgets[i] * best_bpb;
                if ideal_ui > 0.0 {
                    let rel_gap = ((ideal_ui - ui) / ideal_ui).max(0.0);
                    if rel_gap > max_kkt_gap {
                        max_kkt_gap = rel_gap;
                    }
                }
                for j in 0..m {
                    let p_j = prices[j].max(1e-300);
                    let x_ij = bids[i * m + j] / p_j;
                    let nb = if ui > 0.0 {
                        budgets[i] * (v_mat[i * m + j] * x_ij / ui)
                    } else {
                        bids[i * m + j]
                    };
                    l1_diff += (nb - bids[i * m + j]).abs();
                    next_bids[i * m + j] = nb;
                }
            }

            if max_kkt_gap <= self.tol || l1_diff <= self.tol {
                bids.copy_from_slice(&next_bids);
                converged = true;
                break;
            }

            if (it & 1) == 0 {
                let base_obj = eg_objective(&next_bids);
                let mut accepted = false;
                for &power in &[8.0_f64, 2.5_f64] {
                    for i in 0..n {
                        let mut row_s = 0.0_f64;
                        for j in 0..m {
                            let nb = next_bids[i * m + j];
                            let ob = bids[i * m + j];
                            let v = if nb > 1e-300 && ob > 1e-300 {
                                nb * (nb / ob).clamp(0.05, 20.0).powf(power)
                            } else {
                                0.0
                            };
                            extrap_bids[i * m + j] = v;
                            row_s += v;
                        }
                        if row_s > 0.0 && row_s.is_finite() {
                            let scale = budgets[i] / row_s;
                            for j in 0..m {
                                extrap_bids[i * m + j] *= scale;
                            }
                        } else {
                            extrap_bids[i * m..(i + 1) * m]
                                .copy_from_slice(&next_bids[i * m..(i + 1) * m]);
                        }
                    }
                    if eg_objective(&extrap_bids) > base_obj {
                        bids.copy_from_slice(&extrap_bids);
                        accepted = true;
                        break;
                    }
                }
                if !accepted {
                    bids.copy_from_slice(&next_bids);
                }
            } else {
                bids.copy_from_slice(&next_bids);
            }
        }

        // Finalize equilibrium allocations, utilities, Walras's Law, and Weighted Envy-Freeness
        prices.fill(0.0);
        for i in 0..n {
            for j in 0..m {
                prices[j] += bids[i * m + j];
            }
        }
        for j in 0..m {
            prices[j] /= self.res_vals[j];
        }

        let mut x_mat = vec![0.0_f64; n * m];
        let mut utils = vec![0.0_f64; n];
        for i in 0..n {
            for j in 0..m {
                let x_ij = if prices[j] > 0.0 {
                    bids[i * m + j] / prices[j]
                } else {
                    0.0
                };
                x_mat[i * m + j] = x_ij;
                utils[i] += v_mat[i * m + j] * x_ij;
            }
        }

        // KKT certificate at the returned state: the worst buyer's
        // relative bang-per-buck gap (ideal utility at the best
        // v_ij / p_j versus realized utility).
        let mut kkt_gap = 0.0_f64;
        for i in 0..n {
            let mut best_bpb = 0.0_f64;
            for j in 0..m {
                let bpb = v_mat[i * m + j] / prices[j].max(1e-300);
                if bpb > best_bpb {
                    best_bpb = bpb;
                }
            }
            let ideal = budgets[i] * best_bpb;
            if ideal > 0.0 {
                let rel = ((ideal - utils[i]) / ideal).max(0.0);
                if rel > kkt_gap {
                    kkt_gap = rel;
                }
            }
        }

        Ok(self.pack_equilibrium(
            buyers,
            &budgets,
            &prices,
            &x_mat,
            &utils,
            |i, bundle| {
                let mut u = 0.0_f64;
                for j in 0..m {
                    u += v_mat[i * m + j] * bundle[j];
                }
                u
            },
            iterations,
            converged,
            kkt_gap,
        ))
    }

    /// Solve exact Leontief Fisher Market equilibrium ($u_i(x_i) = \min_{j: a_{ij}>0} x_{ij}/a_{ij}$)
    /// via Cover's (1984) monotone dual fixed-point iteration — generalizing Dominant Resource
    /// Fairness (DRF) to unequal budgets with exact shadow prices $p^*$.
    #[allow(clippy::needless_range_loop)]
    pub fn clear_leontief(&self, buyers: &[AgentDemand]) -> Result<MarketEquilibrium, WalrasError> {
        let (budgets, a_mat) = self.parse_demands(buyers)?;
        let n = buyers.len();
        let m = self.res_names.len();

        for j in 0..m {
            let col_sum: f64 = (0..n).map(|i| a_mat[i * m + j]).sum();
            if col_sum <= 0.0 {
                return Err(WalrasError::UnwantedOrZeroEndowmentResource(
                    self.res_names[j].clone(),
                ));
            }
        }

        let total_budget: f64 = budgets.iter().sum();
        // Normalized resource demand shares r_{ij} = a_{ij} / S_j
        let mut r_mat = vec![0.0_f64; n * m];
        for i in 0..n {
            for j in 0..m {
                r_mat[i * m + j] = a_mat[i * m + j] / self.res_vals[j];
            }
        }

        // Dual revenue shares q_j = p_j * S_j on simplex {q >= 0 : sum_j q_j = total_budget}.
        // Minimize strictly convex dual Phi(q) = -sum_i B_i ln(sum_j r_{ij} q_j) via
        // Pairwise Frank-Wolfe with exact 1D safeguarded Newton-bisection line search.
        let mut q_shares = vec![total_budget / (m as f64); m];
        let mut g_grad = vec![0.0_f64; m];
        let mut c_costs = vec![0.0_f64; n];
        let mut converged = false;
        let mut iterations = 0usize;

        for it in 1..=self.max_iter {
            iterations = it;
            g_grad.fill(0.0);
            for i in 0..n {
                let mut ci = 0.0_f64;
                for j in 0..m {
                    ci += r_mat[i * m + j] * q_shares[j];
                }
                c_costs[i] = ci.max(1e-300);
                let u_scale = budgets[i] / c_costs[i];
                for j in 0..m {
                    g_grad[j] += u_scale * r_mat[i * m + j];
                }
            }

            // Exact KKT duality gap on simplex: max_j (demand_j / S_j - 1) = max_j g_j - 1
            let mut j_plus = 0usize;
            let mut g_max = f64::NEG_INFINITY;
            let mut j_minus = 0usize;
            let mut g_min_active = f64::INFINITY;
            for j in 0..m {
                if g_grad[j] > g_max {
                    g_max = g_grad[j];
                    j_plus = j;
                }
                if q_shares[j] > 0.0 && g_grad[j] < g_min_active {
                    g_min_active = g_grad[j];
                    j_minus = j;
                }
            }

            let dual_gap = (g_max - 1.0).max(0.0);
            if dual_gap <= self.tol || j_plus == j_minus || g_max - g_min_active <= self.tol {
                converged = dual_gap <= self.tol.max(1e-12);
                if converged {
                    break;
                }
            }

            let max_delta = q_shares[j_minus];
            if max_delta <= 0.0 {
                break;
            }

            // Check exact drop step at delta = max_delta (sets slack resource price to exact 0.0)
            let mut feasible_at_end = true;
            let mut deriv_end = 0.0_f64;
            for i in 0..n {
                let di = r_mat[i * m + j_plus] - r_mat[i * m + j_minus];
                let denom = c_costs[i] + max_delta * di;
                if denom <= 1e-18 * total_budget {
                    feasible_at_end = false;
                    break;
                }
                deriv_end -= budgets[i] * di / denom;
            }

            if feasible_at_end && deriv_end <= 0.0 {
                q_shares[j_plus] += max_delta;
                q_shares[j_minus] = 0.0;
            } else {
                // Safeguarded Newton-bisection on (0, max_delta)
                let mut lo = 0.0_f64;
                let mut hi = max_delta;
                let mut delta = 0.5 * max_delta;
                for _ in 0..24 {
                    let mut f1 = 0.0_f64;
                    let mut f2 = 0.0_f64;
                    let mut ok = true;
                    for i in 0..n {
                        let di = r_mat[i * m + j_plus] - r_mat[i * m + j_minus];
                        let denom = c_costs[i] + delta * di;
                        if denom <= 0.0 {
                            ok = false;
                            break;
                        }
                        let ratio = di / denom;
                        f1 -= budgets[i] * ratio;
                        f2 += budgets[i] * ratio * ratio;
                    }
                    if !ok {
                        hi = delta;
                        delta = 0.5 * (lo + hi);
                        continue;
                    }
                    if f1.abs() <= 1e-14 * total_budget {
                        break;
                    }
                    if f1 < 0.0 {
                        lo = delta;
                    } else {
                        hi = delta;
                    }
                    if f2 > 0.0 {
                        let cand = delta - f1 / f2;
                        delta = if cand > lo && cand < hi {
                            cand
                        } else {
                            0.5 * (lo + hi)
                        };
                    } else {
                        delta = 0.5 * (lo + hi);
                    }
                }
                q_shares[j_plus] += delta;
                q_shares[j_minus] = (q_shares[j_minus] - delta).max(0.0);
            }
        }

        // Final KKT verification at terminal q_shares; the duality gap
        // max_j g_j - 1 is also the exported equilibrium certificate.
        let mut g_max = 0.0_f64;
        for j in 0..m {
            let mut gj = 0.0_f64;
            for i in 0..n {
                let mut ci = 0.0_f64;
                for k in 0..m {
                    ci += r_mat[i * m + k] * q_shares[k];
                }
                gj += (budgets[i] / ci.max(1e-300)) * r_mat[i * m + j];
            }
            if gj > g_max {
                g_max = gj;
            }
        }
        let kkt_gap = (g_max - 1.0).max(0.0);
        if !converged {
            converged = kkt_gap <= self.tol;
        }

        let prices: Vec<f64> = (0..m).map(|j| q_shares[j] / self.res_vals[j]).collect();
        let mut x_mat = vec![0.0_f64; n * m];
        let mut utils = vec![0.0_f64; n];
        for i in 0..n {
            let mut bundle_cost = 0.0_f64;
            for j in 0..m {
                bundle_cost += a_mat[i * m + j] * prices[j];
            }
            let ui = budgets[i] / bundle_cost.max(1e-300);
            utils[i] = ui;
            for j in 0..m {
                x_mat[i * m + j] = ui * a_mat[i * m + j];
            }
        }

        Ok(self.pack_equilibrium(
            buyers,
            &budgets,
            &prices,
            &x_mat,
            &utils,
            |i, bundle| {
                let mut min_ratio = f64::INFINITY;
                for j in 0..m {
                    let req = a_mat[i * m + j];
                    if req > 0.0 {
                        let r = bundle[j] / req;
                        if r < min_ratio {
                            min_ratio = r;
                        }
                    }
                }
                min_ratio
            },
            iterations,
            converged,
            kkt_gap,
        ))
    }

    /// Solve a CES Fisher Market equilibrium
    /// ($u_i(x) = (\sum_j \alpha_{ij} x_j^{\rho_i})^{1/\rho_i}$, with
    /// $\rho_i = 0$ read as Cobb–Douglas) via proportional response
    /// dynamics: each buyer re-allocates spending in proportion to
    /// $\alpha_{ij} x_{ij}^{\rho_i}$, the marginal-utility-weighted
    /// share, whose fixed point is exactly the KKT point of the CES
    /// Eisenberg–Gale program. The update is damped geometrically
    /// (log-space, eta = 1/2): raw proportional response cycles on
    /// strongly complementary (rho << 0) markets, while the damped
    /// update has the same fixed point and converges on both sides of
    /// rho = 0. The exported `kkt_gap` is the relative
    /// marginal-utility-per-dollar spread at the returned state, the
    /// same certificate family as the linear solver's.
    #[allow(clippy::needless_range_loop)]
    pub fn clear_ces(&self, buyers: &[CesAgentDemand]) -> Result<MarketEquilibrium, WalrasError> {
        // Reuse the linear demand validation by projecting onto AgentDemand.
        let projected: Vec<AgentDemand> = buyers
            .iter()
            .map(|b| AgentDemand {
                id: b.id.clone(),
                budget: b.budget,
                weights: b.weights.clone(),
            })
            .collect();
        let (budgets, a_mat) = self.parse_demands(&projected)?;
        let n = buyers.len();
        let m = self.res_names.len();
        let mut rhos = vec![0.0_f64; n];
        for (i, b) in buyers.iter().enumerate() {
            CesAgentDemand::new(&b.id, b.budget, b.weights.clone(), b.rho)?;
            rhos[i] = b.rho;
        }
        for j in 0..m {
            let col_sum: f64 = (0..n).map(|i| a_mat[i * m + j]).sum();
            if col_sum <= 0.0 {
                return Err(WalrasError::UnwantedOrZeroEndowmentResource(
                    self.res_names[j].clone(),
                ));
            }
        }

        // CES utility of buyer i at allocation row x_row (log-sum-exp stabilized so
        // large supplies or strongly negative rho never overflow/underflow x^rho).
        let ces_u = |i: usize, x_row: &[f64]| -> f64 {
            let rho = rhos[i];
            if rho == 0.0 {
                // Cobb-Douglas limit with normalized weights.
                let tot: f64 = (0..m).map(|j| a_mat[i * m + j]).sum();
                let mut ln_u = 0.0_f64;
                for j in 0..m {
                    let a = a_mat[i * m + j];
                    if a > 0.0 {
                        ln_u += (a / tot) * x_row[j].max(1e-300).ln();
                    }
                }
                ln_u.exp()
            } else {
                let mut max_lp = f64::NEG_INFINITY;
                for j in 0..m {
                    let a = a_mat[i * m + j];
                    if a > 0.0 {
                        let lp = a.ln() + rho * x_row[j].max(1e-300).ln();
                        if lp > max_lp {
                            max_lp = lp;
                        }
                    }
                }
                if !max_lp.is_finite() {
                    return 0.0;
                }
                let mut sum_exp = 0.0_f64;
                for j in 0..m {
                    let a = a_mat[i * m + j];
                    if a > 0.0 {
                        let lp = a.ln() + rho * x_row[j].max(1e-300).ln();
                        sum_exp += (lp - max_lp).exp();
                    }
                }
                ((max_lp + sum_exp.ln()) / rho).exp()
            }
        };

        // KKT gap at a bid state: max of (a) the spending-weighted marginal-
        // utility-per-dollar spread and (b) the worst resource-normalized
        // deviation between `x_ij = b_ij / p_j` and the exact closed-form CES
        // demand `x*_ij(p)` at the induced prices (so near-slack goods with tiny
        // budget share still equilibrate their physical quantities before stopping).
        let gap_at = |bids: &[f64], prices: &[f64]| -> f64 {
            let mut worst = 0.0_f64;
            for i in 0..n {
                let rho = rhos[i];
                let sigma = 1.0 / (1.0 - rho);
                let mut max_lmu = f64::NEG_INFINITY;
                let mut max_ls = f64::NEG_INFINITY;
                for j in 0..m {
                    let a = a_mat[i * m + j];
                    if a <= 0.0 {
                        continue;
                    }
                    let p_j = prices[j].max(1e-300);
                    let x_ij = (bids[i * m + j] / p_j).max(1e-300);
                    let lmu = a.ln() + (rho - 1.0) * x_ij.ln() - p_j.ln();
                    if lmu > max_lmu {
                        max_lmu = lmu;
                    }
                    let ls = sigma * a.ln() + (1.0 - sigma) * p_j.ln();
                    if ls > max_ls {
                        max_ls = ls;
                    }
                }
                if !max_lmu.is_finite() || !max_ls.is_finite() {
                    return 1.0;
                }
                let mut scaled_mean = 0.0_f64;
                let mut sum_s = 0.0_f64;
                let mut s_raw = vec![0.0_f64; m];
                for j in 0..m {
                    let a = a_mat[i * m + j];
                    if a <= 0.0 {
                        continue;
                    }
                    let p_j = prices[j].max(1e-300);
                    let x_ij = (bids[i * m + j] / p_j).max(1e-300);
                    let lmu = a.ln() + (rho - 1.0) * x_ij.ln() - p_j.ln();
                    scaled_mean += (bids[i * m + j] / budgets[i]) * (lmu - max_lmu).exp();
                    let w = (sigma * a.ln() + (1.0 - sigma) * p_j.ln() - max_ls).exp();
                    s_raw[j] = w;
                    sum_s += w;
                }
                let rel = if scaled_mean.is_finite() {
                    (1.0 - scaled_mean).max(0.0)
                } else {
                    1.0
                };
                if rel > worst {
                    worst = rel;
                }
                if sum_s > 0.0 {
                    for j in 0..m {
                        let a = a_mat[i * m + j];
                        if a <= 0.0 {
                            continue;
                        }
                        let p_j = prices[j].max(1e-300);
                        let x_got = bids[i * m + j] / p_j;
                        let x_opt = budgets[i] * (s_raw[j] / sum_s) / p_j;
                        let q_err = (x_got - x_opt).abs() / self.res_vals[j];
                        if !q_err.is_finite() {
                            return 1.0;
                        }
                        if q_err > worst {
                            worst = q_err;
                        }
                    }
                }
            }
            worst
        };

        // Initialize bids proportional to weights.
        let mut bids = vec![0.0_f64; n * m];
        for i in 0..n {
            let row_sum: f64 = a_mat[i * m..(i + 1) * m].iter().sum();
            for j in 0..m {
                bids[i * m + j] = budgets[i] * (a_mat[i * m + j] / row_sum);
            }
        }
        let mut prices = vec![0.0_f64; m];
        let mut converged = false;
        let mut iterations = 0usize;

        for it in 1..=self.max_iter {
            iterations = it;
            prices.fill(0.0);
            for i in 0..n {
                for j in 0..m {
                    prices[j] += bids[i * m + j];
                }
            }
            for j in 0..m {
                prices[j] /= self.res_vals[j];
            }
            if gap_at(&bids, &prices) <= self.tol {
                converged = true;
                break;
            }
            // Damped proportional response:
            // b_ij <- B_i * alpha_ij x_ij^rho / sum_k alpha_ik x_ik^rho,
            // applied geometrically in log-space with spectral step size
            // eta_i = 1 / max(2, 1 - rho_i). At rho >= -1 this is eta = 1/2;
            // for deeper complements (rho < -1, including rho <= -3 where
            // fixed eta = 1/2 exits the unit circle), eta_i = 1 / (1 - rho_i)
            // centers the linearized Jacobian spectrum so every rho < 1 converges.
            let mut next = vec![0.0_f64; n * m];
            for i in 0..n {
                let rho = rhos[i];
                let eta = 1.0 / (1.0 - rho).max(2.0);
                let mut log_w = vec![f64::NEG_INFINITY; m];
                let mut max_lw = f64::NEG_INFINITY;
                for j in 0..m {
                    let a = a_mat[i * m + j];
                    if a > 0.0 {
                        let x_ij = (bids[i * m + j] / prices[j].max(1e-300)).max(1e-300);
                        let lw = a.ln() + rho * x_ij.ln();
                        log_w[j] = lw;
                        if lw > max_lw {
                            max_lw = lw;
                        }
                    }
                }
                let mut raw = vec![0.0_f64; m];
                let mut denom = 0.0_f64;
                if max_lw.is_finite() {
                    for j in 0..m {
                        if log_w[j].is_finite() {
                            let w = (log_w[j] - max_lw).exp();
                            raw[j] = w;
                            denom += w;
                        }
                    }
                }
                if denom > 0.0 {
                    for j in 0..m {
                        let target = budgets[i] * raw[j] / denom;
                        let cur = bids[i * m + j];
                        next[i * m + j] = if cur > 0.0 && target > 0.0 {
                            ((1.0 - eta) * cur.ln() + eta * target.ln()).exp()
                        } else {
                            target
                        };
                    }
                    // Renormalize to the budget (geometric damping does
                    // not preserve the row sum exactly).
                    let row: f64 = next[i * m..(i + 1) * m].iter().sum();
                    if row > 0.0 {
                        for j in 0..m {
                            next[i * m + j] *= budgets[i] / row;
                        }
                    }
                } else {
                    next[i * m..(i + 1) * m].copy_from_slice(&bids[i * m..(i + 1) * m]);
                }
            }
            bids = next;
        }

        // Finalize at the terminal bids.
        prices.fill(0.0);
        for i in 0..n {
            for j in 0..m {
                prices[j] += bids[i * m + j];
            }
        }
        for j in 0..m {
            prices[j] /= self.res_vals[j];
        }
        let kkt_gap = gap_at(&bids, &prices);
        converged = converged || kkt_gap <= self.tol;
        let mut x_mat = vec![0.0_f64; n * m];
        let mut utils = vec![0.0_f64; n];
        for i in 0..n {
            for j in 0..m {
                x_mat[i * m + j] = if prices[j] > 0.0 {
                    bids[i * m + j] / prices[j]
                } else {
                    0.0
                };
            }
            utils[i] = ces_u(i, &x_mat[i * m..(i + 1) * m]);
        }

        Ok(self.pack_equilibrium(
            &projected,
            &budgets,
            &prices,
            &x_mat,
            &utils,
            |i, bundle| ces_u(i, bundle),
            iterations,
            converged,
            kkt_gap,
        ))
    }

    #[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
    fn pack_equilibrium<F>(
        &self,
        buyers: &[AgentDemand],
        budgets: &[f64],
        prices: &[f64],
        x_mat: &[f64],
        utils: &[f64],
        eval_u: F,
        iterations: usize,
        converged: bool,
        kkt_gap: f64,
    ) -> MarketEquilibrium
    where
        F: Fn(usize, &[f64]) -> f64,
    {
        let n = buyers.len();
        let m = self.res_names.len();

        let total_budget: f64 = budgets.iter().sum();
        let mut price_map = BTreeMap::new();
        let mut market_value = 0.0_f64;
        let mut max_excess_demand = 0.0_f64;
        for j in 0..m {
            price_map.insert(self.res_names[j].clone(), prices[j]);
            let rev_j = prices[j] * self.res_vals[j];
            market_value += rev_j;
            let used: f64 = (0..n).map(|i| x_mat[i * m + j]).sum();
            let ex = (used - self.res_vals[j]).max(0.0);
            if rev_j > 1e-9 * total_budget {
                max_excess_demand = max_excess_demand.max((used - self.res_vals[j]).abs());
            } else {
                max_excess_demand = max_excess_demand.max(ex);
            }
        }

        let walras_law_residual = (market_value - total_budget).abs();

        let mut allocations = BTreeMap::new();
        let mut utilities = BTreeMap::new();
        let mut nash_sw = 0.0_f64;
        for i in 0..n {
            let mut row_map = BTreeMap::new();
            for j in 0..m {
                row_map.insert(self.res_names[j].clone(), x_mat[i * m + j]);
            }
            allocations.insert(buyers[i].id.clone(), row_map);
            utilities.insert(buyers[i].id.clone(), utils[i]);
            nash_sw += budgets[i] * utils[i].max(1e-300).ln();
        }

        // Check Weighted Envy-Freeness: (u_i(x_k) / B_k) / (u_i(x_i) / B_i) <= 1 + tol
        let mut max_envy_ratio = 1.0_f64;
        for i in 0..n {
            let own_norm = utils[i] / budgets[i];
            if own_norm <= 0.0 {
                continue;
            }
            for k in 0..n {
                if i == k {
                    continue;
                }
                let other_bundle = &x_mat[k * m..(k + 1) * m];
                let u_ik = eval_u(i, other_bundle);
                let other_norm = u_ik / budgets[k];
                let ratio = other_norm / own_norm;
                if ratio > max_envy_ratio {
                    max_envy_ratio = ratio;
                }
            }
        }
        let envy_free = max_envy_ratio <= 1.0 + 1e-5;

        MarketEquilibrium {
            prices: price_map,
            allocations,
            utilities,
            nash_social_welfare: nash_sw,
            max_excess_demand,
            walras_law_residual,
            envy_free,
            max_envy_ratio,
            iterations,
            converged,
            kkt_gap,
        }
    }

    /// Serialize the market's supplies and solver settings into a `WL01` binary snapshot.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(SNAP_WALRAS);
        write_u64(&mut buf, self.max_iter as u64);
        write_f64(&mut buf, self.tol);
        write_u64(&mut buf, self.supplies.len() as u64);
        for (id, &s) in &self.supplies {
            write_str(&mut buf, id);
            write_f64(&mut buf, s);
        }
        buf
    }

    /// Rebuild a [`FisherMarket`] from a `WL01` binary snapshot produced by [`Self::to_bytes`].
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, WalrasError> {
        let mut cur = 0usize;
        if bytes.len() < 4 || &bytes[0..4] != SNAP_WALRAS {
            return Err(WalrasError::CorruptedSnapshot("invalid magic header"));
        }
        cur += 4;
        let max_iter = usize::try_from(read_u64(bytes, &mut cur)?)
            .map_err(|_| WalrasError::CorruptedSnapshot("max_iter overflow"))?;
        let tol = read_f64(bytes, &mut cur)?;
        let count = usize::try_from(read_u64(bytes, &mut cur)?)
            .map_err(|_| WalrasError::CorruptedSnapshot("resource count overflow"))?;
        if count == 0 || count > 10_000 {
            return Err(WalrasError::CorruptedSnapshot("invalid resource count"));
        }
        if count.saturating_mul(16) > bytes.len().saturating_sub(cur) {
            return Err(WalrasError::CorruptedSnapshot(
                "resource count exceeds remaining bytes",
            ));
        }
        let mut supplies = BTreeMap::new();
        for _ in 0..count {
            let id = read_str(bytes, &mut cur)?;
            let s = read_f64(bytes, &mut cur)?;
            supplies.insert(id, s);
        }
        if cur != bytes.len() {
            return Err(WalrasError::CorruptedSnapshot("trailing bytes"));
        }
        Self::new(supplies, max_iter, tol)
    }
}

/// Solve an Arrow–Debreu Cobb–Douglas multi-endowment exchange economy (`u_i(x_i) = prod_j x_{ij}^{w_{ij}}`)
/// with numeraire normalization $\sum_j p_j S_j = 1.0$, where every agent's budget is endogenously
/// determined by the market value of its initial resource endowments $B_i(p) = \sum_j p_j \omega_{ij}$.
#[allow(clippy::needless_range_loop)]
pub fn clear_arrow_debreu(
    agents: &[ExchangeAgent],
    max_iter: usize,
    tol: f64,
) -> Result<MarketEquilibrium, WalrasError> {
    if agents.is_empty() {
        return Err(WalrasError::EmptyAgents);
    }
    if max_iter == 0 || !tol.is_finite() || tol <= 0.0 || tol >= 1.0 {
        return Err(WalrasError::InvalidSolverParams { max_iter, tol });
    }

    let mut seen_agents = BTreeSet::new();
    let mut all_res_set = BTreeSet::new();
    for ag in agents {
        ExchangeAgent::new(&ag.id, ag.endowments.clone(), ag.preferences.clone())?;
        if !seen_agents.insert(ag.id.clone()) {
            return Err(WalrasError::DuplicateAgentId(ag.id.clone()));
        }
        for r in ag.endowments.keys().chain(ag.preferences.keys()) {
            all_res_set.insert(r.clone());
        }
    }

    let res_names: Vec<String> = all_res_set.into_iter().collect();
    let mut res_idx = BTreeMap::new();
    for (j, r) in res_names.iter().enumerate() {
        res_idx.insert(r.as_str(), j);
    }

    let n = agents.len();
    let m = res_names.len();
    let mut endow = vec![0.0_f64; n * m];
    let mut alpha = vec![0.0_f64; n * m];
    let mut supplies = vec![0.0_f64; m];

    for (i, ag) in agents.iter().enumerate() {
        for (r, &e) in &ag.endowments {
            let j = res_idx[r.as_str()];
            endow[i * m + j] = e;
            supplies[j] += e;
        }
        let pref_sum: f64 = ag.preferences.values().sum();
        for (r, &w) in &ag.preferences {
            let j = res_idx[r.as_str()];
            alpha[i * m + j] = w / pref_sum;
        }
    }

    for j in 0..m {
        let tot_alpha: f64 = (0..n).map(|i| alpha[i * m + j]).sum();
        if supplies[j] <= 0.0 || tot_alpha <= 0.0 {
            return Err(WalrasError::UnwantedOrZeroEndowmentResource(
                res_names[j].clone(),
            ));
        }
    }

    // In Cobb-Douglas Arrow-Debreu exchange, market-clearing expenditure shares v_j = p_j * S_j
    // satisfy the exact Markov chain stationary equation:
    // v_j = sum_i alpha_{ij} * (sum_k (endow_{ik} / S_k) * v_k)!
    // Power iteration / damped tâtonnement converges exponentially to unique normalized v* (sum_j v_j = 1)!
    let mut val_shares = vec![1.0 / (m as f64); m];
    let mut next_shares = vec![0.0_f64; m];
    let mut converged = false;
    let mut iterations = 0usize;
    let mut last_max_delta = f64::INFINITY;

    for it in 1..=max_iter {
        iterations = it;
        next_shares.fill(0.0);
        for i in 0..n {
            let mut wealth_i = 0.0_f64;
            for k in 0..m {
                wealth_i += (endow[i * m + k] / supplies[k]) * val_shares[k];
            }
            for j in 0..m {
                next_shares[j] += alpha[i * m + j] * wealth_i;
            }
        }
        let mut l1 = 0.0_f64;
        last_max_delta = 0.0_f64;
        for j in 0..m {
            let d = (next_shares[j] - val_shares[j]).abs();
            l1 += d;
            if d > last_max_delta {
                last_max_delta = d;
            }
        }
        val_shares.copy_from_slice(&next_shares);
        if l1 <= tol {
            converged = true;
            break;
        }
    }

    let prices: Vec<f64> = (0..m).map(|j| val_shares[j] / supplies[j]).collect();
    let mut budgets = vec![0.0_f64; n];
    let mut x_mat = vec![0.0_f64; n * m];
    let mut utils = vec![0.0_f64; n];

    for i in 0..n {
        let mut bi = 0.0_f64;
        for j in 0..m {
            bi += prices[j] * endow[i * m + j];
        }
        budgets[i] = bi;
        let mut ln_u = 0.0_f64;
        for j in 0..m {
            let a_ij = alpha[i * m + j];
            let x_ij = if a_ij > 0.0 && prices[j] > 0.0 {
                (a_ij * bi) / prices[j]
            } else {
                0.0
            };
            x_mat[i * m + j] = x_ij;
            if a_ij > 0.0 {
                ln_u += a_ij * x_ij.max(1e-300).ln();
            }
        }
        utils[i] = ln_u.exp();
    }

    let mut price_map = BTreeMap::new();
    let mut max_excess = 0.0_f64;
    for j in 0..m {
        price_map.insert(res_names[j].clone(), prices[j]);
        let used: f64 = (0..n).map(|i| x_mat[i * m + j]).sum();
        max_excess = max_excess.max((used - supplies[j]).abs());
    }

    let mut allocations = BTreeMap::new();
    let mut utilities = BTreeMap::new();
    let mut nash_sw = 0.0_f64;
    for i in 0..n {
        let mut row = BTreeMap::new();
        for j in 0..m {
            row.insert(res_names[j].clone(), x_mat[i * m + j]);
        }
        allocations.insert(agents[i].id.clone(), row);
        utilities.insert(agents[i].id.clone(), utils[i]);
        nash_sw += budgets[i] * utils[i].max(1e-300).ln();
    }

    let mut max_envy_ratio = 1.0_f64;
    for i in 0..n {
        let own_norm = utils[i] / budgets[i].max(1e-300);
        for k in 0..n {
            if i == k || budgets[k] <= 0.0 {
                continue;
            }
            let mut ln_uik = 0.0_f64;
            for j in 0..m {
                let a_ij = alpha[i * m + j];
                if a_ij > 0.0 {
                    ln_uik += a_ij * x_mat[k * m + j].max(1e-300).ln();
                }
            }
            let ratio = (ln_uik.exp() / budgets[k]) / own_norm;
            if ratio > max_envy_ratio {
                max_envy_ratio = ratio;
            }
        }
    }

    let market_val: f64 = (0..m).map(|j| prices[j] * supplies[j]).sum();
    let tot_b: f64 = budgets.iter().sum();

    Ok(MarketEquilibrium {
        prices: price_map,
        allocations,
        utilities,
        nash_social_welfare: nash_sw,
        max_excess_demand: max_excess,
        walras_law_residual: (market_val - tot_b).abs(),
        envy_free: max_envy_ratio <= 1.0 + TIE_EPS,
        max_envy_ratio,
        iterations,
        converged,
        kkt_gap: if last_max_delta.is_finite() {
            last_max_delta
        } else {
            0.0
        },
    })
}

#[inline]
fn write_u64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_f64(buf: &mut Vec<u8>, v: f64) {
    buf.extend_from_slice(&v.to_le_bytes());
}

#[inline]
fn write_str(buf: &mut Vec<u8>, s: &str) {
    write_u64(buf, s.len() as u64);
    buf.extend_from_slice(s.as_bytes());
}

#[inline]
fn read_u64(bytes: &[u8], cur: &mut usize) -> Result<u64, WalrasError> {
    if *cur + 8 > bytes.len() {
        return Err(WalrasError::CorruptedSnapshot("unexpected EOF reading u64"));
    }
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[*cur..*cur + 8]);
    *cur += 8;
    Ok(u64::from_le_bytes(arr))
}

#[inline]
fn read_f64(bytes: &[u8], cur: &mut usize) -> Result<f64, WalrasError> {
    if *cur + 8 > bytes.len() {
        return Err(WalrasError::CorruptedSnapshot("unexpected EOF reading f64"));
    }
    let mut arr = [0u8; 8];
    arr.copy_from_slice(&bytes[*cur..*cur + 8]);
    *cur += 8;
    Ok(f64::from_le_bytes(arr))
}

#[inline]
fn read_str(bytes: &[u8], cur: &mut usize) -> Result<String, WalrasError> {
    let len = read_u64(bytes, cur)? as usize;
    if len > 1_000_000 || *cur + len > bytes.len() {
        return Err(WalrasError::CorruptedSnapshot("invalid string length"));
    }
    let s = std::str::from_utf8(&bytes[*cur..*cur + len])
        .map_err(|_| WalrasError::CorruptedSnapshot("invalid UTF-8 string"))?
        .to_owned();
    *cur += len;
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_and_leontief_fisher_walras_law_and_envy_freeness() {
        let supplies = BTreeMap::from([("cpu".into(), 100.0), ("ram".into(), 200.0)]);
        let market = FisherMarket::new(supplies, 800, 1e-10).unwrap();

        // Classic Ghodsi et al. (2011) DRF example: Agent A needs (1 cpu, 4 ram), Agent B needs (3 cpu, 1 ram), equal budgets!
        // Normalized demands: A needs (1% cpu, 2% ram), B needs (3% cpu, 0.5% ram).
        let buyers = vec![
            AgentDemand::new(
                "a",
                50.0,
                BTreeMap::from([("cpu".into(), 1.0), ("ram".into(), 4.0)]),
            )
            .unwrap(),
            AgentDemand::new(
                "b",
                50.0,
                BTreeMap::from([("cpu".into(), 3.0), ("ram".into(), 1.0)]),
            )
            .unwrap(),
        ];

        let lin = market.clear_linear(&buyers).unwrap();
        assert!(lin.converged && lin.envy_free);
        assert!(lin.walras_law_residual < 1e-9);
        assert!(lin.max_excess_demand < 1e-7);

        let leo = market.clear_leontief(&buyers).unwrap();
        assert!(leo.converged && leo.envy_free);
        assert!(leo.walras_law_residual < 1e-9);

        let snap = market.to_bytes();
        assert_eq!(market, FisherMarket::from_bytes(&snap).unwrap());
    }

    #[test]
    fn arrow_debreu_exchange_gains_from_trade() {
        let agents = vec![
            ExchangeAgent::new(
                "team_gpu",
                BTreeMap::from([("gpu".into(), 100.0), ("api".into(), 5.0)]),
                BTreeMap::from([("gpu".into(), 0.3), ("api".into(), 0.7)]),
            )
            .unwrap(),
            ExchangeAgent::new(
                "team_api",
                BTreeMap::from([("gpu".into(), 5.0), ("api".into(), 100.0)]),
                BTreeMap::from([("gpu".into(), 0.7), ("api".into(), 0.3)]),
            )
            .unwrap(),
        ];
        let eq = clear_arrow_debreu(&agents, 500, 1e-12).unwrap();
        assert!(eq.converged && eq.envy_free);
        assert!(eq.max_excess_demand < 1e-10);
        // Each team strictly improves utility over autarky (100^0.3 * 5^0.7 = 12.28 -> 31.5^0.3 * 73.5^0.7 = 57.00255)
        let exact_sym = 31.5_f64.powf(0.3) * 73.5_f64.powf(0.7);
        assert!((eq.utilities["team_gpu"] - exact_sym).abs() < 1e-9);
        assert!((eq.utilities["team_api"] - exact_sym).abs() < 1e-9);
    }
}
