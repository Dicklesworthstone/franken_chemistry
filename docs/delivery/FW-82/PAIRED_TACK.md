# Did the second withdrawal take more work?

The second pull can reach a higher peak stress even when it takes less work to detach.
The two readings also share an instrument. If the force zero is wrong by 0.1 N,
correct **both** force curves by that amount before comparing them.

Run this synthetic example from the repository root with Python 3.11 or later.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/paired_tack.py" "$D/paired-reference.tack" "$D/paired-return.tack" \
  --shared-calibration "matched dry pulls with one instrument zero and punch"
```

The [reference](paired-reference.tack) and [return](paired-return.tack) describe two fresh
sites on the same film at 306.15 K. Each file also works on its own with `fchem tack trace`.
The reader subtracts **reference from return**. The last two columns show how that difference
changes with instrument calibration. Displayed bounds round outwards.

| Observation | Reference | Return | Change at indicated settings | One shared calibration | Subtract separate intervals |
|---|---:|---:|---:|---:|---:|
| Work per original area (J/m²) | 9.99 | 9.30 | −0.69 | [−0.806061, 0.42] | [−16.657, 17.242] |
| Peak stress (Pa) | 30,000 | 50,000 | +20,000 | [17,821, 22,223] | [−8,801, 48,845] |

The peak stress **increased** across all allowed settings. Subtracting the separate intervals
loses that conclusion because their opposite ends require different calibrations.
The work change **can have either sign**. To settle it for these two curves, narrow the common
force zero with an unloaded probe record from the experiment. Improving the gains alone cannot
decide the sign because those gains are positive.

## Where the reversal comes from

For an offset of `b` newtons, subtract `b` from each force. Keep only tension. At the indicated
gains and area, integrating the two curves gives this difference throughout −1 ≤ b ≤ 1.

```text
change in work per area = (99 b² + 6 b − 69) / 100 J/m²
```

The change is positive at **both** ends, +0.24 and +0.36 J/m². It reaches −38/55 J/m²
at −1/33 N. With force gain 1.1, travel gain 1.05 and area 99 mm² the minimum becomes
−133/165 J/m². The peak force difference stays at +2 N before the force gain.

Between recorded positions the reader joins forces by straight lines. For segment width
`d` and endpoint forces `u ≤ v`, its contribution before scaling is

| Offset | Positive area in the force–separation plane |
|---|---|
| b ≤ u | d ((u + v) / 2 − b) |
| u < b < v | d (v − b)² / (2 (v − u)) |
| b ≥ v | 0 |

A flat segment uses the first and last rows. Each time the offset passes a recorded force,
the quadratic for the difference can change. The reader checks the support ends, every such
breakpoint and every stationary point inside a piece. For peak stress it checks the two peak
forces and the ends. It then scales each extremum by the common force gain divided by the
common original area. Work also takes the common travel gain. A negative change becomes
more negative with a larger positive scale. The two curves may have different sample grids.

## Which pulls can share a correction?

Use `--shared-calibration` once to state why the sites are comparable and why a single
offset, force gain, separation gain and original area apply to both runs. The reader
allows every combination within the four declared closed intervals. Each interval must
contain its indicated value, respectively zero, one, one and the indicated area.
Only the force offset may be zero or negative.

* Supply two complete `.tack` records, at most one from standard input as `-`.
  Both must include the calibration source and all four intervals. Use metres, newtons,
  square metres, seconds, pascals, kelvin and fractional relative humidity.
* Match the origin, exposure protocol, probe and film method, calibration, original area,
  baseline source and area source. Record distinct trace sources. A second pull on the same
  specimen requires a fresh site. Keep the specimen, checkpoint, site, residue and failure
  observation for each acquisition.
* Give 2 through 4,096 samples per trace in increasing separation, at most 1 MiB total.
  Start and finish at or below the **lowest** supported force zero. Check the sign against a
  known pull if the recorded force looks reversed. A refusal supplies a corrective step.
  Exact work values and accumulated coefficients have an 8,192-bit numerator and denominator
  limit. The tool refuses a calculation that exceeds that limit.

Add `--json` for exact fractions, source labels, input SHA-256 digests and the instrument
settings that give each extreme. Each extreme is attainable separately. Different extremes
can require incompatible settings. A declaration and matching labels cannot establish that
the instruments actually shared one correction. If they drifted independently, use separate
`fchem tack trace` reductions. For a count across scheduled visits see [Inspections](INSPECTIONS.md).

These are conditional reductions of two recorded withdrawals. They give no sampling uncertainty
and establish no mechanism, finger feel, population rate or useful lifetime. The product verdict
remains `Indeterminate`. The example grants no authority.

## What changed on a film that stayed dry?

The drying step can also change a dry film. Run the same schedule on a dry control.
Record two pulls on each film, one just before that step and one just after. Use a
fresh site for every pull. Keep the two histories separate even when all four readings
share the same instrument correction.

This example uses the two dry pulls above as the control. The exposed film has its own
[before](humid-reference.tack) and [after](humid-return.tack) files. All four are synthetic.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/paired_tack.py" "$D/humid-reference.tack" "$D/humid-return.tack" \
  --dry-control "$D/paired-reference.tack" "$D/paired-return.tack" \
  --drying-plan "Damp film B and dry film A. Both get one more hour dry at 306.15 K." \
  --shared-calibration "One instrument, common force zero and square punch on matched fresh sites."
```

Subtract **after minus before on the dry control** from **after minus before on the exposed film**.
For work per original area, the two nominal decreases differ by +17/60 J/m².

| Work (J/m²) | Nominal change | Range with one calibration |
|---|---:|---:|
| Exposed film B | −61/150 | [−0.491885, 1.073334] |
| Dry control A | −69/100 | [−0.806061, 0.420000] |
| B change minus A change | +17/60 | [+0.045148, +0.793334] |

Each change alone could point either way. **The change on B is always greater than the
change on A** under the stated common calibration. It can be a smaller decrease. The two
peak stresses both rise by the same amount, so their difference in changes is exactly zero.

Try subtracting opposite ends of the first two ranges. That would allow a negative
difference because it uses different force zeros. The reader combines all four curves
first. At unit gains and the indicated area, the new difference in work is
`(25 b² − 94 b + 85) / 300` J/m² over −1 to +1 N. At b = +1 N, the smallest gains
and largest area give the minimum of 114/2525 J/m². The maximum is 119/150 J/m².

Supply the two exposed files first. With `--dry-control` give the two dry files in the
same visit order. Use matching checkpoint labels across films and different labels
between visits. Keep the specimen and exposure protocol fixed within each arm and
distinct across arms. Give four trace sources, one common probe method and calibration,
and at most one stdin file. The 1 MiB input limit applies to all four files together.
In `--drying-plan`, state the different prior exposures and the common hold.
In `--shared-calibration`, state why all four pulls share the correction.

The files cannot establish that the histories were followed, that all water left,
or that humidity caused the difference. Check moisture separately. Pair these readings
with the [dry-control shear test](DRY_SHEAR.md) in PROT-AGE-05 and PROT-DMA-01 before interpreting
a change in the bulk film. With `--json`, `exposed` and `dry_control` contain the two
pairs, and `adjusted` gives their difference with exact settings for each extreme.

Run `python3 -IB docs/delivery/FW-82/test_paired_tack.py -v` for the exact controls.
Pass `--fchem /path/to/fchem` to compare all four single-trace reductions with the built CLI.
