# When every solvent pair fits but the solvents disagree

For L-menthol, all six solvent pairs separately allow a constant plus a term linear in temperature
in each solvent's chemical potential. **No single choice works across the solvents** at an assumed
±0.001 error in each liquid mole fraction. Five comparisons suffice to see why. The discrepancy
disappears at ±0.01. Even the large constant-offset failures for thymol allow a linear explanation
at both stresses.

These are **Estimated, post-reveal** tests on the [same clearing study](CLEARING.md#replay).
They leave the failed forecast and its parameters untouched. Zero new independent measurements
were acquired. The actual composition error and the cause of the discrepancy remain unknown.

## What the five comparisons test

Assume equilibrium at the reported 101 kPa, the same pure crystal of a given solute in every
solvent, and an increasing saturation composition on each branch. At each temperature T, the
chemical potential of that crystal relative to the pure liquid must be common across solvents.
Let the [bracketed group calculation](ROUTE_EXCHANGE.md) for RT ln(x γ) in solvent j be
[Lⱼ, Uⱼ], in J/mol. Allow an additive error eⱼ(T) = aⱼ + bⱼ T, different in each solvent.
This includes a constant enthalpy and entropy offset at fixed composition. Along saturation
the composition also varies, so a fitted slope would not identify a partial entropy.

Allow another r J/mol at each endpoint. A common value exists at this bath precisely when every
corrected lower limit is at most every corrected upper limit. For j and k distinct this gives

    Lⱼ − Uₖ + (aⱼ − aₖ) + T (bⱼ − bₖ) ≤ 2r.

The common crystal value can vary freely from bath to bath. Even this relaxation fails for
L-menthol at the smaller stress. Multiply the following inequalities by the indicated weights
and add. Group and rank locate each anchor in ThermoML, counting from one in increasing **menthol**
fraction within the group. Each bath is a calculation temperature, which can differ from the
reported temperatures of both anchors.

| Bath K | Lower solvent, group/rank | Upper solvent, group/rank | Lⱼ − Uₖ J/mol | Weight |
|---:|---|---|---:|---:|
| 259.30 | n-decane 16/2 | benzyl alcohol 13/5 | −33.610612 | 375625/1576006 |
| 278.80 | 1-decanol 11/3 | n-decane 16/10 | −1.397063 | 13268/788003 |
| 280.70 | benzyl alcohol 13/9 | n-decane 16/11 | 62.310659 | 632853/1576006 |
| 308.85 | n-decane 16/21 | 1-decanol 11/13 | −57.785998 | 141882/788003 |
| 311.95 | 1-decanol 11/14 | benzyl alcohol 13/19 | −23.357633 | 128614/788003 |

The weights sum to one. For each solvent both its total signed weight and its signed
temperature-weighted sum vanish. This eliminates **every** a and b, leaving about
2.770044 ≤ 2r. A simultaneous choice of offsets attains **r = 1.385022 J/mol** to the
shown precision. Omitting the post-reveal 2-cyclohexylethanol assignment gives the same bound
on the same grid.

Five is the fewest directed comparisons that can establish this contradiction on this grid.
With at most four positive weights and at least three participating solvents, some solvent must
have just one incoming and one outgoing comparison. Cancellation requires equal weights and
identical bath temperatures on those edges. Replace the two edges by the direct comparison
at that bath. Its gap is at least their sum because U ≥ L at the intermediate solvent.
A return to the same solvent has nonpositive sum and can be dropped. After renormalizing,
repeat until a two-solvent contradiction remains. Every two-solvent problem here is feasible.

**What to remeasure.** Recheck those ten compositions with independently calibrated preparation
and liquid assays. Record covariance, thermometer offsets, pressure, solvent purity and crystal
identity. Approach equilibrium from both directions. Direct activity measurements at the five
baths would separate an error in the liquid calculation from one in the saturation brackets.
These rows were selected after reveal. A predictive test requires a separately held study.

## How much extra endpoint allowance is required?

Each row uses one crystal and one symmetric mole-fraction stress. Values are J/mol rounded to
three decimals. A zero means that the tested inequalities can be satisfied with no extra widening.
The three columns restrict e to a constant energy, a constant change to ln γ (energy proportional
to absolute temperature), or their sum.

| Crystal | ±Δx | Fixed energy | Fixed log activity | Affine energy |
|---|---:|---:|---:|---:|
| L-menthol | 0.001 | 7.175 | 7.133 | 1.385 |
| L-menthol | 0.01 | 0 | 0 | 0 |
| Thymol | 0.001 | 156.603 | 167.527 | 0 |
| Thymol | 0.01 | 84.153 | 93.118 | 0 |
| 1-decanol | 0.001 | 0 | 0 | 0 |
| 1-decanol | 0.01 | 0 | 0 | 0 |
| Benzyl alcohol | 0.001 | 41.532 | 42.621 | 0 |
| Benzyl alcohol | 0.01 | 13.661 | 14.696 | 0 |

Holding all 2,356 L-menthol comparisons fixed, the affine model is excluded at ±0.0014968
and survives at ±0.0014969. This is a conditional sensitivity bracket. It gives neither the
study's metrology nor a confidence interval. A surviving model could violate the separate
[positive fusion heat test](ROUTE_ORDER.md), thermodynamic consistency away from saturation,
or constraints at temperatures between the sampled baths.
The [paired-branch calculation](ROUTE_RECIPROCITY.md) ties both components of each binary to
a common liquid Gibbs energy and derives a conditional prediction for calorimetry.

## Numerical scope and replay

* Use all 190 observations on 12 branches. Test every expanded temperature endpoint and one
  midpoint of each intervening interval. For each branch take the largest x−Δx strictly below
  the bath after temperature expansion and the smallest x+Δx strictly above. Require both
  anchors, an interior binary interval and positive liquid curvature over the interval.
  The output counts unavailable branches. Each stress has 582 comparable crystal and bath
  combinations and 5,120 directed inequalities. Many comparisons reuse observations.
* Round floating-point energy limits outward to integer μJ/mol and express temperatures in mK.
  Only the finite rational problem is solved exactly. The optimizer fixes the first solvent
  as the reference and removes dependent columns. It checks the returned offsets against every
  inequality and independently checks that nonnegative weights cancel all free terms and
  give the same optimum. The signed radius can be negative, recording slack between distinct
  solvents. The required physical widening is floored at zero.
* A separate numerical check reversed the liquid component order, differentiated extensive
  excess Gibbs energy with a four-point centered stencil and solved the unrounded problems
  with HiGHS. All 38 simultaneous and 120 pairwise signed optima agreed within 0.00000085 J/mol.
  This checks the calculation using the same liquid parameters. It supplies no physical evidence.

Run `python3 -IB -Werror docs/delivery/BD-554/test_route_offsets.py` for synthetic controls.
From the private clearing workspace run the absolute path to `route_offsets.py --exposed`
with `python3 -IB -Werror`. Keep the output private. For the pinned comparison use
`python3 -IB -Werror planning/tools/check_research_suite.py --replay clearing-offsets="$CLEARING"`
from checkout. The [decision audit](ROUTE_AUDIT.md#reproduce) includes both exposed solvent tests.
