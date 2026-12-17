# How much naphthalene dissolves at 25 °C?

**Estimated. The masked forecast failed.** The best model on this panel was Original UNIFAC.
The primary Dortmund forecast got 8 of 16 mole fractions within a factor of 1.20. Its
[earlier success on transfer heat](LIPID.md#predicting-new-solvent-contrasts) did not carry
over to absolute solubility. A separate check found incompatible heptane measurements
even without specifying either a liquid model or a melting curve. A
[third experiment](#does-a-third-experiment-resolve-the-conflict) strengthens the discrepancy.

## What we locked

At 298.15 K we predicted saturation in 12 solvents from a [separate pure fusion study](https://trc.nist.gov/ThermoML/10.1016/j.tca.2006.03.011.html),
constant fusion heat and the published [Original](https://www.ddbst.com/published-parameters-unifac.html)
or [Dortmund](https://www.ddbst.com/PublishedParametersUNIFACDO.html) parameters. The ideal
control uses the same pure measurements. All three assume the same pure crystal, negligible
pressure differences near one atmosphere and a stable liquid. None was fitted to the panel.

The 16 records come from [IUPAC Solubility Data Series volume 59](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-59.pdf).
We used metadata and methods to select the records before viewing their solubilities.
Four solvents occur twice. Each received a single prediction per model.

| Source | Solvents | Method |
|---|---|---|
| Heric and Posey, 1964 | Hexane, hexadecane, cyclohexane, benzene, toluene | Equilibration with excess solid and refractometry |
| Chang, 1969 | Hexane, heptane, octane, cyclohexane, benzene, toluene, chloroform | Last-solid disappearance with interpolation to the bath |
| Dickhut and colleagues, 1989 | Ethanol through 1-pentanol, straight-chain primary alcohols | Equilibration with excess solid and UV analysis |

Bead `fc-bd-001-whvk2` records the rules, forecast and source hashes. The projection and
forecast in [solvent_bath.py](solvent_bath.py) reproduce without the outcome archives.
This is local masking. The earlier solvent panel was exposed, some solvent identities recur,
and the published parameter tables have no demonstrated training exclusion.

## A source numbering discrepancy

The initial scorer assigned the solute by the electronic component list. It stopped because
one expanded mole-fraction interval exceeded one. The [electronic heptane record](https://srdata.nist.gov/solubility/sol_detail.aspx?sysID=59_98)
lists naphthalene second. The [printed table on page 87](https://iupac.github.io/SolubilityDataSeries/volumes/SDS-59.pdf#page=117)
identifies it as component 1 and prints the columns in the order x₂, x₁. The
[database introduction](https://srdata.nist.gov/solubility/intro.aspx#Glossary.htm)
also assigns component 1 to the solute in compilations.

We inspected all 13 printed pages. All 16 electronic x₁ values equal the printed **naphthalene**
fractions, and all 16 electronic x₂ values equal the printed solvent fractions.
This conclusion is specific to the pinned records. The audit checks both fractions and
component identities. A different mapping or an incomplete page stops the replay.
Literal electronic component-2 scoring gives **0/16 for every model**. The results below
use the print identities resolved after reveal. The forecast bytes did not change.

## Absolute and conditional predictions

A hit requires the larger of measured and predicted mole fraction to be at most 1.20 times
the smaller. Errors are mean absolute natural logarithms of predicted divided by measured.
The equal-solvent column first averages the errors for a repeated solvent.

| Model | Hits | Mean error | Equal-solvent error | Hits from another solvent | Paired mean error |
|---|---:|---:|---:|---:|---:|
| Ideal | 5/16 | 0.722 | 0.831 | 18/74 | 0.494 |
| Original | 10/16 | 0.152 | 0.175 | 56/74 | 0.118 |
| Dortmund | 8/16 | 0.174 | 0.192 | 62/74 | 0.109 |

The primary required 16 predictions, at least 13 hits, mean error ≤ ln(1.20), and lower
errors than both controls under both weightings. All arms returned all predictions.
Dortmund missed the count and model comparisons. Its predicted underestimate in ethanol
held. Its predicted overestimate in heptane reversed.

For the secondary comparison one measured saturated solution sets the activity for a
different solvent in the same publication. At fixed temperature and pressure, equilibrium
with the same crystal requires equal solute activities relative to pure liquid. Only the
reference concentration enters each calculation. The 74 ordered pairs reuse all 16 readings.
The apparent improvement includes a new measured input and a different weighting of solvents.

## Can any common pure crystal explain the activities?

For each liquid model we bounded log activity over the reported fraction precision plus
half a printed digit. The stress case adds ±0.001 absolute mole fraction and the printed
temperature precision. For nonzero temperature widths we transport the log activity to
the bath using the integral of ΔH_fus/(R T²) with a positive fusion heat up to an assumed
40 kJ/mol. The heat may vary freely within that bound. We count overlapping closed intervals,
including liquid states that could be unstable. Every number below is a **hit ceiling** at
the stated precision, a different criterion from the factor-of-1.20 score.

| Dortmund | Common bath | Stress case |
|---|---:|---:|
| Heric and Posey | 2/5 | 2/5 |
| Chang | 5/7 | 5/7 |
| Dickhut and colleagues | 4/4 | 4/4 |
| Pooled, assuming a common crystal across publications | 10/16 | 11/16 |

Even under stress, the hexadecane and benzene results within Heric and Posey imply a gap
of at least 553 J/mol between the required pure chemical potentials. The corresponding
octane and benzene gap within Chang is at least 136 J/mol. A common melting correction
cannot remove either gap under these liquid and measurement assumptions. Overlap for
the alcohols leaves their compatibility open.

## Is the heptane discrepancy specific to a model?

**Post-reveal diagnostic, `fc-bd-001-tgsvq`.** Compare the printed records with
[Cui et al.](https://trc.nist.gov/ThermoML/10.1021/je800628a.html) in each common solvent.
On an ordinary stable branch,

```text
d ln(x_sat)/dT = ΔH_partial_fusion / (R T² · d ln(a)/d ln(x))
```

Positive partial fusion heat and positive liquid curvature require solubility to increase.
One strictly colder observation with a strictly higher fraction therefore contradicts the
joint assumptions. We allow the printed stress windows above and Cui's expanded temperature
bands plus ±0.001 absolute mole fraction. This assumes comparable pressure, materials and
equilibrium endpoints. It needs no fitted activity coefficients.

Only heptane shows a forced reversal among the five overlapping comparisons. Five
contradictions share the same Chang row. Even after adding ±3 K to **each** temperature
interval, two remain. The minimum number of inconsistent observations established this
way is one. No source has been identified as the culprit.

With the initial allowances, resolving all those conflicts by widening temperature alone
requires at least another 4.39 K per row if applied uniformly. Widening only mole fraction
requires at least another 0.017985 per row. These rounded limits come from different
pairs. The strongest next test is an independently assayed saturated heptane solution at
25 °C with documented purity, solid identity and convergence from both sides of equilibrium.

## Does a third experiment resolve the conflict?

**No.** [Dyshin et al.](https://doi.org/10.1134/S0036024408080037) report two days of
isothermal saturation at 298.15 K. Their article was submitted in 2007. The method and
authors differ from both earlier sources. The [original Table 1](https://csl.isc.irk.ru/BD/%D0%96%D1%83%D1%80%D0%BD%D0%B0%D0%BB%D1%8B/%D0%96%D1%83%D1%80%D0%BD%D0%B0%D0%BB%20%D1%84%D0%B8%D0%B7%20%D1%85%D0%B8%D0%BC%D0%B8%D0%B8%201989-2010/%D0%96%D0%A4%D0%A5_%D0%A2-82_%D0%9D%D0%BE%D0%BC%D0%B5%D1%80_08_2008.pdf#page=22)
and [English translation](https://www.academia.edu/53930789/The_volume_characteristics_of_solution_of_naphthalene_in_heptane_ethanol_mixtures_at_298_15_K)
agree. These are two versions of one experiment. The search exposed results, so this is
a follow-up to the locked forecasts, outside the original 16. See `fc-bd-001-6qzdt`.

Only the two neat solvent endpoints qualify. Table 1's x is the heptane fraction **of
the solvent**, while m gives moles of naphthalene per kg of solvent. For a solvent molar
mass M in g/mol the dissolved fraction is m / (m + 1000/M). The table's endpoint molalities
also occur in its density series. We used nominal M of 100.205 for heptane and 46.069 for
ethanol. Both Original and Dortmund were within a factor of 1.20 in heptane. Neither
reached that tolerance in ethanol. Ideal missed both.

We allowed ±0.01 K thermostat precision, half the last printed digit in temperature
and molality, and another ±0.1 K and ±0.001 mole fraction. The last allowance is a
sensitivity assumption. The study gives no full solubility error budget. Naphthalene and
chromatography-grade heptane were used as received. Pressure and crystal identity remain
unconfirmed. [Cui's archive](https://trc.nist.gov/ThermoML/10.1021/je800628a.html) also
lists an ebulliometric method despite describing dynamic measurements in the abstract.
We used the archived solid–liquid temperatures and uncertainty bands.

| Heptane comparisons | Reversals | Minimum inconsistent rows | Reversals with ±3 K extra per row | Minimum then |
|---|---:|---:|---:|---:|
| Chang and Cui | 5 | 1 | 2 | 1 |
| Dyshin and Cui | 3 | 1 | 0 | 0 |
| All three | 8 | 2 | 2 | 1 |

The Dyshin point conflicts with Cui rows 4–6 in order of increasing mole fraction.
Chang conflicts with rows 4–8. Pairing Dyshin with row 4 and Chang with row 8 shows
why eliminating one observation cannot resolve the pooled discrepancy. A single
systematic error could still affect multiple rows. Under the stronger assumption
of **exactly identical temperature**, the Chang and Dyshin intervals are separated
by at least 0.00954 mole fraction. That gap alone proves nothing when temperatures
can differ. Ethanol has neither a forced reversal nor a same-bath gap. Phase-resolved
replication with a quantified concentration uncertainty would discriminate the alternatives.

## Use the calculator

Set `B` to this directory's absolute path. Save any request as JSON and run
`python3 -IB "$B/thermal.py" request.json`. The synthetic ideal example returns 0.222372.

```json
{"operation":"solute_solubility","inputs":{
  "pair":["A","B"],"pressure_Pa":101325,"T_K":300,"tm_K":360,"fusion_J_mol":22500}}
```

To use another saturated solution replace both pure properties with
`"reference":{"solvent":"C","x_first":0.2}`. The ideal answer is 0.2.
For nonideal liquids supply [group parameters](LIPID.md#run-a-liquid-calculation) and
one `counts` entry per species, including the reference solvent when used. Pure cards also
accept `delta_cp_J_mol_K` and `solid_transitions`. The solver screens roots against competing
binary splits. Its search may miss narrow branches. Unresolved roots and trace limits refuse.

```json
{"operation":"solute_bath","inputs":{
  "solute":"A","pressure_Pa":101325,"T_K":300,"observations":[
    {"solvent":"B","temperature_K":[300,300],"x_solute":[0.1,0.2]},
    {"solvent":"C","temperature_K":[300,300],"x_solute":[0.28,0.4]}]}}
```

The gap is about 839.28 J/mol. Supply `heat_upper_J_mol` if any temperature differs from
the bath. For an order check across temperatures in a single solvent use the following.

```json
{"operation":"solubility_order","inputs":{
  "pair":["A","B"],"pressure_Pa":101325,"observations":[
    {"temperature_K":[290,291],"x_first":[0.3,0.4]},
    {"temperature_K":[292,293],"x_first":[0.1,0.2]}]}}
```

These two intervals conflict. The additional uniform half-widths required on each axis
alone are at least 0.5 K or 0.05 mole fraction. Removing a contradiction cannot establish
agreement.

## Replay

Use a fresh private directory on the build SSD. Keep the inputs and projections outside Git.
The reader uses `pdftotext -layout`. Place the following files under `quarantine/`.

- `project` needs `j.tca.2006.03.011.json`, `unifac.html` and `dortmund.html` from the
  [earlier replay](LIPID.md#replay-the-temperature-dependent-calculations).
- `score` adds the linked IUPAC `SDS-59.pdf`.
- `audit` additionally reads `59_ID.html` for each ID in `PANEL` using the
  [record URL pattern](https://srdata.nist.gov/solubility/sol_detail.aspx?sysID=59_98).
  The digest excludes the changing web form state and covers the record through the error notes.
- `compare` needs only the PDF and Cui's `je800628a.json`.
- `direct` needs the `score` and `compare` inputs and a local transcription named
  `S0036024408080037.tsv`. Copy the first and last rows of Dyshin Table 1, x then m,
  separated by one tab. Preserve printed trailing zeros, with no header and one LF
  after each row. The digest binds this transcription, not the article PDF.

```sh
mkdir blind
python3 -IB "$B/solvent_bath.py" project >blind/input.json
(cd blind && python3 -IB "$B/solvent_bath.py" predict <input.json >forecast.json)
shasum -a 256 blind/*.json
python3 -IB "$B/solvent_bath.py" score
python3 -IB "$B/solvent_bath.py" audit
python3 -IB "$B/solvent_bath.py" compare
python3 -IB "$B/solvent_bath.py" direct
```
