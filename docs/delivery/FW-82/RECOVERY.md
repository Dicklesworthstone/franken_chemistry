# What did the foam recover after release?

Run this from the repository root with Python 3.11 or later.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/recovery.py" "$D/foam-recovery.csv" --height-fraction 0.95 --max-set-percent 5
```

In [the example](foam-recovery.csv), a synthetic 20 mm coupon spent 60 s compressed to 15 mm at
306.15 K, then recovered at the same temperature. Three seconds after release, the height is
18.9–19.1 mm. Was the loss under 5%? The answer depends on the denominator.

| Seconds after release | Measured height (mm) | Loss as % of original thickness | Loss as % of imposed deflection |
|---:|---:|---:|---:|
| 1 | 16.9–17.1 | 14.5–15.5 | 58–62 |
| 3 | 18.9–19.1 | 4.5–5.5 | 18–22 |
| 10 | 19.5–19.7 | 1.5–2.5 | 6–10 |

At 3 s the reported original-thickness result straddles 5%. At 10 s it is strictly below.
A 5% limit on the **deflection** basis would still be exceeded at 10 s. These are different
questions. Only use a limit on the basis specified by its source.

## Did it reach 95% by the third second?

It might have. That threshold is 19 mm here. The first **recorded** hit is either 3 s or 10 s.
Tightening the 3 s reading would distinguish them. A continuous crossing time would require
more observations or a model. A later dip is possible. No monotonicity is assumed.

For a target fraction `f`, a hit means `height ≥ f × initial`. The original height must be
the same at every time. To check a candidate first hit, take the smaller of its upper height
and `f × initial_max`. That candidate threshold has to be at least `f × initial_min` and
strictly greater than every earlier lower height. If so, dividing it by `f` gives one feasible
original height. A smaller threshold cannot rescue a failed check. A series can miss every
sample if every lower height is strictly below `f × initial_max`.

Add `--json` for exact rational bounds, an original-height witness for each possible first hit,
`can_miss_every_sample`, the input and property registry SHA-256 digests, and the original readings
behind each time point. Strict band comparisons (`above` or `below`) return `unresolved` on contact
with a limit, even though an exact hit counts toward the first sample at or above the target.

## Can the height first recover inside a given time window?

With an independent upper bound on the **absolute** speed of the measured height, it is possible to
say more than the sample times alone allow. For [this 5 mm synthetic coupon](foam-return.csv), 95%
means 4.75 mm. The first sample at or above 4.75 mm is at 5 s. Yet at the declared maximum of
0.25 mm/s the **first crossing must occur from 4 to 4.4 s**, including both endpoints.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/recovery.py" "$D/foam-return.csv" --height-fraction 0.95 \
  --crossing-window 3.9 4.5 0.25
```

The arguments after `--crossing-window` give the lower and upper times in seconds and the maximum
height speed in mm/s. A height of 4.5 mm at 3 s needs at least another second to reach 4.75 mm.
To reach 4.9 mm at 5 s it must have reached 4.75 mm at least 0.6 s earlier. Either extreme can
occur. This record is inside the hypothetical 3.9–4.5 s window. A window of 4.6–5 s is outside.
Contact with either time limit leaves the comparison unresolved.

Measure times from release. State one known reporting basis and keep the hold and recovery isothermal.
Supply simultaneous height bounds and a separate speed bound valid throughout the record, including
unobserved intervals after release. The steepest secant between readings gives only a lower bound on
the required speed. It cannot justify the maximum. A speed inconsistent with the readings gives
`FCHEM-PROT-EXTRACT-UNDEFINED`. A window extending beyond the last reading needs a longer record.

The [calculation](recovery_window.py) permits reversals. A hit at release counts even if the first
reading came later. In JSON, `crossing.possible_first_s` is a union of time intervals with explicit
endpoint inclusion. `can_miss_during_record` means an admissible history can stay below the height
through the last measurement. An empty list of hits then rules out any window within the record.
There is no extrapolation to later times. The separate `sampled_recovery` result still uses the raw
observations without a speed assumption.

