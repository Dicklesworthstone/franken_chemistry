# A measured-neighbour comparison for the J-A melting screen

**Estimated.** Given one or two measured melting temperatures, how well does a cheap extrapolation predict
the next straight chain? Compare BD-114.03 on the same eligible compounds, at the same pressure and with the
same definition of melting. Report coverage and refusals alongside errors. Keep the structure-only score separate.

## Use in M1

- The [frozen rule](neighbour_rule.toml) defines the formula, support, selection order and three panels.
  [neighbour.py](neighbour.py) calls the existing calculator. Use `predict` with one or two explicit references.
  For a library use `compare`, which withholds the target before choosing a pair. It never reads the target
  temperature or silently substitutes a singleton. Giving the target as an explicit reference refuses.
- Supply exact straight-chain spellings from the record, in kelvin. Count the carbonyl carbon. Use even acids
  and even primary alcohols. Opt in to exploratory results for alkanes and odd primary alcohols. Odd acids failed
  and refuse. The two constants are empirical for the polar series. The reference stress interval covers only
  the declared input perturbation. It omits model error.
- BD-125 and BD-133 should join the [exposure list](exposed_structures.tsv) on `MoleculeId` before splitting.
  It includes 20 even polar compounds, 14 TRANSFER anchors, 19 TRANSFER targets and six mixture partners.
  The ten even polar anchors are among the 20. [check_exposures.mjs](check_exposures.mjs) checks all 59 identities
  in three spellings with the reviewed Rust engine. Check other studies and source overlap separately.
  An absent identity carries no guarantee of blindness.
- No fusion heat, polymorph, supercooling or crystallization time follows. For one commercial C22 acid grade,
  [onset and peak differ by 5.87 K](../../rigor/ACID_COMPARISON.md). Specify specimen, protocol and endpoint.
  Compare the joint uncertainty with the [actual decision boundary](ACCURACY.md).

## What has been replayed

All panels were already exposed. The two alkane scores share all targets and predictions. They differ in
the comparison source. The original acid misses at C6 and C22 remain in the score.

| Historical panel | Published MAE | Within 3 K | Current independent check |
|---|---:|---:|---|
| [Even acids and alcohols](../../lab-notebook/thermal-memory/extension/CRYSTAL.md) | 1.45 K | 18/20 | Withheld. ThermoML references unavailable |
| [Alkanes, Bradley](../../lab-notebook/thermal-memory/extension/TRANSFER.md) | 0.78 K | 11/11 | Both implementations agree on 11/11 with the original forecast file and score |
| [Alkanes, WebBook](../../lab-notebook/thermal-memory/extension/TRANSFER.md) | 0.63 K | 11/11 | Predictions checked. WebBook targets unavailable |

[check_forecast.py](check_forecast.py) compares each damped prediction to the original
[TRANSFER lock](../../lab-notebook/thermal-memory/extension/transfer_score.py), including reference order in
the calculator. [test_replay.py](test_replay.py) separately parses the worksheet and solves the local reciprocal
model with rational arithmetic. Both use the same [permission check](fw73_offline.py). Neither comparison
is a second experiment. The independent [energy balance](energy_balance.py) solves for temperature, then checks
stored heat against flux. It reconstructs five boundaries for each dwell and recharge threshold. Each must
also lie between direct evaluations at the stated resolution on either side.

## Inputs and permissions

| Input | Selection and provenance | Current use |
|---|---|---|
| Alkane references and Bradley targets | Bradley, Williams and Lang, [Open Melting Point Dataset v2](https://doi.org/10.6084/m9.figshare.1031637.v2), file 1503990. Take the median of unflagged entries per structure. See the exact disjoint carbon lists in the rule. | Previously held, digest-matched local copy only. See the [isolated register](data/chemreg/source-register.toml) and [purpose records](data/chemreg/rights/). |
| Even polar references | [Original library](../../lab-notebook/thermal-memory/extension/cold_start.py), 2019 compounds 2–9 and 2014 compounds 5–6. Both paper identifiers and file digests are in the rule. | Withheld under OPEN-OWN-13(f) and OPEN-DATA-90. No approved ThermoML purpose record. |
| Second alkane comparison | NIST Chemistry WebBook, SRD 69. The [original design](../../lab-notebook/thermal-memory/extension/series_trial.py) gives the CAS keys. | [No grants](../../../data/chemreg/rights/nist-srd.toml). |

The [version metadata](https://api.datacite.org/dois/10.6084/m9.figshare.1031637.v2) identifies CC0 1.0.
The file API's licence fields are empty. The review covers metadata and the held copy for this offline comparison
only. It confers no service access, clearance of third-party rights, training, redistribution or admission.
The source stays in quarantine. The production register, corpus and seal are unchanged.

## Reproduce offline

From the project root, use Python with NumPy and SciPy, plus `b3sum`. The default tests need no workbook.

```sh
D=docs/delivery/FW-73
python3 -IB "$D/test_neighbour.py"
python3 -IB "$D/test_replay.py"
bun "$D/check_exposures.mjs"
```

With an authorized offline directory containing `quarantine/BradleyMeltingPointDataset.xlsx` outside the
checkout and the original `series-forecast.json`, supply their locations explicitly.

```sh
python3 -IB "$D/check_forecast.py" --replay "$OFFLINE" --forecast "$FORECAST"
python3 -IB "$D/test_replay.py" --replay "$OFFLINE" --with-comparator
```

The second command finishes the independent calculation before it loads the original comparator. It checks
the identities of all 30 contact and recharge boundaries and pairs the two sets of three panels by name. For a
scored panel the input digests, measurement counts and hit counts must agree. The two mean absolute errors
and the historical value must fit within 0.01 K of each other. Exit 2 means at least one panel is unavailable,
1 means a check failed and 0 requires a complete match. A missing workbook cannot turn into a passing score.

Each of the 36 JSON lines carries its FW task in `detail.fw_bead`. The §56.0 `bead` field names the intended
plan consumer, BD-114.03 for the melting screen, BD-130 for contact and BD-169 for recharge. These lines
do not qualify those stages. Save stdout to a new file outside the checkout for `cargo xtask check-log`.
To get the original records separately, run `neighbour.py --replay "$OFFLINE"` and
`test_replay.py --replay "$OFFLINE"` from this directory. Those use FW task names directly.
Keep these internal receipts out of the corpus. FW-73.02 and FW-73.03 remain open until all three panels replay.
