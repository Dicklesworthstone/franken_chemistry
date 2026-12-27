# Is the coating near its glass transition at the use temperature?

Start with two measurements on matched material. The second heating of a heat–cool–heat scan places the
calorimetric glass transition. An isothermal shear sweep places the storage modulus at 1 Hz. A coating can fall
inside both trial windows and still be sticky. Only a separate probe test after the intended exposure addresses
tack.

Run from this directory with Python 3.11 or later. All the example measurements are synthetic.

```sh
python3 -IB soft_feel.py glass-step.toml
python3 -IB soft_feel.py glass-step.toml --sweep instrument-shear.csv \
    --window-k 284 286 --storage-mpa 2.9 3.1 --margin-k 20
```

| Question | Result on these traces |
| --- | --- |
| Is the second-heating midpoint between 284 and 286 K? | Unresolved. The possible range is 8519/30 to 8581/30 K, slightly wider at both ends. |
| Is G′ between 2.9 and 3.1 MPa? | Inside at 33 °C. The 0.5 and 2 Hz observations constrain a passive interpolation to 3 MPa at 1 Hz. |
| Does the use temperature exceed the midpoint by **more** than 20 K? | Yes for every allowed trace. With a 20.15 K margin the answer is unresolved. |

Widen only the trial midpoint window to 283–287 K and both screens fall inside. The temperature margin is
a separate check. It cannot establish the existence of a rubber plateau. The two windows include their
endpoints. A disjoint interval is outside. A partial overlap is unresolved. The comparison uses exact
fractions. In the display, square brackets include the endpoint. A parenthesis marks a bound rounded
outward, so the reading cannot equal the displayed endpoint. These are trial limits chosen by the
caller. The product verdict stays **Indeterminate**.

## Can a soft coating also resist sticking?

Measure a separate pull-off. The amount of work needed to detach a probe can change even when the two
bulk readings stay the same. To add a withdrawal from a fresh site on a matched film, run

```sh
python3 -IB soft_feel.py glass-step.toml --sweep instrument-shear.csv \
    --window-k 283 287 --storage-mpa 2.9 3.1 --probe dry-strip.tack --work-max 20
```

The synthetic film meets both bulk windows. Its probe work spans **23.625 to 28.875 J/m²**, entirely
above the example maximum of 20 J/m². The peak stress spans 27 to 33 kPa. You can check these
quantities independently with `fchem tack trace dry-strip.tack --json` on a built CLI.

In [the pull](dry-strip.tack) the force starts at −1 N and reaches 3 N after 1 mm of withdrawal.
The first 0.25 mm unloads the initial compression. Only the tensile part of the straight segment
contributes work. Returning to zero over another millimetre gives two triangles with total area
`3 × (0.75 + 1) / 2 = 2.625` mJ. Dividing by the original 100 mm² gives **26.25 J/m²** before
allowing for the force gain of 0.9 to 1.1.

For a second example, try `--work-max 26.25`. The outcome now depends on calibration. A gain of 1
is just inside, any higher gain falls outside. The output gives this dividing value if the comparison
is unresolved. Repeat with a better force calibration. Omit `--work-max` to see the ranges alone.

In the opposite direction, change only the middle force to 1 N in a copy of this synthetic pull.
Work falls to 7.5 J/m² before calibration. That same low-work pull could accompany a stiff film with
a glass transition above the use temperature. Keep the two checks separate. A low pull-off work alone
cannot establish soft feel.

### Match the film to the strip

* Fill the optional `[probe]` table of [glass-step.toml](glass-step.toml). Record the basis for matching
  the pan, free strip and supported film, their conditioning and the named checkpoint. Use distinct
  specimens and a fresh site on the film. The scan and shear state and origin must agree with that
  declaration. The probe and shear measurement must use the same temperature and film thickness.
  These declarations cannot authenticate a common history.
* Use the [withdrawal format](../../../annex/fchem-durability/examples/README.md) with the planned
  specimen, exposure protocol, checkpoint, probe site and trace source. For `synthetic` give
  `origin=synthetic-control`. For `instrument` give `origin=declared-measurement`. Keep the actual
  substrate, surface condition, probe, dwell, pressure, rate and humidity with the observation.
