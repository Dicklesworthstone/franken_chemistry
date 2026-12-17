# Three liquids for a timing check at nearly constant acoustic impedance

> Forecast order is asserted for primary, transfer, ternary, secondary, bridge.
> Git history cannot establish that these predictions preceded access to the outcomes.

**13 December 2026 · Research note · [Replay and sources](REPLAY.md)**

Can we vary the time an ultrasound pulse takes through a liquid while changing the acoustic load very little?
The most useful lead is an **untested ternary liquid** between two published binary formulations.
Its target is a third, equally spaced time of flight in three separate, equal-length cells. The binary
endpoints look promising. Similar calculations on a separate ternary study missed the required timing
and impedance combination on 55 of 66 states. Measure this candidate before designing a fixture around it.

## A concrete experiment to try

I selected the following route **after** scoring the original predictions. Use two binary stocks with a
common ester. Retain each stock as an endpoint and form the third liquid from 48.44% fast stock and
51.56% slow stock by mass. This is a formulation hypothesis. No chemical conversion is assumed.

| Cell | DL-ethyl lactate, mass % | 1-butanol, mass % | Ethanol, mass % |
|---|---:|---:|---:|
| Fast stock A | 13.817 | 86.183 | 0 |
| Candidate middle | 26.417 | 41.747 | 31.836 |
| Slow stock B | 38.255 | 0 | 61.745 |

The binary inputs come from [Sánchez et al.](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.07.013.html)
at 298.15 K, 100 kPa and 3 MHz. Derived mass percentages are rounded. [Full calculation](redesign.json)
includes the unrounded fractions. Among 1,815 distinct-system pairs excluding methanol, two met both
endpoint requirements even after varying the measured quantities by their reported expanded uncertainties.
I favored the pair with three ingredients and the smaller worst impedance mismatch.

- The reported endpoint properties imply a **49.31 m/s speed gap**, **0.178% impedance mismatch** and
  **0.333 µs** one-way delay contrast through 10 mm. The conservative stress check gives at least
  48.23 m/s and at most 0.303% mismatch. Time of flight and impedance are derived from density and speed.
- Treating the binary stocks as the two components, three mixing rules estimate **848.77 kg/m³** and
  **1,216.73–1,217.23 m/s** for the middle. The predicted midpoint timing offset stays below 0.002 µs
  across 48 model and endpoint-uncertainty corner cases. Those cases omit model error.
- Using only the three pure liquids gives 1,201.28–1,215.51 m/s. The Wood calculation misses both
  targets. Agreement among the stock models is sensitive to which observations we give them.

**Decisive test.** Have an independent lab measure all three cells at the stated temperature, pressure and
frequency, with independently prepared replicates and randomized cell identities. Establish a single phase
and record composition drift, attenuation, density, sound speed, actual path lengths and uncertainties.
Require fast minus slow speed ≥40 m/s, three-cell impedance span ≤1%, and middle one-way delay within
0.020 µs of the endpoint mean through 10 mm. If the published endpoints reproduce, that last criterion
requires about **1,214.02–1,219.95 m/s** in the middle. Recompute the target from the actual controls.
Uncertainty spanning a limit leaves the result undecided. Compare a direct three-component preparation
at the same composition to test for preparation history. The model predicts identical equilibrium behavior.
No storage life, handling assessment, compatibility or assembled-device performance has been established.

