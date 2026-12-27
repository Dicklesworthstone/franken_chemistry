# Use the web calculators from a terminal

To try a batch without installing anything, open **Research → Measurements → Try a batch calculation**
in a site build that includes these tools. **Test the pad** opens the melting scans and heat budget.
**Check the index** opens the coating example. Each **Save** link there downloads a single HTML file
with the same calculator, license and synthetic inputs. Open it in Chrome to work offline. To keep your own
edits or results, use the save buttons inside the calculator. The link back to Measurements requires a
connection.

With [Bun](https://bun.sh/) and the reviewed web module installed, run these commands from
the repository root. They use the Rust WebAssembly module and the installed website's input
checks. No server, remote worker or Cargo build runs. This command covers the eight calls in
the [web bridge](src/figures/engine.ts). The [staged native CLI](../annex/README.md)
has a different command set and build.

```sh
bun web/src/calculate.ts --help
bun web/src/calculate.ts --engine
bun web/src/calculate.ts balance 'C3H8 + O2 -> CO2 + H2O'
```

The coefficients in order are 1, 5, 3 and 4. The answer retains the conservation certificate.
If you supply coefficients, the engine checks them at the given ratios. An omitted coefficient
then means one. For example, the second equation below fails because its hydrogen does not balance.

```sh
bun web/src/calculate.ts balance 'H2 + 1/2 O2 -> H2O'
bun web/src/calculate.ts balance 'H2 + O2 -> 2H2O'
```

## Write the charge sign first

```sh
bun web/src/calculate.ts balance 'Fe+2 + Ce+4 -> Fe+3 + Ce+3'
```

These ions balance with one of each. The notation `Fe2+` can also be read as two iron atoms
with net charge +1. Before solving or checking a reaction, the calculator prompts for an explicit
spelling. Choose `Fe+2` for one iron atom with charge +2 or `Fe2+1` to keep both atoms. The same
distinction applies to `SO4-2` and `SO42-1`. The browser lets you choose each term individually.

The prompt covers a trailing 2 through 9 on a single atom or bracketed complex and likely joined
counts such as `SO42-`. It cannot infer intent from every formula. For example, `NH4+` and
`VO2+` both keep the final digit as an atom count. Use `VO+2` for one oxygen and charge +2.
The single `formula` command always returns the literal Rust result on stdout and writes a note
to stderr for a likely ambiguity. Atom and charge conservation alone say nothing about yield.

## Check a batch record

The two files below describe an illustrative formulation and a set of readings from the same
balance. See the [recipe](../crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml)
and [weighing record](../crates/fchem-formulation/tests/data/weighings/illustrative-2k-pu-a.toml).

```sh
data=crates/fchem-formulation/tests/data
recipe="$data/recipes/illustrative-2k-pu-a.toml"
record="$data/weighings/illustrative-2k-pu-a.toml"
bun web/src/calculate.ts recipe "$recipe"
bun web/src/calculate.ts weighed "$recipe" "$record" --check-command
```

Look at `command_match.status`. The supplied readings are `compatible`. Change just the
water reading from 60 to 61 mg in the stream. The files stay unchanged.

```sh
sed 's/^water = "0[.]06"$/water = "0.061"/' "$record" |
  bun web/src/calculate.ts weighed "$recipe" - --check-command
```

Every reading still passes by itself. Now the catalyst and water require incompatible
calibration corrections. The result has `all_slots_individually_compatible: true` and
`status: "incompatible"` inside `command_match`. **The calculation succeeded** and exits 0.
Check that status before relying on the batch. For a separate carbon dioxide check pass
`--check-co2`. Either flag may occur once. Without either flag you get the weighed feed report.

### Units for a weighing and its scans

The Bun commands and offline calculators check both ends of each range. These limits apply to editable
records in these tools. They do not establish that a calibration or measurement is correct.

| Field | Accepted values | How to enter an example |
|---|---|---|
| Recipe `nco_pct` and `pu --nco` | At least 1 mass % | Write a mass fraction of 0.218 as `21.8`. |
| Recipe `density` | Up to 25 g/cm³ (osmium is 22.59) | Enter 1100 kg/m³ as `1.1`. |
| Recipe `density_temperature_k` and route temperatures | At least 100 K | Enter 25 °C as `298.15` and 80 °C as `353.15`. |
| Balance `scale` and scan `correction_gain` | Multipliers from 0.5 through 2 | Enter 100% as `1` and 99% to 101% as `["0.99", "1.01"]` in TOML. |
| Scan `sample_mass_mg` | At least 0.01 mg | Enter 0.001 g as `1`. |
| Scan `enthalpy` (direct or integrated) | Up to 3000 J/g-core | Enter 200000 J/kg as `200`; keep trace power in mW and sample mass in mg. |
| Specimen `temperature_k` during the rest | At least 100 K | Enter 20 °C as `293.15`. |

If a value falls outside these limits, check the original record. The calculator refuses the request
and leaves the input unchanged. Do not replace a real reading with a limit to make it pass.

### Start a new weighing

Choose **Use my files**, open the recipe, then select **Prepare blank record**. You can leave the record
editor empty. The recipe ID and total apply to the recipe currently in the editor. A revised recipe can
change both.

Choose **Enter readings here** to fill the form offline. Select an origin and give the sources for the
weighing and calibration. Enter one net reading per slot. Type a value such as `0.06`, a fraction
such as `3/50`, or a range such as `69.9 .. 70.1`. Leave off quotes and brackets in the form.
Use **Check these readings** to see whether a common calibration can match every programmed mass.

**Save entered record** downloads `entered-weighing.toml`. A mismatch is worth recording too.
The button is unavailable for incomplete or unreadable records. Changing a field requires a new check.
Drafts stay in this tab for the same recipe document until you reload or close it.
Neither checking nor saving replaces the open record. Choose **Open record** to load the saved file
and **Calculate** to use it.

To fill a file in an editor instead, **Save blank record** downloads `new-weighing.toml` without
changing either editor. Fill in its empty fields and choose **Open record**. Keep earlier records intact.

The same blank is available as the `toml` string in the local command's JSON. To print the coating form
in a terminal with `jq`, use the recipe path from the example above.

```sh
bun web/src/calculate.ts weighing-form "$recipe" --pu | jq -erj .toml
```

The coating page includes the PU fields. Omit `--pu` for a feed weighing alone, as on the pad page.

* For a gram recipe, keep the full value from `bases.feed.total`, including a dose solved from the index.
  The example needs `3391989195887/20984712700` g. Rounding to 161.64 g changes the command.
  For `pphp` and `mass_fraction`, enter the intended total in grams. Neither basis supplies a batch size.
* Declare `origin` as `illustrative` for synthetic data or `batch_record` for your own observations.
  Identify the event and calibration. In TOML enter a quoted number or a pair such as `["0.99", "1.01"]`
  for the scale, offset in grams and each net indication in grams. One balance correction applies to
  every separate dispense. Cumulative readings and gross/tare pairs require a different model.
* For the PU check, give the additional water already in the feeds and its source, even if you assume
  zero. Give a reason for each exclusion from the active hydrogen balance. The blank contains no
  finished mass, retained fractions or scan data. Add those only from the corresponding observations.

An incomplete form will be refused. See the [record format and assumptions](../crates/fchem-formulation/CONTRACT.md#weighed-batch-feed-318-partial-bd-554)
and the [pad example](examples/paired-melt.toml) for optional article and calorimetry fields.

For the illustrative polyurethane feed calculation, the polyol arguments below give the name,
mass in grams and hydroxyl number interval. The water mass is in grams. The isocyanate range
is in percent NCO. The index is 105. The output includes the required isocyanate mass interval.
These are conditional stoichiometric calculations. They establish no measured material performance.

**Check the index scale before entering a target.** An NCO to active hydrogen ratio of 1.05
corresponds to an index of 105. Check which groups and sources of water the recipe counts.
The Bun commands and downloadable calculators refuse requested indices below 10 in `--index`,
`target_index` and either band limit. They never multiply an input by 100 for you. A small
*achieved* index can still appear when a recorded weighing misses its target.

```sh
bun web/src/calculate.ts pu --polyol triol 100 54 58 --water 3.5 --nco 48 48.6 --index 105
```

## Can a balance reading keep the index inside a band?

The illustrative coating has a nominal isocyanate index of 105. Suppose you want the index to stay
between 100 and 110 across all the declared assay ranges. The programmed masses give about
100.2465 to 110.0780, so the upper end misses. The recorded batch can be compatible with the command
and still allow values on **both** sides of the band.

Try this local example with a display spacing of 0.01 g and a total error of at most ±0.01 g.
The last command creates a self-contained page. Use a new file name and open the file locally.

```sh
data=crates/fchem-formulation/tests/data
recipe="$data/recipes/illustrative-2k-pu-a.toml"
record="$data/weighings/illustrative-2k-pu-a.toml"
bun web/src/calculate.ts index-window "$recipe" 100 110 0.01 0.01 "$record"
bun web/src/batch.ts --index-window index-window.html
```

The four numbers give the inclusive lower and upper index limits, the spacing in grams and the total
absolute error bound in grams. Use unsigned decimals with at most 12 digits on each side of the point.
Only the error can be zero. Omit the record to study the recipe alone. For your own files use
a `mass_g` recipe with one isocyanate and a PU-CONV-1 target. In the page, edit the limits or open the
two TOML files. Clear the weighing checkbox to check the recipe alone.

| Change from the example | Result for one adjustable mass |
|---|---|
| None | Six display values from 41.44 through 41.49 g meet both index limits. |
| Band of 101 to 109 | Even the required true masses conflict across the assay ranges. |
| Error of ±0.05 g | The uncertainty alone is too large, even before rounding to a display step. |
| Display spacing of 1 g | There is room for the error, but no display value lies inside the remaining interval. |
| Water indication of 61 mg in the record | The six values stay the same. The command and the weighing now conflict. |
| Up to 20 mg residual moisture | The masses still fit. Water already in the other feeds can lower the index below 100 even at the programmed masses. |
| Article indication of 161.1 g | The six values stay the same. The lower bound on loss beyond water-derived CO₂ drops to zero. |

**Why the answers differ.** The [existing Rust calculation](../crates/fchem-formulation/src/equivalents.rs)
gives the index interval [a, b] at programmed isocyanate mass m. Under the stated conventions,
multiplying that mass by a positive factor multiplies the entire interval by the same factor.
All other masses stay fixed. For a band [L, H] and error bound e, acceptable readings lie between
mL/a + e and mH/b − e. Keep only positive multiples of the display spacing, including both boundaries.
Count rounding in e. The [inverse calculation](src/index-window.ts) uses exact fractions.
It makes no change to the recipe. A different mass would need a new formulation and a new record.

- `programmed` gives the result at the labelled nominal assays and across their ranges. The target can
  differ from the nominal result when the recipe already specifies a fixed mass.
- `window` gives the count, first and last indications and both extreme index intervals. Zero is a
  completed result. Inspect `reason` for `assays`, `error` or `spacing`. `max_grid_error_g` gives the
  greatest symmetric error that at least one display value tolerates. Null means no display value fits
  even with zero error.
- `weighed` gives a separate [joint calibration check](#check-a-batch-record). Its index interval uses
  the actual indications and their own uncertainty. The hypothetical spacing and error never change it.
  `inside` means all permitted values fit, `outside` means none fit, and `overlap` means only some fit.
  `weighed.evidence` retains the Rust feed report, including the record sources. With the example
  files you can reproduce that object with `bun web/src/calculate.ts weighed "$recipe" "$record" --check-command --check-co2`.
  Omit `--check-co2` for a feed without a finished article. Omit the record from `index-window` to skip both checks.

**Residual moisture.** The water indication is a separate dispense. The weighing record can also
declare water already in the other ingredients. Rust includes that moisture in the chemical balance
without adding mass. Compare `programmed.range` from the recipe, `weighed.programmed_mass_index`
at the same masses with the record's moisture, and `weighed.achieved_index` at the recorded readings.
The display window always uses the original recipe. It gives no guarantee for additional moisture.

The calculator checks the shift in active hydrogen at the programmed masses using the PU-CONV-1
water equivalent weight of 9.0075 g/eq. It reports the corresponding interval as
`weighed.implied_residual_water_g`. This is an arithmetic check on the two reports, not a moisture
measurement. With an article, the upper endpoint must agree with the water allowance at the joint
loss minimum. The CO₂ ceiling uses the smaller of the available water and half the NCO equivalents,
expressed in moles, at that same point.

**Why 61 mg fails.** Open **Check the individual readings**. Each corrected mass range still includes
its target. Subtracting the two programmed masses cancels the common offset. The 11 mg difference
between the water and catalyst readings would have to shrink to 10 mg. The required scale of 10/11
is below the balance minimum of 99/100. The report identifies this pair and the conflicting limits.

**Where did the mass go?** For the original example the [Rust loss check](../crates/fchem-formulation/src/basis/weighed/co2.rs)
allows water to react ahead of the polyols, consuming two NCO groups per water molecule, and lets
all resulting CO₂ escape. Even then, at least 34.687 g of loss remains unexplained. This estimate uses
the recorded batch. The minimum occurs at scale 0.99 and offset −0.01 g, whereas scale 1 and offset
0 g can reproduce the command. Combining extremes from separate weighings can give a misleading answer.
The **161.1 g article** example has an inconclusive bound. Neither case establishes how much gas
escaped. Measure feed moisture and collect outgoing gas and other volatile material to distinguish causes.

These are conditional arithmetic results. The program cannot authenticate a datasheet, qualify a
formulation for production or establish coating performance. Run `bun test web/src/index-window.test.ts`
to check the corners of the assay ranges and the neighboring display values against the forward model.

## Compare two melting scans offline

The [batch calculator](src/batch.ts) packages the reviewed WebAssembly module, the
[foam recipe](../crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml)
and a [synthetic weighing with two calorimeter traces](examples/paired-melt.toml) in one HTML file.
On a machine with the installed module, give it a **new** output path. It will refuse an existing file.

```sh
bun web/src/batch.ts "$BUILD_SSD/scratch/paired-melt.html"
```

Open that file in Chrome. It checks the embedded module digest before running. No server or upload is involved.
Choose **Stronger repeat** to see a 150% ratio. Choose **Mismatched rates** to see why a ratio is withheld.
**Use my files** opens the two TOML editors. Editing either document clears the answer. Choose **Calculate**
to run both together. The example buttons let you revisit the controls and **My inputs** restores your edits
while the page stays open. Save the inputs to keep them after closing the tab. The page does not persist them.

If your browser restores a different recipe, record or set of limits, the calculator withholds the old
answer when you try to save it. Check the visible inputs and calculate again. An untouched imported
file keeps its original line endings.

### What the example computes

In the reference scan, subtracting the baseline gives 0, 14 and 4 mW at 0, 10 and 20 s.
The two trapezoids contribute 70 + 90 = 160 mJ. The assumed 5 s return time accounts for another
4 mW × 5 s = 20 mJ. After a 1,800 s rest at 289–291 K the second scan gives 80 + 10 = 90 mJ.
Both scans concern the **same core sample**. Its mass and gain have uncertain but identical values across
both scans, so their common factors cancel. The ratio is exactly 90/180 in this example.

The article calculation uses the **reference** trace. There are 15 g of retained capsules with an assumed
80–90% core fraction. Applying the gain and sample-mass ranges gives 17820/101 to 909/5 J per gram of core.
For 12–13.5 g of core in a 162 g pad the full melting estimate is 213840/101 to 24543/10 J.
It assumes complete retention and unchanged core enthalpy. Neither scan establishes how much heat
the pad absorbs on contact or how it recovers overnight.

The separate weighing check asks whether one allowed calibration could give every programmed mass.
For this 165 g batch, the recipe requires about 45.9153 g of pMDI. The synthetic record says 46.4 g
with scale 1 and offset 0 g. All eight programmed masses fall outside their individual corrected ranges.
The recorded feed still defines the example pad. **Check the individual readings** shows the command and
the corrected range side by side. A compatible result would establish only that a match is possible.

### Replay the same answer in the terminal

```sh
recipe=crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml
bun web/src/calculate.ts weighed "$recipe" web/examples/paired-melt.toml
bun web/src/calculate.ts weighed "$recipe" web/examples/paired-melt.toml --check-command
```

For your own files, replace the two paths with the saved recipe and record. **Save weighing** writes the
same JSON line as that command without extra flags. Read `article.latent_capacity.total` for J per article
and `article.latent_capacity.rest_repeat.repeat_over_reference` for the dimensionless ratio.
A single scan can supply a full-transition estimate with no repeat. A weighing alone reports the feed.
**Save command check** writes the second result, which adds `command_match` with the shared balance test.
It does not change the heat calculation.

Each acquisition row is `[time_s, indicated_mW, baseline_mW]` with quoted rational values.
Identify one unchanged core, its history and the source supporting a shared weighing and power calibration.
Give the same heating rate and increasing cycle indices. Include a justified estimate of omitted heat
for each scan. The [record contract](../crates/fchem-formulation/CONTRACT.md) explains the alternatives.
The synthetic source hashes name control labels only. Supply your own source identities and evidence.
The calculator checks consistency of the declarations. It cannot verify the source documents or grant validation.

## Can a pad take up a fixed heat flux for 30 minutes?

In the paired-scan page, choose **Check heat duty** with the 162 g example. Or use the original two files
in the terminal. Rust checks the recipe and weighing, then [heat-duty.ts](src/heat-duty.ts) uses exact
fractions for the thermal inequalities.

```sh
recipe=crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml
record=web/examples/paired-melt.toml
bun web/src/calculate.ts heat-duty "$recipe" "$record" 0.05 25 1620 0.039 0.03 12 50 1800
```

After the paths give area in m², loaded thickness in mm, base specific heat in J/(kg·K), conductivity
in W/(m·K), contact resistance in m²K/W, maximum source rise in K, inward flux in W/m² and duration
in seconds. Use positive decimals with up to 12 digits on each side of the point. Resistance may be zero.
This pad calculator accepts specific heat from 50 J/(kg·K) upward. If a datasheet gives 1.62 J/(g·K),
enter `1620`. The calculator never converts the value for you.
Flux also accepts the exact positive fraction in `sufficient_flux_W_m2`. To check a **Save heat duty**
download, repeat the command with `--check heat-duty.json` or pipe that file to `--check -`. This compares
the entire recomputed JSON line byte for byte, allowing one optional final LF. Use the original inputs.
A matching answer only establishes replay.

For this illustrative 25 mm pad the demand is 90,000 J/m². The generous storage ceiling is 104,198.4 J/m²,
yet conduction limits the duration to at most 1,365.42 s. Select **Try lower flux** to check 20.456 W/m²
for the same duration, or try 35 W/m² to see a case the bounds leave open. The alternative is sufficient
under the assumptions below. The largest possible flux is unknown.

**Same heat, two curves** uses 0.324 m², 10 mm and 6 W/m². The source can rise 12 K. If all transition
heat lies above that window, sensible storage alone falls short of 10,800 J/m². If half of the same total
is distributed evenly across the 12 K, the extra heat capacity suffices. Both curves are hypothetical.
The overall answer stays `Indeterminate`. Measure cumulative heat versus temperature within the window,
loaded properties and contact resistance. Check flux and temperatures at both faces over the whole duty.

### Does any pad in the specified range meet the duty?

Take the same 162 g example at a loaded thickness of 9 to 11 mm and an area of 0.324 m².
The source supplies 50 W/m² for 1,800 s and may rise by 12 K. Choose **Wide range** or
**Tighter range** on the page, or run these commands with the same two paths.

```sh
bun web/src/calculate.ts heat-duty "$recipe" "$record" 0.324 9..11 1500..1800 0.034..0.046 0.02..0.05 12 50 1800 --flux-step 1
bun web/src/calculate.ts heat-duty "$recipe" "$record" 0.324 9..11 1650..1700 0.036..0.042 0.02..0.04 12 50 1800 --flux-step 5
```

| Loaded properties | Sufficient throughout | Unresolved | Ruled out throughout |
|---|---|---|---|
| Wide, 1 W/m² steps | 1 through 4 | 5 through 10 | 11 through 50 |
| Tighter, 5 W/m² steps | 5 | None | 10 through 50 in steps of 5 |

All settings in the table are in W/m². In the wide case even the largest storage budget gives
only 17,475 J/m² at the requested flux. That covers at most 349.5 s. Reducing the flux by 46 steps
suffices. At least 40 steps are necessary. The exact minimum is open.

For the tighter case, 5 W/m² needs at most
`5 × (0.04 + 1800/825 + 0.011/(3 × 0.036)) < 11.62 K` even without melting.
At 10 W/m² storage is at most `850 × 11.8 + 7575 = 17605 J/m²`, below the required 18,000.
Nine downward steps are therefore the smallest change **on this dial**. Select **Try lower flux**
to rerun with just that change. These are conditional model examples. A range does not establish
that any member can be manufactured or that the pad survives a second duty.

Use a single decimal or `low..high` for each of thickness, specific heat, conductivity and contact
resistance. Each is fixed within one run. The area and weighing never vary between controller settings.
For a dial, give a positive decimal step and a requested flux equal to 1 through 10¹² whole steps.
The menu starts one step above zero and ends at the request. Omit `--flux-step` to allow continuous
adjustment. Either form accepts `--melt-window` next and `--check REPORT` last. Curve bounds must
hold throughout the stated range. Changing a limit, step or reading requires a new report.

With ranges or a dial, inspect `family`, `exclusion_bound` and `sufficiency_bound`. Each bound names
the property values used. The two `at_ceiling` records can refer to different face temperatures.
`controller.unresolved_ticks` uses inclusive step numbers. A null `sufficient_through` gives no
positive setting to recommend. Only a proved minimum populates `decrease.minimum_on_this_dial`.

### Which part of the melting curve would settle the question?

Choose **Same heat, two curves**. Open **Use a partial melting curve** and choose **Find useful readings**.
The calculator asks how much of the first full melting heat the pad has absorbed by a given temperature.
For the same 6 W/m² load, try the two illustrative rows separately.

| Pad rise in K · lower fraction · upper fraction | Conditional result over 1,800 s |
|---|---|
| No rows | Indeterminate. Full melting heat alone leaves the timing open. |
| `8 0.30 1` | Sufficient. At the face ceiling the pad would have taken up at least 10,911 J/m². |
| `12 0 0.15` | Excluded. Even the generous storage limit falls to 10,710.45 J/m². |

Supply cumulative **equilibrium** fractions in [0, 1] from one initial state. The temperature rises
are in the pad relative to that state. Use the same loaded article and heating history as the duty.
Subtract base sensible heat. Correct instrument response and bound baseline and transfer errors before
using a scan. A partial instrument integral or the ratio of the second scan to the first does not establish
these bounds. No curve is inferred from the measured total. The rows are conditional assumptions.

```sh
recipe=crates/fchem-formulation/tests/data/recipes/illustrative-visco-pcm-b.toml
record=web/examples/paired-melt.toml
bun web/src/calculate.ts heat-duty "$recipe" "$record" 0.324 10 1620 0.039 0.03 12 6 1800 --melt-window
bun web/src/calculate.ts heat-duty "$recipe" "$record" 0.324 10 1620 0.039 0.03 12 6 1800 --melt-window 8 0.30 1
bun web/src/calculate.ts heat-duty "$recipe" "$record" 0.324 10 1620 0.039 0.03 12 6 1800 --melt-window 12 0 0.15
```

Give up to 32 triples after one `--melt-window`, in order of strictly increasing positive rise.
For example, `--melt-window 8 0.2 0.5 11 0.4 0.45` describes two uncertain readings.
The bounds must allow a nondecreasing curve. An upper bound just short of the face limit cannot
cap later uptake. No slope or interpolation between readings is assumed.
Append `--check heat-duty.json` to recompute a download with the same documents, load and rows.
Omit the option entirely to reproduce reports made with full heat alone.

In `melt_window.at_ceiling`, a fraction below `necessary_fraction_at_face_ceiling` at the stated
face limit excludes the duty. A lower bound reaching `one_sufficient_reading.fraction_at_least`
by its stated rise suffices. These are separate tests. For this example, less than 0.1618 by
11.82 K rules out the load and at least 0.283 by 10.2815 K suffices. Gaps between the tests can
remain. A null suggested reading gives no test of that kind. The original flux suggestion and
`source_rise_sufficient_K` use sensible heat alone even when `sufficient_by` credits melting.

### Assumptions and bounds

One uniform, fixed, one-dimensional slab starts at uniform temperature with its sides and rear insulated.
An adjustable heat source supplies constant flux `q` for time `t` through resistance `R`, subject to
a rise limit `Δ` above the initial pad. Conductivity `k` and base specific heat `cp` are constant.
There is no internal heating, flow or mechanical work. Additional equilibrium enthalpy is differentiable,
nondecreasing and bounded by the first scan's transferred full heat `L` for the one retained capsule
slot. Other transitions and phase lag are outside the model. The calculator refuses multiple capsule slots.
The repeat ratio never scales `L`. The duty verdict is conditional and estimated. The product verdict
remains `Indeterminate` with thresholds unset (OPEN-OWN-11). No claim about comfort or repeated service follows.

Let `d` be thickness in metres, `A` area, `m` whole mass in kg and `C = m cp / A` areal base heat capacity.
The subscripts “lo” and “hi” below use the endpoints returned by the weighing. They need not occur together.

* **Necessary.** Contact leaves `H = Δ − qR` for the pad. A positive duty requires `H > 0`.
  Everywhere the rise is between zero and `H` by comparison with the front temperature limits.
  Write `U = C_hi H + L_hi / A`. Energy density above the initial state obeys `0 ≤ u ≤ U/d`.
  At elapsed time `s`, total energy per area is `E = qs ≤ U`. Packing that energy as close as possible
  to the front gives the least first moment `M = ∫ x u dx ≥ d E²/(2U)` over `0 ≤ x ≤ d`. To see this,
  fill to `U/d` up to `x = d E/U` and zero beyond. The difference in energy densities times `x − d E/U`
  is nonnegative everywhere and the totals agree. Integrate `u_s = k T_xx` by parts using the insulated
  rear to get `M′ = k [T(0,s) − T(d,s)] ≤ kH`. Initially `M = 0`. Thus `t ≤ min(U/q, 2kHU/(d q²))`.
  A strict violation excludes the duty. Equality alone leaves it open.
* **Sufficient.** Ignore all transition heat. Consider a front layer of depth `b = d/n`, with volumetric
  capacity `C_lo/d` and an insulated cut. Its flux ratio `w = −k T_x/q` solves the heat equation,
  starts at zero in the interior and has boundary values 1 and 0. Hence `0 ≤ w ≤ 1 − x/b`.
  Its front temperature exceeds its mean by at most `q ∫ (b − x) w dx / (kb) ≤ qb/(3k)`. The mean
  rises by `qtn/C_lo`. This comparison temperature is nondecreasing in time by comparison with a later
  start under the same flux. Extend it flat behind the cut. It has continuous slope and bounds the
  whole slab from above, since any added heat capacity multiplies a nonnegative time derivative.
  It suffices that `q [R + tn/C_lo + d/(3kn)] ≤ Δ`. The smallest bracket over positive integers uses
  the first `n` with `n(n+1)t/C_lo ≥ d/(3k)`, by subtracting adjacent terms. Dividing `Δ` by that bracket
  gives the sufficient flux. This comparison changes no physical dimension of the pad.
* **Partial melting curve.** Let `F(z)` be the fraction absorbed by a pad rise `z`.
  Cap `L_hi` in the necessary calculation by multiplying it by the smallest upper fraction
  at or beyond `H` (default 1). Solving `U ≥ max(qt, d q² t / (2kH))` for the minimum fraction
  gives the necessary reading. The full latent inventory in the report stays unchanged.
* **First arrival at the face limit.** Temperature is nondecreasing in time by comparison with
  a time shift under the same imposed flux. Thus `k T_xx = u_s ≥ 0`, so `−q/k ≤ T_x ≤ 0`.
  At first arrival the rise at fractional depth `y` must be at least `max(0,H − B y)` with
  `B = qd/k`. At least `a(z) = clamp((H − z)/B, 0, 1)` of the pad has then reached rise `z`.
  Integrate this ramp to obtain a sensible lower bound `C_lo a(0) [H − B a(0)/2]`.
  In order of increasing rise, let `f_i` be the running maximum lower fraction, initially zero.
  Add `(L_lo/A) Σ a(z_i) (f_i − f_previous)` for the latent contribution. Each increment counts
  only once. If the sum of the two bounds reaches `qt`, the ceiling cannot be reached before
  the duty ends. This includes equality. For a suggested single reading the calculator uses
  `z = H − B` when positive, otherwise `H/2`, and solves the same inequality for a sufficient
  fraction at that rise. Other combinations of readings can work too.
* **Ranges and controller steps.** The storage ceiling increases with the available rise, the
  upper mass and specific heat. The conduction time cap also increases with `k/d`.
  Use the smallest resistance and thickness and the largest conductivity and specific heat to
  exclude the entire range. Reverse these choices for sufficiency. This maximizes the comparison
  rise for every cut and minimizes the first-arrival ramp pointwise. Correlations that keep these
  corners from coexisting can make the bounds loose. No fitted joint distribution is assumed.
  As flux increases, `H` falls or stays fixed. The cap on accessible latent heat can only decrease
  because more upper readings apply. The first-arrival ramp only drops. Required energy and the
  comparison rise increase. Two binary searches therefore bracket the gap without skipping a
  possible setting. Each boundary report includes the calculation at its own flux.

### Next use after a bath

The [worked overnight example](../docs/delivery/BD-554/README.md#which-listed-rest-covers-the-next-use)
runs through `exposure.py duty`. The command uses the same comparison, storage, moment and dial searches.
For this calculation the mass is fixed per article. `C` is the heating capacity per unit area.
`L₋` and `L₊` below are the low and high **recovered** latent energies per unit area. Each article
starts from its own stage temperature. All rises refer to that start. The equilibrium fraction `F`
is continuous and linear between specified knots. The time comparison and slope bounds above still
apply at corners by smoothing the enthalpy curve, keeping the same lower and upper heat capacities
and passing to the limit. A jump would need a separate treatment.

For a segment from rise `a` to `b` with fraction increment `w`, add
`w clamp((z − a)/(b − a), 0, 1)` to `F(z)`. Thus the latent cap at the source limit is `L₊ F(H)`.
For the first-arrival test integrate that segment along the ramp. Write
`P(z) = ∫₀¹ max(0, H − B y − z) dy`, where `B = qd/k`. The segment adds
`L₋ w [P(a) − P(b)]/(b − a)`. The separate first-use option `--melt-window` supplies inequalities
at individual readings. It cannot use these slopes.

**Earlier absorption can suffice.** Write `T` for pad rise and `ℓ` for absorbed latent energy per area
at a position, scaled so its depth average is the energy per pad area. In fractional depth `y`,
`C T_s = (k/d) T_yy − ℓ_s`, with `ℓ_s ≥ 0`. Compare with the purely sensible solution at the same
flux. The difference has insulated boundaries. Every unit of latent energy absorbed at least
`τ = 4Cd/(9k)` seconds before the end reduces the final face rise by at least `0.95/C` per unit area.
Indeed, the insulated heat kernel at the front after lag `u` is

```text
1 + 2 Σ_{n≥1} cos(nπy) exp(−n²π²ku/(Cd)).
```

For `u ≥ τ`, the sum including the factor 2 has magnitude at most `2 Σ exp(−4n) < 2/49 < 0.05`
since `π > 3` and `exp(4) > 50`. Later absorption also cools the face because the heat kernel is
nonnegative. The maximum face temperature occurs at the end under constant flux.

Use the whole-pad sensible upper rise `U = qt/C + B/3`. For `t > τ` and `U > H` the required
early uptake is `Y = C(U − H)/0.95`. At `t − τ`, compare the actual mean rise with
`m = [q(t − τ) − Y]/C`. Below `m`, conservation already gives more than `Y` latent uptake.
At or above `m`, bound the average fraction for each segment from below by

```text
w max(0, 1 − ∫₀¹ max(0, b − m − B(½ − y)) dy / (b − a)).
```

To see why, the actual profile has slope in `[−B, 0]`. Its difference from the line
`m + B(½ − y)` is nondecreasing and has nonnegative mean. On any rear interval, its integral
is therefore nonnegative. The positive deficit below `b` lies on a rear interval, so its integral
cannot exceed that for the line. Extending the segment below zero fraction only lowers its contribution.
Multiply the sum by `L₋`. If it reaches `Y`, both mean cases suffice. The `earlier` record gives
the time, split mean, target and conditional lower bound. This last bound applies only on the higher
mean branch.

**Late heating can exclude a load.** Set `M = C + L₊ s`, where `s` is the largest segment slope
`F′` over segments whose intersection with `[0, H]` has positive width (segments starting strictly
below `H`, or `0` if melting starts at or above `H`). On any feasible duty, temperature stays in
`[0, H]` and never decreases, so enthalpy is only traversed on `[0, H]`. Because `F` is continuous
and piecewise linear, a segment starting at `H` meets `[0, H]` in a single point of zero width and
adds no heat capacity on `[0, H]`, whereas a segment straddling `H` (`a < H < b`) keeps its full
slope unchanged on `[a, H]`. Over the last `v = Md/(6k)` seconds, comparison with a slab of
constant areal capacity `M` gives a lower bound on the actual rise. In fact `M T_s ≥ (k/d) T_yy`
holds throughout any feasible run because `0 ≤ T ≤ H` and temperature never decreases.
The initial profile for this comparison is the profile at `t − v`. Its insulated evolution at the
front stays above its original mean because the profile is nonincreasing in depth and the mean is
conserved. The additional rise from the imposed flux at the front after time `v` is

```text
qv/M + B [1/3 − (2/π²) Σ_{n≥1} exp(−n²π²kv/(Md))/n²].
```

This follows by subtracting the particular solution `qs/M + B(1/3 − y + y²/2)` and expanding
the initial difference in insulated cosine modes. Every exponential is less than `1/4`, so the
bracket exceeds `1/4`. At the start of this interval the mean is at least
`[q(t − v) − L₊ F(H)]/C` for any feasible duty. Adding the face rise and requiring at most `H`
gives the additional time cap

```text
max(v, [C H + L₊ F(H)]/q − (d/k)[C/4 − (M − C)/6]).
```

The maximum with `v` leaves shorter runs alone. Only a strict violation excludes by `diffusion`.
The calculation retains `late_diffusion` when it tightens the storage cap.

Both comparisons preserve the dial ordering. As flux increases, the early target rises and the split
mean falls. The line spreads more, which can only increase its integrated positive deficit at fixed
mean. For the late diffusion cap, increasing flux decreases or fixes `H = hot_K − initial_K − qR`,
so the set of segments with `a < H` can only shrink; therefore `s`, `M` and `v` decrease or stay
fixed, the time penalty `(d/k)[C/4 − (M − C)/6]` increases or stays fixed, and the storage time
`[C H + L₊ F(H)]/q` decreases. Taking the minimum of storage time with
`max(v, [C H + L₊ F(H)]/q − (d/k)[C/4 − (M − C)/6])` therefore decreases or stays fixed even across
chart knots or sign changes of the time penalty. This applies only to the continuous reheat law and
leaves the separate first-melt `--melt-window` inequalities and unadmitted `Estimated` scope
unchanged. Each search uses exact rational arithmetic on the supplied inputs, including the binary64
cooling outputs. This does not bound the underlying numerical or physical errors of the recharge
model.

### Melting scan thresholds

For `exposure.py duty --scan-targets`, fix one article, one rest and the requested positive flux.
Find the smallest recovered latent energy per area `L` that avoids exclusion, then the smallest
that establishes sufficiency. These invert the comparisons above. Neither one locates the exact
transition of the heat equation. Put `X = qt`, `H = hot_K − initial_K − qR`, `B = qd/k`, `a = F(H)`
and `s = max F′` over the same reachable segments that overlap `[0, H]` with positive width (`0`
when melting starts at or above `H`). If `H ≤ 0`, no finite heat suffices or avoids exclusion.

Write `D(z,p)` for the least nonnegative `L` with `Lp ≥ z`. It is zero when `z ≤ 0`, infinite
when `z > 0` and `p = 0`, and `z/p` otherwise. For positive head the necessary threshold is

```text
max( D(max(X, XB/(2H)) − CH, a),
     min(D(6kt/d − C, s), D(X − CH + BC/4, a + Bs/6)) ).
```

Storage and the depth moment both have to hold, so `CH + La` must cover the larger demand.
The late time cap is a maximum. Either its lag `(C + Ls)d/(6k)` covers the entire duration or
its other term must reach `t`. Solving these inequalities gives the inner minimum. A nonpositive
time penalty makes the second alternative automatic once storage passes. When no melting is
reachable (`a = 0` and `s = 0`), any pure-sensible storage, conduction or diffusion exclusion makes
`necessary` infinite (`null`), because no finite latent heat above `H` avoids exclusion.

The sensible-only test gives a sufficient threshold of zero when it passes. Otherwise let `E`
be the average sensible energy per area along the lower ramp `max(0, H − By)` and `f` the average
of `F` there. First arrival requires `E + Lf ≥ X` to certify the duty. The earlier-absorption
comparison gives another way to certify it. With `g` the sum of the lower segment fractions at
the split mean above, use

```text
min(D(X − E, f), D(Y, g)).
```

Omit the second term if `t ≤ τ` or `q(t − τ) ≤ Y`. Equality at a finite threshold satisfies
the corresponding test. Multiplication by pad area gives the recovered joules in `heat_targets`.
A null threshold denotes infinity.

To infer a target for the original full melting scan in J/g of core, divide each joule threshold
by the selected grams of core times the recovered fraction weighted by **melting** shares. At
zero recovery, zero demand stays zero and a positive demand is unreachable. Take each maximum
separately across the articles. One shared scan has to work for all of them, regardless of counts.
Intersect the resulting bands with the retained scan, which is a singleton for a selected joint
point. Below the necessary threshold at least one article is excluded. At or above the sufficient
threshold all pass the conditional comparison. The gap remains unresolved.

## Do earlier temperature readings identify a gain on contact three?

Open **Try paired temperatures** under Research → Measurements in a site build with this tool.
Load case 39 and use three pairs. Enter a range of 0.0329 to 0.0331 m² K/W for the contact
between probe and layered foam at 50 kPa. The interpolated comparison now favors the layered
foam. Try 0.0335 at both ends to see how a different buried join can change the answer, even
with that face resistance fixed. The uniform control stays at 0.005. Both examples are simulations.

**Save readings** includes the selected temperature pairs, duty, source label and any face limits.
**Save comparison** adds the case indices, exact fractions and heat predictions that set each
interval. To replay the readings offline, put the first download in the project folder.

```sh
python3 -IB docs/delivery/BD-554/probe_replay.py --readings probe-readings.json --between --both --offset-K .008
```

Compare `between` with `conditioned` when using face limits. Check the corresponding
`_free_error` entries before relying on stable calibration. A missing fit needs investigation.
[The experiment notes](../docs/delivery/BD-554/README.md#would-measuring-the-face-resistance-settle-case-39)
give the scope, sensor assumptions and the two modeled joins.

## Composition, identity and admission

```sh
bun web/src/calculate.ts formula 'CuSO4·5H2O'
bun web/src/calculate.ts smiles 'OCCO'
bun web/src/calculate.ts admit H2O
bun web/src/calculate.ts admit H2O --submit model
```

`formula` counts atoms and charge. `smiles` takes a single structure, with no title, and returns the
full molecule ID or a refusal. Keep punctuation inside shell quotes. The two water submissions
show how the admission gate works. The enclosure recomputed from the formula and atomic-weight
table can receive a `Verified` molar-mass receipt. Attach a model card to those same bounds and the
gate refuses. The receipt applies only to that definition.

The default submission is `honest` in g/mol. Other submission modes are `wide`, `narrow`, `shift`
and `model`. For the document form give one formula and optionally one unit and one mode.

```sh
printf 'formula H2O\nunit kg/mol\nsubmit honest\n' | bun web/src/calculate.ts admit --input -
```

## Molecular-weight distributions and exposure histories

Start a GPC trace with the amount basis (`number` or `weight`) and the slice unit
(`g/mol`, `kg/mol` or `kDa`). A basis alone means g/mol. Name the calibration standard on line 2,
including the name alongside any lot number. A row of numbers there could be a lost first slice.
Then give one increasing molar mass and relative amount per line, separated by whitespace.
The calculator converts declared kDa or kg/mol to g/mol before checking the minimum of 10 g/mol
per slice. For 2 kDa write `2` under `number kDa` or `2000` under `number g/mol`. Cutoffs and
reported averages always use g/mol. Saving the input preserves the original units.

In this number-basis example the two amounts are equal.

```sh
printf 'number\npolystyrene\n100 1\n200 1\n' | bun web/src/calculate.ts mwd -
```

The number average is 150 g/mol, the weight average is 500/3 g/mol and the dispersity is 10/9.
These moments describe the stated trace and calibration.

To count chains below a chosen mass, add `--below-g-mol`. Give a decimal of at least 10 g/mol
with up to 12 decimal places. A slice at the cutoff stays out. Try these synthetic traces.

```sh
printf 'number\npolystyrene\n100 1\n300 3\n' | bun web/src/calculate.ts mwd - --below-g-mol 200
printf 'weight\npolystyrene\n100 0\n200 3\n400 2\n' | bun web/src/calculate.ts mwd - --below-g-mol 200
```

Both give Mn = 250 g/mol, Mw = 280 g/mol and Đ = 28/25. The first result's `below` object
has `number_fraction` equal to `1/4` and `mass_fraction` equal to `1/10`. One of four chains
is below 200 g/mol. It contributes 100 of the total 1000 mass units. In the second trace
the amount at 100 g/mol is zero. Change the cutoff and the ranking reverses twice.

| Strictly below (g/mol) | A · chain share | A · mass share | B · chain share | B · mass share |
| ---: | ---: | ---: | ---: | ---: |
| 200 | 1/4 | 1/10 | 0 | 0 |
| 300 | 1/4 | 1/10 | 3/4 | 3/5 |
| 400 | 1 | 1 | 3/4 | 3/5 |

In a local site build, open the GPC figure (`/#gpc`), expand **Check your own trace or
compare two** and select **Compare a second trace**. The examples above are loaded as
A and B. Paste a trace or choose **Open file**. **Save input** and **Save result** give you
the text and the JSON for that side. In **Across all cutoffs**, select any gap or interval
to use its cutoff above. **Save comparison** gives you both results with the largest gap in
each direction. Reproduce the same JSON from the two saved inputs with

```sh
bun web/src/calculate.ts mwd trace-A.gpc --against trace-B.gpc --below-g-mol 200
```

Either trace can be `-` for standard input. Omit `--below-g-mol` to compare all cutoffs without
picking one. The two amount bases may differ. Both traces must name the same calibration
standard. Check that the methods and sampling are comparable before interpreting the difference.

The reader checks the original traces with the installed Rust module. For a slice at mass M,
number share f gives mass share f M / Mn. For weight input it uses the same relation in reverse.
It merges the two ordered sets of positive slices and evaluates the strict shares just before
including each new mass. Between adjacent masses u and v, every cutoff T with u < T ≤ v gives
the same answer. Tied largest gaps use the first such upper limit. Outside those intervals
the shares agree. Zero amounts have no effect.

Read `comparison.number` and `comparison.mass` separately. Each `order` is `equal`,
`first_never_lower`, `second_never_lower` or `crosses`. In this example both cross.
The greatest excess of A over B by number is 1/4 at 200 g/mol, while by mass it is 2/5
at 400 g/mol. B leads by 1/2 on both measures at 300 g/mol. These are **percentage-point
differences** when multiplied by 100. Neither share measures migration or coating tack.

For a history each line gives exposure or recovery, duration in seconds, temperature in kelvin,
ambient relative humidity as a fraction, medium, strain and irradiance in W/m². The terminal
calculator requires at least 100 K for every segment. For a temperature recorded in °C, add
273.15 before entering it. For example, enter 32 °C as `305.15`. A reading below 100 K stops
the command and identifies the segment. The calculator never converts a reading on its own.

```sh
printf 'exposure 86400 305.15 0.5 artificial-sebum 0 0\nrecovery 86400 296.15 0.5 air 0 0\n' |
  bun web/src/calculate.ts history -
```

The two segments total 172,800 seconds. Reversing them changes the history ID. No material response
or service lifetime follows from the ID.

## Inputs, outputs and installation

- Each calculation writes one JSON line. A result exits 0, a refusal exits 2 and an unavailable or
  inconsistent installation exits 1. Inspect the actual verdict and scope in each answer.
- Documents use UTF-8, up to 256 KiB each. Use one regular file per input, or `-` for at most one
  piped document. The two weighing files cannot contain a line consisting of `%%RECORD%%` or
  `%%ARGS%%`. These delimiters belong to the module interface.
- `--engine` gives the module digest and embedded build identity checked against
  [the pinned manifest](src/wasm-manifest.json) and [the claim review](src/claim-review.json).
  A matching module identifies the reviewed build. It may predate source changes in this checkout.
- `web/wasm/pkg/engine.wasm` is outside Git. If it is missing, run `cd web && bun run wasm:restore`
  in a subshell to look for a local reviewed copy. See [the recovery tool](src/restore-wasm.ts)
  for the file option. If no copy is available, the terminal calculator cannot run. It never
  downloads or substitutes an engine.
- Run `bun test web/src/calculate.test.ts` for the direct bridge comparisons, document boundaries
  and failure cases.