* Supply 2 to 4,096 samples of increasing separation in metres and force in newtons. Tension is
  positive. Start and end at or below the **lowest supported force zero**. Use the
  [inspection reader's sign and unit checks](INSPECTIONS.md#check-the-force-sign). If no tensile
  force was recorded, verify the sign and baseline before interpreting a zero.
* Record the calibration source and four ordered intervals. The residual force zero in newtons must
  include 0. Both gains must be positive and contain 1. The supported original area in m² must be
  positive and contain the indicated area. The [paired reader](PAIRED_TACK.md) checks calibrated
  loads and travel too. For example, a peak above 10 MPa anywhere in the range requires a check of
  the units, force zero, gain and punch area.
* The calculation assumes straight segments between recorded points and allows every combination
  of the four settings. Include noise, sampling limits and shared errors in the experimental design.

### Does the calibration change the comparison?

Repeat the same dry-strip calculation with [alternative calibration bounds](dry-strip-bounds.tack).
The sample positions and forces are identical. This is a sensitivity check on one synthetic withdrawal.

```sh
python3 -IB soft_feel.py glass-step.toml --sweep instrument-shear.csv \
    --window-k 283 287 --storage-mpa 2.9 3.1 --probe dry-strip-bounds.tack --work-max 20
```

| Setting | Minimum work | Maximum work |
| --- | ---: | ---: |
| Force zero (N) | 1 | 0 |
| Force gain | 0.9 | 1.1 |
| Travel gain | 0.8 | 1.2 |
| Original area (mm²) | 110 | 90 |
| Work per area (J/m²) | 84/11 | 38.5 |
| Peak stress (Pa) | 180000/11 | 110000/3 |

Raising the force zero clips more of each segment. At 1 N the two tensile triangles have height
2 N and bases 1/2 and 2/3 mm. Together they give 7/6 mJ before the gains. The smallest gains and
largest area then give (7/6) × 0.9 × 0.8 × 1000/110 = 84/11 J/m². The same settings minimize
peak stress, which is independent of travel. Opposite settings maximize both.

The two bulk trials still fall inside their windows. The work comparison is now **unresolved**.
One force gain alone cannot decide it. In the JSON, `minimum_settings` and `maximum_settings` give
the simultaneous corrections in SI units when more than force gain can vary. The nominal
`positive_tension` flag uses the indicated zero. Check the peak range to see whether tension is
present at every calibration. Repeat the controls that leave the work limit in doubt.

The optional check covers one PROT-TACK-01 withdrawal for TASK-J-B-02-01 after the declared
exposure. It cannot predict skin perception, unobserved changes between visits, service life or
a population rate. For two scheduled visits see [the inspection example](INSPECTIONS.md).

## Use a scan

Copy the layout of [glass-step.toml](glass-step.toml). Supply a regular file or use `-` for standard input.
Report numbers as quoted decimals with at most 13 integer and 12 fractional digits. Keep input files to
64 KiB each. Preserve the source record outside this repository.

* Give the specimen and state identifiers, a source description, `synthetic` or `instrument` origin, specimen
  mass in mg, thermal history and positive magnitudes of the prior cooling and current heating rates in K/min.
  Select one isolated event on the **second heating**. Record the direction of endothermic power. An onset,
  a DMA peak and two glass transitions do not define this observable.
* Select a segment with the first two observations on the glassy baseline and the last two on the other
  baseline. Give 4 to 512 rows of elapsed seconds, lower signed mW, upper signed mW. Begin at zero seconds
  and increase strictly. The power intervals must hold simultaneously. Adjacent observations are joined by
  straight lines. The routine cannot discover an undeclared overlapping event or choose the anchors for you.
* Supply the indicated temperature at time zero and a single additive calibration interval in K. The programmed
  temperature is `start_K + heating_rate_K_min × seconds / 60`. The same offset applies to every temperature.
  Variable lag, rate uncertainty and independent temperature errors require another model. A common positive
  gain and an additive linear drift of power cancel from this midpoint. Mass remains part of its identity.

[The calculation](glass_step.py) extrapolates both lines through the step. The midpoint is where twice the
observed power equals the sum of those lines. Within the two inner anchors the lines must remain ordered.
Every allowed trace must cross once. The check rejects a repeated contact or flat segment even when it
occurs only **inside** an uncertainty interval.

For example, take unit time steps with powers `[x, 0, 3/8, 1/8, 1, 1]`. Each of `x = 0` and `x = 1` gives
one crossing. At `x = 5/16` there are three. On each adjacent pair the code checks whether a common set of
powers can put the first point at or above the half-step and the next at or below it. For accepted traces,
the earliest and latest crossings use the envelopes of the linear residual. When a baseline anchor also
contributes to the interpolated power, both terms use the same reading. The JSON includes actual power
vectors in the input sign convention that realize both extremes.

## Pair a strip and check the answer

Use the [instrument export layout](DMA.md) with shear, Hz, °C, strain in percent, MPa and dimensions in mm.
The `[dma]` table names the strip, its support, the basis for matching its conditioning, the same state and
origin and one temperature from 32 to 37 °C. A match is a caller declaration. No thermal shift, specimen
pooling, tension conversion or inference across the entire temperature range is made.

A direct shear reading at 1 Hz suffices on its own, with the header and all the same columns. It takes
precedence in a longer sweep. Repeats must overlap in both storage and loss. With no 1 Hz row,
1 Hz must lie between recorded frequencies and at least one common passive relaxation spectrum must fit.
The [sweep solver](dma.py) then bounds the result over nonnegative Maxwell modes without choosing a time grid.
Those are outer bounds. If they straddle a limit, measure directly at 1 Hz on the same strip.

Include `--json` to capture exact ranges, method axes, input SHA-256 digests and endpoint witnesses.
Repeat the same command with `--replay REPORT.json` to recompute and compare the entire saved answer.
Only one input can come from standard input. A replay checks consistency with these inputs. It cannot
authenticate the instrument, establish the uncertainty budget or supply scientific admission.

The scope is TASK-J-B-03-01, PROT-DSC-01 and PROT-DMA-01 in §§36.3 and 39.7 of
[the plan](../../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md). Results are conditional estimates.
No observations or estimates are written into the measured corpus.
