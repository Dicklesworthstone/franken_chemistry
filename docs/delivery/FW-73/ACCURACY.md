# How accurate does a melting point need to be?

FW-73.01. These are model results (Estimated) under assumed conditions. They set a research target. They do not
qualify a material.

## Answer

For a 30-minute contact, a change of **0.60 K** or **11 J/g** can reverse the ranking in this study. An even smaller
change can do so for a closer pair. The tolerable error depends on where both candidates sit relative to a tie.

Open the [interactive chart](decision.html) locally in a browser. Choose **±0.20 K alone**, **±2 J/g alone**,
then **Both errors**. The rival leads in each of the first two cases. In the third the uncertainty crosses the
tie. Choose **90% recharge** to try the overnight question. The chart runs offline and uses the same
[refined grid](../FW-77/touch_grid.json) as the calculator and `fchem decide touch`.

**Near the melting peak** shows why the grid matters. At 23.50 ±0.10 °C and 88 ±1 J/g, the old 1 K spacing
gave the reference a lead of 0.252–0.706 kJ/m². Direct calculations at three temperatures and three fusion
heats instead put the rival ahead by 0.318–0.823 kJ/m². With twice the cells and half the time step the
lead was 0.315–0.819 kJ/m². The refined calculator gives **+0.225 to +0.919 kJ/m²** after allowing for
numerical error. This corrects a model comparison. Actual contact heat still needs measurement.

**Uncertain reference** keeps that rival fixed. Allow the reference to vary by ±0.30 K and ±5 J/g.
The rival leads by 0.462 kJ/m² at the center, but the difference spans −0.620 to +1.529 kJ/m². Open
**Which measurement would help?** Even measuring either property perfectly leaves the choice open with
the other error unchanged. Reduce the reference melting point error to ±0.25 K. Now **Try** a fusion
heat error of ±0.3 J/g to restore the rival's lead. At ±0.4 J/g the ranking remains open. **Restore** puts
the original range back. The centers stay fixed. An actual measurement could land elsewhere in the range.

**Uncertain freezing** starts at 27.10 °C and 100 J/g with 4 K of supercooling. A ±0.10 K error in
supercooling gives 91.08% at the center and 86.99–95.16% with the numerical allowance. The 90% target lies
inside that interval. The violet band includes numerical uncertainty as well as any reference or supercooling
errors. Amber dashes show the candidate's own errors. Hatching marks unsupported ranges. The dark curve
uses the center values.

The table locates the ties. The reference melts at 25.69 °C with a fusion heat of 103.4 J/g of PCM. Each positive
offset in the first two rows is relative to that reference, on the higher-melting branch. The rival absorbs more heat
on the higher-fusion-heat side of the boundary.

| Decision | Melting point at the boundary | Fusion heat at the boundary |
|---|---|---|
| More heat in **30 minutes** | About +0.8, +1.8 or +3.0 K at +10, +25 or +50 J/g respectively | About +12, +28 or +50 J/g at +1, +2 or +3 K respectively |
| More heat in the **first minute** | About +0.5, +1.1 or +1.9 K at +10, +25 or +50 J/g | About +21, +57 or +130 J/g at +1, +2 or +3 K |
| More heat in **8 hours** | From 24 through 32 °C the rounded table is flat at fixed fusion heat | Equal fusion heats tie in that interval |
| At least **90% recharge** overnight | At 103.4 J/g, freezing must center about 1.1 K above room temperature | At 100 and 150 J/g, the required temperature differences are 1.07 and 1.12 K |

At 103.4 J/g, 80% and 95% recharge require about 0.8 and 1.2 K above room temperature. Include supercooling by
subtracting it from the melting point when the layer starts fully liquid at 34 °C.

### How much can a prediction move?

Hold the other inputs fixed. Move from the **candidate** towards the nearest tie or recharge boundary in either
direction. The shorter distance locates the nominal crossing or the edge of the studied range. Numerical
uncertainty can leave the choice open sooner. A center value exactly at the recharge target counts as
`meets` for this nominal calculation. Settling the requirement needs a positive margin over the full range.

* At 26.19 °C and 113.4 J/g, the rival leads after 30 minutes. On the interpolated grid it loses that lead around
  26.51 °C at fixed fusion heat, or around 109.26 J/g at fixed temperature. That leaves about **0.32 K** or
  **4.14 J/g** to the nominal tie.
