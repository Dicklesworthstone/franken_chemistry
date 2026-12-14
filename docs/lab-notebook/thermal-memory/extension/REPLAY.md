# Running the thermal-memory follow-up

[Results](RESULTS.md) · [Trial planner](design.html) · [Reference code](../../../delivery/BD-554/thermal.py)

## One calculation with no downloads

Run from the repository root. The command takes a file or standard input. This example asks how
strongly the cells exchanged material given two illustrative acid assays and absolute errors.

```sh
B=docs/delivery/BD-554
python3 -IB "$B/thermal.py" - <<'JSON'
{
  "operation": "infer_exchange",
  "inputs": {
    "grams": [[3.796,45.651],[40.201,10.352]],
    "hold_s": 100,
    "acid_fractions": [0.19,0.68],
    "absolute_errors": [0.01,0.01],
    "source": "Illustrative assay for testing the inverse"
  }
}
JSON
python3 -IB -Werror "$B/test_thermal.py"
```

The CLI rejects duplicate fields and oversized inputs (>1 MiB). Malformed or out-of-domain
requests return a typed refusal with a repair action and exit 2. A valid history without
optics returns its physical estimates with a nested optical refusal. All model outputs are
Estimated. A library maps species names to objects with g_mol, tm_K and fusion_J_mol.
Use measured properties with the matching solid state and uncertainty for real work.
An estimate is never an observation. The starting values below are illustrative.

```sh
python3 -IB "$B/thermal.py" - <<'JSON'
{
  "operation": "history",
  "inputs": {
    "library": {
      "acid": {"g_mol":200.322,"tm_K":318,"fusion_J_mol":34000},
      "alcohol": {"g_mol":214.393,"tm_K":311,"fusion_J_mol":43500}
    },
    "pair": ["acid","alcohol"],
    "grams": [[3.796,45.651],[40.201,10.352]],
    "hot_K":315.15, "hot_s":60, "exchange_g_s":1,
    "cold_K":293.15, "cold_s":120, "hazards_per_s":[0.02,0.02],
    "read_K":305.15, "read_s":60, "growth_s":30, "melt_s":10,
    "optics":{"full_solid_T":0.15,"threshold":0.7,"error":0.03},
    "source":"Illustrative inputs, no specimen"
  }
}
JSON
```

| Operation | Inputs and limits |
|---|---|
| chain | library and smiles. Only unbranched C8–C20 even primary alcohols ending in O or acids ending in (=O)O. Excludes the target. At least three other homologs and one within two carbons. |
| mixture | As for chain, with the target absent from library. Supply partner_smiles, partner (a pure card), basis (mass or mole) and target_fractions (1–1024 values between 0 and 1). Each fraction refers to the missing target. |
| pressure | library, pair, mole fraction x of first species, p_MPa, family (fatty_alcohol or ethyl_ester), anchors mapping each key to [T0.1, T20] in K. Optional reporters are [key1, key2, x1, T0.1, T20]. Only other pairs inform the two diagnostics. Declare one comparable family. |
| heat | library keyed as in chain, target with acid, alcohol, acid_mass_fraction and protocol. Optional references have the same fields plus J_g. Use only unfilled scans. |
| transport | temperature_K, viscosity_Pa_s, radius_m, density_kg_m3, area_m2 and length_m. Stokes–Einstein scale and stagnant-channel conductance. |
| exchange | grams, exchange_g_s, hold_s. Two fixed-mass liquid cells. Rows are cells and columns follow the chemical pair. |
| infer_exchange | As in the first example. Both assays must support a shared exchange progress. Null upper_g_s means the upper rate is unbounded. |
| lamella | grams, diffusivity_m2_s, thickness_m, hold_s, acid_window [low, high] in mass fraction. Thickness covers both layers. Use equal density only. |
| induction | trials with unique specimen, seconds and Boolean event. Use one matched condition. Count right-censored event-free time in exposure. |
| history | As in the second example. Instantaneous temperature steps, cold below eutectic, read above it. Hot cells must be fully liquid. Rates are conditional inputs. |
| scan | heating_C and cooling_C in onset, peak, end order, cold_C, hot_C, guard_K and source. A scan span does not determine an isothermal hold. |
| photos | cold and warm arrays of two observations each in the same cell order, threshold, source. Each observation has dark, clear (liquid reference), sample and error_counts. Use unsaturated linear signals, identical exposure and calibrated error bounds. |

## Additional challenge operations

