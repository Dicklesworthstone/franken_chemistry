# Align the three contacts · Q114–116

[Decisions](README.md) · [Near conformers](NEAR.md) · [Cage experiment](CAGE.md) · [Replay](REPLAY.md)

**The attachment geometry defines an axis of its own.** Orienting each molecule by that axis
rescues the whole artificial mixture on voltage. The price is a different composition, a very
tight angular tolerance and a sizable resistance at finite displacement. The following estimates
assume the scaffold can choose and hold the contact orientation. That is an open chemistry problem.

## Q114 · where the zero comes from

Take any three non-collinear midpoint contacts. They lie in a plane, even if the rest of the
molecule sticks out. Subtract their centroid and call their positions r. Give the unit normal n
the sign closest to the previously used nitrile-to-tail axis. For a transverse unit vector t,
the simple shear target at each contact has derivative n(t·r). A rotation with generator

    Ω = n tᵀ − t nᵀ

gives exactly that displacement, since n·r = 0. It changes no internal distance at first order.
For a uniform external field in direction t the corresponding derivative of the transverse
dipole is t·Ωμ = −n·μ. The compensating junction therefore has zero isolated linear shear cost
and a charge slope fixed by its projected permanent moment. Flip it relative to the host as in
[Q108](NEAR.md). The resting contributions can cancel while the two slopes add.

I tested this identity with the relaxed Cartesian response of all 96 retained Near starts.
The 77 that passed the original thermal and contact tests get equal weight. The model retains
500 k₀ springs, uniform roll, the original mass density and both charge assignments. No dipole
sign entered the choice of the normal. For those 77 starts,

- 72 project positively under both charge conventions. The median MMFF94 projection drops
  from 15.11 D along the old axis to 8.72 D. In 49 cases the two axes differ by over 40°.
- The largest computed residual shear modulus is 0.00153 Pa. The charge identity closes to
  3.0 × 10⁻⁹ mC/m². Both are numerical residuals. This statement concerns three point springs
  on an isolated body. A torsion, a fourth contact or an entire surrounding medium can resist
  this motion.
- 52 pass all four original linear screens in both conventions. These require core width
  ≤0.30 rad, contact width ≤1 Å, |e| ≥10 mC/m² and |d| ≥5,000 pm/V. No conformer frequency,
  lifetime or thermodynamic occupation follows from these counts.

## Q115 · how much alignment?

Use the [same load increment](NEAR.md), two passive films and shared shear and active field.
Place each normal on a cone of the stated half-angle with azimuth uniform about the ideal axis.
Average roll independently. The columns of voltages hold the junction fraction at 43.845%.
The last column instead searches 0.1% through 99.9% by 0.1 percentage point for a **single**
fraction that meets both the 50 V and the 5% resting imbalance tests under both assignments.
Imbalance divides the absolute mean by the mean of the absolute contributions, including the host.

| Cone | Junction cost in mixture | MMFF94 | Gasteiger | Fractions clearing both tests |
|---:|---:|---:|---:|---:|
| 0° | 0 MPa | 18.53 V | 36.88 V | 50.8–53.1% |
| 1° | 0.093 MPa | 19.41 V | 38.67 V | 50.8–53.1% |
| 2° | 0.370 MPa | 22.07 V | 44.03 V | 50.8–53.1% |
| 3° | 0.831 MPa | 26.49 V | 52.96 V | None |
| 5° | 2.296 MPa | 40.59 V | 81.46 V | None |
| 10° | 8.969 MPa | 105.87 V | 213.43 V | None |

The original fraction misses balance even at zero error, with 13.14% and 18.51% imbalance.
A cone puts every molecule at the stated tilt. It does not specify a Gaussian width.
The weighted property that matters here is closer to mean square tilt than to mean tilt.
The 2° and 3° grid values bracket a change of outcome in this model only.

## Q116 · where the work reappears

A finite shear takes t to t + γn. Undo the rigid rotation and a stretch of √(1+γ²)−1 remains.
For an in-plane stretch modulus K the leading energy per volume is Kγ⁴/8, giving stress Kγ³/2.
Averaging over roll and including the junction fraction gives K = 1,054 MPa for rigid bodies
and **425 MPa** after internal relaxation. The latter is 40% of the former. I expected ≤35%.

At zero preload this term alone adds 0.366 MPa over Δγ = 0.04151. Settle the 50 kPa preload
before mounting, then apply that increment. For starting and final shears s and u the term
adds K(s² + su + u²)/2 to the secant modulus. This gives 0.210 and 0.219 MPa, more than half
the zero-preload penalty in each case. The corresponding voltages rise to **20.53 and 41.10 V**,
up 10.8% and 11.4%. I missed both the factor of two and the forecast of less than 10% increase.
This correction holds the electrical and host tangents fixed at the original composition.
It cannot certify a nonlinear trajectory for the adjusted fractions in the table.

## Reproducibility and decision

The first attempt failed a stationarity check after coordinate rounding. Returning the inputs to
stationarity moved them by at most 6.8 × 10⁻¹⁰ Å. Recomputing the *old* core-oriented response of
all 96 starts changes d by at most 6.9 × 10⁻⁷ pm/V. Two Cartesian difference spacings, two angle
counts and an independent projection onto the three edge lengths check the result. Tiny negative
cancellation down to −0.001 Pa is treated as zero. The relative spacing test uses separate
dimensional floors, including 1 Pa at the predicted zero.

The experiment to pursue is a **stiff, nearly symmetric molecular base with a polar head**.
Compare taking hold of one point on each foot with taking hold of both carbons. This changes
the exact rigid motion even with the same total spring constant. [That test follows here](CAGE.md).

[Forecast](FACE_FORECAST.md) · [Cartesian reduction](face_scan.py) · [Inputs](face_scan.json) ·
[Orientation and load](faces.py) · [All rows](faces.json)
