# Predicting two alkane phase diagrams

> Forecast order is asserted for paraffin.
> Git history cannot establish that these predictions preceded access to the outcomes.

**The masked test failed.** The model predicted 20 of 31 interior temperatures within 3 K.
It beat linear interpolation on the even pair and lost on the odd pair. Both eutectic compositions
missed. The solver consumes independent pure-phase inputs. This experiment tests their transfer
to mixtures. It cannot establish how accurately we can calculate a pure melting point from structure.

[Calculator](#calculator) · [Prediction code](paraffin_trial.py) · [Scoring code](paraffin_score.py) ·
[Replay](#replay) · [Pure phase calculations](ACIDS.md#fixed-pressure-calculator)

## What was held back?

[Shen et al.](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2019.04.023.html) studied dodecane with
tetradecane and tridecane with pentadecane. The predictor saw the liquid mass fractions, identities
and pure properties from Finke, Gross et al. (1954) via WebBook
([C12](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112403&Mask=4),
[C13](https://webbook.nist.gov/cgi/cbook.cgi?ID=C629505&Mask=4),
[C14](https://webbook.nist.gov/cgi/cbook.cgi?ID=C629594&Mask=4),
[C15](https://webbook.nist.gov/cgi/cbook.cgi?ID=C629629&Mask=4)).
It converted all compositions to mole fractions using the same source's molecular weights.
No mixture parameters were fitted. The calculation assumes constant phase enthalpies, an ideal
liquid, immiscible pure solids and negligible pressure effects between 101 kPa and one atmosphere.
For the odd pair we included both solid transitions from that source.

Bead fc-bd-001-3hxpf comments 1163 and 1164 record the scoring rules and predictions before reading
the mixture temperatures and eutectic results. The forecast ran from a separate directory containing
only the projection. The same operator controlled selection, projection and scoring. Phase assignments
and branch boundaries were visible in metadata. A second projection with all property values and
phase identities blanked reproduces the input and the prediction. This is a retrospective test with
masked outcomes. It has no independent custody or admission grant.

## Results

The screen required lower mean absolute error than linear interpolation for **each** pair, at
least 75% of interior temperatures within 3 K, and both eutectics within 3 K and 0.05 mass fraction.
Errors below are predictions minus observations. Each recorded point counts once, including both
observations at the shared C13/C15 branch boundary.
The scorer prints each signed error under `pairs[].rows` in the original group and row order
(groups 11 then 12 for C12/C14 and 15 then 16 for C13/C15). Indexing starts at zero.

| Interior measurements | Linear MAE | One solid per species MAE | Competing solids MAE | Within 3 K, competing | Worst error magnitude, competing |
|---|---:|---:|---:|---:|---:|
| C12/C14 | 4.93 K | 2.06 K | 2.06 K | 10/16 | 5.58 K |
| C13/C15 | 1.76 K | 2.73 K | 2.62 K | 10/15 | 6.89 K |
| All | 3.40 K | 2.39 K | 2.33 K | 20/31 | 6.89 K |

Giving the pairs equal weight gives 2.34 K for competing solids and 3.34 K for linear interpolation.
The separate four pure endpoints all fall within 3 K, with MAE 0.93 K. The predicted final species
sets include the reported species for 13/16 and 10/15 interior points. Those counts are descriptive.

| Eutectic | Predicted T | T error | Predicted heavier mass fraction | Fraction error |
|---|---:|---:|---:|---:|
| C12/C14 | 259.51 K | −1.04 K | 0.2603 | +0.0703 |
| C13/C15 | 261.65 K | −5.80 K | 0.2876 | +0.1876 |

The [ThermoML JSON](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2019.04.023.json) reports a C14
fraction of 0.19 in group 10. The paper abstract reports 0.18. We retained the registered table
value. Both give a miss. The composition belongs to the component in `Property-MethodID.RegNum`.
The solid in `PropPhaseID` is the other molecule.

## Does letting the crystals mix help?

**Exposed diagnostic.** We then allowed ideal substitution of the two species in the same lattice,
matching the high forms to one another and the low forms to one another where supplied. This assumes
lattice compatibility without structural confirmation. The original forecast and score stayed frozen.

| Pair | Separate solids bias | Mixed solids bias | Mixed MAE | Worst magnitude | Mixed within 3 K | Between both predictions |
|---|---:|---:|---:|---:|---:|---:|
| C12/C14 | +1.85 K | +6.73 K | 6.73 K | 8.93 K | 1/16 | 3/16 |
| C13/C15 | −2.62 K | +3.01 K | 3.01 K | 5.11 K | 8/15 | 15/15 |

Both errors increased on average. The odd pair moves from systematic underprediction to
overprediction. This motivates measuring the composition and structure of the solid that coexists
with the liquid. The two calculations do not bound nature. Liquid nonideality, phase assignment,
heat capacity and experimental history remain possible explanations.

A [separate replay](phase_replay.py) of the [six exposed pairs](TRANSFER.md#did-the-mixture-improvement-survive-a-new-paper)
reproduced all 58 single-solid ideal temperatures within 0.0000001 K. Including the additional measured
solid transitions changed 12 points. MAE fell from 3.65 to 3.38 K, worst absolute error from 11.84 to
11.14 K and hits rose from 29/58 to 30/58. The existing empirical UNIFAC comparison with one form
was better at 1.45 K MAE and 50/58 hits. It remains a separate comparator.

## Calculator

For each component i and possible crystal s the [engine](../../../delivery/BD-554/thermal_equilibrium.py)
bounds Dᵢₛ = (Gₗᵢ − Gₛᵢ)/(RT) from the complete supplied phases. At liquid mole fraction xᵢ the
separate-crystal liquidus satisfies max(Dᵢₛ + ln xᵢ) = 0 over present species and forms.
For the eutectic the two saturation fractions exp(−maxₛ Dᵢₛ) sum to one. Positive enthalpies
of fusion guarantee monotonicity. The roots use both bounds. No midpoint enters the calculation.

The following synthetic case uses molar energies in J/mol. The subscript `first` always refers to
the first identifier in `pair`. The pure inputs can also come from the cell spectra or the
[linear coupling calculation](ACIDS.md#thermodynamic-integration).

```sh
B=docs/delivery/BD-554
python3 -IB "$B/thermal.py" - <<'JSON'
{"operation":"phase_curve","inputs":{"pair":["A","B"],"target_x":[0,0.25,0.5,1],
 "phases":{
  "A":{"pressure_Pa":100000,"grid_K":[200,400],
       "liquid":{"g_ref_J_mol":[3900,4100],"h_J_mol":[[12000,12000],[12000,12000]]},
       "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}},
  "B":{"pressure_Pa":100000,"grid_K":[200,400],
       "liquid":{"g_ref_J_mol":[3000,3000],"h_J_mol":[[12000,12000],[12000,12000]]},
       "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}}
 }}}
JSON
python3 -IB -Werror "$B/test_thermal_phase_curve.py"
```

For `"solid_model":"shared_lattices"` inside `inputs`, each crystal name must describe a common
lattice in both species. Equal chemical potentials require solid fractions yᵢ = xᵢ exp(Dᵢₛ).
For each lattice solve Σ yᵢ = 1, then take the highest crossing. A metastable pure end member
can still matter in this calculation. The output includes the liquidus, possible lattices and
incipient crystal compositions. See the [regular solution example and 15-pair test](LATTICES.md)
for partial miscibility and a check on the ideal liquid assumption.
All bounds are conditional estimates. Model error, experimental errors outside supplied intervals,
phase sampling, numerical roundoff and finite-size effects remain outside their scope.

## Replay

Use a fresh scratch directory on the build SSD. Store source bytes and pure measurements
outside Git. The forecast digest must remain `442756ad4cb83c648916de15c2b3b04e918d2e41157604f035a14a455b67df6f`.
The scripts check the original source hashes. A [content replay](webbook_snapshot.py) also
accepts archived WebBook content with only transient CDN tokens changed and reports the
new file hashes on standard error. Review any other source drift before attempting a new trial.

```sh
E="$PWD/docs/lab-notebook/thermal-memory/extension"
D=$(mktemp -d "$BUILD_SSD/scratch/alkanes.XXXXXXXX")
cd "$D" || exit
mkdir quarantine isolated
python3 -IB - "$E" <<'PY'
from pathlib import Path
import subprocess, sys
sys.path.insert(0, sys.argv[1])
import paraffin_trial as p
files = {p.RAW: "https://trc.nist.gov/ThermoML/"+p.DOI+".json"}
for cas, _, _ in p.REFERENCES:
    files[p.ROOT/f"C{cas}.html"] = f"https://webbook.nist.gov/cgi/cbook.cgi?ID=C{cas}&Mask=4"
for path, url in files.items():
    data = subprocess.check_output(["curl", "-fsSL", "--max-time", "30", url])
    with path.open("xb") as f:
        f.write(data)
PY
python3 -IB -Werror "$E/paraffin_trial.py" project
cp -n paraffin-input.json isolated/
(cd isolated && python3 -IB -Werror "$E/paraffin_trial.py" predict)
python3 -IB -Werror "$E/paraffin_score.py" --mixing
```

For the older six-pair replay, run `python3 -IB -Werror "$E/phase_replay.py"` in the
[transfer study's scratch directory](TRANSFER.md#replay).
