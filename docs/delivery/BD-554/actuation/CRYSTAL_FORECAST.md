# Q164–167 · test the environment assumed by the CN lattice

BD-554 fc-bd-001-w55pw, 7e0f2ade, 24 December 2026 UTC. Exposed through Q163,
including the A42 distance ratio of 1.00245, the 0.532 Å local grip width and
the artificial A side clearance. No displacement covariances for other atoms,
thermal contact probabilities, bulk crystal energy, force or curvature for CN
have been obtained. The previous surface calculation omitted every constant
energy. Here the parent lattice is periodic and no force across its edge is
counted separately. All results Estimated.

## Q164 · what motion fits before contact?

Take Q156's four strips in their interior one-site translation lattices.
Use all atoms with the same radii and the actual stagger. At zero strain
and, for A, at λ = √1.01, identify the intermolecular atom pair with the
smallest *gap in Å* in an infinite interior. Count both signs of a lattice
translation only once. Compare its distance ratio and the minimum ratio
to the independent geometry calculation. Use the molecule-specific Cartesian
MMFF94 Hessian and six correlated supports at the original Q149 settings,
298.15 K. Remove the free rigid modes before adding the supports. Check both
spacings against the stored reductions. For a single pair take two independent
Gaussian perturbations, including each molecule's rigid motion relative to
its six supports. Also restrict to rigid bodies as a lower covariance control.
Use each atom's motion only to first order about the molecular frame.

1. Predict all six minimum gaps below .08 Å.
2. Predict all six gap standard deviations over .30 Å from the full model.
3. Predict the standard deviation is over 10 times the gap on at least four.
4. Predict that restricting motions to the rigid-body basis still leaves a
   standard deviation greater than twice the gap on all six.
5. Predict at least one non-grip site with one-coordinate rms above .70 Å.

## Q165 · a three-dimensional contact test

For those six preselected pairs compute the actual probability that the norm
of the perturbed vector falls below the radius sum in the independent Gaussian
model. Integrate a sphere in the relative covariance, check on a second grid
and compare to a seeded direct sample. Report the half-space comparison
based on the projected gap. Also test perfect sharing of the rigid motion
by both neighbors, removing all rigid covariance through conditioning each
molecule on zero rigid components. Keep all internal fluctuations in that
subspace. This artificial clamp tests whether rigid motion is the only issue.

1. Predict at least four full-model probabilities above .25.
2. Predict at least one gap-plane probability overstates the sphere
   probability by .05 absolute or more in the full model.
3. Predict at least one clamped probability above .1.
4. Predict the clamped probabilities are smaller on every pair.
5. Predict reducing the full relative rms by a factor of two leaves
   at least one sphere probability *higher* than before.

This is a test of the independence approximation. Hard-core exclusion in a
real solid would correlate or alter the fluctuations. The single-pair numbers
are lower bounds on at least one violation in that same Gaussian ensemble.

## Q166 · is the cell stressed even before actuation?

Use the same CN positions as a *rigid* one-site crystal. Let q = ln λ stretch
the z lattice spacing by exp(q) and compress x by exp(−q), leaving the y
spacing and each molecular geometry unchanged in its local frame. For each
of the four undeformed cells, compute the derivative T and curvature C of
cohesive energy density at q = 0. Use the Q157 illustrative 12–6 term and
the Q84 conducting Ewald sum, εᵣ = 3, with each charge assignment. No
same-molecule terms. Use multiple spacings and image cutoffs. Normalize
first per actual undeformed lattice volume. T is the force conjugate to
the imposed relative stretch, not the full stress tensor. Small negative
q is a numerical derivative of the smooth potential only.

1. Predict |T| > 1 MPa on every strip for both charge models.
2. Predict at least one |T| above 10 MPa.
3. Predict C > 100 MPa for at least one strip in each charge model.
4. Predict T has the same sign across the two charge assignments on
   each strip.
5. Predict the 12–6 term alone has a larger |T| than the charge term
   in every comparison.

## Q167 · effect of the initial stress

Only A stretches. At the actual molecular count weight these energy changes
by the number of molecules per whole volume in A (one half of v = .70 at
the earlier reference density). Hold B fixed. Take A43 and A42 separately.
At zero shear, q = ln √(1+γ²) has second derivative one, so the weighted T
adds directly to small-shear stiffness unless independently counterbalanced.
Compare to the Q156 mechanical tangent including side stiffness at 0 and
10¹³ Pa/m. For a second case subtract the exact linear term Tq from the
crystal energy. At γ = .08 compute the remaining contribution to shear
stress, using the derivative at that q. Compare to the 50 kPa mounting
preload. These are sensitivities to a missing source of energy. The assumed
strip stiffness could already contain part of the elastic response.

1. Predict |weighted T| exceeds the structural tangent for at least three
   of the four (A choice, charge) pairs at zero side stiffness.
2. Predict at least one negative net zero-field mechanical tangent.
3. Predict at least one positive net tangent above 2 MPa.
4. Predict that after stress cancellation at least one additional |stress|
   at γ = .08 exceeds 25 kPa.
5. Predict at least one case in which halving the 12–6 well depth
   changes the sign of T.

Twenty comparisons. No recoverable energy, phase choice, fracture, aging,
bond formation, elasticity, pressure or probability measured in a specimen.
Separate the potential from an exclusion constraint and preserve failures.
