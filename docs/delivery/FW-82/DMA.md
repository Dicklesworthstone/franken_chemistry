# Can one coating meet both limits?

A soft coating might need a low storage modulus and a high loss modulus at the same frequency.
[This calculator](dma.py) finds the largest possible loss **among the spectra that also meet the storage
ceiling**. Each answer uses the same specimen, history, test mode, temperature, strain and relaxation times.

For the 1 Hz shear window together with a second-heating calorimeter trace, see
[the glass-transition and storage check](SOFT_FEEL.md). For matched wet and dry histories,
[check how much of the shear response returned](DRY_SHEAR.md) across all measured frequencies.

## Try it

Run from the repository root with Python 3.11 or later. The
[synthetic sweep](synthetic-dma.csv) follows the [GF-01 example](../../../data/mvc0-oracles/fchem-oracle-maxwell-wlf-gf01.toml)
at its reference temperature of 298.15 K. The oscillating strain amplitude, linear limit and reporting intervals
are illustrative. The equilibrium spring has modulus 1 MPa and a mode at 1 s contributes 9 MPa. We allow extra
modes at 0.1 and 10 s to see what else the readings permit.

Start with just the readings at 0.5 and 2 rad/s. Ask about a storage ceiling of 5.30 MPa and a loss floor of
4.70 MPa between them, at **1 rad/s**. The command takes pascals.

```sh
head -n 3 docs/delivery/FW-82/synthetic-dma.csv |
  python3 -IB docs/delivery/FW-82/dma.py - --omega 1 --tau 0.1 1 10 --target 5300000 4700000
```

| Question at 1 rad/s | What the two readings permit |
|---|---|
| Storage ≤ 5.30 MPa | Possible. Storage runs from about 5.287 to 5.713 MPa. |
| Loss ≥ 4.70 MPa | Possible. Loss runs from about 4.214 to 4.750 MPa. |
| Both together | Impossible on this grid. Under the storage ceiling the maximum loss is about 4.634 MPa. |

Try a different pair of limits. With only the outer readings, **some** spectra meet both. The last row adds
a more precise reading at 1 rad/s. Now **all** compatible spectra meet both. Storage is between 5.48 and
5.52 MPa and loss is between 4.48 and 4.52 MPa.

```sh
head -n 3 docs/delivery/FW-82/synthetic-dma.csv |
  python3 -IB docs/delivery/FW-82/dma.py - --omega 1 --tau 0.1 1 10 --target 5600000 4400000

python3 -IB docs/delivery/FW-82/dma.py docs/delivery/FW-82/synthetic-dma.csv \
  --omega 1 --tau 0.1 1 10 --target 5600000 4400000
```

## Read a sweep in Hz

For a rectangular specimen whose instrument reports Hz, °C, percent and MPa, use the
[second CSV header](instrument-shear.csv). In this synthetic example a shear sweep at 33 °C
covers 0.5 to 2 Hz. Does it meet a storage ceiling of 3 MPa and a loss floor of 2 MPa together
at **1 Hz**? What spring would remain after all relaxing modes had decayed?

```sh
D=docs/delivery/FW-82
python3 -IB "$D/dma.py" "$D/instrument-shear.csv" --at-hz 33 1 \
  --peaks-hz 0.1 1 10 --target 3000000 2000000 --unlisted-times
python3 -IB "$D/permanent.py" "$D/instrument-shear.csv" --peaks-hz 1
```

The synthetic readings fix G′ at 3 MPa and G″ at 2 MPa. Both inclusive limits are met, even allowing
unlisted times. The permanent spring is 1 MPa and the relaxing mode contributes 4 MPa at full strength.
The result uses a linear, passive model at this temperature. A frequency sweep alone gives no service
life or tack verdict.

The two CSV profiles share the same [solver](dma.py). Pick the profile matching the actual export.

| Input | [Instrument sweep](instrument-shear.csv) | [Angular sweep](synthetic-dma.csv) |
|---|---|---|
| Temperature, strain amplitude and linear limit | °C, percent, percent | K, fraction, fraction |
| Frequency and both modulus bounds | Hz and MPa | rad/s and Pa |
| Grid for the relaxing terms | `--peaks-hz` in Hz | `--tau` in seconds |
| Point for a joint target or follow-up | `--at-hz TEMP_C HZ` | `--omega RAD_S` |
| Offered readings | `--probe-hz HZ STORAGE_ERROR LOSS_ERROR` | `--probe RAD_S STORAGE_ERROR LOSS_ERROR` |