For example, keep the same initial height, threshold and speed. Take heights 3.75, 4.5, 4.5 and 5 mm
at 0, 3, 7 and 10 s. The first crossing can occur in **[4, 6]** or **[8, 9]** seconds. A height of
4.5 mm at 7 s rules out a first hit anywhere strictly between 6 and 8 seconds. An earlier excursion
could have returned to 4.5 mm by 7 s. Filling the gap would give the wrong answer for 6.25–7.75 s.

### How the bounds handle uncertain heights

Let the speed limit be v. For observation i at time tᵢ with bounds [lᵢ, uᵢ], the possible heights at t
lie above `lᵢ − v |t − tᵢ|` and below `uᵢ + v |t − tᵢ|`. Take the maximum of all lower bounds L and
the minimum of all upper bounds U. Propagate the bounds forward and backward over the sorted readings,
including time zero. Two passes suffice because the allowed change over adjacent durations adds.
Intersecting bounds at every knot establishes consistency. Between knots L is convex and U is concave.

For a proposed first hit at t > 0, choose a single target height H. It must satisfy all three conditions.

1. H lies in the target fraction times the original height interval.
2. `L(t) ≤ H ≤ U(t)`.
3. H strictly exceeds every earlier lower knot value. An earlier equality would already count as a hit.

These conditions suffice. Take the larger of L and `H − v |s − t|` at each time s, with a positive
floor below all observed lower heights and H. This history obeys the speed limit and observations,
reaches H at t and stays below H earlier. The last fact follows from convexity between knots.
At zero it suffices for the upper height to reach the lowest target. Testing the largest allowed H
reduces the search to linear inequalities in t on each span. Keep every resulting interval, including
single instants. The time comparison needs strict clearance from both window limits and no possible
miss to say `inside`. It says `outside` only when even the closures of all possible intervals miss
the window. This result does not establish a constitutive law.

