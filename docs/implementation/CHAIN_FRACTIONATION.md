# How much of each chain reaches the rich phase?

A small second phase can carry most of the long chains. To ask where the chains go at equilibrium,
use `--phases` with **one** value of χ. Start with equal masses of two chain lengths in a very dilute
solution. Run this from the repository root with the [staged command](../../annex/README.md).

```bash
printf 'weight\nillustrative standard\n100 1\n4000 1\n' | \
  fchem polymer solution - --segment-g-mol 100 --solvent-segments 1 \
    --polymer-volume 0.01 --chi 1 --source 'invented solution' --phases --format table
```

## Read the amounts

The feed has 1% polymer by volume. In the stated model the polymer-rich phase occupies about
**0.759% of the feed volume** and contains about **99.03% of all long chains**. The polymer-poor
phase occupies the other 99.241% and holds almost all the short chains. The distinction between
phase volume and destination matters when choosing which layer to sample.

| Species | Fraction of the feed | Concentration in the poor phase | Concentration in the rich phase | Share of this species in the rich phase |
|---|---:|---:|---:|---:|
| Solvent | 0.99 | 0.994961 | 0.341404 | 0.002618 |
| 100 g/mol | 0.005 | 0.004990 | 0.006327 | 0.009606 |
| 4000 g/mol | 0.005 | 0.000049 | 0.652269 | 0.990300 |

All inputs are invented. Numbers above are rounded, **Estimated** results of the declared
incompressible Flory-Huggins model. Use the intervals in the JSON for comparisons.

- `phases.rich_share` gives the volume of the rich phase divided by the total volume.
  `phases.polymer_in_poor` and `phases.polymer_in_rich` are the total polymer volume fractions
  inside each phase.
- Each positive trace row has `in_poor`, `in_rich` and `sent_to_rich`. The same three quantities
  for solvent appear under `phases.solvent`. The concentrations in each phase sum to one.
  To recover the feed concentration of a species, weight its concentrations by the two phase
  volumes. To recover its share delivered to the rich phase, divide its amount there by the
  total feed amount of that species.
- `phases.energy_decrease` is the energy saved per reference site relative to the homogeneous
  feed. The negative `trial.tpd` in the original [stability test](POLYMER_SOLUTION.md)
  shows that some separation is favorable. That trial serves a different purpose from the
  two final compositions and does not have to match either of them.
- A stable feed retains the ordinary `stable` answer with a null trial and no phase pair.
  To locate the transition in χ, give a range with `--locate-limit` in a separate call.
  A range cannot stand in for one set of conditions when asking for phase amounts.

The solvent size, polymer segment mass, χ and chain distribution have to refer to the same
conditions. All chains must have the same chemistry and specific volume. The result applies
to free chains at equilibrium. It omits crystallization, crosslink elasticity, time, diffusion,
and uncertainty about the interaction and the calibration. Check the mass scale independently.
Equilibrate the actual sample at the stated temperature and pressure. Measure phase volumes,
solvent content and the chain distribution in **both** layers, with a material balance against
the original trace.

## Derivation

Let `aᵢ` be the feed volume fraction of polymer slice i and `Nᵢ` its size in reference sites.
Let `xᵢ` and `yᵢ` be its concentrations in the poor and rich phases. Write x and y for the
sums over polymer slices, so the solvent fractions are 1−x and 1−y. A common exchange
potential for a given slice requires the same tilt `t = ln(yᵢ/xᵢ) / Nᵢ` across all slices.
If u is the volume share of the rich phase, material balance gives

```text
zᵢ = exp(−Nᵢ t)                  dᵢ = u + (1−u) zᵢ
yᵢ = aᵢ / dᵢ                     xᵢ = yᵢ zᵢ
(1−u) xᵢ + u yᵢ = aᵢ            u yᵢ / aᵢ = u / dᵢ
```

This form avoids computing a potentially enormous ratio for the longest chains. It also
shows why the share delivered to the rich phase increases strictly with chain length when
`t > 0` and `0 < u < 1`. The two remaining equations enforce equal slopes and intercept
of the free-energy tangent. With solvent size Nₛ, set `k = ln((1−y)/(1−x)) / Nₛ`.

```text
t − k − 2χ(y−x) = 0
k + (y−x)/Nₛ − Σ (yᵢ−xᵢ)/Nᵢ + χ(y−x)(y+x) = 0
```

The [solver](../../annex/fchem-rung-meso/src/migration/solution/phases.rs) proposes t and u
with damped Newton steps. For dilute feeds it can start near a small rich layer. Guess
`x ≈ 0` and `1−y ≈ exp(−χNₛ)` in the first equation. That gives `t ≈ χ(2y−1)`. At a positive
tilt each `yᵢ` decreases with u, so bisection can propose a volume share even when the rich
phase occupies much less than 1% of the feed. The guess affects only the search.
The solver checks a box around the proposal with the network library's
interval Krawczyk step. Contraction and strict interior inclusion are both required.
The enclosure must give distinct compositions bracketing the feed, positive amounts,
and a strictly positive energy gain. A common tangent alone can still leave a third
phase below the line.

To check every other composition, minimize the entropy at fixed total polymer concentration
as in the [global stability test](POLYMER_SOLUTION.md#how-the-search-checks-all-trial-compositions).
Near either enclosed phase, strictly positive curvature along the entire path from that
phase excludes equality anywhere except at the phase itself. Elsewhere the solver uses a
supporting line for each entropy and the full interaction term. The resulting lower bound
is concave in total polymer fraction, so strictly positive values at the two ends of a cell
suffice. This check covers zero concentrations and pure compositions. All phase mixtures
lie on or above the same supporting plane. The two reported phases attain it and conserve
every species, so no other split can lower the energy.

A single occupied chain size **exactly equal** to the solvent size N has a shorter proof.
With d = 1−2x on the polymer-poor side, the sign of the free-energy derivative is the
sign of χN − H(d), where

```text
H(d) = ln((1+d)/(1−d))/d = 2(1 + d²/3 + d⁴/5 + …).
```

For 0 < d < 1 this increases strictly from 2 to infinity. When χN > 2 the energy
falls to a unique minimum on the poor side and then rises toward the centre.
Reflection gives the other minimum. The horizontal line through them is therefore
a global support. Bisection brackets the positive gap d. If rounding obscures a sign,
the derivative of H with respect to d² is at least 2/3, so the residual still bounds
the error in d². The lever rule gives u = 1/2 + (p−1/2)/d and the tilt is χd.
Every bracket probe counts against the phase budget, up to 64.

The initial stability check and the global tangent check share a limit of 8192 cells
and 131072 slice and cell pairs. Their counts are `feed_boxes` and `phase_boxes`.
The proposal search permits at most 1024 function evaluations and 262144 slice evaluations
across starts. There are at most 32 starts and four enclosure attempts per candidate.
If the pair or the global check remains unresolved, the command returns
`FCHEM-CLM-BOUND-UNPROVEN`. Repeat without `--phases` for the simpler stability question.
An unresolved calculation gives no phase volumes or authority for a migration model.
