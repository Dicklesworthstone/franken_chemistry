# A crystal that fits on paper can still push itself apart · Q164–167

[Decisions](README.md) · [The proposed CN lattice](AXIAL.md) · [Side forces](SURFACE.md) · [Replay](REPLAY.md)

**Stop using the 23–46 V calculation as a forecast of what CN would deliver.** It
assumes an unstressed solid at the specified density. Two separate checks fail.
The motion predicted for independent molecules does not respect the assumed contacts.
The stress needed to keep even fixed molecules at those positions would dominate the
small-shear stiffness. Changing the charges changes its sign.

These are **Estimated** consequences of specific assumed interactions. They challenge
the construction, without establishing a property of a real compound. There is no
measurement of any crystal here.

## Q164–165 · how often would the independent molecules cross a contact?

Recover the full isolated MMFF94 Cartesian Hessian for the selected 33-atom CN pose.
Remove rigid motion from the internal curvature before adding the six correlated
1.5 Å, 500 MPa restraints of [Q149](AXIAL.md). Reproduce the former core and grip
widths, then take the covariance kBT H⁻¹ at 298.15 K in the same strip coordinates.
Two Cartesian difference spacings change any atomic covariance entry by at most
8.5 × 10⁻⁸ Å². A non-grip atom has one-coordinate rms of 0.703 Å.

In each periodic interior find the closest intermolecular pair by *absolute* gap.
The separate minimum distance ratio agrees with the previous calculation. For a pair
on different molecules take the sum Σ of its two atomic covariance blocks under the
independence assumption. With d the starting vector and R the sum of contact radii,
compute Pr(‖d+X‖ < R) for X Gaussian with covariance Σ. Integrate over two transverse
coordinates and evaluate the remaining normal interval analytically. Check two grids
and 131,072 seeded samples per case. A tangent-plane approximation counts sideways
excursions that miss the sphere.

| Strip and condition | Pair¹ | Gap | Projected rms | Plane | Sphere | Sphere, rigid modes clamped |
|---|---|---:|---:|---:|---:|---:|
| A43 rest | C2–C6 | 0.0293 Å | 0.734 Å | 48.4% | **42.2%** | 41.4% |
| A43 stretched | C2–C6 | 0.0102 Å | 0.734 Å | 49.4% | **43.2%** | 46.2% |
| A42 rest | C10–H31 | 0.0071 Å | 0.664 Å | 49.6% | **40.4%** | 46.1% |
| A42 stretched | C2–H29 | 0.0311 Å | 0.664 Å | 48.1% | **39.0%** | 39.1% |
| B81 rest | H27–C6 | 0.0361 Å | 0.662 Å | 47.8% | **38.7%** | 37.7% |
| B80 rest | H27–C6 | 0.0328 Å | 0.663 Å | 48.0% | **38.9%** | 38.6% |

¹ Zero-based indices in [the explicit atom order](axial_scan.json), each on a different
copy. Stretched means the geometric limit |γ| = 0.10. The B strips do not stretch.

Holding the molecules perfectly rigid internally still gives at least 0.649 Å projected
rms from rigid motion relative to the supports. Conversely, conditioning each molecule on
zero rigid displacement leaves the last column. Contrary to my prediction, clamping does
not always reduce intrusion. Shrinking the covariance can eliminate excursions *past*
the circle of contact as well as excursions into it. Halving all rms widths actually
increases the sphere result for all six pairs. This experiment measures incompatibility
of two approximations. Real neighbors interact, so these fractions do not predict how
often atoms overlap in a specimen.

[Forecast](CRYSTAL_FORECAST.md) · [Cartesian input](crystal_scan.json) · [Integral](crystal.py) ·
[Six contacts](crystal.json)

## Q166 · what force holds this lattice in place?

Keep the molecular geometry fixed and vary only the lattice translations. Set
q = ln λ, where λ = √(1+γ²), and multiply the x and z projections by exp(−q)
and exp(q). This preserves volume. At q = 0 take the first and second derivatives
T and C of the intermolecular energy per interior volume. T is an anisotropic
stress along this deformation. It is different from the hydrostatic pressure.

Use the same [illustrative 12–6 term](SURFACE.md) on every intermolecular atom pair.
Count one member of each ± pair of translated cells and differentiate analytically.
Compare center cutoffs 56, 80 and 112 Å. Add the [conducting Ewald sum](ewald.py)
at relative permittivity 3, excluding all interactions within the same molecule.
Compute fourth-order differences with two steps and two Ewald splittings. An independent
high-splitting reciprocal force calculation in [the tests](../test_actuation.py)
recovers the electrical stresses directly from charge phases.

| Strip | 12–6 T | Electrical T¹ | Combined T¹ | Combined C¹ |
|---|---:|---:|---:|---:|
| A43 | −22.48 | 46.55 / 15.65 | **24.06 / −6.83** | −953 / −449 |
| A42 | −28.81 | 57.49 / 18.75 | **28.68 / −10.06** | −587 / −56 |
| B81 | −19.41 | 57.18 / 17.71 | **37.77 / −1.71** | −604 / −186 |
| B80 | −25.22 | 56.10 / 18.12 | **30.88 / −7.10** | −663 / −162 |

¹ In MPa, MMFF94 then Gasteiger charges. The 12–6 well depth stays at 0.05 kcal/mol.
I missed the sign agreement, the positive curvature prediction and the relative
importance of the electrical contribution. Halving the assumed well depth reverses
the alternate T on both A strips. A constrained nonstationary configuration with
negative curvature along one path is not a phase stability analysis.

## Q167 · the hidden contribution to shear

At zero shear, q′(0) = 0 but q″(0) = 1. Thus T contributes directly to the shear
modulus. Only A changes dimensions. Weight the energy per molecule by 0.35 times
the full-density molecular number per overall volume. This corrects for both roles
and the gap at the finite edges. Compare with 0.25 MPa nominal stiffness or
0.526 MPa with Kₛ = 10¹³ Pa/m.

| A strip | Added modulus¹ | Total at Kₛ = 0¹ | Extra stress at γ = 0.08 if initial T is balanced¹ |
|---|---:|---:|---:|
| A43 | +10.80 / −3.07 MPa | +11.05 / −2.82 MPa | −111 / −52 kPa |
| A42 | +12.57 / −4.41 MPa | +12.82 / −4.16 MPa | −69 / −9 kPa |

¹ Same charge order. For the last column subtract the initial linear contribution Tq
from the energy and multiply the change in its q derivative by γ/(1+γ²). Two estimates
using different image cutoffs and derivative grids agree to 0.006 kPa. Compare with
50 kPa mounting preload. An independently counterstressed lattice could remove the
first-order term while retaining a large nonlinear one.

The lower charge estimate would destabilize the original zero-field mechanical path.
The larger one would make it much too stiff. The originally assigned strip modulus
could already include some of the same interactions. Treat this as a missing-energy
sensitivity. The needed experiment measures the **total** response in the constrained
material. Separately adding measured moduli and model terms could count work twice.

[Calculation](prestress.py) · [Derivatives and load consequences](prestress.json)

The next question is whether a solid at the assumed density keeps the chosen molecular
orientations when the intermolecular forces and local supports act at the same time.

[Follow the individual molecules and the collective modes](NEIGHBORS.md).
