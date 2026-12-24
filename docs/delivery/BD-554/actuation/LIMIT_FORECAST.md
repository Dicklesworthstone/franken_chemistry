# Q97–98 · is there an upper bound over every passive contact spring?

24 December 2026 UTC. BD-554 fc-bd-001-w55pw, 7e0f2ade. Exposed through Q96.
The second minimum's large fluctuations suggest that its three support positions
nearly line up when viewed along the polar axis. No projected singular values or
all-contact bounds have been read. Test algebra in the same local harmonic model.
The material response remains Estimated.

## Q97 · thermal ceiling on mean rotation

Let an arbitrary symmetric spring K be positive semidefinite and bounded by kI,
including correlations between the three supports. The reference has K = kI.
Use k = 100, 300 and 500 times k₀. Let B denote the shear energy curvature of
the two T drives, Θ the tilt transfer, C the two-directional tilt compliance,
and index 0 the reference. Minimizing the energy with an added probe torque
only lowers it when we weaken contacts. The 4×4 matrix with diagonal blocks
B₀−B and C−C₀, off-diagonal Θ−Θ₀ and transpose must be positive semidefinite.
Require C ≤ 0.30² I/(RT), with energies per mole. Predict the largest attainable
−tr(Θ)/2 is the sum of −tr(Θ₀)/2 and half the nuclear norm of B₀¹ᐟ² U¹ᐟ² with
U = 0.30² I/(RT) − C₀. Compare with the scalar target Θ = −aI. Treat rigid-body
rotation as exact, including zero internal shear cost, only in this linear limit.

1. Predict the transverse contact matrix has condition number >10 in seed 65537,
   and <10 in 8191. Center positions before projecting.
2. Predict the block inequality survives every Q94–96 case under the 500k₀ ceiling
   and 100 new deterministic random positive definite K under each ceiling per seed.
3. Predict every admissible scalar interval at the three ceilings in seed 65537
   has maximum a below 0.05.
4. Predict the mean ceiling at 500 exceeds 0.50 on both minima.
5. Predict it exceeds five times the largest scalar gain on 65537 at 500.
6. Predict testing scalar a = 0.05, …, 1 against this matrix condition exactly
   recovers the Q95 thermal passes, without the contact bound.

## Q98 · attainability and worst-contact movement

Choose a 2×2 matrix A = −Θ₀ + s U¹ᐟ² W B₀¹ᐟ² where W maximizes
tr(U¹ᐟ² W B₀¹ᐟ²) over orthogonal matrices. Relax the plane of T−(T−V)A.
All other support directions retain the reference stiffness. Sweep s = 0, 0.05,
…, 1 at each ceiling and compare to an independent solve. Retain the same
two Q93 charge models, rest balancing fractions and 1 Å condition as Q95.
Compare exact threshold equality with 10⁻⁶ rad allowance. Report the response
in the limit and whether a sampled interior point would have sufficed.

1. Predict the full support gives −A and zero (<1 Pa) added modulus, and s = 1
   reaches 0.30 rad to 10⁻⁶ rad at every ceiling on both minima.
2. Predict the worst moving contact exceeds 1 Å at s = 1 on both minima at 500.
3. Predict a common s < 1 at 500 passes all four tests on both minima with
   MMFF94 charges.
4. Predict no common s at 500 does this with the alternate charges.
5. Predict there is a common s < 1 even at 100 with the primary charges.
6. Predict at least one primary case at 500 passes all four with |e| >20 mC/m².

Twelve conditions. Each gain targets an individual conformation. This is an
optimistic limit and does not assign a material organization, a real contact
or any support mass. The limit concerns core rotation. Proper charge, electrical
loss and macroscopic mechanics still require separate tests.
