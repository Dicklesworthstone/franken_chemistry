# How much rotation is compatible with a stable junction?

[Decisions](README.md) · [Point supports](JUNCTIONS.md) · [Opposite roles](PAIRS.md) ·
[Test on new shapes](SHAPES.md) · [Replay](REPLAY.md)

**There is a sharp bound in the harmonic problem.** For a fixed molecular minimum,
an upper limit on the support stiffness and a limit on the thermal tilt, the largest
possible mean signed rotation follows from two 2×2 matrices. It can be attained in
this mathematical model by allowing two specific combinations of movements of the
three contacts. The bound says how much a junction *could* turn. It cannot say how
to make a polymer impose these correlations or which conformation would be present.

All numbers are **Estimated**. The two J3 structures, point supports, charge convention
and spring unit k₀ come from [Q63–64](JUNCTIONS.md). Use the parallel film of [Q93](PAIRS.md)
with a separately matched volume fraction per charge description and minimum. The
combined test asks for rms tilt ≤0.30 rad, terminal |e| ≥10 mC/m² and |d| ≥5,000 pm/V.
I separately check whether every Cartesian projection of each contact has rms ≤1 Å.

## What can go wrong with simply making contacts softer? · Q94–96

Use an independent spring at each of three centers. Let motion along the molecular
axis have multiplier x and either transverse component multiplier t. The two local
directions perpendicular to the axis become two tests of simple shear.

At (x, t) = (500, 0.01) the first minimum turns by −0.9999 per unit shear. The other
turns by −0.878. Even the rigid control on the second minimum gives only −0.919.
The large thermal contact excursions of 52.6 and 56.4 Å invalidate a local interpretation.
Six primary cases on the first minimum pass the original three tests. None of the
112 geometry and spring combinations passes the extra 1 Å test under either charge model.
The softest passing lateral restraint still permits excessive positional drift.

Instead, describe a shared support law by a 9×9 matrix K. A contact displacement c pays
`(c−Tγ)ᵀK(c−Tγ)/2`. The two columns of T move the centers along the original molecular
axis in proportion to their transverse locations. V denotes the transposed shear.
Center the contact positions first. Then T−V is the displacement of a rigid rotation
and the corresponding change in the transverse projection of the molecular axis is −I.

For any requested 2×2 gain A, take the columns of

    W = T − (T−V)A .

Let K vanish in their span and equal kI in its orthogonal complement. Contact
displacement `(T−V)Aγ` now requires no internal distortion and no spring energy.
The entire molecule rotates with angular derivative −A. For the geometry to have
a unique response K must still restrain all rigid motions. That condition is checked.
This construction imposes correlated movements using a hypothetical support law.

With scalar A = aI, k = 500k₀ and a = 0.05, 0.10, …, 1, the first minimum passes
all four primary tests for 19 of 20 settings. The second passes none, even though
the desired deterministic rotation is reproduced. At a = 0.50, the two local rms
angles are 0.254 and 2.279 rad. At 2.279 rad the linear calculation has lost its
thermal interpretation.

Giving the released directions a residual stiffness of k₀ still leaves 19 individual
primary passes, all on the first minimum. With 10 k₀ there are none. I also exchanged
the two guides, aligning contact frames without reflection or relabeling. At a = 0.10
and 0.1 k₀ residual stiffness, each borrowed guide passes the four primary tests on
the other molecule. Those two different guides change the original target and do not
amount to a single robust design. [Forecast](GUIDE_FORECAST.md) · [Solver](guide.py) · [Results](guide.json)

## A bound over *all* passive support matrices · Q97

Hold the coordinates, intramolecular Hessian and the reference contact positions fixed.
Allow `0 ≤ K ≤ kI` in the positive semidefinite order. Require a unique supported minimum.
Probe the two tilts with generalized torque τ. After minimizing the internal and rigid
displacements, write the energy as

    F(γ,τ) = γᵀ B γ / 2 − τᵀ Θ γ − τᵀ C τ / 2 .

Here B is the mechanical energy curvature, Θ is the tilt per shear, and C is the
tilt compliance. Subscript 0 denotes kI. All directional matrices use molar energy
in consistent units. Let c be the variance limit 0.30² divided by RT and put
U = cI − C₀. If U has a negative eigenvalue no weakening can pass the thermal test.

For any imposed displacement and torque, weakening a positive spring lowers or preserves
the energy of every trial state and hence its minimum. Therefore

    F₀ − F ≥ 0      implies      [ B₀−B        (Θ−Θ₀)ᵀ ]  ≥ 0 .
                                   [ Θ−Θ₀          C−C₀  ]

Since B ≥ 0 and the thermal requirement is C ≤ cI, replacing the diagonal blocks
by B₀ and U preserves that inequality. Write the cross block as
`U¹ᐟ² R B₀¹ᐟ²` for some R of operator norm at most one. This follows by whitening
each diagonal block and taking the Schur complement. Use the range of each block
if singular. Maximizing the signed trace gives

    −tr(Θ)/2 ≤ [−tr(Θ₀) + ‖B₀¹ᐟ² U¹ᐟ²‖*] / 2 .

The star denotes the sum of singular values. The trace maximum follows by rotating
into the singular-vector bases, where each diagonal element of R has magnitude
at most one. For the square roots, the code requires strict positivity.
For an equal rotation in both directions, test Θ = −aI directly in the block
inequality. This gives a scalar interval which can be much narrower.

### Why the bound can be reached here · Q98

With a rigid rotation subtracted, the original kI response to a target W has
curvature B₀ and tilt Θ₀ + A. The released support is equivalent to allowing free
amplitudes along W in the original spring target. Minimizing over these amplitudes
adds to the tilt compliance exactly

    (Θ₀ + A) B₀⁻¹ (Θ₀ + A)ᵀ .

Take `B₀¹ᐟ² U¹ᐟ² = L Σ Rᵀ` and set `A = −Θ₀ + s U¹ᐟ² R Lᵀ B₀¹ᐟ²`.
The increase is s²U. At s = 1, the thermal budget is saturated in both directions,
the rotation has the bound's trace and the added mechanical energy is zero. This
is a local result about the free rigid rotation and quadratic springs. The
positive-definite supported problem and the availability of the two free target
columns matter. A guide cannot evade the cost of a separate load-bearing matrix.

| J3 minimum | Ratio of transverse singular values | Maximum equal rotation at 500 k₀ | Maximum mean at 100 k₀ | At 300 k₀ | At 500 k₀ |
|---|---:|---:|---:|---:|---:|
| 8191 | 2.02 | 1.591 | 1.091 | 1.583 | 1.824 |
| 65537 | 58.12 | **0.0369** | 0.643 | 0.835 | **0.928** |

In the second geometry the transverse positions span 4.124 and just 0.071 Å in
principal coordinates. An equal response demands too much along the weak direction.
The block inequality survived the 632 guide and directional cases and 600 further
random spring matrices. The proof gives the general argument. The numerical checks
help catch errors of sign, normalization and coordinate transport.

At k = 500 k₀ and s = 0.70 both charge models pass all four tests in both original
geometries. I predicted the alternate would fail. At s = 1 the worst contact rms
is 1.22 and 1.29 Å. Maximizing rotation did not maximize the usefulness of the film.
The calculation uses the geometry and Hessian of each individual structure to choose
its own guide. [Forecast](LIMIT_FORECAST.md) · [Solver](limit.py) · [Results](limit.json)

The more useful outcome was the search for an arrangement where three **ordinary**
attachments suffice. The [fresh structure comparison](SHAPES.md) shows how much
harder that question is and why an isolated success needs a population test.
