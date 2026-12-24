# Q20 · a finite-rate discharge with a deliberate tail

24 Dec 2026 UTC, fc-bd-001-w55pw. This is an active controller thought experiment motivated by Q19's
0.2010° miss for complete release in 50 ms, 0.2055° lower estimate for positive exponential mixtures
meeting 95% by 50 ms, and the Q4 lap motion. All three are exposed model values. This exercise tests
a **different** constraint from complete release at 50 ms. It permits holding a residual through 98 ms.
No new measured data and no assumption of physical control over a slip event.

Use the same linear elbow and the same conditional torque law. Starting at full normalized charge,
ramp charge linearly to √0.48 over 0–2 ms, hold, ramp to √0.048 over 47–49 ms, hold, then ramp to zero
over 98–100 ms. Remaining torque fraction is squared normalized charge. Moving the middle ramp to
48–50 ms and moving the last one to 48–50 ms in the separate complete-release control are distinct
tests. For that control discharge directly from √0.48 to zero in the single second ramp.

1. Predict 10 N peak <0.2° on the specified three ramps. Predict >0.2° on the complete-release control.
2. Predict the three ramps leave under 0.25 N additional shortfall margin at 40 mm.
3. Predict that taking up the difference in Q4 modeled end slip between first load and 60 s using an
   uncorrected 100 N/mm path would perturb force by >6 N (illustrative absolute error only, already
   exposed displacements). Count this transfer arithmetic separately.

Four checks. Compare charge-squared and linear release over the same windows. Account for any inaccessible
initial state, required current per unit initial charge, failure on timing changes or error of load
transfer. Use both superposition and independent time integration. Do not treat a software trajectory
as a law of contact or a demonstration that the layer can support the assumed load.
