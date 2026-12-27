# Can vapor measurements separate naphthalene activity from melting?

**Estimated, 21 December 2026 · fc-bd-001-3szj9 remains open.** A matched pair of undersaturated liquids
at 310 K could distinguish three liquid models without using a melting curve. The one ethanol vapor table
found here cannot do that alone. Tight error allowances give internally conflicting observations. Wider
allowances remove those conflicts in the two cooler baths. Neither set of allowances has a calibration
record. There is no basis for assigning the saturation error to one particular crystal or solvent.

## What to measure first

Use two independently assayed single-phase liquids at the **same** temperature and total pressure,
310 ± 0.02 K and 101 kPa. Prepare naphthalene at mole fraction 0.0200 ± 0.0005 in ethanol and in
heptane. Determine the equilibrium naphthalene fugacity in each with a common calibrated standard,
including carrier, vapor nonideality, pressure and sampling corrections. Require a bound of 0.05 per
natural log fugacity, including systematic errors. This is a precision target. No measurement attaining
it is claimed. Verify stock identity, water, purity, concentration after equilibration, absence of crystals
or a second liquid, pressure matching, convergence from both directions and independent replicate
preparations. Retain both raw signals, blanks, uncertainties and exclusions. Freeze the analysis and
withhold the paired observations independently.

