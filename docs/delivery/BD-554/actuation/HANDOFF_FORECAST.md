# Q19 · can a relaxing holding layer meet the handoff time?

24 December 2026 UTC, fc-bd-001-w55pw. Quiet muscles D-003 R-034, T-016. Q4 retention arithmetic,
the earlier 0.219° step peak, 0.176° ramp peak at 150 ms and R-034's analytic solution are exposed.
No overshoot results for the decaying residual or the family of spectra below have been inspected.

Start from rest. The 0.40 N m deficit (10 N at 40 mm) reaches the joint as a layer releases. Use R-034's
I = 0.204 kg m², stiffness 160 N m/rad, damping ratio 0.2. Assume remaining *torque* fraction r(t)
is prescribed and joint forcing is 0.40[1−r(t)] N m. This constitutive assumption needs its own test.
Friction capacity is only an upper limit on force. No motion, sensing or transfer delay before release.
The 50 ms reset budget from Q4 is a comparison, not a requirement supplied by the owner.

1. Predict a single exponential remaining torque r(50 ms) = 0.05 overshoots the 0.2° limit.
   This is the slowest single passive exponential meeting that deadline. For attraction proportional
   to charge squared its charge time constant is twice its torque time constant.
2. Predict that a common-time lower bound exceeds 0.2° for **any** nonnegative normalized mixture of
   exponential torque decays with r(50 ms) ≤ 0.05. Include instantaneous and arbitrarily slow relaxation.
   At each time in 115, 120, …, 160 ms partition z = exp(−λ·50 ms) into 16384 equal cells. Bound the
   convolution separately on the positive and negative lobes of the impulse response using cell endpoints.
   Use a linear lower support to bound a convex mixture at mean z ≤ 0.05. Take the largest of these lower
   bounds. A value ≤ 0.2° misses the forecast, even if some waveforms fail. Check finer cells. Report
   the floating point calculations as Estimated.
3. Predict the same mixture bound permits a shortfall of 9 N at 40 mm (a lower bound ≤ 0.2°).
4. For a complete monotone handoff within 50 ms with no restriction to exponentials, test an ideal pair
   of steps at the ends of that interval. Choose their weights to minimize first overshoot. Predict peak
   <0.2° for the 10 N example. Also test a continuous linear ramp of 50 ms, predicted to miss.

Five signs. Bound the remainder or check later peaks, compare to numerical integration, retain misses.
The two-step command is a mathematical control. No physical switching, safety or adhesion is inferred.
