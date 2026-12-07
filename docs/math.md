# walras: Mathematical Specification

> Looking for the plain-English overview? See [../README.md](../README.md) or [how-it-works.md](./how-it-works.md).

1. **Eisenberg-Gale Convex Program (Linear, Leontief DRF & CES Fisher Markets):**
   Given resource supplies $S_j > 0$ and buyer budgets $B_i > 0$, competitive Fisher equilibrium maximizes budget-weighted Nash Social Welfare:
   $$\max_{x \ge 0} \sum_{i=1}^n B_i \ln u_i(x_i) \quad \text{s.t.} \quad \sum_{i=1}^n x_{ij} \le S_j \;\;\forall j$$
   - **Linear (`clear_linear`):** $u_i(x_i) = \sum_j v_{ij} x_{ij}$, solved via Zhang (2011) proportional response $b_{ij}^{(t+1)} = B_i \frac{v_{ij} x_{ij}^{(t)}}{u_i(x_i^{(t)})}$.
   - **Leontief / Weighted DRF (`clear_leontief`):** $u_i(x_i) = \min_{j : a_{ij} > 0} \frac{x_{ij}}{a_{ij}}$, solved via Pairwise Frank-Wolfe with exact line search and away/drop steps on the dual price simplex ($p_j = 0$ on non-bottleneck slack resources).
   - **CES (`clear_ces`):** $u_i(x_i) = \big(\sum_j \alpha_{ij} x_{ij}^{\rho_i}\big)^{1/\rho_i}$ for $\rho_i < 1$ (with the $\rho_i \to 0$ limit reducing smoothly to Cobb-Douglas), solved via geometrically damped proportional response so strongly complementary regimes ($\rho_i \le -1$) converge cleanly without period-2 oscillation.
2. **Arrow-Debreu Cobb-Douglas Exchange (`clear_arrow_debreu`):**
   Each agent $i$ brings initial endowment $\omega_{ij} \ge 0$ ($S_j = \sum_i \omega_{ij} > 0$) and preference shares $\alpha_{ij}$ ($\sum_j \alpha_{ij} = 1$). Equilibrium prices satisfy the spending-power fixed point $p = M^T p$ normalized to $\sum_j p_j S_j = 1$, yielding $x_{ij}^* = \alpha_{ij} \frac{\sum_k p_k \omega_{ik}}{p_j}$.
3. **Walras's Law, Weighted Envy-Freeness (`CEEIF`) & `kkt_gap`:**
   Every equilibrium verifies $|\sum_j p_j S_j - \sum_i B_i|$ (`walras_law_residual`), budget-normalized envy ratios $\max_{i \ne k} \frac{u_i(x_k \cdot B_i / B_k)}{u_i(x_i)} \le 1 + \epsilon$ (`envy_free`), and a relative KKT / duality optimality certificate `kkt_gap` (`0.0` at exact optimum).

---
