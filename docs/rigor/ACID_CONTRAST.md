# Does the predicted butanoic acid activity reverse the observed order?

**Estimated · BD-554 · fc-bd-001-rkqel · exposed comparison.** No. Original UNIFAC still gets the
order wrong when each temperature can move by 3 K and each mole fraction by 0.05. This conclusion
requires a stable **pure butanoic acid** crystal at the warmer event. Without that assignment the
same stress test leaves both ideal and group models unresolved. The most useful next observation
is the identity and composition of the last crystal in group 13, row 10.

The [earlier comparison](../lab-notebook/thermal-memory/extension/ACTIVITY.md#what-does-the-butanoic-acid-contradiction-require)
used a nominal model ratio of 1.30335. That number cannot be compared directly with a threshold
computed at changed compositions. The [replay](../delivery/BD-554/acid_contrast.py) moves the
composition and the model activity coefficient together. It uses no pure fusion constants.

## The two states

Read [Noshadi and Sadeghi](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.12.035.html)
in source order starting at one. The cold mixture is butanoic plus pentanoic acid, group 26 row 8.
The warm mixture is formic plus butanoic acid, group 13 row 10. Complement the reported warm
fraction to obtain the butanoic fraction. Both groups use 84.5 kPa. The stress intervals leave at
least 1 K between the temperatures. These widths have no joint confidence interpretation.

At common pressure, positive pure fusion heat makes the saturation activity increase with temperature.
The cold liquid must be at or below saturation with respect to the accessible pure crystal.
The warm liquid must be saturated if that crystal is last. This requires
`D = ln(x_c γ_c) − ln(x_w γ_w) < 0`. The cold crystal assignment is unnecessary.
See [the original transfer argument](../delivery/BD-554/ALCOHOLS.md#does-identifying-the-crystal-matter-for-acids).

| Independent half-width in x | Required γ_w/γ_c above | Loose lower bound on D | Minimum D, rounded |
| ---: | ---: | ---: | ---: |
| 0 | 1.53588 | 0.16291 | 0.16291 |
| 0.010 | 1.47663 | 0.10103 | 0.13683 |
| 0.025 | 1.39277 | 0.00759 | 0.09723 |
| 0.050 | 1.26495 | −0.15041 | 0.02984 |

At ±0.05 the gap is still greater than 0.02983. Even allowing independent relative changes below
1.49% in **both modeled activities** cannot close it. The adverse change multiplies their ratio by
`(1−e)/(1+e)`. This is an error budget, without any claim about achievable instrument precision.
If the model is right and the last solid instead contains butanoic acid in a mixture, that component's
solid activity relative to its stable pure crystal must be below 0.97061. The implied reduction in its
chemical potential exceeds 61.52 J/mol. This is a condition on the component, not a bulk latent heat.

The first forecast (EE `mem_01MAB9Y2RXEFZVNM9J7AM23KQB`, Bead comment 2166) expected an unresolved
sign at ±0.05. **That forecast failed.** The unsplit bound uses different compositions in opposing
terms of the same activity. The tighter calculation puts the first possible change of sign between
0.06083984375 and 0.0608642578125 in each composition. At the first width D stays above 0.00005479.
At the second, one explicit corner gives D below −0.00001268. This only clears the order test.
It does not establish the existence of a matching phase diagram.

## Why the limiting corner covers the range

Write `g` for mixing Gibbs energy divided by RT. For a binary with first fraction x,
`d ln a₁/dx = (1−x) g″` and `d ln a₂/dx = −x g″`. Positive curvature puts the smallest activity at
the smallest fraction of the species. For this two-group model the residual contribution to ln γ
decreases or stays constant as T rises. Its tangent excess decreases as the Boltzmann factor increases.
The limiting corner therefore uses a warmer, leaner cold mixture and a cooler, richer warm mixture.
The [tests](../delivery/BD-554/test_acid_contrast.py) check that corner against the separate bulk
Gibbs implementation, with opposite species order in the two mixtures.

For the curvature calculation let r, q and A be the composition averages of molecular volume,
total area and one group's area. Use primes for their constant derivatives. The ideal, size and
shape terms sum to

```text
1/[x(1−x)] + (r′/r)² − 5 (r′q−q′r)²/(r² q).
```

Each of the two residual terms is `q f(A/q)` up to a linear pure reference, with
`f(z) = −z ln d`, `d = p+(1−p)z` and `p = exp(−a/T)` using the directed energy from the other
group to this one. Its second derivative is

```text
−(A′q−q′A)² (1−p)(p+d)/(q³ d²).
```

The cross products are constant. For nonnegative interaction temperatures the factor
`(1−p)(p+d)/d²` decreases with z and p. Take endpoint extrema of the affine quantities and of A/q,
and use the lowest temperature in each pair's boxes. Split the composition interval until the
lower bound is positive or the fixed subdivision budget runs out. The calculation uses exact
rationals for the decoded parameters and directed decimal bounds for exp and ln.

## Cross-check on all ten pairs

Each entry below counts warmer rows among 271 interiors, first using the reported warm assignment,
then requiring a colder counterexample for **each** possible pure last species. Only strictly
separated temperatures count. The two counterexamples can come from different cold rows.
All ten pure endpoints were counted separately and excluded from these interior totals.

| Half-width in x | Ideal | Original UNIFAC, loose | Original UNIFAC, tightened |
| ---: | ---: | ---: | ---: |
| 0 | 8 / 4 | 24 / 19 | 24 / 19 |
| 0.010 | 7 / 2 | 10 / 7 | 10 / 7 |
| 0.025 | 4 / 1 | 1 / 0 | 5 / 2 |
| 0.050 | 3 / 0 | 0 / 0 | 1 / 0 |

Nine pairs cleared the curvature check. The formic and pentanoic pair retained its loose bounds
on every row. At its lowest stress temperature, 97 of 999 interior grid points at steps of 0.001
had a negative upper bound on curvature. At formic mole fraction 0.860 the upper bound is below
−0.28097. Independent finite differences of the activity difference and bulk free energy agreed on
all 999 signs. A homogeneous model liquid is unstable there. No measured liquid split follows.

## What if the same butanoic stock was used twice?

The supplier's 99 mass percent statement does not identify impurities or prove that both samples
used one lot. Keep the [original assumptions](../lab-notebook/thermal-memory/extension/ACTIVITY.md)
of nonreacting molecular impurities of molar mass at least 18 g/mol, with at most 1% impurity by
mass in each stock. The table gives strict lower limits on the required ratio **for pure crystals**.
Unknown impurities can change the model itself. The binary UNIFAC results above exclude them.

| Mole fraction stress | Independent stocks | Shared butanoic stock |
| ---: | ---: | ---: |
| 0 | 1.44503 | 1.48335 |
| 0.050 | 1.19155 | 1.22551 |

Let x and y be the lowest cold and highest warm nominal fractions. Per nominal mole of C4 stock let
a be true C4 moles and b other moles. Let C be the maximum cold partner contribution in non-C4 moles.
Use the maximum C4 contamination D of the warm partner and its remaining non-C4 amount L. These
partner choices simultaneously minimize the cold fraction and maximize the warm fraction.
For a shared stock the ratio becomes

```text
[x a / (y a + D)] [y(a+b)+D+L] / [x(a+b)+C].
```

The first factor increases with a. The second varies monotonically with a+b, with derivative
sign `y C − x(D+L)`. For positive sign take b down to zero. For negative sign take b up to
`(1−a) M₄/18`, making a+b largest at the lowest a. Both cases give a lower bound at a = 0.99.
The code checks both extremes. Independently prepared stocks may use an uncontaminated warm C4 stock.

### How much contamination would change the conclusion?

At ±0.05 in nominal mole fraction, the statement that the two liquids need **different activity
coefficients** survives the 1% stock allowance. The specific threshold 1.2649 is far more sensitive.
For each proposed ratio Γ = γ_w/γ_c, ask when the true fractions could first satisfy
`x_cold / x_warm < Γ`. Vary the common upper limit on impurity mass fraction per stock. Each stock
can have less contamination than the limit.

| Proposed Γ | Independent stocks | Shared butanoic stock |
| --- | ---: | ---: |
| 1 | 4.08759–4.08760% | 8.51827–8.51828% |
| 1.2649 | 7.4698–7.4699 ppm | 13.9823–13.9824 ppm |

Each interval runs from an excluded allowance to one with an explicit blend satisfying the order
test. The units are mass percent or parts per million by mass. The calculations use 40 bisections
with exact fractions. At the lower end use the worst ratio over the stock limits above. This also
covers all smaller allowances because their possible blends form subsets. At the upper end put
18 g/mol diluent in each cold stock and butanoic acid in the warm formic stock. Reuse the diluted
butanoic stock when shared, and take pure butanoic acid in the independent warm preparation.

For allowance q the condition `18(1−q)² > q² M₁`, with M₁ the formic molar mass in g/mol, ensures
that even the most diluted butanoic stock is richer in butanoic acid than the warm partner could be.
Thus the largest warm nominal fraction is still the adverse endpoint. These limiting blends test the
fraction ratio only. Whether their actual activities or solids permit equilibrium remains unknown.
The widths reflect numerical bracketing and imply no assay precision.

## Independent evidence still needed

The public search included common and systematic names, CAS identifiers, Russian-language sources,
phase assays and molecular simulation. No qualifying pair of independent liquid activities and
phase assays was located in 20 targeted search queries.

* [Noshadi and Sadeghi](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2018.12.035.html) inferred activities
  from freezing. [Tadie et al.](https://trc.nist.gov/ThermoML/10.1016/j.jct.2012.09.019.html) measured
  solid–liquid equilibria including butanoic plus pentanoic acid. The latter study was already exposed in
  [the earlier acid comparison](../lab-notebook/thermal-memory/extension/ACIDS.md).
* [Korotkova and Glytyan, figures 1–2 and reference 11](https://ntk.kubstu.ru/data/mc/0056/2288.pdf#page=4)
  point to Kogan, Fridman and Kafarov's entry 678 for formic plus butyric acid. Those atmospheric
  boiling data cannot be transferred to the cold liquid without independent temperature and pressure
  corrections and vapor association information.
* A [UKZN thesis, chapter 3](https://researchspace.ukzn.ac.za/server/api/core/bitstreams/393ae72d-5732-4834-b0ae-d679665b1c09/content#page=47)
  points to a 1999 DECHEMA compilation for butyric plus valeric acid. The thesis's measured isovaleric
  binary has the wrong isomer. The underlying normal-valeric data and low-temperature coverage remain
  unverified. [The five isothermal binaries](https://pubs.acs.org/doi/10.1021/je000205n) miss both
  required pairs. [Pure vapor pressures](https://trc.nist.gov/ThermoML/10.1021/je034180e.html) give
  no mixture activities.

Resolve the warm crystal first. For both states assay actual liquid compositions, stock impurities,
coexisting solids, equilibration and pressure. Compare independent activities relative to pure liquids
at the corresponding conditions, or independently converged excess chemical potentials. Propagate
shared errors jointly. If the ratio's upper bound lies at or below the required lower bound, the joint
premises fail. If the ratio clears it, the ordering alone remains inconclusive. Keep a separate diagram
unseen for prediction. No new measurement, structure-only prediction, validation or admission is claimed.

## Replay

The default tests need no licensed data. The optional archive checks require the existing private
[acid replay directory](../lab-notebook/thermal-memory/extension/ACTIVITY.md#replay) with
`quarantine/j.fluid.2018.12.035.json`, `unifac.html` and the three WebBook pages for C1, C4 and C5
in that same quarantine directory. Preserve all source digests and the original scored notebook.

```sh
B="$PWD/docs/delivery/BD-554"
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
rch exec -- python3 -IB -Werror "$B/test_acid_contrast.py"
cd "${ACID_REPLAY:?}" || exit
rch exec -- python3 -IB -Werror "$B/acid_contrast.py"
rch exec -- python3 -IB -Werror "$B/test_acid_contrast.py" --archive
```
