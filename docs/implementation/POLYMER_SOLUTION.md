# Chain lengths in a solvent

What does the longest tail of a molar mass distribution change? In the example below both distributions
have the same number average, weight average, dispersity and local stability limit. Only one can lower
its energy by separating.

## Try the two traces

From the repository root with the [staged command](../../annex/README.md) on your path, use

```bash
fchem polymer solution annex/fchem-cli/examples/inputs/two-chains.gpc \
  --segment-g-mol 100 --solvent-segments 1 --polymer-volume 0.01 --chi 2.1 --source 'invented solution'
fchem polymer solution annex/fchem-cli/examples/inputs/longer-tail.gpc \
  --segment-g-mol 100 --solvent-segments 1 --polymer-volume 0.01 --chi 2.1 --source 'invented solution'
```

| Number amounts | Mn (g/mol) | Mw (g/mol) | Local curvature | Verdict in this model |
|---|---:|---:|---|---|
| 1 at 100, 3 at 300 | 250 | 280 | Positive | Stable |
| 3 at 200, 1 at 400 | 250 | 280 | Positive | Splits |

The second feed has 40% of its polymer mass in the 400 g/mol slice. That slice accounts for **4/7**
of an infinitesimal increase in polymer volume in the least costly direction. A much larger change can
put enough of those chains together to offset the entropy cost of separating. The trial in the JSON
exhibits one such change.

Add `--phases` to either command to ask where each chain ends up. For the second trace, the
polymer-rich phase occupies about 0.111% of the volume. It contains about 22.57% of the 400 g/mol
chains and 1.77% of the 200 g/mol chains. The [phase guide](CHAIN_FRACTIONATION.md) gives the
material balance and a case where nearly all the long chains enter a very small phase.

Use `polymer mwd FILE` to check the distribution. For `polymer solution FILE`, give

- A calibrated trace with `number` or `weight` on line 1 and the standard on line 2. Write a slice unit
  after the basis, for example `number kg/mol`. Use `g/mol` (the default), `kg/mol` or `kDa`. List increasing
  molar masses with nonnegative relative amounts. Each positive slice is a separate species. The command
  converts masses to g/mol before dividing by `--segment-g-mol`. Use `-` for standard input.
- A polymer mass in g per mole of reference sites, a solvent molecular volume in those sites and
  a polymer volume fraction strictly between zero and one. Share one site volume across the model.
- The common solvent interaction χ per site, as a point or a closed range such as `0.4..0.6`.
  State the temperature, pressure and origin of the parameters in `--source`. The examples are invented.

The result is **Estimated**. The model assumes an incompressible mixture of one solvent and free chains
of identical chemistry with equal specific volumes. It omits crystallization, crosslinks, transport and
kinetics. A GPC standard alone does not establish the absolute mass scale. Check that scale independently
and measure the compositions and chain distributions of equilibrated phases at the stated conditions.

## How far is the feed from separation?

Keep the polymer volume fraction and all chain amounts fixed. Increase the common interaction χ.
For these invented feeds, at what interaction does some redistribution first lower the energy?

```bash
fchem polymer solution annex/fchem-cli/examples/inputs/longer-tail.gpc \
  --segment-g-mol 100 --solvent-segments 1 --polymer-volume 0.01 \
  --chi 2..2.25 --locate-limit 0.001 --source 'invented solution'
```

The requested width is an absolute difference in χ. The reader keeps one globally stable setting
and one setting with a strictly negative trial. In this example, eight bisections leave a gap of
1/1024. The last two columns below give the exact settings on each side.

| Polymer volume | GPC file | Stable through χ | Splits from χ |
|---|---|---:|---:|
| 1% | `two-chains.gpc` | 2.197265625 | 2.1982421875 |
| 1% | `longer-tail.gpc` | 2.0380859375 | 2.0390625 |
| 80% | `two-chains.gpc` | 1.703125 | 1.7041015625 |
| 80% | `longer-tail.gpc` | 1.716796875 | 1.7177734375 |

For the 80% rows use `--polymer-volume 0.8 --chi 0..2` with the same width. **The ordering
reverses.** With 1% polymer the distribution with the longest chains separates first. With
80% polymer that distribution stays stable longer as χ increases. Neither Mn nor Mw
distinguishes the two feeds. In both comparisons the local threshold is identical across feeds.

In `--format json`, `feed.chi` retains the search range. Read `stable_through_chi` and
`splits_from_chi` as exact fractions. The reported trial uses the latter interaction. Its strictly
negative distance establishes one direction of energy decrease. It need not be the minimizing
trial or the composition at the transition. The search fits no temperature dependence, identifies
no cloud temperature and gives no bound on errors in masses or solvent parameters.

The two ends must straddle a change and the width must be positive. A split at the lower end
calls for a smaller starting χ. Stability at the upper end calls for a larger ending χ. If the
declared parameters leave no defensible wider range, report the one-sided result with the ordinary
command. Test the material by equilibrating it under the declared conditions and measuring both
phase composition and chain distributions.

## A split you can check by hand

```bash
printf 'weight\nillustrative standard\n100 1\n4000 1\n' | \
  fchem polymer solution - --segment-g-mol 100 --solvent-segments 1 \
  --polymer-volume 0.01 --chi 1 --source 'invented solution'
```

