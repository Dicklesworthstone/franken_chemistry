# How much melting heat remains after cycling?

Compare the **whole composite coupon** at each checkpoint with the coupon you started with.
The [worked record](../examples/pcm-retention.toml) is synthetic. From the repository root,
run the [staged command](../../annex/README.md#try-it).

```sh
fchem durability retention docs/examples/pcm-retention.toml
```

| Thermal cycles | Mass in the pan | Indicated melting heat | Heat per original gram after correction | Retention |
|---:|---:|---:|---:|---:|
| 0 | 10 mg | 100 mJ | 9.90–10.10 J/g | 100% |
| 50 | 8 mg | 80 mJ | 7.92–8.08 J/g | 80% |

The first power trace rises 5 mW above its baseline and falls back in 40 s. The triangle
has area 100 mJ. The second rises 4 mW, giving 80 mJ. Both have zero missing area in this
example. With a unit gain they give 10 J/g **of what is left** at both visits. That comparison
would hide the 20% drop in total melting heat.

The answer concerns these two specified melting events. It does not tell us why the heat
changed. Check the mass record, whether the coupon crystallized fully before each scan
and whether the baseline still applies. Distinguishing a leaking shell from reversible
incomplete recharge would take other measurements.

For two coupons, [compare thermal and mechanical cycling](../delivery/FW-82/CYCLING.md).
In that example both visits look compatible in isolation. Keeping each coupon's initial
measurement fixed across visits reveals a gap of at least 360/49 percentage points.
If contact measurements are available, the same command can
[check heat after recharge](../delivery/FW-82/CYCLING.md#does-contact-heat-follow-the-melting-fractions-after-recharge)
on sister coupons using one meter calibration across all visits.

## How much of the signal has arrived by 301 K?

```sh
fchem durability retention docs/examples/pcm-retention.toml --through-k 301
```

The instrument program starts at 299 K and rises at 6 K/min. At 301 K, 20 s have elapsed.
Each signal has delivered **half its own area**. For the cycled coupon that is 40 mJ indicated,
or **40% of the original full signal**. The 80% full retention remains in the same report.

| Programmed temperature | Elapsed | Initial signal so far | Signal so far after 50 cycles | Fraction of that visit | Fraction of initial full heat after 50 cycles |
|---:|---:|---:|---:|---:|---:|
| 299 K | 0 s | 0 mJ | 0 mJ | 0 | 0 |
| 300 K | 10 s | 12.5 mJ | 10 mJ | 1/8 | 1/10 |
| 301 K | 20 s | 50 mJ | 40 mJ | 1/2 | 2/5 |
| 302 K | 30 s | 87.5 mJ | 70 mJ | 7/8 | 7/10 |
| 303 K | 40 s | 100 mJ | 80 mJ | 1 | 4/5 |

The two peaks in this example have the same shape. Shape matters even if the full area stays
constant. Try 10 s intervals with excess powers in mW of `0, 6.25, 2.5, 1.25, 0` for the initial
scan and the same sequence in reverse after cycling. Both give 100 mJ. By 301 K one has supplied
75 mJ and the other 25 mJ. With the example's 2 mW baseline, add 2 to each value when entering
the indicated power.

For a changed peak shape, try the [return scan after a timed rest](../delivery/FW-82/OPERATING_WINDOW.md).
The full remelt gives 80% of the original total. By 301 K it gives just 20% on that basis. A cooling
onset on the same temperature scale further limits which part of the return scan is accessible.

Use `--format json` to inspect `ramp.cycles`. Each row gives the interpolated area from the first
sample (`in_window_mJ`), the area including possible earlier heat (`indicated_mJ`), the latter
times the gain (`total_mJ`), and that amount per original gram (`J_g_original`). The fractions
are unitless. `fraction_of_scan` compares with the full area of that visit. It is `null` if that
area can be zero. `fraction_of_initial_full` always compares with the full initial scan.
Independent gains affect the latter comparison across visits.

The [ramp calculation](../../annex/fchem-durability/src/retention/ramp.rs) integrates the linear
excess power up to the exact elapsed time, splitting a segment if necessary. The cutoff must be
inside the recorded window, including its ends. An isolated nonnegative signal and exact linear
interpolation are assumptions. The command refuses a negative excess or a nonzero whole-window
correction for this question. Even a net correction of zero cannot establish the interpolation
between readings. Omit `--through-k` for ordinary signed integration.

For a two-sided bound on omitted heat, let `T` be its upper limit. If `B` of a recorded `A` mJ
has arrived, assigning all of `T` **after** the window gives the smallest fraction
`B/(A + T)`. Assigning it all **before** gives the largest, `(B + T)/(A + T)`. The same omitted
heat enters numerator and denominator. A supported first-order return lies entirely after the
last reading, so it can only increase the denominator.

These are estimates of the signal on a programmed ramp. The sample can lag the instrument.
For a conditional calculation on the shape of one complete heating curve, try
[contact with a supplied scan](SCAN_TOUCH.md). It uses the mass present at the selected visit
and a stated gain. Retention here continues to use the original mass throughout.

Measuring how much actually melts in contact requires the specimen's temperature history,
a suitable transition curve and heat-transfer data. Measure the cooling and rest history
separately to assess recharge.

## What remains if the contact starts warm?

Use two programmed temperatures in increasing order within `window_k`. Choose this option or
`--through-k`. The following example uses a [synthetic return scan](../delivery/FW-82/return-scan.toml)
with two peaks. The same 10 mg coupon and gain apply on both visits.

```sh
fchem durability retention docs/delivery/FW-82/return-scan.toml --between-k 301 303
```

| Indicated area | First visit | After one cycle | Later / first in this band |
|---|---:|---:|---:|
| Whole ramp, 299 to 303 K | 100 mJ | 80 mJ | 0.8 |
| 299 to 301 K | 75 mJ | 20 mJ | 0.267 (rounded) |
| 301 to 303 K | 25 mJ | 60 mJ | 2.4 |
| 300.5 to 301.5 K | 12.5 mJ | 10 mJ | 0.8 |

The later scan releases less of its signal early. Consequently, **the warm band gains heat even
as the full scan loses it**. For 301 to 303 K the signed change is (60 − 25) mJ times the common
gain of 0.99 to 1.01, divided by the single original mass. That gives 3.465 to 3.535 J/g. Using
independent gains gives 3.415 to 3.585 J/g. A positive change is possible with either convention.

Inspect `band.cycles` in JSON. Each `indicated_mJ` is the area on that interval. `total_mJ` applies
the gain and `J_g_original` uses the original composite mass, even if the remaining mass has fallen.
`change_J_g_original` subtracts the same band's initial heat before dividing by the original mass.
Three different denominators matter at the later visit.

| Field | Denominator | Result for the later 301 to 303 K reading |
|---|---|---:|
| `fraction_of_scan` | Whole later visit | 60/80 |
| `fraction_of_initial_full` | Whole initial visit | 60/100 |
| `retained_in_band` | Initial 301 to 303 K band | 60/25 |

An undefined ratio is `null`. In particular, a reference with no heat in the band still supports
a signed change. The initial **full** heat must be strictly positive.

Both cutoffs can fall inside the same sampled segment. The reader clips each linear segment to their
overlap before integration. A bounded omitted area, whether early or late, and an instrument return
after the last sample can affect the whole-visit denominators only. Even with endpoints at the first
and last readings, this band covers only the recorded part. A net correction with unknown location
or negative excess anywhere on the trace prevents the local calculation.

These temperatures describe the instrument program. The signal alone cannot identify a transition,
actual energy taken from skin, or the amount available at equilibrium. Compare to an
[equilibrium calculation](MELT_WINDOW.md) only with explicit mass bases and independent evidence
about the phases and thermal history.

## Could the thermometer change which visit gives more heat?

In this [synthetic pair](../examples/split-remelt.toml), a single peak gives way to two smaller
ones. The whole scan falls from 100 to 80 mJ. If the temperature scale needs correction, even
the **direction** of change inside a narrower band can be uncertain.

```sh
fchem durability retention docs/examples/split-remelt.toml \
  --between-k 300.75 301.75 --offset-k -0.75 1.25
```

The same additive correction `z` in K applies to every DSC reading. If the instrument reads
300 K and `z = 0.25`, the corrected temperature is 300.25 K. To locate a fixed pair of corrected
limits on either recorded ramp, subtract `z` from **both** limits.

| Correction (K) | Indicated interval (K) | Initial (mJ) | Later (mJ) | Later minus initial (mJ) |
|---:|---:|---:|---:|---:|
| −0.75 | 301.5 to 302.5 | 12.5 | 30 | +17.5 |
| +0.25 | 300.5 to 301.5 | 75 | 10 | −65 |
| +1.25 | 299.5 to 300.5 | 12.5 | 30 | +17.5 |

Checking only the first and last rows would suggest a gain throughout. Accounting for every
correction, the common power gain of 0.99 to 1.01 and the original 10 mg mass gives **−6.565
to +1.7675 J/g**. The indicated areas in the table precede power correction.

In JSON, `corrected_band.cycles` gives the indicated, corrected and original-mass heat ranges
and `change_J_g_original`. Each `min_heat_offset_K` or `max_heat_offset_K` gives one correction
attaining that heat limit. For the change, use `min_change_offset_K` and `max_change_offset_K`.
A tie returns the largest such correction. Different bounds need not occur together. To inspect
the ratios at a specific correction, run the ordinary `--between-k` command with the corresponding
indicated interval in the table. The corrected calculation makes no ratio claim over moving bands.

For a band of fixed duration `d` seconds starting at time `t`, the rate of change of its area
as the band moves is `P(t + d) − P(t)`. This is linear until either boundary passes a recorded
sample. The [calculation](../../annex/fchem-durability/src/retention/offset.rs) checks the ends
of each such piece and any interior zero of that rate. For a paired difference it uses the
**difference of the two rates**. Independent gains pair the lower later gain with the higher
initial one for the minimum, and vice versa for the maximum.

Use this model only when one stable additive correction covers all scans. Keep the calibration
record and check the standard before and after cycling. If drift, slope error or rate-dependent lag
matters, repeat the scans with suitable reference measurements. Every allowed correction must keep
both indicated limits inside the recorded ramp. This test isolates a feature of the signal.
It cannot establish crystal content or how much heat a touch will extract.

## What if the instrument was recalibrated?

The correction is true power divided by indicated power. In the worked record both scans
use one unchanged multiplicative correction between 0.99 and 1.01. It affects both heats in
the table and cancels from their ratio. To see the result without a shared calibration,
change only `gain_mode` to `"per_scan"`. Try it without changing the file on disk.

```sh
sed 's/gain_mode = "shared"/gain_mode = "per_scan"/' docs/examples/pcm-retention.toml |
  fchem durability retention - --format json
```

Under `payload.cycles[1].retention` the bounds are now `396/505` and `404/495`, about
78.42% and 81.62%. The lower bound pairs the low correction at cycle 50 with the high
correction at cycle 0. The upper bound reverses them. Matching calibration ranges alone
do not justify cancellation. Declare `shared` only if the **same unknown correction** applies
throughout. The reader also checks that its source and bounds agree across all scans.

## Use a record of your own

Use a UTF-8 TOML file in the [example format](../examples/pcm-retention.toml). The input limit is
256 KiB. Keep numbers in quotes, as integers, decimals or integer ratios. Give ranges as two
quoted endpoints in increasing order. Repeat a value for a point. Text labels and sources
take 1 to 1,024 bytes without control characters. Exact arithmetic can refuse excessive precision.

1. Identify a specimen, its capsule state, and one `thermal` or `mechanical` cycle program.
   Put the amplitudes, timing, environment and other conditions needed for replay in
   `cycle_descriptor` or identify a precise record there. Use one file per coupon and
   program. `origin` is `synthetic` for a control or `instrument` for a recorded acquisition.
   Those labels are declarations. The command cannot verify the source or sample identity.
2. Use `sample = "whole-composite"` and `mass_basis = "original"`. Supply the net
   `original_mass_mg` after pan tare and its source. The reader accepts masses from 0.01 mg.
   The optional `remaining_mass_mg` at later visits travels with the result for inspection.
   A new aliquot, a core-only scan or heat flow already divided by the surviving mass would
   need a different analysis.
3. Name the baseline method. Give the common integration window in K and the constant heating
   rate in K/min. At each checkpoint give a distinct scan ID and its thermal history. Include
   initial crystallization, the cooling protocol and any rest. Different histories can change
   the available heat even when the underlying material has not changed.
4. Start with `[scans.0]` and include 1 to 63 later numbered scans. Use nonnegative cycle
   numbers without leading zeros, through 4,294,967,295. They are reported in numerical order.
   Use `event = "isolated-melt"` only for an isolated melting branch. Declare heat-flow sign as
   `endotherm-positive` or `exotherm-positive`. Each acquisition needs its own gain bounds,
   gain source, reduction source and signed `window_correction_mj` bounds.
5. Each of the 2 to 4,096 rows per scan gives elapsed seconds, indicated mW, and baseline
   mW in that order. Preserve acquisition order. Times must increase strictly from 0 to
   `60 × (upper_K − lower_K) / scan_rate_k_min`. Use the same time origin for the baseline.
6. For each tail, give the source supporting the missing heat. Use `bounded` with nonnegative
   `indicated_mj` for a bound on the combined heat omitted at both ends. For a supported
   `first-order-return`, start at equilibrium and cover the end of the event. Give `tau_s`
   and, if needed, signed `terminal_correction_mw`. The remaining tail is the corrected
   final excess power times the response time. The corrected terminal support must be
   nonnegative. A trace that ends during the event needs separate tail bounds.

## What is calculated?

The [trace integrator](../../crates/fchem-formulation/src/basis/pcm_budget/trace.rs) subtracts
the baseline, orients melting heat positive and integrates the piecewise linear excess power
in seconds. Opposite-signed excursions stay in the integral. Add the signed window correction
for interpolation, noise or baseline residuals in the same orientation and then the tail.
Call that full indicated area `A_N` in mJ and the power correction `g_N`. The
[cycling calculation](../../annex/fchem-durability/src/retention.rs) uses

```text
total heat at cycle N             = g_N × A_N                       mJ
Q_N per original composite gram   = g_N × A_N / original_mass_mg   J/g
retention at cycle N             = (g_N × A_N) / (g_0 × A_0)
```

One original mass cancels exactly even if uncertain. The reference divided by itself is
one. Other bounds may vary independently unless a common correction is specified. The
reference must be strictly positive throughout its support. Zero later heat and values above
100% remain visible. A change in peak shape alone does not establish a change in integrated heat.

Use `--format json` for exact endpoints, the input digest, window and tail contributions,
and scan identities. `product_verdict` stays `Indeterminate`. No product threshold, retention
between visits, field lifetime, contact cooling or chemical mechanism follows from this
calculation. The command creates no measurement card or admission grant. See
[§§36.3 and 38.5](../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md) and the separate
[core rest experiment](../../web/CALCULATOR.md#compare-two-melting-scans-offline).
