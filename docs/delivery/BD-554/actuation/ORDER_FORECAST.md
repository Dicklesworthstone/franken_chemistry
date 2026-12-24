# Q70–72 · will the neighboring molecules point the same way?

24 December 2026 UTC, BD-554 fc-bd-001-w55pw on 7e0f2ade. Prior exposure through Q69
includes all the monomer geometries, moments, support calculations and the outcome under
imposed order. Q9 used a different set of small rotors. No result for axial pair energies
of these polar molecules has been computed here. [Longitudinal charge patterns](https://doi.org/10.1103/PhysRevE.104.014704)
and [fluorination series](https://pubs.acs.org/doi/10.1021/jacs.4c16555) motivate an
electrostatic sign test. This deliberately simplified comparison is independent of
the gel elasticity calculation. All results will be Estimated.

## Fixed conventions

Project every atomic partial charge onto the molecular axis of Q30, retaining both
signs, the two batch minima per molecule and both MMFF94 and Gasteiger partial charges.
Use the midpoint of the two reference carbon atoms as origin. Keep the positive axis
toward the benzyl or ether end. RFM-4/5/6, aryl-ether, no-CN, J2 and J3 are all included.
Do not trim a tail or shift the origin to maximize the signal. Use two parallel lines a
distance d = 5, 6, 8 Å apart. Positive axial offset s moves the second origin in the
positive direction. Cross-interact in a uniform medium of relative permittivity 3 at
298.15 K. Do not relax or anneal the offsets, add hard cores or truncate electrostatics.

For the four head-to-tail signs a,b = ±1, use the dimensionless Coulomb energy

`E_ab = C Σ q_i q_j / sqrt(d² + (a z_i − b z_j − s)²)`

with C in Å per electron-charge pair in thermal units. Extract J with the convention
`E_ab = c − h₁ a − h₂ b − J ab`. Positive J favors the average of the two parallel states.
Report bias fields separately. Also check the case with s mirrored, which cancels h₁
and h₂ in the arithmetic mean of the energies. It does not compute a thermal free energy.

## Q70 · registered profiles and a sign rule

For a charge profile define S(k) = Σ q_i sin(k z_i). I expect
`J = −(2C/π) ∫₀^∞ K₀(kd) S₁(k) S₂(k) cos(ks) dk`.
For identical independent draws of profiles and heights the corresponding integrand
apart from the minus sign and positive kernel becomes
`|mean[S(k) exp(ik height)]|²`. A common continuous distribution of random heights
alone should therefore never give a positive mean J. This is a prediction about
the mean pair coefficient, not the order parameter of an interacting system.

1. Predict all identical profiles have negative J at s = 0 in the full sample.
2. Predict all 21 distinct pairs also have negative J at s = 0 for d = 6, using MMFF94
   and the lower-energy minimum of the two batches for each molecule.
3. Predict the axial point dipole comparison overstates |J| of RFM-5 at d = 6 and
   s = 0 by more than a factor of three for that primary charge and geometry.
4. Predict J3 has a larger |J| than RFM-5 in that primary comparison.
5. Predict at least one of the 21 pairs changes J sign across charges, batches or d
   at s = 0. Compare each charge prescription consistently on both sides. Allow
   the two batch draws to vary independently.
6. Predict no positive J in the common independent selection even with different
   preferred heights. Test a finite asymmetric example using all 14 MMFF94 profiles,
   equal weights, height (i mod 5) × 3 Å in inventory order, i from 0 and d = 6.

## Q71 · correlated offsets

Search s from 0 to 20 Å by 0.25 Å for all 28 graph pairs. A common optimum maximizes
the minimum J across d, both charge sets and all four batch combinations at a single
s. Give the independent primary optimum at d = 6 for comparison. Use the full range
even if an axial translation this large would not belong to a dense film. Separately,
limit s to [0, 8] Å. Compare d = 6, primary RFM-5, with the fixed-offset bias fields.
Repeat the full-range common search on a half-step grid.

1. Predict RFM-5's primary J first becomes positive beyond 5 Å.
2. Predict its maximum J over [0,20] exceeds 0.10.
3. Predict its maximum on [0,8] is below the zero-field square Ising critical
   coefficient `asinh(1)/2`.
4. Predict at least one graph pair has positive worst-case J at some common offset
   on [0,20], but none exceeds the same critical value on that search.
5. Predict at least one of the seven primary self pairs prefers some positive J
   yet at its primary J maximum the lowest anti state lies below the lowest parallel
   state due to the two opposing one-site terms.
6. Predict that a centered Gaussian *difference* with 6 Å standard deviation reduces
   |mean J| of the primary RFM-5 pair below 60% of its zero-offset value. Use d = 6.

## Q72 · a way around the identical-profile restriction

Construct two explicitly synthetic charge distributions. Both have ±q at ±10 Å,
q chosen for 10 D. At ±2 Å add ±x and at ±7 Å add ∓2x/7. Use x = +0.50 and −0.50
in electron charges. These are inversion-odd profiles with identical dipole and no
local fields at zero offset. The second term changes no dipole. No atom, structure,
valence or feasibility claim. With separate complementary sites on a bipartite square
lattice, retain nearest neighbors only. Compare pure, random and strictly alternating
placements. Use the exact [zero-field square-lattice formula](https://www.scholarpedia.org/article/Ising_model%3A_exact_results)
only on a uniform ferromagnetic bond network, reporting spontaneous sign order in a
selected phase. No interpretation as angular tilt, kinetic or gel order.

1. Predict the two pure registered profiles each have J < 0 but the cross J > 0 at d = 6.
2. Predict the alternating toy at d = 6 exceeds the square threshold at x = 0.50.
3. Predict the same toy falls below that threshold at d = 8.
4. Predict random independent mixing at any composition cannot give positive mean J.
5. Predict at least 70% unlike neighbors are needed to change the mean sign at d = 6,
   equimolar with equal numbers of AA and BB pairs among the remaining contacts.
6. Predict a difference-offset Gaussian width of 2 Å cuts the cross J at d = 6 by
   more than half, relative to its zero-width value.

Give the needed strength for 90% sign order and sensitivity to width. Check the four
energies against the Fourier coefficient, origin and exchange symmetries, positivity
of the zero-offset Gram matrix and a charge-neutral far-field control. These eighteen
comparisons use the declared grid. Keep misses and distinguish a mathematical example
from evidence of real co-ordering, a usable crosslink or a polar phase.
