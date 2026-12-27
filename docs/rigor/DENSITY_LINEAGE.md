# Which 1-butanol mixture was in the tube?

**OPEN · fc-bd-001-etdx1 · 21 December 2026.** Identify the sample by its run and balance record. Using
either 0.4982 or 0.5018 alone to find it could select the wrong mixture. The first record to recover
reads 742.7 kg/m³ at 293.15 K and 10 MPa. Recover its 15 MPa neighbor and the same series at 333.15 K
and 30, 40 and 50 MPa. The latter three drove the [original omission test](../delivery/BD-554/BATH.md#where-should-a-replication-check-for-a-systematic-offset).
No offsets were applied. All scores, assignments and failures from that work stand.

## What can still be traced

**FACT.** The [paper](https://doi.org/10.1021/je301301j), its
[ThermoML archive](https://trc.nist.gov/ThermoML/10.1021/je301301j.html) and the
[Valladolid dissertation](https://uvadoc.uva.es/handle/10324/39299) cover overlapping work.
A search of 25 queries, DOI metadata, data repositories and the university deposit found no unrounded
workbook. The deposit's original-file bundle listed one PDF. The journal file was inaccessible here.
Absence from this search leaves the records' existence open.

* The [procedure, PDF pp. 42–43](https://uvadoc.uva.es/server/api/core/bitstreams/8d9e8f1b-7866-4d66-b7b1-cb5b1cc3fdae/content#page=42)
  describes closed containers, roughly 40 cm³, a Sartorius 224-S balance with 0.0001 g resolution and
  estimated mole-fraction uncertainty ±0.0005. The operator named an Excel file. Logging followed a stability
  check on the last ten periods with a standard deviation threshold of 0.001 μs. Seek this file with its
  units and unrounded periods, vial ID, component masses, transfer losses, pressure sequence and clock.
* [Equations 2.12–2.14 and Tables 2.1–2.3, pp. 45–48](https://uvadoc.uva.es/server/api/core/bitstreams/8d9e8f1b-7866-4d66-b7b1-cb5b1cc3fdae/content#page=45)
  describe vacuum, water and dodecane references. The temperature coefficient multiplies the squared
  period. The offset also varies with pressure. Table 2.3 gives standard contributions 0.25 kg/m³
  apiece from A and B, 0.006 from the reference, 0.0075 from period, 0.0025 from temperature and
  0.014 from pressure. Period repeatability is 0.0005 μs. Expanded uncertainty below 373.15 K is
  0.70 kg/m³ at k = 2. Table 2.1 has a reversed temperature range. We use Table 2.3 for the scope.
  These figures supply neither drift histories nor the covariance between runs. A coverage interval
  becomes a hard box only within the stated sensitivity calculations.
* All 467 values, temperature, pressure and composition coordinates where present, and expanded
  uncertainties agree between the XML and JSON representations. Of the 200 interior density bands
  in set 5, the archive gives 103 at 0.7, 70 at 0.8, 25 at 0.9 and 2 at 1 kg/m³. Set 5 repeats
  48/48 pure hexene readings in set 4. Of 40 shared states only 17 match dissertation Table 3.7
  exactly. The maximum absolute difference is 0.2 kg/m³.
* All five interior **hexene** fractions printed in density set 5 occur as **butanol** fractions
  in both viscosity set 6 and heat-capacity set 7. Zero of their five complements do. Tables 5.9 and
  7.10 also label their central feed as 0.5018 butanol. Yet switching all five labels would spoil
  the correspondence of the outer feeds. Property grids alone cannot identify a specimen.

## Can excess volumes disambiguate the labels?

**Estimated, retrospective.** Match 200/200 interior densities to Table 3.26 by their full 40-state
profiles. Use Table 3.27 separately. For butanol fraction x, M = 74123x + 84162(1−x) in g/kmol and
density d in kg/m³, M/d gives cm³/mol. Every interval for M/d − Vᴱ must intersect the same line
in x at a given temperature and pressure. Use ±0.7 kg/m³ and ±0.0005 cm³/mol. Three strips admit
a line exactly when the middle strip meets the possible chords between the outer two. By Helly's
theorem in two dimensions, testing every triple is sufficient. Integer comparisons retain equality.

Each table entry below is the largest number of compatible states out of 40 under **one fixed**
permutation of excess columns. The pure volumes can vary between states. The 120 and 720 permutations
count the printed positions even when values repeat. The unmatched sixth column retains its thesis
label under the archive hypothesis before rounding or reflection.

| Feeds | Thesis | Archive | Central swap only | Nearest 0.01 | 1 − thesis | 1 − archive |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Five matched | 0 | 0 | 0 | 0 | 29 | 37 |
| All six | 0 | 0 | 0 | 0 | 0 | 0 |

At the printed pairing, omitting one column never works. I expected at least 36 states to survive
one omission. Omitting two of six also fails. Among the five matched series at the thesis fractions,
retaining either the middle three or the two extremes plus the center permits 40/40. Now constrain
the line at x = 0 and 1 using **one shared pair** of pure volumes from Tables 3.7 and 3.15 at each
state. The middle three drop to 0/40 and the extremes plus center keep 40/40. With rounding alone
(±0.05 kg/m³) both triples drop to 0/40.

Independently, invert the identity at each state, allowing pure and mixture densities to vary. The
upper Vᴱ envelope uses low mixture density and high pure densities. The lower envelope reverses
these choices. Both are increasing affine functions of x here. Intersect their inverse intervals
over all 40 states before testing either label with ±0.0005 in x.

* At ±0.7 kg/m³ the common central interval extends from approximately 0.48937 to 0.50710.
  Both labels survive. Neither proposed label near 0.4 or 0.6 survives even one state, and neither
  does the extra 0.8689. The 0.6000 and 0.8689 columns have identical excess volumes in 40/40 cells.
* Rounding alone admits 0.4982 in 31/40 cells and 0.5018 in 0/40. At up to 20 MPa the counts are
  20/28 and 0/28, reversing my prediction. There is no common x even if both labels are discarded.
  Substituting Table 3.2 masses of 74.12 and 84.16 g/mol gives the same central counts.
* [Figures 3.29–3.32, pp. 97–98](https://uvadoc.uva.es/server/api/core/bitstreams/8d9e8f1b-7866-4d66-b7b1-cb5b1cc3fdae/content#page=97)
  have no point markers, so the central-x forecast is unscorable. In each of the 0.3999, 0.6000
  and 0.8689 columns, 16/16 entries at plotted pressures lie outside the entire vertical frame
  even with 0.010 cm³/mol plus half a digit of padding. No horizontal adjustment can cure that.
  A point inside the frame may still miss the trace.

## What a new comparison must control

**DESIGN.** Take the same three assayed stocks through 273.15, 293.15 and 313.15 K at 5, 10, 15
and 20 MPa. Require one liquid phase, stability and recovery at every condition. Use the chord
at the actual middle composition relative to the two outer feeds. Retain all 36 readings.
Use composition intervals [0.0995, 0.1005], [0.4977, 0.5023] and [0.5995, 0.6006] for this
exposed design stress test. Multiplying the chord by the positive outer spacing gives a function
affine in each x separately at fixed densities. Its ratio with that spacing has extrema at the
eight vertices. This handles the shared stock labels across the grid.

The target is the change from 5 to 20 MPa in the **triangular average** of (293.15 K / T) Cp over
the 40 K window, then the chord across feeds. The normalized triangular kernel is (20−|T−293.15|)/400
in kelvin units. Its exact pressure integrand for a smooth liquid is the chord of
293.15(2V₂−V₁−V₃)/400. A lone midpoint calorimetry reading does not supply this average.

**Interpolation counterexample.** At the printed centers the trapezoid gives −0.35753 J/mol/K
under the archive labels and −0.36224 under the thesis labels. In either case, retain half the
smallest volume drop as a linear decline on every 5 MPa segment. Interpolate each residual drop
with 10u³−15u⁴+6u⁵ ± 10u³(1−u)³ for normalized pressure u. These increasing shapes have means
1/2 ± 1/14 and zero first and second endpoint derivatives. Choosing opposite signs according
to the chord coefficients gives two strictly compressing C² constructions through every reading.
The integrals are approximately −2.692 and +1.977 under the archive labels, −2.690 and +1.966
under the thesis labels. This tests only pressure monotonicity at the three temperatures. It makes
no claim that either construction is the actual fluid or a complete equation of state.

**Conditional precision test.** Assume a bound K = 0.001 J/mol/K/MPa³ on the absolute second
pressure derivative of the integrand. The three trapezoids cost at most 3 × 5³ K / 12 = 0.03125
J/mol/K. Allow e = 0.010 J/mol/K for each independently measured endpoint average, including its
temperature integration. Two endpoint chords cost 4e. Separating a predicted observation from a
zero-response observation costs 8e in total. A maximum below −0.11125 suffices for this test.
The assumptions require independent support, including an allowance for using estimated chord
weights if the assayed fractions remain uncertain.

| Sharing of an additive ±0.65 kg/m³ shift | Upper bound on maximum with ±0.005 per reading | Can the design separate? |
| --- | ---: | --- |
| Entire panel | −0.28910 | Yes |
| One shift per stock | −0.28170 | Yes |
| One per temperature and pressure, common to stocks | −0.26164 | Yes, contrary to forecast |
| One per stock and temperature | +7.90943 | Insufficient |
| One per reading | +7.90943 | Insufficient |

These are alternative error structures. At ±0.05 per reading, all five fail. For each term c/d
maximize over its private error first by lowering d for positive c and increasing d for negative c.
Within a shared block, expand the reciprocal at this adjusted d, sum the signed linear terms and
bound the exact remainder c u²/[d²(d+u)] from above. Evaluating the three choices −0.65, 0 and
+0.65 per block supplies a constructive lower bound on the maximum. In every insufficient case
an allowed combination reaches a positive trapezoid. These are tests of the stated error boxes.
The published calibration does not establish such a split or a curvature bound.

**Replay through the [public calculator](../delivery/BD-554/BATH.md#how-precise-must-the-stock-assays-be).**
For the three stock intervals above, take molar masses 74.123 and 84.162 g/mol, individual
reading limits ±0.005 kg/m³ and one shared ±0.65 kg/m³ offset. On the same 36 readings,
`calorimetry_envelope` gives [−0.42722, −0.29269] J/mol/K with linear pressure interpolation.
Keeping the signed quadratic term in the offset tightens the upper bound in the first row
of the table. With only monotone compression the interval widens to [−26.219, 25.505] J/mol/K.
Both smooth examples fit inside it. Even exact stock assays would leave a pressure interpolation
question. The archive test now checks all five schedules at both individual reading limits
against the earlier calculation. Set [`offset_scope`](../delivery/BD-554/BATH.md#when-is-a-calibration-offset-shared)
to `global`, `feed`, `state`, `feed_temperature` or `reading` in table order. The comparison against
−0.11125 J/mol/K is conditional on the independent curvature and endpoint budgets above.
The compression bounds include zero in all ten cases.

**Next decision.** Obtain the original workbook, standards before and after each run, preparation
and phase records. Recompute the original projections on the recovered intervals with documented
covariance. Before collecting any blinded observations, specify independent custody, randomization,
rejections, a verified pressure error budget, and the matched temperature-window integration rule.
Absent those inputs, the direction of the physical contrast remains unresolved. No validation or
operation grant follows.

## Replay

Run from a separate directory holding lawfully obtained inputs under `quarantine/`. The checker
pins the dissertation, [JSON](https://trc.nist.gov/ThermoML/10.1021/je301301j.json) and
[XML](https://trc.nist.gov/ThermoML/10.1021/je301301j.xml) and uses Poppler's `pdftotext`.
Keep their bytes outside Git. The nine synthetic checks also run without the archive flag.

```sh
B=/Users/jemanuel/projects/franken_chemistry/docs/delivery/BD-554
rch exec -- python3 -IB -Werror "$B/solvent_lineage.py" --xml
rch exec -- python3 -IB -Werror "$B/test_solvent_lineage.py" --archive
```

On base `bb1f5d7cd3` with local changes, 15/15 tests passed including the archived inputs. The
independent integration uses all seven Newton–Cotes ordinates for each interpolated segment.
The previous [coordinate audit](../delivery/BD-554/solvent_coordinates.py) reproduced its original
output byte for byte. This follow-up reuses exposed inputs. Its five EE plans document the
successive questions, prior exposure and missed predictions.
