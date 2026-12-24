# Stiff at the feet, soft in shear · Q127–136

[Decisions](README.md) · [The six-spring problem](CAGE.md) · [Build a unit cell](PIVOT.md) · [Replay](REPLAY.md)

**A single isotropic support fails.** It is possible to get the necessary shear motion back
in the equations by giving two stiff pieces different orientations and allowing a relative
turn. This produces a second design with one polar molecule doing both jobs. The chemistry
question moves to the stability of the two arrangements, the connection and the boundary
between them. Every numerical prediction below is **Estimated**.

## Why independent springs are misleading · Q127–129

To estimate the cost of supplying the [Q121](CAGE.md) grips, spread each force over a shell
of radius a. Use the incompressible Kelvin solution for an infinite elastic medium, averaged
on each pair of shells. A single shell has stiffness 6πGa. For the cross terms use the
overlap and separated forms of the [Rotne–Prager–Yamakawa tensor, Eq. 9](https://arxiv.org/pdf/1602.02170#page=13)
with shear modulus in place of viscosity. The correspondence follows from the incompressible
static equations. See also [Puljiz and Menzel on elastic inclusions](https://arxiv.org/abs/1611.08823).
These are force distributions whose surfaces can overlap. Atomic-scale continuum elasticity
is an extrapolation and the other molecules in a dense phase are absent.

Invert the 18-coordinate displacement matrix for the six grip atoms. Replace the independent
springs in the molecular Hessian, recovering the old response as a control. Use both numerical
spacings and compare with a restriction to rigid-body motion. At 40% A3 and 2° angular error
test all 48 starts, five shell radii and 13 moduli between 0.1 and 1,000 MPa.

| Radius | G to match one 0.309 N/m spring | Worst drift at that G | First sampled G holding all starts | Worst relative drift at G = 1 MPa |
|---:|---:|---:|---:|---:|
| 0.5 Å | 327.6 MPa | 1.035 Å | 500 MPa | 15.24 Å |
| 1.0 Å | 163.8 MPa | 1.119 Å | 500 MPa | 11.19 Å |
| 1.5 Å | 109.2 MPa | 1.137 Å | 200 MPa | 8.90 Å |
| 2.5 Å | 65.5 MPa | 1.147 Å | 100 MPa | 6.33 Å |
| 4.0 Å | 40.9 MPa | 1.145 Å | 100 MPa | 4.13 Å |

Matching the self-compliance loses absolute eligibility on every start at every radius.
Removing translation improves the widths, yet even the relative screen fails every start
at G ≤ 1 MPa. Multi-ångström excursions here warn of a breakdown of the harmonic picture.

Count G as a parallel stiffness of the whole layer. Twenty settings meet the electrical and
load criteria if widths are ignored. **Zero of 65** meet both. With G charged and all widths
acceptable, the better of the worst-case voltages is over 1,600 V. This is a formal failure
of the low-field model, with no implication that the film could reach that voltage. Waiving
the parallel cost entirely gives just one joint pass, 0.5 Å at 500 MPa. This contrast tests a
particular uniform support. It leaves open a material with distinct local and global modes.

[Forecast](SOLID_FORECAST.md) · [Shell response](solid.py) · [All 65 settings and controls](solid.json)

## The alternative · two orientations of the same chemistry

Take a frame with perpendicular strips. The field is along z and the imposed motion is
uₓ = γz. The strips carry the same A3 molecule, with the same distribution of all 48 starts,
rolls and 2° errors. Place identical numbers in the two roles. Only fraction v of the whole
volume is molecular material. Here the RFM-5 host is absent.

- **A** follows the z strip and points along its negative x normal at rest. Its polar axis
  turns to (−1, 0, γ)/λ with λ = √(1+γ²).
- **B** points along +x and follows the x strip, which keeps that direction.
- Together they cancel at rest. If P is the full-density projected polarization, then
  Pz = vPγ/(2λ). Their first-order charge slope is vP/2. Reversing both polarities reverses
  the signal. Turning both groups together gives zero. This provides a direct null test
  against charge from rotating a polarized sample as a whole.

[Mechanism-based elastic materials](https://pubmed.ncbi.nlm.nih.gov/35017497/) motivate
separating local distortion from relative motion. [Molecular rotation in ionic crystals](https://doi.org/10.1021/acs.cgd.2c00854)
is an independent motive to look at shear. These are precedents for ingredients. The particular
assembly and its orientation rule are hypotheses. No novelty or priority claim is made.

## Motion and the cost of getting it wrong · Q130–133

Give the local grips a shell radius of 1.5 Å and modulus of 500 MPa. When each local frame
turns as a unit, the six targets follow. All 48 starts stay within 0.213 rad and 0.533 Å
in that frame. The numerical residual local shear cost is under 0.019 Pa. The two full-density
P estimates are 47.36 and 22.70 mC/m². For the assembly use the following enthalpy per total
volume, where t = γ/λ, G is the effective shear modulus, and B prices extension of the z strip.

    ψ = Gγ²/2 + B(λ−1)²/2 − (vP/2)tE − ε(γ)E²/2
    ε(γ) = 3ε₀ + v [χₜ + (χₗ−χₜ)t²/2]

The local molecular displacement susceptibilities differ along and transverse to the dipole.
Retain the passive films and [receiver](NEAR.md). Settle the preload, then solve for field
through 64 increments. Require positive loaded tangent, voltage 0–50 V, |E| ≤10 MV/m,
|γ| ≤0.10 and an increment ≤0.05. **52 of 210** finite cases pass both charge models.
None pass at v ≤0.40 or at G = 2 MPa. Axial stiffness can help by limiting the initial
preload deflection, then hurt by raising the cost of the next increment.

For v = 0.60 and G = 0.50 MPa, the comparison isolates the source of the large difference.

| Test | MMFF94 | Gasteiger |
|---|---:|---:|
| Initial tangent, rigid turns | 18.40 V | 38.00 V |
| Initial tangent, A targets sheared affinely | 103.53 V | 215.86 V |
| Finite, rigid turns, B = 10 MPa | 19.54 V | 40.50 V |
| Finite, rigid turns, B = 50 MPa | 21.92 V | 45.58 V |

The affine control changes e by only about 3% but adds 5.60 MPa to the effective shear cost.
Of the 52 passes, 36 tolerate 5% reversed molecules per group. One tolerates 20%, a miss
in my forecast, at v = 0.90, G = 0.5 and B = 10 MPa. In 44 cases shifting 2.5% of the total
molecules from A to B still passes. A more serious problem is the normal to the interface.
At zero applied field a common 2° tilt from y toward x violates the 10 MV/m local screen
in at least one charge model in **every** otherwise passing case. This is a planar unscreened
boundary. Edges and free charge require different electrostatics.

[Forecast](FRAME_FORECAST.md) · [Kinematics and load](frame.py) · [Finite grid](frame.json)

## Do the strips themselves wander? · Q134–136

For each of those 52 cases use a periodic cubic harmonic lattice at 298.15 K. Price the
three axial strains at B, the xz engineering shear at G and the other two at B/2. Sum the
inverse 3 × 3 force matrix over discrete waves, using 2i sin(kᵢ/2) and excluding only global
translation. Check small lattices by solving in real space. The maximum discrepancy is
1.36 × 10⁻¹² in the scaled covariances. The main block has 65 cells per side.

Combine rotation, translation and local fluctuations in quadrature. Charge the lever out
to half the pitch plus the most distant grip. For the field, move the interface normal
along with the bodies. A common rigid turn gives no jump. A unit xy shear gives half the
first-order field of tilting the surface by itself. Include structural strain, finite sampling
of shapes and rolls, and independent local thermal dipole fluctuations. These are rms scales
with no electrical feedback. Comparing them to 10 MV/m is a sensitivity test only.

| Pitch | Pass width bound | Pass rms field | Pass both | Largest rms z-line tilt |
|---:|---:|---:|---:|---:|
| 2 nm | 2 | 0 | 0 | 0.243 rad |
| 4 nm | 10 | 0 | 0 | 0.086 rad |
| 8 nm | 20 | 12 | 8 | 0.030 rad |
| 16 nm | 41 | 52 | 41 | 0.011 rad |
| 32 nm | 46 | 52 | 46 | 0.004 rad |

At 2 nm the maximum tilt stays below 0.30 rad and two cases meet the long-lever bound.
I expected neither. For v = 0.60, G = 0.50, B = 100 MPa, changing pitch from 8 to 16 nm
changes the estimated count per population from 178 to 1,428. The main rms field drops
from 10.07 to 3.55 MV/m and the displacement bound from 1.066 to 0.836 Å. The largest
rms slope difference between 65 and 129 cells is **38%** relative to the latter.
The [next filter](PIVOT.md) keeps passes shared by four finite block sizes.

[Forecast](LATTICE_FORECAST.md) · [Covariance calculation](lattice.py) · [Block results](lattice.json)
