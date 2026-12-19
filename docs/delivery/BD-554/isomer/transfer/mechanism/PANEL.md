# A matched-lot test of the diacid models

**Proposed, awaiting independent custody and laboratory measurements.** All numbers below are
Estimated. These are prospective replication targets selected after reviewing the literature.
No actual sample data are bundled. The original failed forecasts stay failed.

## Start with three questions

1. At xD = 0.229146706 in DG, which crystal disappears last? The pure path gives D at
   361.62 K. Transfer gives G at 348.95 K. Conditioning transfer on the published eutectic
   gives D at 351.41 K. The last two temperatures are within 3 K of each other. Only a
   direct phase assay can separate these assignments. An inferred label based on a fitted
   switch would reuse the assumption under test.
2. Hold adipic acid at xA = 0.300 and compare AB with AL. A partner-independent saturation
   predicts no shift when adipic acid is last in both. The conditioned model predicts
   AB warmer by 12.76 K. Use the same comparison for DG and DP at xD = 0.400, with a
   predicted shift of +6.06 K. Confirm that the same solid form persists. A positive
   result could also reflect impurities, kinetics or a phase change.
3. At xA = 0.300 in AN, all three reported switches lie in an unsampled gap of the
   [independent diagram](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00628.html).
   Conditioning on the 2015 report gives N last at 373.36 K. The 2020 report gives A at
   381.97 K. The independent abstract gives A at 376.64 K. Check the component order
   against the source tables before accepting a composition.

A means adipic, B benzoic, D 2,2-dimethylsuccinic, G 3-methylglutaric, L glutaric,
N azelaic, P pimelic and T sebacic acid. Verify full structures and purity before use.
In particular the title and structure records for G disagree.

## What the independent custodian needs to freeze

* Register the model and protocol file hashes, forecast output, lot codes, methods,
  pressure, temperature and composition calibration, thermal schedule, uncertainty budget,
  acceptance criteria and masked random order before collecting outcomes. Keep the
  mapping and predictions away from analysts until all readings are sealed.
* Use three independent preparations per condition, each matched across comparisons.
  These three blocks screen reproducibility. They do not establish statistical power.
  Preserve raw traces, water and impurity assays, matched pure fusion and solid transitions,
  heating and cooling cycles, rate dependence and diffraction or calibrated microscopy.
  Record first onset separately from disappearance. Distinguish metastable events,
  polymorphs, solid solutions, new compounds and mixed crystals. Withhold an equilibrium
  reading if reversibility or a phase assignment is unresolved.
* For each of LNT, ANT, ALN, ALNT and ALT, locate simultaneous coexistence independently
  along intersecting composition sections per block. These are five invariant searches,
  not five single-sample runs. Assay the coexisting liquid, all solids and integrated
  latent heat at that composition, separated from solid transitions. Preserve exploratory
  runs. Predefine the search density, stopping and estimation rules. LNT and ALNT are
  the primary replication pair. ANT tests the shared interaction. ALN checks the
  temperature/composition split. ALT has no numerical outcome in this study.
* No discretionary exclusions. Preserve missing or compromised runs and reasons in the
  custodian's log. Freeze one decoded record per block and condition. Keep raw and decoded
  records outside Git. Investigate any failed endpoint independently. No pooled grant.

## Score the decoded panel

From this directory with the [replay work folder](README.md#replay), use fresh output paths.

```sh
rch exec -- python3 -IB -Werror assay.py "$work" --forecasts
rch exec -- python3 -IB -Werror assay.py --blank
rch exec -- python3 -IB -Werror assay.py "$work" --score "$work/decoded.json"
```

`--blank` emits a complete 33-slot JSON template. Suffixes 1–3 denote matched blocks.
DG40 is the xD = 0.400 comparison. DG denotes the primary probe. Retain every key.
Leave unavailable observations null. Each populated slot has exactly these fields.

| Field | Meaning |
|---|---|
| `clear_K` for binary or `invariant_K` for multicomponent | Equilibrium disappearance or coexistence temperature in K |
| `onset_K` and `u_K` | Observed first onset and positive uncertainty radius for the scored temperature in K |
| `x` and `u_x` | Normalized measured liquid mole fractions in system-letter order and a common positive absolute uncertainty bound |
| `assay` | `diffraction`, `microscopy` or `unresolved` |
| `solids` | Identified letter, all letters in system order, `other`, `mixed` or `unresolved` |
| `heat_J_g` and `u_heat_J_g` | Fusion heat and positive uncertainty radius, both null when unavailable |

Use `other` for a confirmed unexpected phase or form, `mixed` for a confirmed unexpected
assemblage and `unresolved` for ambiguity. A chemical letter requires confirmation of
the reference phase. The scorer cannot authenticate custody, lots or crystal assignment.
Matched contrasts require both assigned phases. For binary targets require the measured
first fraction plus its uncertainty to lie within ±0.001 of the registered point. Interpret
pairwise shifts with the reported residual composition difference and uncertainty.

Each endpoint is separate. The screens are ±3 K, maximum absolute mole-fraction error
≤0.05 for an invariant, agreement with the assigned solid set and heat inside the
reported heat interval. Missing heat remains unscored. The original LNT primary was
transfer. The later four-acid forecast used the pure path. Exit 2 signals malformed,
incomplete or ambiguous input. Exit 0 means the phase and temperature records were
scored, even when a model fails. No outcome automatically changes evidence status.
