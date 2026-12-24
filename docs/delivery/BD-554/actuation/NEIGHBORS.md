# CN in a supported lattice

**The radial interaction law changes the stability call.** Each of the 16 model
interiors resists small, spatially uniform displacements at its local minimum.
Five lose stability as soon as neighboring molecules can move in opposite
directions. All five use the simple 12–6 potential. Under the buffered 14–7 law
all eight survive the sampled waves. Under that law the energy cost of straining the
array becomes the main problem. At γ = 0.08 even after perfect initial compensation,
it adds 1.01–1.28 MPa of shear stress against a 0.05 MPa mounting preload.

[Preceding contact test](CRYSTAL.md) · [Q168–171 forecast](NEIGHBORHOOD_FORECAST.md) ·
[Q172–175 forecast](WAVES_FORECAST.md) · [Load consequences](CENTER.md)

## Force model

The CN candidate here is the specific cage and nitrile head in [AXIAL.md](AXIAL.md).
Its 33 atoms, six support points and original roll are fixed by the Q156 witness.
A43, A42, B81 and B80 specify the four strip interiors. Keep the full six-point
coupling for an assumed 1.5 Å local support in a 500 MPa medium. The atoms move
as a rigid molecule. The targets stay fixed relative to each lattice site.
All energies are **Estimated** per molecule in units of kBT at 298.15 K.

For each geometry cross the MMFF94 and Gasteiger charge estimates with two
different radial pair potentials. Both use conducting-boundary Ewald electrostatics
at relative permittivity 3. Remove all same-molecule electrostatic work. The
first radial law has a 0.05 kcal/mol well at the old radius sum. In the second,
let x = distance divided by the mixed atomic separation parameter. Use

    V / εᵢⱼ = [1.07 / (x + 0.07)]⁷ [1.12 / (x⁷ + 0.12) − 2].

[RDKit's implementation](https://github.com/rdkit/rdkit/blob/master/Code/ForceField/MMFF/Nonbonded.cpp)
provides the mixing convention. [Extract the actual parameters](buffered_scan.py)
from two disconnected molecular graphs. Three independent two-body calculations
with electrical interactions removed agree with the new radial implementation to
9.6 × 10⁻¹² kcal/mol and 4.41 × 10⁻¹¹ kcal/(mol Å) respectively in energy and
translation gradient. This checks the implementation only. Using unbuffered
screened electrostatics with that radial term makes this a hybrid potential.

Switch van der Waals energies smoothly to zero across 14–18 Å, then 19–24 Å.
For Ewald use (α in Å⁻¹, dimensionless cutoff) = (0.37, 5.7) and (0.32, 6.0).
The finer cutoff supplies the headline results. Both give the same signs at
the eight initial waves. The rigid Hessian includes the geometric second
derivative of a rotation at nonzero atomic forces. A small angular change is
scaled by 3 Å to express all curvatures in kBT/Å². Absolute eigenvalues depend
on this scale, their signs do not.

## What does a small molecular tilt conceal?

At the assigned orientation, torques run from 0.77 to 2.70 kBT/rad for 12–6
and from 19.21 to 28.53 for buffered contacts. Uniform minimization lowers the
total potential including the restraint by at most 0.292 kBT. The nitrile axis
moves by at most 0.446°. Ten relaxed geometries violate an original radius sum.
That is a flag for the geometric rule. Both potentials have finite energy there.

For a wave with fractional reciprocal vector k, sum image couplings with phase
exp(2πi k·n), including the shifted reciprocal electrostatic terms. The lowest
eigenvalues at N = 8 below are minima over **all** 512 waves on that grid. Each
pair lists MMFF94 then Gasteiger charges. The width is the standard deviation
along the nearest relaxed contact under the buffered law.

| Interior | 12–6 minimum | Buffered minimum | Buffered width (Å) | Probability inside old radius sum |
|---|---:|---:|---:|---:|
| A43 | −1.744 / −1.078 | 7.172 / 7.172 | .197 / .197 | .425 / .407 |
| A42 | +.903 / −.131 | 7.173 / 7.173 | .184 / .185 | .499 / .481 |
| B81 | +1.039 / −.103 | 7.172 / 7.172 | .196 / .196 | .445 / .424 |
| B80 | +.981 / −.075 | 7.173 / 7.173 | .190 / .190 | .465 / .446 |

Across N = 2, 4, 6 and 8 no further configurations change classification. A43
under 12–6 with MMFF94 charges has **41** negative waves on the last grid,
including some away from every half-period plane. The deepest mode stays at
(0, ½, ½). Explicit doubled-cell energy differences reproduce two alternating
curvatures to 2.42 × 10⁻⁸ kBT/Å². [Further controls](../test_actuation.py)
exercise three-cell phases and force derivatives. This finite grid cannot exclude
instabilities at longer or incommensurate wavelengths. See the
[lattice stability background](https://arxiv.org/abs/2203.01244).

For stable grids Fourier-transform inverse Hessians, keeping both same-site and
cross-site covariance. Project through the two atomic rigid-motion Jacobians.
For the buffered law, dropping neighbor covariance while keeping its single-site
marginals would give widths of .284–.308 Å. The sign of the correction can reverse
with 12–6. The sphere probability integrates a displaced three-dimensional
Gaussian over the inside of the contact sphere. This comparison of assumptions
has no direct interpretation as a measured collision rate or damage probability.

[Periodic forces](periodic_rigid.py) · [Orientations and two-cell checks](neighborhood.json) ·
[Wave grids](waves.json) · [Grid solver](waves.py)

## The stress left after cancellation

Only the A interior follows q = ½ ln(1 + γ²). Multiply derivatives per molecule
by 0.35 times the reference molecular number density for whole-volume derivatives
T = dU/dq and C = d²U/dq². Let H be the uniform pose Hessian and b its coupling
to q. Releasing those six coordinates removes bᵀH⁻¹b from the clamped curvature.
The result agrees with direct re-minimization to 8.55 × 10⁻⁷ in molecular thermal
units. Two five-point derivative spacings differ by at most 1.74 × 10⁻⁶.

| Buffered interior | T(0), MPa | C(0) removed, MPa | C(0) left, MPa | Extra stress at .08, MPa | Extra tangent at .08, MPa |
|---|---:|---:|---:|---:|---:|
| A43, MMFF94 | −33.92 | 1,307 | 3,886 | 1.007 | 38.07 |
| A43, Gasteiger | −47.32 | 1,395 | 4,044 | 1.047 | 39.55 |
| A42, MMFF94 | −107.43 | 1,655 | 4,746 | 1.228 | 46.40 |
| A42, Gasteiger | −122.95 | 1,718 | 4,935 | 1.276 | 48.19 |

The last two columns grant an ideal term −T(0)q separately for each case. Then

    Δτ = [T(q) − T(0)] γ/(1 + γ²)
    ΔG = C(q) [γ/(1 + γ²)]² + [T(q) − T(0)] (1 − γ²)/(1 + γ²)².

At .08 the change in cutoff shifts Δτ by less than .17 kPa. Even with the
opposing term the actual nonlinear cost is considerable. At .10 the extra
tangent is still positive, a forecast miss. Combining a measured composite
modulus with this calculation would risk double counting. The target is an
independent measurement of total film stress through reversal with both the
zero-field and driven strain histories.

[Relaxed derivatives](strain_path.py) · [Receipt](strain_path.json) ·
[Recenter the stroke](CENTER.md) · [Remove the supports](FREE.md)

Q168–175 met 28 of 40 recorded conditions (3, 3, 4, 4, 2, 3, 5, 4).
These counts include numerical and diagnostic comparisons. None are scientific
admission gates.