Let `a` denote the feed, `y` a proposed trial, and `N` the segment counts. Fractions refer to total
mixture volume. The trial chosen by the search can differ from this one.

| Component | N | a | y |
|---|---:|---:|---:|
| Solvent | 1 | 0.990 | 0.400 |
| Short chains | 1 | 0.005 | 0.005 |
| Long chains | 40 | 0.005 | 0.595 |

Write `p` and `q` for the total polymer fractions in the feed and trial. Define
`B(y,a) = y ln(y/a) − y + a` with `B(0,a) = a`. The tangent-plane distance in units of thermal energy
per site is

```text
D = Σ B(yᵢ, aᵢ)/Nᵢ − χ(q − p)²                 (sum includes solvent)
  = B(0.400, 0.990) + B(0.595, 0.005)/40 − (0.60 − 0.01)²
  ≈ −0.0642567
```

A negative distance proves a split lowers the energy. The trial is a witness. It does not say that
the phases have these compositions or predict how much of either would form.

The chain number average is only 80/41 sites. Fixing every trial's chain proportions gives exactly the
binary model with that length, which stays mixed. The unconstrained length distribution can split, even
though its local limit is χ ≈ 2.94407. Changing the polymer fraction to 0.25 takes that local limit to
about 0.76423, so small fluctuations can now lower the energy too.

## How the search checks all trial compositions

The model uses the [FW-72 distance](../../crates/fchem-elements/src/enclosure/phase_tpd.rs). Chains
interact only with solvent through the same χ, so the interaction term depends only on q. The remaining
chain entropy is strictly convex. At fixed q in (0,1) its unique minimum has

```text
yᵢ = aᵢ exp(Nᵢ t)          Σ yᵢ = q             (polymer slices only)
```

All slices move in the same direction as t increases. Differentiate the sum with respect to t to get
`M(q) = Σ Nᵢ yᵢ`. The curvature after minimizing over chain proportions is
`1/M(q) + 1/[Nₛ(1−q)] − 2χ`, where Nₛ is the solvent's segment count. At the feed, `M(p) = p Nw`.
Consequently the local threshold `spinodal_chi` uses the weight average Nw, and
`mode_share = Nᵢ aᵢ / M(p)`. Holding all proportions fixed would replace Nw by Nn.
Neither local threshold decides global stability.

The [search](../../annex/fchem-rung-meso/src/migration/solution.rs) covers the closed interval [0,1]
with boxes [l,h]. Each discharged box has one of two lower bounds.

1. On the entire path from p to any q in the box, `M(q) ≤ M(p) + Nmax max(0,h−p)` and the solvent
   fraction is at most `1−min(l,p)`. If these give nonnegative curvature, no point on the path can be
   below the feed tangent. This covers the zero of D at the feed.
2. Otherwise use a line supporting each entropy term. For every real t,
   `B(y,a)/N ≥ t y − a(exp(Nt)−1)/N`. Use the same t for every chain and a separate tangent for the
   solvent. With the interaction added, the bound is concave for positive χ. Two nonnegative
   endpoints cover every trial in the box, including absent components. For χ ≤ 0 the distance
   is a sum of nonnegative terms.

Bisection proposes support lines. Their validity is independent of convergence. An unsuccessful lower
bound cannot establish a split. Proposed compositions are rounded on a common grid, conserving total
volume exactly, then checked by the full component-by-component FW-72 distance with outward arithmetic.
The witness must have a strictly negative upper bound. For a χ range, D decreases with χ at every
fixed trial. A split at the low end covers the range, as does stability at the high end. Opposite
verdicts or an inconclusive search give `FCHEM-CLM-BOUND-UNPROVEN`.

The full check uses at most 1024 positive slices, 8192 boxes and 131072 slice and box pairs. Each
endpoint can try up to eight full witnesses. A separate binary check gives `fixed_shape` and may be
undecided even when the unconstrained mixture demonstrably splits. No result authorizes a diffusion
calculation, predicts service life, fits an interaction parameter or enters the measured corpus.

### Why the bracket holds

Write the entropy cost at a fixed trial as E. Its distance from the feed tangent is
`E − χ(q − p)²`. At fixed total polymer volume `q = p` interactions cancel and the entropy
cost cannot be negative. At every other trial the distance decreases strictly as χ increases.
Thus a full stability proof at the lower setting covers every smaller interaction, and the
checked upper trial stays favorable at every larger interaction. Only a decisive midpoint can
move an endpoint. An unresolved midpoint produces a refusal.

An exact bound handles equality at the symmetric critical point. Let L be the largest segment
count, including solvent. Along the minimum entropy path, `M(q) ≤ L q`. Its total entropy
curvature is at least `(1/q + 1/(1−q))/L ≥ 4/L`. Subtracting `2χ` therefore preserves
convexity through `χ L = 2`. For equal counts and a half-volume feed this also equals the
spinodal. Away from this special case the bound can be conservative.

The search shares the box budget across both ends and every midpoint. It allows at most
32 bisections and 40 complete trial evaluations, with at most eight trials at one setting.
A resource or precision failure gives no bracket.