* In the slab solver, moving from 26.19 to 26.79 °C at 113.4 J/g takes the rival from 0.46 kJ/m² ahead to 0.40
  behind. At 26.69 °C, increasing fusion heat from 110.8 to 121.8 J/g takes it from 0.53 behind to 0.62 ahead.
  Doubling the cells and halving the time steps preserves both reversals.
* At 23.10 °C and zero supercooling, the solver predicts **91.1%** recharge at 100 J/g and **89.3%** at 150 J/g.
  A small shift in the boundary matters this close to it.

Try the [decision calculator](decision.py) from the repository root. The two errors are absolute half-widths in
kelvin and J/g. In the first example the calculated difference spans −0.136805 to +1.060156 kJ/m².
The chart rounds this range outwards to −0.137 and +1.061 kJ/m². The ranking is unresolved.

```sh
python3 -IB docs/delivery/FW-73/decision.py contact 26.19 113.4 --errors 0.2 2
python3 -IB docs/delivery/FW-73/decision.py contact 23.50 88 --errors 0.1 1
python3 -IB docs/delivery/FW-73/decision.py contact 26.19 113.4 --reference-errors 0.3 5
python3 -IB docs/delivery/FW-73/decision.py contact 26.19 113.4 --seconds 60 --reference-errors 0.3 5
python3 -IB docs/delivery/FW-73/decision.py recharge 27.10 100 --supercooling 4 --supercooling-error 0.1 --threshold 0.9
```

`nominal` and `one_axis_limits` describe interpolation with the reference and other inputs fixed.
**Use `verdict` and `box` for the decision.** The box covers every combination of the stated errors, including any on the
reference. It splits the range at each grid line and checks all resulting corners,
since a bilinear interpolation is bounded by its four corner values in each cell. Testing only the outer corners
can miss the peak. A tie gives no preference. If the decision varies, measure contact heat or freezing and
recharge on the actual layer before choosing.

For example, `recharge 23.06352 62` gives 90.3% at the center. With the numerical allowance the model
range is exactly 90.0–90.6%. It touches the 90% target, so the verdict is `Indeterminate` under §22.3.
The calculator uses `exact_difference` before rounding its displayed limits. The extra decimals here
exercise a boundary of the calculation and say nothing about attainable laboratory precision.

The [table generator](../FW-77/touch_grid.py) places knots where the ends of the 2.63 K melting range
cross room or skin temperature, at 20.685, 23.315, 32.685 and 35.315 °C. Temperature steps are at most
0.1 K during contact and 0.05 K during recharge. The fusion heat step is 12.5 J/g. Against finer solver
runs at cell centers and seeded points, the largest observed differences rounded up were 0.026, 0.048 and
0.061 kJ/m² for the three dwells (4,520 comparisons each) and 0.003 for recharge (3,592 comparisons).
The contact interval adds that allowance at both ends for **each** foam. Recharge needs one allowance.
The chart limits displayed recharge to 0–100% and flags that limit. The JSON preserves the full difference
interval. These sampled discrepancies give no guarantee between checks and do not measure model error.

### Which melting points work for both tests?

Suppose a 25 mm foam has a core fusion heat of 113.4 J/g. Can it take up more heat than the 25.69 °C,
103.4 J/g reference in 30 minutes **and** recover over 90% of its latent capacity overnight?
[Find the intervals](both.py) for a 4 K freezing shift, then allow a second possibility of 2 K.

```sh
python3 -IB docs/delivery/FW-73/both.py 26 27.5 --pair 113.4 4 --threshold 0.9
python3 -IB docs/delivery/FW-73/both.py 26 27.5 --pair 113.4 4 --pair 113.4 2 --threshold 0.9 --json
```

**No melting midpoint in that range clears both tests at 4 K.** Even using the favorable ends of the numerical
allowances, contact fails above about 26.58 °C while recovery fails below about 27.07 °C. The two successes
belong to different materials. At 2 K the same chart clears both tests from 26 °C to just below 26.447 °C.
If either shift is plausible, the answer at 26.19 °C stays open. Measure melting, fusion heat and freezing on
the same lot before choosing, then test the layer under the intended load.