There is related work on [liquids with matched optical indices and different ultrasound speeds](https://patents.google.com/patent/EP2057623A2/en)
and [reference materials with different sound speeds](https://pmc.ncbi.nlm.nih.gov/articles/PMC3384730/).
The limited search did not establish prior use or novelty of this specific three-cell set. The ingredients
and the two binary systems are known. No new molecule, synthetic reaction, patent claim or calibration
standard follows from the calculation.

## What actually predicted the measurements?

Three local freezes covered **1,556 scalar targets at 548 interior states in nine publications**.
A target is one property at one state, counted once regardless of how many models ran. Some source
series conflict or duplicate one another. These counts describe the scoring workload. They overstate
the number of independent observations. All model outputs are **Estimated**, with no grants.
The calculation uses the project's Python research models. It does not run the Rust substrate.

### 1. Six papers, 337 binary states, 1,011 targets

[Protocol](protocol.md) · [Frozen predictions](isolated/predictions.json) · [Secondary choices](isolated/secondary.json) ·
[All scores](scores.json) · [Source conflicts](audit.json)

At the reported composition, use pure density, sodium D-line refractive index and sound speed from the
same study. No mixture results or fitted interaction coefficients enter the forecast. MAE is mean absolute
error. The equal-paper column gives each publication one vote. Within counts use 5 kg/m³, 0.001 and
15 m/s, respectively. These are exploratory tolerances.

| Property | Rule | Pooled MAE | Equal-paper MAE | Within / 337 |
|---|---|---:|---:|---:|
| Density, kg/m³ | Additive volume | 7.942 | 10.359 | 275 |
| | Mass mean | 12.835 | 11.937 | 158 |
| | Mole mean | 22.005 | 20.421 | 107 |
| Index | Lorentz–Lorenz | 0.002786 | 0.002219 | 138 |
| | Volume mean | 0.002143 | 0.001963 | 164 |
| | Mole mean | 0.009026 | 0.006899 | 45 |
| Speed, m/s | Wood | 31.135 | 16.902 | 165 |
| | Nomoto | 6.103 | 6.874 | 307 |
| | Volume mean | 6.011 | 7.018 | 309 |
| | Mole mean | 17.497 | 14.093 | 195 |

Only additive density beat both arithmetic controls on both metrics. Wood underestimated speeds by
27.72 m/s on average. Nomoto beat the volume mean when papers received equal weight and lost on pooled rows.

**Two apparent hits disappear on inspection.** To pass, the absolute index gap had to be ≤0.001 and
the signed speed gap ≥30 m/s at 298.15 K, or ≥10 m/s at every temperature in the repeated study.

| Locked choice | Observed absolute index gap | Observed speed gap, m/s | Assessment |
|---|---:|---:|---|
| Primary single temperature | 0.00062 | 35.51 | Source identity conflict |
| Secondary larger predicted margin | 0.00030 | 34.69 | Same conflict |
| Secondary shared ingredient | 0.00131 | 33.00 | Optical miss, disputed series |
| Primary across four temperatures | 0.002–0.004 | −0.40 to 2.20 | Both targets missed at all four |

The [2004 paper](https://doi.org/10.1021/je030218b) identifies ethanol with 2-methyl-1-propanol.
[Archive](https://trc.nist.gov/ThermoML/10.1021/je030218b.html) JSON blocks 22–24 assign ethyl acetate.
Both apparent hits depend on that identity. Separately, [methyl acetate with ethyl lactate](https://trc.nist.gov/ThermoML/10.1021/je060052p.html)
and [1-propanol with ethyl lactate](https://trc.nist.gov/ThermoML/10.1021/je900481e.html) have identical
triples at all 19 matching lactate fractions. The cause is unresolved. No relabeling or source substitution.
Removing all three suspect series **only as a post-reveal sensitivity check** leaves 280 states. Additive
density MAE falls to 2.157 kg/m³. Wood MAE rises to 35.46 m/s. Source conflicts explain only some failures.

### 2. Two fresh papers, 145 binary states, 347 targets

[Protocol](transfer.md) · [Frozen predictions](isolated/transfer_predictions.json) ·
[Original four-component proposal](isolated/bridge.json) · [Scores](transfer_scores.json)

All 50 binary edge checks agreed with pure controls within summed uncertainty widths.
No new complete repeated curve was detected. Different systems favor different models.

- **88 lactate mixtures.** Additive density MAE was 2.21 kg/m³, with 76/88 inside tolerance.
  Volume-mean speed MAE was 5.48 m/s, with 83/88 inside. In the previously disputed ethyl lactate
  plus 1-propanol system, a different team gave 11/11 within both limits, with MAEs 0.95 kg/m³ and
  0.52 m/s. The locked two-stock pick cleared 40 m/s with 49.96 m/s, but its impedance mismatch was
  **1.072%** against 1%. Its proposed four-component midpoint cannot rescue that endpoint miss.
- **57 [ether mixtures](https://trc.nist.gov/ThermoML/10.1021/je900274n.html).** The optical pick
  paired MTBE and diisopropyl ether solutions in 1-propanol. Measured differences of 0.00035 and
  36 m/s met the point targets. The index uncertainty widths sum to 0.00127, larger than the
  entire allowance. No robust pass. Mole means had the lowest MAE on all three quantities here.

### 3. Can we predict a new liquid from measured stocks?

[Protocol](ternary.md) · [Frozen predictions](isolated/ternary_predictions.json) ·
[Scores](ternary_scores.json) · [Post-reveal timing check](timing.json)

[Arce et al.](https://trc.nist.gov/ThermoML/10.1016/j.tca.2005.04.030.html) measured homogeneous
water, alcohol and ether mixtures. Compare a pure-only calculation with one treating the corresponding
measured ether/alcohol binary as a stock and adding water. The nearest binary was within 0.000074
in normalized ether mole fraction. No ternary values or repeated binary edges entered the predictions.
The benchmark samples the homogeneous region. It cannot establish whether a new composition stays there.

| Inputs | Density MAE, kg/m³ | Index MAE | Speed MAE, m/s | All three within limits |
|---|---:|---:|---:|---:|
| Pure ingredients | 9.17 | 0.003929 | 24.91 | 1/66 |
| Measured stock and water | 6.75 | 0.002871 | 23.79 | 19/66 |

All three average errors improved separately for both alcohols. Speed barely improved. In an additional
diagnostic, only 11/66 stock-based volume predictions got both the inferred 10 mm travel time within
0.020 µs and the predicted impedance within 1% of the observation-derived values. This compares
individual forecasts against observations. It does not test a three-cell set. The proposed lactate
formulation remains an experiment worth trying, with a narrow margin for model error.

## Independent replication

A separate agent recomputed the "Estimates and scoring" test from the frozen protocol and the six source
documents, without the original programs or these results (FW-61.05, 17 December 2026). All 363 compared
values agree for density, index and sound speed: counts, errors and within-tolerance counts by paper, pooled
and as the equal-paper mean, and the three verdicts. [Replication and comparison](replication/README.md)
