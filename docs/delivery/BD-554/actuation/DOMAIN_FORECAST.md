# Q65–67 · How many dipoles would have to move together?

24 December 2026 UTC. fc-bd-001-w55pw, 7e0f2ade. Prior exposure through Q64,
including Q53's static e = 16.61 mC/m² and Q52's 50 V drive. The previous
32 wt% model assigns perfect alignment and a 2 MPa orientation spring to a
deterministic bulk angle. Q63 revealed large thermal angles when the supports
allow substantial rotation. No thermal domain calculation for this network has
been solved here. This is a necessary-condition test and a new idealized
statistical model. [Polarization fluctuation analysis](https://doi.org/10.1088/2515-7655/ab9d8c)
motivates differentiating the partition function at fixed internal field.

## Q65 · A consistency inequality

Assume identical permanent moments μ along unit vectors, equilibrium weights
with coupling −μE n_z and unchanging background polarizability. Let p = mean
n_x and require zero transverse mean. For N sites in independent groups
of size at most m, the variance of Σn_z is at most Nm(1−p²), halved when
transverse directions are equivalent. Use the density of RFM-5 sites in Q33.
Compare the clamped orientational derivative (p P_sat)²/C and free derivative
(p P_sat)²/K in the infinitesimal active model at fixed temperature, without
passive layers. Use the same Q53 A, B, C at r = 1.5 and 298.15 K.
A back-of-envelope estimate gives νRT/C ~1.3 at 32% HDDA. No bound on the
number of actual sites per region is being inferred from data.

1. Predict the clamped 32% isotropic transverse minimum m is >10 at p=.90.
2. Predict the free minimum exceeds 30 there at p=.95.
3. Predict even without transverse equivalence the clamped 32% minimum at
   p=.80 exceeds 2.
4. Predict 3% HDDA requires more than 1.5 times as many sites as 32% at
   p=.95 for the clamped transverse-equivalent case.
5. Predict switching from 11.8 to 9.946 D gives the same bound for each p
   if the entire target response is rescaled with the same moment.
6. Predict the infinite-order limit p=1 excludes every finite m for nonzero
   target derivative.

Demonstrate a saturating mathematical construction, check a heterogeneous size
case and distinguish the bound from an inferred domain diameter.

## Q66 · Replace the single angle by finite polar regions

Use N jointly oriented sites per independent region with volume N/(νNₐ).
Keep homogeneous strain and active field. Integrate over the sphere. The
trace energy for x along the original polar orientation, z transverse, is

`G[(1−a x²)γ²−2a xzγ+a(r−1)(1−x²)]/2`.

Use one of three anchoring laws with equal curvature at +x. Primary polar
`K(1−x)` on the sphere, headless `K(1−x²)/2` on the sphere, or the latter
restricted to x ≥ 0 as a conditional population (sector). Add
`−P_sat E z − ε₀(3+5z²)E²/2`. Integrate derivatives including the population
change. Use Q33 32%, r = 1.5, K = 2 MPa, and 11.8 D, at N = 1, 2, 4, 8, 16, 32,
64, 128, 256. At zero strain and field compare p, clamped static cross response,
modulus and permittivity including the Q53 passive films.

1. Predict a single site has p <.4 in the primary law.
2. Predict N = 16 reaches p >.90 there.
3. Predict N = 16 still gives <90% of the Q53 static e in that law.
4. Predict the first primary e within 5% of Q53 occurs at N ≥32.
5. Predict full headless e vanishes throughout while its clamped permittivity
   reaches at least 90% of Q53 at some N.
6. Predict at N = 4 the sector e exceeds primary e by at least 20%.

Check the population derivatives by finite differences. Repeat at double
quadrature. Preserve finite-N deviations in both directions. A postulated
coherent region and a mean-field fit cannot establish its presence.

## Q67 · Static travel in the Q52 fixture

Solve for the mounted zero-rail state at 50 kPa, then add the unipolar
field, return stiffness and the exact static load and Hertz force line
of Q57. Use 4.20 cm³, 45 mm active height, 250 µm gap, and 50 nm/30
passive layers. Solve the primary and sector laws at 50 V and the
primary law also at Q59's firm rail. Compare the primary 50 V results
after replacing 11.8 by the Q32 electronic axial projection. Keep the
populations equilibrated. Do not give thermal equilibrium a 10 Hz rating.

1. Predict N=1 cannot reach 1.5 mm for any of these cases.
2. Predict the primary 50 V case at 11.8 D first reaches 1.5 mm at N from
   8 to 32 inclusive.
3. Predict the primary Q59 voltage needs a larger sampled N than 50 V.
4. Predict the 9.946 D primary case reaches 1.5 mm by N = 128 at 50 V.
5. Predict the sector reaches at least 0.15 mm further than the primary
   at N=4, 50 V and 11.8 D.
6. Predict N=256 and the original deterministic Q44 angle in the same
   static fixture differ by <0.05 mm at 50 V and 11.8 D.

Six comparisons each. Keep all sizes including misses. Check mechanical
and electrical stability locally on the computed path, positive restoring
stiffness and quadrature convergence to 2 µm on receiver displacement.
No switching interpretation, molecular assignment of K or G, measured
domain, executable hardware, cost or admission claim.
