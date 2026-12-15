# Which thermal memory experiments are worth running?

> Forecast order is asserted for short, heat.
> Git history cannot establish that these predictions preceded access to the outcomes.

**14 December 2026 · Estimated · No validation or operation grant**

[Offline trial planner](design.html) · [All scores and scenarios](challenge.json) · [Reproduce](#reproduce)
· [Earlier tests](RESULTS.md) · [Original design](../RESULTS.md)
· [Follow-up melting predictions with the same fusion heats](CRYSTAL.md)
· [Follow-up with crystal competition during finite contact](CONTACT.md)

**Test the split that brings both cell means into range together against a pure-component split.**
At simultaneous entry both means have zero clearance. Assay both cells and check recovery on
known blends near each boundary. A partially mixed specimen can give the same optical signal as one
inside the target window. For short-chain predictions, measuring both pure melting points bought more
accuracy than measuring both heats. Keep the new pressure rule optional pending independent testing.

## Change the relative loads

Keep both premix concentrations and the total mass. Vary the amount of each premix. This changes
the total acid inventory and therefore the formulation. Each row needs its own directly pooled control.
Only the original row has the archived [Rust formulation report](split-report.json).
Numbers below use gram commands rounded to milligrams, with acid first and alcohol second.

| Proposed 100 g split | A (g) | B (g) | Acid in pool | Interpolated gap | Required rate at 60 s | With 20 s lost |
|---|---|---|---:|---:|---:|---:|
| Original | 3.796 / 45.651 | 40.201 / 10.352 | 43.997% | 7.58 K | 0.9553 g/s | 1.4330 g/s |
| Centered pool | 4.390 / 52.797 | 34.046 / 8.767 | 38.436% | 9.81 K | 0.6130 g/s | 0.9195 g/s |
| Simultaneous entry | 4.579 / 55.064 | 32.093 / 8.264 | 36.672% | 8.93 K | 0.5488 g/s | 0.8231 g/s |

Rates are rounded **boundaries**. Require strict entry and compute with full precision. A 60 s
event with 20 s lost to opening or melting leaves 40 s of liquid contact. At 1 g/s the original
split then fails while both alternatives pass under the fixed-mass exchange model. Final compositions
identify only rate times liquid contact duration. Delayed melting in one cell, flow with unequal
mass transfer, residues, spatial gradients and hardware reliability need independent checks.

For low and high initial acid fractions a and b straddling (L,U), the common progress needed to enter
is the larger of (L−a)/(p−a) and (b−U)/(b−p), where p is pooled acid fraction. Equalize the two
by loading fraction (L−a)/[(L−a)+(b−U)] of the high premix. This minimizes the required progress.
Changing cell masses also changes the exchange time constant. The centered alternative maximizes
margin after complete mixing. Neither objective establishes the best geometry.

All three met the nominal [original interpolation rules](../protocol.md) on the exposed
[2014 phase diagram](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.html).
The rebalanced pool cleared at an interpolated 27.35 °C. The largest discrepancy between the
ideal calculation and the three interpolated clearing temperatures was 1.59 K. For centered
loading it was 1.96 K, very close to the 2 K cutoff. Interpolation, the reported 0.7 K expanded
temperature uncertainty and unknown curvature leave the 2 K accuracy decision unresolved under
uncertainty. The authors also report some solid miscibility across the systems studied.
The target's ThermoML groups 18–20 include a eutectic and two liquidus branches. Those labels
cannot establish pure solid phases. Check crystal identity and segregation. No new formulation was measured.

### What if the two species share crystals?

The [existing regular solution solver](../../../delivery/BD-554/regular.py) permits solid mixing.
For each assumption below keep the liquid ideal and set the solid interaction Ω to a constant
z × R × 305.15 K. Small z favors mixed crystals. Large positive z penalizes them.
These are sensitivity cases from comment 1130, with no fit to the 13 interior measurements.

| z | Interior MAE | Original pool °C | Centered pool °C | Simultaneous pool °C |
|---:|---:|---:|---:|---:|
| 0 | 8.78 K | 40.90 | 40.47 | 40.33 |
| 1 | 4.93 K | 35.72 | 35.37 | 35.32 |
| 2 | 2.10 K | 30.65 | 30.96 | **31.24** |
| 3 | 1.20 K | 27.96 | 29.21 | 29.66 |
| 4 | 1.11 K | 27.14 | 28.69 | 29.18 |
| 6 | 1.07 K | 26.78 | 28.46 | 28.97 |
| 10 | 1.06 K | 26.73 | 28.43 | 28.94 |

At z = 2 the mean error seems acceptable, yet simultaneous entry fails the pooled 31 °C limit.
At z = 0 even the 42 °C write fails for the acid-rich premix. These results test equilibrium only.
Measure the three pooled clearing points and check solid phases **before** comparing opening times.
The planner retains the original guarded window. No interaction was measured for these specimens.

## Can an assay disprove a false clear?

At 0.40 g/s the simultaneous-entry design leaves A at 25.97% and B at 52.48% acid. Both are outside
the guarded 29.29–47.58% window. The illustrative chance of seeing crystals cold then clearing warm
in both cells is still **79.08–89.89%**, identical to the 1 g/s result. This refutes identification
under the assumed optical model. The probabilities are conditional on [illustrative rates](witness.json).

An independent check uses free acid mass. For cell B of mass b, recovered fraction reading y,
absolute error e and at most d grams missing after isolation, possible acid mass is between
(b−d) max(0,y−e) and (b−d) min(1,y+e)+d. Missing material can be entirely acid or entirely alcohol.
Intersect both cells' bounds with the allowed total acid inventory. One assay can constrain both
cells only with adequate mass closure. The code returns inside, outside or unresolved. Inconsistent
assays produce a typed refusal. The result describes bulk means only.

- In the original split at 1 g/s and 60 s, a simulated B reading at the predicted fraction with
  ±0.003 absolute error and exact total acid resolves both means. Allow 0.10 g missing and the call
  becomes unresolved. At simultaneous entry both cells touch their limits together. At 0.60 g/s,
  allowing ±0.45 g inventory uncertainty makes the simultaneous-entry B-only screen unresolved.
  The planner assumes a centered reading. Real measurement error can also move the reading itself.
- Even full recovery can be inconclusive. At 0.91 g/s for 40 s with unrounded simultaneous loads,
  move both readings outward by 0.005 and allow ±0.005 measurement error. Increasing total acid
  uncertainty from 0.18 g to 0.19 g changes inside to unresolved. This is a regression test.
- Start with independently weighed controls flanking each limit, an alcohol blank, measurements
  of **both** cells and residues. Establish assay specificity, recovery and inventory closure before
  trying the one-cell shortcut. Validate spatial uniformity separately.

## Known chemistry and unresolved device behavior

[Zuo et al. (2011)](https://doi.org/10.1016/j.applthermaleng.2011.01.008) already studied the
lauric acid and 1-tetradecanol binary and reported cycling of a 60% alcohol blend.
[2013 DSC data](https://pmc.ncbi.nlm.nih.gov/articles/PMC5452832/) report a heating span
of 24.40–27.91 °C at 1 °C/min. [2016 DSC data](https://www.mdpi.com/1996-1944/9/11/896)
list 24.2–28.8 °C with a 5 °C/min heating protocol. Those widths correspond to roughly
211 and 55 s of ramp time if the stated rates apply to the tabulated blends. Neither span
determines isothermal clearing time. Their cooling endpoints of 18.65 and 19.9 °C also make
a 20 °C cold hold a poor assumption for guaranteed crystallization. These are other specimens.

[EP2413118A1](https://patents.google.com/patent/EP2413118A1/en) describes melting layers that
mix and develop irreversible color. [US20220244108A1](https://patents.google.com/patent/US20220244108A1/en)
describes visible eutectic phase changes in temperature indicators. The binary and those broad
mechanisms predate this proposal. The search focused on English-language literature and selected
patent records. It did not exhaust older or non-English records. No gate design is specified.
Whether combining this split with a rewarming readout is new remains unknown. No legal conclusion follows.

**Lab decision** · Compare coded intact, prematurely opened, partial, fully mixed, directly pooled,
pure-component split and no-nucleation controls. Record actual liquid contact duration, spatial compositions, censored
crystallization times, melt and growth curves, and dark/blank-corrected transmissions in both cells.
Require separate clearing points ≥33 °C, pooled ≤31 °C and ≥4 K separation. Reject an optical-only
composition call if any opposite outcomes overlap. Test trigger false trips, misses and retention
separately. No gate, optical specimen, chemical novelty or practical utility was demonstrated.

## Pressure extrapolation

For the [six exposed alcohol pairs](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00330.html),
assume a constant ratio of fusion volume to fusion heat along each pure melting line. Integrating
the [Clapeyron relation](https://igppweb.ucsd.edu/~guy/sio224/phase_tran.pdf) gives
T(P) = T₀ (T₂₀/T₀)^((P−0.1)/19.9) with P in MPa. Average the four **increments** T(P)−T₀,
then add the mean to the ideal ambient liquidus. Sharing a shift across mixtures is an additional
empirical assumption. No mixture observations enter this estimator.

| Rule | Shift MAE at 40, 60, 80 MPa | Absolute temperatures within 3 K |
|---|---:|---:|
| Zero shift | 13.794 K | 0/117 |
| Component linear | 1.423 K | 76/117 |
| Median slope | 1.130 K | 91/117 |
| Mean slope | 1.019 K | 92/117 |
| Log curves of just the pair | 1.143 K | 86/117 |
| Log curves excluding the pair's increments | 1.253 K | 83/117 |
| Log curves of all four | **0.886 K** | **92/117** |

The four-anchor calculation meets the original numerical thresholds on exposed data. Absolute
MAE was 2.082 K, worst error 7.254 K. Shift bias was −0.649 K. At 20 MPa, the calibration
boundary, shift MAE was 0.495 K on 39 rows. On the 12 pure high-pressure checks log vs linear
MAE was 0.687 vs 0.694 K. Two of six mixture pairs exceeded 1 K shift MAE individually.
Omit one calibration increment at a time and shift MAE ranges from 0.655 to 1.523 K. Two of
four omissions fail. [Three esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.09.007.html)
favor the original component rule, 0.506 vs 0.765 K across 69 rows. Family and paper are confounded.
The default and historical [pressure failure](../transfer.md) stand.

## Which pure property is worth measuring?

The [new numerical challenge](https://trc.nist.gov/ThermoML/10.1016/j.jct.2014.06.011.html) excluded
both members of each binary from calibration. Predict C8 and C10 linear acids and alcohols from
[Joback groups](https://thermo.readthedocs.io/_modules/thermo/group_contribution/joback.html)
1, 2, 20 and 27 alone, or apply only the methylene increments to one C12 reference per family.
These are empirical constants. Historical training overlap is unknown. The unanchored method
needs no project measurements, but fails badly.

| Inputs | Pure T MAE | Pure heat MAPE | Interior T MAE | Within 3 K | Eutectic MAE |
|---|---:|---:|---:|---:|---:|
| Copy C12 | 24.64 K | 29.47% | 25.51 K | 0/57 | 25.12 K |
| Joback alone | 35.89 K | 15.45% | 42.01 K | 0/57 | 11.36 K |
| One reference per family | 9.17 K | 6.99% | 9.02 K | 0/57 | 9.56 K |
| After reveal, measured heats and anchored T | — | — | 9.05 K | 0/57 | 9.35 K |
| After reveal, measured T and Joback heats | — | — | 2.13 K | 43/57 | 1.70 K |
| After reveal, measured T and anchored heats | — | — | **1.43 K** | 48/57 | 2.20 K |
| After reveal, measured T and heats | — | — | 1.49 K | 49/57 | 2.04 K |

Four compounds, four correlated binary curves and five eutectic records. The [scores by pair](short-scores.json)
retain shared branch endpoints. Eight pure endpoints and three quadruple points were excluded.
With measured pure inputs the 44 ordinary branch rows averaged 1.16 K error and the 13 compound
rows 2.58 K, worst 8.61 K. Pure crystals alone cannot represent compound formation or multiple
eutectics. The measured-T linear mole average gave 6.11 K interior error and the higher pure T
20.56 K. These substitutions diagnose the failed forecast. They cannot rescue its score.

A second forecast used the closest other homolog, breaking ties toward shorter chains, on
[five acids](https://trc.nist.gov/ThermoML/10.1016/j.tca.2017.12.024.html) and
[three alcohols](https://trc.nist.gov/ThermoML/10.1021/je100725a.html). Heat MAPE was
**10.19%** with one anchor, 11.39% with the previous affine series, 13.14% with Joback
and 20.92% copying the nearest. All missed the 10% threshold. Only 4/8 anchored heats
were within 10%. These are new records of familiar molecules.

## Reproduce

Bead fc-bd-001-r0qe0 comments 1123–1126 record decisions and forecast hashes before numerical
reveal. The first predictor saw identities, compositions, phase metadata and two prior C12 inputs.
The second ran with only the two prior library papers present. Public sources, local access and
pretraining prevent a claim of independent blinding. [70 × 3 forecasts](short-forecast.json) ·
[8 × 4 forecasts](heat-forecast.json) · [Scoring and stress tests](challenge.py).

```sh
set -e
D="$PWD/docs/lab-notebook/thermal-memory/extension"
S=$(mktemp -d "${BUILD_SSD:?}/scratch/fchem-challenge.XXXXXXXX")
mkdir "$S/quarantine"
(
  cd "$S"
  python3 -IB "$D/../../pressure/intake.py" \
    10.1016/j.fluid.2019.05.020 10.1016/j.fluid.2014.01.004 10.1016/j.jct.2014.06.011 \
    10.1016/j.tca.2017.12.024 10.1021/je100725a 10.1021/acs.jced.5b00330 10.1016/j.fluid.2014.09.007
  python3 -IB -Werror "$D/challenge.py"
)
node "$D/check.cjs"
python3 -IB -Werror docs/delivery/BD-554/test_thermal.py
```

The mixed-crystal check uses SciPy (reference 1.18.1) and the recorded run used Python 3.15.
The check compares both locked forecasts and summaries and exercises the same reference functions
as [the JSON CLI](REPLAY.md#additional-challenge-operations). No measured-corpus writes.
