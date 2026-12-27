# Did both foams absorb the predicted heat?

A correct winner can hide two bad predictions. In the example, the layered foam takes up
8,288.385 J/m² and the uniform foam takes up 8,286.460 J/m² on the third contact, before meter
correction. The difference is only 1.924 J/m². Adding 1,000 J/m² to both leaves that difference
unchanged. The [paired heat check](probe_heat.py) rejects the shifted pair because no history
that fits the early temperatures can supply both amounts.

## Try the retrospective example

From checkout, use a fresh location for the forecast.

```sh
D=docs/delivery/BD-554
python3 -IB -Werror "$D/probe_heat.py" forecast "$D/probe-early.json" >forecast.json
python3 -IB -Werror "$D/probe_heat.py" score forecast.json "$D/probe-flux.json"
```

These two inputs reconstruct case 39 from record 5 of the
[archived probe calculations](../../lab-notebook/cooling-rate/PROBES.md). The
[early input](probe-early.json) gives three pairs of simulated temperature readings and a
hypothetical face resistance range of 0.0329 to 0.0331 m² K/W. The [flux input](probe-flux.json)
uses changes in each simulated cumulative front heat divided by the elapsed time, rounded to
six decimals. This exercises the arithmetic with known outcomes. It gives no physical validation.

| Field under `comparison.declared` | Example | Meaning |
|---|---|---|
| `sign_check` | `agrees` | The layered foam wins under every retained prediction and every meter correction. |
| `joint_check` | `compatible` | A single simulated history and one admissible set of meter errors reproduce both heats. |
| `matching_segments` | 8 | Eight of 32 interpolation segments fit. Segments can share endpoints and are not independent trials. |
| `witness` | One solution | The two case indices and interpolation fraction identify a history. The gain, common correction and two residuals reproduce its heat pair. |

The corrected contrast spans 1.8223 to 2.0263 J/m², rounded outwards. Exact values appear as
rational strings. `matching_temperature_and_heat_cells` lists the temperature and heat grid sizes
for each successful combination. None of these results chooses a layer or identifies a mechanism.

## Test a new pair

1. Use independently prepared, traceable specimens matching the [50 kPa experiment](README.md#predict-the-last-use-from-earlier-temperatures).
   Match the loaded-front and uniform articles, material inventory, geometry, starting state,
   reconditioned probe, 300 s contacts and 300 s rests. Give each article a distinct ID that
   stays with it through all three uses. Set `origin` to `instrument` for actual acquisitions.
   The program cannot verify those declarations.
2. Put the [early paired readings](README.md#does-thermometer-stability-change-the-foam-experiment)
   in `readings`. Include a measured `layered_face_m2K_W` interval only if available. Otherwise omit
   the key to retain the full 0.030 to 0.040 m² K/W range. One resistance applies to all three uses.
3. Specify the thermometer error split, calibration source and heat budgets **before** inspecting
   third-use heat. The archive assumes an absolute error of 0.010 K per temperature. The declared
   fixed part stays common across uses for one article and channel. The remainder can vary by
   reading. If independent calibration cannot support a stable offset, set `fixed_offset_K` to zero.
   The free comparison always lets the full 0.010 K vary. If the total bound fails, this forecast
   does not apply.
4. Save the forecast, its `commitment` and the time independently. Put that commitment in
   `forecast_sha256` on the eventual flux record. Replay checks the early record, analysis sources
   and archive before opening the named flux file. A checksum cannot prove timing, independence or
   which outcomes have already been seen. Keep failed and ambiguous forecasts in the record.
5. For use three, record the synchronized **interval means** of front flux into each foam, in W/m².
   Each row gives start and end in seconds, then layered and uniform means. Use quoted decimals.
   Cover 0 through 300 seconds with 1 to 4,096 adjacent bins. Keep negative returns. Point samples,
   censored readings, a different duty and incomplete traces need separate treatment. Supply
   calibrated integration and timing errors in the declared budgets.

Each file is a single JSON object up to 512 KiB. Use `-` for one input on standard input.
The command returns exit 2 for malformed inputs, changed forecasts or no fit under the declared
temperature assumptions. In the last case the free-error comparison remains visible. A valid
observed disagreement is a completed comparison with exit 0. Check both `sign_check` and
`joint_check`. A wrong sign, an ambiguous forecast and an unresolved measurement are distinct.

## Why check the two records together?

For article *i*, sum bin duration times mean flux to get indicated heat *Iᵢ*. The corrected
heat in J/m² is

```text
Qᵢ = g Iᵢ + 300 z + eᵢ
```

Here `gain` bounds a positive multiplier shared by both records. `shared_zero_W_m2` bounds
the additive correction *z* in true W/m². It cancels from the contrast. The remaining signed
area corrections *eᵢ* have separate bounds in `candidate_error_J_m2` and `uniform_error_J_m2`.
Use simultaneous bounds. Only put a term in a shared field if calibration supports sharing.
Use a unit gain and zero common correction when all errors have already been included in the
separate additive bounds.

The early readings must fit on both grids. Each compatible history on either grid retains
both heat predictions at the same resistance. For a given interpolation fraction and gain,
each article gives an interval of possible common corrections. All three intervals, including
the calibration interval, must intersect. Comparing lower and upper endpoints first eliminates
the common correction, then the gain. This leaves an exact closed interval of fractions or an
empty set on each segment. No gap between segments is filled. A positive advantage requires a
strictly positive lower limit. Zero belongs to the nonpositive outcome.

`compatible_separately` tests each quantity in isolation. Even three true entries can come from
different histories. Only `joint_check` requires a single explanation. `archived_difference_J_m2`
preserves the original contrast calculated with floating point subtraction. The new check uses
the two individual decimal heats. A rounding disagreement about sign stays ambiguous.

Interpolation and the thermal model remain estimates. A mismatch calls for checking independent
flux and thermometer calibration, interface resistance and a new pair. The heat crossing the face
includes sensible and transition contributions. It cannot by itself establish latent heat, explain
a change in recharge or qualify a foam. See [the tests](test_probe_heat.py) for exact boundary
cases and independent enumeration of the calibration constraints.
