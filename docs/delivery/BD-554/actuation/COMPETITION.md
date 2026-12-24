# Does the opposing arrangement still win in a fairer search?

**Yes, in all four comparisons.** The opposing geometry gains most of its advantage
from the radial interaction. Thermal motion erodes that advantage in every case.
The starting sign also persists in 71 out of 72 local searches. This combination
makes preparation history a central uncertainty. It gives no direct information
about the time needed to change orientation.

[Original restricted comparison](FREE.md) · [Matched forecast](FAIR_FORECAST.md) ·
[Vibration forecast](VIBRATION_FORECAST.md) · [Direct electromechanical test](PIEZO.md)

## Q188 · disable one effect at a time

Take the best opposing and polar Q187 arrangements at their own relaxed geometries.
Divide their difference into the screened electrostatic and radial terms. Negative
means the opposing arrangement has lower energy. In units of kBT per molecule at
298.15 K, the MMFF94-charge result is **−5.210 radial + .010 electrical**. Under
Gasteiger it is **−5.240 radial − .065 electrical**. Switching charge estimates
on the same positions retains the sign. Substituting the simple 12–6 term without
moving any molecule cuts the total advantage to 3.48–3.62. The radial energy
includes both attraction and repulsion. These numbers do not identify a specific
chemical bond or prove that an electrostatic contribution is always small.

## Q189–191 · let a polar packing change its mind too

Give two molecules the full 15 homogeneous degrees of freedom. Hold one centered
and fixed as a coordinate convention, allow relative translation and rotation,
and vary the three lattice vectors in all components. Prepare nine matched
centroid and cell choices for each charge model. Seven come from the doubled polar
lattice, two from the 011 and 110 inverted minima. For each choice test both
initial signs with exactly the same displacement (.14 Å) and rotation (.17 rad)
of the second molecule. Repeat with both pair laws and both charge models.

All 72 attempts reach positive-curvature stationary cells. The largest residual
in normalized coordinates is 9.93 × 10⁻⁷ and the minimum curvature over all
72 is .521 in that metric (7 Å translation and 2 rad turn per coordinate).
Every endpoint has a second independent energy sum. The initial conditions,
backtracking descent, Hessian step checks and individual records are in
[the search](fair_scan.py) and [its raw trace](fair_scan.jsonl).
[Replay and score](fair.py) · [Results](fair.json)

P denotes half the magnitude of the sum of unit dipole axes. Classify P ≥ .80
as polar and P ≤ .20 as compensating. These thresholds are stated before the
search. The one intermediate cell has P = .213, from 12–6 with Gasteiger charges.
It is above the two extreme classes in potential energy. In the other 71 starts
the initial class survives. All four best compensating cells have P < 10⁻⁸.
A favorable field gets **the full isolated moment** on the polar side even when
P is less than one. The last column divides the absolute energy gap by that
generous 10 MV/m scale.

| Law and charges | P at polar minimum | Best polar | Best compensating | Gap / field bias |
|---|---:|---:|---:|---:|
| Buffered, MMFF94 | .963 | −19.075 | −24.209 | 158 |
| Buffered, Gasteiger | 1.000 | −18.540 | −23.844 | 325 |
| 12–6, MMFF94 | .936 | −22.335 | −25.477 | 97 |
| 12–6, Gasteiger | .850 | −20.288 | −23.049 | 169 |

The best polar buffered result improves by only .067 kBT in the first charge
model and stays unchanged in the second. I expected at least .50. Equal
dimensionality and common starts address one source of bias. All starts still
derive from the same small family of geometries. This is a local challenge to
a proposed packing, with no global structure prediction.

## Q192–193 · allow larger repeats and estimate the thermal preference

For each of the eight extrema build the 12 × 12 complex rigid force matrix,
including the geometric curvature of rotations, real-space pair couplings,
and reciprocal Ewald contributions at each shifted wavevector. Vary the
periodic grid through N = 2, 4, 6, 8 along each axis. Omit only common translations
at the origin. Check one alternating mode per example in an independent explicit
four-molecule calculation. The maximum absolute stiffness difference is below
7.86 × 10⁻⁸ kBT/Å², scaling angles by 3 Å. Changing the representative image of
the second site also has to change only the phases of off-diagonal blocks.

All eight examples stay positive in these tests. At N = 8 the softest sampled
curvatures span .652–2.063 kBT/Å². To compare thermal weights, use the
classical harmonic integral about the respective static cells. In thermal units
per molecule, for a two-molecule cell the change to the gap is

    (1 / 4N³) Σk log[det′ Hcomp(k) / det′ Hpolar(k)].

The factor includes ½ from the Gaussian integral and ½ for the two sites.
Rigid masses, inertia factors, angle scaling and all common integration constants
cancel. Evaluate determinants as sums of log eigenvalues. Compare against the
potential difference with the same convention, compensating minus polar.

| Law and charges | Potential gap | Thermal shift | Corrected gap | Absolute shift change from N = 6 to 8 |
|---|---:|---:|---:|---:|
| Buffered, MMFF94 | −5.133 | +1.233 | **−3.901** | .00171 |
| Buffered, Gasteiger | −5.304 | +1.473 | **−3.831** | .00059 |
| 12–6, MMFF94 | −3.142 | +.513 | **−2.629** | .00056 |
| 12–6, Gasteiger | −2.762 | +.451 | **−2.311** | .00099 |

[Nyman and Day](https://doi.org/10.1039/C5CE00045A) motivate checking vibrational
selection in molecular crystals. Here all four are **Estimated**, with static
volume and harmonic rigid motion. Convergence across these grids says little
about molecular flexibility, anharmonicity, defects, thermal expansion, disordered
phases or errors in the force laws. The small oscillations do not sample a
reversal.

## Q194–195 · order and response are different observables

Average the inverse wave matrices for the local covariance. For angular covariance
Σ, the quadratic correction to a unit axis n is ½[Σn − tr(Σ)n]. The largest
single-axis standard deviation is .079 rad. Net polar P drops by less than
.005 in absolute units. The equal opposing cells still cancel within 10⁻⁴.

At uniform fixed strain use the 9 remaining internal coordinates. Let M map
them to a change in cell dipole in SI units. With H in thermal units, the
incremental susceptibility is M H⁻¹ Mᵀ/(ε₀ Vcell kBT). The largest eigenvalue
ranges from .00414 to .04188, excluding any background. It is positive even
in the cancelling examples. Releasing relative translation increases it by as
much as 15.2%. The largest extra quadratic alignment energy at 10 MV/m is
1.40 × 10⁻⁶ kBT per molecule. A measurable dielectric response alone could
therefore leave linear mechanical output absent.

[Wave solver](lattice_pair.py) · [Analysis](vibration.py) · [All grids](vibration.json) ·
[Strain and electrical reciprocity](PIEZO.md)

Q188–195 met 29 of 40 coded conditions (5, 2, 3, 2, 3, 5, 4, 5).
