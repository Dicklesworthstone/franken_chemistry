# Can a supported strip repeat two touches?

**Five of eight idealized CN strips matched the soft and firm peaks of the ordinary
dielectric.** The result depends on an exact, lossless balancing stress chosen
separately for each model. The balancing mechanism has no identified material.
Full-strength pad attraction defeated both of the selected controls. The largest
uncertainties are whether the polar arrangement exists, whether its supports allow
the motion and where the energy in the balancing mechanism goes.

[Static mounting](CENTER.md) · [Ordinary reference](POWER.md) ·
[What an intact crystal can do](PIEZO.md) · [Internal losses](DEBIT.md) ·
[Forecast](TAPPED_FORECAST.md) · [Equations](tapped.py) ·
[Histories](tapped_scan.jsonl) · [Checks](taps.py) · [Scores](taps.json)

All outputs are **Estimated**. The four models in each geometry are alternative
assumptions about the same [cage and nitrile head](AXIAL.md). M and G below
denote MMFF94 and Gasteiger assignments of the atomic charges. Each runs from
the [Q177](center.json) mounted state with the same pressure, restoring spring,
receiver and attraction as the earlier two-touch test. We give the A strip
[its nonlinear crystal stress](NEIGHBORS.md) with its own initial term removed.
The charge response uses the Q156 molecular restraint model held fixed through
this change in crystal stress. This combination is a sensitivity calculation.

## Q200–201 · a touch test and a stricter comparison

Drive for 60 ms with a raised cosine and leave 40 ms at zero. Alternate six
commands starting soft. Leave another 200 ms at zero. Score slots 2–5. Demand
one engagement and release per slot, enough clearance, a firm peak ≥1.50 mm,
a soft one from .70 to 1.15 mm and repeat error ≤.02 mm. Require the final
gap outside attraction and a bound of 10 µm on the free receiver amplitude
from its **position and velocity**. Check for any return to contact during
the last two idle slots. Keep the [earlier criteria](POLAR.md) and field screens.

With the voltages calculated statically for .811 mm and 1.50 mm, all eight
strict motion and idle tests passed. I expected at least one failure.
Firm peaks ranged from 1.508 to 1.531 mm. Soft peaks ranged from .853 to
.859 mm. The soft stroke is where the static settings were least accurate.

Adjust both amplitudes separately for each model. The new comparison requires
all four peaks to match the ordinary dielectric's respective peaks to 2 µm on
the same 10% B surface. The reference peaks are .81103 and 1.67285 mm.
Only the amplitudes were fitted. We compare different trajectories, current
demands and film counts. The fixed-volume 4.2 cm³ examples have 13,500 layers
and free side slip. The 5 cm³ examples have 15,000 layers and 10¹³ Pa/m side
stiffness. The 4.2 cm³ ordinary comparison uses 9,000 layers.

| Active cm³ | Strip | Soft / firm V | Firm mm | Worst peak error µm | Residual bound µm | Peak local MV/m | Match |
|---:|---|---:|---:|---:|---:|---:|---|
| 4.2 | A43 M | 12.46 / 25.11 | 1.6730 | .173 | 8.69 | 4.99 | Yes |
| 4.2 | A43 G | 24.81 / 50 | 1.6673 | 5.57 | 8.82 | 9.97 | No |
| 4.2 | A42 M | 12.54 / 26.12 | 1.6728 | .016 | 9.62 | 5.19 | Yes |
| 4.2 | A42 G | 24.96 / 50 | 1.6155 | 57.31 | 9.30 | 9.97 | No |
| 5 | A43 M | 12.51 / 24.73 | 1.6728 | .037 | 7.71 | 4.92 | Yes |
| 5 | A43 G | 24.90 / 49.38 | 1.6728 | .020 | 7.81 | 9.85 | Yes |
| 5 | A42 M | 12.62 / 25.66 | 1.6728 | .001 | 8.38 | 5.11 | Yes |
| 5 | A42 G | 25.12 / 50 | 1.6398 | 33.07 | 8.27 | 9.97 | No |

