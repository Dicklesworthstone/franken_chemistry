# Which mixing heats would distinguish the two explanations?

**Three liquids suffice for a sign test even with an unknown common zero and a common positive gain.**
At 333.15 K and nominal 101 kPa, compare the following equimolar excess enthalpies in J/mol of mixture.
Use positive values for endothermic mixing.

| Code | Binary | Weight, rounded |
|---|---|---:|
| 1/3 | L-menthol + 1-decanol | −0.210487 |
| 2/3 | Thymol + 1-decanol | −0.289513 |
| 2/4 | Thymol + benzyl alcohol | +0.500000 |

The original group model gives **−471.83 J/mol**. A symmetric correction with constant enthalpy and
entropy coefficients that satisfies the core clearing inequalities requires **at least +541.29 J/mol**.
Use the exact weights returned by the calculator. All four core binaries contribute clearing
constraints. The test requires warm heat measurements for only the three listed binaries.

**These are post-reveal, Estimated results.** The distinction requires the ±0.001 mole-fraction
stress setting. At ±0.01 no subset separates the models in these tests. The [failed clearing
forecast](CLEARING.md) remains frozen. No new heats were observed. A weighted contrast cannot
establish that a model fits individual observations, identify a mechanism or predict device performance.

## What to measure first

1. Establish homogeneous liquid phases for the required mixtures and their pure references.
   Use the same temperature, pressure and calibration, verify composition and purity, and
   account for blank heat and any phase change. Check both equilibration directions.
   The [separate eight-binary analysis](ROUTE_LIQUID_SPLIT.md) raises a phase objection for both
   L-menthol mixtures. Its additional clearing data include a post-reveal solvent assignment.
2. If the zero and scale are well calibrated, two heats can already distinguish the models.
   The strongest pair uses L-menthol and thymol separately with benzyl alcohol. At least one
   of the two predicted heats must differ from the original by **3,113.46 J/mol or more**
   under the stated assumptions and zero additional endpoint allowance. This bound is on the
   largest absolute change. It does not identify which liquid changes more.
3. If the shared zero is unknown, use at least three. Every two-liquid panel permits an exact
   common shift of the original predictions in the finite constraints. With four measured liquids,
   the sign test tolerates more disagreement at the clearing endpoints. Choose the panel and
   uncertainty bounds before seeing outcomes. Independent validation still needs a fresh holdout.

## Compare all subsets

Start with the [2,290 core comparisons](ROUTE_RECIPROCITY.md) at ±0.001. Reuse the original bath
grid and expanded temperature limits. Assume rising saturation branches, the same pure crystal
across solvents at each bath, and increasing corrected partial potential across each bracket.
Use one additional symmetric molar excess energy x(1−x)(H−TS) per binary. H and S are shared
across crystallizing components. The change in equimolar mixing enthalpy is H/4.

Write bᵢ for each original heat and hᵢ = bᵢ + Hᵢ/4 for a corrected heat. For each nonempty subset
minimize the maximum absolute value of the following residuals over all admissible coefficients.
The common z is free in the last two columns.

| Quantity minimized | `absolute` | `common_zero` | `sign` |
|---|---:|---:|---:|
| Residual per selected liquid | hᵢ − bᵢ | hᵢ − bᵢ − z | hᵢ − z |
| Best separation with one heat | 0 | 0 | 0 |
| Best with two | 3,113.46 | 0 | 0 |
| Best with three | 3,146.98 | 1,103.51 | 541.29 |
| All four | 3,146.98 | 1,103.51 | 541.29 |

The last column is half the minimum spread among the selected corrected heats. The original
prediction must also have the opposite sign under the resulting weights. This was checked
separately for all four triples and the complete panel. Zero indicates feasibility of the
specified inequalities. The optimization does not impose warm split constraints, even for the
selected liquids. Its necessary bounds therefore also hold when further phase restrictions apply.

### What the numerical certificate means

Each clearing comparison j has a gap gⱼ in J/mol, temperature Tⱼ and signed partial-potential
coefficients cⱼᵢ from the two composition brackets. At extra allowance r per endpoint it requires

    gⱼ + Σᵢ cⱼᵢ (Hᵢ − Tⱼ Sᵢ) ≤ 2r.

The solver reports a feasible witness and, for each positive optimum, nonnegative clearing
weights λⱼ and signed heat weights wᵢ. Direct rational arithmetic checks all constraints and

    Σⱼ λⱼ cⱼᵢ = −wᵢ/4       Σⱼ λⱼ cⱼᵢ Tⱼ = 0       Σᵢ |wᵢ| = 1.

Unselected weights are zero. For both free-zero tests Σᵢ wᵢ = 0. Thus the signed heat satisfies

    Σᵢ wᵢ hᵢ ≥ Σᵢ wᵢ bᵢ + Σⱼ λⱼ gⱼ − 2r Σⱼ λⱼ.