Each `--pair` keeps fusion heat (J/g) and freezing shift (K) together. Each applies over the entire range.
Use equal endpoints to check one midpoint. The calculation splits both curves at their knots and at every
zero of either edge of a margin. At fixed fusion heat the chart is linear between knots. Square brackets
include an endpoint and parentheses exclude it. A tie leaves the answer open unless the other test fails.
The JSON gives exact chart ratios. Printed decimals and the illustrative targets of 80%, 90% or 95% do
not establish a product requirement. Use `--seconds 60` or `--seconds 28800` to change the contact time.
Use `--reference-errors 0.3 5` to allow the reference errors above.

These are **separate trials**. Contact starts at 22 °C. The eight hours at 22 °C start with a fully melted
foam at 34 °C. To simulate a second contact after an intervening rest, [carry the temperature and
melt profile forward](repeat.py) instead.

```sh
python3 -IB docs/delivery/FW-73/repeat.py 26.19 113.4 --shifts 2 2 --shifts 4 2
```

Here each `--shifts` gives the rival and reference freezing shifts in K. Both commands return model
estimates. The numerical checks cannot say whether a manufactured foam will behave this way.

### Can we tell who leads on reuse before the next contact?

In the two-contact example above the rival takes up about 60.34 kJ/m² on first use under **either**
freezing assumption. During the eight-hour rest it gives back about 60.34 kJ/m² at a 2 K shift but only
45.80 kJ/m² at 4 K. The reference gives back about 59.88 kJ/m². These are simulated total heats at the
front of the layer. A short rest can remove heat while some of the PCM inside continues melting.

A fixed zero error of 1 W/m² contributes 28,800 J/m² over eight hours. That can hide the difference
between the two rival totals. Compare the foams with the **same** meter. When the duration is equal,
subtracting the signals cancels that zero. Try the following synthetic readings.

```sh
D=docs/delivery/FW-73
python3 -IB "$D/repeat.py" 26.19 113.4 --shifts 2 2 --shifts 4 2 \
  --meter 0.995 1.005 -1 1 100 --first-j-m2 60340 59880
python3 -IB "$D/repeat.py" 26.19 113.4 --shifts 2 2 --shifts 4 2 \
  --meter 0.995 1.005 -1 1 100 --first-j-m2 60340 59880 --rest-j-m2 -52800 -
```

The first command asks what to measure. The second supplies the rival reading and leaves the reference
open. Enter **signed indicated totals in J/m²**, positive into the foam, rival then reference. Each
total covers its whole stage and starts at zero on entry to that stage. Use the same specimens and
meter through both stages. Match the loading, face and temperature boundaries specified for each stage.
A dash leaves a reading unknown. The rest lasts eight hours at 22 °C unless changed with `--rest-minutes`.

| Rest readings to try after the same first use (J/m²) | Compatible shifts in K (rival, reference) | Predicted leader at 30 minutes on reuse |
|---|---|---|
| `-52800 -` | (2, 2) and (4, 2) | unresolved |
| `-60340 -59880` | (2, 2) | rival |
| `-45800 -59880` | (4, 2) | reference |
| `-52800 -60000` | neither | no fit |

With −52,800 J/m² on the rival, the reference must read roughly −52.63 to −52.12 kJ/m² for one case
or −67.21 to −66.65 kJ/m² for the other. Although −60,000 J/m² fits either case on its own, the two
readings in the last row cannot share one calibration. Check the signs, meter and boundary conditions.
Changing `--meter` to `0.995 1.005 -0.1 0.1 100` before taking rest readings makes the rival alone
sufficient to distinguish the two cases. A real experiment must justify its calibration independently.

The five `--meter` values are the lower and upper gain, lower and upper unloaded zero in W/m², and
the maximum absolute indication error in J/m² for each foam and stage. For computed front heat `Q`,
gain `g`, zero `z` and duration `t`, the indication is `Q/g + t z + e`. Each `e` can vary independently.
Intersect the meter bounds for every supplied value in coordinates `(1/g, z)`. At each remaining vertex,
the unread rest indications form a rectangle. Their convex hull gives the possible pairs. The
[shared polygon calculation](../FW-82/contact_gains.py) checks whether the sets for opposing rankings
overlap. Touching counts as overlap.

