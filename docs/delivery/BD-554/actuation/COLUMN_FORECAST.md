# Q73–75 · challenge the alternating pair with the rest of the lattice

24 December 2026 UTC. BD-554 fc-bd-001-w55pw, base 7e0f2ade. Exposed through Q72,
including d = 6 Å, x = ½, nearest cross coupling J = 1.005 and the sharp fall by 8 Å.
No lattice of these profiles with interactions past nearest neighbors has been evaluated.
[Stripe competition](https://arxiv.org/abs/2203.01249) in magnetic models motivates the
trial states here. No magnetic phase result transfers to a real ferroelectric.
All comparisons are **Estimated** potential energies. No synthesis or material claim.

Use the two inversion-odd artificial profiles of Q72 with the same 10 D axial moment
and modulation ±x. Positive molecular sign uses the profile as written. Reversal
negates the charge distribution. In the square transverse plane use spacing d = 6 Å
and an exact checkerboard of the two profiles. Keep relative permittivity 3. Measure
Coulomb energies in units of kBT at 298.15 K. Use the full pair energy U multiplying
the two signs, hence U = −J in Q72. Use all neighbors in each boundary condition.
Methods and comparisons below are specified before any stripe or column results.

## Q73 · allow the monolayer to split

Use uniform signs as zero. Compare alternating signs (checkerboard) and square-wave
stripes of width L rows, with L = 1 to 64 plus powers of two through 8192. Keep profiles
fixed as signs change. For x = 0, 0.50, 0.75, 1, include all Coulomb interactions of this
single infinite sheet with no repeated axial copies. Sum analytically over one transverse
coordinate and check against a finite sum and its tail. I expect a large-width contribution
`−4 b log(L)/L` with b = C (10/4.803204713)²/d³, from the long-range dipole penalty.

1. Predict a stripe has lower energy than uniform signs at x = 0.50.
2. Predict a width of at least 2 beats both width 1 and the checkerboard there.
3. Predict the best sampled stripe width for 0.75 strictly exceeds that for 0.50.
4. Predict a stripe still beats uniformly parallel signs at x = 1.
5. Predict the large-width slope of L times excess energy against log L between
   4096 and 8192 differs from −4b by <1% in all four cases.
6. Predict that x = 0 favors the checkerboard over all listed stripes.

## Q74 · let one layer continue head to tail

Repeat the transverse pattern at a period P along the direction of the dipoles.
P = 22, 24, 28, 32, 40 Å. Use the infinite axial sum first, with finite transverse
footprint and then increasing that footprint. Start with identical sign patterns
in each repeated layer. Do not add metal, change medium or change any charge.
Compare x = 0, 0.25, 0.50, 0.75, 1 and all L = 1..64 plus checkerboard.
The plane-to-plane terms along one column cancel in these energy differences.
Compare the real image sum to the axial Fourier series with modes 2πn/P, n ≥ 1.
At fixed P I expect exponential transverse decay. This is a different electrical
boundary from the isolated monolayer.

1. Predict P = 22 and x = 0.50 gives strictly higher energy for all tested alternatives
   than uniform signs.
2. Predict P = 40 and x = 0.50 gives at least one lower-energy stripe.
3. Predict P = 24 and x = 0.75 gives no lower-energy alternative in this set.
4. Predict the difference between width-1 and uniform increases with x across the
   whole P = 24 set.
5. Predict P = 22, x = 0 still prefers checkerboard to uniform.
6. Predict Q72's nearest cross J increases upon adding axial copies at x = 0.50 and
   P = 24, since the long-range common contribution is suppressed.

## Q75 · can a different texture undo it?

For the column problem compare the favorable nearest coefficient J to a sufficient
cost bound. Route every distant link along a shortest horizontal then vertical path.
Charge its worst positive sign coefficient times the number of horizontal steps to
horizontal edges, and similarly for vertical. For even parity use the worse of AA
and BB. For odd parity use AB. Count each pair once, omit negative distant contributions
and include all displacement signs. Bound the remaining axial and lateral sums. Call
the nearest coefficient less that positive cost the margin. A positive margin at the
exact coefficients suffices against arbitrary sign patterns. A nonpositive one is
inconclusive. Numerical margins require rounding care and confer no verified status.

1. Predict a positive margin at x = 0.50, P = 22.
2. Predict at least one P = 24 case has positive margin.
3. Predict no P = 40 case has positive margin.
4. Predict at least one case gives no favorable stripe or checkerboard yet has
   a nonpositive margin.
5. Predict the average of two identical-copy interlayer energies never exceeds
   the actual interaction between two different layers. Test the negative of the
   layer coupling matrix for positive semidefiniteness in a finite 5 × 6 patch
   at P, 2P and 3P for every listed pair of P and x.
6. Predict all positive-margin examples favor uniform signs over all 65 alternatives.

Derive or refute the interlayer inequality using a transverse Fourier decomposition
for nonintersecting charge supports. Keep zero-temperature sign ordering, a polar
domain at finite temperature, ability to tilt and loaded electrical work distinct.
No assertion about the realizability of the charges or these layer spacings.