The bound at r = 0 matches the witness for the sign objective. Subtract the weighted original
heat for the other objectives. The LP is exact for the finite rounded energy inputs. Numerical
group activities and excess enthalpies retain their model and floating-point limitations.

## How much can the assumptions change?

The program also minimizes r subject to all selected corrected heats being equal. Its dual gives
a second contrast normalized to unit absolute heat weight. Below this minimum r it still forces a
positive sign for the given panel with constant H and S. At equality the witness allows a tie.
For each sign test the command chooses between these two certificates using the larger lower
bound under the declared allowances. It uses no response values for that choice. Intermediate
allowances might admit a stronger contrast.

| Measured binaries | Original at zero-allowance optimum | Corrected minimum at zero allowance | Minimum r allowing equal corrected heats |
|---|---:|---:|---:|
| 1/3, 1/4, 2/3 | −116.16 | 109.69 | 0.87766 |
| 1/3, 1/4, 2/4 | −276.76 | 297.48 | 1.92699 |
| 1/3, 2/3, 2/4 | −471.83 | 541.29 | 4.79849 |
| 1/4, 2/3, 2/4 | −385.29 | 422.57 | 4.85357 |
| All four | −471.83 | 541.29 | 5.69043 |

All entries are in J/mol. Code 1/4 denotes L-menthol with benzyl alcohol. At r = 5 J/mol the
four-heat certificate gives a lower bound of +55.93 J/mol. No triple alone forces a positive
spread at that allowance. Equal corrected heats do not imply equality to the original heats.

### Allow a temperature-dependent correction

Let the extra energy be x(1−x)Aᵢ(T), twice differentiable at fixed composition and pressure.
The extra equimolar heat capacity is ΔCpᵢ(s) = −s Aᵢ″(s)/4. Expand each Aᵢ at B = 333.15 K.
Its constant and linear terms give the same cancellation as before, with Hᵢ replaced by
Aᵢ(B) − B Aᵢ′(B). The remainder is

    −4 ∫[Tⱼ,B] (s−Tⱼ) ΔCpᵢ(s) / s ds.

For each binary separately form Kᵢ(s) = Σⱼ λⱼ cⱼᵢ max(0,s−Tⱼ). With an absolute bound C
in J/mol/K on the additional equimolar excess heat capacity, subtract at most

    C × 4 Σᵢ ∫ |Kᵢ(s)| / s ds

from the heat floor. Combine signed contributions before taking absolute values. Split at every
temperature and kernel zero. On each segment, multiply the linear absolute kernel by a lower
midpoint tangent and an upper endpoint chord of 1/s. Integrate both quadratics exactly.
The calculator uses the upper bound for the loss.

For the opening three-liquid contrast the resulting floor is approximately

    541.292 − 135.4505 r − 62.41994 C    J/mol.

At r = 0 it remains positive at C = 8 and loses its sign guarantee at C = 9. These are
sensitivity settings. No upper bound on the actual heat capacity was obtained. This calculation
requires a smooth liquid reference throughout the integration intervals, including any
metastable portions. A crystal transition or a different composition dependence can invalidate it.

## Reproduce and exercise the calculator

From this directory run `python3 -IB -Werror test_route_heat_panel.py`. For the full calculation
use the [private clearing archive](CLEARING.md#replay) with B the absolute path to this directory.
Keep results outside Git.

```sh
python3 -IB -Werror "$B/route_heat_panel.py" --exposed
python3 -IB -Werror "$B/route_heat_panel.py" --exposed --sign <<'JSON'
{
  "origin": "synthetic",
  "support": "simultaneous_box",
  "single_liquid": true,
  "x": "0.5",
  "bath_K": "333.15",
  "pressure_kPa": "101",
  "calibration": "common_zero_positive_gain",
  "readings_J_mol": {
    "1/3": [
      "1.3",
      "20"
    ],
    "2/3": [
      "-2425.5",
      "20"
    ],
    "2/4": [
      "-2347.5",
      "20"
    ]
  },
  "residual_Cp_J_mol_K": "0",
  "endpoint_J_mol": "0"
}
JSON
```

Each reading is a center and an individual radius in reported J/mol. The simultaneous model is
reading = positive common gain × true heat + common zero + individual error. The zero cancels
and gain preserves sign. This differs from the bounded calibration and individual fit in the
[four-heat calculator](ROUTE_RECIPROCITY.md#read-the-panel-as-a-whole). The example gives
[−491.81, −451.81] J/mol in reported units. It excludes the positive sign under the stated
assumptions. A contrast that can be either sign is inconclusive. A common gain must be strictly
positive, so an exact zero can exclude both strict signs.

The [archive audit](ROUTE_AUDIT.md#reproduce) checks the complete report. An independent numerical
calculation with free crystal potentials and reversed component order matched all 90 distance
calculations and five equal-heat thresholds within 0.00021 J/mol. Numerical integration checked
all 23 heat-capacity bounds. Neither check adds independent experimental data.
