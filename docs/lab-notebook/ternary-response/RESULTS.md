# Which mixture errors can we fix?

> Forecast order is asserted for interior, temperature, volume.
> Git history cannot establish that these predictions preceded access to the outcomes.

13 December 2026 · [Run the calculations](../../delivery/BD-554/README.md#liquid-response) · [Earlier failures](../liquid-response/RESULTS.md)

**Temperature transfer was the clearest fix.** On 728 previously masked temperature changes, sound-speed
mean absolute error (MAE) fell from 3.98 to 2.20 m/s. All five studies improved. For ternary liquids,
three interior measurements improved simultaneous density and refractive index hits from 125 to 175
of 225. The simpler correction already got 166. The estimated benefit of choosing physical coordinates
depends on the liquid and property.

All results are **Estimated** and conditional on measured controls and a single liquid phase.
These are three sequential tests on 12 published studies. Later models were informed by the earlier
failures. No mechanism, validation grant, material discovery or synthesis route follows from these tests.

## 1. Recover the interior without disturbing binary measurements

[Protocol](protocol.md) · [Freeze](freeze.sha256) · [Forecasts](forecasts.json) · [Scores](scores.json)

Start with the existing Köhler calculation from all three binary curves.
For each molar quantity Q, calculate the difference between observation and prediction at three
interior compositions. Divide each difference by x₁x₂x₃, fit the plane through the three resulting
values and multiply its value at the requested composition by x₁x₂x₃. The correction vanishes on
each binary edge. The same interpolation applied directly to density and index is the raw control.
The size-weighted baseline changes the pair weights without using any interior measurements.

Q denotes molar volume V = M/ρ, molar refraction V(n²−1)/(n²+2) and, where measured, molar
isentropic compression V/(ρc²). The ternary calculation is a correlation of residuals. It can
absorb pair projection errors, temperature effects or experimental biases. A fitted residual
alone cannot identify a three-body force. See [NIST's ternary equations](https://trc.nist.gov/TDE/Help/TDE103b/Single-Property_Equations/SinglePropertyEquationsTernary-Details.htm)
and [the density and refraction study](https://link.springer.com/article/10.1007/s10953-023-01317-9)
for related mixture models.

Joint hits require absolute errors ≤5 kg/m³ and ≤0.001 in the sodium D index. The 15 rows chosen for
calibration are excluded across all methods. The final article supplies density alone.

| ThermoML study | Pair | Size-weighted pairs | Raw correction | Molar correction |
|---|---:|---:|---:|---:|
| [Ether, ethanol, methylcyclohexane](https://trc.nist.gov/ThermoML/10.1021/je050031f.html) | 52/52 | 52 | 52 | 52 |
| [Ether, ethanol, isooctane](https://trc.nist.gov/ThermoML/10.1021/je050367p.html) | 52/52 | 52 | 52 | 52 |
| [THF, 2-propanol, isooctane](https://trc.nist.gov/ThermoML/10.1021/je700626v.html) | 2/52 | 2 | 42 | 41 |
| [2-propanol, ionic liquid, water](https://trc.nist.gov/ThermoML/10.1021/je201010s.html) | 19/69 | 14 | 20 | 30 |
| **All paired rows** | **125/225** | **120** | **166** | **175** |
| [Ionic liquid, monoethanolamine, water](https://trc.nist.gov/ThermoML/10.1016/j.jct.2016.07.041.html), density only | 222/222 | 222 | 222 | 222 |

The first three papers have same-state controls. The fourth requires conversion from mass fractions
and transfer of a binary from 323.15 to 298.15 K. The fifth uses the [Kell water density correlation](https://nvlpubs.nist.gov/nistpubs/jres/097/3/V97-3.pdf#page=12)
for a missing pure control. Across the two stress papers the count went from 241 to 252 of 291.
The study with conflicting pure optical controls was excluded before prediction as recorded in the protocol.

| MAE, pooled / equal-paper | Pair | Raw | Molar |
|---|---:|---:|---:|
| Density, 447 states | 0.753 / 0.812 | 0.599 / 0.644 | 0.605 / 0.646 |
| Index, 225 states | 0.001281 / 0.001161 | 0.000696 / 0.000622 | 0.000672 / 0.000604 |

The molar correction beat pairs on each available endpoint in each paper. Only index cleared both
comparisons with raw. The first three studies individually favored raw on index. Density favored raw
in the first two and the last. Most of the net advantage over raw came from the fourth paper, where
the worst density and index errors were still 13.77 kg/m³ and 0.00926. Measure its alcohol–ionic
liquid binary at the actual target temperature before attributing the residual to ternary physics.

[Retrospective](retrospective.json) on the original six studies removes 18 calibration rows from
every method. On the remaining 603 rows joint hits rose from 347 to 421 (418 with raw corrections).
Using only the first row per distinct state gives 347 to 418 of 598. Speed MAE improved from 7.62
to 3.12 m/s, with raw better at 2.83. In the methanol, acetone and chloroform study only 52/182
passed. The earlier 361/621 result still stands on the full original set.

## 2. Carry sound speed across temperatures

[Protocol](thermal.md) · [Freeze](thermal.sha256) · [Forecasts](thermal_forecasts.json) · [Scores](thermal_scores.json)

The earlier model carried the absolute departure in molar compression across temperatures.
For [phenoxyethanol with alcohols](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.08.029.html)
the error at 293.15 K averaged 1.89 m/s, rising to 20.78 m/s at 323.15 K. The new estimate keeps
the speed divided by the volume-weighted pure speed constant at fixed composition. Pure volumes
and speeds change with temperature. This cut the 323.15 K error to 1.68 m/s and the overall error
from 11.73 to 1.51 m/s. That paper was used in choosing the method.

Five other papers provided 17 systems. Exclude the three control rows per system. At the reference
temperature both methods agree on all 177 remaining points (1.21 m/s MAE). Compare the 728 changed
temperatures separately. The offset alternative holds the difference from the volume average fixed.

| Speed MAE, m/s | Rows | Fixed compression departure | Pure average | Offset | Ratio |
|---|---:|---:|---:|---:|---:|
| [2-butanol and alkanes](https://trc.nist.gov/ThermoML/10.1016/j.jct.2003.12.005.html) | 66 | 1.38 | 13.37 | 0.76 | 0.89 |
| [Ammonium salt and alcohols](https://trc.nist.gov/ThermoML/10.1016/j.jct.2016.09.007.html) | 380 | 4.60 | 7.63 | 3.38 | 3.24 |
| [DMSO and amines](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.02.018.html) | 120 | 1.40 | 7.71 | 0.85 | 0.85 |
| [Amino alcohol mixtures](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.06.007.html) | 36 | 3.59 | 4.95 | 2.29 | 2.41 |
| [Furfural and alcohols](https://trc.nist.gov/ThermoML/10.1016/j.tca.2014.11.009.html) | 126 | 6.02 | 3.06 | 0.97 | 0.96 |
| Pooled | 728 | 3.98 | 7.24 | 2.26 | 2.20 |
| Equal-paper | 5 papers | 3.40 | 7.34 | 1.65 | 1.67 |

The ratio improved both averages against fixed compression and pure averaging. Offset won on
equal-paper MAE. Joint hits (5 kg/m³, 15 m/s) rose from 713 to 719. The stricter calculation for
10 mm travel time and impedance (0.020 µs and 1% symmetric error) went from 441 to 595 of 728.
The nine remaining joint misses were all methanol-rich mixtures with n-butylammonium butanoate.
Speed errors also occur at the calibration temperature, implicating the composition interpolation.
The worst changed-temperature miss was 21.81 m/s.

## 3. Change the composition coordinate

[Protocol](size.md) · [Freeze](size.sha256) · [Forecasts](size_forecasts.json) · [Scores](size_scores.json)

For ideal molar volume V₀ and volume shares φᵢ = xᵢVᵢ/V₀, interpolate ΔQ/(V₀φ₁φ₂) linearly
against φ₁. Restore the prefactor at the query point. This shifts the curvature near an endpoint
when molecular volumes differ. Hold all controls and the temperature rule fixed.

On the exposed 905 points from test 2 the change recovered all eleven joint misses, including two at
the original temperature. That perfect count is exploratory. On eight new pairs with 24 calibration
points removed the result was mixed.

| ThermoML study | Mole coordinates | Volume coordinates | Speed MAE change, m/s |
|---|---:|---:|---:|
| [Acetic acid mixtures](https://trc.nist.gov/ThermoML/10.1021/je0342825.html) | 144/149 | 143/149 | 2.24 → 2.81 |
| [Ionic liquid and alcohols](https://trc.nist.gov/ThermoML/10.1016/j.jct.2013.08.021.html) | 81/87 | 87/87 | 2.64 → 0.89 |
| Both | 225/236 | 230/236 | 2.39 → 2.10 |

Equal-paper speed MAE fell from 2.44 to 1.85 m/s. Pooled density MAE rose from 0.355 to 0.380 kg/m³,
despite equal-paper MAE falling from 0.376 to 0.366. All six misses were acetic acid with water.
The worst speed error increased from 24.05 to 24.66 m/s. Keep both coordinates available.
For the acid–water pair, measure additional interior points at the reference temperature and repeat
at a second temperature to separate composition curvature from thermal drift.

## Replay and custody

From the repository root with Python 3.11+ and a private BUILD_SSD scratch directory, run

```sh
python3 -IB docs/lab-notebook/ternary-response/replay.py
```

The [replay](replay.py) fetches 19 ThermoML files with curl or accepts `--raw DIR` containing the
JSONs named by DOI suffix. It checks source hashes before scoring, reproduces the three forecasts,
checks four score files and compares current code against both pre-extension prediction files.
The [earlier notebook](../liquid-response/REPLAY.md) lists the six original ternary sources.
The source files and calibration measurements remain private. Joins use DOI, system and row
order from the matching intake script and ThermoML block and row identifiers on the private side.

The splitters can read full publications. Rebuilding the inputs after stripping withheld values
gave identical inputs in all three trials. Forecasts were locked locally before score inspection.
The same analyst had file access throughout. Prior exposure cannot be ruled out. Related mixtures
and rows within an article are correlated. These are conditional predictions on published data.
An independent custodian and fresh measurements are still needed for prospective validation.