With `--json`, `leader_across_cases` keeps the original comparison. Under `rest_meter`, each compatible
case has a meter witness, heat ranges and vertices in rival, reference order. `minimal_rest_readings`
lists the shortest sufficient choices for distinguishing the remaining rankings. For a pair the gap
is the smallest possible **larger** of the two absolute discrepancies. Each new indication can absorb
half that gap in extra error before the sets touch. Thus `new_reading_error_exclusive_J_m2` gives the
strict limit on **total** error per new reading for a separating choice. Keep all earlier bounds fixed.
Without prior readings the paired limit here is about 3,571.88 J/m². Use the exact fraction at a boundary.

For this sensitivity check, pad the span of the 100- and 200-cell front heats in each channel by the
larger of their absolute change and 0.001 J/m² on each side. The channels can vary independently inside
these ranges. This allows more possibilities than just the two grid runs. It gives no bound on solution
or model error. A listed case with an unresolved repeat ranking can remain unresolved even if it is
the only one left. No shift between cases is tested. Verify the second contact on the same lots.

### Does the second trace agree with the prediction?

Use the paired [first contact and rest](first-rest.json) to make a prediction **before** inspecting
[the second contact](second-contact.json). These records are invented. The bins reproduce rounded
simulation totals and have no measured time profile. The following commands use a new scratch folder.
Run them from the repository root with NumPy and SciPy.

```sh
D=docs/delivery/FW-73
out=$(mktemp -d "${BUILD_SSD:?}/scratch/fw73-repeat.XXXXXXXX") || exit 1
python3 -IB "$D/repeat.py" 26.19 113.4 --shifts 2 2 --shifts 4 2 \
  --trace "$D/first-rest.json" --json | tee -a "$out/prediction.json" | wc -c
python3 -IB "$D/repeat.py" 26.19 113.4 --shifts 2 2 --shifts 4 2 \
  --trace "$D/first-rest.json" --check-repeat "$out/prediction.json" "$D/second-contact.json"
```

Both numerical grids retain only the 4 K rival case. It predicts the reference will take up more heat
on reuse. The second trace indicates 53,860 J/m² for the rival and 59,880 J/m² for the reference.
Across the full meter calibration, the rival minus reference difference ranges from −6,251.1 to
−5,790.9 J/m². The sign agrees. Each grid also has a single calibration that fits all six totals.

Check those conclusions separately. Here are two changes to try **only on synthetic copies** of
the second trace. Keep the first 200 seconds unchanged and vary the last 1,600 seconds.

| Final bin, rival and reference (W/m²) | Indicated totals (J/m²) | Ranking check | Joint fit |
|---|---|---|---|
| 24.9125 and 28.05 | 53,860 and 59,880 | agrees | both grids |
| 25.5375 and 28.675 | 54,860 and 60,880 | agrees | neither grid, even with the sensitivity ranges |
| 24.975 and 27.9875 | 53,960 and 59,780 | agrees | only the wider sensitivity ranges |

In the last row each heat fits separately on both grids. One calibration cannot reproduce both.
The 200-cell result misses by at least 1.09 J/m² even after allowing the full indication errors.
`repeat_check.cases` records the individual fits and `minimum_worst_gap_J_m2` for each surviving
history. This is the smallest possible larger discrepancy between the observed and forecast
indications. Zero includes contact at an edge. Each successful check supplies one compatible meter,
six heats and six indication errors. Never combine one grid's first use with another grid's rest.
The `sensitivity` result permits independent variation inside the numerical ranges described above.

**Recording a pair.** Keep the same coupons, lots, face, loading and stable meter through the two uses
and rest. Supply both flux columns in **rival then reference** order. In each stage give 1–4,096
contiguous bins starting at zero and ending at the full duration in seconds. Supply signed interval
means in W/m², positive into the foam. Negative returns contribute to the integral. Point samples,
partial bins, unmeasured edge losses or a drifting zero require a different analysis.

Use the examples' exact keys and quoted decimal values. Identify the source and use `reported`
for an actual record. Check the initial state, layer construction, imposed temperatures, contact
resistances and insulation independently. The program checks the supplied declarations only.
The first file supplies the meter, duties and both earlier records. In the second file set
`first_rest_sha256` to `trace.input_sha256` from the prediction, which covers all original bytes.
Keep the same specimen IDs and origin. Each record may be up to 512 KiB. One path may be `-` for stdin.

