# Q99–100 · will a geometry rule transfer to new conformations?

24 December 2026 UTC. BD-554 fc-bd-001-w55pw, 7e0f2ade. Prior exposure Q1–98.
The two best-in-batch minima come from seeds 8191 and 65537. Q98 allowed
a different optimized matrix, matching fraction and support for each situation.
No conformers or energies from the following two starts have been seen.
No measured property will be inferred. This is a conditional out-of-sample
test of a static mechanical design rule on the same isolated precursor graph.

## Q99 · repeat the ceiling with unseen geometries

Generate 24 ETKDGv3 conformers each for seeds 104729 and 130363, with the same
J3 graph and MMFF94 procedure. Retain every outcome. Refine all converged minima
at both Q63 spacings. Count failures of stationarity, positive curvature, rank,
axial moment or angular budget in the denominator. Name the lowest energy single
example per batch using the unrefined MMFF94 energies for a secondary comparison.
These are starts, not statistically independent draws from a thermal distribution.
Compare the projected condition number, scalar interval and mean bound at 500k₀.
Require a resolved ceiling and ≤0.30 rad for the reference at that stiffness.

1. Predict ≥40/48 starts have a positive reference thermal margin.
2. Predict at least one has a transverse contact condition number above 30.
3. Predict more than half have maximum possible mean gain above 1.
4. Predict the scalar maximum is below 0.10 in at least one resolved case.
5. Predict the best mean gain exceeds twice the scalar maximum in at least 8 cases.
6. Predict at least one of the lowest-energy examples falls below the median
   of resolved mean gains.

## Q100 · remove the adjustable contact law and composition

Use each centered transverse contact matrix P in the local frame. Choose
A = (0.27 Å⁻¹) (PᵀP)¹ᐟ². Release the same two directions T−(T−V)A as in Q98.
This rule sees no charges, elastic Hessian, prediction or energy. It assumes
that the contact geometry controls a connected support system exactly. Compare
a 500k₀ ceiling with 0, 0.1 and 1 k₀ residual stiffness. Keep 1 Å, 0.30 rad,
10 mC/m² and 5,000 pm/V. Use the single primary Q93 volume fraction and seed
8191 RFM-5 for all 48 cases in both charge descriptions. Also require resting
polarization within 5% of the sum of absolute contributions as a fifth test.

Compare against (i) a scalar guide a = 0.70 chosen once, (ii) a plane based
entirely on seed 8191's geometry rule, aligned to each new sample by Q96 proper
rotation with the original arm labels, (iii) the personalized Q98 gain at
s = 0.70 and (iv) full isotropic restraint. Keep the same ceiling and zero
inside-plane stiffness for the first three controls. Recompute all orientation,
proper electrode and contact terms after transferring the template.
Count invalid cases and misses against all 48. Test seed 8191 separately as
an exposed positive or negative calibration, not in the denominator.

1. Predict the zero-cost geometric rule clears all four original conditions
   with MMFF94 charges in ≥16 starts.
2. Predict it beats the scalar guide by ≥4 primary passes on those conditions.
3. Predict adding the fifth condition leaves <12 primary passes.
4. Predict fewer than 4 conformers clear all five under both charges at once.
5. Predict increasing the plane stiffness from zero to k₀ costs at least 4
   primary passes of the original four conditions.
6. Predict the unmodified 8191 template clears the original four in fewer
   than half as many primary cases as the geometric rule.

Twelve conditions. Do not retune the stiffness, angular scale, support or
composition after reading these samples. A success would remain a conditional
mechanical target. No fabricated film, network, device or phase behavior.
