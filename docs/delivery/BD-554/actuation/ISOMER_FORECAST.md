# Q101–104 · move two attachment points along the polar core

24 December 2026 UTC, BD-554 fc-bd-001-w55pw at 7e0f2ade. Prior exposure
Q1–100. The full 500k₀ restraint misses the J3 thermal requirement 31/48
times. The underlying intramolecular limit, the following graphs and all
their solutions are unseen. All outputs Estimated. Freeze three *constitutional
isomers* of equal formula and mass. Keep the 3-ring RFM-5 graph with a
two-carbon spacer in place of five. Keep its single terminal acrylate.
Add two identical aryl O–C(=O)–CH=CH₂ branches replacing two hydrogens.

- Near. Positions flanking the benzylic attachment on the ring nearest the spacer.
- Middle. Positions flanking the bridging oxygen on the central ring.
- Far. Positions flanking the bridging oxygen on the nitrile ring.

This gives C33H21F4NO11 in each case. Keep the same axis between the
fluorine-flanked endpoint at the nitrile and the benzylic ring attachment.
Test the graph round trip and structure mass with both Rust tools, then RDKit.
These are hypothetical unreacted, neutral structures. The calculation assumes
their attachment locations can be used mechanically. Nothing here demonstrates
chemical stability, synthesis, alignment, phase behavior or suitability for use.

## Q101 · what sets the irreducible thermal width?

Return to the same two ensembles of 24 ETKDGv3 starts used for Q99 with seeds
104729, 130363. Keep every new start for every isomer. Use the same refinement,
MMFF94 stiffness, charges, two Hessian spacings and independent Cartesian check.
In addition to the 500k₀ comparison, fix each vinyl midpoint exactly by solving
for the contact forces and restoring all rigid modes. Check that no finite
support improves on this tilt compliance and that both calculations agree
on the thermal decision at both spacings. Check for repeat minima using an
energy window of 10⁻⁴ kcal/mol AND independently superposed heavy atoms within
0.05 Å rms with proper rotation and the same atom labels. Report the original
48 denominators regardless. Do not identify them with independent samples.

1. Predict at least 25 of 48 J3 starts still exceed 0.30 rad under fixed midpoints.
2. Predict the median fixed-point fluctuation is lower in Far than in Near.
3. Predict at least 36 of 48 Far starts clear 0.30 rad at 500k₀.
4. Predict Middle beats Near on that count by at least 8.
5. Predict at least one new isomer has median fluctuation below 0.15 rad at 500k₀.
6. Predict at least one repeated minimum with the original labels within the
   48 new starts of at least one of the three isomers.

## Q102 · can the new supports actually move?

Freeze the primary fraction, host, 1,200 kg/m³, parallel-region law, passive
layers, charges, four criteria and fifth rest test of Q100. Recalculate the
junction density using each new upper mass endpoint. Compare the same three
geometry rules with 0, 0.1 and 1 k₀ inside the released plane, scalar 0.70,
personalized s = 0.70 and isotropic control. No transferred J3 template across
graphs. Report signed axial projections. If an axial projection reverses, report
the failure under the specified opposed roles. Do not flip the orientation to
compensate. Use 48 as the denominator per isomer.

1. Predict Far beats J3's 6 primary passes on the first four conditions with
   the zero-residual geometry rule.
2. Predict the personalized rule achieves ≥24 primary four-condition passes
   for at least one new isomer.
3. Predict no isomer clears all five for both charge models in ≥6 starts
   under the zero-residual geometric rule.
4. Predict the zero-residual geometric rule loses ≥6 primary four-condition
   passes on Far when the residual rises to 1 k₀.
5. Predict no full isotropic control clears all four primary tests.
6. Predict the median maximum mean gain at 500k₀ among thermally eligible
   minima with positive charges is larger for Far than for Near.

## Q103 · isolate equilibrium dipole from force-field response

Use the lowest original converged MMFF94 energy in each set of 48 for the
same density-fitted RHF/6-31G* calculation as Q55. Use the refined geometry,
its own original order and the same origin and population checks. Compare
the axial moments with both charge models on that exact geometry. Also compare
with the Q55 J3 and Q32 RFM-5 electronic axial values. Calculate how much
junction volume would balance pure rest moments for each in the Q93 example.
No transfer of a gas-phase dipole to condensed-phase derivatives.

1. Predict all three calculations converge and have positive axial projection.
2. Predict the difference between largest and smallest electronic axial
   projection exceeds 2 D despite identical formulae.
3. Predict Far gives a smaller electronic projection than Near.
4. Predict at least one has a larger electronic projection per mass than J3.
5. Predict MMFF94 is closer than Gasteiger in all three cases.
6. Predict only one of the three, at most, gives a rest imbalance below 5%
   with the original Q93 fixed fraction and the Q32 parent projection.

## Q104 · is the residual stiffness tolerable even with an ideal scalar guide?

A scalar rotation a fixes the displacement of every contact up to a rigid
translation and spin about the core. Test the no-spin, centroid convention
of Q95 at a = 0.70. For each positive thermally eligible minimum use the
spring law of Q95 with 500k₀ outside and t k₀ inside the shared plane.
The envelope theorem gives the derivative of the added modulus at t = 0
from the squared rigid mismatch alone. Check it by direct differencing.
Also bound the relaxed modulus by the energy of this trial rotation for
t = 0.1 and 1. Apply the Q102 five conditions after relaxation.
Retain zero-contribution counts for failures against 48.

1. Predict the median initial slope in Far exceeds Near by at least a factor of 3.
2. Predict the median initial slope in Far exceeds 10 MPa per k₀.
3. Predict at least one eligible sample has relaxed modulus <80% of
   its rigid upper bound at t = 1.
4. Predict increasing t from zero to 1 costs ≥10 primary four-condition
   passes in at least one of the three isomers.
5. Predict at t = 0.1 at least one still has ≥10 such passes.
6. Predict no isomer has >2 joint five-condition passes with both charge
   descriptions at t = 1.

Twenty-four criteria. No post-selection by the electronic results or
retuning the restraints. Conditional simulations only. A geometry advantage
that requires perfect mechanical correlation or a different population
on every molecule is a constraint on a future experiment.
