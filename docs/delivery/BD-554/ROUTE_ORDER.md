# What the full clearing study rules out

The [original forecast](CLEARING.md) still fails. This **post-reveal** calculation asks which changes
could explain the failure. It uses the same [archived binary study](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2015.12.048.html)
at nominal 101 kPa. Every result is Estimated. There is no new holdout, fitted parameter or grant.

## A four-reading test that cancels the crystal law

For thymol in benzyl alcohol and 2-cyclohexylethanol, give each solvent an arbitrary constant added
to ln γ. Denote the second offset minus the first by d. Keep the expanded temperature intervals
and allow **±0.01 in liquid mole fraction** separately in each reading. Two comparisons require
both d > −0.05273 and d < −0.15167, rounded outwards. A separate multiplier for each solvent
cannot satisfy both. After any such correction, at least one row needs an additional change
of at least 0.02473 in log activity, conditional on the assumptions below.

The decisive measurements are easy to locate. Count from one in **increasing thymol fraction**
within each ThermoML group. Compare the colder row to the warmer row on each line.

| Colder group | Rank | Warmer group | Rank |
|---|---:|---|---:|
| 19, benzyl alcohol | 19 | 21, 2-cyclohexylethanol | 13 |
| 21, 2-cyclohexylethanol | 1 | 19, benzyl alcohol | 4 |

An independent experiment should repeat both pairs with equilibrium approached from both directions.
Measure liquid composition and activity, identify the crystal at each endpoint, and check pressure
and solvent purity. A change of solid form, a nonequilibrium clearing event, the assumed composition
errors or the group model could explain a failure. The four rows were chosen after seeing outcomes.

## Test every row against any common positive-heat fusion curve

At fixed pressure the saturated log activity equals (μ_solid − μ_pure_liquid)/(RT).
Gibbs–Helmholtz gives its temperature derivative as ΔH_fus/(R T²). If the same pure reference
applies and fusion heat stays positive, activity increases with temperature. No melting point,
constant heat capacity, liquidus interpolation or particular dependence on temperature is required.

Use 158 complete forecast rows and all 32 former floor-only rows. The latter require no
2-cyclohexylethanol fusion card because the identified crystal is the other component.
The additional **post-reveal** group assignment uses one CH, seven CH₂ and one OH from the
archived connectivity. We retain a separate result omitting this assignment. On 35 other rows,
1-decanol or benzyl alcohol crystallized. Use 1−x for that component and exchange the liquid
model indices. The original group parameters and all prediction bytes remain unchanged.

| Crystal | Rows | Ideal ±0.001 | Group ±0.001 | Ideal ±0.01 | Group ±0.01 |
|---|---:|---:|---:|---:|---:|
| L-menthol | 74 | 22 | 8 | 18 | 0 |
| Thymol | 81 | 36 | 22 | 27 | 4 |
| 1-decanol | 20 | 5 | 3 | 4 | 0 |
| Benzyl alcohol | 15 | 2 | 3 | 0 | 2 |
| **Minimum incompatible rows** | **190** | **65** | **36** | **49** | **6** |

Without component 5, Original UNIFAC gives at least **28/158** and **4/158** incompatible
rows respectively. These lower bounds count disjoint conflicts. They do not identify all bad
rows or measure forecast accuracy at the original engineering tolerance. Zero is inconclusive.

For each measured temperature interval and composition stress, split the rectangle into 2 × 8
closed boxes. Use [directed activity bounds](thermal_activity.py) on each, then take their union's
outer interval. One composition box reaches pure liquid at the larger stress. Include the x = 1
limit. Reversing each binary gives a check at 27 grid nodes per rectangle, 10,260 in total.
The expanded temperature uncertainties are used as limits in a sensitivity analysis. No joint
confidence level is assumed.

* If i is definitely colder than j and even its lowest log activity exceeds j's highest,
  the two cannot both fit. A chain of k such ordered rows costs at least k−1 misses. A disjoint
  chain cover counts each row once. A matching-size antichain certifies the optimal count
  for those inequalities. It does not construct a physically feasible crystal curve.
* For arbitrary constant solvent offsets b, a cold-to-warm edge requires b_warm − b_cold
  greater than the cold lower endpoint minus the warm upper endpoint. Keep the strongest
  bound per direction, including negative values. A positive sum around a cycle is impossible
  because the offsets cancel. For m edges with total excess S, a common extra log-error radius
  must be at least S/(2m). The code enumerates simple cycles and reports the strongest mean.
  This test includes comparisons that were individually compatible before adding offsets.

## A different test for a constant energy shift

A constant offset in J/mol scales as 1/T in log activity. Test that hypothesis separately.
Visit each distinct endpoint of the expanded temperature intervals and one midpoint in every
adjacent open interval. At each bath use the strict two-sided brackets and curvature test
from the [three-bath calculation](ROUTE_EXCHANGE.md). This requires rising saturation
composition on each branch. It does not require positive pure fusion heat. Skip unsupported
branches, including brackets reaching pure liquid. The grids cover every change in which
anchors are available. They do not bound every temperature between grid points.

At ±0.001, there are 62 conflicts on 289 comparable boundary tests and 98 on 293 midpoint tests.
At ±0.01 there are 16 and 29, respectively, with the same comparison counts. Many tests share
measurements. These counts cannot be added to the minimum incompatible rows.

For each solvent pair A, B, the allowed energy correction e_B − e_A is
[L_A − U_B, U_A − L_B], using the uncorrected RT ln(x γ) ranges [L, U].
At ±0.01 these two pairs require incompatible constant corrections. Values below are rounded.

| Crystal | A | B | Minimum at bath | Maximum at bath | Gap J/mol |
|---|---|---|---|---|---:|
| Thymol | Benzyl alcohol | 2-cyclohexylethanol | −73.42 at 316.55 K | −410.03 at 273 K | 336.61 |
| Benzyl alcohol | L-menthol | Thymol | 146.21 at 246.90 K | 91.57 at 255.65 K | 54.64 |

The second contrast is independent of the extra component assignment. Examine groups 14 and 20,
ranks 1–2 and 5–6 in increasing **benzyl alcohol** fraction. The result constrains the variation
of a correction along saturation. Composition varies too, so the gap is not a calorimetric derivative.
Neither test excludes errors varying with temperature and composition.
The [simultaneous test](ROUTE_OFFSETS.md) allows a separate linear temperature dependence in
each solvent and checks whether all the pairwise comparisons can hold together.

## Reproduce

From the [private clearing workspace](CLEARING.md#replay) run the absolute path to
`route_order.py --exposed` with `python3 -IB -Werror`. Keep its output private.
From checkout, `python3 -IB -Werror planning/tools/check_research_suite.py --replay clearing-order="$STUDY"`
runs the pinned report with the offline tests. The [decision audit](ROUTE_AUDIT.md) includes
the diagnostic when passed `--study-dir "$STUDY"`. Without private data,
`python3 -IB -Werror docs/delivery/BD-554/test_route_order.py` checks the mathematics against
manufactured controls, including exhaustive subsets of all 120 five-row orderings.
