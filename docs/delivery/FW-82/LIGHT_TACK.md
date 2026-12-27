# Did the illuminated film change more than its dark control?

A light-exposed film can also get hotter. Measure the **specimen** temperature and humidity in the dark
as well as in the light. For each matched pair, compare the change in pull-off work on the illuminated
film with the change on the dark film. Compare peak stresses separately.

Run this [synthetic example](light.json) from the repository root with Python 3.11 or later.

```sh
D=docs/delivery/FW-82
python3 -IB "$D/light_tack.py" "$D/light.json"
python3 -IB "$D/light_tack.py" "$D/light.json" --json
```

The example uses four films from one invented coating batch. One film sees light and another stays
dark at 25% RH. The same comparison is repeated on two other films at 75% RH. Each gets a fresh
probe site before exposure and another after it. All eight pulls use the same measurement conditions.

| Contrast | Work per original area, J/m² | Peak stress, Pa |
|---|---:|---:|
| Light change less dark change at 25% RH | 6.8 | 10,000 |
| Light change less dark change at 75% RH | 11.625 | 30,000 |
| Second contrast less first | 4.825 | 20,000 |

Those are nominal readings. With the declared calibration uncertainty, the last work difference stays
**positive**, between 2.79 and 6.09 J/m². Subtracting the two ranges separately would give about
−4.29 to +12.54 J/m². That allows the instrument to have two different force zeros during one experiment.

## Check one pull independently

Choose a level by the name in the file, then `light` or `dark` and `before` or `after`. With the
[staged CLI](../../../annex/README.md#read-a-tack-test) on the path, run

```sh
python3 -IB docs/delivery/FW-82/light_tack.py docs/delivery/FW-82/light.json \
  --trace higher light after | fchem tack trace - --format json
```

The nominal peak is 50,000 Pa. The triangular force trace goes from −1 N to +5 N and back over
0.00075 m. The tensile part covers five sixths of the travel. It gives
`5 × (5/6) × 0.00075 / (2 × 0.0001) = 15.625` J/m². In the comparison JSON, look under
`levels[1].light.work_j_m2.second.nominal` for the exact fraction `125/8`.

## Supply a panel

Use the example as the input form. A single pair is enough to calculate one light contrast. Keep
just its entry in `levels`. The interaction will be null. For two pairs, put the lower humidity first.
The command reads one UTF-8 JSON document of at most 1 MiB, or `-` for standard input. Write numbers
as strings. Unknown and duplicate fields are refused.

- State `origin` as `synthetic-control` or `declared-measurement`, name the material and explain the
  match in `matching_source`. Record how the films were prepared, assigned and conditioned, including
  the medium, elapsed time to the probe and all handling outside the logged holds. Keep these the
  same across arms. Describe why the calibration can be shared in `shared_calibration`.
- Use one filtered xenon arc. Enter the filter and the two edges of the radiometer band in nm.
  Irradiance is integrated over this band, in W/m². Spectral densities per nanometre need a separate
  integration. The sum of irradiance times duration must equal the independently recorded
  `radiant_dose_j_m2`. The example gives 50 × 1800 = 90,000 J/m² in the light.
- Give every film its own `specimen` and `exposure_protocol` identifier, a source for the history and
  1 to 256 ordered, piecewise constant `segments`. Each hold has positive `duration_s`,
  `specimen_k`, `ambient_rh` as a fraction from 0 through 1, and `irradiance_w_m2`. Each light hold
  also records `black_standard_k`. That temperature belongs to a different sensor. Dark irradiance
  and dose must be zero. Total light dose must be positive.
- The common probe method declares the geometry, contact conditions, speed, area and calibration
  supports of the [paired withdrawal calculation](PAIRED_TACK.md). Use a distinct acquisition
  source for every pull and different sites on the same film for the two visits. Preserve failure mode
  and residue. Give 2 to 4096 `separation_m,force_n` samples per pull, with positive tension,
  increasing travel and complete baseline coverage at both ends.

### Match the whole schedule

Time starts at zero in every arm. At each boundary of either log the reader checks the next interval
of overlap. The light and dark specimen temperatures and ambient humidities must agree exactly over
the whole duration. A 600 s hold followed by 1200 s at another temperature can match a 600 s hold
followed by 300 s and 900 s at that second temperature. Matching only the mean can hide a hotter
interval or a delayed temperature change. A missing dark film or an unmatched dark history gives
`FCHEM-DUR-NO-DARK-CONTROL`. Keep the individual readings and repeat with a matched dark control.

For two levels, both light programs must have identical irradiance and specimen temperature histories.
The higher humidity must be strictly higher throughout. Equal total doses alone cannot establish
this match. If the histories differ, compare each pair separately. This reader accepts exact holds
only. It cannot verify equivalence of noisy traces or establish that a setpoint was achieved.

### Reproduce the extrema

For each film let Δ denote after minus before. The signed sum at each humidity is Δlight − Δdark.
The interaction subtracts the lower-humidity sum from the higher-humidity sum. Form that signed sum
on the original curves before choosing a common baseline, force gain, travel gain and area.

For the synthetic example the before readings cancel, as do the dark readings in the final difference.
At force zero b in newtons, unit gains and the indicated area, the remaining difference is

```text
0.625 (5 − b)² − 1.2 (3 − b)² = 4.825 + 0.95 b − 0.575 b²    J/m²
```

It peaks at b = 19/23 N, inside the stated interval from −1 to +1 N. The general calculation uses
the [signed work and peak sweep](paired_tack.py) on four or eight pulls. Each reported extreme
includes instrument settings that attain it. Different quantities can have different settings.
`inputs_sha256` identifies the original panel bytes. Each trace's digest identifies its expanded
`.tack` bytes.

The calculation describes these sites and conditions only. One film per arm supplies no sampling
uncertainty. Check independent films, absorbed water and surface chemistry before interpreting a
mechanism. The tool cannot simulate photochemistry, attribute oxidation, estimate a service life or
give a product verdict. These limits follow the measured-only PROT-AGE-06 and PROT-TACK-01 scope
in [§§23.3 and 39.6–8](../../../COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md).

Run `python3 -IB docs/delivery/FW-82/test_light_tack.py -v` for the independent integration checks.
Add `--fchem /path/to/fchem` to replay all eight individual pulls.