Save the original JSON unchanged, including the simulation arguments in your notes. The command
recomputes it and checks the saved bytes before reading the second trace. Changed code, inputs,
numerical outputs or prediction edits can require a fresh prediction. Keep the original for the
record. A byte match cannot establish when anyone saw the outcome. A valid disagreement is a completed
comparison. A malformed record, stale prediction or lack of any compatible earlier case to test
returns a refusal. A successful comparison cannot establish a freezing mechanism or qualify a product.

### Can paired readings settle both tests?

Suppose one lot has a melting midpoint somewhere from 26.18 to 26.20 °C. At 113.4 J/g, a 2 K freezing
shift clears both tests. A 4 K shift misses the recovery target. Can measurements tell those cases apart?

```sh
# Give the three reading errors and the shared temperature offset bound.
python3 -IB docs/delivery/FW-73/both.py 26.18 26.20 --pair 113.4 2 --pair 113.4 4 \
  --threshold 0.9 --measure 0.49 0.49 1 1

# Try a pair of readings. A dash means the fusion heat was not measured.
python3 -IB docs/delivery/FW-73/both.py 26.18 26.20 --pair 113.4 2 --pair 113.4 4 \
  --threshold 0.9 --measure 0.49 0.49 1 1 --read 26.19 24.19 -
```

The first two numbers after `--measure` are absolute errors in K on the melting and freezing readings.
The third is the error in J/g on core fusion heat. Each of these errors may vary independently. The last
number bounds one additive offset in K shared by both temperature readings on the same lot. All four
bounds include equality. With `--read`, give melting and freezing midpoints in °C and core heat in J/g,
in that order. Use a dash for any unknown. Each channel can be read once. The midpoints and heat must
correspond to the model inputs. A measured onset or a heat per gram of finished foam cannot stand in for them.

The first command needs both temperatures. The common offset cancels in the difference. With ±0.49 K
on each reading, a 2 K shift can produce differences from 1.02 to 2.98 K. A 4 K shift can give 3.02 to
4.98 K. Neither temperature alone resolves every possible reading. Heat is identical in the two cases.
The second command leaves just the 2 K shift. A pair of 26.19 and 23.19 °C fits **neither** shift under
these assumptions. It gives a refusal to compare.

Change the first two error bounds to 0.50. Now a difference of exactly 3 K fits both. For example, at
26.18 °C true melting, a 2 K shift with −1 K offset or a 4 K shift with zero offset can both give readings
of 25.68 and 22.68 °C. The same unknown offset must work for both readings within each explanation.
The displayed precision is a test of this calculation. It cannot establish an instrument requirement.

The calculation covers every midpoint in the interval. Write *z* for the true melting midpoint plus the
offset. Each observed temperature constrains *z*, since the freezing reading is centered at *z* minus
the shift. Intersect those constraints and check the heat reading on the same alternative. Project back to
the true midpoint and keep the surviving comparison intervals, including any tie at a single temperature.
A material whose numerical margins leave the answer open can do so even with perfect input readings.

For each subset of unread channels, compare every pair of opposing answers. A shared melting reading
requires their two possible *z* values to differ by at most twice the melting error. A shared freezing
reading requires **that same difference** minus the difference of shifts to lie within twice the freezing
error. Shared heats must also fit both alternatives if selected. All bounds are exact chart fractions.

In `--json`, `cases`, `across_pairs` and `prior_verdict` describe the original support. The
`conditional_verdict` uses `measurement.survivors`. Under `measurement`, `choices` lists all shortest sets
guaranteeing a decision for every compatible outcome, and `trials` shows an example of the ambiguity for
each insufficient set. A `minimum_additional` of zero means the chart already decides. A null means even
all three channels can leave the decision open. It counts readings only. It gives no probabilities and
does not resolve model error. A physical comparison still needs measured uptake and recovery.

### Which measurement would help?

Add `--precision` to a `decision.py` command above. For an unresolved choice, `single_error_limits` varies one absolute
error while keeping all the other ranges unchanged. Smaller ranges fit inside larger ones, even when a peak
falls between grid lines. This lets the calculator find the largest error that still gives one outcome
(`last_resolving`) and check the next wider setting (`first_unresolved`).

