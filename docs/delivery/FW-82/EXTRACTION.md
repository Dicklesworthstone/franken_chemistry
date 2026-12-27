# What did the solvent remove?

Two successive washes of a synthetic film remove **2.46048% to 2.53924%** of its initial dry mass. The raw
dry weights alone allow the loss to be below 2.45%. The paired collections rule that out. A common blank,
a known spike and the material recovered from each wash constrain the same two losses.

From the repository root, try the [record](extract.json) with the [reader](extraction.py).

```bash
D=docs/delivery/FW-82
python3 -IB "$D/extraction.py" "$D/extract.json" --max-extracted 0.0245
python3 -IB "$D/extraction.py" "$D/extract.json" --max-extracted 0.025 --json
```

The first trial limit fails for all admissible readings. With a limit of 2.5%, either outcome is possible.
Equality meets the limit. Neither limit is a product requirement. Omit `--max-extracted` for bounds alone.
Use `-` for the record or the optional recipe to read one input from standard input.
The reader compares exact fractions before rounding. The display rounds the lower bound down and the upper
bound up. Use `--json` for the exact fractions, especially when the trial limit falls near an endpoint.

## The two mass balances

The initial dry film and its support weigh 599.85 to 600.15 mg. After two washes the same support and the dry
residue weigh 597.25 to 597.75 mg. The support weighs 499.95 to 500.05 mg throughout. Subtraction alone allows
2.10 to 2.90 mg to have left the film. Each wash also has its own pre-tared collection vial.

| Dried collection | Indicated gain (mg) |
| --- | ---: |
| Solvent blank | 0.08 to 0.12 |
| 4 mg control through the same path | 3.30 |
| First wash | 1.60 |
| Second wash | 0.60 |

Suppose a single blank b and fractional recovery r apply to every collection. Then `r = (3.30 − b)/4`.
The removed mass is `(1.60 − b)/r + (0.60 − b)/r`, between 392/159 and 408/161 mg. Both ends are consistent
with the intermediate weighing. Dividing by the corresponding initial dry mass gives the range above.
The two `measurement.endpoints` in the JSON answer show all the weights and the calibration needed at each end.

An inconsistency can hide between washes. Suppose the film lost exactly 2 mg and then 0.5 mg, the vials gained
1.65 mg and 0.60 mg, and the blank could be anywhere from 0 to 0.30 mg. With the same 4 mg control, the first
wash needs a blank of zero and the second needs 3/14 mg. No single blank works. Repeat the controls before
interpreting either result.

## Would the ideal network explain this much material?

Use the [staged command](../../../annex/README.md#build-on-a-mac) with
[the network recipe](../../../data/journeys/j-b-01-network/recipes/network.toml) to try a separate question.

```bash
D=docs/delivery/FW-82
R=data/journeys/j-b-01-network/recipes/network.toml
python3 -IB "$D/extraction.py" "$D/extract.json" --recipe "$R" --fchem fchem
```

The reader checks the BLAKE3 digest of the recipe in the record. It passes those bytes and the stated conversion,
functionalities and water treatment to [`fchem network formed`](../../implementation/NETWORK_FORMED.md).
It checks the command, input digest, result schema and lack of admission. A different recipe, a different
water convention or an unreadable assay stops the comparison.

There are two denominators. The extraction fraction uses the initial **dry** film. The network uses the mass P
of **reactive precursors as applied**, including water. For a representative deposit the reader multiplies the
wet deposit mass, after subtracting the same support, by the share of the recipe in the network. Ingredients
listed in `excluded_slots` stay outside P. The applied mass can exceed the initial dry mass.

Write M for the dry mass removed. Test an explanation in which S mg of the original reactive mass stayed loose.

```text
M = S − missed + other                 0 ≤ S ≤ P
```

* `other_mg_max` bounds contributions from outside that loose inventory. Examples include soluble additives,
  reaction products gained from the medium and fragments released by damage during extraction.
* `missed_mg_max` bounds loose inventory lost before the first wash or left uncollected in the film. This
  allowance must also cover changes of mass basis, including any gas lost from that inventory. Collection
  inefficiency is already accounted for by r.
* Use `null` for each unknown bound. Zero asserts that the contribution is absent. With both unknown, any
  initial loose share from zero to one can fit this accounting. A small final wash cannot establish exhaustion.

The example allows up to 0.40 mg of other material and 1.5 mg of missed material. At 95% conversion, the model
leaves far too little loose material to account for the removal under those assumptions. Change both ends of
`network.conversion` in your own record to `"0.90"` and the ranges overlap. Overlap leaves the question open.
It cannot establish that a particular assay produced the observed readings.

The output gives the least amount of other release needed to explain an excess, and the least missed amount
needed to explain a shortfall. These are separate lower bounds. They follow from the model enclosure, before
applying the trial allowances. Use them to design a control. Assay the extract for additives, check a reference
network for damage and measure what remains in the residue.

## Using your own record

Use `origin` of `user-supplied`. Identify the coupon, batch and state. Give the solvent, duration of **each**
wash, temperature in kelvin, solvent volume in mL per gram of initial dry coating, method, drying endpoint and
collection method. Use the same procedure for one to eight successive washes of the same coupon. The numerical
readings are quoted nonnegative decimal strings. Repeat a value to give an exact point.

* Give bare support mass, applied gross mass before drying and dry gross masses in mg. Gross readings include
  the support. The method assumes a stable support and no dry mass added between weighings. Use `null` for
  `applied_gross_mg` when it is missing and omit the recipe comparison.
* Give the gains relative to the tare of each collection vial. The blank is a nonnegative residue. The
  positive control must resolve a positive spike above the blank. Recovery cannot exceed one.
* Set `network` to `null` for extraction alone. To compare, record why the wet deposit represents the recipe,
  the basis of the allowances, the recipe digest, the water treatment, group counts and the bounds on conversion
  of the limiting groups. The record cannot select the executable. Pass a trusted `--fchem` path.

## How the bounds are checked

For vial gain y and wash loss m, `y = b + r m`. Set `a = 1/r` and `k = b/r`. Each vial then gives two linear
constraints, `a y_lo − k ≤ m ≤ a y_hi − k`. The spike gives the same constraints with m restricted to the
control dose. Subtract each m from the preceding dry weighing and keep the remaining net mass nonnegative.
All readings must fit together. Separate marginal extremes need not occur at the same calibration.

For a ratio with positive denominator D, scale every variable by `1/D`, retain that scale as an unknown and
fix the scaled denominator to one. The [exact solver](../BD-554/melt_window.py) checks feasible endpoints
and their optimality against the inequalities. Infeasibility requires a checked contradiction. An exhausted
pivot budget gives no decision. The [tests](test_extraction.py) reconstruct the weighing histories, including
the intermediate weights, and exercise the model comparison when run with `--fchem PATH`.

These calculations are unadmitted estimates under explicit assumptions. Plan §39.7 keeps protocol-specific
extractables separate from chemical sol. Inferring sol requires an established extraction mapping, evidence of
exhaustion and an intact network. The comparison establishes no mechanism, tack or service life.