[Results, limits and seven-paper replay](CHALLENGE.md) · [Offline planner](design.html)

Run each example from the project root. These illustrative values exercise the command format.

```sh
B=docs/delivery/BD-554
python3 -IB "$B/thermal.py" - <<'JSON'
{"operation":"fragment_pair","inputs":{
  "pair":["CCCCCCCC(=O)O","CCCCCCCCCCO"],"target_x":[0,0.25,0.5,0.75,1],
  "melting_K":[290,281]}}
JSON
python3 -IB "$B/thermal.py" - <<'JSON'
{"operation":"rebalance","inputs":{"grams":[[3.796,45.651],[40.201,10.352]],
 "acid_window":[0.29288489563968445,0.47583615242639216],"hold_s":60}}
JSON
python3 -IB "$B/thermal.py" - <<'JSON'
{"operation":"assay_window","inputs":{"grams":[[3.796,45.651],[40.201,10.352]],
 "acid_window":[0.29288489563968445,0.47583615242639216],"inventory_error_g":0,
 "assays":[null,{"fraction":0.47219,"error":0.003,"unrecovered_g":0.1}],
 "source":"Example with selective loss after isolation"}}
JSON
```

| Operation | Interpretation |
|---|---|
| pressure | Use the usual inputs plus `"extrapolation":"log_pool"` for the optional all-anchor estimate. Each omitted_shift_anchor_K entry omits only that species' increment. The ambient reference stays fixed. slope_K_MPa still describes the linear control. Keep the default for esters. |
| fragments | Supply smiles as for chain. Optional anchor has smiles and card for a different same-family homolog within four carbons. Omitting it uses empirical Joback groups alone. |
| fragment_pair | Both chains follow the same grammar. target_x gives mole fractions of the first. Optional anchors is a two-slot list of anchors or nulls excluding both targets. Optional melting_K overrides both estimated melting points for the curve only. The fragments field retains the original estimates. |
| history | Optional delay_s is part of hot_s lost before liquid exchange. It must lie between zero and hot_s inclusive. |
| rebalance | Supply grams, acid_window and positive hold_s. Returns ideal loads before rounding, preserving feed concentrations and total mass. Contact status is at zero exchange. Use entry_g_s for each boundary. Recalculate with actual weights. |
| assay_window | Supply the two fixed cell masses through grams. Their first column also defines nominal total free acid, bounded by inventory_error_g. Give an acid_window, source and two assay slots. At least one needs a recovered acid mass fraction, its absolute error and a bound on unrecovered grams. Missing mass applies after isolation. |

Both new mass calculations accept the same compiler report as exchange. For assay interpretation,
establish actual masses and acid closure independently. Using recipe commands alone gives a hypothetical scenario.

## Predict a binary curve from a withheld structure

This synthetic example supplies three acid homologs and a measured-partner placeholder.
The CLI estimates the missing C12 acid and predicts temperatures for the two pure ends
and an interior mass fraction. Compare `curves.card` with `curves.nearest`. Both use the
same target molar mass. The returned `target_x` and `eutectic_target_x` are mole fractions.
Partner structures may also be straight alkanes (C8–C20) or straight saturated esters with
the acyl chain first (2–20 acyl carbons, 1–12 alkyl carbons). This narrow syntax checks
structure and molar mass. The ideal-mixture assumption still needs experimental testing.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{
  "operation": "mixture",
  "inputs": {
    "smiles": "CCCCCCCCCCCC(=O)O",
    "library": {
      "CCCCCCCCCC(=O)O": {"g_mol":172.268,"tm_K":304,"fusion_J_mol":28000},
      "CCCCCCCCCCCCCC(=O)O": {"g_mol":228.376,"tm_K":327,"fusion_J_mol":45000},
      "CCCCCCCCCCCCCCCC(=O)O": {"g_mol":256.43,"tm_K":336,"fusion_J_mol":53000}
    },
    "partner_smiles": "CCCCCCCCCCCCCCO",
    "partner": {"g_mol":214.393,"tm_K":311,"fusion_J_mol":43500},
    "basis": "mass",
    "target_fractions": [0,0.44,1]
  }
}
JSON
```

## Test the actual split recipe against an exchange window

For `exchange`, `infer_exchange`, `lamella` and `history`, replace `grams` with a Rust
`recipe` report, ordered `packages` and ordered ingredient IDs in `pair`. The first ID
must correspond to the acid for acid assays. For history, key the pure library by those IDs.
The reader checks exact gram bases, distinct species and separate premix operations. It
rejects a final pooling operation, missing ingredients and conflicting explicit weights.
It trusts the supplied identifiers and cannot authenticate an arbitrary compiler report.
The archived [report](split-report.json) came from the [original Rust runs](../REPLAY.md).

This example uses the same estimator as the CLI and two illustrative acid assays.
It needs no source downloads.

```sh
python3 -IB - <<'PY'
import json, sys
from pathlib import Path
sys.path.insert(0, "docs/delivery/BD-554")
from thermal import estimate

