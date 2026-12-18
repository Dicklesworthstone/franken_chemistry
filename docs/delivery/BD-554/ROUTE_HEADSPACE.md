# Can four vapor measurements resolve a heat difference?

Run `python3 -IB -Werror route_headspace.py` with a private JSON object on standard input.
See `test_route_headspace.pilot()` for a synthetic schema. Read `stop` before using a report.
The two arms may be M, T or pure liquid C. M and T name the crystal in the saturated
starting bed. C is 1-decanol. Use only carrier-specific calibration with positive bounded
readings at 281.15 and 293.15 K. Pure C requires its own phase evidence.

For each gas sample, record the five mole fractions including water and inert gas, pressure
in Pa, compressibility Z, headspace in mL, carrier fugacity coefficient, assay and standard.
Use the same 100,000 Pa standard at a total pressure of 101,000 Pa. The nominal carrier
fugacity is y × P × φ plus a signed correction in Pa. Gas inventory uses yPV/(ZRT).
Include sorption in the upper loss budget. This demonstration limits loss to 1 mg and
water to 2 mg. Those caps are illustrative screening rules. All remaining uncertainty,
including depletion, pressure, sorption, water, matrix and blank drift, must be covered
in the supplied simultaneous bounds. Neither small volume nor a raw detector area proves
the correction. If evidence is missing use matched preparation calorimetry.

The [error ledger](ROUTE_UNCERTAINTY.md) internally calls the first and second slots M
and T. Read the actual pair and arm in the measurement log. The common relative scale
multiplies the entire corrected signal, including its errors. It cancels exactly, but
the lower signal must still exceed the detection limit. A nonzero common scale requires
one calibration ID across all four readings. For different calibrations, set that scale
to zero and include each calibration's uncertainty under its own signed source ID.
Raw numbers use up to 32 characters. The converted fugacities retain their exact
rational values even when the product is longer. Signed gain and offset maps
allow temperature-specific drift. A drift with opposite slopes can put a log extremum
inside the calibration interval. The error bound includes that possibility.

At coefficient A = 46.70644013 J/g, four independent ±1% errors give a log-derived
heat error up to 1.86832 J/g. For a 1 J/g budget the ratio factor is exp(1/A) or
1.02164117. Solve 2A ln[(1+e)/(1−e)] = 1 for a limiting relative error of 0.535253%
per reading. These are design sensitivities, separate from measured precision.
`residual_precision` describes the additional independent multiplicative uncertainty
that fits after other errors. `minimum_reduction_J_g` gives the overrun, with strict
inequality required to pass. The output describes feasibility under the supplied bounds.
