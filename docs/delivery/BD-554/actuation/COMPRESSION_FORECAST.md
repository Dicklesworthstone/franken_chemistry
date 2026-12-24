# Can matching the same film still reverse the decision?

24 December 2026 UTC · BD-554 · fc-bd-001-w55pw · RS-20261224-quiet-muscles · T-019–021
Base 30adb700 and the local study through Q214. Prior exposure includes all previous scores,
the [campaign sizing calculation](CAMPAIGN.md#stack-sizing),
and [Adeli et al.](https://doi.org/10.1021/acsami.2c23026), Tables 2 and 3 and Fig. 4.
I have inspected the 10%, 50% and 100% slopes and made rough hand estimates of the
pressures and a possible borderline geometry. These are tests of an interpretation
of known data. They cannot establish the behavior of a film.

Keep the Q211 exo-E62′ comparison conditional on treating the 12.1% lateral endpoint as a
uniform **free** expansion. This grants more information than the mounted experiment gives.
Keep the separate fixed-charge density and gap of T-020. Use the given
tensile slopes as nominal tangents. No new measurements, voltage limits, or admission.

## Q215 · Challenge the old uniaxial ambiguity

At equal lateral expansion perturb the two in-plane axes oppositely, holding their
product and the thickness fixed. Also perturb by an in-plane simple shear. Differentiate
the Q211 energy and check with direct three-dimensional energy differences. Use the
original central slope, fitted coefficient, and the free endpoint. Compute the first
zero of the in-plane shear coefficient on the path from the undeformed state.

1. Expect a negative in-plane shear coefficient at the free fit despite positive axial slope.
2. Expect the coefficient to change sign above 8% and below 12.1% lateral expansion.
3. Expect the critical multiplier of the Q211 additional energy there to lie between 20 and 40.
4. Expect the coefficient at the fitted 141-layer static touch to remain positive.
5. Expect the coefficient for b = 1,000 to be negative by 9% lateral expansion.

Preserve Q211 as originally scored. A different perturbation answers a different question.

## Q216 · Replace the elastic counterexample

Take a neo-Hookean base G = 5 kPa. Assume nominal tensile tangent, in kPa, linear through
(1, 15), (1.1, 19), (1.5, 20), (2, 21), then flat. Only the last three ordinates are
reported central slopes. Split the residual tensile curvature arbitrarily into two
nonnegative parts U″ and V″. Integrate twice from one with zero initial value and slope.
Both functions vanish below one. Add the sums of U over principal stretches and
V of squared cofactor singular values divided by two. All allocations give the same
uniaxial tensile curve. Restrict the split by the free endpoint. Try the constant split
and the two extreme splits for the touch displacement at 200 layers. For each compare
the reduced and three-dimensional energies and derivatives, and test an in-plane shear.
For the constant split check the other tensile anchors without retuning.

1. Expect a feasible constant fraction V″/(U″+V″) between .6 and .95.
2. Expect at least two different allocations with the same tensile curve and endpoint,
   within 0.01 Pa in tensile and endpoint stress.
3. Expect each fitted law to have positive in-plane incremental shear there.
4. Expect the inferred zero-load voltage-squared curve to increase to the endpoint
   under all three laws, without the old loss of transverse stiffness.
5. Expect the common nominal stress at 100% tension to exceed 18 kPa.

## Q217 · Ask about the actual receiver

Implement the two T-020–021 *static* tests, one per pad, as fixed-displacement force
comparisons. Touch is 1.5 mm of receiver travel at 829.23123 N/m. Grip is 8.175 N
per pad on 100 N/mm. Include clearance and nonlinear contact indentation. For 200
layers with 11 reference volumes per pad obtain sharp stress extrema for each test
under the same endpoint constraint. Verify the extremes by an independent linear
program, reconstruct full laws and solve the load roots. Do not combine favorable
marginal extrema unless the same law achieves both. Check the 141 × 8 and 274 × 15
examples separately. Charge **density** stays fixed as volume changes.

1. Expect both passing and failing touch cases at 200 × 11.
2. Expect the static grip to clear for all at 200 × 11.
3. Expect a spread above 1 kPa in required passive compression stress at its touch target.
4. Expect all 141 × 8 cases to miss at least one target.
5. Expect all 274 × 15 cases to clear both.

## Q218 · What does one extra observation buy?

Survey every integer count from 130 to 360 layers for which both compressions are
within the endpoint, with 1 to 20 whole reference volumes per pad. For joint possibility
solve one simultaneous linear feasibility problem. For robust passage require both
worst forces to pass. Check neighbors of the best design. Compare the least sufficient
volumes and the 200 × 11 example. At the latter use the extremizing touch laws as
synthetic observations with ±100 Pa absolute error. At equal error compare measurement
of nominal mechanical stress at the target compression, at 10% compression, and at
5% compression. Re-solve the constrained problem with the entire error interval.
Test refusal on a contradictory observation.

1. Expect robust passage to require at least one more whole volume than possible passage.
2. Expect a robust design with at most 14 units.
3. Expect the on-target measurement to distinguish the two decisions in both cases.
4. Expect 5% compression to leave at least one unresolved.
5. Expect 10% compression alone to leave at least one unresolved.

Twenty forecasts. Report all outcomes, including misses. Cross-check the sharp bounds
without relying on a sampled grid of fitted models. Require each explicit witness to
satisfy the same allocation, identity, pressure and geometry constraints. Static model
tests only. They say nothing about actual phase stability, adhesion, breakdown, fatigue,
rate, sound, 60-second grip, or safe operation.