| Example | Error varied | Error kept | Last step with one outcome | First uncertain step |
|---|---|---|---|---|
| Both errors, 30 minutes | Rival melting point | ±2 J/g | ±0.10 K, rival leads | ±0.11 K |
| Both errors, 30 minutes | Rival fusion heat | ±0.20 K | ±0.7 J/g, rival leads | ±0.8 J/g |
| Uncertain reference, 30 minutes | Reference fusion heat | ±0.30 K | None | Zero |
| Narrower reference, 30 minutes | Reference fusion heat | ±0.25 K | ±0.3 J/g, rival leads | ±0.4 J/g |
| Uncertain freezing, 90% recharge | Supercooling | Melting point and fusion heat fixed | ±0.02 K, meets target | ±0.03 K |

The chart steps by 0.01 K and 0.1 J/g. The calculator stops at the supplied error if it falls between steps.
A zero limit means only zero works at this step size. A null limit means even zero leaves the choice uncertain.
A stable tie still gives no preference. **Limits below 0.1 K or 3 J/g call for a finer calculation or measurement.**
They describe interpolation in this scenario and cannot set an instrument specification by themselves.

These limits apply to the refined grid and the stated allowances. The calculator rounds distances down to
0.001 and difference intervals outwards to six decimal places for reproducibility. The study's resolution is
0.1 K and 3 J/g. Grid refinement, interpolation and physical uncertainty are separate. For contact the grid spans
18–38 °C and 50–250 J/g. For recharge it spans 20–28 °C **after subtracting supercooling**. The calculator
accepts 0–8 K of supercooling only when the entire range can start fully melted at 34 °C. The original sweep
raises the starting temperature if necessary. The calculator refuses those hotter starts.
For a 2.63 K melting range, only the melting point plus its error must fit below or at 32.685 °C.
The uncertainty in supercooling widens the freezing interval. It does not change that starting limit.
For example, at 32.68 °C and 5 ± 0.20 K the freezing range fits. Adding ±0.01 K to the melting point
moves the upper edge above the starting limit.

The original ranking scan stops 8 K above the reference. A missing crossing in that scan can still lie inside
the grid. For example, after 8 hours of contact at 203.4 J/g, the nominal crossing lies between 33.924 °C
and 33.925 °C on the refined grid. Both points remain unresolved. The rival leads at 33.91 °C and trails
at 33.94 °C after including the numerical allowance.

The original [published sweep](result.json) and its figure below remain available for replay. The 1 K
spacing misses the peak. Use the refined calculator for rankings. The vertical recharge guide uses 103.4 J/g.

![Heat absorbed in 30 minutes against melting point](accuracy.svg)

## What it means

- **Heat absorption peaks near the recharge limit.** At 103.4 J/g in a 22 °C room without supercooling, the
  30-minute peak lies near 23.3 °C and the 90% recharge threshold near 23.1 °C. They are only about 0.24 K
  apart on this grid. At 23.315 °C it takes about 83 J/g to match the reference, versus 88 J/g at 24 °C.
- **A warmer PCM gives more room to recharge.** At 100 J/g, moving from 26 to 29 °C loses 7% of the 30-minute heat.
- **Supercooling shifts the freezing curve.** For the same fully liquid start on cooling, 4 K of supercooling
  raises the required melting point by 4 K. At 103.4 J/g, the reference has 2.6 K to spare above the 90% boundary
  for supercooling and downward error together. The foam data used here give no supercooling value.

## Are current predictions good enough?

| Prediction | Error seen so far | Good enough? |
|---|---|---|
| Neighbour rule, n-alkanes | 0.63 and 0.78 K on average, 11 of 11 within 3 K in each of two compilations | All 11 errors per compilation fit a 3 K margin. For a new ranking, check both candidate ranges against the tie |
| Neighbour rule, even fatty acids and alcohols | 1.45 K on average, 18 of 20 within 3 K | Two cases exceed a 3 K margin. The mean alone cannot settle a close ranking |
| Fusion heat | One estimate, 14.7% too high | At the reference, adding 14.7% to 103.4 J/g gives a 30-minute tie about 1.2 K higher. One case says little about the next |
| Supercooling | No prediction | No. This is the largest gap for the recharge decision |

