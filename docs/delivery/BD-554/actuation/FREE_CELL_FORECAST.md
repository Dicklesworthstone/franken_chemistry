# Q180–183 · find the crystal’s own spacing

BD-554 fc-bd-001-w55pw at 7e0f2ade on 24 December 2026 UTC. Exposed
through Q179. Q174 gives negative T(0) and positive curvature on both
buffered A interiors, suggesting a root near q = .008 to .025. No
natural length, complete strain gradient, zero-pressure minimization
or mechanical stability calculation without the support has been read.

Retain CN in the same rigid pose, conducting Ewald, the two sets of
charges and the buffered 14–7 law. Test the four starting cells of Q156.
Check both Q168 cutoffs. Directions below use the higher cutoff. All
results are potential energies or derivatives. No thermal expansion,
entropy, phase, processing, lifetime or measurement is established.

## Q180 · remove one stress

For A43 and A42 vary only q = ln λ, retaining volume and the six fixed
restraints carried with each molecule. Let uniform molecules translate
and rotate relative to them. Locate the first stable zero of the internal
force conjugate to q reached from the Q174 branch over 0 ≤ q ≤ .045.
Report the active pressure shift on imposing the *other* charge law
at that q. Check the resulting contact geometry.

1. Predict a positive-curvature zero on all four cases.
2. Predict q > ln √1.01 at every such zero.
3. Predict no q root leaves the opposite charge estimate within .5 MPa
   of zero when referred to the overall Q156 volume.
4. Predict smaller absolute CN tilt than 3° at every zero.
5. Predict at least one relaxed contact ratio below .97.

## Q181 · remove all uniform stresses

Release the support. At zero applied pressure minimize energy over the
full three translation vectors of the one-site Bravais lattice, holding
the molecule fixed in space. This gives nine variables, equivalent to
six cell-shape and volume variables plus three relative rotations.
Retain the eight starting configurations, count repeated minima, and
record failures. Use explicit analytic cell forces including the
reciprocal volume term. Verify them by finite differences and torque
balance. Check local curvature under all nine perturbations. A limit
ending the calculation early is a failure. Measure density using the
same reference volume at 1200 kg/m³. Compare the two cutoffs separately.

1. Predict at least six positive-curvature stationary cells.
2. Predict at least one final molecular volume more than 5% different
   from its starting value.
3. Predict at least one final density below 900 kg/m³.
4. Predict at least one drop in potential energy exceeding 2 kBT per molecule.
5. Predict fewer than four distinct stationary energies at resolution
   .001 kBT within each charge law, with at least three successes per law.

## Q182 · is there a lower-energy distortion with a longer repeat?

On the fine stationary examples alone, no local clamp or molecular
spring, check positive uniform rotation curvature and the complete rigid
force matrix at the wave grids N = 2, 4 and 6 of Q172. Global translations
are the only omitted modes. If negative, record wave and normalized
curvature. Also retain any cell that would meet the Q156 population
in the available strip fraction v ≤ .9375 times its density relative
to 1,200 kg/m³ before edge costs.

1. Predict at least one negative nonuniform wave.
2. Predict at least one configuration stays positive on all grids.
3. Predict the strongest negative curvature has magnitude >1 kBT/Å².
4. Predict at least one equilibrium that can in principle fit v = .70
   by density alone.
5. Predict at least one minimum misses v = .70 on density alone.

## Q183 · stiffness around a stationary cell

Report the minimum angle between the molecular axis and the first
lattice translation after relaxation. For an exactly specified motion
in the fixed molecular frame take D = diag(−1,0,1), and evaluate the
curvature of the cell on exp(qD) per interior volume. Then release
the three relative rotations by eliminating the antisymmetric block.
Compare to the case with every other uniform cell strain free at fixed
(D : ε)/2. Include the volume degree of freedom. These diagnostics
compare boundary conditions. They do not assume these cells fit a film.

1. Predict at least one tilt above 2°.
2. Predict the relaxed-rotation q curvature is above 1,000 MPa in
   every stationary case.
3. Predict at least one >20% loss at the first release of rotations.
4. Predict at least one further loss above 20% on releasing the
   remaining strains.
5. Predict the softest fully relaxed result still exceeds 100 MPa.

Twenty checks. Positive comparisons about no qualifying examples miss.
Free-cell energies cannot decide ordering against a multi-site, inverted
or chemically different phase. A supported frame, a finite cut with a
sliding boundary and a free crystal are different experiments.
