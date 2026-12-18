# Can two dry deposits melt on contact at 73 °C?

**Estimated.** The most promising lead is a ternary diacid mixture for a heat indicator.
The third acid may make the indicator less sensitive to how much of each deposit touches
the other. No sample was made. The two precursor diagrams support trying the experiment.
Neither the combined phase diagram nor a switching time has been measured here.

## What the model got right

The [existing FrankenChemistry solver](../liquidus.py) assumes one liquid, separate pure crystals,
constant fusion enthalpies, negligible pressure shifts and no heat-capacity correction. For each
possible crystal it sets

    ln(xᵢ γᵢ) + (ΔHfus,ᵢ / R)(1/T − 1/Tm,ᵢ) = 0

The highest branch gives the temperature where the last crystal disappears on heating.
The intersection of branches predicts a eutectic without telling the model where it is.
The ideal model sets γᵢ to one. The other model uses empirical [original UNIFAC
parameters](https://www.ddbst.com/published-parameters-unifac.html). No mixture data were fitted.

A useful example emerged in the third panel. With pure inputs alone, at mole fraction
0.4687 of 1,3-dinitrobenzene in vanillin, the ideal model predicted **329.92 K**.
The [reported value](https://trc.nist.gov/ThermoML/10.1016/j.jct.2015.05.020.html)
was **329.15 K**. Linear interpolation gave 358.08 K. The model also placed the minimum
at 0.512 and 326.87 K, near the shared observation at 0.5156 and 324.55 K. The paper
reports nonideality. Good temperatures alone cannot establish that an ideal liquid is
the true mechanism. This was a secondary success in one binary, selected for illustration
after scoring. The broader tests failed.

## The proposed formulation

[Before seeing the mixtures](PROTOCOL.md), we screened all nine triples that could be built from
the six binary pairs in [Wang and Chan](https://trc.nist.gov/ThermoML/10.1021/je500684w.html).
The winning pair of deposits shares the same nominal mole fraction of sebacic acid, 0.04972.
Changing how much of each deposit participates then largely preserves this fraction.
The [illustrative recipe](contact.toml) uses a 100 g accounting basis.

| Deposit | Primary acid | Primary mass | Sebacic acid |
|---|---|---:|---:|
| A | 3-methylheptanedioic acid | 54.874 g | 3.333 g |
| B | 2,3-dimethylsuccinic acid | 38.971 g | 2.822 g |

The processing hypothesis is to crystallize the two binary deposits separately, keep
them apart, then bring their surfaces into contact at the test temperature. Mixing at the
interface could create a melt without either isolated deposit first melting on its own.
A moving liquid front could register a thermal exposure. Neither wetting nor irreversible
recording follows from equilibrium. The 73 °C midpoint is a **test condition**, not a
predicted sharp trigger. The mixed material could begin melting well below it.

* At the nominal feed the two models put last-crystal disappearance at **62.52 and 64.26 °C**.
  The lower predicted onset of the two precursors is 80.80 °C. The modeled gap is 16.54 K.
* The [ThermoML tables](https://trc.nist.gov/ThermoML/10.1021/je500684w.json) give precursor
  eutectics of 77.60 and 96.29 °C. The [published abstract](https://pubs.acs.org/doi/10.1021/je500684w)
  gives 79.32 and 92.23 °C. Both versions clear the planned 76 °C minimum.
  These are pair-level results. Verify onset in each exact lot and recipe. The abstract
  and structured data also differ on compositions and method descriptions. Keep the
  original table scores pending reconciliation with the full experimental tables.
* Omitting sebacic acid at the same primary-acid ratio gives 65.44 and 66.60 °C.
  Even the ideal binary at its own optimum gives 64.58 °C. A simpler two-acid
  formulation could do the job. The predicted benefit is small relative to the observed errors.
* **Exposed follow-up.** On a 0.1 percentage point grid of local A mass shares, both
  models allow complete melting by 70 °C at 53.1–71.1% A with the shared acid, versus
  55.7–68.0% without it. These are 181 and 124 of 999 grid points, not probabilities.
  [The comparison](window.py) uses Rust recipe masses and midpoints of molar-mass intervals.
  It models fully equilibrated regions, with no contact rate or diffusion model.

The exact three-acid pairing and preparation were not located in a limited name and
synonym search. Binary mixtures are published, and [eutectic temperature indicators
have prior art](https://patents.google.com/patent/US3826141A/en). This is a proposed
formulation and contact route. No new molecule or priority claim follows.

### The decisive experiment

1. Establish stereoisomer ratios, water content, crystal forms and pure melting traces for
   the actual lots. Both branched structures have unspecified stereochemistry. A graph
   match cannot establish which stereoisomers the original measurements represent.
2. Use matched, coded samples for each precursor alone, separated precursors, the nominal
   premixed ternary, contacted deposits, and the two-acid control without sebacic acid.
   Use independent preparations and repeat thermal scans. Record DSC onset and completion
   separately, plus hot-stage microscopy for residual crystals and phase separation.
3. **Most informative comparison** — use a 51:49 A:B mass split in both arms. The
   ternary should finish melting at 71.08–72.29 °C and the binary at 74.46–75.39 °C.
   These are two point estimates per arm. The prediction is that only the ternary
   clears at 73 °C. If both clear, neither clears, or uncertainty spans the distinction,
   there is no demonstrated advantage at that split. Include the nominal feed separately.
4. Stop if either precursor begins melting below 76 °C or the nominal pooled sample
   still has crystals at 70 °C. If premixing succeeds but contact fails, investigate
   transport before changing equilibrium parameters. Record time to clear, moisture drift,
   separation and cycling before interpreting any device performance.

## All scored studies

A hit means absolute error at most 3 K. MAE is mean absolute error in kelvins.
Bias is forecast minus observation. Linear uses mole-weighted pure melting points.
The rows within a diagram are correlated.

| Held data and forecast | Hits | MAE | Bias | Worst | Linear MAE |
|---|---:|---:|---:|---:|---:|
| Six diacid pairs, ideal | 62/99 | 2.88 | +2.76 | 10.10 | 9.49 |
| Same rows, UNIFAC | 59/99 | 3.09 | +3.03 | 11.27 | 9.49 |
| [Succinonitrile and dibromobiphenyl](https://trc.nist.gov/ThermoML/10.1016/j.tca.2009.06.012.html), ideal | 5/14 | 29.72 | −29.25 | 103.18 | 27.99 |
| [Alkali salts](https://trc.nist.gov/ThermoML/10.1021/je9010932.html), ideal with assumed entropy | 3/90 | 19.01 | −19.01 | 55.38 | 18.38 |
| [Dimethylnaphthalenes in two alcohols](https://trc.nist.gov/ThermoML/10.1021/je049607b.html), UNIFAC | 1/128 | 19.90 | +19.90 | 36.77 | 126.86 |
| Same rows, ideal | 0/128 | 44.95 | −44.95 | 58.59 | 126.86 |
| [Vanillin binary](https://trc.nist.gov/ThermoML/10.1016/j.jct.2015.05.020.html), ideal | 11/12 | 1.61 | −0.57 | 3.11 | 19.23 |
| [Anthracene systems](https://trc.nist.gov/ThermoML/10.1016/j.tca.2012.04.032.html), ideal | 12/37 | 13.08 | −12.46 | 49.10 | 10.77 |
| [Two organic alloys](https://trc.nist.gov/ThermoML/10.1016/j.tca.2012.02.020.html), ideal | 13/41 | 16.34 | −16.01 | 62.59 | 10.23 |
| [Crystal-basis exception](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2010.09.015.html), mechanical comparison only | 8/45 | 26.69 | +23.93 | 70.85 | 31.91 |

* **First panel.** The [locked rule](PROTOCOL.md) required 75% within tolerance, lower
  MAE than linear and, where available, two thirds of minima within both 3 K and
  0.05 mole fraction. Neither diacid model exceeded 2/6 joint hits. Ideal temperature
  and composition MAEs were 3.15 K and 0.0345. Using abstract values instead gives
  1/6 ideal hits. The equal-pair ideal curve MAE is 2.84 K. The organic transfer
  includes a liquid–liquid boundary excluded by the model. Salts had no pure fusion
  heats here. The extra 3R fusion entropy assumption failed with 0/10 joint hits.
* **Second panel.** [External transfer](transfer.py) used only pre-2004 WebBook fusion
  entries for [2,6-DMN](https://webbook.nist.gov/cgi/cbook.cgi?ID=C581420&Mask=4),
  [2,7-DMN](https://webbook.nist.gov/cgi/cbook.cgi?ID=C582161&Mask=4),
  [methanol](https://webbook.nist.gov/cgi/cbook.cgi?ID=C67561&Mask=4) and
  [ethanol](https://webbook.nist.gov/cgi/cbook.cgi?ID=C64175&Mask=4).
  No temperatures from the 2005 paper entered the forecast. These are inverse
  predictions of the temperatures of reported saturated liquid compositions.
  Each solvent has eight distinct temperatures. Of 128 rows, 32 lie on binary
  boundaries. UNIFAC improved on ideal but overshot every row, with 0/64 and 1/64 hits.
* **Third panel.** After reveal the first ideal model matched 97/99 diacid crystal tags,
  0/14 in the organic transfer and 84/90 salts. [A new frozen identity test](phase.py)
  on four papers failed. For the three with liquid compositions it scored 70/90,
  tying the higher-melting-component rule, versus 59/90 by majority and 61/90 by
  mole fraction times melting point. It identified 11/30 minority solids. Including
  the fourth paper mechanically gives 106/135, below the 90% requirement. Its
  compositions are tagged as crystal rather than liquid, which made it ineligible
  for a physical conclusion before reveal. The vanillin temperature test passed
  separately. One point is shared by two branches. Counting distinct conditions
  gives 10/11 and 1.52 K MAE. All official scores retain duplicates.

## What was actually run

[Recipe check](recipe.ts) used the existing Rust/WASM engine. It distinguished the
separate and combined routes while retaining the same inventory, matched formula
mass bounds and rejected negative mass. RDKit 2026.09.3 independently matched
the four input and four canonical graph keys to the ThermoML identifiers.
The mass enclosures are conditional on the formula and normal terrestrial material.
The **temperature model is the separate Python research implementation**.
No native build, independent scientific admission, or physical experiment was performed.

This is an analyst-masked historical test. Metadata guided selection. The operator
controlled both sides. Prior quarantine copies existed for the diacids and three
identity papers. Prior human, agent and model-training exposure cannot be ruled out.
All eight studies are now exposed. For a stronger test, have another custodian hold
the answers or conduct a new coded experiment after depositing the forecasts.

Beads comments 1588 and 1589 on `fc-bd-001-ssftr` hold the [pure](pure.sha256)
and [design](design.sha256) commitments. Comment 1592 on `fc-bd-001-5u1r4`
holds [external](external.sha256). Comment 1595 on `fc-bd-001-gaj8g` holds
[phase](phase.sha256). These are local commitments, without independent timestamps.
The first minima and recipe ranking preceded even the interior design projection.
Later predictions used sorted coordinates with no label, branch order or temperature.

### Replay with the private snapshots

Use Python 3.15 without optimization. From checkout set `C="$PWD/docs/delivery/BD-554/contact"`.
Run the following in a fresh private directory on the build SSD with a populated
`quarantine/`. The existing completed workspace can run just the last line.

```sh
set -eC
mkdir blind
python3 -IB -Werror "$C/mask.py" pure > blind/pure.json
(cd blind && python3 -IB -Werror "$C/predict.py" pure > minima.json)
python3 -IB -Werror "$C/mask.py" design > blind/design.json
(cd blind && python3 -IB -Werror "$C/predict.py" design > forecast.json)
python3 -IB -Werror "$C/transfer.py" project > blind/external.json
(cd blind && python3 -IB -Werror "$C/transfer.py" forecast > external-forecast.json)
python3 -IB -Werror "$C/phase.py" project > blind/identity.json
(cd blind && python3 -IB -Werror "$C/phase.py" forecast > phase-forecast.json)
bun "$C/recipe.ts" > recipe.json
python3 -IB -Werror "$C/replay.py"
```

The eight linked ThermoML records use their DOI suffix plus `.json`. The group
page is `unifac.html`. WebBook pages use `C<digits of CAS>.html`, fetched with
`?InChI=<full InChIKey>&Mask=4&Units=SI`. Exact bytes are pinned. Refetches
including changed CDN tokens can fail. Preserve the snapshots outside Git.
[Replay](replay.py) checks digests, regenerates the blinded files byte for byte,
destroys hidden response and phase fields in a copy, and checks the first panel's
ideal roots against a direct inversion. Any mismatch stops replay.
