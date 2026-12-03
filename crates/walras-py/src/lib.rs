#![warn(missing_docs)]
//! Python bindings for the `walras` general-equilibrium solver.

use std::collections::BTreeMap;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyTuple};

use ::walras as core;

fn to_py_err(err: core::WalrasError) -> PyErr {
    PyValueError::new_err(err.to_string())
}

/// Buyer budget and resource valuation or Leontief recipe weights for `FisherMarket`.
#[pyclass(module = "walras._walras", frozen, from_py_object)]
#[derive(Clone)]
pub struct AgentDemand {
    pub(crate) inner: core::AgentDemand,
}

#[pymethods]
impl AgentDemand {
    #[new]
    fn new(id: String, budget: f64, weights: BTreeMap<String, f64>) -> PyResult<Self> {
        let inner = core::AgentDemand::new(id, budget, weights).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn id(&self) -> &str {
        &self.inner.id
    }

    #[getter]
    fn budget(&self) -> f64 {
        self.inner.budget
    }

    #[getter]
    fn weights(&self) -> BTreeMap<String, f64> {
        self.inner.weights.clone()
    }

    fn __repr__(&self) -> String {
        format!(
            "AgentDemand(id={:?}, budget={})",
            self.inner.id, self.inner.budget
        )
    }
}

/// Buyer budget, resource weights, and substitution exponent `rho < 1` for `FisherMarket.clear_ces`.
#[pyclass(module = "walras._walras", frozen, from_py_object)]
#[derive(Clone)]
pub struct CesAgentDemand {
    pub(crate) inner: core::CesAgentDemand,
}

#[pymethods]
impl CesAgentDemand {
    #[new]
    fn new(id: String, budget: f64, weights: BTreeMap<String, f64>, rho: f64) -> PyResult<Self> {
        let inner = core::CesAgentDemand::new(id, budget, weights, rho).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn id(&self) -> &str {
        &self.inner.id
    }

    #[getter]
    fn budget(&self) -> f64 {
        self.inner.budget
    }

    #[getter]
    fn weights(&self) -> BTreeMap<String, f64> {
        self.inner.weights.clone()
    }

    #[getter]
    fn rho(&self) -> f64 {
        self.inner.rho
    }

    fn __repr__(&self) -> String {
        format!(
            "CesAgentDemand(id={:?}, budget={}, rho={})",
            self.inner.id, self.inner.budget, self.inner.rho
        )
    }
}

/// Endowment and Cobb-Douglas preference profile for `clear_arrow_debreu`.
#[pyclass(module = "walras._walras", frozen, from_py_object)]
#[derive(Clone)]
pub struct ExchangeAgent {
    pub(crate) inner: core::ExchangeAgent,
}

#[pymethods]
impl ExchangeAgent {
    #[new]
    fn new(
        id: String,
        endowments: BTreeMap<String, f64>,
        preferences: BTreeMap<String, f64>,
    ) -> PyResult<Self> {
        let inner = core::ExchangeAgent::new(id, endowments, preferences).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    #[getter]
    fn id(&self) -> &str {
        &self.inner.id
    }

    #[getter]
    fn endowments(&self) -> BTreeMap<String, f64> {
        self.inner.endowments.clone()
    }

    #[getter]
    fn preferences(&self) -> BTreeMap<String, f64> {
        self.inner.preferences.clone()
    }

    fn __repr__(&self) -> String {
        format!("ExchangeAgent(id={:?})", self.inner.id)
    }
}

/// Returned prices, allocations, utilities, envy checks, and `kkt_gap` equilibrium certificate.
#[pyclass(module = "walras._walras", frozen, from_py_object)]
#[derive(Clone)]
pub struct MarketEquilibrium {
    inner: core::MarketEquilibrium,
}

#[pymethods]
impl MarketEquilibrium {
    #[getter]
    fn prices(&self) -> BTreeMap<String, f64> {
        self.inner.prices.clone()
    }

    #[getter]
    fn allocations(&self) -> BTreeMap<String, BTreeMap<String, f64>> {
        self.inner.allocations.clone()
    }

    #[getter]
    fn utilities(&self) -> BTreeMap<String, f64> {
        self.inner.utilities.clone()
    }

    #[getter]
    fn nash_social_welfare(&self) -> f64 {
        self.inner.nash_social_welfare
    }

    #[getter]
    fn max_excess_demand(&self) -> f64 {
        self.inner.max_excess_demand
    }

    #[getter]
    fn walras_law_residual(&self) -> f64 {
        self.inner.walras_law_residual
    }

