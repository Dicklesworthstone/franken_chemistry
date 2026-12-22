# How accurate does a melting point need to be?

FW-73.01. These are model results (Estimated) under assumed conditions. They set a research target. They do not
qualify a material.

## Answer

For a 30-minute contact, a change of **0.60 K** or **11 J/g** can reverse the ranking in this study. An even smaller
change can do so for a closer pair. The tolerable error depends on where both candidates sit relative to a tie.

Open the [interactive chart](decision.html) locally in a browser. Choose **±0.20 K alone**, **±2 J/g alone**,
then **Both errors**. The rival leads in each of the first two cases. In the third the uncertainty crosses the
tie. Choose **90% recharge** to try the overnight question. The chart runs offline and uses the same grid as
the calculator.

**Uncertain reference** keeps that rival fixed. Allow the reference to vary by ±0.30 K and ±5 J/g.
The rival leads by 0.414 kJ/m² at the center, but the difference spans −0.542 to +1.376 kJ/m². Open
**Which measurement would help?** Keeping the ±0.30 K range and narrowing the reference fusion heat error
to ±0.2 J/g restores the lead on the grid. At ±0.3 J/g the ranking is still open. Even an exact melting
point leaves the ranking open while the heat error is ±5 J/g. Use **Try** to narrow one error and **Restore**
to put it back. The centers stay fixed. An actual measurement could land elsewhere in the range.

**Uncertain freezing** starts at 27.10 °C and 100 J/g with 4 K of supercooling. A ±0.10 K error in
supercooling alone moves the calculated recharge from 91.06% at the center to a range of 87.30–94.82%.
The 90% target lies inside that interval. The violet band shows where reference or supercooling uncertainty
can change the decision at a point. Amber dashes show the candidate's own errors. Hatching marks unsupported
ranges. The dark curve uses the center values.

The table locates the ties. The reference melts at 25.69 °C with a fusion heat of 103.4 J/g of PCM. Each positive
offset in the first two rows is relative to that reference, on the higher-melting branch. The rival absorbs more heat
on the higher-fusion-heat side of the boundary.

| Decision | Melting point at the boundary | Fusion heat at the boundary |
|---|---|---|
| More heat in **30 minutes** | About +0.8, +1.8 or +3.0 K at +10, +25 or +50 J/g respectively | About +13, +29 or +50 J/g at +1, +2 or +3 K respectively |
| More heat in the **first minute** | About +0.5, +1.1 or +1.9 K at +10, +25 or +50 J/g | About +22, +57 or +132 J/g at +1, +2 or +3 K |
| More heat in **8 hours** | From 24 through 32 °C the rounded table is flat at fixed fusion heat | Equal fusion heats tie in that interval |
| At least **90% recharge** overnight | At 103.4 J/g, freezing must center about 1.1 K above room temperature | At 100 and 150 J/g, the required temperature differences are 1.07 and 1.12 K |

At 103.4 J/g, 80% and 95% recharge require about 0.8 and 1.2 K above room temperature. Include supercooling by
subtracting it from the melting point when the layer starts fully liquid at 34 °C.

### How much can a prediction move?

Hold the other inputs fixed. Move from the **candidate** towards the nearest tie or recharge boundary in either
direction. The shorter distance is a conservative limit for a symmetric error on that axis. Stop at the edge of
the studied range. Use strictly smaller errors for a strict ranking. At equality a recharge target is met.

* At 26.19 °C and 113.4 J/g, the rival leads after 30 minutes. On the interpolated grid it loses that lead around
  26.48 °C at fixed fusion heat, or around 109.54 J/g at fixed temperature. That leaves about **0.29 K** or
  **3.86 J/g**. Check the combined range when both properties are uncertain.
* In the slab solver, moving from 26.19 to 26.79 °C at 113.4 J/g takes the rival from 0.46 kJ/m² ahead to 0.40
  behind. At 26.69 °C, increasing fusion heat from 110.8 to 121.8 J/g takes it from 0.53 behind to 0.62 ahead.
  Doubling the cells and halving the time steps preserves both reversals.
* At 23.10 °C and zero supercooling, the solver predicts **91.1%** recharge at 100 J/g and **89.3%** at 150 J/g.
  A small shift in the boundary matters this close to it.

