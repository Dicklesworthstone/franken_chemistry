# What a longer stroke path buys after ideal stress cancellation

**A conditional static result.** With free sliding, a 67.5 mm active length
and 4.20 cm³ can put the model receiver through 1.5 mm within both electrical
limits. With a sliding stiffness of 10¹³ Pa/m the same volume misses. At 5 cm³
a 75 mm example clears the limits for the four combinations of strip width
and charge assignment. The most expensive assumption in all four searches
is a mechanism that cancels each material's own initial stress. No mechanism
or physical material has earned that assumption.

[Intermolecular cost](NEIGHBORS.md) · [Forecast](CENTER_FORECAST.md) ·
[Mechanics and electrical balance](centering.py) · [Sweep](center.py) ·
[Full receipt](center.json) · [Crystal without compensation](FREE.md)

## How the boundary conditions changed

Near γ = 0, q = ln(1 + γ²)/2 ≈ γ²/2. After granting cancellation of the
term linear in q, the crystal cost starts as Cγ⁴/8. That favors centering
the excursion about zero and dividing a given displacement by a larger active
length. At fixed active volume V, raising the length L also reduces loaded area
A = V/L. For a fixed force this raises the required stress.

The [original geometry](AXIAL.md) and electrical model of Q156 remain in force.
We include the additional relaxed A cost as well as the structural extension
cost. The 518.52 N/m return spring can start compressed by bA/K so it initially
helps against the 50 kPa preload. Solve the zero-voltage mounted state first.
At a further displacement x the material has to supply

    τmechanical + 50 kPa − b + (Kx + Ffixture(x))/A.

Recover the local field from the polarization and capacitance slopes, then
the voltage with the passive layers. Require a positive total tangent, positive
initial layer tangent, monotonically rising command, admissible strain and disk
motion, peak local field ≤ 10 MV/m and voltage ≤ 50 V. All field and voltage
limits here are **model screens**, with no electrical qualification. The
receiver's 1.5 mm is smaller than the full stack motion because of the gap and
compliance. Cubic Hermite interpolation of T(q) uses the relaxed slopes and
curvatures at |γ| = 0, .08, .10. Eight new relaxations at .02 and .05 differ in
added stress from the interpolation by at most .00149 kPa.

At the old 45 mm and 4.2 cm³ the MMFF94 charge cases already pass with no
bias assistance. I expected both charge assignments to fail. Exact centering
reduces the required voltage in all eight tests but the four Gasteiger cases
still need 53.96–67.33 V. At that length no common sampled offset works under
both charge assignments and both strip widths, even at free slip.

## Search results

Search L = 40–90 mm in 2.5 mm steps and b = 0–50 kPa in .25 kPa steps.
The optimum minimizes the highest voltage across A42, A43 and both charge
assignments. Each combination gets its own command and **its own exact**
−T(0)q compensation. A common length and spring offset therefore say nothing
about the feasibility of one physical controller or one compensator.

| Active volume | Sliding stiffness (Pa/m) | Best L | Bias | Films | Area | Worst V | Peak MV/m | Passing grid points / 4,221 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 4.20 cm³ | 0 | 67.5 mm | 39.75 kPa | 13,500 | 62.22 mm² | 45.76 | 9.127 | 866 |
| 4.20 cm³ | 10¹³ | 70 mm | 37.00 kPa | 14,000 | 60.00 mm² | 50.89 | 10.150 | 0 |
| 5.00 cm³ | 0 | 70 mm | 40.50 kPa | 14,000 | 71.43 mm² | 40.55 | 8.086 | 1,758 |
| 5.00 cm³ | 10¹³ | 75 mm | 38.50 kPa | 15,000 | 66.67 mm² | 45.41 | 9.056 | 1,042 |

The first row uses 22.17–45.76 V across the four models. At the selected
length, b from 27.25 through 46.25 kPa passes on the grid. This is a shared
budget, with active stack volume only. No space for a compensator, stack
terminations, driver, cooling, connection to the receiver or housing is
in that number. The finite sliding faces still need the
[separate interface tests](SURFACE.md).

## Where the outward work comes from

All quantities below are **Estimated**. The first row starts with a spring
offset of 4.77 mm, storing 5.899 mJ. During the stroke it releases 3.715 mJ.
The preload takes 5.811 mJ. The pad, contact, series compliance and receiver
store another 1.608 mJ, including **0.933 mJ at the receiver**. The layer
internal energy rises by 1.109–4.741 mJ, depending on the model. Thus the
electrical work is 4.813–8.445 mJ on that leg. Integrating terminal voltage
against displacement charge at 1,024 increments closes the full balance to
within 2.67 × 10⁻⁷ mJ across all 16 examples, including the failed design.

The spring release is almost four times what reached the receiver. A repeat
has to restore the spring. Even the ideal balancing term alone exchanges
a range of 15.40–49.70 mJ within the first row's excursion. The small net
endpoint change conceals this exchange. The calculation assumes conservative
storage throughout. It gives neither a cycle efficiency nor a loss budget.

## What precision does the assumption require?

With all choices held at the grid optimum, add the same residual δT q after
each model-specific cancellation. At 4.20 cm³ and free slip the sampled
passing interval spans −.20 to +.20 MPa. With finite stiffness it spans
−.20 to −.05 MPa, excluding the original optimum at zero residual. The
5 cm³ cases reach +.43 and +.24 MPa respectively. **−.20 MPa is the grid
edge**. These are samples, with no lower transition located. Omitting the
separate axial extension term changes the worst voltage by at most .181 V.

Q176–179 scored 3, 5, 5, 5 out of five each. The recorded Q179 comparison
with 1% of 123 MPa deserves no predictive credit. A positive pass anywhere
on this grid satisfies that upper bound by construction. The decline at
+.50 MPa and the measured spread of the *computed* passing points are more
informative. The model still requires cancellation accurate to a fraction of
an MPa on top of tens to hundreds of MPa, and the different charge estimates
give different zeroes.