    #[getter]
    fn envy_free(&self) -> bool {
        self.inner.envy_free
    }

    #[getter]
    fn max_envy_ratio(&self) -> f64 {
        self.inner.max_envy_ratio
    }

    #[getter]
    fn iterations(&self) -> usize {
        self.inner.iterations
    }

    #[getter]
    fn converged(&self) -> bool {
        self.inner.converged
    }

    #[getter]
    fn kkt_gap(&self) -> f64 {
        self.inner.kkt_gap
    }

    fn __repr__(&self) -> String {
        format!(
            "MarketEquilibrium(converged={}, envy_free={}, iterations={}, nash_sw={:.4})",
            self.inner.converged,
            self.inner.envy_free,
            self.inner.iterations,
            self.inner.nash_social_welfare
        )
    }
}

/// Multi-resource Fisher market solver for linear, Leontief DRF, and CES utilities.
#[pyclass(module = "walras._walras", frozen, from_py_object)]
#[derive(Clone)]
pub struct FisherMarket {
    inner: core::FisherMarket,
}

#[pymethods]
impl FisherMarket {
    #[new]
    #[pyo3(signature = (supplies, max_iter=1000, tol=1e-10))]
    fn new(supplies: BTreeMap<String, f64>, max_iter: usize, tol: f64) -> PyResult<Self> {
        let inner = core::FisherMarket::new(supplies, max_iter, tol).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn clear_linear(
        &self,
        py: Python<'_>,
        buyers: Vec<AgentDemand>,
    ) -> PyResult<MarketEquilibrium> {
        let core_buyers: Vec<core::AgentDemand> = buyers.into_iter().map(|b| b.inner).collect();
        let inner = py
            .detach(|| self.inner.clear_linear(&core_buyers))
            .map_err(to_py_err)?;
        Ok(MarketEquilibrium { inner })
    }

    fn clear_leontief(
        &self,
        py: Python<'_>,
        buyers: Vec<AgentDemand>,
    ) -> PyResult<MarketEquilibrium> {
        let core_buyers: Vec<core::AgentDemand> = buyers.into_iter().map(|b| b.inner).collect();
        let inner = py
            .detach(|| self.inner.clear_leontief(&core_buyers))
            .map_err(to_py_err)?;
        Ok(MarketEquilibrium { inner })
    }

    fn clear_ces(
        &self,
        py: Python<'_>,
        buyers: Vec<CesAgentDemand>,
    ) -> PyResult<MarketEquilibrium> {
        let core_buyers: Vec<core::CesAgentDemand> = buyers.into_iter().map(|b| b.inner).collect();
        let inner = py
            .detach(|| self.inner.clear_ces(&core_buyers))
            .map_err(to_py_err)?;
        Ok(MarketEquilibrium { inner })
    }

    fn to_bytes<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, &self.inner.to_bytes())
    }

    #[staticmethod]
    fn from_bytes(bytes: &[u8]) -> PyResult<Self> {
        let inner = core::FisherMarket::from_bytes(bytes).map_err(to_py_err)?;
        Ok(Self { inner })
    }

    fn __reduce__<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<(Bound<'py, PyAny>, Bound<'py, PyTuple>)> {
        let cls = py.get_type::<Self>();
        let from_bytes = cls.getattr("from_bytes")?;
        let payload = PyBytes::new(py, &self.inner.to_bytes());
        Ok((from_bytes, PyTuple::new(py, [payload.into_any()])?))
    }

    fn __repr__(&self) -> String {
        "FisherMarket(...)".to_owned()
    }
}

#[pyfunction]
#[pyo3(signature = (agents, max_iter=600, tol=1e-12))]
fn clear_arrow_debreu(
    py: Python<'_>,
    agents: Vec<ExchangeAgent>,
    max_iter: usize,
    tol: f64,
) -> PyResult<MarketEquilibrium> {
    let core_agents: Vec<core::ExchangeAgent> = agents.into_iter().map(|a| a.inner).collect();
    let inner = py
        .detach(|| core::clear_arrow_debreu(&core_agents, max_iter, tol))
        .map_err(to_py_err)?;
    Ok(MarketEquilibrium { inner })
}

#[pymodule]
fn _walras(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<AgentDemand>()?;
    m.add_class::<CesAgentDemand>()?;
    m.add_class::<ExchangeAgent>()?;
    m.add_class::<MarketEquilibrium>()?;
    m.add_class::<FisherMarket>()?;
    m.add_function(wrap_pyfunction!(clear_arrow_debreu, m)?)?;
    Ok(())
}