All eight still clear the wider task. The three tighter misses use the smaller
Gasteiger moments and reach 50 V. Their failure is specific to the selected
settings and waveform. The model does not establish electrical withstand.

## Q202 · follow both energy directions

| Matched case | Gross mW | Returned mW | Net mW | Source at 95% mW | Into receiver mW | Peak mA |
|---|---:|---:|---:|---:|---:|---:|
| 4.2 A43 M | 40.87 | 35.44 | 5.44 | 7.21 | .225 | 29.68 |
| 4.2 A42 M | 41.96 | 36.43 | 5.53 | 7.35 | .232 | 30.78 |
| 5 A43 M | 44.09 | 38.86 | 5.23 | 7.17 | .213 | 31.00 |
| 5 A43 G | 74.42 | 69.17 | 5.25 | 8.71 | .214 | 25.56 |
| 5 A42 M | 45.36 | 40.03 | 5.33 | 7.34 | .219 | 31.93 |
| Q59 ordinary | 944.65 | 937.23 | 7.42 | 54.28 | .184 | 46.5 |

These powers average the four scored slots. The large apparent advantage at
95% recovery partly comes from cycling less charge through a high voltage.
Giving the strip ideal internal mechanics while charging 2.78 mW of internal
relaxation to the ordinary control also matters. [A separate test](DEBIT.md)
removes this asymmetry. Neither driver is modeled. At matched peaks the
receiver dissipates more in the CN cases. A comparison at equal continuous
mechanical work would be a different experiment.

For the first row the restoring spring starts with 5.899 mJ. It exchanges
up to 4.061 mJ within one slot and ends within 10⁻⁹ mJ of its starting value.
In slot 4 the source delivers 6.336 mJ and receives 5.476 mJ. Viscous losses
in the fixture and receiver total .8394 mJ, compression dissipates .0199 mJ
and opening costs .000096 mJ. The receiver gets .03655 mJ net, already
counted through its own share of dissipation and storage. The large spring
exchange cannot be counted again as output.

## Q203 · separate adhesion and relaxation

Keep the two lowest 95%-cost matches, both A43 M. With fixed commands the
bare, 10% A and 10% B cases all pass. Full B raises the residual bounds to
16.53 and 16.15 µm and both fail. Leave the cover at 10% B and add a relaxing
shear mode. The internal coordinate follows the shear with 5 ms time constant.
The stress equals the added modulus times the difference. Its stored energy
density is half that modulus times the squared difference. The heat rate is
twice that energy divided by 5 ms. The inherited `angular_W` field records this
heat for the strip.

| Additional modulus | Firm mm at 4.2 / 5 cm³ | Heat mW at 4.2 / 5 cm³ |
|---:|---:|---:|
| .025 MPa | 1.6721 / 1.6715 | .234 / .219 |
| .25 MPa | 1.6627 / 1.6589 | 2.242 / 2.111 |
| 1 MPa | 1.6219 / 1.6140 | 7.815 / 7.458 |

I predicted both 1 MPa cases would fail the task. Both passed. Neither
maintained an accurate match to the reference. The .25 MPa heat was also
below the forecast.

## Numerical checks

Differentiate the series force equation, then check it directly using the
original energy functions at every stored sample. Integrate charge work
independently. Count the gap and attraction crossings using event roots and
compare against direct samples. The 20 and 10 µs output grids use 200 and
100 µs maximum solver steps with tighter integration tolerances on refinement.
Across the 30 primary and challenge runs, the peak difference on refinement
was below .00040 µm. The largest slot energy error was below 6.1 × 10⁻¹³ J,
the independent trapezoidal loop discrepancy below 3.1 × 10⁻¹⁰ J and the
force residual below 8.6 × 10⁻¹² N. These statements measure internal
consistency of the specified equations. Q200–203 met 16 of 20 coded
conditions (4, 4, 5, 3).