To check the storage band on the same coupon, use the [paired foam comparison](DMA.md#does-the-same-foam-recover-in-time).

## When would a held spring and dashpot return to a target height?

For the [synthetic small compression](linear-recovery.csv), the first recorded height at or above
99.975% of the initial height occurs at **7,200 s**. The following conditional model reaches it at
about **4,991 s**. To check that difference experimentally, record heights around 4,991 s and
measure the actual unloading history.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/recovery.py" "$D/linear-recovery.csv" \
  --linear-solid 1000000 1000000 3600 --height-fraction 0.99975
```

Supply an equilibrium modulus `E > 0` and a transient modulus `M ≥ 0` in Pa for **uniaxial
compression**, then a positive relaxation time `τ` in seconds. These are hypotheses at the same
temperature as the hold and release. The reader fits nothing. A shear sweep or a tensile modulus
cannot stand in for them. The check requires a known basis and one temperature. Even the largest
possible imposed strain must be at most 0.001, the limit chosen for this analytical control.
This limit does not establish linearity for any material. Use the ordinary measurement reader for
larger compressions, including the 25% foam example above.

The standard linear solid consists of the equilibrium spring in parallel with a Maxwell arm.
Assume an equilibrated start, a strain step, a hold of `D` seconds at the stop and instantaneous
release to zero stress. In units of the imposed strain, the dashpot strain reaches
`1 − exp(−D/τ)` during the hold. Zero stress after release requires total strain to be
`a = M/(E+M)` times the dashpot strain. The remaining fraction of the imposed deflection is

```text
τr = τ / (1 − a)
q(t) = a × (1 − exp(−D/τ)) × exp(−t/τr)
height(t) = h − (h − s) × q(t)
```

The loss on the original-thickness basis is `q(t) × (h − s)/h`. In the example `τr = 7,200 s`.
At 1,800 s the losses are about 38.94% of deflection and 0.03894% of original thickness. With
`M = 0` recovery is instantaneous. With `M > 0` full height is approached asymptotically.
The model crossing bounds span all allowed initial and stop heights. They do not condition on
agreement with observations. `--max-set-percent` always applies to measured heights.

### Can the model explain all visits at once?

An overlap at every time can require different starting heights. The reader holds `h` and `s`
fixed across the series and reports the smallest uniform extra half-width in mm needed on
the **recovered** heights. It never widens the reference heights. For example, set the initial
height to 19.998–20 mm and the stop to 19.982 mm in the small compression example. Keep only
the readings at 0 and 7,200 s, with intervals 19.990000–19.990001 and 19.996689–19.996690 mm.
Either visit alone agrees. Together they need about 0.00062 mm of extra tolerance per reading.

For a candidate deflection `d = h − s`, intersect the original height bounds with the stop
bounds shifted up by `d`, giving `[A,B]`. Translate each observation by `q(t) × d` to get
its implied initial-height interval. Write `L` for their largest lower limit and `U` for
their smallest upper limit. The required extra half-width is
`max(0, L − B, A − U, (L − U)/2)`. This upper envelope of straight lines reaches its minimum
at an endpoint or a bend. Exponentials are enclosed using the [hold calculation](hold.py).
Using the favorable ends of the enclosures gives a necessary bound. Using the adverse ends
gives a sufficient bound with a common pair of heights.

* `compatible` means that one pair works with no increase, including numerical uncertainty.
* `incompatible` means a positive increase is necessary even with favorable rounding.
* `unresolved` means the numerical bounds cannot settle agreement.

Use `--json` for the exact rational enclosure `minimum_extra_mm`, a pair realizing its upper
bound (`example_initial_mm`, `example_stop_mm`) and each predicted `example_height_mm`.
A positive gap can reflect the loading history, height error or an inadequate model.
This check cannot determine permanent set, chemical damage, protocol compliance or service life.

## Can dry and humid coupons agree at every visit?

Compare two synthetic coupons conditioned for 24 hours at 306.15 K, one at 20% relative
humidity and one at 80%. Each has its own starting thickness and compressed stop. Use
only coupons that underwent the same fractional compression.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/recovery.py" "$D/foam-recovery.csv" --compare-humid "$D/foam-humid.csv" \
  --hold 86400 306.15 --rh-percent 20 80
```

Each of the three humid-minus-dry set intervals includes zero. But a coupon keeps the
same starting thickness across all three measurements. For equal set after three
seconds, the humid-to-dry initial thickness ratio must be at most 18.62/18.9,
about 0.9852. At ten seconds it must be at least 19.6/19.7, about 0.9949.

The closest pair of curves still differs by **37/78 of a percentage point** (about
0.4744) at both three and ten seconds, in opposite directions. One way to attain that
result uses a 20 mm dry coupon and a humid coupon about 19.803 mm thick, both compressed
by 25%. It gives the following differences as percentages of the original thickness.

| After release | Dry height | Humid height | Humid set minus dry set |
|---:|---:|---:|---:|
| 1 s | 17.1 mm | 17 mm | −0.3451 points |
| 3 s | 18.9 mm | 18.62 mm | +0.4744 points |
| 10 s | 19.7 mm | 19.6 mm | −0.4744 points |

Add `--json` for the exact heights and differences under `example` and each
`observations[].example`. The `dry` and `humid` entries retain the two original analyses,
source hashes and individual bounds. The contrast is conditional on equal strain,
even when a range of strains would be possible in each separate analysis.

Use the [dry](foam-recovery.csv) and [humid](foam-humid.csv) files as templates. One
can be read from stdin with `-`. Supply the lower humidity first. The two `condition`
identifiers distinguish the conditioning records. `--hold` gives their common duration
in seconds and temperature in kelvin **before** compression. The CSV dwell describes
the subsequent time under compression. Use the same material state, method, identified
basis, geometry, dwell, temperatures and recovery schedule, with two or more distinct
times. Ask about a height fraction or set limit on each individual series separately.

### Why the closest pair is attainable

Write `r` for the humid-to-dry initial height ratio. Equal fractional compression
requires the same ratio of stop heights. Intersect the possible ratios from the two
sets of heights. If the intersection is empty, repeat at a matched strain.

At a fixed ratio, scale dry heights by `r` into humid-coupon millimetres. Intersect
the allowed initial and stop intervals with their respective humid intervals. The set
difference in percentage points is 100 times (scaled dry reading minus humid
reading), divided by the common initial height or deflection. For each time choose the
two closest allowed readings. The smallest possible largest gap uses the greatest
allowed denominator, the same for every time. Overlapping height intervals give zero gap at that time.

The largest absolute height mismatch is the maximum of straight lines in `r`, including
zero. The greatest allowed denominator is positive and piecewise linear. Between bends
of either function the ratio is monotone or constant. [The calculation](recovery_pair.py)
checks the endpoints and all bends. The [tests](test_recovery.py) independently solve
the problem using the reciprocals of the two denominators.

Even a definite difference describes only these two coupons at the recorded times.
It cannot separate sample variation from humidity effects, predict another humidity
or diagnose permanent chemical damage (PROT-CS-03, OPEN-WEDGE-07).

## Read your own series

Copy the header of [foam-recovery.csv](foam-recovery.csv) exactly, including case and units.
Supply one series per UTF-8 CSV file or pipe the file into the program with `-` as its path.

* Keep `specimen`, `state`, `condition`, `property`, `method_variant`, `basis` and `indentor_geometry`
  fixed. Use identifiers of 1–80 ASCII characters starting with a letter or digit. Dots, hyphens
  and underscores are also allowed after the first character. Keep a record of what the identifiers
  mean, including the load history and conditioning.
* Use a compression-set key from [the registry](../../../registries/property_keys.toml), such as
  `compression_set_iso1856` or `compression_set_astm_d3574_d`. Use the method and basis the source
  actually states. `original_thickness` and `deflection` select a reporting view. If the denominator
  is unstated, use `unknown` and omit `--max-set-percent`. Both views are still shown. No conversion
  across properties or standards compliance is implied. See OPEN-ID-02 in the plan.
* Record dwell duration in seconds, dwell and recovery temperatures in kelvin and all three heights
  in mm. This reader accepts temperatures from 100 K. Use unsigned decimal numbers with up to
  13 integer and 12 fractional digits. Every value must be positive except the elapsed time since
  release and the optional set limit, which can be zero. The optional height fraction is in (0, 1].
  The file size limit is 64 KiB.
* Supply simultaneous lower and upper bounds. For a point reading, enter the same number twice.
  Use the same initial and stop bounds throughout. The stop must be strictly below the original
  throughout those bounds. Put repeat readings of **the same height at the same instant** on
  separate rows. Their intervals must overlap and are intersected. Times are sorted.
* Different coupons, measurement methods and exposures each need their own series. The calculation
  takes the full box of supplied bounds, subject to repeats and shared reference heights. It does
  not estimate instrument error, infer correlations or assign a probability to a possible outcome.

## Arithmetic and scope

Write `h` for original thickness, `s` for the compressed stop and `r` for recovered thickness.
The imposed strain fraction is `(h − s)/h`. Loss on the original basis is `(h − r)/h`. Loss on the
deflection basis is `(h − r)/(h − s)`. Multiply each by 100 for percent. At each allowed triple
the original-basis loss equals the deflection-basis loss times the strain. The three quantities
share heights, so multiplying the separate interval endpoints can exaggerate uncertainty.

Each ratio is monotone or constant in any one height with the others fixed, because the
denominators stay positive. The eight corners therefore give the sharp limits for each sample.
Readings above the initial height or below the stop are flagged, retaining signed values.

These are estimates conditional on the supplied heights. The [shear sweep](DMA.md#does-the-foam-stay-inside-its-storage-band)
does not determine the recovery after a large compression. Neither this measurement nor the small-strain
GF-03 check identifies permanent chemical damage, validates a foam or predicts its lifetime.
For details see §§36.4 and 38 of the [plan](../../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md).

```sh
python3 -IB -Werror docs/delivery/FW-82/test_recovery.py
```
