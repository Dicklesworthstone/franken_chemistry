# Q137–140 · what would hold two rotating strips together?

24 December 2026 UTC, BD-554 fc-bd-001-w55pw, 7e0f2ade. Exposed through
Q136 including the 38% worst finite-size difference. During planning
I estimated r/a ≈ .071 and pad modulus ≈400 MPa for B = 100 MPa,
G = .5 MPa, a = 16 nm, h = 1 nm. No grid, new finite-load solutions or
side fields have been inspected. Estimated sensitivities.

## Q137 · finite blocks

Re-evaluate the long-lever and combined-field screens on the same 52 cases
with N = 17, 33, 65, 129 cells per side. Carry forward only passes common
to all four at the specified pitch. These are finite blocks, not a claim
of convergence to the infinite material.

1. Predict at least 30 shared cases at 16 nm.
2. Predict all v = .60, G = .50, B = 100 cases at 16 and 32 nm survive.
3. Predict at least one of the eight original 8 nm passes changes status.
4. Predict no shared pass at v = .50 for pitches up to 32 nm inclusive.

## Q138 · dimensions and a local cost

For each common case test two families of strips along x and z, one each
per cube of pitch a. Two y gaps of height h = .5, 1 or 2 nm house a disk
of radius r at each intersection. Allocate a common strip width
w = .95a, thickness t = a/2 − h, molecular fraction φ = v a²/(2wt)
inside each strip. This assumes the active groups are part of the
load-bearing strip. The nominal support alone takes zero extra volume.

The two disks take the entire small-shear G through relative rotation
and the transverse shear B/2 through center translation. The pads have
the same linear shear modulus Gp. For an orthogonal shear through y
the two series pads each move by half a pitch times the engineering
shear. Derive r/a and Gp and check the energy. Infer the strip axial
modulus B a²/(w t) and pad axial modulus 2 Gp to supply the y term.
This is a stiffness budget with the nonlimiting elements held rigid.
Use exact rotation of the z strip's transverse direction and axial
stretch of its centerline. Recompute mounting and travel with the
integrated pad shear work. Include the Q131 limits.

Screen r ≥ 1 nm, 2r ≤ w, h ≤ r, φ ≤ .85, both Gp and strip modulus
≤ 1000 MPa, peak engineering shear anywhere on a disk ≤ .20 and
peak local shear stress ≤ 100 MPa. Require positive gap and strip
thickness. These are scenario limits. They are neither allowables
nor inferred material properties.

1. Predict at least one joint case at 16 nm, both charge sets.
2. Predict none at 8 nm.
3. Predict at least one case survives with φ ≤ .75.
4. Predict the 16 nm v = .60, G = .50, B = 100, h = 1 nm case passes.
5. Predict at least one case passes with h ≥ 1 nm and Gp ≤ 200 MPa.
6. Predict all paired voltage changes from replacing the ideal hinge
   are below 2 V in absolute magnitude among the dimensionally admissible
   cases before rechecking the electrical limits.

## Q139 · the exposed sides of the z strips

Revisit the 5% side gap, now normal to x. At the natural state use
the one-dimensional electrostatic solution for a repeated plate
with permanent polarization φP and its longitudinal susceptibility,
followed by a gap of relative permittivity 3. Solve at zero mean
lateral field with no free charge. Vary the gap to .5% at fixed local
φ as a sensitivity. Report residual field, stored energy density and
the fraction of the bound surface charge that would have to be canceled
to bring both fields to 10 MV/m. This is a distinct boundary experiment
from Q136. It omits fringing and correlations between x and y layers.

1. Predict every Q138 pass fails the unscreened gap at both gap sizes
   for both charge conventions.
2. Predict >95% cancellation required in every such case.
3. Predict even the smallest electrostatic cost in a 5% gap exceeds
   100 kJ/m³ of the gapped laminate.
4. Predict decreasing the gap tenfold changes the gap field by <10%
   while decreasing the electrostatic cost by more than fivefold.

## Q140 · a continuous sliding interface as a control

Instead fill the entire width, w = a, so adjacent A strips carry the
same polarization on both sides, and pay for transverse compression by
1/λ where λ = sqrt(1+γ²). Keep the earlier r, h, t, v, Gp and B, resizing
the strip modulus for w. Compressing across the z strips carries the
same uniaxial coefficient B as stretching along them. Recompute the
pad kinematics, density, local stress and eligibility. Adjacent full
z strips slide along the strip direction by a γ/λ. Charge a separate
harmonic interfacial stiffness Kₛ per area for each side plane, once
per cell, over area a t per cell referred to the reference state.
Consider Kₛ = 0, 10¹², 10¹³, 10¹⁴, 10¹⁵ Pa/m. Keep the same screens
and report peak slips. Sliding of B is ideal. The periodic contacts
are a geometric hypothesis, not known molecular interfaces.

1. Predict at least one case passes at zero interfacial stiffness.
2. Predict some zero-stiffness case passes for φ ≤ .75.
3. Predict no case passes at 10¹⁵ Pa/m.
4. Predict a pass at 10¹³ Pa/m.
5. Predict at least one passing design needs over .5 nm peak slip.

Nineteen tests. Cases that require a positive finding in a preceding
question count as misses when none exists. No stability, breakdown,
yield, effective-medium or manufacturing claim is granted.