Target limits, resolution and half-errors on the command line always use **Pa**. For the instrument
profile supply the same positive length, width and thickness in mm on every row. The inputs are already
moduli. Recording geometry does not calibrate a force or displacement signal. For a fresh or damaged
network, match the [dry shear reference](#how-much-permanent-shear-can-the-readings-support) independently.
The dimensions of a strip do not determine the volume of the whole batch.

For a mode whose loss peaks at p Hz, τ = 1/(2πp) and ωτ = f/p exactly. For example,
`--peaks-hz 1` gives τ about 0.15915 s. A one-second relaxation time would peak at about 0.15915 Hz.
[The reader](dma_export.py) keeps the exact ratio through the fit, joint tests, measurement plans
and arbitrary-time checks. In JSON the weight order follows `peak_Hz`, highest peak first.
`tau_bounds_s` encloses the physical time for each peak. `peak_polynomial` uses p as its variable.
The `instrument` field records units and geometry. `input_sha256` covers the original file bytes,
including line endings. Keep that file for replay. The program makes no measured card or grant.
Omit the grid with `--unlisted-times` for a single sweep or omit it in `permanent.py` for a spring bound.
[Ask about a step hold in seconds](#how-long-does-the-strip-stay-above-3-mpa) using the same file.

### Use one specimen at several temperatures

The [cool](instrument-shear-cool.csv), [reference](instrument-shear.csv) and [warm](instrument-shear-warm.csv)
files describe one synthetic strip at 18, 33 and 48 °C. Can one spectrum explain all three? Would the
warm strip meet the same two limits at **2 Hz**?

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/instrument-shear-cool.csv" "$D/instrument-shear.csv" \
  "$D/instrument-shear-warm.csv" --reference 306.15 --vertical none --glass-events 1 --first-order none \
  --peaks-hz 0.1 1 10 --factors 0.5 1 2 --at-hz 48 2 --target 3000000 2000000 --unlisted-times
```

Only one of the nine choices fits. Multiply the measured frequencies by 2, 1 and ½ respectively to
compare the curves at 33 °C. The warm query at 2 Hz therefore corresponds to 1 Hz on the reference.
Storage and loss meet both limits exactly, even with unlisted modes at those shifts.

Use one CSV profile throughout and match the specimen dimensions, state, mode, strain and linear limit.
Supply reference peaks in Hz. The reference temperature and first-order bands still use K. In JSON,
`isotherms` keeps the original file hashes, `reduced_bands_Hz` shows the support on each master,
and `prediction.target` gives the joint result across all compatible shifts. A target requires a
recorded temperature.

To interpolate, replace the last line with
`--peaks-hz 0.1 1 10 --factors 0.5 1 2 --at-hz 40.5 1.41421356 --laws 0.001 5 --unlisted-times`.
The [temperature law check](#which-temperature-laws-still-fit) retains a family of WLF curves.
On this grid G′ lies between 2,993,092.26 and 3,006,907.73 Pa. At **4 Hz** part of the required
frequency range is outside the data, so the tool refuses. The law and the vertical correction remain
assumptions about this specimen.

## A reading at 1 Hz and 33 °C

One cycle per second is about 6.283 rad/s. Use `--at-hz TEMP_C HZ` to ask the question in the units
on the test request. Here the CSV rows use kelvin and rad/s. This synthetic tension sweep at
306.15 K brackets the requested frequency with readings at 1 and 7 rad/s.

```sh
python3 -IB docs/delivery/FW-82/dma.py - --at-hz 33 1 --tau 1 <<'CSV'
specimen,state,mode,temperature_K,strain_fraction,linear_limit,omega_rad_s,storage_min_Pa,storage_max_Pa,loss_min_Pa,loss_max_Pa
Wide,synthetic,tension,306.15,0.001,0.002,1,5500000,5500000,4500000,4500000
Wide,synthetic,tension,306.15,0.001,0.002,7,9820000,9820000,1260000,1260000
CSV
```

The model has a 1 MPa spring and a 9 MPa mode with a 1 s relaxation time. Putting `1` in the wrong
frequency option would give a substantially different answer.

| Request on this grid | E′ storage (Pa) | E″ loss (Pa) |
|---|---:|---:|
| `--omega 1` at 306.15 K | 5,500,000 | 4,500,000 |
| `--at-hz 33 1` | 9,777,659.29 to 9,777,659.30 | 1,397,007.86 to 1,397,007.87 |

These are **Estimated** ranges on the declared grid. The narrow widths reflect the synthetic inputs
and outward rounding. No instrument precision or validation follows. Shear inputs give G′ and G″.
For a single file, the requested temperature must match the file. This is also how to inspect a
single isotherm after a common fit has failed.

A master curve can cover a different band at each temperature. Try the narrower GF-01 sweeps.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/synthetic-dma-cool.csv" "$D/synthetic-dma.csv" \
  "$D/synthetic-dma-warm.csv" --reference 298.15 --vertical t --glass-events 1 --first-order none \
  --tau 0.1 1 10 --factors 0.5 1 2 --laws 0.001 5 --at-hz 33 1
```

This request exits 2 with `FCHEM-PROT-OUT-OF-BAND`. Extend the sweep to cover 1 Hz at 33 °C.
Changing the question to `--at-hz 33 0.2` gives an E′ range of 4,972,854.98 to 5,004,889.07 Pa.
At a recorded temperature the command uses each compatible shift and that sweep's vertical correction.
Between temperatures it needs `--laws` and, for `rho_t`, `--predict-density` at the new temperature.

The calculator adds 273.15 exactly and encloses 2π between adjacent 48-place decimals. The
[series test](test_dma.py) checks both limits with rational bounds for the arctangents in Machin's
formula. Both frequency endpoints travel through every shift. The whole interval must remain inside
supported bands, including any gap check. The calculation uses storage monotonicity and allows each
mode's loss peak inside a band. In JSON look for `omega_bounds_rad_s`, `storage_Pa` and `loss_Pa`,
under `prediction` for a master curve. For angular input files use `--omega` for a point query with a
joint target, follow-up probe design or a separate forecast.

## Does the foam stay inside its storage band?

The J-A-03 example asks about shear stiffness at three temperatures and three frequencies. The
[cool](foam-cool.csv), [reference](foam-reference.csv) and [warm](foam-warm.csv) sweeps are synthetic.
Their master has a 10 kPa spring plus a 170 kPa mode with a loss peak at 1 Hz. Try a hypothetical
**40 to 150 kPa** window. The two command arguments are in Pa.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/foam-cool.csv" "$D/foam-reference.csv" "$D/foam-warm.csv" \
  --reference 306.15 --vertical none --glass-events 1 --first-order none \
  --factors 0.5 1 2 --peaks-hz 1 --laws 0.001 5 --unlisted-times \
  --storage-grid 40000 150000 --temperatures-c 30 33 36 --frequencies-hz 0.5 1 2
```

| Temperature | G′ at 0.5 Hz, kPa | G′ at 1 Hz, kPa | G′ at 2 Hz, kPa |
|---:|---:|---:|---:|
| 30 °C | 51.99–52.35 | 106.47–106.94 | **152.79–153.05** |
| 33 °C | 44 | 95 | 146 |
| 36 °C | **36.95–37.21** | 83.06–83.53 | 137.65–138.01 |

A check at the centre would miss both failures. With `--storage-grid 35000 155000` every listed
condition lies strictly inside. Here the bounds allowing unlisted times agree at the precision shown.
The examples concern the storage axis of TASK-J-A-03-01. The point table leaves recovery time,
perceived comfort and conditions between the listed points open.

* The two lists specify every combination, up to 64 points. Supply distinct entries. At a recorded
  temperature the solver uses the fitted shift. Other temperatures must fall within the measurements
  and need [temperature laws](#which-temperature-laws-still-fit). One unsupported condition refuses
  the request. Try adding 4 Hz to see which point needs more data.
* With `--vertical rho_t`, supply the measurement densities in file order as before. If any requested
  temperature is new, also give `--grid-density` in kg/m³ for every listed temperature in the order
  of `--temperatures-c`. Recorded densities must agree. No density interpolation is assumed.
* In `--json`, `storage_grid.cells` gives the original Pa bounds for each condition. `grid` uses
  the declared modes. `arbitrary_times` also allows unlisted modes at the shifts and laws retained by
  that fit. Each calculation carries the complete uncertainty to every point. No probabilities apply.
* A point is inside only when both bounds clear the limits strictly. It is outside when its entire
  range lies strictly below or above. Overlap and exact contact leave it unresolved. One outside
  point settles the comparison. Otherwise any unresolved point keeps the comparison open.
  The summary identifies both limiting points and their signed clearances in Pa.

The solver fits the sweeps once. On each compatible master, storage increases with frequency, so
only the outer reduced frequencies matter for the declared modes. With one mode the fit first
bounds its weight W. Every intermediate W is feasible by convexity. At a fixed W the storage rows
give lower and upper limits on the permanent spring E. Each is piecewise linear in W. To bound
E + cW, inspect the end or corner where its slope changes sign. Check the resulting spectrum
against all rows and certify the optimum by nonnegative combinations of the constraints. This
lets many conditions share a single fit under the original pivot limit. The
[tests](test_storage_grid.py) compare the results with independent vertex enumeration and
separate single-point commands.

### What happens between the nine points?

Add `--continuous` to the same command. The two lists now also set the ends of a closed rectangle.
Here is a run with the wider limits, using only the four corners as requested points.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/foam-cool.csv" "$D/foam-reference.csv" "$D/foam-warm.csv" \
  --reference 306.15 --vertical none --glass-events 1 --first-order none \
  --factors 0.5 1 2 --peaks-hz 1 --laws 0.001 5 --unlisted-times \
  --storage-grid 35000 155000 --temperatures-c 30 36 --frequencies-hz 0.5 2 --continuous
```

Under these assumptions the storage modulus stays between **36,952.98 and 153,047.02 Pa** throughout
30–36 °C and 0.5–2 Hz, rounded outwards. The calculated bounds fit inside the 35–155 kPa window on
both time sets. With the original 40–150 kPa limits, 30 °C at 2 Hz gives a counterexample.

Try replacing the last line with the following.

```sh
  --storage-grid 30000 95100 --temperatures-c 33 36 --frequencies-hz 1 --continuous
```

Both requested points are inside. At 33 °C the recorded shift pins the answer to 95,000 Pa.
Just above 33 °C the permitted error in the shift gives an upper bound of **95,195.72 Pa**.
This leaves the interval unresolved. Measure close to 33 °C or tighten the shift uncertainty.
A bound beyond a limit need not be attainable. An outside answer names a condition where the
whole predicted interval misses on the same side. A gap in frequency coverage or a retained shift
vector with no supported temperature law refuses the calculation.

The calculation uses three properties.

1. Every passive Maxwell mode contributes a nondecreasing storage modulus as reduced frequency rises.
   The same holds for their sum with a constant spring, including when unlisted modes are allowed.
2. The supported Arrhenius and WLF laws with positive coefficients shift frequencies down with
   temperature. The WLF pole stays below the recorded window. A constant shift is also allowed.
   Between adjacent temperatures the solver uses the warm lower and cold upper log shifts of
   each family, including the full allowed discrepancy right up to the recorded temperatures.
   The reduced frequencies in between must all have support on that master.
3. The vertical correction may increase even as the reduced frequency falls. The solver bounds the
   factors separately over each temperature interval, split at requested and recorded temperatures.
   This can widen a result. With `--vertical rho_t`, also supply `--density-band MIN_RHO MAX_RHO` in
   kg/m³ for the whole range. It must include the supplied densities within that range. A single
   temperature needs no extra density band.

With `--json`, see `storage_grid.continuous.sections` for the scale and modulus intervals. A row with
equal temperatures checks an intervening recorded sweep at its actual shift. Each section covers the
full frequency range. The usual point table is unchanged. Measure [recovery](RECOVERY.md) separately.

## Does the same foam recover in time?

Use a measured height record alongside the storage sweeps for the paired comparison in TASK-J-A-03-01.
This example uses the [same synthetic specimen](foam-return.csv) at the reference temperature, 33 °C,
compressed from 5 to 3.75 mm for 60 seconds. It asks when the height first returns to 95% of its original
value, given a hypothetical maximum height speed of 0.25 mm/s after release.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/foam-cool.csv" "$D/foam-reference.csv" "$D/foam-warm.csv" \
  --reference 306.15 --vertical none --glass-events 1 --first-order none \
  --factors 0.5 1 2 --peaks-hz 1 --laws 0.001 5 --unlisted-times \
  --storage-grid 35000 155000 --temperatures-c 30 36 --frequencies-hz 0.5 2 --continuous \
  --recovery "$D/foam-return.csv" 0.95 --crossing-window 3.9 4.5 0.25
```

The first crossing lies between **4 and 4.4 s**, even though the first qualifying sample comes at 5 s.
See [the speed assumption and first crossing calculation](RECOVERY.md#can-the-height-first-recover-inside-a-given-time-window)
for what happens between readings. The last three arguments are the two time limits in seconds and an
independent upper bound on absolute height speed in mm/s. The storage fit supplies no such speed bound.

| Storage band in kPa | Recovery window in seconds | What changes |
|---|---|---|
| 35–155 | 3.9–4.5 | Both comparisons are inside their windows. |
| 40–150 | 3.9–4.5 | Storage alone is outside at some conditions. |
| 35–155 | 4.6–5 | Recovery alone is outside, despite the reading at 5 s. |
| 35–155 | 4–5 | The first crossing can touch the lower time limit. The pair is unresolved. |

The specimen ID and state must match throughout. For an instrument export, the original height interval
must include the reported thickness. Use one flexible foam method, known reporting basis and constant
temperature for compression and release. Establish that the test order and loading axis preserve the
stated comparison. One CSV can be read from stdin with `-`.

In `--json`, `storage_grid.recovery` retains the full measurements, digests, method and time calculation.
Read `paired` under each requested time set in `storage_grid` for the listed conditions and in
`storage_grid.continuous` for the full rectangle. Each gives the separate comparisons, which conditions
fail or remain unresolved, and their joint result. These hypothetical bands carry no owner threshold,
comfort rating or product verdict. The recovery comparison applies only to its measured protocol.

## Could an unlisted relaxation time reverse the decision?

Add `--unlisted-times` to a modulus query in `dma.py` or `superpose.py`. Start with the same two synthetic
readings used above. Allow a storage ceiling of 5.70 MPa and a loss floor of 4.25 MPa.

```sh
D=docs/delivery/FW-82
head -n 3 "$D/synthetic-dma.csv" |
  python3 -IB "$D/dma.py" - --omega 1 --tau 1 --target 5700000 4250000 --unlisted-times
```

On the 1 s grid **every** fit passes. With unlisted times allowed, paired readings give outer limits
of 5.15–5.85 MPa for storage and 4.19–4.75 MPa for loss. The box alone leaves the answer unresolved.
The command then finds a **counterexample** at 227/209 s. It fits both rows, yet has about 5.823 MPa
in storage and 4.488 MPa in loss. Try the same command with `--tau 1.05` to see both answers on
a single different grid. Or supply the complete file. At 1 rad/s the third reading settles both
limits, even for a continuous spectrum.

Try `--target 5250000 4250000` on the original two rows and 1 s grid. Here the grid says **none**
and a 209/227 s time gives a **pass**. With `--target 5300000 4700000` the search leaves the
answer unresolved. Measuring both moduli at 1 rad/s could distinguish the possibilities.

In `--json` the grid result stays in place. Under `arbitrary_times`, the joint decision can be
`all` or `none` when the bounds settle it, `opposite_witnesses` when actual fits give both answers,
and `unresolved` otherwise. Inclusive limits accept equality. Overlap between a box and the target
cannot by itself prove a fit. The calculator requires evidence that at least one spectrum fits.
A single sweep can supply that evidence independently of the chosen grid.

When the grid decides and the box does not, the calculator looks for a spring and one mode that
reverse the decision. The moment identities below restrict its possible relaxation time. In the
original frequency units A = τB and B = τC. Each pair of interval readings therefore puts necessary
bounds on τ. The search tries the ends and eighths of the remaining interval in ωτ/(1+ωτ), excluding
zero and infinity. For each trial, loss bounds constrain the mode weight W. A common spring E can
fit only if every lower bound on E is at most every upper bound. These comparisons are linear in W.
The same comparisons impose the joint target or its strict failure. The command replays each proposed
counterexample on every row and the target before reporting it. **A miss cannot prove agreement.**

`counterexample` gives the relaxation time in seconds, equilibrium spring and mode weight in Pa, and
both queried moduli in Pa. On a master the spectrum is in the reference frame. The `a_T` vector
identifies the history. Read storage and loss in the original specimen units. These fits are
mathematical examples only.

For the 33 °C example, try `--at-hz 33 0.2 --unlisted-times` on the GF-01 master above. The extra range
for loss is 4,571,160.46 to 4,575,888.71 Pa. Each master retains its own frequency intervals. The extra
bounds allow arbitrary nonnegative modes **at the shifts and temperature laws retained by the grid
fit**. An excluded shift could become feasible on another grid. Look under each alternative for the
endpoint frequencies and the readings that supplied its bounds, in reduced rad/s or reduced Hz.
Moduli are returned in Pa. For steps there is a separate [hold calculation](#how-long-can-the-coating-hold-a-specified-modulus).

### Ask about a frequency without choosing relaxation times

For one isotherm, give `--unlisted-times` and omit `--tau`. The
[synthetic sweep](synthetic-shear-mixed.csv) has readings at 10, 20 and 50 rad/s. Ask whether
every compatible spectrum meets both limits at **30 rad/s**.

```sh
python3 -IB docs/delivery/FW-82/dma.py docs/delivery/FW-82/synthetic-shear-mixed.csv \
  --omega 30 --unlisted-times --target 7700000 3200000
```

The exact readings force storage of 130525000/17 Pa (about 7.678 MPa) and loss of 54795000/17 Pa
(about 3.223 MPa). Both limits hold. Add `--tau 1` and the output also reports that no such
one-second fit exists. Add `--tau 0.02 0.1` instead and the declared grid fits. All three commands
give the same answer for arbitrary positive times.

What if the instrument reports ±1,000 Pa on each of the six values? Combining pairs alone permits
an outer range of about 7.601–7.812 MPa for storage. That range crosses the ceiling. Using all three
readings narrows it to 7.676–7.681 MPa and puts loss between 3.221 and 3.226 MPa, rounded outwards.
Both limits still hold under the stated model. The [permanent spring](#can-three-frequencies-settle-what-every-pair-leaves-open)
is much more sensitive to the same uncertainty.

Without a feasible grid example, the single-sweep command checks the [rate moments](#why-considering-all-readings-can-improve-the-answer)
or finds a one-mode example and replays every row. See `unlisted_fit` in JSON. A contradiction or
an inconclusive fit check gives a reason and withholds the target conclusion. A failed midpoint alone
cannot exclude all fits. Probe resolution still requires a time grid, as do master-curve shift selection
and temperature-law forecasts.

### Why the paired readings constrain other modes

Let S denote storage and L loss. Divide all angular frequencies and all relaxation rates by the query
angular frequency. The query is now at 1. Write x < y for two distinct scaled readings and r for a
scaled rate. For a nonnegative modulus element dG, its contributions to S(x) and L(x) are
x²/(r²+x²) dG and xr/(r²+x²) dG. A spring adds a constant to S only.

The three quantities below are the zeroth, first and second moments of the same nonnegative measure
dP = (y²−x²) r dG / ((r²+x²)(r²+y²)). The spring cancels.

```text
A = L(x)/x − L(y)/y      B = S(y) − S(x)      C = y L(y) − x L(x)
X = ∫ 1/(1+r²) dP       Y = ∫ r/(1+r²) dP
α = (1−x²)/(y²−x²)      β = α (y²−1)
S(1) = S(x) + α B + β Y
L(1) = L(x)/x − α A − β X
```

For any real t, integrate the nonnegative square (h(r) − t(1+r²))²/(1+r²). This gives a lower
bound on the integral of h²/(1+r²), namely 2t ∫h dP − t²(A+C). Using h = 1, r, 1+r and 1−r bounds
X, A−X, A+2Y and A−2Y respectively. On exact data with a single positive rate, t = ∫h dP / (A+C)
makes each square vanish. A pure spring has A = B = C = 0.

[The calculation](modulus_bounds.py) uses midpoints only to choose t. With that choice fixed, the
expressions are linear in the four original readings. Collect the coefficients before selecting
the adverse end of each interval. Reverse the appropriate sides when β is negative. Intersect
these bounds across pairs and with single-reading bounds. In particular S and ωL increase weakly
with ω, S/ω² and L/ω decrease weakly, and |S(1)−S(x)| ≤ |x−1/x| L(x)/2 by 2r ≤ 1+r².

Loss can peak between frequency endpoints. For 0 < a < w < b put
u = a(b²−w²)/(w(b²−a²)) and v = b(w²−a²)/(w(b²−a²)). For each mode with positive loss,

```text
u L(a) + v L(b) ≤ L(w) ≤ (u L(a) + v L(b))/(u+v)².
```

The lower bound follows from concavity of ωL(ω) in ω². For the upper bound, the single-mode identity
1/L(w) = u/L(a) + v/L(b) and Cauchy–Schwarz give the inequality before summing. A spring contributes
zero throughout. Since u+v = (w²+ab)/(w(a+b)) ≥ 2√(ab)/(a+b) ≥ 4ab/(a+b)², multiply the smaller endpoint
lower bound by the last rational factor and divide the larger upper bound by it. This encloses the
entire band. [The tests](test_modulus_bounds.py) include interior peaks, a continuous distribution
integrated as polynomials, noisy boxes checked at all sixteen corners and the grid reversal above.

### How the whole sweep can tighten an interior estimate

Use the [weighted rate measure](#why-considering-all-readings-can-improve-the-answer) ν and
denominator D below. Put z = iω at the requested frequency. The complex response is the integral
of z D(x)/(x+z) against ν. For any real polynomial p of degree below the number of anchors,
let R(x) = x p(x)² and C = D(−z)/R(−z). If either term in this ratio vanishes, keep the existing
bounds. Otherwise split the integrand into

```text
z [D(x) − C R(x)] / (x+z)    +    C R(x) z / (x+z).
```

The first term is a polynomial because its numerator vanishes at −z. Its degree is below 2n, so
the readings determine its integral by interpolation. The second uses R ≥ 0. The complex number
z/(x+z) lies on the upper half of the circle of radius ½ centred at ½. Each coordinate of C times
this arc takes its extrema at an endpoint or where its tangent is perpendicular to the coordinate
axis. The magnitude of C is rational here. Multiply those extrema by ∫R dν to enclose the remainder.

Combine each side with the first polynomial **before** maximizing or minimizing over the reading
intervals. This keeps each storage and loss error tied to one value. The calculation picks p by
minimizing ∫x p² dν with p(0) = 1 at the box centre, when the corresponding matrix is nonnegative.
A poor choice can give a loose answer. Intersect with all single and paired bounds. For each
improved endpoint, `joint` records the chosen frequencies and polynomial in ascending powers
of rate. Fractions too large for safe decimal conversion are rounded outwards in Pa before the
decision, indicated by `outward_decimal_places_Pa`.

## How much permanent shear can the readings support?

Even when every measured storage modulus exceeds 2.7 MPa, a permanent contribution of 2.2 MPa
can be too large. The relaxing modes have to supply the measured loss **and** their share of the
storage. [This calculation](permanent.py) uses both readings together at every frequency to find
how much equilibrium stiffness remains possible.

```sh
python3 -IB docs/delivery/FW-82/permanent.py docs/delivery/FW-82/synthetic-shear.csv --tau 0.1
```

On the [synthetic shear sweep](synthetic-shear.csv), a single relaxing mode at 0.1 s must carry
4,000,000 Pa. It supplies 2,000,000 Pa of storage at 10 rad/s and 3,200,000 Pa at 20 rad/s.
Both rows leave **738,000 to 740,000 Pa** for the permanent spring. The upper bound of 740,000 Pa
also holds for arbitrary positive relaxation times. Changing `--tau` to `1` gives no fit even with
a free spring. That failure alone says nothing about which network model to retain.

### Can a softer spring fit both loss readings exactly?

Yes. Omit `--tau 0.1` to let each relaxing mode have any positive time. For these intervals the answer
widens to **0 through 740,000 Pa**, including both ends. Only storage has any reported uncertainty.
For a concrete example without a permanent spring, use rates 0.01 and 10.002312 per second. The
[direct test](test_permanent.py) solves two linear equations for the nonnegative weights by setting
both losses exactly. The weights are about 739,585 and 3,998,521 Pa. With unrounded weights, storage
at 10 and 20 rad/s is about 2,738,383 and 3,938,106 Pa, respectively. Both values fit.

At the other end the listed 0.1 s mode with a 740,000 Pa spring fits. Mixing spectra preserves every
interval. For example, give the latter spectrum a fraction 0.99 of the total and the zero-spring
example the remaining 0.01. The new spring is 732,600 Pa. Choosing any fraction from 0 to 1 fills
the interval up to the independently proved ceiling.

By contrast, fixing **all four readings at their midpoints** forces a spring of 739,000 Pa.
Rounding an observed interval to its centre can change the scientific question.

### Which dry volume would agree with a freshly cured recipe?

Use the [illustrative triol and HDI trimer formulation](../../../annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml)
and a [synthetic shear test](synthetic-shear-recipe.csv) at 300 K. This example assigns the same numbers
as the previous sweep to a separate hypothetical specimen. It has no damage history. Supply a trusted
`fchem` on `PATH` or append `--fchem PATH`.

```sh
D=docs/delivery/FW-82
R=annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml
python3 -IB "$D/permanent.py" "$D/synthetic-shear-recipe.csv" --tau 0.1 \
  --recipe-for coating "$R" --network-args "$D/dry-network.args" \
  --same-dry-reference "Same synthetic whole dry batch before any damage and with no additional permanent terms"
```

The [network inputs](dry-network.args) declare an active-H conversion of 0.75, a dry volume of **270 to
280 cm³** for the whole participating batch without pores, and a synthetic measured-input Tg band of
250 to 260 K. The route says an hour of cure. That duration alone cannot establish conversion.
The temperature must exceed the top of the Tg band plus the declared 20 K margin. Both frequencies must
fit the query in Hz. State and specimen must match the sweep. The basis for matching them to the recipe
is a statement by the caller. Establish it independently on real specimens.

With nominal assays, no water and index 100, the 300 g batch supplies
`E = 300 / (56105/330 + 4201.7/21.8) = 43164/52193` mol of groups per side. For this ideal A3+B3 network
at the declared conversion the probability of a finite branch is 1/3. A fraction (2/3)³ of the 2E/3 mol
of junctions has three continuing branches. Counting each strand twice gives 8E/27 mol of strands.
Subtracting the effective junction count gives 8E/81 mol for the phantom member.

| Model | Permanent shear at 270 to 280 cm³ | Implication for a new measurement |
|---|---:|---|
| Affine | 2.183 to 2.264 MPa, approximately | Even the lowest value exceeds the 740,000 Pa ceiling for arbitrary relaxation times. |
| Phantom | 0.728 to 0.755 MPa, approximately | On the 0.1 s grid a fit needs about 275.32 to 276.07 cm³. |

Rerun with both `--dry-volume-m3` bounds set to the same value. At 0.000275 m³ even the phantom spring
is too stiff. At 0.000276 m³ the complete phantom enclosure fits. At 0.000277 m³ it is too soft for
the listed time, yet it **fits with unlisted times**. Across the declared volume range, the full phantom
enclosure fits from 275.321 through 280 cm³ with unrestricted times. Use the uncertainty of a measured
volume. Keep the conversion, phase, participating population and dry reference fixed. These synthetic
comparisons cannot establish a mechanism, a plateau or a tack outcome.

[The inverse calculation](recipe_shear.py) uses the native strand enclosures and checks their result
against the issued shear intervals. For strand amount `n`, let `K = n R T` and write `G = K/V`. Do not
multiply an interval for G by an independently varied V to recover K. Given a possible spring range
`[L,U]`, a volume survives exclusion only if `K_min ≤ U V` and `K_max ≥ L V`. To fit the **entire**
strand enclosure, require `K_max ≤ U V` and `K_min ≥ L V` using a range known to be attainable.
A strict upper limit makes the first inequality strict in each case. Intersect with the declared dry
volume interval. These tests also work when L or U is zero. Separate fits can cover different values
in an enclosure. A surviving volume need not be attainable.

The program sends the original recipe on stdin to `fchem network`. The options file takes the dry network
declarations in the example, with one `--bound-pu --recipe -`, straight quotes, full-line comments and
no continuations, nested files or extra outputs. Supply one file or `-` per input. Only one can use stdin.
The limits are 256 KiB for the recipe and 32 KiB for its options. Use `--json` to inspect the input digests,
candidate, conversion, strand calculation and `dry_volume_cm3`. The `not_excluded` bounds round outward
in the text display and `covered` rounds inward. A null value means no interval was established for that
test. Use `--check SAVED.json` with all the original inputs to repeat the calculation.

### Can one stretched film explain shear in both directions?

Mark a frame on the dry film. Hold it at a known deformation and measure small oscillatory shear in
that frame without changing the solvent content. Moving along axis 1 with a gradient along axis 3
can give a different permanent contribution from moving along axis 3 with a gradient along axis 1.
The recipe and dry volume must explain **both** contributions.

```sh
D=docs/delivery/FW-82
R=annex/fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml
python3 -IB "$D/permanent.py" "$D/shear-planes.csv" --planes --tau 0.1 \
  --recipe-for coating "$R" --network-args "$D/prestrained-network.args" \
  --same-dry-reference "Same synthetic whole dry batch before and after strain, fixed solvent during each sweep"
```

The [network options](prestrained-network.args) select the phantom member and supply a checkpoint,
orthonormal frame, source and dry-to-current deformation gradient F in row order. The [sweeps](shear-planes.csv)
start each row with the checkpoint, frame, displacement axis i and gradient axis j. Give two or more distinct
frequencies for each of one to six ordered pairs. Use either sweep header after those four labels. For
instrument exports use `--peaks-hz` for a grid and keep the specimen dimensions fixed. Each row must refer
to the same state, temperature and linear amplitude. Measure the prestrain separately. The program cannot
infer F from a mass change or recognize a swapped pair of otherwise valid labels.

For a Gaussian chemical network the current-volume tangent in plane (i, j) is
`G₀ (F Fᵀ)ⱼⱼ / det(F)`. The [comparison](shear_planes.py) checks all six native tangents, then divides each
measured permanent-spring interval by its geometric factor. Intersect those dry intervals **before**
solving for a volume. This keeps one dry modulus G₀ and one strand population even when every plane has its
own passive transient spectrum.

In the example F is diagonal with entries 1, 1, 3. The factors for (1, 3) and (3, 1) are 3 and 1/3.
On the 0.1 s grid the two directions together allow **738,000 to 739,500 Pa** for G₀. Fits cover the
whole strand enclosure from **275.507 to 276.066 cm³** of dry volume after rounding inward. Allowing
unlisted times extends that coverage through 280 cm³. To see why separate fits can mislead, change the
two (3, 1) storage intervals to 2,249,000–2,250,000 and 3,449,000–3,450,000 Pa. Each direction then
fits on the grid in isolation, yet their required dry moduli have no overlap there.

Use `--json` for each `sweep`, its `alone` result and the `joint` intersection. Compare `necessary_dry_Pa`
with `attainable_dry_Pa`. A gap between them can leave the joint answer unresolved. A successful fit
is conditional on the declared prestate and participating network. It gives no validation of swelling,
damage, the relaxation mechanism or tack.

### Compare a damaged network on the same dry reference

For a real comparison supply `--ledger FILE --query NAME --same-dry-reference "BASIS"`.
The last argument must explain why these observations are from the dry participating phase on
the named card and why the hypothesis accounts for the entire permanent spring. Keep additional
permanent contributions, swelling and unmeasured changes to the reference volume out of this comparison.
Use the same network and state keys in the CSV as in the ledger, a single temperature in kelvin above the
measured glass transition plus margin, and a small-strain **shear** sweep. Tensile data need a separate
constitutive assumption.

The program runs `fchem migrate ledger` on the original input. Use a trusted local binary on
`PATH` or pass `--fchem PATH`. The [example ledger](../../../annex/fchem-durability/examples/inputs/network-plateau.ledger)
asks about 1 Hz alone. The readings span about 1.59 to 3.18 Hz, so the original query refuses with
`FCHEM-PROT-OUT-OF-BAND`. For this synthetic example we ask over the full 1 to 10 Hz range of the
existing reference cards. The change is in memory. The declared applicability stays fixed.

```sh
python3 -IB - <<'PY'
from pathlib import Path
import subprocess
import sys
folder = Path("docs/delivery/FW-82")
source = Path("annex/fchem-durability/examples/inputs/network-plateau.ledger")
ledger = source.read_bytes()
assert ledger.count(b" | 1 | 1 | 20") == 3
wide = ledger.replace(b" | 1 | 1 | 20", b" | 1 | 10 | 20")
subprocess.run([sys.executable, "-IB", folder / "permanent.py", folder / "synthetic-shear.csv",
                "--tau", "0.1", "--ledger", "-", "--query", "after-quarter-cleavage",
                "--same-dry-reference",
                "Synthetic shear on the declared dry film after the first cleavage, with no other permanent spring"],
               input=wide, check=True, timeout=90)
PY
```

The query follows deletion of one quarter of the initially formed edges in an ideal A3+B3 network.
At 300 K on the declared 1 L dry reference, the two **Estimated** hypotheses give different answers.

| Permanent shear hypothesis | Estimate | What the synthetic sweep permits |
|---|---:|---|
| Affine | ≈ 2,217,190 Pa | Excluded even with arbitrary positive relaxation times |
| Phantom | ≈ 739,063 Pa | Compatible on the stated grid, with a fit at both enclosure endpoints |

The two members are separate hypotheses. Their spread gives no physical error bar. Compatibility
cannot establish a plateau, identify damage or predict tack, service life or stiffness at use.
Measure shear relaxation for longer and extend the sweep to lower frequencies on this same dry state.
Check the dry volume and any other source of permanent elasticity independently.

Use `--json` to see the two extreme fits, the limiting pair, the selected history step, input digests
and exact fractions, including the native floating-point endpoints. A grid fit uses one set of
nonnegative weights for **all** readings. Convex combinations of the two fits attain every intermediate
spring. A partial overlap leaves part of a model enclosure outside that grid projection. In the absence of
a fit or an independent exclusion the conclusion for arbitrary times remains unresolved. Inconsistent
readings call for checking the measurements and the model. They cannot select between the two members.
Repeat the same command with `--check SAVED.json` to recompute and compare the whole answer. At most
one of the sweep, ledger (256 KiB maximum) and saved answer (1 MiB maximum) can use `-` for stdin.

### Can three frequencies settle what every pair leaves open?

Try the [two-mode fixture](synthetic-shear-mixed.csv) with **no relaxation grid**.

```sh
python3 -IB docs/delivery/FW-82/permanent.py docs/delivery/FW-82/synthetic-shear-mixed.csv
```

The synthetic spring is 2 MPa. The two relaxing modes carry 5.20 MPa at 0.1 s and 3.77 MPa
at 0.02 s. The command receives only the storage and loss readings. Every pair permits **both**
of the network estimates above. The tightest pair permits any nonnegative spring strictly below
291280000/129 Pa (about 2.258 MPa). Taking the three readings together forces exactly 2 MPa in this
model, excluding both estimates. For the native comparison above, change the CSV name to
`synthetic-shear-mixed.csv` and omit `"--tau", "0.1",` from the argument list.

**This exact identification is fragile.** Widen all six readings by 1,000 Pa on each side.
On the two planted relaxation times the spring is now limited to 1,997,500–2,002,500 Pa.
With arbitrary positive times, one upper bound is 126439000/63 Pa (about 2.007 MPa), still
below the affine estimate. Yet **zero permanent shear fits**. Replace the 2 MPa spring with
a 2 MPa mode at 200 s. At 10 rad/s, storage falls by less than 0.5 Pa and loss rises by
just under 1,000 Pa. The changes are smaller still at 20 and 50 rad/s. Any fraction of this
replacement also works, so the phantom estimate is possible again.

To distinguish those particular fits, a step-strain hold out to 200 s on the same dry film would
separate their predicted relaxation moduli by 2 MPa × (1 − exp(−1)), about 1.26 MPa. Slower modes
can still imitate a spring during a finite test. Use actual uncertainty intervals on real readings.
The single-valued synthetic rows are arithmetic controls.

### Why the upper bound survives missing relaxation times

For two frequencies let r = ω₂/ω₁ > 1, x = ω₁τ and
mᵢ = Σ W xⁱ / [(1+x²)(1+r²x²)], with W the nonnegative modal shear weights. The identities also hold
for integrals over positive finite times. Write S for storage, L for loss, G for the equilibrium spring
and D = r²−1. Direct substitution gives

- S₁ = G + m₂ + r²m₄ and S₂ = G + r²(m₂ + m₄).
- L₁ = m₁ + r²m₃ and L₂ = r(m₁ + m₃).
- y = m₂ = (S₂−S₁)/D, k = r m₃ = (rL₁−L₂)/D and m₁ = (rL₂−L₁)/D.

Cauchy–Schwarz gives y² ≤ m₁m₃ and m₃² ≤ y m₄. For y > 0 the second inequality implies

```text
G ≤ min(S₁ − y, S₂ − r²y) − k²/y.
```

Use the storage upper endpoints and the smallest nonnegative lower bound on k. Over the possible
y interval from the storage difference intersected with y ≥ 0, check the endpoints, the join of the
two branches and their stationary points k and k/r. With k bounded below only by zero, include the
limit at y = 0. If y or any loss or moment is forced to zero, only a pure spring can fit. Check for
common storage with zero loss. Apply the necessary inequalities to every pair and retain the smallest
ceiling. A ceiling need not be attainable. The [tests](test_permanent.py) compare it with exact mixtures
and check grid fits against independent vertex enumeration. To include the native recipe and history controls,
run `python3 -IB docs/delivery/FW-82/test_permanent.py --fchem fchem`.

### Why considering all readings can improve the answer

[The joint calculation](spring_bounds.py) puts each relaxing weight at rate x = 1/τ and the
spring at x = 0. Let μ denote these nonnegative shear weights, including any continuous part.
For n distinct frequencies ωᵢ, use D(x) = ∏[1 + (x/ωᵢ)²] and dν = dμ/D. D(0) = 1, so the mass
of ν at zero is exactly the spring G. There is no term at infinite rate.

The observations determine moments m₀ through m₂ₙ₋₁ of ν. For a polynomial q of degree below 2n,
write q(x) = E(x²) + x O(x²). Interpolate E and O at −ωᵢ². The Lagrange basis has factors
D(x)/[1 + (x/ωᵢ)²], whose integrals against ν are the storage readings Sᵢ. Multiplication by
x gives integrals ωᵢ Lᵢ, with Lᵢ the loss readings. Therefore

```text
hᵢ = 1 / ∏(1 − (ωᵢ/ωⱼ)²)     over j ≠ i
∫ q dν = Σ hᵢ [E(−ωᵢ²) Sᵢ + O(−ωᵢ²) ωᵢ Lᵢ].
```

Form the n-by-n matrices Aᵢⱼ = mᵢ₊ⱼ and Bᵢⱼ = mᵢ₊ⱼ₊₁ with indices starting at zero. They
integrate squares and rate times squares. Both must be positive semidefinite. Every polynomial of
zero squared norm in A must have zero norm in B as well. These conditions suffice for point readings.
Take polynomials of degree below n modulo the null space of A with inner product A. The form B defines
a nonnegative self-adjoint operator T there. On polynomials of degree below n−1 it acts as multiplication
by x. The spectral weights of the constant polynomial at the eigenvalues of T reproduce every required
moment, including the last one via B. Multiplying those weights by D restores a passive spectrum.

The minimum of ∫p² dν over polynomials of degree below n with p(0) = 1 gives the spring ceiling.
Exact elimination leaves the constant for last to find this polynomial. Removing a proposed spring
g changes only A₀₀, by −g. The remaining spectrum can use strictly positive rates exactly when the
new A and B are positive semidefinite with **equal** null spaces. A larger null space for B forces
the ceiling itself. If the spaces already coincide and the ceiling is positive, every nonnegative
value below it works, and the ceiling is excluded. A zero ceiling fixes the spring at zero.

For intervals, a polynomial chosen at the centre still gives a valid upper bound after maximizing the
linear expression for ∫p² dν over the actual reading endpoints. Failure at the centre cannot rule out
other points in the box. A realizable centre supplies an inner interval by shifting every storage reading
by the same amount, leaving loss fixed. For a central spring g and positive common room δ < g for storage
to fall and loss to rise, moving g to rate ωₘᵢₙ δ/g changes each reading by at most δ. The
`attainable` field records the resulting inner interval. Values between inner and outer bounds can
remain unresolved.

A single uncertain channel can be enough even when the common slack is zero. Suppose A is positive
definite at the centre and B has one null polynomial q. Take a reading with room to move and a nonzero
coefficient in ∫xq² dν. For q(iω) = u + iv, the storage and loss coefficients are −2ωhuv and
ωh(u²−v²). Choose the sign of the change to increase that integral. A small enough move keeps A
positive definite and makes B positive definite. To see this, split B into its positive subspace and
the direction q. For a step t in the chosen direction and signed change E per unit step, the new
entry on q is t E[q,q] > 0. Eliminating this entry changes the positive block by the form
`t (E[p,p] − E[p,q]²/E[q,q])`. It stays positive for sufficiently small t.

[The calculation](spring_bounds.py) uses Cauchy in each orthogonal basis to bound |p(iω)|² by a
multiple of the original positive form. It uses that bound to pick a power-of-two step, then forms
**both matrices again**. A reported `zero_spring_move` needs strictly positive pivots and a reading
inside the interval. Starting at all midpoints add `sign × 2^power_of_two_Pa` Pa to the named channel.
In the two-frequency example adding 512 Pa to storage at 10 rad/s works. The earlier explicit
two-rate example gives a separate check at slightly different storage values.

Conversely, a positive relaxing weight at any finite positive rate gives strictly increasing storage
and positive loss. If any measured loss is exactly zero, or storage cannot increase between two
frequencies, only a pure spring could work. Require zero in every loss interval and intersect **all**
storage intervals. Their intersection can have a positive lower limit. An empty intersection or a
required positive loss in this case means the readings contradict the model.

For bounded cost, exact elimination uses at most eight frequencies spaced by index, including the ends.
Every pair still contributes. If the selected point readings force a finite spectrum, the minimizing
polynomial vanishes at every positive rate. The complex modulus at z multiplied by p(−z) is then a
polynomial of degree below n. Interpolation of its real and imaginary parts at z = iω checks **every**
remaining reading before reporting an exact result. Otherwise a subset supplies only necessary bounds.
Use `--json` for the anchors, ranks, open endpoints and polynomial coefficients in ascending powers of x.

## How long can the coating hold a specified modulus?

Take a small, sudden strain step at the same temperature and hold the strain fixed. The response is
the **relaxation modulus**, stress divided by that strain. The [hold calculator](hold.py) accepts the
same CSV format as the frequency calculation. Its bounds apply to all compatible nonnegative generalized
Maxwell spectra, including relaxation times absent from the example grid.

```sh
python3 -IB docs/delivery/FW-82/hold.py docs/delivery/FW-82/x05-dma.csv \
  --seconds 10 4000 20000 --floor 1250000 --tau 1 10000
```

The [three synthetic readings](x05-dma.csv) allow a concrete comparison at a 0.001 tensile strain.
The floor of 1.25 MPa corresponds to 1,250 Pa of stress. Each row in the output asks whether the floor
holds **through** the requested time. With nonnegative weights the modulus can only stay level or fall.

| Hold | Conditional answer for these readings |
|---|---|
| 10 s | All compatible spectra meet the floor. A bound from 0.1 rad/s alone gives at least 1.320766 MPa. |
| 4,000 s | Two compatible examples give about 1.169 and 1.500 MPa. One fails and the other meets the floor. |
| 20,000 s | Two examples give about 0.631 and 1.500 MPa. The ambiguity persists. |

The lower bound clears the floor through at least 13.55 s. Its expiry says nothing about when the
material would actually cross. Try `--tau 1` alone. The two long holds now say **unresolved**.
A fit that agrees with the floor cannot exclude a missing slow mode. A grid without a fit leaves
the question open too. `--tau` chooses where to seek examples and never limits the outer bounds.

Use `--seconds` for up to eight positive durations, `--floor` for a nonnegative minimum modulus in Pa
and `--tau` for one to eight positive example times in seconds on angular sweeps. For Hz files supply
`--peaks-hz` with one to eight positive peak frequencies. Use `--temperature` to require an exact
match in K. The same strain amplitude is used for the step. For shear the modulus and stress are shear
quantities. A reciprocal time outside the measured angular-frequency band is flagged as extrapolation.
No temperature shift, creep inversion, tack or product acceptance is inferred.

For an unresolved hold, measure the relaxation modulus at that time under the same conditions.
When two fits give opposite answers, the reported half-error limit is half their minimum separation.
A measurement with smaller absolute error cannot agree with both. Other spectra could still straddle
the floor. The limit applies only to that pair. `--json` includes the exact intervals, frequencies
supporting the bounds, step stress, input SHA-256 and each fit's spring and weights in sorted time order.
Each duration may use a different pair. Each individual fit must match **every** CSV row.

### How long does the strip stay above 3 MPa?

Use the [33 °C strip](instrument-shear.csv) from the instrument example. The requested durations
are **seconds**, even though the grid lists the frequencies in Hz where each mode peaks.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/hold.py" "$D/instrument-shear.csv" --peaks-hz 1 --floor 3000000 \
  --seconds 0.01 0.1 0.2 1 --pair-bounds
```

| Duration | Bounds from single rows, MPa | Both rows together, MPa | 3 MPa floor |
|---:|---:|---:|---|
| 0.1 s | 2.189 to 4.096 | 3.133 to 3.134 | All meet |
| 0.2 s | 0.794 to 2.571 | 2.138 to 2.139 | All below |

The example spectrum gives 1 + 4 exp(−2πt) MPa. At 0.1% strain the corresponding stress at
0.1 s is about 3,134 Pa. The single-row guarantee in the output is a sufficient duration.
A stronger conclusion at a requested time can come from combining both readings.

For a peak p and test frequency f in Hz, use 2πpt for the decay exponent's magnitude and 2πft for
the scale of a measurement. The solver brackets 2πt on both sides. It evaluates the lower bound at
the longer duration and the upper at the shorter one, since every spectrum relaxes monotonically.
It checks the entire interval for 1/(2πt) against the measured band. The 0.01 s and 1 s queries
fall outside. Those two results are extrapolations. In JSON, `witness_peak_Hz` and
`witness_tau_bounds_s` follow the order of the example weights.

### Why an unlisted time cannot defeat the bound

Write `S` for storage, `L` for loss and `M(t)` for relaxation modulus. At one frequency `ω`, set `s = ωt`.
For a mode with time `τ` write `x = ωτ` and `y = t/τ`. Its unit response at time `t` is `exp(−y)`.
Subtracting storage and dividing by loss gives `(x + 1/x) exp(−y) − x`.

* This difference in loss units is at least `−s`, since `1 − exp(−y) ≤ y`.
* It is at most `(1 − s²)y exp(−y)/s`, since `exp(y) ≥ 1 + y²` for `y ≥ 0` by the first four
  Taylor terms. Also `1 + y² ≥ 2y`. Thus `max(0, 1 − s²)/(2s)` is an upper bound.

Multiply back by positive loss. The equilibrium spring has identical storage and relaxation modulus
and zero loss. Add or integrate the inequalities with nonnegative weights of finite total mass.
Every compatible spectrum therefore obeys the following interval at every supplied frequency.

```text
S_low − s L_high  ≤  M(t)  ≤  S_high + max(0, 1 − s²) L_high / (2s)
```

Intersect the intervals and the nonnegative half-line. A lower end at the floor suffices to pass.
An upper end strictly below the floor suffices to fail. Both require a compatible example to avoid
a conclusion on an empty set. Finite examples can establish **disagreement**. The solver maximizes
a lower estimate and minimizes an upper estimate with the same 1,500-pivot budget across all durations.
For the exponentials, alternating Taylor sums at `y/128` bracket the response for `0 ≤ y < 128`.
Seven outward-rounded squarings recover the requested time. For larger `y`, `0 ≤ exp(−y) ≤ 2⁻¹²⁸`.

### Can joint readings settle a hold without a preferred grid?

Add `--pair-bounds` to `hold.py` or `superpose.py --predict-hold`. This uses the fact that the **same**
nonnegative spectrum has to explain both storage and loss at every frequency. The output shows the
single-reading interval as well, so a change of decision is visible. For example, compare the X05
command above with the following one.

```sh
python3 -IB docs/delivery/FW-82/hold.py docs/delivery/FW-82/x05-dma.csv \
  --seconds 10 4000 20000 --floor 1250000 --tau 1 10000 --pair-bounds
```

At 10 s the readings at 0.1 and 1 rad/s together raise the lower end from 1.320766 MPa to over
1.37 MPa. The longer holds still have opposite feasible answers. The separate duration guarantee
uses only the single-reading bound. In JSON, `bound_frequencies_rad_s` gives the lower and upper
sources in order. Each source lists one or two frequencies. An empty list means nonnegativity.
A single-frequency field is null when a pair supplies the bound. The bounds never require a new
choice of relaxation times. A feasible example is still required.

When two rows share a frequency, the paired calculation intersects their storage intervals and
their loss intervals first. This lets one reading constrain storage and another constrain loss.
Only distinct frequencies form a pair. The single-reading comparison still uses each input row
separately.

#### Why the bounds hold

For a requested duration t, put z = t/τ and f = ω₁t, g = ω₂t with 0 < f < g. These are dimensionless.
Write S_f and L_f for the storage and loss at ω₁. A mode of weight dG in Pa contributes
f²/(z²+f²) dG to S_f and fz/(z²+f²) dG to L_f. A spring contributes its modulus only to storage.
Set Δ = g² − f² and D(z) = (z²+f²)(z²+g²). The nonnegative measure dμ = zΔ/D(z) dG has moments

```text
m₀ = ∫ dμ    = L_f/f − L_g/g
m₁ = ∫ z dμ  = S_g − S_f
m₂ = ∫ z² dμ = g L_g − f L_f
```

The step response satisfies Δ(M(t) − S_f) = ∫ h(z) dμ. The equilibrium spring cancels.
Using A = f²+g² and B = f²g² gives two equivalent forms for h.

```text
h(z) = [D(z) exp(−z) − f²(z²+g²)] / z
     = (z³+Az) exp(−z) − f²z − B ∫₀¹ exp(−zu) du
```

The second form extends to zero. Its second derivative is
`[6z − 6z² + z³ + A(z−2)] exp(−z) − B ∫₀¹ u² exp(−zu) du`.
On the nonnegative half-line it lies between **−27/8 − 2A − B/3** and **4 + A/16**.
Indeed, zᵏ exp(−z) peaks at k with value (k/e)ᵏ, e > 8/3, and (z−2) exp(−z) peaks at 3.

Take the tangent at any r > 0. Add half the lower or upper curvature bound times (z−r)².
Taylor's theorem brackets h for every rate. Integrating the quadratic uses just m₀, m₁ and m₂.
For exact single-mode readings, r = m₁/m₀ makes the integrated remainder zero, because the
readings force ∫ (z−r)² dμ = 0. For intervals we use the ratio of midpoint moments when both are
positive, or 1 otherwise. This choice affects tightness only. No midpoint is treated as data.

The integrated expressions are linear in the four readings at fixed exp(−r) and affine in that
exponential at fixed readings. Collect each reading's coefficient before taking the corresponding
interval endpoint. Repeat at both outward bounds for the exponential. Intersect the results from
every pair with the original envelope. This can still leave uncertainty even if all actual solutions
fall on the same side. The [controls](test_hold.py) include continuous relaxation rates, a pure
spring, off-grid modes and noisy measurements.

### What carries over to the full X05 frequency band?

The CSV rounds outwards to whole Pa at three frequencies from the plan's §26.6 X05 example.
It uses Model A, a 1.5 MPa spring plus a 2 MPa mode at 1 s, with relative storage error `10⁻⁵`
and absolute loss error 1,000 Pa. Temperature and strain are illustrative. The short-time bound
still applies when the constraints extend over 0.1 to 100 rad/s. The numerical fits above have only
been checked at the three rows.

For the full band there is a separate counterexample. Move 0.5 or 0.9 MPa of the spring to a 10,000 s
mode to form Models B and C. Throughout the band `x ≥ 1000` for this mode. Per Pa moved, storage
changes by `1/(1+x²)` and loss by `x/(1+x²)`. Both decrease there. Even the larger move changes
storage by under 1 Pa and loss by under 900 Pa. Both models therefore fit across the entire band.
At 4,000 s A and B exceed the floor while C gives about 1.203 MPa. At 20,000 s B gives about 1.068 MPa
while A still passes. The [tests](test_hold.py) check these cases against separate high-precision
calculations. These are synthetic comparisons. They establish no statistical coverage for a real coating.

## Which frequencies are worth measuring next?

Suppose the instrument offers 0.8 and 1.25 rad/s. Each new reading gives both moduli to within ±20,000 Pa.
How many such readings would bring the remaining **full width** of each range at 1 rad/s down to 50,000 Pa
or less, whatever the new values turn out to be?

```sh
head -n 3 docs/delivery/FW-82/synthetic-dma.csv |
  python3 -IB docs/delivery/FW-82/dma.py - --omega 1 --tau 0.1 1 10 \
    --resolution 50000 50000 --probe 0.8 20000 20000 --probe 1.25 20000 20000
```

| New frequencies in rad/s | Worst storage width in Pa | Worst loss width in Pa |
|---|---:|---:|
| None | 425,133.29 | 535,940.60 |
| 0.8 | 117,362.85 | 119,905.17 |
| 1.25 | 126,192.65 | 135,185.81 |
| Both | 41,782.18 | 49,152.38 |

Both are needed. Tighten the request to `--resolution 40000 40000` and even the pair can fall short.
If the instrument can instead measure directly at 1 rad/s, replace both offers with `--probe 1 20000 20000`.
That one reading suffices for the tighter request. The table rounds widths up. The comparisons use exact values.

Each `--probe` takes an in-band angular frequency and the absolute half-errors in storage and loss in Pa.
Offer one to four distinct frequencies. `--resolution` sets maximum full widths in the same order. Zero is
allowed for widths and errors. Use the same specimen and conditions throughout. Errors may vary freely
within each box. The result covers compatible readings, with no probability assigned to any one of them.

For each proposed set the solver fits two spectra to the original data. They can give the same new reading
exactly when their predictions differ by at most twice each half-error. The midpoint works for both.
Maximizing the difference at the query frequency gives the worst remaining width. Storage and loss can
have different worst cases. This procedure minimizes the number of offered readings. It says nothing
about instrument time or cost. Even a narrow interval can cross a pass threshold.

With `--json`, `resolution.choices_rad_s` gives all shortest choices. `minimum_count` is zero if the original
sweep suffices and null if all offers together can still leave too wide a range. For each channel in
`resolution.trials` inspect `lower`, `upper` and `common_readings` to see a pair that attains the width.
Those shared readings are examples of ambiguity. Never enter them as observations. After measuring, append
the actual intervals to the CSV and rerun the calculation. Check that the new data still fit the chosen grid.

## Use a sweep

Keep the CSV header and units. Give 2 to 32 readings at two or more distinct frequencies. Order does
not matter. Repeated readings constrain the same response. A file may contain up to 64 KiB of UTF-8.
Pass a path or use `-` to read standard input.

- Use one specimen and one state key. Include the preparation, exposure and recovery history in that identity.
  Keys start with a letter or digit and use up to 80 ASCII letters, digits, dots, underscores or hyphens.
- Use `tension` for E′ and E″ or `shear` for G′ and G″. The calculator performs no conversion between them.
- Both `dma.py` and `hold.py` require at least 100 K in every CSV row and in `--temperature`. Enter
  25 °C as 298.15 K in the angular profile or 25 in the Hz profile. Use the same strain amplitude
  and upper limit of the linear regime on every row in the units in the header. Establish this limit
  separately by an amplitude sweep.
- Supply fixed frequencies and positive loss with the units in the header. Use the [Hz template](#read-a-sweep-in-hz)
  for cycles per second. For the angular profile supply rad/s and both moduli in Pa.
  Each pair of columns gives inclusive lower and upper limits. Supply bounds that can hold simultaneously.
  Using a rectangular region can admit extra spectra if errors share a calibration.
- For a grid fit, give one to eight distinct positive times with `--tau` in seconds or peaks with `--peaks-hz` in Hz.
  Choose the grid before inspecting the result. Use `--unlisted-times` to ask about a single sweep
  without a grid. Numbers use unsigned decimal notation with up to 13 integer and 12 fractional digits.
- `--omega` selects one angular frequency in the observed band. Optional `--temperature` must match the sweep.
  `--target` takes the maximum storage and minimum loss in Pa, in that order. Omit it for the two ranges alone.

## Read the answer

For each mode write x = ωτ. Its weight in Pa contributes x²/(1 + x²) times that weight to storage and
x/(1 + x²) times it to loss. Add a nonnegative equilibrium spring to storage. These are the generalized Maxwell
equations in Appendix E.8. The same nonnegative weights apply to every row.
The [existing rational solver](../BD-554/melt_window.py) checks the maximizing and minimizing weights against
the original bounds and checks a matching set of inequality multipliers. To assess a pair of targets it adds
the storage ceiling and maximizes loss again. The storage and loss endpoints can come from different spectra.

With one listed time, every loss reading bounds the same modal weight W. The tightest upper and
lower readings give an interval for W. Every storage reading then bounds the spring by a line in W.
For each side the solver first tries the lines that can limit the requested combination of spring
and mode. It keeps the original row coefficients. A contradiction or an objective bound proved
on that subset still holds on the full set by assigning zero multipliers to the omitted rows.

Every example must pass **all** original inequalities. For a loss endpoint the spring may be adjusted
to fit the storage window because it contributes no loss. If a candidate still fails any check, the
solver retries on all rows with the remaining pivots. The [dense sweep test](test_superpose.py)
uses 48 readings and 64 shift combinations. It checks every retained combination in a single run.
The [clipping test](test_dma.py) shows why a reduced set of rows alone cannot certify a fitted example.

Add `--json` for the SHA-256 of the input bytes, rational values in strings and witnesses at each grid endpoint.
The weights correspond to the sorted times. A separate field gives the equilibrium spring. Check
`target.satisfying_spectra` for `none`, `some` or `all`. Equality at either limit counts as a pass.
If no spectrum meets the storage ceiling, `best_loss_under_ceiling` is null.

A completed calculation exits 0. `incompatible_on_grid` means no spectrum on this grid fits the readings.
Check the raw data, measurement limits and choice of times. Other relaxation times could fit. A refusal exits
2 with the reason and a next action. All solves, including follow-ups, share 1,500 pivots. On exhaustion the
calculator withholds the whole result.

Single-sweep conclusions are **Estimated**, conditional on the stated linear model and, where specified,
the time grid. There is no confidence level, temperature shift, fitted database card or admission. A material
can have a different response outside the band. A stiffness measurement alone cannot establish adhesion,
probe tack or service life. For a panel of withdrawal measurements use the [inspection calculation](INSPECTIONS.md).

## Can the same spectrum describe three temperatures?

The [cold](synthetic-dma-cool.csv) and [warm](synthetic-dma-warm.csv) files are synthetic checks on the
same 1 MPa spring and 9 MPa mode. They add exact readings at 283.2425 and 313.0575 K with deliberately
chosen frequency and modulus ratios. They make no claim about the temperature dependence of a real polymer.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/synthetic-dma-cool.csv" "$D/synthetic-dma.csv" \
  "$D/synthetic-dma-warm.csv" --reference 298.15 --vertical t --glass-events 1 --first-order none \
  --tau 0.1 1 10 --factors 0.5 1 2 --temperature 313.0575 --omega 2 --target 5775000 4725000
```

Only one of the nine combinations fits. Read the cold sweep at twice its recorded frequency, the middle
one unchanged and the warm one at half its frequency. At the warm **2 rad/s** point, storage is 5.775 MPa
and loss is 4.725 MPa. Both limits hold exactly. At the reference **1 rad/s** point the same spectrum
gives 5.5 and 4.5 MPa. Change `--vertical t` to `--vertical none` and the three sweeps no longer fit.
Try `--first-order 300:301` to see why even a narrow transition *between* the sweeps matters.

1. Supply one CSV per temperature, with the single-sweep format above. Use `-` once to read stdin.
   Measure one specimen in one state, mode, strain and linear range. Declare the number of glass events
   and any melting, crystallization or other first-order bands in K. Two glass events or a band touching
   the closed temperature window prevent a shared fit. Use `none` only after checking for transitions.
2. Choose a measured reference. Divide both moduli by the vertical factor `b_T`. For `rho_t` use
   `--density` in kg/m³ **in file order**. The factor is ρT/(ρᵣTᵣ). Use `t` for T/Tᵣ if density
   changes are assumed negligible. Use `none` for a factor of one. These factors are treated as fixed.
3. Before frequency shifting, the program compares loss against storage (Cole–Cole) and phase against
   magnitude (van Gurp–Palmen) on the corrected readings. In the latter diagram squared magnitude and
   loss/(storage + loss) preserve the order of the two axes. An interval containing the origin cannot
   supply a phase. Against the reference, each diagram needs two matching pairs at distinct frequencies
   and disjoint horizontal intervals on each curve. Every point touching the other curve horizontally
   must match at least one ordinate there. No slack is added to the simultaneous measurement bounds.
   This test can reject sparsely sampled sweeps. Passing it alone cannot establish superposition.
4. For each choice of factors `a_T`, multiply every frequency by its factor and fit **one** nonnegative
   spectrum with the stated reference times to all readings. The reference factor is always one. Each
   other sweep may use any listed factor. Coincident frequencies must satisfy every corresponding bound.
   The query uses its own shifted frequency and restores the original modulus units by multiplying by
   `b_T`. The temperature must be recorded. The reduced frequency must lie in a covered sweep band for
   **every** viable shift. A gap between bands stays a gap.

Add `--json` for the raw SHA-256 of each sweep, sorted isotherms, every compatible vector of shifts in
that order, reduced bands, intersected master readings and endpoint spectra. The weights are in the
reference frame. The reported moduli and both target limits are at the query temperature, which defaults
to the reference. The outer ranges span *all* alternatives. Use `target.satisfying_spectra` for a joint
decision. Individual endpoints and shifts from different alternatives need not coexist.

Use three to six isotherms, at most 48 rows in total, up to eight times and at most 64 combinations of
shift factors. The 1,500-pivot allowance covers all combinations together. A refusal gives no partial fit.
Retain the original files for individual analysis with [dma.py](dma.py). A fit is **Estimated** on the
declared grids. Interpolation requires the separate assumptions and request below. No material card or
tack verdict is issued.

### Which temperature laws still fit?

Choose an absolute tolerance on log₁₀ of the shift and a minimum distance from the WLF pole *before*
fitting. The two numbers in `--laws 0.001 5` mean **0.001 decade** and **5 K**. They illustrate sensitivity.
They do not estimate experimental uncertainty.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/synthetic-dma-cool.csv" "$D/synthetic-dma.csv" \
  "$D/synthetic-dma-warm.csv" --reference 298.15 --vertical t --glass-events 1 --first-order none \
  --tau 0.1 1 10 --factors 0.5 1 2 --omega 1 --laws 0.001 5
```

The synthetic shifts 2, 1 and 0.5 miss the best Arrhenius line by about 0.01505 decade at worst.
A Williams–Landel–Ferry (WLF) curve fits at 0.001 decade, although it needs C₂ of at least about
4,488 K with **no finite upper bound**. The shifts are nearly linear on this temperature scale.
They do not identify a unique law. At a hypothetical 0.02 decade both laws fit.

Each `alternatives[].laws` in `--json` reports the following checks. A failed check leaves the
original shift vector, modulus intervals and target decision intact.

* **Arrhenius** uses log₁₀ a = k(1/T − 1/Tᵣ), k positive in K. The curvature check asks whether even
  a slope of either sign misses the tolerance. At a proposed error each temperature constrains the
  slope to an interval. The smallest error at which every lower end is below or equal to every upper
  end is `minimum_log10_error`. A wrong direction alone can reject positive k without curvature.
  The separate `constant` check asks whether all factors can equal one.
* **WLF** uses log₁₀ a = −C₁d/(C₂ + d), d = T − Tᵣ, C₁ positive and C₂ in K. For a given C₂ each
  reading bounds C₁ by two straight lines in C₂. Intersecting every lower with every upper constraint
  gives the allowed C₂ interval. The coldest sweep must be at least the declared distance above
  Tᵣ − C₂. Equality is allowed. Moving the reference preserves that pole and the product C₁C₂.
  The example includes both endpoint reference changes. Setting C₂ = Tᵣ gives the Arrhenius form
  with k = C₁Tᵣ. A simultaneous fit cannot distinguish two mechanisms.

An `inner` interval certifies choices despite log rounding. An `outer` interval encloses all possible
choices. A null interval is empty. A null upper endpoint is unbounded. A lower endpoint of zero for
k or C₁ is open. C₁ bounds belong to the **particular C₂** printed with the example. Powers of ten
use exact logs. Other logs use adjacent 48-digit decimal bounds with rational calculations thereafter.
`unresolved` means the inner and outer checks disagree. Examples reproduce the recorded shifts to
the stated log tolerance. They carry no license to predict lifetime or cross a phase transition.

### What should a new isotherm show?

A temperature law can constrain a reading even when its coefficients remain uncertain. Use the same
synthetic sweeps with a new temperature halfway between the reference and the warm sweep. The first
frequency in the command is the original reference question. The two values after `--predict` give
the **new** temperature in K and angular frequency in rad/s.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/synthetic-dma-cool.csv" "$D/synthetic-dma.csv" \
  "$D/synthetic-dma-warm.csv" --reference 298.15 --vertical t --glass-events 1 --first-order none \
  --tau 0.1 1 10 --factors 0.5 1 2 --omega 1 --laws 0.001 5 --predict 305.60375 1.41421356
```

| At 305.60375 K | Lower bound (Pa) | Upper bound (Pa) |
|---|---:|---:|
| Storage | 5,621,569.04 | 5,653,430.94 |
| Loss | 4,612,472.48 | 4,612,500.00 |

These are outward-rounded **Estimated** bounds under the assumed temperature laws, the common Maxwell
grid and the vertical correction. A real test would require independent confirmation that these
assumptions and the same error allowance apply at the new temperature. Compare both moduli on a
new sweep of the same specimen. A discrepancy can challenge the model or the measurements.

* Use `--laws` and a new temperature strictly inside the window. With `--vertical rho_t`, also give
  `--predict-density` in kg/m³ for this temperature. Densities are treated as fixed.
* Every compatible shift vector must have a usable law. The calculation keeps all compatible laws,
  including no shift when possible. It allows the full stated log error in **both directions** at
  the new temperature. A gap in the reduced frequency coverage, an unexplained vector or an unresolved
  law comparison withholds the prediction. On such a refusal the command exits 2 and `--json` keeps the
  original fit alongside `prediction.code`. On budget exhaustion the whole calculation refuses.
* To bound WLF, follow the upper and lower lines for C₁ as C₂ varies. Between successive intersections,
  dividing a line by C₂ + d is monotone or constant. Check each corner and, when needed, the limit at
  infinite C₂. Each Arrhenius endpoint follows directly from the slope interval. Exponentiate outwards
  and check each resulting frequency interval against the union of the measured bands.
* Storage increases with frequency for nonnegative weights. Each loss term can peak between the
  endpoints, at ωτ = 1. Bound each term first, then optimize those bounds over all feasible spectra.
  This may overstate the loss range when different modes peak at different frequencies. The prediction
  makes no joint target decision. `--target` still applies only to the original recorded question.

The [independent controls](test_dma_prediction.py) also withhold 312 K from a synthetic 285/300/320 K
example. With T/Tᵣ scaling, the forecast at 100 rad/s and the fourth sweep agree at 5.72 MPa storage
and 4.68 MPa loss. At 201 rad/s the prediction falls outside the supported band and refuses.

### Will a coating still carry the load at the end of a hold?

Use `--predict-hold` instead of `--predict` to supply the hold temperature in K, the duration in
seconds and a hypothetical **modulus** floor in Pa. Use `hold.py` for a recorded isotherm.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/synthetic-dma-cool.csv" "$D/synthetic-dma.csv" \
  "$D/synthetic-dma-warm.csv" --reference 298.15 --vertical t --glass-events 1 --first-order none \
  --tau 0.1 1 10 --factors 0.5 1 2 --omega 1 --laws 0.001 5 --predict-hold 305.60375 0.7071 4400000
```

Apply an ideal step at the same small strain as the synthetic sweeps (0.001), then keep strain and
temperature fixed. The example asks for 4.4 MPa through 0.7071 s, equivalent to 4,400 Pa of stress.

| Allowed relaxation times at the reference | Estimated modulus at the end (Pa) | Estimated stress (Pa) | 4.4 MPa floor |
|---|---:|---:|---|
| 0.1, 1 and 10 s | 4,406,999.03 to 4,430,441.75 | 4,406.99 to 4,430.45 | All meet |
| Any positive times | 1,018,634.33 to 5,653,475.28 | 1,018.63 to 5,653.48 | Unresolved |

A horizontal shift multiplies every relaxation time by a_T. Evaluate **b_T Eᵣ(t/a_T)**, with the same
vertical factor as for the frequency prediction. In each surviving shift vector, require coverage of
a_T/t for the full range of every applicable law on the angular frequency axis. On a cyclic master use
a_T/(2πt) Hz. These frequencies check support for a step. The step itself is held constant.
Use `--predict-density` with `rho_t`.

To ask only about the step, omit `--omega`. Try the same strip at **40.5 °C** (313.65 K).

```sh
D=docs/delivery/FW-82
python3 -IB "$D/superpose.py" "$D/instrument-shear-cool.csv" "$D/instrument-shear.csv" \
  "$D/instrument-shear-warm.csv" --reference 306.15 --vertical none --glass-events 1 --first-order none \
  --peaks-hz 0.1 1 10 --factors 0.5 1 2 --laws 0.001 5 --predict-hold 313.65 0.1 3000000 --pair-bounds
```

At 0.1 s the paired bound at 33 °C cleared 3 MPa. Here it gives 2,639,913.39 to 2,650,010.28 Pa,
entirely below the floor. Each fit's `reduced_seconds` gives t/a_T in physical seconds. Its
`bound_frequencies_Hz` identifies the reduced frequencies supporting the two bounds. With a
0.01 s hold, the required band extends outside these sweeps and the forecast refuses.

Each nonnegative Maxwell term decreases with elapsed time. The latest reduced time therefore gives
a lower bound and the earliest gives an upper bound. For `grid`, bound the exponentials outwards and
optimize over feasible weights on the declared times with the same pivot budget as the original fit.
For `arbitrary_times`, apply the single-reading inequalities from `hold.py` to every master row.
**Both** comparisons condition on the shifts that survived the grid fit and the stated discrepancy.
Changing the time grid can admit other shifts. An unresolved bound need not imply opposite fits.

Take the outer range over all surviving alternatives. A lower bound equal to the floor suffices
throughout the hold. An upper bound strictly below it means all fits fall short at the end.
The decisions use exact bounds before display rounding. `--target` still concerns only the original
frequency question. Test the forecast with an independent isothermal step. It cannot establish tack,
aging or performance under a changing temperature.

Try the same command with `--pair-bounds` appended. The three shifted sweeps jointly require
the same exact responses at 0.5, 1 and 2 rad/s on the master curve. Using the
[paired bounds](#can-joint-readings-settle-a-hold-without-a-preferred-grid), even the unlisted
modes now give 4,406,999.03 to 4,430,441.75 Pa at display precision. That clears the example floor
conditional on the retained shifts, the temperature law assumptions and the same vertical correction.
The interval width here comes from the range of shifts at the new temperature. In `--json`, each
alternative reports its supporting frequencies in reference units and the unpaired range in Pa
at the new temperature. The supporting pair can differ between the two ends.

The [offline research suite](../../../planning/tools/check_research_suite.py) runs the inspection, frequency,
hold and superposition tests by default. To check just these calculators, run
`python3 -IB -Werror -m unittest discover -s docs/delivery/FW-82 -p 'test_*.py'` from the repository root.