folder = Path("docs/lab-notebook/thermal-memory/extension")
def read(name):
    return json.loads((folder / name).read_bytes())

inputs = dict(recipe=read("split-report.json"), packages=["A", "B"],
              pair=read("../routes.json")["split"]["species"],
              hold_s=60, acid_fractions=[0.407, 0.472], absolute_errors=[0.005, 0.005],
              acid_window=read("witness.json")["acid_mass_window"], source="Illustrative paired assays")
print(estimate(dict(operation="infer_exchange", inputs=inputs))["contact"])
PY
node docs/lab-notebook/thermal-memory/extension/check.cjs
```

The result is `unresolved`. Changing each absolute error to 0.001 puts the compatible
interval inside. The optional `acid_window` on exchange, inverse and history requires
a pooled composition strictly inside it. Each cell must enter the open window. The later
crossing determines `entry_g_s`. At zero dwell a null entry rate means no finite rate
will suffice. A null inverse `upper_g_s` means no finite upper bound. The numerical padding
of eight binary64 spacings at one is separate from the supplied assay uncertainty.
For a bilayer already inside, the required dwell is zero with no thickness limit.

## Replay eight quarantined source files

The three new papers, octanol recovery, two pure-input sources and both pressure studies use
the ThermoML intake already in the notebook. Keep source payloads outside the repository.
This replay checks local hashes and the original forecast against the regenerating code.
The predictions are already exposed. No new blind evaluation is possible on these rows.

```sh
set -e
D="$PWD/docs/lab-notebook/thermal-memory/extension"
S=$(mktemp -d "${BUILD_SSD:?}/scratch/fchem-followup.XXXXXXXX")
mkdir "$S/quarantine"
(
  cd "$S"
  python3 -IB "$D/../../pressure/intake.py" \
    10.1016/j.fluid.2019.05.020 10.1016/j.fluid.2014.01.004 \
    10.1016/j.fluid.2014.04.020 10.1016/j.tca.2017.07.006 10.1016/j.tca.2017.12.019 \
    10.1016/j.tca.2014.05.022 10.1021/acs.jced.5b00330 10.1016/j.fluid.2014.09.007
  python3 -IB -Werror "$D/replay.py"
)
```

A source, numeric or byte mismatch stops the replay. Check the input version, Python version
and platform before diagnosing a scientific change. The reference used macOS arm64 Python 3.15.
The prediction SHA-256 before reveal was
`c28272258f60dc5d6cea939b9935c0ae1497187a1710a0e1734717ad19e96739` (comment 1108).
The older [two predictions](../REPLAY.md) remain unchanged.

## Regression boundaries

- The existing pure-card, liquidus and equilibrium functions remain unchanged. A separate
  module exposes cold starts, same-protocol heat transfer and pressure alternatives.
  The code verifies both archived alcohol shift errors to 1e−9 K. Revert to component_K
  and ideal_J_g for the prior calculations. No automatic estimator writes to the library.
- Heat transfer leaves the phase calculation unchanged. Within 1e−10 mole fraction of
  the predicted invariant, there is no resolved last solid and the estimate stays additive.
  Chain-length ties select the shorter chain. The pressure weight uses the lower median
  and drops direction magnitudes at or below 1e−12 K. Pressure calibration excludes the
  query pair and keeps the unsuccessful predictor visible as challenger_K.
- Time and fraction inverses use expm1 and log1p. The cell calculation uses a common mass
  balance. The planar bound is separate. There is no numerical time integration loop or
  silent assumption of independence. A missing contrast model supplies no readout.
- Tests cover missing inputs, wrong rates, repeated observations, held-out molecule exclusion,
  the weighted median optimum, independent quadrature and Fourier sums, conservation, inverse
  consistency, hysteresis, false clears and CLI errors. Holdout results stay separate from
  computational verification. The replay also runs the CLI and compares 116 values against
  the frozen predictions within 1e−9 in their original units. This allows reversing the
  component order. The original byte checks still apply.