Try the [decision calculator](decision.py) from the repository root. The two errors are absolute half-widths in
kelvin and J/g. In the first example the calculator encloses the difference in heat absorbed between −0.082907
and +0.916284 kJ/m². The chart rounds this range outwards to −0.083 and +0.917 kJ/m². The ranking is unresolved.

```sh
python3 -IB docs/delivery/FW-73/decision.py contact 26.19 113.4 --errors 0.2 2
python3 -IB docs/delivery/FW-73/decision.py contact 26.19 113.4 --reference-errors 0.3 5
python3 -IB docs/delivery/FW-73/decision.py contact 26.19 113.4 --seconds 60 --reference-errors 0.3 5
python3 -IB docs/delivery/FW-73/decision.py recharge 27.10 100 --supercooling 4 --supercooling-error 0.1 --threshold 0.9
```

`one_axis_limits` holds the reference and all other inputs fixed. `box` covers every combination of the stated
errors, including any on the reference. It splits the range at each grid line and checks all resulting corners,
since a bilinear interpolation is bounded by its four corner values in each cell. Testing only the outer corners
can miss the peak. A tie gives no preference. If the decision varies, measure contact heat or freezing and
recharge on the actual layer before choosing.

### Which measurement would help?

Add `--precision` to any command above. For an unresolved choice, `single_error_limits` varies one absolute
error while keeping all the other ranges unchanged. Smaller ranges fit inside larger ones, even when a peak
falls between grid lines. This lets the calculator find the largest error that still gives one outcome
(`last_resolving`) and check the next wider setting (`first_unresolved`).

| Example | Error varied | Error kept | Last step with one outcome | First uncertain step |
|---|---|---|---|---|
| Both errors, 30 minutes | Rival melting point | ±2 J/g | ±0.14 K, rival leads | ±0.15 K |
| Both errors, 30 minutes | Rival fusion heat | ±0.20 K | ±1.2 J/g, rival leads | ±1.3 J/g |
| Uncertain reference, 30 minutes | Reference fusion heat | ±0.30 K | ±0.2 J/g, rival leads | ±0.3 J/g |
| Uncertain freezing, 90% recharge | Supercooling | Melting point and fusion heat fixed | ±0.02 K, meets target | ±0.03 K |

The chart steps by 0.01 K and 0.1 J/g. The calculator stops at the supplied error if it falls between steps.
A zero limit means only zero works at this step size. A null limit means even zero leaves the choice uncertain.
A stable tie still gives no preference. **Limits below 0.1 K or 3 J/g call for a finer calculation or measurement.**
They describe interpolation in this scenario and cannot set an instrument specification by themselves.

These limits apply only to the rounded [published grid](result.json). The calculator rounds distances down to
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
the grid. For example, after 8 hours of contact at 203.4 J/g, the rival leads at 33.923 °C and trails at
33.924 °C on the rounded grid. The bracket locates an interpolation crossing. The model cannot resolve a
physical melting point to a thousandth of a degree.

The vertical recharge guide below uses the reference fusion heat of 103.4 J/g. Use the calculator for other
fusion heats.

![Heat absorbed in 30 minutes against melting point](accuracy.svg)

## What it means

- **Heat absorption peaks near the recharge limit.** In a 22 °C room without supercooling, the 30-minute curves
  peak around 24 °C. At 103.4 J/g the 90% recharge limit is about 23.1 °C, roughly 1 K below that peak.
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
room, layer thickness and times are assumed. Each row below changes one condition.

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
python3 -IB docs/delivery/FW-73/test_accuracy.py      # 12 tests, about 15 s
python3 -IB docs/delivery/FW-73/test_decision.py      # margins, reversals and refusals
```

The calculator uses the Python standard library. The solver and its tests need NumPy and SciPy. The replay also
needs `b3sum`. The original refinement tests cover four 30-minute offsets and one recharge threshold at 103.4 J/g.
They do not establish a bound for every pair of materials.
The offline research suite includes all four Python test files with `--with-phase`. See the
[neighbour comparison and independent energy balance](NEIGHBOUR.md) for the other two.

Run `node docs/delivery/FW-73/test_decision_ui.mjs` with Chrome and the website's Playwright installation to
exercise the chart at desktop and phone widths. The tests include a small deficit that ordinary rounding
would display as a tie and a recharge fraction just below the target. They also probe the rendered regions,
the separate freezing and liquid-start limits, the one-value comparisons and recovery from invalid inputs.