These are historical errors on known targets. They do not bound future errors or cover supercooling.
The definition matters as much as the model. For one C22 acid grade, switching from onset to peak moved the reported
melting point by 5.87 K. State which one a prediction means before scoring it.

See [CRYSTAL.md](../../lab-notebook/thermal-memory/extension/CRYSTAL.md),
[TRANSFER.md](../../lab-notebook/thermal-memory/extension/TRANSFER.md),
[RESULTS.md](../../lab-notebook/thermal-memory/RESULTS.md) and
[ACID_COMPARISON.md](../../rigor/ACID_COMPARISON.md).

## What the answer depends on

[scenario.toml](scenario.toml) gives each value with its source or marks it as an assumption. The foam measurements come
from PMC6212961. The calculation borrows specific heat from the 5% formulation for the 10% foam. The skin, cover,
room, layer thickness and times are assumed. Each row below changes one condition in the original sensitivity sweep.

| Change | Fusion heat worth 1 K, 30 minutes (J/g) | Recharge margin above room (K) |
|---|---:|---:|
| As fixed | 17 | 1.1 |
| Layer 15 mm | 3 | 1.1 |
| Layer 50 mm | 16 | 2.1 |
| Skin 32 °C | 28 | 1.1 |
| Skin 36 °C | 12 | 1.1 |
| Contact resistance 0.01 m²K/W | 15 | 1.1 |
| Contact resistance 0.10 m²K/W | 26 | 1.1 |
| PCM fraction 0.30 | 18 | 1.4 |
| Melting range 1 K | 17 | 0.6 |
| Melting range 5 K | 17 | 2.0 |
| Recharge 4 h | 17 | 1.4 |
| Covered during recharge | 17 | 1.2 |

The middle column averages over the first 3 K above the reference. Room temperatures of 20 and 24 °C and a 12-hour
recharge change neither column at this precision.

- The **30-minute ranking depends on assumptions** about layer thickness, skin temperature and contact resistance.
  A measurement of heat flow and surface temperature with a person or a warm plate on the real layer would replace them.
- The **recharge margin depends mainly on the melting range**. A slow heating and cooling scan of the actual capsules
  would give that range and the supercooling together.

## Limits

- The bead names the staged Rust commands as inputs. None melts a PCM during contact.
  `thermal contact` covers sensible heat, and `coupled_recharge` treats the specimen as one temperature.
  The sweep uses the BD-554 slab solver. Its tests compare it with exact melting solutions.
- Heat flows through the thickness only. The skin stays at one temperature. Properties do not change on melting.
- Freezing follows the melting curve shifted down by the supercooling. Real capsules freeze at random times, so a slow
  freezer could miss the limit even above it.
- The foam starts in equilibrium with the room on warming. All 841 points were evaluated and none was refused.

## Replay

```sh
python3 -IB docs/delivery/FW-73/accuracy.py --check   # recomputes and compares with result.json, about 20 s
python3 -IB docs/delivery/FW-73/test_accuracy.py      # physics and grid refinement, including the peak
python3 -IB docs/delivery/FW-73/test_decision.py      # margins, reversals and refusals
python3 -IB docs/delivery/FW-73/test_both.py          # shared melting intervals and endpoints
python3 -IB docs/delivery/FW-73/test_repeat.py        # two contacts with a cooling step
python3 -IB docs/delivery/FW-73/test_repeat_trace.py  # signed bins and saved repeat prediction
python3 -IB docs/delivery/FW-77/touch_grid.py         # recompute the refined table and sampled discrepancies
```

The calculator uses the Python standard library. The solver and its tests need NumPy and SciPy. The replay also
needs `b3sum`. The original refinement tests cover four 30-minute offsets and one recharge threshold at 103.4 J/g.
They do not establish a bound for every pair of materials.
The offline research suite discovers all `test_*.py` files here with `--with-phase`, including those for the
[neighbour comparison and independent energy balance](NEIGHBOUR.md).

Run `node docs/delivery/FW-73/test_decision_ui.mjs` with Chrome and the website's Playwright installation to
exercise the chart at desktop and phone widths. The tests include the old wrong winner and two near misses
that the numerical allowance leaves unresolved. They also probe the rendered regions,
the separate freezing and liquid-start limits, the one-value comparisons and recovery from invalid inputs.
