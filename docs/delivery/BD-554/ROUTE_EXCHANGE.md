# Which part of the solvent prediction failed?

Run `python3 -IB -Werror route_exchange.py` for a synthetic calculation.
From the [private clearing archive](CLEARING.md#replay), run the script by absolute path
with `--exposed` to repeat the comparison below. This verifies the original projection,
forecast and pure inputs. No parameter was fitted. All calculations are Estimated.

## The cold bath rules out a shared fusion correction within the assumed brackets

Use all three planned baths and both composition stresses from the [exposed binary
study](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2015.12.048.html). For each solute,
compare the solvents at the same temperature. The same pure crystal requires **one**
solid chemical potential, however complicated its heat capacity. At each saturation point,
the liquid model supplies an interval of RT ln(x γ). Subtract the smallest upper endpoint
from the largest lower endpoint and truncate at zero. A positive gap excludes every common
solid reference. Half that gap is the smallest equal extra allowance in J/mol on each
solvent that permits contact, with independent shifts of either sign.

| Solute | Bath K | Supported solvents | Gap at ±0.001 | Gap at ±0.01 | First common x error radius |
|---|---:|---:|---:|---:|---:|
| L-menthol | 281.15 | 3/3 | 62.48 | 16.42 | 0.01319 |
| Thymol | 281.15 | 2/3 | 223.99 | 41.59 | 0.01205 |
| L-menthol | 285.15 | 3/3 | 6.01 | 0 | 0.00217 |
| Thymol | 285.15 | 2/3 | 0 | 0 | 0 |
| L-menthol | 293.15 | 3/3 | 0 | 0 | 0 |
| Thymol | 293.15 | 3/3 | 0 | 0 | 0 |

Gaps are in J/mol. At 281.15 K the binding pair for menthol is benzyl alcohol above n-decane.
For thymol it is 1-decanol above benzyl alcohol. The n-decane branch for thymol has no
two-sided temperature bracket at either colder bath. Each missing comparison has an explicit
refusal. A two-solvent contradiction suffices, while two-solvent agreement leaves the third open.
Of 36 solvent windows, 32 have support. Seven of 12 intersections survive on their stated domains.

The exposed replay reverses the species order in each binary, evaluates 257 points per supported
window (8,224 in total), and separately checks 19 compositions realizing the surviving intersections.
It also solves each of 56 ordered-pair inequalities before comparing all 12 overlap thresholds.
This tests the implementation under the same archived UNIFAC parameters. It cannot test those
parameters independently.

The last column uses the reported temperature limits and widens each supporting x endpoint
independently. The search checks monotonicity over the entire ±0.02 domain and bisects 36 times.
Zero means the brackets already overlap before extra x uncertainty. The values estimate sensitivity,
without assigning probabilities to measurement errors or assuming the threshold is an instrument spec.
The strongest inference is conditional. Check polymorph identity, pressure, solvent purity,
equilibrium and the true composition error in each limiting pair. A different solid, experimental
bias or incorrect liquid interactions can break the comparison. This is a post-reveal diagnostic.
The new analysis leaves every archived forecast untouched.

The [full branch test](ROUTE_ORDER.md) uses all 190 exposed binary observations, including
the original floor-only rows. It tests both constant log-activity and constant energy corrections.

## Compare the same crystal in three solvents at 293.15 K

At 293.15 K and 101 kPa, assume the same pure thymol crystal and rising liquidus
branches. With the same mole-fraction standard, equilibrium requires one common
RT ln(x γ) for all saturated solutions. The alcohol-to-alkane excess transfer is
RT ln(γ_decane/γ_decanol) = RT ln(x_decanol/x_decane). All terms use the respective
saturation compositions. Substituting infinite dilution would change the question.

The [exposed data](CLEARING.md) give +3.123 to +4.952 kJ/mol at ±0.01 in x.
Ideal mixing gives zero. To check the original UNIFAC parameters without choosing
a composition after seeing the result, propagate the entire bracket in each solvent.
The residual for the pair is the difference between their RT ln(x γ) intervals.
It runs from −487.5 to +558.9 J/mol. Keeping x in both factors captures its dependence.

For 1-decanol, benzyl alcohol and n-decane together, intersect all three activity
ranges. The last column subtracts the locked constant-fusion prediction from the
intersection. Every energy is in J/mol relative to the pure liquid.

| Solute | Assumed x error | Common RT ln(x γ) | Common minus frozen fusion |
|---|---:|---:|---:|
| Thymol | ±0.01 | −2549 to −2189 | −990 to −630 |
| Thymol | ±0.001 | −2470 to −2264 | −911 to −705 |
| L-menthol | ±0.01 | −935 to −794 | +24 to +164 |
| L-menthol | ±0.001 | −908 to −824 | +51 to +134 |

These are post-reveal sensitivity ranges. Every surviving intersection has a simultaneous
composition witness. The opposing residual signs exclude one common additive shift
for both solutes under the stated assumptions. The results cannot distinguish a
solute-specific liquid-model error, a pure-state error or incorrect solid identity.
A useful independent test would measure the crystal-to-liquid free energy for each
identified polymorph at this temperature. No correction enters the forecasts.

The [binary curvature calculation](thermal_crystal.py) checks each of 64 subintervals
per bracket. Positive curvature makes ln(x γ) increasing because its derivative is
(1−x) times the second derivative of g_mix/RT. This floating-point check is local
to the bracket. A nonpositive lower bound stops the comparison. Neither global phase
stability nor simultaneous experimental coverage follows.

## Check the sign and standard state independently

One synthetic tag has three orientations with energies in RT units. The two lists
are (0, 1, 2) and (2, 3, 1), each shifted by x/2. The unchanged orientation count
cancels. With Z the sum of Boltzmann weights, the full transfer divided by RT is

```text
ln(Z_alcohol/Z_alkane) + ln(ρ_alkane/ρ_alcohol) + ln(x_alkane/x_alcohol)
```

Here ρ is total molar density. Subtract just the ideal mole-fraction term for
the desired excess. One density term converts insertion to the mole-fraction
standard. Forward and reverse exponential averages, direct partitions and integration
of the mean energy derivative give the same result. Independent spectators cancel
at all three tested sizes. The toy density and energy choices give +2.235 to +2.381
kJ/mol on the exposed brackets. This misses the magnitude despite the correct sign.

The sampling diagnostic assumes a stationary chain that refreshes from equilibrium
with probability p and otherwise stays put. Its variance inflation is 2/p−1.
Require common probability mass ≥0.1 and at least 100 effective steps times overlap.
These are illustrative design checks. The averages use exact populations.
No trajectory was run. Physical prediction requires independently frozen interactions,
measured phase and density support, autocorrelation and system-size checks.
