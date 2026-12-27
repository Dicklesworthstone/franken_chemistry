# Can mixing two crystal-rich feeds absorb heat on demand?

**Estimated, experimental proposal.** Both selected feeds passed a masked test of their last-crystal
temperatures. The model failed its broader accuracy tests. The three-component phase diagram and the heat
actually absorbed on mixing remain unknown. There is no new molecular species, measured cooling capacity,
admission or grant here.

## A candidate for a sealed, single-use cooling insert

The proposal is to store two crystal-rich deposits on opposite sides of a removable barrier, then bring them
into contact over a large area. The increase in mixing entropy could permit the crystals to melt at the bath
temperature. Melting takes up heat. The liquid's own heat of mixing can reinforce or oppose that effect.
The prospective use is buffering a short heat pulse in an instrument between 8 and 20 °C.

| Compartment | L-menthol (g) | Thymol (g) | 1-decanol (g) | Total (g) |
|---|---:|---:|---:|---:|
| A | 51.412 | 0 | 1.588 | 53 |
| B | 0 | 35.642 | 11.358 | 47 |

Use [the separated command](clearing_separate.toml) and [the contact command](clearing_mix.toml).
The latter adds only `mix A:B`. The Rust recipe engine in the local WebAssembly build returned the same
formulation ID, different document hashes, intact milligram commands and the same 1-decanol identity in
both cells. [The reports](clearing_recipes.json) record conditional arithmetic. An RDKit check of both
the input and engine-canonical SMILES matched all four slots to their compound InChIKeys, including the
stereochemistry of L-menthol. This particular WASM build failed broader ring stereo, input boundary and
identity checks. No native Rust or whole-engine qualification follows from this run.

The preparation hypothesis is to meter 1-decanol separately into the two crystal beds, equilibrate without
exchange and initiate contact mechanically. A nearly dry bed may resist wetting. The recipe describes
inventory and mixing order only. Python calculates phase equilibrium in each compartment, then again in a
single pooled compartment. Neither calculation simulates transport through a bed.

