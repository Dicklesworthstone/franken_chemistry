# Can both cycle programs have the same retention at every visit?

Both records in this example are synthetic. A heat capacity or a cooling claim cannot
be inferred from these melting areas. The question here is whether the two coupons
can retain the same **fraction of their own initial melting heat** at the recorded visits.

From the repository root with Python 3.11 or later and [fchem](../../../annex/README.md#try-it)
on PATH, run

```sh
python3 -I docs/delivery/FW-82/cycling.py \
  docs/delivery/FW-82/cycling-thermal.toml \
  docs/delivery/FW-82/cycling-mechanical.toml \
  --matched-by "Synthetic sister coupons, same recharge and scan after each checkpoint"
```

The first coupon cycles between 290 and 310 K. The other undergoes repeated compression
at 293 K. They are scanned in the same state of preparation at cycles 0, 10 and 50.
These histories exercise different stresses. Pairing their counts makes a descriptive
comparison possible. It does not establish equivalent exposure.

| Cycles | Thermal heat (mJ) | Mechanical heat (mJ) | Thermal retention | Mechanical retention | Mechanical minus thermal (percentage points) |
|---:|---:|---:|---:|---:|---:|
| 0 | 100 | 88–112 | 100% | 100% | 0 |
| 10 | 90 | 81 | 90% | 72.32–92.05% | −17.68 to 2.05 |
| 50 | 60 | 66 | 60% | 58.92–75.00% | −1.08 to 15.00 |

These are full indicated areas. Each calibration is common to its own three scans
and cancels from that coupon's retention. The mechanical baseline could be off by
0.3 mW for 40 seconds, leaving a 12 mJ uncertainty in its initial area.

**The intervals overlap at both visits, yet exact agreement throughout is impossible.**
For agreement at ten cycles the initial mechanical area must be 81/0.90 = 90 mJ.
At fifty it must be 66/0.60 = 110 mJ. There was only one initial measurement.
Taking 98 mJ makes the differences −360/49 and +360/49 percentage points. No other
choice has a smaller worst difference. This conclusion depends on the uncertainty model.
If both records instead have separate gains at every scan (`gain_mode = "per_scan"`)
spanning 0.94–1.06, the same traces admit joint agreement.

## Bring two records

* Start with the [single-coupon format](../../implementation/PCM_RETENTION.md).
  Use separate specimen IDs and report the original mass of each whole composite.
  The two original masses need not match. A surviving mass never replaces an initial one.
* Use the same specimen preparation, capsule state, baseline procedure, scan window,
  rate and checkpoint list. Give the material, batch, conditioning and known differences
  in `--matched-by`. Keep the actual cycle descriptions and histories. The reader
  checks recorded fields. It cannot verify batch identity or that recharge was complete.
  Both records must be synthetic or both must be instrument records.
* Either pathname can be `-` for standard input. Supply `--fchem PATH` for a trusted
  executable outside PATH. The reader sends each original record to
  `fchem durability retention - --format json`, checks the response and compares its
  digest to those bytes. Native refusals and incompatible records exit with status 2.
  A positive gap is a usable result and exits with status 0.
* Add `--json` for exact fractions. `programs` retains both reductions, including the
  original masses, tails, calibrations, protocol descriptions, scan IDs, raw input
  digests and histories. `inputs_blake3` holds the two native command bindings.
  `heat_axis` tells which areas the example uses. With a common gain it uses
  `full_indicated_mJ`. With independent gains it uses the corrected `total_mJ`.
  `example` gives one feasible pair of initial areas and the example at each visit
  uses those same initial areas. It is not a statistical estimate of the actual areas.

## Does contact heat follow the melting fractions after recharge?

Add the [paired contact record](cycling-contact.json) to the same command.

```sh
python3 -I docs/delivery/FW-82/cycling.py \
  docs/delivery/FW-82/cycling-thermal.toml \
  docs/delivery/FW-82/cycling-mechanical.toml \
  --matched-by "Synthetic sister coupons, same recharge and scan after each checkpoint" \
  --contact docs/delivery/FW-82/cycling-contact.json
```

This second comparison asks a different question. Within **each** program, can a
contact coupon absorb the same fraction of its initial heat that its sister coupon
retains in the melting scan? Both contact coupons use the same calibrated meter.
The two calorimetry programs can still differ from one another.

In this synthetic example each contact lasts 10 s after a one-hour rest at 290 K.
The first thermal contact has mean flux 200 W/m² for two seconds and 75 W/m² for
eight seconds. That gives 1,000 J/m² before correction.

| Cycles | Thermal contact, indicated J/m² | Mechanical contact, indicated J/m² |
|---:|---:|---:|
| 0 | 1,000 | 1,100 |
| 10 | 900 | 910 |
| 50 | 600 | 760 |

The indicated zero could be anywhere from 0 to 10 W/m². With a zero of 0, the
thermal contact fractions are 90% and 60%, matching the scans. With a zero of
10 W/m² subtract 100 J/m² at every visit. The mechanical fractions are then
81% and 66%, matching a 100 mJ initial scan. **One stable meter cannot have
both zeros.**

To check the magnitude by hand, write `z` for the meter zero integrated over the
contact in J/m². For `0 ≤ z ≤ 100` the thermal program needs an extra allowance of
at least `0.4 z` at cycle 50. For the mechanical program the two later readings
should be in the ratio 81 to 66 after subtracting `z`. Their mismatch requires
at least `15 (100 − z) / 147` of extra error per later visit. The two minima
meet at `z = 2500/123`, with a permissible initial mechanical area near 97.4 mJ.
The required extra allowance is **1000/123 J/m²**, about 8.13 J/m² or 0.813 W/m²
over the contact. Adding ±9 J/m² to the later integration intervals would allow a
joint fit. The reported calculation leaves the input measurements unchanged.

### Supply a matched contact record

Use `--contact FILE` or `--contact -`. Only one of the three inputs can use standard
input. A contact file is UTF-8 JSON up to 256 KiB. Use quoted decimal values
(up to 12 digits on each side of the point) except for integer `cycle_index`.
Use the example's field names, units and pair order.

* Use a different contact coupon for each program and identify its DSC sister.
  Copy `specimen` and `input_blake3` from each native result into `dsc_specimen` and
  `dsc_input_blake3`. A change to the original bytes requires a new link. State the
  relationship between pieces, batch, preparation, program and rest. Preserve the
  same origin throughout. The reader checks identifiers and digests. The operator
  must establish that the pieces and histories are comparable.
* One `duty` describes all contacts. Record the rest, initial temperature field,
  contact conditions, pressure, strain, area, resistance and backing. Repeating a
  rest protocol need not fully crystallize a coupon.
* Supply one row per checkpoint, including zero, in the same order as the scans.
  Each bin contains start and end times in seconds and the two **mean** indicated
  fluxes in W/m², thermal first, mechanical second. Tile the whole contact with
  1–4,096 bins. Keep the sign positive into the foam and preserve reversals.
  Point samples need their own justified reduction to interval means.
* `residual_J_m2` bounds additive corrections to each integral on the indicated
  scale. Include binning and other visit-specific errors. `zero_W_m2` bounds one
  constant indicated bias. `gain` bounds one positive multiplier. The corrected
  heat per original face area is

  ```text
  gain × (sum of duration × mean flux + residual − contact duration × zero)
  ```

  Both initial corrected heats must remain strictly positive. Later heats may
  be negative. Do not use this calculation for a drifting zero or a meter that
  was recalibrated between visits.

### Read the result

`--json` includes `contact.programs` for individual programs and `contact.joint`
for both together. The contact gain cancels within a series. The fractional bounds
keep one zero in numerator and denominator. `front_minus_melting_pp` is a signed
difference in percentage points. Its interval can include zero at every visit
even when the joint equality test fails.

For an indicated integral interval `[y, Y]` including residuals and a melting
area interval `[x, X]`, matching fractions requires a positive scale `s` for
that program. The reader asks how much the **later** contact intervals would
need to widen on each side. Set `e` to 0 initially and 1 otherwise. For a uniform
extra allowance `d`, the constraints at every visit are

```text
s X + z ≥ y − e d
s x + z ≤ Y + e d
```

Comparing every lower and upper bound on each scale gives linear lower bounds
on `d` as a function of the one shared `z`. The [reader](recharged.py) minimizes
their maximum, including zero, and reconstructs an attaining example. The
[tests](test_cycling.py) instead enumerate vertices in the two scales, the zero
and the extra allowance. A nonzero `outside_interval_J_m2` is the signed extra
change the example would require. Keep this diagnostic separate from the
observed data.

Check the zero against a blank and repeat the individual contacts independently.
Front heat includes sensible storage and can depend on the backing. It does not
measure recovered latent heat or close the four energy ledgers in §38.1. The
product verdict remains `Indeterminate` with no owner-set retention threshold.

## How the minimum difference between the DSC programs is found

Let the thermal and mechanical reference areas be `a` and `b`, both strictly positive.
At a later visit their possible areas are `[x, X]` and `[y, Y]`. For a fixed ratio
`r = b/a`, the smallest absolute difference in retention fractions at that visit is

```text
max(0, y − X r, x r − Y) / b
```

Take the maximum over all visits. At each feasible ratio, choose the largest permitted
`b = min(b_max, r a_max)`. Between consecutive changes of the maximum and of this
upper bound, the quotient is monotone or constant. Checking the endpoints, the bends
of the upper envelope and the switch at `b_max/a_max` suffices. Multiply by 100 for
percentage points. The [tests](test_cycling.py) independently enumerate the vertices
of the linear inequalities in `1/a`, `1/b` and the worst difference.

The calculation allows each later area to vary freely within its interval. Additional
shared errors or dependence between scans could eliminate an apparent agreement.
The bounds contain no probability or instrument repeatability model. Replicate the
initial scans on matched coupons and check the limiting visits. Measure contact heat
after recharge separately. A gap cannot identify leakage, justify a service lifetime
or establish a product threshold. This comparison grants no admission.
