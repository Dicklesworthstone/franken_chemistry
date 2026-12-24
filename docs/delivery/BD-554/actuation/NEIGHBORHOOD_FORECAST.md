# Q168–171 · are the tripods stationary in a lattice of neighbors?

BD-554 fc-bd-001-w55pw, 24 December 2026 UTC. Exposed through Q167
including isolated widths, all constrained T, C and the stress reversal.
The [buffered 14–7 formula](https://github.com/rdkit/rdkit/blob/master/Code/ForceField/MMFF/Nonbonded.cpp)
and [lattice stability considerations](https://arxiv.org/abs/2203.01244)
are prior information. No buffered parameters for these pairs, torques,
relaxed orientations or force matrices of a CN crystal have been obtained.

Each Q156 interior is an infinite polar Bravais lattice. Keep every
molecule rigid in the same isolated selected geometry, all hydrogen atoms
included. Keep the chemically signed axes and six Cartesian support targets
fixed in the Q156 frame. Use the Q149 500 MPa, 1.5 Å local support matrix,
with its full cross terms at the reference positions. There is no
intramolecular response in this test. Keep conducting Ewald at εᵣ = 3
with the original two charge assignments. Test two pair laws, the Q166
12–6 and a buffered 14–7 using the RDKit atom-dependent MMFF94 mixed
parameters of the separated graphs. This second model changes only the
radial van der Waals law. No use of a charge buffer, exclusions between
different molecules, or bulk calibration. Check real-space convergence
and reciprocity. Report all 4 × 2 × 2 cases. Estimated.

## Q168 · before relaxation

Start at the exact Q156 orientation and center. Measure the torque and
the change in cohesive energy per molecule relative to separated copies.
Check the pair potential against an independent two-molecule MMFF
calculation with the electrostatic term removed.

1. Predict a nonzero torque above 1 kBT/radian in every case.
2. Predict the replacement of the pair law changes the energy by more
   than 3 kBT per molecule in at least six of eight matched pairs.
3. Predict at least one change in the direction of the torque by >45°
   at unchanged charges on replacing the pair law.
4. Predict all reference cells have negative intermolecular energy.
5. Predict A42 has a lower reference energy than A43 in all four comparisons.

## Q169 · allow a uniform rotation

Find a locally stable orientation and translation including the six
supports, starting in each reference cell, without varying the cell
or alternating the molecules. Use the total stationary force and torque,
including support. Keep all converged local solutions whether or not the
old radii intersect. Distinguish an overlap under that earlier geometric
convention from an infinite potential. Report minimum radius ratio and
the projected deflection of the nitrile axis.

1. Predict all 16 find a positive-curvature local stationary point.
2. Predict a tilt >2° of the original polar axis in ≥8 cases.
3. Predict a contact ratio <1 in ≥10 cases.
4. Predict ≥4 cases release over 1 kBT per molecule including support cost.
5. Predict no case loses >5% of axial polarization by this rotation.

## Q170 · challenge the uniform minimum

At each relaxed pose calculate the quadratic work of the three uniform
translations and three rotations per molecule. Include curvature of the
rotation itself. Keep the same fixed reference matrix for the supports.
Also allow alternating perturbations with sign (−1) to the power of each
nonempty subset of the three integer lattice indices, seven extra wavevectors.
Weight rotations by 3 Å only to set a length metric. Verify at least one
nonzero wave by a doubled or equivalent explicit real-space calculation.
These eight modes give a periodic 2 × 2 × 2 sensitivity only.

1. Predict at least one uniform minimum is unstable to an alternating mode.
2. Predict some case with each potential remains stable at all eight points.
3. Predict the smallest normalized curvature occurs away from the uniform
   wave in ≥12 cases.
4. Predict at least one classification under the eight modes changes with
   the choice of radial pair potential at otherwise matched conditions.
5. Predict at least one positive minimum smaller than half its uniform value.

## Q171 · use the same neighbors in the fluctuation estimate

Where all eight modes are positive, compute the single-cell and intercell
rigid displacement covariances at 298.15 K from the full eight matrices.
For the closest pair in the *relaxed* cell, compare projected thermal width
to the independent rigid-support model and to the same thermal average
after setting neighbor covariance to zero. Use the actual probability of
falling below the radius sum in the Gaussian tangent approximation. Count
a soft negative wave as a refusal of a thermal estimate. No sites share
an assumed random shift in advance.

1. Predict at least four stable cells under the eight-mode comparison.
2. Predict the width with neighbors is smaller than the independent
   support estimate in all stable cases.
3. Predict a change exceeding 10% of the width at fixed marginal
   covariance in at least one case when correlations are included.
4. Predict at least one estimated sphere intrusion above .4.
5. Predict no case with positive gap and width below half the gap.

Twenty checks. Conditions requiring an observation among no resolved
cases count as missed. These are surrogate potentials on specified
geometries at one density. No equilibrium phase, actual fluctuations,
preparation route or effective actuation coefficient is inferred.
