# A three-point molecular attachment under a fingertip load

[Decisions](README.md) · [See the molecules](workbench.html#near) · [How they were chosen](SHAPES.md) ·
[Why opposite moments can add](PAIRS.md) · [Replay](REPLAY.md)

**A polar group with its three attachments in nearly the same transverse plane can turn under
shear without stretching those attachments very much.** Two selected shapes in the model can
hold the receiver at 1.5 mm under load with less than 41 V per film. In the mixture test the
other shapes consume almost all that advantage. I would investigate whether a solid can
select this particular geometry before testing an actuator stack.

**Estimated.** No such solid has been demonstrated here. Near is an isolated, unreacted,
hypothetical triacrylate. The scaffold is a prescribed set of springs. The model assumes
a stable, aligned host with collective motion, fixes the assignments of the two materials
and gives the springs no independent mass. It also assumes ideal insulation. The two
selected molecular geometries were chosen after examining their responses. The load
calculation is new. It is a sequence of static equilibria with no time or sound model.

## What did the motion cost in the model? · Q108–109

The same 50 kPa preload first acts at zero terminal voltage. Mount the active layer at that
equilibrium. Move the receiving surface against the spring used in [Q67](DOMAINS.md).
Include a 250 µm gap, 98.9 µm of contact compression and 19.0 µm of series extension.
The active length must shear by 1.868 mm over 45 mm, a change of **0.04151**. The receiver
spring takes 1.244 N. The pad and receiver together require 1.901 N, plus a separate
return spring in the actuator. The active area is 93.33 mm². The 4.20 cm³ active stack
has 9,000 layers of 5 µm. Voltage is per layer, including both 50 nm passive films.

| Near shape | Charge model | Linear estimate | Finite result | Active field at target | Electrical work going out |
|---|---|---:|---:|---:|---:|
| 104729, start 3 | MMFF94 | 19.04 V | **19.68 V** | 3.84 MV/m | 16.91 mJ |
| 104729, start 3 | Gasteiger | 38.97 V | **40.34 V** | 8.00 MV/m | 20.38 mJ |
| 196613, start 4 | MMFF94 | 15.00 V | **16.29 V** | 3.18 MV/m | 13.23 mJ |
| 196613, start 4 | Gasteiger | 31.60 V | **34.57 V** | 6.87 MV/m | 16.13 mJ |

Each forward leg transfers about **11.23 mJ** of mechanical work, including preload,
the return spring and the fixture. The receiver spring itself stores only 0.933 mJ.
The remaining electrical work changes stored energy. In this reversible model it comes
back on unloading. Even exact closure here would say nothing about what a driver recovers,
dielectric heating or how fast the material returns. See the different, explicitly
dissipative tests in [Power](POWER.md) and [Paired orientations](PAIRS.md).
[Predictions before the run](EXCURSION_FORECAST.md) · [Results](excursion.json)

### From charged atoms to a force on the pad

A fixed 43.845% of the volume is assigned to the junction material. The remainder is
the prolate [Q44 host](POLAR.md) with the corresponding seed 8191 RFM-5 axial projection.
The junction's chemical axis points in the opposite direction. This reverses its axial
polarization and makes its proper shear coefficient reinforce the host. Each part sees
the same shear γ and active field E. Both contribute to the *same* volume.

For each azimuth let z be the field direction, n the junction's molecular axis,
x the vector of all atomic positions, C the three midpoint averages, and T the vector
with entries −n times the centered reference heights of those three points along z.
Starting at x₀, minimize this molecular potential over every atomic coordinate,

    MMFF94(x) + k ‖C(x−x₀) − γ T‖² / 2 − E Σᵢ qᵢ z·xᵢ .

There are three independent springs, k = 500 × 3RT/(1 nm)² in molar units. No
director angle is prescribed for this part. No artificial shared motions are released.
Use the average over azimuths at the stated density. The initial transverse moment
cancels in that average. The alternate charge model changes only the external coupling,
leaving the original intramolecular force field in place.

Add the host energy minimized over its angle, a common 3ε₀ background and the host's
angle-dependent dielectric term. Working in MPa and MV/m, ∂ψ/∂γ gives stress and
−∂ψ/∂E gives electric displacement D in C/m². Solve for stress balance with preload,
return spring and the bare contact. The reported voltage obeys
`V/h = E + ZD` in SI units with `Z = 2 × 50 nm / (h × 30ε₀)`. The inverse calculation
asks how much voltage the prescribed displacement needs. It cannot show that a step
to that voltage would be stable, fast or quiet.

### Checks that can fail

- [Newton solver](excursion_scan.py) eliminates the atomic coordinates separately at
  each azimuth before solving the common field and strain equations. Every saved state
  has positive supported molecular curvature, positive angular curvature and a positive
  voltage-controlled shear tangent under load. These local checks do not exclude an
  energetically better conformation or an instability in a different collective mode.
- The initial numerical comparison exposed a small spurious rotational stiffness.
  Decimal coordinates are brought back to stationarity within 10⁻⁷ Å. The internal
  Hessian obeys `H t = 0` for translations and `H(ω × x) = ω × ∇V` for rotations,
  including at a loaded geometry. Project the *correction* onto the rigid coordinates
  and retain the internal subspace. The four unloaded tangents then agree with the
  independent [linear calculation](caps.json). A second difference spacing checks
  the initial, mounted and fully loaded states.
- Doubling four azimuths and four displacement increments to eight each changes the
  common-point voltages by up to 0.4314 V. It is a resolution test, not a bound on
  discretization error. The largest local thermal width is 0.288 rad and the maximum
  change in the incremental charge coefficient is 0.294%. I predicted both would
  change more. The largest error from using the linear voltage estimate is 9.42%.
- [Independent endpoint check](verify_excursion.py) re-evaluates the stored Cartesian
  positions and finite differences of the energy at all 32 loaded orientations.
  The largest force residual from rounded coordinates is 1.81 × 10⁻⁷ kcal/mol/Å.
  [Saved molecular solutions](excursion_scan.jsonl) · [Offline balance checks](excursion.py)
- Reversing the quasistatic sequence gives a maximum coordinate discrepancy below
  10⁻⁹ Å on return. Electrical work around the numerical loop is less than 2 × 10⁻¹⁰
  of its absolute outward integral. Outgoing energy closure by trapezoids is within
  6.1 µJ. A dissipative polymer has additional degrees of freedom and loss.

## A separate electronic check · Q110

Recomputing the isolated axial moment from the electron density on each of the two
selected geometries gives 10.628 D and 9.528 D. The lower-energy Near example
in [Q103](SHAPES.md) gave 11.791 D. The two new results would balance the host at
42.62% and 45.31% junction volume respectively. Holding the fraction at 43.845%
leaves **2.49% and 2.97%** imbalance relative to the sum of the two absolute
contributions. I expected both above 5%. These density-fitted RHF/6-31G* calculations
check only isolated permanent moments. No measured condensed-phase slope or
electronic redistribution on deformation is available. [Electronic checks](selected.json)

## How much of the selected geometry would we need? · Q111–113

Keep chemistry, mass, alignment and passive films fixed. Let r be the fraction of
regions represented by an equal mix of the two selected shapes. Divide the other
1−r equally among the **75** remaining Near starts that meet the thermal and contact
cutoffs. The weights are deliberately artificial. Neither a conformer search frequency
nor this weighting estimates the fraction in a polymer. Use zero-strain tangents to
extrapolate the same load increment. The first grid values passing **both charge
models** on a 0.001 grid are below. There is no experimental purity threshold here.

| Required outcome | Regions side by side | Regions stacked through thickness |
|---|---:|---:|
| At most 50 V | 98.0% | 76.7% |
| Also resting imbalance ≤5% | 99.2% | 99.2% |
| Also local changes ≤0.05 shear and ≤10 MV/m | **99.2%** | **100%** |
| At most 50 V with 0.5 MPa extra passive modulus | 99.1% | 87.8% |
| At most 50 V with 1 MPa extra passive modulus | No pass | No pass |

At 76.7% the stacked example reaches 0.0563 shear and 16.50 MV/m locally.
Even a 0.1% minority can experience 13.55 MV/m in the alternate charge model.
Its contribution to the average becomes negligible before its *local* field does.
The 100% entry reflects a strict maximum over all nonzero populations. It is
particularly sensitive to this modeling choice. The local screen is a research
cutoff, with no implication of safe operation.

For each constituent form the matrix with rows (M, −e), (e, ε) taking (γ, E)
to (stress, D). Across a y interface the imposed xz shear and z field are shared,
so average the matrices. Across a z interface the shear stress and D are continuous.
Average the inverses and invert. An independent solve with individual layer strains
and fields checks the latter. Add the two passive films only on the outside.
Averaging isolated free strains or averaging voltages would give the wrong boundary.
Including all 94 other starts, even those with excessive fluctuations, changes the
two voltage-only thresholds to 98.1% and 76.6%.

**The passive stiffness budget is small.** At r = 1 the extra uniform stiffness
that can be carried under both charge models is just 0.92 and 0.94 MPa in these
two comparisons. Larger support mass, a rigid matrix or elastic mismatch can
consume that margin. [Forecast](MIXTURE_FORECAST.md) · [Equations](mixture.py) · [Data](mixture.json)

## Decision for the campaign

Give priority to an independent measure of attachment geometry and the passive
modulus in the same oriented material. Compare a shape with three nearly coplanar
contacts against the same chemistry with greater axial spread. Measure the sign
under both field and shear reversal, orientation after removing the bias and the
reciprocal force–charge response of [one film](COUPON.md). An apparent high dipole
or a rare low-energy point cannot resolve those questions. Keep the ordinary
dielectric control at matched travel. Defer a stack built around Near until the
measured distribution and the non-actuating stiffness can support the load.

A [second test](FACES.md) keeps all 77 shapes and changes which molecular axis the scaffold aligns.
