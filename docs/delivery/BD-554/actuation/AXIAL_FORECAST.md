# Q148–152 · use the load when choosing roll, or remove the roll problem

BD-554 fc-bd-001-w55pw, 7e0f2ade, 24 December 2026 UTC. Prior exposure
includes the Q147 complete miss (best local field 13.02 MV/m) after
choosing azimuth at rest and the A3/AA charge comparisons. No loaded
angle choice or graphs, electronic moments, energies, contact geometry
or ordered-field results on the new probes have been retrieved. Estimated.

## Q148 · can a different choice of azimuth rescue A3?

At m = 12, 24 and 64 require all the same fit, structure, voltage,
rest and *loaded* conditions as Q147, both Kₛ choices and both
charge conventions. Evaluate the same 1440 azimuths. Skip a path
only when a bound already rejects it. In particular bound how much
the induced off-diagonal displacement can offset the natural y field
anywhere at |γ| ≤ .10 and |E| ≤ 10 MV/m. This is post-selection, not
a new prediction on unexamined material.

1. Predict a paired pass at some angle.
2. Predict fewer than six of the 48 shapes have any pass.
3. Predict the electronic A3 representative never passes.
4. Predict no pose has a contiguous passing angular interval 1° wide
   on this grid for a fixed m,Kₛ (at least five consecutive grid points).

## Q149 · make the molecule more nearly axial

Keep the tris(ethynyl) adamantane body. Remove the long ester-rich
head. Attach each of F, CF₃, CN, C≡C–CN, C(CN)₃, p-cyanophenyl and
2,3,5,6-tetrafluoro-4-cyanophenyl directly to the remaining bridgehead.
Use the WASM and native Rust checks and independent RDKit graph match.
The first five heads allow a threefold molecular axis. The last two
are twofold controls. This is a set of hypothetical neutral graphs
with no claim about chemical stability or synthesis.

Use 24 embedding attempts per graph with seed 524287. Use the same
stationarity, rigid-mode removal and two Hessian spacings as Q117, at the
same local contact conditions as Q130. Measure the core via the bond from
the incoming substituent atom to its bridgehead, since there are no longer
two remote aromatic rings. Keep the normal of the three terminal-bond
midpoints as the polar axis, signed toward the tripod. Count distinct
starts, not unique minima. Use the lowest resolved MMFF energy per graph
for the following comparisons. A missing graph cannot count as a pass.

1. Predict ≥20 resolved starts for at least six graphs.
2. Predict ≥4 of the first five have <.01 D transverse moment under
   *both* charge models on the selected geometry.
3. Predict at least one of the aromatic controls exceeds .01 D.
4. Predict a full-density projection >22 mC/m² in both models in
   ≥2 graphs, using 1200 kg/m³ and the positive design orientation.
5. Predict all selected shapes meet the .30 rad and 1 Å local tests
   (at least six selections required).

## Q150 · a separate electronic comparison

Evaluate all available lowest-energy shapes by isolated neutral
density-fitted RHF/6-31G* on the fixed geometries, ≤550 basis functions
per molecule, def2-universal-jkfit. Keep the same population and origin
checks as Q124. Compare actual vectors and the projection per mass.

1. Predict at least six electronic calculations converge.
2. Predict a larger projected electronic moment on the cyanoethynyl
   head than on the direct CN head.
3. Predict at least two probes exceed A3's estimated electronic
   *polarization density* at equal mass density.
4. Predict MMFF is closer than Gasteiger in projected D on ≥5.
5. Predict at least one of the first five exceeds 5 D axially with
   <.05 D transverse electronically.

## Q151 · does a shorter molecule occupy less of a strip?

At the same 1200 kg/m³ convention run Q141–143 on each selected geometry.
Keep the area, azimuth, contact and registry rules and require the same
clearance through the stroke. Report occupancy at m = 24 on each pose's
best bulk lattice.

1. Predict at least one φ ≥ .64 at m = 24.
2. Predict at least one φ ≥ .80 before charging the edge.
3. Predict no flat witness reaches .64.
4. Predict ≥4 improve more than 10% using nonzero registry.

## Q152 · combine the requirements

Use the ordered Q147 calculation for each selected shape with its own
number density, susceptibility, moment, contact radii and local fluctuation
widths. Use both signs of the Q146 minimax roll, both charge models,
the same m values and Kₛ grid as Q145. Keep the four structural sizes
and recompute finite-population scatter at each pitch as a sensitivity
using the one selected pose and the 2° cone. Keep the Q130 1.5 Å local
shell and 500 MPa support. Require the full motion, local field, thermal,
pad and space criteria. Test motion without the space constraint separately.

1. Predict ≥2 heads meet the motion and loaded-field test with both
   charge estimates if space is ignored.
2. Predict at least one complete pass, including space.
3. Predict neither aromatic control passes everything.
4. Predict at least one otherwise successful case loses to packing.
5. Predict the tricyanomethyl case fails the complete test.

Twenty-three checks. Keep conflicts and nonconvergence visible and
distinguish a high density of dipoles from an aligned low-loss solid.
