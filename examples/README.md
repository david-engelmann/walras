# walras examples

Each Python example runs against the bindings built as in the README's [Python install](../README.md#python-build-from-a-clone). Run one with `python examples/<name>.py`.

| Example | What it shows |
| :--- | :--- |
| [quickstart.py](./quickstart.py) | Linear Fisher clearing, Leontief DRF utilities, and two-team Arrow-Debreu exchange |
| [ces_and_kkt.py](./ces_and_kkt.py) | Sweeping `clear_ces` from substitutes (`rho = +0.5`) through Cobb-Douglas (`rho = 0.0`) to deep complements (`rho = -4.0`), comparing against `clear_linear` and `clear_leontief`, inspecting `kkt_gap` under a 1-iteration cap, and round-tripping a `WL01` snapshot |
| [../crates/walras/examples/quickstart.rs](../crates/walras/examples/quickstart.rs) | Rust quickstart shown in the README |
| [../crates/walras/examples/ces_and_kkt.rs](../crates/walras/examples/ces_and_kkt.rs) | Rust equivalent of `ces_and_kkt.py` (`cargo run -q -p walras --example ces_and_kkt`) |

[docs/how-it-works.md](../docs/how-it-works.md) works the quickstart Linear, Leontief, and Arrow-Debreu equilibria by hand.

## CES elasticity sweep and KKT certificates

```sh
python examples/ces_and_kkt.py
```

Output:

```text
linear       p_tok=0.0714 p_gpu=0.2857 u=(3360.00, 560.00) iter= 36 kkt_gap=3.91e-12
ces rho=+0.5 p_tok=0.0682 p_gpu=0.3178 u=(14260.09, 2600.41) iter= 80 kkt_gap=8.29e-12
ces rho=+0.0 p_tok=0.0560 p_gpu=0.4400 u=(430.12, 83.24) iter=  1 kkt_gap=0.00e+00
ces rho=-1.0 p_tok=0.0152 p_gpu=0.8483 u=(44.03, 10.36) iter= 35 kkt_gap=9.49e-12
ces rho=-4.0 p_tok=0.0000 p_gpu=0.9998 u=(60.00, 28.28) iter=116 kkt_gap=9.29e-12
leontief     p_tok=0.0000 p_gpu=1.0000 u=(60.00, 10.00) iter=  2 kkt_gap=0.00e+00
capped(1)    converged=False kkt_gap=0.4107
snapshot     header=WL01 len=73 prices_match=True
```

As `rho` decreases from `+0.5` (substitutes) through `0.0` (Cobb-Douglas, reached in one proportional-response step) toward `-4.0` (strong complements), the scarce `gpu_sec` resource absorbs nearly all `100` units of budget (`p_gpu = 0.9998`) and `p_tok` falls toward Leontief's `0.0000`. When `max_iter` is capped at `1`, `converged` is `False` and `kkt_gap` is `0.4107` instead of silently passing.
