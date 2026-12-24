# Q85–87 · how much does choosing the roomiest placement matter?

24 December 2026 UTC. BD-554 fc-bd-001-w55pw, 7e0f2ade. Known results through Q84.
The independent packing optimum for opposite signs is roomier in both batches.
The parallel preference switches with the selected conformation. No orientation
measure or population energy comparison below has been evaluated. These are
**Estimated** tests in a small, discrete model with exposed structures.

Keep the two repeating RFM-5 molecules, d = 8 Å and P = 33.0985… Å, each conformer
separately. The two-site periodic cell is the unit used to count configurations,
energies and moments. It is not a thermodynamic limit, an independent-site derivation
of a crystal or an observation of two molecules in solution. Allow all axial slides
and independent rotations about the column axis, with the positive or opposite
sign choice of Q83. A larger system can tile differently and can carry defects.

## Q85 · probability of clearing the contacts

For each azimuth pair integrate the allowed slide length by a union of forbidden
intervals on a period, using all periodic contacts. Average over uniform midpoint
grids of n × 4n over [0,π/2) and [0,2π) for n = 16, 32, 64. The joint rotation
symmetry removes only a common quarter turn. Main hard cutoff equals the sum of the
Q81 radii. Repeat at 0.9 and 1.05 of the sum on the finest grid. Cross-check a
subset with direct nearest contacts. Score the n = 64 quadrature. Report grid
dependence and refrain from treating a sampled zero as exclusion.

1. Predict the primary parallel placement fraction is positive but below 1%.
2. Predict the second parallel fraction exceeds the first by at least a factor of two.
3. Predict opposite placement has at least twice the allowed measure in each batch.
4. Predict the primary parallel measure exceeds its unit-cutoff value by over 3× at 0.90.
5. Predict a nonzero opposite measure in both batches at 1.05.
6. Predict at least one primary-cutoff fraction changes by more than 5% of the
   finer value between n = 32 and 64.

## Q86 · add electrostatics after enforcing the geometry

At n = 64 and unit cutoff, sample uniformly in the allowed angular-index and
continuous-offset measure. Keep four blocks of 64 independent draws for each of
the four geometry choices. In batch order and then parallel, opposite order,
number these choices i = 0..3. Use NumPy PCG64 seeds 50309+100i+j for blocks
j = 0..3 and inverse sampling of the cumulative interval lengths. Include every
draw. Compute both Q84 charge prescriptions in the same geometry, with the same
conducting boundary, dielectric 3 and no directed field. Use Q84's refined Ewald
settings and check a subset with its other splitting parameter.

Take Z = (allowed fraction) × mean exp(−2u) where u is the dimensionless
electrostatic energy per molecule relative to separated monomers. The sign score
is log Z_parallel − log Z_opposite. Compare averaging energies instead of weights,
and setting electrostatics to zero. Report per-block signs and the effective count
(sum of weights)²/sum of squared weights. Keep the finite-draw score, but leave
a preference unresolved if sign differs across blocks, if either effective count
is below 20 of 256 or if either grid fraction changes by more than 10% from n = 32.

1. Predict primary MMFF94 changes to an opposite-sign preference.
2. Predict second-batch MMFF94 retains the opposite preference.
3. Predict both Gasteiger scores prefer opposite.
4. Predict at least one pair of populations has a different preference from
   the average-energy substitution.
5. Predict at least one weighted population has effective count below 20.
6. Predict at least one score fails the block-agreement condition.

## Q87 · can a uniform field rectify the preference?

Use a hypothetical bias **along x**, separate from the transverse shear drive.
Give the two uniform-sign configurations weights Z_parallel exp(±2h), the opposite
ones weight Z_opposite each. h = axial moment times local field divided by kBT.
Assume equivalent sign reversal by a common physical rotation and an equivalent
inverted cell. Treat the two-site states as a deliberately small equilibrium model.
Compare no bias, 10 and 20 MV/m, plus a hypothetical coherent block of m copies
that must share a sign, multiplying both log weight and field work by m. Report
the field for 0.90 average sign and the field where even complete coherence would
just balance the two preferences in the absence of entropy. This formula does not
model switching, hysteresis, attainable fields or a mechanism for coherence.

1. Predict all four independent cells stay below 0.20 average sign at 10 MV/m.
2. Predict at least one stays below 0.05 at 20 MV/m.
3. Predict the field for 0.90 exceeds 80 MV/m for all four.
4. Predict at least one requires more than twice the field for the perfectly
   constrained parallel-only two-site model.
5. Predict at least one 20 MV/m example still favors opposite signs as m grows.
6. Predict at least one of the coherent blocks m = 8 gives *less* mean sign at
   10 MV/m than the corresponding independent cell.

Eighteen comparisons. All Q87 inputs inherit the limitations of Q86. Test zero
bias, exchange of the bias direction, explicit four-state weights, and recovery
of the independent-site and locked limits. A restricted partition function at
a selected periodic spacing supplies no true phase, controllability or hardware
rating.
