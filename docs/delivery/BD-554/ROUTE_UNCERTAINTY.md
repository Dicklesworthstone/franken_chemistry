# Shared errors in paired heat and vapor comparisons

Run `python3 -IB -Werror docs/delivery/BD-554/route_uncertainty.py` from the checkout with one JSON object
on standard input. This offline research calculator takes already corrected readings. Keep specimen and
calibration records private. It supplies conditional bounds, with no admission or population guarantee.

## A shared drift that defeats a corner search

Here the same drift moves two readings in opposite directions. All four nominal values are 1 Pa.
The synthetic records illustrate the effect even with no individual reading errors.

```json
{
  "operation": "log_ratio",
  "support": "simultaneous_box",
  "rows": [
    {"role":"M_cold","event":"mc","specimen":"M1","unit":"Pa","value":"1","individual":"0",
     "offset":{},"gain":{"drift":"0.1"},"censored":false},
    {"role":"T_cold","event":"tc","specimen":"T1","unit":"Pa","value":"1","individual":"0",
     "offset":{},"gain":{},"censored":false},
    {"role":"M_warm","event":"mw","specimen":"M2","unit":"Pa","value":"1","individual":"0",
     "offset":{},"gain":{},"censored":false},
    {"role":"T_warm","event":"tw","specimen":"T2","unit":"Pa","value":"1","individual":"0",
     "offset":{},"gain":{"drift":"-0.1"},"censored":false}
  ]
}
```

The contrast is `ln[(M_cold × T_warm)/(T_cold × M_warm)]`. For normalized drift `s` in [−1, 1],
the ratio is `1 − 0.01s²`. Both corners give 0.99, but at zero drift the ratio is 1.
The calculator returns a log interval from about −0.01005034 through zero and an unresolved sign.
This contrast is dimensionless. Its heat interpretation requires the state and fugacity conditions
in the [cooling route proposal](../../../planning/idea_wizard/COOLING_ROUTE_PHYSICS.md).

## Input contract

For `heat_difference` use the four roles `A_heat`, `A_mass`, `B_heat`, `B_mass`. Supply signed
heat into each specimen in J and the corresponding positive mass in g. Use one declared mass basis
throughout. The contrast is `A_heat/A_mass − B_heat/B_mass` in J/g. For example, 110 and 100 J at
10 g each, with a common ±5 J zero and ±1 J per reading, give [4/5, 6/5] J/g. Replacing the common
zero by two separately bounded zeros widens the result to [−1/5, 11/5] J/g.

Each row carries an event ID unique within the comparison, specimen ID, role, unit, nominal value,
nonnegative individual error radius and two maps of signed calibration effects. Values are strings of
decimals or fractions. IDs use ASCII letters, digits, dots, hyphens or underscores. A repeated source
name denotes the same normalized nuisance in [−1, 1] in every row. Each reading is its nominal value
plus the signed offset contributions in reading units, plus the nominal value times the fractional gain
contributions, plus its individual bounded error. A shared gain multiplies the nominal reading only.
Budget any additional products of errors explicitly before using this affine model. Reuse of an ID
across offset units or across gain and offset roles is refused.

The box contains all simultaneous nuisance assignments. It makes no statistical independence claim.
An individual confidence interval needs a justified joint interpretation first. Censoring, absent
positive lower bounds for masses or fugacity, and duplicate events stop the calculation. The caller
must establish assay validity, matching of hardware and trial support, and calibration provenance.

## How the calculation preserves shared errors

Multiply the affine expressions exactly and collect equal monomials before taking bounds. A square
lies in [0,1], while each other nonconstant monomial lies in [−1,1]. Dividing by a positive denominator
enclosure is conservative. For the logarithm, first subtract the nominal ratio times the denominator
from the numerator. This cancels a common scale exactly. Intersect the resulting ratio range with
the positive product bounds, then round outwards through the logarithm. Heat bounds are rational
strings. The log bounds use decimal strings. An interval touching zero is unresolved. A surviving
overlap may reflect slack in the bounds. Establish actual ambiguity with an explicit feasible witness.

The JSON trace lists the input digest, arm and event IDs, source coefficients, collected residual
terms and denominator bounds. Run `python3 -IB -Werror docs/delivery/BD-554/test_route_uncertainty.py`
to replay the example, the heat comparison and the refusal cases without private records.