**Prior art matters.** A [2026 study](https://doi.org/10.1021/acs.jced.5c00694) already describes adding
1-decanol to a preformed equimolar menthol–thymol solvent. [Compartmented cold packs](https://patents.google.com/patent/US9681832B2/en)
also predate this work. The proposed experiment changes the initial phase inventories and contact sequence at
an unequal menthol-to-thymol ratio. The search establishes no priority for that route.

## What was frozen

Bead `fc-bd-001-pxvu6` records the first forecast in comment 1409 and the second study's two stages in
1411 and 1412. Study selection used compound identities, methods, input availability and coverage.
Raw ThermoML records were on private storage. The first study's pure records were visible, but the
calculation used external pure data. The projection contains sorted liquid compositions and group parameters.
It omits measured temperatures, abstracts, crystal assignments, branch IDs and ordering. The design could
use the authors' sampling grid, which may reflect their knowledge of the phase diagram.

Prediction ran separately with the projected inputs. SHA-256 locks preceded scoring. The second study's
minima were frozen even before giving the solver the composition grid. No mixture value was fitted.
The same analyst controlled selection, projection and reveal. This is a historical holdout with no
external custodian, independent timestamp or guarantee about model-training exposure. Both publications
are now exposed. Replays test reproducibility only.

### Model and decision rules

For pure, immiscible crystals in one liquid, neglecting heat-capacity differences and pressure corrections,
each possible last crystal satisfies

\[
  \ln(x_i\gamma_i)=\frac{\Delta H_{fus,i}}{R}\left(\frac{1}{T_{m,i}}-\frac{1}{T}\right).
\]

The first solid on cooling at equilibrium is the one with the highest saturation temperature.
With ideal mixing (γ = 1), the binary eutectic occurs when the two saturation mole fractions sum to one.
These predictions need measured pure fusion properties. They do not derive those properties from atoms.
The [liquidus calculation](liquidus.py) also tested original [UNIFAC](https://www.ddbst.com/published-parameters-unifac.html),
an empirical group model. It is distinct from the modified Dortmund model in the first paper.

Each panel independently required ideal mean absolute error (MAE) ≤3 K, at least 80% of rows within 5 K
and lower MAE than mole-fraction interpolation of pure melting points. The two chosen feeds each had to
clear above 293.15 K and within 3 K of forecast. The second study also required the correct lowest pair
and all three eutectic temperatures within 3 K. Errors below use prediction minus observation.

For the insert, [the search](clearing_trial.py) crossed both published decanol grids above 0.55 solute
mole fraction with 20 to 80 g of A in 1 g increments per 100 g fill. Each slot was rounded to milligrams
before screening. Require ≥20 mass % solid in each feed at 20 °C and a pooled ideal liquidus ≤6 °C.
Of **10,309** commands, **547** met both constraints. Maximize the ideal isothermal fusion term at 20 °C,
the worst of the three baths because more solute dissolves in each isolated feed as temperature rises.
The model computes the pooled liquid enthalpy minus the sum in the two starting cells at the same temperature.
A separate calculation from the binary lever rule reproduced the search counts, winning masses and three heats.

## First reveal

[Okuniewski, Paduszyński and Domańska, Fluid Phase Equilibria (2016)](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2015.12.048.html)
used a dynamic visual method. We scored every interior temperature at 101 kPa with two available pure
cards. All 158 coordinates are distinct. Neighbors on one curve are correlated.

| Solute and solvent | Rows | Ideal MAE (K) | Within 5 K | UNIFAC MAE (K) | Linear MAE (K) |
|---|---:|---:|---:|---:|---:|
| L-menthol + 1-decanol | 25 | 2.12 | 21 | 2.24 | 13.68 |
| L-menthol + benzyl alcohol | 28 | 2.54 | 25 | 5.83 | 10.21 |
| L-menthol + n-decane | 23 | 10.91 | 8 | 5.44 | 5.80 |
| Thymol + 1-decanol | 30 | 6.46 | 16 | 7.33 | 15.73 |
| Thymol + benzyl alcohol | 28 | 4.72 | 19 | 12.88 | 7.25 |
| Thymol + n-decane | 24 | 21.65 | 5 | 5.90 | 24.76 |
| **All** | **158** | **7.72** | **94** | **6.75** | **12.85** |

**Panel failed.** UNIFAC reduced the worst error from 48.89 to 28.57 K but put only 79/158 within 5 K.
Another 32 rows with 2-cyclohexylethanol lacked its fusion card. For those the solver forecast only a
floor on the ideal model maximum from the solute branch. **21/32** observed centers fell below that floor.
Adding a second pure-solid branch could only increase the predicted maximum.

**Feed test passed.** At the two selected solute mole fractions, 0.9704 and 0.7678, the ideal forecasts
were 313.76 and 309.42 K. Their signed errors were −0.74 and +0.32 K. These are published grid points
near the commanded compositions. They provide no measurement of the manufactured beds. The 3 K engineering
tolerance is wider than the reported 0.3 K expanded uncertainties at these points.

### What the solvent comparison rules out

**Post-reveal.** At 293.15 K, bracket each rising solute-crystal branch using only points whose reported
expanded temperature intervals lie wholly on one side of the bath. Allow an additional ±0.001 absolute
mole fraction per point. Assume monotonicity between observations and the same pure solid at the same
pressure. Treating expanded uncertainties as intervals is a sensitivity scenario, with no joint coverage claim.

At saturation the activity of the same solute must be the same in either solvent. Its unknown crystal
free energy cancels. Thus γ in n-decane divided by γ in 1-decanol equals the saturation mole fraction
in 1-decanol divided by that in n-decane, evaluated at the two different saturation compositions.
For thymol this ratio is **3.88–6.76**. Even enlarging the assumed composition error to ±0.01 gives
**3.60–7.63**. Ideal mixing requires one for any choice of pure fusion heat, melting point or common
heat-capacity correction. The discrepancy requires a solvent-dependent effect or a failure of the
phase or measurement assumptions. It does not uniquely identify hydrogen bonding. The corresponding
menthol range at ±0.01 includes one.

## What the insert still has to prove

| Bath | Predicted starting crystal mass (g) | From binary brackets (g) | Ideal fusion term (J/g fill) |
|---|---:|---:|---:|
| 8 °C | 78.40 | 73.21–74.35 | 76.12 |
| 12 °C | 76.72 | 70.60–73.12 | 74.27 |
| 20 °C | 71.77 | 66.89–69.20 | 68.86 |

The middle ranges use the ±0.001 scenario and the binary lever rule. With all carrier in the liquid,
each mole of carrier dissolves x/(1−x) moles of solute at saturation x. **The ideal model overstates
the initial crystal inventory in all three baths** under these assumptions, even though the two selected
clearing temperatures passed. The last column is conditional on complete melting, zero excess enthalpy
and constant fusion heat. It is neither net cooling nor an experimental bound.

The pooled mole fractions in menthol, thymol, decanol order are 0.50767, 0.36612, 0.12621. Ideal and UNIFAC
predict 278.88 and 258.88 K for disappearance of the last pure crystal. [Independent diffraction and calorimetry](https://doi.org/10.1021/acs.cgd.1c00306)
found cocrystals and solid solutions in the menthol–thymol binary. Neither model includes those phases.

Even perfect binary liquidus data cannot identify a general ternary liquid model. Add the molar free energy
term `k x₁ x₂ x₃`. It vanishes on every binary face and leaves the chemical potentials of both present
components there unchanged. In the interior its contribution to component i is
`k xⱼ xₖ (1 − 2xᵢ)`. At 8 °C the ideal liquid has only 141.4 J/mol of margin against thymol crystallization.
At k = 8.24 kJ/mol the added molar free energy is about 193 J/mol and consumes that margin. Larger positive
values make the proposed homogeneous state unstable to thymol precipitation. This is a mathematical
sensitivity example around the ideal model. No such coefficient was measured or fitted.

### A deciding experiment

**Prospective design, chosen after reveal.** First test the pooled formulation at 8 °C with independent
preparations approached from both directions. Record composition, water content, thermal history, mass
loss and equilibration time. Look for residual crystals and liquid splitting by microscopy, calorimetry
and powder diffraction. Persistent solid or two liquids reject the proposed single-liquid endpoint.
If the two histories disagree, report unresolved kinetics.

At 8, 12 and 20 °C compare the two feeds with three isolated ingredients, all carrier in A, all carrier
in B, an already mixed blank and the same menthol-to-thymol ratio without carrier. Keep active mass,
contact area and mixing work matched. Measure blank-corrected heat drawn from an isothermal bath per
gram of fill at 60 seconds and after equilibration. Use at least three independently prepared units per arm
per bath, randomize order and mask labels during integration. Report instrument and between-unit uncertainty.
Reject the two-feed route if it fails to absorb heat or a simpler control delivers as much heat uptake
at 60 seconds across the range. An unresolved difference cannot establish superiority.

The simpler controls are serious competitors. At 20 °C the ideal model predicts 62.73 J/g with all
carrier in A, 69.72 with all in B and **85.61** with three separate ingredients. The carrier-free
binary gives 98.34 J/g at 20 °C but zero at 8 °C in the ideal model. UNIFAC instead predicts that binary
could clear at 260.18 K. The key question is whether the proposed initial wetting improves cold contact
and rate enough to offset lost crystal inventory. No rate, cycle life, safety or packaging claim is implied.

The [post-reveal route analysis](../../../planning/idea_wizard/COOLING_ROUTE_PHYSICS.md) derives a
conditional test using three extreme carrier allocations, a vapor measurement that predicts a heat
difference and a counterexample showing what homogeneous calorimetry alone cannot resolve.

## Second reveal

[Klimova and Leitner, Thermochimica Acta (2012)](https://trc.nist.gov/ThermoML/10.1016/j.tca.2012.09.024.html)
studied paracetamol binaries by thermal analysis. [The transfer test](clearing_transfer.py) supplied only
four same-paper pure melting and fusion records plus non-hydrogen atom counts for the lattice alternative.
It solved for each minimum without mixture compositions. Then it forecast each interior temperature and
last crystal at the reported grid, before opening either response.

| Partner | Predicted paracetamol mole fraction at minimum | Predicted minimum (K) | Signed error (K) | Curve MAE (K) |
|---|---:|---:|---:|---:|
| Caffeine | 0.649 | 417.98 | +6.37 | 5.22 |
| L-ascorbic acid | 0.651 | 418.13 | −6.86 | 5.68 |
| Citric acid | 0.499 | 404.73 | +8.45 | 0.87 |

Citric acid gave the lowest minimum as predicted. **0/3** minimum temperatures met the tolerance.
No eutectic compositions were supplied for direct scoring. Ideal MAE across 28 temperatures was **4.28 K**,
with 16/28 within 5 K. Linear interpolation gave 16.11 K and the athermal lattice model gave 4.20 K.
The 28 rows cover only 20 distinct compositions across the pairs. Both physics models identified
the last crystal on 28/28. A post-reveal control choosing the more abundant component and breaking a tie
by higher pure melting point also got 28/28. These labels do little to distinguish the mechanisms.

## Replay

Use a fresh directory outside Git with `quarantine/`, `blind/` and `transfer/` subdirectories.
Set `B` to the absolute directory containing this file. Keep all external inputs and outputs private.
Download the ThermoML JSON from both studies above and the independent pure records for
[L-menthol](https://trc.nist.gov/ThermoML/10.1016/j.jct.2018.11.004.html) and
[thymol](https://trc.nist.gov/ThermoML/10.1016/j.jct.2011.12.005.html) into `quarantine/`, using the
DOI suffix plus `.json`. The menthol triple point approximates its melting point at the study pressure.
Save the original UNIFAC page as `quarantine/unifac.html`.

For `quarantine/webbook.json`, transcribe the paired fusion records as a JSON array of three
`[kelvin as float, joules per mole as integer]` arrays in the order below. Convert kJ/mol to J/mol.
The combined five-card digest checks the transcription. Pure constants used directly in the initial run
were moved to this private input for replay. The forecast remained byte-identical.

1. [1-decanol](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112301&Mask=4), van Miltenburg et al. (2003).
2. [Benzyl alcohol](https://webbook.nist.gov/cgi/cbook.cgi?ID=C100516&Mask=4), Parks, Todd et al. (1936).
3. [n-Decane](https://webbook.nist.gov/cgi/cbook.cgi?ID=C124185&Mask=4), Finke, Gross et al. (1954).

```sh
python3 -IB "$B/clearing_score.py" fusion >blind/fusion.json
python3 -IB "$B/clearing_score.py" project >blind/input.json
(cd blind && python3 -IB "$B/clearing_trial.py" <input.json >forecast.json)
python3 -IB "$B/clearing_transfer.py" pure >transfer/pure.json
(cd transfer && python3 -IB "$B/clearing_transfer.py" minima <pure.json >minima.json)
python3 -IB "$B/clearing_transfer.py" project >transfer/project.json
(cd transfer && python3 -IB "$B/clearing_transfer.py" curves <project.json >curves.json)
shasum -a 256 blind/*.json transfer/*.json
python3 -IB "$B/clearing_score.py" score >report.json
python3 -IB "$B/clearing_transfer.py" score >transfer.json
```

### Replay just the two commands

From checkout, run the inventory check without any fusion data or study material.

```sh
python3 -IB -Werror docs/delivery/BD-554/route_inventory.py
python3 -IB -Werror docs/delivery/BD-554/route_inventory.py --live-wasm 1/3 1/6
```

Both runs check the original TOML documents, their `b3sum` digests and the pair of archived reports.
The second also asks Bun to reissue both originals through the local Rust module and compares the complete
reports. The fractions apply only to the hypothetical allocation. Here half the carrier remains isolated.

The optional replay looks for `web/wasm/pkg/e1d22e34.wasm`, then `engine.wasm` in that directory.
It runs only a snapshot matching the full SHA-256 in [clearing_trial.py](clearing_trial.py).
A missing match stops the replay. Leave the active engine and its review files in place.
A match reproduces just those two issued reports. The failed ring stereo, input boundary and identity
checks still limit this historical engine.

The full predictor also accepts `--live-wasm`. [The suite](README.md#run) accepts
`--replay clearing=DIR --replay clearing-transfer=DIR`
and checks both full reports. Source and projection digests reside in the two scoring scripts.

| Pre-reveal output | SHA-256 |
|---|---|
| First panel and design | `264bf9a0771c4f8cc4977dc2b4e63830bc16f1479e7ca776b644f3c73d610e42` |
| Second study minima | `5bb64e7e6ad94affb726f8a40637f843cc8e67ccc0590e22e22ebb60120cf34f` |
| Second study curves | `a49ec4bec13455d75013456a7d6fd4339bd4dac9edfab506b7f72eca5724da2f` |
