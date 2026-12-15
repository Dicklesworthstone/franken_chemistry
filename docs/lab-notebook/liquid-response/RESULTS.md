# What extra measurements buy us in liquid prediction

> Forecast order is asserted for ternary, sparse, stress.
> Git history cannot establish that these predictions preceded access to the outcomes.

**13 December 2026** · [Run the model](../../delivery/BD-554/README.md#liquid-response) · [Replay and data sources](REPLAY.md)

A single binary measurement made the biggest difference for the least work. With one three-property
observation per liquid pair, the model met all three tolerances on **699 of 702 other mixtures**.
That finding has limits. A different family was much harder to predict, and with three components
the primary model met both measured tolerances on **361 of 621** rows.

All calculations are **Estimated**. These are predictions conditional on experimental inputs.
They do not establish a mechanism, a new material or a validated simulator. The model assumes a
homogeneous liquid and cannot decide whether a mixture separates. The studies supplied the
temperatures, pressures, compositions and availability of liquid-phase measurements.

## Three sequential prediction tests

The thresholds were 5 kg/m³ for density, 15 m/s for sound speed and 0.001 for the sodium D-line
refractive index. A joint hit requires every measured property on the row to pass. MAE below is
mean absolute error. Counts include every eligible forecast, including repeated compositions.
The three tests used different chemical populations. Compare methods **within** a test.

| Frozen test | Target rows | Scalar targets | Original additive model | Simple control with comparable data | Primary model |
|---|---:|---:|---:|---:|---:|
| [Three components](protocol.md), all three binary edges | 621 | 1,242 | 28 | 179 raw-property pair corrections | **361** |
| [Two components](sparse.md), one measured point per pair | 702 | 2,106 | 374 | 643 raw corrections, 689 linear molar | **699** |
| [Alcohol mixtures](stress.md), three measured points per pair | 758 | 1,516 | 557 | 758 linear molar | **758** |

The original additive calculation uses additive volumes, Wood-type compressibility and
Lorentz–Lorenz optics. It uses measured pure controls at the target temperature. Other methods
add lower-order observations. No ternary results were used to calculate the binary pair terms.

### One measured mixture per binary system

We used the available composition closest to equimolar at the temperature closest to 298.15 K.
The model held each reduced molar departure fixed while updating the pure controls. It met
the joint tolerances on **349/350** other compositions at the reference temperature and
**350/352** rows at other temperatures. All three misses were refractive indices in the
[cycloalkane study](https://trc.nist.gov/ThermoML/10.1021/je901020a.html). The worst error was 0.0011233.

| MAE | Pure additive | One-point raw | One-point linear molar | One-point reduced molar |
|---|---:|---:|---:|---:|
| Density, kg/m³ | 2.034 | 0.781 | 0.646 | **0.268** |
| Index | 0.001063 | 0.000410 | 0.000342 | **0.000210** |
| Speed, m/s | 6.647 | **1.450** | 2.500 | 1.472 |

Density and index beat both equally informed controls on pooled and equal-paper MAE. Speed did
not. The tighter timing and impedance diagnostic passed on 609/702 for both reduced and raw
corrections, versus 279/702 for the pure additive model. [Scores](sparse_scores.json)

### Three controls for more asymmetric mixtures

For 20 additional pairs take observations closest to 20%, 50% and 80% mole fraction at 298.15 K.
Compare with the single midpoint on the same 758 remaining rows. **Speed MAE fell from 3.004 to
1.688 m/s**, and density MAE fell from 0.378 to 0.206 kg/m³. Linear molar interpolation through
the three controls scored 2.035 m/s and 0.255 kg/m³. Both three-point models met both nominal
tolerances everywhere. The worst reduced speed error was still 12.12 m/s.

For a more exacting application the distinction matters. Treat each measured density and speed as
the reference for a nominal 10 mm travel time and characteristic impedance. Require the timing
error to be at most 0.020 µs and the symmetric impedance error at most 1%. The count rose from
437/758 for one point to 558/758 for three linear points and **613/758** for three reduced points.
These are calculated diagnostics, without a device experiment. [Scores](stress_scores.json)

### Three components from binary curves

Use the binary measurements at each temperature, with no fitted ternary term. Köhler projection
was the primary model. The alternative Muggianu projection scored 362/621, one additional hit.
Five repeated rows in one study give 616 distinct states. Equal weighting of distinct states
changes the primary density MAE from 2.650 to 2.658 kg/m³. [Full scores](scores.json)

| MAE | Additive | Direct pair correction | Köhler on molar quantities | Muggianu on molar quantities |
|---|---:|---:|---:|---:|
| Density, 621 rows, kg/m³ | 6.650 | 5.817 | 2.650 | 2.557 |
| Index, 339 rows | 0.003416 | 0.001902 | 0.001799 | 0.001841 |
| Speed, 282 rows, m/s | 32.380 | 7.756 | 7.605 | 6.643 |

The primary density and index predictions beat all pure controls and direct pair corrections on
pooled and equal-paper MAE. Speed narrowly lost to Nomoto on equal-paper MAE, 7.627 versus
7.601 m/s. The timing and impedance count was 77/282, below volume averaging at 82 and
Muggianu at 91. The primary model missed 260 joint targets. Of these, 157 came from the
[methanol, acetone and chloroform study](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.10.024.html).
Density passed for all 185 of its rows, but the model systematically underestimated the index.

## What changed for the previous candidate?

[Retrospective calculation](revisit.json) · [Original proposal](../acoustic/RESULTS.md)

The original binary data were already exposed. Keep the three disputed series out of this follow-up.
One anchor raised joint hits from 159/403 to 319/403. On the smaller common subset remaining after
taking three anchors, the count rose from 279/359 for one to 288/359 for three. Phenoxyethanol
remains a counterexample. Three anchors gave 11.73 m/s speed MAE there, versus 3.84 m/s for a simple
volume average. The original water/alcohol/ether study lacked the full three-edge panel required by
this model. It was not rescored as a complete ternary.

For the proposed ethyl lactate timing liquid we have two of three required binary curves. The
model refuses a numerical prediction with the ethanol and 1-butanol interaction missing. Instead,
[invert the timing and impedance limits](revisit.py) at the projected composition. The most useful
additional control is **55.096 mole % ethanol** in 1-butanol at 298.15 K, 100 kPa and 3 MHz.
Measure its density and speed together. If its density is 796.82 kg/m³ (the additive estimate),
the binary speed would need to fall between **1,195.19 and 1,203.20 m/s** for the predicted
three-cell set to meet the original criteria. The file also gives scenarios at ±5 kg/m³.
This is a conditional model screen. The actual ternary and its stability still require measurement.

## Interpretation

The first comparison tests the value of binary controls for a new combination. The later two
test interpolation and temperature transfer **within known chemical pairs**. These are different
questions from predicting a previously unseen molecule from structure alone. All targets are
published data, selected from available studies. The fits, tolerances and aggregate counts cannot
supply an independent error guarantee for an optimized material.
