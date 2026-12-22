# FW-78.06 · Which measurements would change the decision?

These are **Estimated** values under assumed priors and measurement errors. No evidence is admitted and
no grant is issued. Compare leads only within a decision. A coating decision point has no conversion to
heat absorbed by a foam.

The expected value of perfect information (EVPI) is the gain from knowing the inputs exactly. The expected
value of sample information (EVSI) is the gain from a noisy measurement. Both use the best action before
measuring as the baseline and exclude measurement costs.

## J-A-cooling-foam (kJ/m²)

Start with serrano-2021 for the cooling foam. The order holds across the sampled seeds.
Keep the reference foam or choose a rival. Value the rival by its extra heat absorption after
30 minutes relative to the 25.69 °C, 103.4 J/g reference, minus 5 kJ/m² if overnight recharge
at 2 K supercooling falls below 90%.
The stake is the largest absolute margin in the primary sample. Vevere is a cryogenic stress test
and cannot validate cooling performance.

The melting point has a normal prior with mean 26.19 °C and SD 2 K. Keep only the common model
range of 22 to 30 °C, where freezing is between 20 and 28 °C. Independently draw fusion heat from
a normal distribution with mean 113.4 J/g and SD 25 J/g, then clip to 50 to 250 J/g.
To obtain 10,000 supported states, the primary run rejected 483 other draws.
The nominal heat margin was within the empirical numerical allowance for 193
states and the recharge fraction was within its allowance of the threshold for 33.
Utilities use the nominal surfaces. These counts mark sensitivity to numerical error.

Primary prior seed 20261323. Subsequent seeds increment by one.

| Rank | Lead | Stake | EVPI (% stake) | EVSI (% stake) | Assumed measurement and transfer error |
|---:|---|---:|---:|---:|---|
| 1 | serrano-2021 | 14.4 | 0.76 (5.3%) | 0.51 (3.5%) | Rigid foam at ambient temperature. SD 1.1 K and 13 J/g. |
| 2 | vevere-2025 | 14.4 | 0.76 (5.3%) | 0.047 (0.33%) | Cryogenic insulation, outside the intended use. SD 15 K and 60 J/g. |

## J-B-network-gate (decision points)

Palle is the sole coating lead. Hold for an assay (0), or advance (+1 if DMA Tg ≥ 295 K and soluble
fraction ≤ 0.10, −1 otherwise). This proxy cannot establish tack or service life. Independent
normal priors give Tg a mean of 290 K and SD 22 K, and soluble fraction a mean of 0.11 and SD 0.07
with draws clipped to 0 to 0.6. The stake is one decision point.
The analytic probability of meeting both thresholds is 0.18176. That is also the
perfect-information value because the best action before measuring is to hold.

Primary prior seed 20261423. Subsequent seeds increment by one.

| Rank | Lead | Stake | EVPI (% stake) | EVSI (% stake) | Assumed measurement and transfer error |
|---:|---|---:|---:|---:|---|
| 1 | palle-2023 | 1 | 0.18 (18%) | 0.052 (5.2%) | Wood-based film to 2K coating (GAP-PALLE-04). SD 14 K and 0.05 soluble fraction. |

## Sensitivity to sampling and reading resolution

Both calculations use the same 10,000 prior states per decision in each run. We sampled 5 independent prior sets.
The ranges below are the minimum and maximum over seeds. They describe simulation variability only.
The last column gives the largest EVSI gain from refining 32 to 64 bins per measurement.

| Decision | Lead | EVPI range | EVSI range | Largest gain |
|---|---|---:|---:|---:|
| J-A-cooling-foam | serrano-2021 | 0.759 to 0.777 | 0.509 to 0.526 | 0.00097 |
| J-A-cooling-foam | vevere-2025 | 0.759 to 0.777 | 0.0473 to 0.0542 | 0.00031 |
| J-B-network-gate | palle-2023 | 0.177 to 0.185 | 0.0477 to 0.0535 | 7.2e-05 |

EVSI is evaluated when EVPI exceeds 1% of the sampled stake. Each reading has independent Gaussian
error conditional on the state. The standard deviations above are planning assumptions. They include
uncertainty in transferring a laboratory result to this decision. For each state, integrate the
likelihood over every bin including the tails, then choose the best action within each bin. The cuts are
quantiles of a normal distribution with the predicted reading's mean and variance. Binning gives
a lower bound on the value of an unrounded observation for that empirical prior. The spread over seeds
does not cover misspecified priors, transfer errors or model defects.

## Inputs and replay

Run `python3 -IB docs/delivery/FW-78/voi.py --check` from the repository root to repeat the calculation.
The [run log](voi_log.jsonl) records the accepted and rejected counts and both resolutions for each seed.
Replay checks every lead against one run and revision. It works from a source export with `b3sum`.
Use Python 3.12 or later for faster replay. Python 3.11 splits the products to retain precision.
The input digests identify the files used. The revision records the base checkout at generation time.

- [Refined slab grid](../FW-77/touch_grid.json) b3:7c72c746a616f0195f593a28522cc2af037e31d853907ead1a83af09b80e135d
- [Foam scenario](../FW-73/scenario.toml) b3:e42d861f436ed9c579efc79512bcb620bbd10cb1165ff080dc3a3fcc76d04fa8
- [Lead inventory](inventory.toml) b3:a48dfc397e20dfcb246d409c7743c43667b053252ee43ba842936894eb76d84e
- [Estimator](voi.py) b3:c1176137d1c6ef1c57006bb9436d625a0aae01ca0a266c8b37ef836793032fd1
