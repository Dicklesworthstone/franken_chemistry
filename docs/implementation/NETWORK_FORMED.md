# Will this coating gel, and how much mass can stay soluble?

The [J-B-01 recipe](../../data/journeys/j-b-01-network/recipes/network.toml) is illustrative. At 90% conversion,
every permitted combination of assays gives a gel in the ideal model. The soluble mass can still exceed 2%.
Here is the question for a batch whose conversion is known only to lie between 84% and 100%.

```bash
fchem network formed data/journeys/j-b-01-network/recipes/network.toml \
  --functionality polyester_diol=2 --functionality triol=3 --functionality hdi_trimer=3 \
  --water-network bifunctional-linker --conversion 0.84,1 --sol-max 0.02 --locate-conversion
```

Use `--format json` for the bounds, assumptions, conversion guide and replay record. A dash in place of the recipe
reads the same TOML from standard input. Repeat the conversion for an exact value, as in `--conversion 0.90,0.90`.
Omit the last two options to inspect gelation and soluble mass without imposing a sol limit. The 2% limit belongs
to this example.

## Read the result

The balance dispenses 70 g of diol, 10 g of triol, 0.06 g of residual water and 41.53 g of isocyanate. The
calculation holds those amounts fixed as the grade assays vary. Recomputing the dose at each assay to hit a
target index would answer a different question.

| Fraction of limiting groups reacted | Positive gel | Sol at most 2% of reactive mass |
| --- | --- | --- |
| 0.60 | None | None |
| 0.64 | Some batches | None |
| 0.84 | All | None |
| 0.90 | All | Some batches |
| 0.95 to 1 | All | All |

For a point check, use the equations below with the two hydroxyl numbers in mg KOH/g and NCO in mass percent.
The table gives rounded model estimates at 90% conversion. These points illustrate the change of decision.
The solver uses the entire continuous assay range.

| Diol OH | Triol OH | NCO (%) | Sol (% of reactive mass) |
| ---: | ---: | ---: | ---: |
| 116 | 340 | 21.5 | 1.285 |
| 112 | 330 | 21.8 | 1.856 |
| 108 | 320 | 22.1 | 2.717 |

In the first row the isocyanate is closer to stoichiometric balance than in the last. Change only its dose to
35 g and the direction reverses. Now active hydrogen is in excess. At 95% conversion these same first and last
assays give about 3.96% and 1.29% sol respectively. At 39 g the limiting side can change **within** the box.

`gel` and `within_limit` are separate tests. The joint `verdict` requires both on the same batch. A value of
`mixed` needs realizable outcomes on both sides. A loose enclosure crossing the limit can leave the outcome
`unresolved`. With no limit there is no joint decision (`bounds_only`).

If you request the guide, compare the **upper** end of your conversion measurement with `fails_through` and
the **lower** end with `passes_from`. A measurement wholly at or below the first bound fails for every assay.
One wholly at or above the second passes for every assay. Stay inside the requested conversion interval.
A missing bound gives no such guarantee. The gap can include unresolved numerical cases. Neither bound gives
a cure time.

## From assays to a gel point

Use equivalents of reactive groups. For diol and triol, multiply grams by OH number and divide by 56,105.
For isocyanate, multiply grams by the NCO mass fraction and divide by 42.017 g per equivalent. Counting water
as a bifunctional linker contributes two equivalents per 18.015 g. This choice has to be explicit.

Let `eᵢ` be the equivalents of species i with `fᵢ` groups per molecule. Side A carries active hydrogen and side B
carries NCO. Within each side let `H = Σ eᵢ` and `G = Σ eᵢ (fᵢ − 1)`. At conversion p of the limiting groups,
`L = p min(H_A, H_B)` links give group conversions `p_A = L/H_A` and `p_B = L/H_B`. Following two successive
links in a random tree gives the mean number of onward branches

```text
p_A p_B (G_A/H_A) (G_B/H_B) = p² F
F = G_A G_B / max(H_A, H_B)².
```

The model requires `p² F > 1` for a positive gel. The comparison uses exact rationals, including equality.
For the original recipe the threshold varies from about 0.62433 to 0.65384. It is unreachable if it is at least
one. If F can vanish, the command gives no finite threshold interval. The strict comparison still works.

The [formation solver](../../annex/fchem-rung-network/src/range/formation.rs) finds the extrema of F as follows.

* For the minimum, take the lesser of the minima with each side alone in the denominator. For the A denominator,
  minimize G_B independently. At each H_A, fill the lowest functionalities first to minimize G_A. On each linear
  piece, `(aH+b)/H²` with `a ≥ 0` has its minimum at an end. Swap A and B for the other calculation.
* For the maximum, cap both totals at M. On each side allocate available equivalents to the highest
  functionalities first. Each maximum G divided by M is piecewise linear in `1/M`. Check the product at
  the breakpoints and at any interior maximum of each quadratic piece. A corner scan alone can miss a gel.

## From gelation to soluble mass

Assume equal reactivity, random A–B links, no loops and no side reactions. Let `u_A` be the chance that an A
group does not reach an infinite network. Use the smallest nonnegative solution in the unit square.

```text
u_A = 1 − p_A + p_A Σ_{i in B} (eᵢ/H_B) u_B^(fᵢ−1)
u_B = 1 − p_B + p_B Σ_{i in A} (eᵢ/H_A) u_A^(fᵢ−1)
w   = Σ mᵢ u_side(i)^fᵢ / Σ mᵢ
```

A molecule stays soluble when all its groups miss the network. The sums for w include the full mass of each
reactive precursor including water. The command lists other ingredients in `excluded_slots`. It makes no
correction for gas loss. Without a positive gel the model assigns w = 1, including at the critical point.
With equal equivalents of two trifunctional grades, above p = 1/2 this reduces to `w = ((1−p)/p)³`.

The [assay solver](../../annex/fchem-rung-network/src/range.rs) bounds w by subdividing the assay ranges.
At fixed assays, increasing p only adds links. The largest sol is therefore sought at the lowest conversion and
the smallest at the highest. Each extremum gets up to 2,000 child boxes. The guide uses up to ten bisections per
side with up to 128 child boxes per extremum at each trial. It retains only conversions that settle the whole
assay range. A smaller budget can widen the gap.

The sol test includes equality. A ceiling below one already requires a positive gel. At a ceiling of one,
the separate gel test decides the joint verdict. For exactly zero sol the solver checks stoichiometry directly.
The ideal zero-sol comparison requires full conversion, exact balance, no monofunctional species and some
branching. A displayed lower bound of zero alone cannot establish that this occurs.

## What would decide the real question?

Measure group content and conversion on the same batch. Check gelation by rheometry. The
[extraction example](../delivery/FW-82/EXTRACTION.md) compares what successive washes remove with the
ideal calculation. Establish exhaustion, exclude network damage and account for volatiles and nonreactive
ingredients before inferring chemical sol. These `Estimated` results carry no grant for a real coating, tack
or service life.

The [solver tests](../../annex/fchem-rung-network/tests/formation.rs) include an interior gel maximum,
a change of limiting side and the balanced trifunctional calculation. The
[command tests](../../annex/fchem-cli/tests/network_formed.rs) exercise the recipe, refusals, both sides
of the guide, input identity and replay.
