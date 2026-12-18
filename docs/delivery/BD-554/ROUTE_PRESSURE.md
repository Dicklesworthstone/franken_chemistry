# Can one rounded density grid hide every pressure contrast?

Yes, under the [published-digit sensitivity assumptions](BATH.md#could-rounding-alone-hide-the-pressure-signal).
The control uses the original two private studies. With the files in place as described in
[the replay instructions](BATH.md#try-the-pressure-calculations), run the absolute path to
`route_pressure.py` from the private directory. For public counterexamples run
`python3 -IB -Werror test_route_pressure.py` here. No Cp outcome enters the calculation.

## Independent reconstruction

At each pressure, form a table of molar volume in m³/mol by composition and temperature.
Project out the residual that is nonlinear in **both** axes. Equivalently the result has
the form a(x) + b(x) T + c(T) + d(T) x. Its second temperature differences are affine
in composition. All composition chord contrasts of those differences vanish, even if
the individual second differences are nonzero.

Alternate this projection with clipping inside the volume intervals. Floating point
only supplies a candidate. Project again in exact rationals, invert to density and
require strict membership in all 188 open rounding cells and nondecreasing density
under compression. Check exact zero for each of the 744 pressure contrasts.
The maximum change is below 0.04951 kg/m³ for both studies. The archived linear program
gives a different witness. Neither set estimates the instrument readings.

## Independent design check

Rebuild each pressure trapezoid in Pa. Key the coefficient of 1/ρ by feed, temperature
and pressure within each paper. Combine adjacent temperatures before varying the errors.
Each paired design cancels one shared temperature. The Cp coefficients have total
absolute weight four, giving a strict threshold of eight times the per-reading error
when comparing two uncertain responses.

All 744 exact midpoint values match the frozen enumerator. For each scenario move each
independent density to the extreme minimizing the signed contrast. This leaves a sum
of reciprocals in one shared offset. Bound that function on each subinterval with
its midpoint value, derivative and a lower bound on its second derivative. Report
overlap only with an explicit offset at or below the threshold. Subdivision exhaustion
stops the calculation. The archived calibration digest and all per-panel counts match.

| Independent density error (kg/m³) | Cp error (J/mol/K) | Separated of 744 |
|---:|---:|---:|
| 0 | 0 | 744 |
| 0.05 | 0 | 0 |
| 0.04 | 0 | 4 |
| 0.005 | 0.01 | 104 |

All four scenarios allow a shared additive density offset of ±0.65 kg/m³.
These post-reveal calculations assess resolution of the specified finite differences.
They cannot establish the true pointwise derivative or validate the cooling route.
