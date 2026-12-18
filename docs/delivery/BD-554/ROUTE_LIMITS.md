# Independent control solutions

Run `python3 -IB -Werror route_limits.py --example` and `python3 -IB -Werror test_route_limits.py`.
The four calculations are deterministic. The finite bath is exactly enumerated. No trajectory
blocks, empirical fitted parameters, data admissions or random seeds are involved.

| Control | Independent comparison | Stopping rule |
|---|---|---|
| [Transfer](ROUTE_EXCHANGE.md) | Three-site oscillator at 0, ±1 with curvature 2 or 4 in thermal units. Compare partition ratio (1+2/e)/(1+2/e²) with both integration and exchange. Separately integrate the continuous Gaussian ratio √2. Include log(6/5) and the −0.23 composition term once. | 10⁻⁷ J/mol, reject insufficient overlap |
| [Contrast](ROUTE_COVARIANCE.md) | Generate rotated intensities by adding independent fluctuations along (1,1) and (1,−1) with variances 0.10 and 0.04. | Exact inverse, reject singular covariance and wrong basis |
| [Substitution](ROUTE_ASSOCIATION.md) | Partition ratios 3/2 and 5/4 survive the double difference. Both controls fit. | 10⁻⁷ J/mol and no unique mechanism without orientational evidence |
| [Heat](ROUTE_TRANSPORT.md) | Integrate lagged heat directly over 16,384 midpoint panels. At 4 mm the two assumed diffusivities give 42.301 and 91.939 J by 60 s. | Analytic difference below 10⁻⁶ J. Error must fall across 8, 16 and 32 cells and reach below 0.05 J. |

Seven negative tests remove one guard at a time inside the test process. They cover poor sampling,
singularity, basis, mobility, resolution, step budget and relabeling simulations as observations.
An eighth injects a spurious unique winner. Each must break the corresponding assertion.
The command reports hashes, tolerances, residuals and reasons for refusal. The real simulator
and independent contrasts remain unavailable. `--real` returns a typed refusal and exits 2.
