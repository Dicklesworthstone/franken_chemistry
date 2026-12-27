# How much heat comes back below the contact ceiling?

In this synthetic test the remelt yields **80%** of the initial heat. By 301 K it has yielded only
**20%** of the initial heat. A thermometer error that makes the cooling onset look more favorable
also lowers the heating cutoff. One calibration has to explain both scans and the onset.

Use Python 3.11 or later and a [staged fchem](../../../annex/README.md#try-it) that supports
[partial scan integration](../../implementation/PCM_RETENTION.md#how-much-of-the-signal-has-arrived-by-301-k).
Run from the repository root. Use `--fchem PATH` if the executable is outside your search path.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/operating_window.py" "$D/return-scan.toml" "$D/return-window.json" \
  --floors 0.6 0.7 0.4
```

Omit `--floors` for the four ranges alone. Add `--json` for rational endpoints, the calibration
constraint and input digests. Either file can come from standard input as `-`.

## The two heating scans

The [same coupon](return-scan.toml) undergoes one melt, a 3,600 s hold at 297 K and a second heating scan.
Both ramps rise from 299 to 303 K at 6 K/min. Each has two triangular contributions to one isolated
melting signal. The peaks have no assigned crystal structures. The numbers below are indicated areas
in mJ. The gain is uncertain but common, so it cancels from ratios.

| Programmed cutoff | Initial heat so far | Remelt heat so far | Remelt so far / full initial heat |
|---|---:|---:|---:|
| 300 K | 37.5 | 10 | 10% |
| 300.5 K | 65.625 | 17.5 | 17.5% |
| 301 K | 75 | 20 | 20% |
| 302 K | 87.5 | 50 | 50% |
| 303 K | 100 | 80 | 80% |

At 301 K the initial scan has delivered 75% of its total. Multiplying 75% by the full remelt ratio
of 80% gives 60%. That assumes the peak shape stayed fixed. Integrating the return trace gives 20 mJ,
a quarter of its own total. Check any row directly with the same reader the comparison calls.

```sh
fchem durability retention docs/delivery/FW-82/return-scan.toml --through-k 300.5
```

## How can every limit look possible when the combination fails?

The [contact record](return-window.json) gives a peak of 302 K on the **article face**, with a 1 K
allowance for heat transfer. The bath and the face have their own thermometry. For these trial limits
we ask how much of each signal would fall below 301 K on that scale. Let `z` be the correction to add
to every indicated DSC temperature. It can be anywhere from −1 to +1 K. On the DSC program, read the
cumulative signals at `301 − z` K.

| Reading | Range considered alone | Trial minimum |
|---|---:|---:|
| Cooling onset minus hold temperature | −1.5 to +0.5 K | 0 K |
| Initial heat by the cutoff / full initial heat | 37.5 to 87.5% | 60% |
| Full remelt heat / full initial heat | 80% | 70% |
| Remelt heat by the cutoff / full initial heat | 10 to 50% | 40% |

The cooling onset at 2 K/min reads 296.5 K. Reaching the hold temperature of 297 K requires
`z ≥ 0.5 K`. That leaves a cutoff of at most 300.5 K. At that point only **17.5%** of the original
heat appears in the remelt scan, below the requested 40%. The instrument cannot have a separate
correction for each comparison.

Try `--floors 0.6 0.7 0.175`. A setting now exists at equality. The answer is `unresolved`.
`inside` requires every comparison to clear its floor strictly over the entire declared range.
`excluded` means that even allowing equality there is no common setting. All floors are hypothetical.

## How much of the heat falls between 300 K and the face limit?

Add `--from-k 300` to count only the part above 300 K. This can answer a narrower question about the
same duty, which still starts at 297 K. For a warm start, give the actual initial foam temperature
and use scans taken with the corresponding history. The lower edge must be at least the initial
temperature and strictly below every allowed ceiling. Both edges must stay on both recorded ramps
for the **entire** correction interval.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/operating_window.py" "$D/return-scan.toml" "$D/return-window.json" \
  --from-k 300 --floors 0.30 0.70 0.20
fchem durability retention "$D/return-scan.toml" --between-k 300 301 --offset-k -1 1
```

For the synthetic pair, the new readings use the same 100 mJ initial full heat as before.

| Reading | Range considered alone | Trial minimum |
|---|---:|---:|
| Initial heat in the band / full initial heat | 9.375 to 56.25% | 30% |
| Full remelt heat / full initial heat | 80% | 70% |
| Remelt heat in the band / full initial heat | 7.5 to 30% | 20% |

**No correction meets all three minima.** The remelt reaches 30% at −1 K, where the initial scan
contributes only 12.5%. With the onset constraint `z ≥ 0.5 K`, the remelt can reach at most 15%.
Even if the onset imposed no restriction, the two in-band floors would still conflict.

Try `--floors 0.56 0.70 0.15`. Only **+0.5 K** works, at equality. The corrected 300 to 301 K
interval then covers 299.5 to 300.5 K on the instrument. Integrating across the first peak gives
56.25 mJ initially and 15 mJ after the hold. Testing the two ends of the error range misses this
setting. The joint trial stays `unresolved`.

### How the common correction is checked

For a fixed correction, raising the upper edge can only add nonnegative heat. The reader calls
the native [retention command](../../implementation/PCM_RETENTION.md) at each distinct end of the
ceiling range. It checks the native extrema and their offsets against the raw measurements.
Unrecorded heat can contribute to the full totals but lies outside the measured band. The smallest
allowed full reference helps all three ratios. The two return ratios also favor the same ratio of
gains, which is one for shared calibration.

Between successive crossings of a sample by either edge, integrating linearly interpolated power
gives a quadratic in `z` for each scan. At the highest ceiling the [solver](remelt_band.py)
intersects both weak inequalities with the corrections allowed by cooling. If the left end of
a piece fails, the first possible entry must be a root of one of its constraints. Checking
these roots exactly includes a single point of contact. No temperature grid or tolerance is used.

With `--json`, inspect `initial_in_band`, `full_after_rest` and `after_rest_in_band` under
`observables`. When floors are supplied, `common_correction` gives either a conflict or one
setting allowing equality. An irrational offset is written as
`base_K + sign × sqrt(radicand_K2)`. A possible setting does not determine the actual calibration.

## Using another matched set

- The TOML supplies thermal scans at visits 0 and 1 for a **whole composite**, with a single initial
  mass and the same heating program. Document full conditioning, prior melt, cooling and hold.
  Report the blank, baseline, gain assumptions and support for missing heat. Changes in mass,
  thermal history, peak overlap or calibration can change the ratios.
- The JSON must bind the original TOML bytes. Set `scans_blake3` to `b3:` followed by the 64 hex
  characters from `b3sum --no-names FILE`. Keep the same origin (`synthetic` or `instrument`),
  specimen, capsule state and two scan IDs. The program cannot authenticate these declarations.
  Use a private working directory for instrument data.
- Supply the date, cooling rate in K/min as a positive magnitude, onset definition and indicated
  onset interval. A peak temperature or a melting midpoint cannot replace this observation.
  The cooling run can be a matched continuous scan on a sister cut. Explain the match in `matched_by`.
- Use quoted decimal quantities. Repeat an endpoint for a point. Declare one supported additive DSC
  correction interval for all three measurements, and describe the calibration. This model assumes
  no unaccounted differential lag. If instruments or scan speeds have different temperature errors,
  establish a separate error model before using the calculation.
- Give the actual hold temperature and duration, contact conditions and an interval covering the
  hottest article-side interface temperature during the contact. The starting probe temperature
  cannot substitute for the maximum. State a nonnegative transfer margin. The complete range of
  indicated cutoffs must lie within the recorded heating window.
- Other than the named common quantities the intervals allow all combinations. State any additional
  correlations before interpreting a feasible setting. Samples must support the piecewise linear
  interpolation used by the native reader. Trial ratios above one are allowed for the remelt.

## Why the missing heat matters

Assume the initial scan records `A` mJ, with `P` mJ recorded by the cutoff. Write `D` for its
total including missing heat. The largest possible initial share at fixed `D` is
`1 − (A − P)/D` if all missing heat could precede the window. If a first-order instrument return
places all missing heat after the window, the share is `P/D`.

For example, take `A = 100`, `P = 50` and up to 100 mJ unlocated. Reaching 70% by the cutoff
needs `D ≥ 500/3` mJ. For an 80 mJ remelt to give at least 60% of the original, `D ≤ 400/3` mJ.
Choosing two different denominators would hide the conflict.

[The comparison](operating_window.py) intersects these restrictions on one `D`. Both return ratios
are largest at the greatest return heat and most favorable permitted ratio of gains. The native
upper ratios use the smallest allowed `D`. Multiplying them by that same value recovers the upper
numerators on a common basis. A nonnegative response makes the largest cutoff allowed by the onset
the most favorable one for both prefixes. At most three calls to `fchem` suffice.

To check the synthetic examples and refusal paths against a built executable, run
`python3 -IB docs/delivery/FW-82/test_operating_window.py --fchem /path/to/fchem`.
Omit `--fchem` for the standalone exact-arithmetic and input checks.

## What the readings leave open

This is an `Estimated` comparison of scan responses relevant to TASK-J-A-02-01 (§38.5). Onset during a
ramp cannot establish how many capsules recrystallize during an isothermal hold. Measure induction
and growth at the return temperature and use a separate phase indicator. Heat released in the hold,
remelt area and [signed front heat](CYCLING.md#does-contact-heat-follow-the-melting-fractions-after-recharge)
answer different questions. No product or lifetime decision follows.