Run the [vapor comparison](../delivery/BD-554/BATH.md#can-two-vapor-readings-distinguish-the-liquid-models)
with `solute_transfer`. Use the two solute fraction intervals above and the same temperature interval,
with the original and modified group tables for this system. Omit the vapor readings when making the
forecast. With the reported bands the smallest gap divided by four is about 0.061 per reading in log
units, above the 0.05 target. The calculator example uses synthetic liquids. No paired measurements
have been added here.

At common T and p the same pure-liquid reference cancels from
`ln(f_N in ethanol / f_N in heptane) = ln(x_E γ_NE) − ln(x_H γ_NH)`, where both x's denote **solute**
fractions. A solid free energy never enters the expression. Allow both concentrations to vary independently.

| Liquid description | Predicted log ratio at 310 K |
| --- | ---: |
| Ideal | −0.050011 to 0.050011 |
| Original UNIFAC | 1.488959 to 1.612969 |
| Modified UNIFAC (Dortmund) | 1.107604 to 1.244872 |

Compare each interval to the measured log ratio ±0.10. Retain every overlapping model, including none.
The closest two bands still have **0.04408** clearance after expanding each by 0.10. I expected the two
group models to overlap. Lower bounds on the same clearance at 298.15, 300, 313.15 and 320 K were
0.06692, 0.06287, 0.03925 and 0.03045. This is a conditional design calculation made after seeing ethanol
compositions. It cannot transfer a result at one concentration to saturation.

In [Cui et al.](https://trc.nist.gov/ThermoML/10.1021/je800628a.html), two ethanol and six heptane
saturation rows at strictly colder temperatures exceed the proposed upper concentration even after the
existing ±0.001 composition and temperature allowances. This comparison assumes a continuous increasing
liquidus of the relevant phase. Neither 298.15 nor 300 K has such a colder ethanol witness. Center-point
tangent tests found no refusal. They do not establish phase stability over an entire box. Directly
identify the equilibrated solids and repeat near saturation before attributing a discrepancy to the solid.
The earlier 25/87 temperature hits (19 original refusals) and 8/16 concentration hits stand.
See [BATH.md](../delivery/BD-554/BATH.md).

## What the search found

The 55-query search covered vapor equilibria, headspace, gas partition, chromatography, Henry constants,
osmotic pressure and excess free energy. No qualifying independent pair or traceable dilute substitute
surfaced. I had expected a dilute lead. [Solv@TUM](https://doi.org/10.14459/2018mp1452571.001) has six
other solvent entries for naphthalene in the inspected distribution. A partition estimate derived from
solubility reuses the solid constraint. Infinite dilution would still require a transfer argument.

[Cheméo ethanol](https://www.chemeo.com/mid/10-160-c/Ethanol_Naphthalene) does report both liquid and
vapor ethanol fractions, contrary to the initial expectation. The original Dortmund link did not yield
the primary experiment or its uncertainty budget. The [heptane page](https://www.chemeo.com/mid/16-847-e/Heptane_Naphthalene)
does not supply the missing vapor pair. Keep the ethanol table retrospective. A pressure and temperature
preview ended one line early. Preserve the original 27 comparisons (21 at 298.15 K and six at 313.15 K),
seven additional comparisons with row 22 at 298.15 K and 20 warmer controls. The 54 pairs reuse 22 rows.
Two unusual 343.15 K rows (6 and 7) retain their published axes.

## Consistency before model comparison

Assume an exact common temperature within each bath and a single stable binary liquid branch. Bound each
component's log fugacity transported to common pressure by `ln(P y / 1 kPa) ± 0.001`, including gas and
pressure corrections inside that allowance. Use complements of ethanol for both naphthalene fractions.
No independent evidence puts the actual corrections inside these bands.

For increasing solute fraction x, let d be the increase in log naphthalene fugacity and e the decrease
in log ethanol fugacity. Stability requires both nonnegative. Integrating Gibbs–Duhem further requires
`r_low d ≤ e ≤ r_high d`, with r = x/(1−x) bounded over the two endpoints. Try both concentration orders
where possible and relax interval correlations. A disjoint pair fails even this relaxation. Overlap is
inconclusive. The last column counts the smallest set of rows touching every conflicting pair, obtained
by exhaustive subsets of each isotherm. It does not identify bad measurements.

| Scenario | ±x, ±P (kPa), ±y incl. rounding | Conflicts at 298.15 / 313.15 / 343.15 / 353.15 K | Minimum rows in those baths |
| --- | --- | --- | --- |
| Printed vapor precision | .00055, .0055, .00005 | 14/28, 3/6, 9/10, 5/10 | 3, 1, 3, 2 |
| Liquid and pressure stress | .00105, .0505, .00005 | 1/28, 2/6, 7/10, 4/10 | 1, 1, 2, 1 |
| Vapor stress | .00055, .0055, .00015 | 11/28, 3/6, 7/10, 1/10 | 3, 1, 2, 1 |
| Combined | .00105, .0505, .00015 | 0/28, 0/6, 7/10, 1/10 | 0, 0, 2, 1 |

At the first setting seven cooler pairs fail order alone. Ten more fail Gibbs–Duhem. The 298.15 K
span is 0.0191, below the 0.02 trigger for the conditional sign forecast. The 343.15 K control still
fails order in six pairs at the widest setting.

### One pressure for both vapor components

The two fugacities share a measured pressure and complementary vapor fractions. Use x for the liquid
naphthalene fraction and y for the vapor ethanol fraction. Define
`H(x,y) = x ln(1−y) + (1−x) ln y`. Evaluating the Gibbs tangent from liquid b at liquid a requires

`ln P_b − ln P_a ≤ H(x_a,y_a) − H(x_a,y_b) + 2δ`,

where δ = 0.001 is the assumed log allowance per component. For fixed vapor readings the right side
is affine in x, so test both endpoints of a's liquid interval. At each x, H is concave in y. Use the
maximum at 1−x clipped to a's vapor interval, and the lesser of the two endpoint values for b.
Apply the bound both ways. The log fugacity ratio also eliminates pressure and must be nondecreasing
in x. Test a common set of log pressures for each candidate subset by propagating all pairwise upper
bounds. A negative cycle or a value below a lower limit excludes that subset. Each pair may still
choose different compositions and corrections within their intervals. Feasibility remains inconclusive.

With vapor stress alone this excludes two more pairs, rows 1 and 3 at 353.15 K and rows 16 and 18
at 298.15 K. Even the relaxed supports need **at least** 0.00017936 and 0.00002015 respectively added
to δ, holding all input widths fixed. Calibrating the instruments still requires separate evidence.
This gives 12/28, 3/6, 7/10 and 2/10 in increasing bath order. The other three scenarios and all
four minimum row counts in each scenario stay unchanged. The cooler combined case remains 0/34.

For each model and bath, each row must admit the same pure reference `ln(P y) − ln(x γ)` for each
component separately. Total pressure alone is an additional solvent proxy conditional on negligible
solute vapor. The counts below are **excluded pairs**, in order of 27 original and seven extra. The
first computation used one input interval. A subsequent check subdivided each x range into eight equal
parts, enclosing their full union and intersecting with the original enclosure. No point was selected
to optimize agreement.

| Printed vapor precision | Total proxy, broad → refined | Ethanol vapor, broad → refined | Solute vapor, broad → refined |
| --- | --- | --- | --- |
| Ideal | 16+4 → 16+4 | 17+4 → 17+4 | 13+7 → 13+7 |
| Original | 7+3 → 16+4 | 4+2 → 16+4 | 10+7 → 10+7 |
| Dortmund | 1+1 → 16+4 | 0+0 → 15+4 | 9+7 → 11+7 |

The first ideal proxy missed the forecast of fewer than half excluded. The apparent Dortmund advantage
largely disappears on subdivision. The forecast of additional Dortmund ethanol exclusions held. With
combined stress the refined cooler solute exclusions fall to 6, 5 and 4 of 34 respectively. These
comparisons do not rank model accuracy. Resolve provenance, pressure and trace-vapor precision first.

## Reproduction

[Calculator](../delivery/BD-554/naphthalene_transfer.py) and [tests](../delivery/BD-554/test_naphthalene_transfer.py)
use the existing Cui and group tables with no fitting. Base `bb1f5d7cd324d79de227794ea8480dc9d1228b70`
with local changes. The ethanol page SHA-256 was `f5ecb7ec8f55fd6c25e72481c67d535142453574ebeaa9aec2a3a7d1c171862e`.
The reader pins the table separately and checks axes, precision and completeness. Keep inputs outside git.

The `--vapor-only` calculation needs only that table. It omits the liquid-model design and leaves
the model maps empty. The 12 public tests and both additional vapor tests passed, including
an independent 95-digit evaluation of the bounds and exhaustive assignments on integer pressure
cycles. The vapor-only JSON SHA-256 was
`77d5d165d7bde52ecc2ca41de66e835775f367de3af72ee860bbbd42df770d0a`.

```sh
B="$PWD/docs/delivery/BD-554"
rch exec -- python3 -IB -Werror "$B/test_naphthalene_transfer.py"
rch exec -- python3 -IB -Werror "$B/test_naphthalene_transfer.py" --vle "$ETHANOL_PAGE" --vapor-only
rch exec -- python3 -IB -Werror "$B/naphthalene_transfer.py" --vle "$ETHANOL_PAGE" --vapor-only
cd "$TRANSFER_WORK"
rch exec -- python3 -IB -Werror "$B/test_naphthalene_transfer.py" --vle "$ETHANOL_PAGE"
rch exec -- python3 -IB -Werror "$B/naphthalene_transfer.py" --vle "$ETHANOL_PAGE"
```

`TRANSFER_WORK` holds the [archived source layout](../delivery/BD-554/solvent_bath.py).
`ETHANOL_PAGE` is an absolute path to the saved page. Eight public tests and five additional archive tests
passed, including 268 finite differences against group activities, 270 paired contrasts, independent
conflict counts and altered-source refusals. The extended JSON SHA-256 was
`69d1fbbce8a25175f193f932b107d1c159e37e20fa9c9c36448e204548a8f433`. No new physical data or grants.
