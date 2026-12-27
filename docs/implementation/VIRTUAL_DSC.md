# What a virtual calorimeter misses

A differential scanning calorimeter (DSC) records power. The area above a sensible baseline estimates the
heat absorbed in a melt. With instrument lag, the area up to the last sampled temperature can be too small
even when all the material has melted. This exercise lets you change the instrument and the stop time while
keeping the material fixed.

## Run the same coupon three ways

Use the [annex CLI](../../annex/README.md#try-it) from the repository root. Each line runs independently.

```bash
fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 --rate-k-min 10 --through-k 313.15 --lag-s 0 --gain 1
fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 --rate-k-min 10 --through-k 313.15 --lag-s 30 --gain 1
fchem meso dsc gf02a heating --pcm-fraction 0.3 --mass-mg 10 --area-mm2 100 --rate-k-min 10 --through-k 303.15 --lag-s 30 --gain 1
```

The first run has a flat 25 mW excess from 36 s through 60 s. The second records part of that 600 mJ after
melting ends. The third stops at 60 s. Look at `reading.omitted_J_g_core` to see the consequence. Try
`--rate-k-min 2` for a longer scan or `--gain 1.02` to change the indicated power. Gain cancels in the corrected
physical heat because this exercise assumes the gain is known exactly.

The command returns an **Estimated**, unadmitted model result. The
[GF-02a reference](../../data/mvc0-oracles/fchem-oracle-pcm-composite-gf02a.toml) supplies a synthetic
heat balance. This exercise adds a constant heating rate, a linear melt law, a specimen geometry and an
instrument response. It does not infer transition temperatures or enthalpy from molecular structure.
A real cooling or reheating prediction requires separate evidence for the crystal fraction and history.

## Inputs

Every option is required once. Use a bare decimal or a fraction that is an exact multiple of 0.001.
The endpoints are included. These limits define the exercise.

| Option | Meaning | Range |
|---|---|---|
| `--pcm-fraction` | Mass of phase-change core divided by total coupon mass | 0.001 to 1 |
| `--mass-mg` | Whole coupon, mg | 1 to 1,000 |
| `--area-mm2` | Area of one face, mm² | 1 to 1,000,000 |
| `--rate-k-min` | Constant heating rate, K/min | 2 to 10 |
| `--through-k` | Final scan temperature, K | 303.15 to 313.15 |
| `--lag-s` | First-order time constant, s. Zero selects an ideal instrument | 0 to 120 |
| `--gain` | Indicated power divided by instrument response | 0.5 to 2 |

The start is 293.15 K with a steady baseline. The specimen temperature follows the prescribed ramp exactly.
The instrument filters power only. There is no specimen thermal gradient, hysteresis, leakage, heat loss, cold
crystallization or other transition. The liquid fraction of the core rises linearly from 0 at 299.15 K to 1 at
303.15 K. The matrix never melts. The core has 200 J/g of latent heat and a heat capacity of 2 J/(g K).
The matrix heat capacity is 1.5 J/(g K) throughout.

## Read the trace

Append `--format json` and inspect `payload`. The two-decimal values under `reading` round outwards.
Use the strings under `reduction` for exact rational endpoints and `samples` for the ordered trace.
The pre-melt, melting and post-melt parts each have 16 equal time intervals when present. Adjacent parts
share their endpoint. You get 49 observations or 33 when the scan ends exactly at the end of melting.

- `indicated_mW` includes the sensible baseline. The endotherm is positive. Subtract `baseline_mW`
  before forming the trapezoids. Times are in seconds and temperatures in kelvin.
- `onset_10pct_K` is the first temperature at 10% of the continuous peak excess. This convention is
  distinct from a tangent onset. `peak_K` spans the entire ideal plateau. For positive lag, peak power
  occurs at the end of melting. `peak_excess_mW` is on the indicated scale.
- `trapezoid_mJ` is the raw baseline-subtracted area. Add `window_correction_mJ` to cover
  sampling and rounding. With positive lag, add the terminal excess plus its signed correction
  `terminal_correction_mW`, multiplied by the lag in seconds, to include the return to baseline.
- `full_indicated_mJ` includes that tail. The existing `CoreDscTrace` reducer applies the reciprocal
  gain and divides by the core mass in mg. One mJ/mg is one J/g. The window, omitted and full heats
  with suffix `_J_g_core` share that basis.
- Multiply by core fraction for `latent_J_g_coupon`, then by coupon mass in mg for `latent_mJ`.
  Multiply the latter by 1,000 and divide by face area in mm² for `latent_J_m2`.
  `total_J_g_coupon` adds sensible heating up to the specified stop temperature to the complete latent heat.

In the ideal example, the 3 mg of core absorb 600 mJ. The sampled plateau includes both edges.
Linear interpolation across the adjacent bins therefore adds half of 2.25 s and half of 3.75 s at 25 mW.
The raw 675 mJ gets a −75 mJ correction. The coupon absorbs 60 J/g of latent heat or 6,000 J/m² on one
face. Heating it by 20 K adds 33 J/g of sensible heat for a total of 93 J/g. A stop at 303.15 K changes
the sensible term too.

## Independent check for a lagged instrument

Let `D` be the melting duration in seconds, `u` time since the melt started, `τ` the positive lag and
`P` the ideal indicated excess. For the example at 10 K/min, `D = 24 s`. The normalized excess is zero before
the melt and follows

```text
0 ≤ u ≤ D     y = 1 − exp(−u/τ)
u > D         y = (1 − exp(−D/τ)) exp(−(u−D)/τ)
```

The indicated heat still to come after a stop at or beyond the liquidus is `P τ y(stop)`. The fraction
omitted is `τ y(stop) / D`. This identity gives an independent check on the reduction. The program integrates
the sampled trace instead of copying a full heat value into the answer.

The response uses outward fixed-point exponential bounds. Each reported excess rounds down by at most
two billionths of the steady excess. For a uniform step `h` in a monotone segment, the interpolation
area error in units of `P` is bounded by the smaller of `h/2` and `h²/(8τ)`. The first follows by bounding
each integral between its two rectangles and summing excursions. The second uses the interpolation
error kernel bounded by `h²/8` and the integral of the absolute second derivative, at most `1/τ`.
The rising segment is concave and the return convex, so their errors have opposite signs.
The bounds include quantization and terminal residual uncertainty. They do not cover errors in the
material law, baseline, gain or lag.

## What a refusal means

| Code | What to do |
|---|---|
| `FCHEM-PROT-TAIL-UNBOUNDED` | Continue through at least 303.15 K. During melting there is still an active source of heat. |
| `FCHEM-PROT-RATE-EXTRAPOLATION` | Use a supported rate or acquire a scan at the requested rate. |
| `FCHEM-PROT-SUPERCOOL-UNMODELLED` | Acquire a cooling scan, hold and reheat on the same material. |
| `FCHEM-PROT-OUT-OF-BOX` | Check the named units, range and increments. |
| `FCHEM-ID-MISSING-AXIS` | Supply the missing option explicitly. |

For an actual sample, verify mass basis, baseline and sign, characterize gain and lag independently,
and record the complete return or bound the missing heat. Use matched cycles at the intended rates
and independent material lots before assessing transfer. The command creates no measurement record,
calibration or grant.

[Forward model](../../annex/fchem-rung-meso/src/dsc.rs) ·
[Trace reducer](../../crates/fchem-formulation/src/basis/pcm_budget/trace.rs) ·
[Analytic tests](../../annex/fchem-rung-meso/tests/dsc.rs) ·
[CLI tests](../../annex/fchem-cli/tests/dsc.rs)
