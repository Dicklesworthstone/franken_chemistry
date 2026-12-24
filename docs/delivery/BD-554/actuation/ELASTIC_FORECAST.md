# Q161–163 · can the sliding surfaces keep their own registration?

BD-554 fc-bd-001-w55pw, 7e0f2ade, 24 December 2026 UTC. Exposed to
Q157–160. The first surviving rigid harmonics were also inspected with
deeper cutoffs after Q160. A and B remain nonzero but extremely small.
These checks of the earlier tail carry no forecast credit. No elastic
chain calculation has been run. Estimated. This challenges the utility
of the nominally matching-length contacts, before modeling a finite end.

## Q161 · a sufficient stiffness test

Use a right strip of M = 43 or 81 sliding periods against the left
infinite substrate. Retain each full-width row's Q158 combined
potential, both charge models. For longitudinal elasticity use a chain
of M cells with mean-zero longitudinal corrections uⱼ to the right
positions. For right period b and imposed mean slip δ use the mean
of the per-area energies

    V(δ + j b + uⱼ) + Y d (uⱼ₊₁−uⱼ)²/(2b²).

Use periodic u with the Q156 strip axial stiffness Y even for the
smaller disturbed depths d = 1, 3 and 10 nm. Include the full a as
a fourth depth. Scale shear and displacement in physical units.
The smallest nontranslation eigenvalue of the chain alone is
4Yd sin²(π/M)/b². Subtract the sum of absolute Fourier curvature
amplitudes for a sufficient convexity test. Compute the forced shift
from the unrelaxed gradient and the bare elastic inverse.

1. Predict both B models have the sufficient bound at full depth.
2. Predict neither A model has it at full depth.
3. Predict the bare linear response exceeds .1 Å in at least one A
   case at full depth.
4. Predict that the largest bare response somewhere reaches a whole
   right period.
5. Predict the unrelaxed local force is not small even where the mean
   cancels. Predict maximum local A force greater than 1 MPa under both
   combined laws.

## Q162 · relax, translate, reverse

At fixed mean slip, locally minimize the chain energy over all M−1
independent displacements. Start at zero with equal spacing, with a
small deterministic symmetry break if needed. Carry each relaxed state
to the next imposed δ. Step through one left period then back. Do not
replace a metastable solution by its translated lower-energy copy.
Primary spacing T_left/(8M) and compare T_left/(16M). Verify the projected
gradient, positive local curvature and discrete work. Report peak average
traction, cell deformation, stored energy changes and the area of the
imposed-slip loop. An excursion beyond .10 for any local relative axial
strain is outside the assumed small-strain screen. Keep those failures.

1. Predict at least one A peak exceeds .01 MPa at 1 nm depth.
2. Predict all full-depth A and B peak tractions remain under .01 MPa.
3. Predict no B case exceeds .10 local relative strain.
4. Predict at least one A case exceeds .10 local relative strain.
5. Predict at least one A case has a corrected mechanical loop loss
   above .001 mJ/m² per left period.

## Q163 · at the ends of this approximation

For each imposed increment also compute the work of shifting the
unrelaxed previous configuration by that increment. Subtract the
change in the minimum energy to obtain the nonnegative energy released
on relaxation at fixed displacement. This includes numerical loss due
to finite steps. Report the separate trapezoidal work and the final
minus initial energy. Check force and work on refinement. Keep both
estimates if jumps move and explicitly report any threshold crossings.

1. Predict a factor between 1.8 and 2.2 reduction on halving the step
   in at least one B case for the sum of fixed-step releases.
2. Predict one A case at 1 nm reduces that sum by less than 25%.
3. Predict at least one A primary peak changes by over 5% on refinement.
4. Predict both B cases at full depth return to within 10⁻⁶ mJ/m² of
   their original stored energy on both grids.
5. Predict the cases satisfying the sufficient convexity check all
   return within that same tolerance, with at least one such case.

Fifteen checks. These model limits and algorithmic releases are not
measurements of static or dynamic friction. There is no transverse
relaxation, adhesion kinetics, fracture or thermal activation.
