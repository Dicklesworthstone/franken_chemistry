# Which melting point are we trying to predict?

**Use the closest eligible references and name the event before scoring.** For docosanoic acid (C22),
moving both reference measurements closer changed the estimate by **0.19 K**. In one measured C22 grade,
switching from onset to peak changed the reported temperature by **5.87 K**.

These are **Estimated**, measurement-assisted comparisons under BD-554, `fc-bd-001-m0rr9`. They confer
no admission or grants. The [original Bradley test](../lab-notebook/thermal-memory/extension/CRYSTAL.md)
remains 18/20 within 3 K. The C6 and C22 failures stand. The [historical lot and endpoint](ACID_LINEAGE.md)
remain open under `fc-bd-001-ghp1f`.

## A direct check on the same grade

[Robson, 1998, §2.3](https://discovery.ucl.ac.uk/id/eprint/10105047/1/An_investigation_into_the_mech.pdf#page=75)
identifies the C22 material as Prifrac 2989 from Unichema, stated 85–90%.
[Table 5.4](https://discovery.ucl.ac.uk/id/eprint/10105047/1/An_investigation_into_the_mech.pdf#page=157)
reports onset at 73.49 °C and peak at 79.36 °C for the same material at 10 K/min. The forecast using
closer references misses onset by **+7.20 K** and peak by **+1.33 K**. A catalogue description alone
does not tell us which comparison to make.

[Knothe and Dunn, 2009](https://doi.org/10.1007/s11746-009-1423-2) report a C22 peak just **0.18 K**
above Robson's. Their DSC program reheats at 5 K/min after melting, cooling and holding. They describe
a group purity level above 98–99% with checks on selected materials. We cannot establish a C22-specific
assay of at least 99% or a matched pair of lots from these two studies. The new high-purity forecast
therefore remains **untested**. The previously examined
[Wilson and Chickos onset](ACID_LINEAGE.md#cooling-history-and-purity) is separate.

| Source and event | Original MAE, K | Closer references MAE, K | Original within 3 K | Closer within 3 K | Result |
|---|---:|---:|---:|---:|---|
| Knothe and Dunn, peak | 1.474 | 1.372 | 9/9 | 9/9 | Met |
| Robson, peak | 0.853 | 0.705 | 6/6 | 6/6 | Met |
| Robson, onset | 4.795 | 4.578 | 1/6 | 1/6 | **Failed** |

The criterion for each event was mean absolute error (MAE) ≤2 K, at least 75% within 3 K and no higher
MAE than the original. These endpoints reuse structures and may share literature with our references.
The peak comparison cannot qualify the model for onset, optical clear melt or equilibrium fusion.

We fixed the 20 pairs of predictions before looking up these tables. The named candidate was Knothe
and Dunn. A search limited to two eligible sources found both with two queries. We required C22 and
at least three other even C6–C24 free acids measured at the same defined heating event in a study.
We excluded the original papers, Wilson and Chickos, Ghent, literature-only values, esters, cooling
events and mixtures. Checks on the two pinned PDF pages included visual inspection of the column
order, superscripts and italics.

* [Knothe and Dunn, Table 4](https://ptacts.uspto.gov/ptacts/public-informations/petitions/1508715/download-documents?artifactId=yv8be3V3i78_JoPDj5qteCPwpbexNFmG4QTLMFNWb3NqAzB-6WI9m9o#page=8)
  supplies nine even C8–C24 acids. We use the primary acid peak in each row. Secondary peaks for C12
  and C14 have a distinct typeface. Table 1 is a literature collection.
* Robson supplies six grades sold as single acids, even C12–C22. These are commercial specimens with
  stated purities. The second C18 column is a useful negative control. Table 2.1 specifies at least
  45% each of C16 and C18 for this manufacturing mixture. Relative to the first C18 grade, its onset
  is 12.21 K lower and its peak 12.68 K lower. The replay retains both differences outside the six
  single-acid comparisons.

## Does a different choice of references help?

Start with the [original two-paper library](../lab-notebook/thermal-memory/extension/crystal_transfer.py).
Remove the target structure everywhere. For the alternative, supplement missing lengths with the
[original WebBook aggregates](../lab-notebook/thermal-memory/extension/CRYSTAL.md#replay).
Use exactly two other temperatures per prediction and the existing damped reciprocal-gap equation.
The alternative uses nine additional measured structures across the panel. All original labels were
already exposed. In particular, holding a molecule out of WebBook while predicting it from other
WebBook entries is a within-source test.

| Targets | Original MAE, K | Supplemented MAE, K | Original within 3 K | Supplemented within 3 K | Better / worse / unchanged |
|---|---:|---:|---:|---:|---:|
| Bradley medians, 66 records | 1.446 | 1.167 | 18/20 | 18/20 | 9 / 5 / 6 |
| WebBook, C24 alcohol missing | 1.456 | 1.128 | 17/19 | 19/19 | 10 / 3 / 6 |
| Five ThermoML papers, 8 structures | 1.387 | 1.176 | 15/16 | 16/16 | 4 / 4 / 8 |

The predeclared screen required the same coverage, at least 10% lower Bradley MAE, lower WebBook MAE,
no higher five-paper MAE and no fewer hits on any panel. It passed. The Bradley reduction was 19.3%.
Removing all scored rows of any single structure while keeping predictions fixed leaves a positive
MAE reduction on every panel. The smallest reductions were 0.193, 0.241 and 0.032 K respectively.
The C24 alcohol worsened by 1.45 K on Bradley. Do not pool denominators across sources.

C6 uses C8/C10 instead of C10/C12 and still misses the Bradley median, moving from −5.03 to −3.12 K.
C22 uses C20/C24 instead of C16/C18. Its estimate moves from 354.034 to 353.840 K. Signed error against
Bradley falls from +4.88 to +4.69 K, and against WebBook from +0.83 to +0.64 K.

### What if two adjacent measurements are absent?

Hold out C6/8, C10/12, C14/16, C18/20 and C22/24 in turn within each family and across both libraries.
The first rule picked the nearest two and then tested the distances. Our forecast of full supplemented
coverage **failed**. Adding references made four more comparisons impossible under that rule.

For example, with C14 and C16 withheld, the nearest references for C16 can be C18 and C12. Their
six-carbon separation exceeds the allowed four. C12 and C10 remain usable. The corrected selector
first enumerates eligible pairs. The nearer reference must be within six carbons and the farther within
eight, with separation at most four. Minimize the farther distance, then the nearer distance, preferring
the shorter chain on ties. Only then read the temperatures. A bad temperature, unresolved trend or
excessive input sensitivity stops the calculation without trying a more favorable pair.

| Rule | Base coverage | Supplemented coverage | Common rows | MAE on common rows, K | Hits on common rows |
|---|---:|---:|---:|---:|---:|
| Nearest first | 18/20 | 14/20 | 14 | 1.728 → 1.617 | 12 → 12 |
| Eligibility first | 20/20 | 20/20 | 20 | 1.614 → 1.445 | 18 → 18 |

The first comparison misses the 10% reduction and coverage criteria. The second meets both with a
10.45% reduction and zero lost hits. This second test followed the selection failure. It is a diagnostic
on known targets. All single-target choices were preserved. Across all 5,120 combinations of a target
and availability of its nine neighbors, 2,888 nearest pairs were legal, 968 additional cases had an
eligible alternative and 1,264 had none. This checks geometry alone.

## What a reported range can decide

Take the [two low source ranges and the high report](ACID_LINEAGE.md#what-the-sources-actually-record)
as written. An interval is a reporting stress test. It has no assumed distribution or confidence level.

| Comparison at ±3 K | Signed error of the original forecast | Decision |
|---|---:|---|
| Bradley median, 349.15 K | +4.884 K | Miss |
| Each 74–78 °C report assessed across its range | +2.884 to +6.884 K | Depends on the value |
| PHYSPROP point | −0.116 K | Within tolerance |

For forecast [p, q] and report [a, b], the possible signed errors are [p − b, q − a]. The tolerance
boundary counts as within. Check each report separately. Two disjoint reports can both miss a forecast
between them. Matching values never establish a shared lot or independent replication.

For a point to agree with **every** value of **every** report at tolerance d, it must fall between
max(b) − d and min(a) + d. The three original scalars allow 351.15–352.15 K. Restoring the two ranges
makes this intersection empty. The smallest possible worst error is half the 7 K spread, **3.50 K**.
These are compatibility calculations. They cannot supply a corrected melting point.

The 66 individual Bradley records yield 56 within tolerance and 10 outside for the original predictions.
All reports agree with the estimate for 16 structures, all miss for one, and three have both outcomes.
Even using only the scalar entries, no point would cover every C6 alcohol or C16 alcohol record at 3 K.
The [decisive experiment](ACID_LINEAGE.md#what-would-settle-it) still requires traceable specimens.

## Calculator

Run from the repository root. This **synthetic** library demonstrates the two-structure holdout.
`library_K` takes priority over `supplement_K` at the same identity. The target is automatically excluded.
The optional `reference_error_K` and `max_reference_shift_K` apply only to sensitivity to the inputs.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"melting_neighbors","inputs":{
  "smiles":"CCCCCCCCCCCCCCCC(=O)O",
  "library_K":{"CCCCCCCCCC(=O)O":302,"CCCCCCCCCCCC(=O)O":314},
  "supplement_K":{"CCCCCCCCCCCCCCCCCC(=O)O":342},
  "withheld":["CCCCCCCCCCCCCC(=O)O"]}}
JSON
```

### Calculate and compare in one request

`melting` takes exactly one of `phase_data`, `references_K` or `library_K`. With a library it uses the
same selection as `melting_neighbors`. Both commands accept a `comparison` and optional liquidus
observations. For the latter, supply the observation pressure in `phase_data.pressure_Pa` or, for
empirical estimates, `reference_pressure_Pa`. The liquidus check rejects a melting result entirely
below the necessary floor, even if the displayed endpoints round to the same number. It never clips
the result or corrects a reference temperature for pressure.

Here the synthetic liquid has a molar Gibbs energy 12,000 − 40 T J/mol above the crystal. Their
crossing at 300 K just meets a 3 K tolerance against a 297 K measurement. The calculator fills in
the forecast's structure and temperature interval. A caller cannot replace either in `comparison`.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"melting","inputs":{
  "smiles":"CCCCCC(=O)O",
  "phase_data":{"pressure_Pa":101000,"grid_K":[250,350],
    "liquid":{"g_ref_J_mol":[2000,2000],"h_J_mol":[[12000,12000],[12000,12000]]},
    "crystals":{"alpha":{"g_ref_J_mol":[0,0],"h_J_mol":[[0,0],[0,0]]}}},
  "comparison":{"id":"calc","basis":"matched","tolerance_K":"3",
    "target":{"lot":"L1","assay":"A1","phase":"alpha","history":"H1","protocol":"P1",
      "pressure_Pa":101000,"endpoint":"equilibrium_fusion"},
    "observations":[{"id":"obs","run":"R1","kind":"measurement",
      "smiles":"CCCCCC(=O)O","span_K":["297","297"],
      "target":{"lot":"L1","assay":"A1","phase":"alpha","history":"H1","protocol":"P1",
        "pressure_Pa":101000,"endpoint":"equilibrium_fusion"}}]}}}
JSON
```

The calculated interval rounds outward onto the decimal grid. A matched calculation requires
`equilibrium_fusion`, the same pressure and one uniquely identified last solid. Identifiers for the
specimen and method remain declarations. Use `reported` for empirical estimates, which compare the
published point. Their `reference_stress_K` describes sensitivity to input errors only.

### Withhold both components of a mixture

For `fragment_pair`, pass the library as `neighbors` in place of `melting_K` or `references_K`.
This synthetic example keeps both measured target values out of both fits. Inspect
`temperature_estimates` for the selected identities, temperatures and sources. C14 uses C10 and C12.
C16 uses C18 and C20. The fragment heat estimates are unchanged.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"fragment_pair","inputs":{
  "pair":["CCCCCCCCCCCCCC(=O)O","CCCCCCCCCCCCCCCC(=O)O"],"target_x":[0,0.5,1],
  "neighbors":{
    "library_K":{"CCCCCCCCCC(=O)O":302,"CCCCCCCCCCCC(=O)O":314,"CCCCCCCCCCCCCC(=O)O":323},
    "supplement_K":{"CCCCCCCCCCCCCCCC(=O)O":333,"CCCCCCCCCCCCCCCCCC(=O)O":342,
      "CCCCCCCCCCCCCCCCCCCC(=O)O":349}}}}
JSON
```

For `crystal_curve`, either entry in `temperatures` can be a library object like `neighbors`
above. The other may supply its own `tm_K` or references. Both components are excluded from every
automatic temperature fit. Automatic targets remain limited to even C6–C24 straight acids and alcohols.
`chain` and `mixture` with `include_crystal=true` apply the same pair rule to the pure-card training
set for their single missing compound. In `mixture` the partner has a known card.

### Compare an external forecast

Use `melting_comparison` with decimal strings in kelvin, up to 18 decimal places. Repeat a point's
value as both endpoints. The following is one reporting range, with the original prediction.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"melting_comparison","inputs":{
  "basis":"reported","tolerance_K":"3",
  "forecast":{"id":"transfer-C22","smiles":"CCCCCCCCCCCCCCCCCCCCCC(=O)O",
    "span_K":["354.03359132169373","354.03359132169373"]},
  "observations":[{"id":"Bradley-6406-source","kind":"reported_range",
    "smiles":"CCCCCCCCCCCCCCCCCCCCCC(=O)O","span_K":["347.15","351.15"]}]}}
JSON
```

Each record returns `all_within`, `none_within` or `unresolved`. A mixed set is unresolved.
`point_cover_K` gives the intersection above or `null` if it is empty. Use `reported_point` for a scalar.

For a comparison conditional on a declared measurement, select `basis="matched"`. Both the forecast
and each observation must carry the same `target` object. Give each record a unique `id` and each
measurement a distinct `run`. A different pressure, phase, protocol, assay, lot, history, event or
molecule refuses the comparison. The fields reference the caller's records. Matching identifiers
cannot authenticate a record. Use a separate request for each event. The synthetic case below would
refuse if either onset were replaced by `dsc_peak` alone.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{"operation":"melting_comparison","inputs":{
  "basis":"matched","tolerance_K":"3",
  "forecast":{"id":"p","smiles":"CCCCCC(=O)O","span_K":["270","271"],
    "target":{"lot":"L1","assay":"A1","phase":"P1","history":"H1","protocol":"D1",
      "pressure_Pa":101325,"endpoint":"dsc_onset"}},
  "observations":[{"id":"r","run":"scan1","kind":"measurement",
    "smiles":"CCCCCC(=O)O","span_K":["268","269"],
    "target":{"lot":"L1","assay":"A1","phase":"P1","history":"H1","protocol":"D1",
      "pressure_Pa":101325,"endpoint":"dsc_onset"}}]}}
JSON
```

## Replay

Use Python 3.11+ and Poppler's `pdftotext`. Under an external `quarantine/` directory, keep the
[2014 and 2019 anchor papers and WebBook pages](../lab-notebook/thermal-memory/extension/CRYSTAL.md#replay).
Both replays verify the original parsed WebBook observations and the frozen estimates. The comparison
also requires the five ThermoML papers and the [source lineage inputs](ACID_LINEAGE.md#replay) for
`acid-lineage`. The calorimetry replay additionally needs the exact two PDFs linked above, saved as
`Knothe-Dunn-2009.pdf` and `UCL-10105047.pdf`. The [reader](../delivery/BD-554/acid_calorimetry.py)
pins the PDFs and the prediction digest. No source payloads belong in Git.

```sh
B="$PWD/docs/delivery/BD-554"
python3 -IB -Werror "$B/test_thermal_comparison.py"
(
  cd "${C22_DIR:?}"
  python3 -IB -Werror "$B/test_acid_comparison.py" --archive
  python3 -IB -Werror "$B/acid_comparison.py"
  python3 -IB -Werror "$B/acid_calorimetry.py"
)
python3 -IB -Werror planning/tools/check_research_suite.py --with-phase -j 3 \
  --replay "acid-comparison=$C22_DIR" --replay "acid-calorimetry=$C22_DIR"
```

The [comparison](../delivery/BD-554/acid_comparison.py) preserves the original transfer lock and scores.
The [suite](../../planning/tools/check_research_suite.py) checks both reports in full, including failed forecasts.
The paired predictions were recorded under SHA-256
`28e9cde1b8a49573b4e709f554a66225b23c047c9bf05fc8354a5fb10be33ed3`.
Project research records for the placement, adjacent holdout, eligibility correction and two added
studies are `mem_01MACZ5QB2EJ094QDRYV9ZMVV4`, `mem_01MACZVH7AE0BS71R9X8SQR05T`,
`mem_01MACZZHYVE459YJFV7YCKZCQ6` and `mem_01MAD030QAE5CBF6WB2PFQ7A1Z`, respectively.
These records document the intended sequence. They cannot establish independent blinding.
