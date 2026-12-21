# Cited numbers located in their sources (FW-67.03)

Checked on 2026-12-21. Every cited number we use as an input is located in its source, marked not retrieved, or a bug.

`python3 -IB planning/tools/check_cited_numbers.py` repeats the paper-table part. It reads the tables from the articles in
`cache/raw/epmc/` (not in git) and falls back to the cells recorded in `docs/rigor/citations/numbers.json`. The site build
runs it too. The other comparisons below were made once against files fetched that day.

## Located

| Input | Source | Compared | Differ |
|---|---|---|---|
| Four data packs (`data/chemdb/`) | tables of the four cited papers | 344 values | 0 |
| Table values typed into probe, annex and notebook code (22 places) | tables of five papers | 184 values | 0 |
| Nuclide masses | AME2020 `mass_1.mas20.txt`; CIAAW 2020 masses | 18 rows | 0 |
| Standard atomic weights | CIAAW 2024 page | 118 elements | 0 |
| Isotope lists | CIAAW isotopic-abundances page | 92 elements | 0 |
| Molar mass constant | NIST CODATA 2022 page | value and uncertainty | 0 |
| Five basis sets (`probes/r004-abinitio/data/basis/`) | Basis Set Exchange | 5 files | 0 |
| NIST ThermoML files pinned by hash in the study scripts | `trc.nist.gov/ThermoML/<DOI>.json` | 58 files, SHA-256 | 0 |

In the packs, 14 values differ from the exact unit conversion in the last binary place, because the packs converted in f64.
The checker lists them. Typed values must match exactly. Where a typed number is computed or assumed, `numbers.toml` says so.

Comments in `pcm_touch_experiment.rs` and `ja_cyclic_hysteresis_experiment.rs` (`probes/r002-tierb/examples/`) credit the
fresh PW1 and PW05 enthalpies and cooling temperatures to Table 4 of 10.3390/polym13121987. The paper prints them in Table
5. The numbers are right. The comments stay as they are because the G-WK-00 receipt records the hashes of both files.

## Not retrieved

| Input | Source | Why |
|---|---|---|
| `probes/w7-md-pilot/tests/fixtures/trappe_ua.toml` | 10.1021/jp972543+ | paywalled |
| Transcribed naphthalene solubilities (`BD-554/solvent_bath.py`) | 10.1134/S0036024408080037 | paywalled |
| Transcribed ethanol blend pressures (`BD-554/solvent_blend.py`) | 10.1021/je00016a010 | paywalled |
| Nominal layer properties (`BD-554/heat_meter.py`) | 10.17632/ygxk82g498.1, open | the site returned errors; its published hashes equal the ones we pin |

## Bug

`fc-bd-001-q9yo9`: the test fixture labelled OpenFF Sage 2.1.0 (`probes/w7-md-pilot/fixtures/ff/openff_sage_dev.toml`) does
not hold Sage's bond or van der Waals values. It is a development fixture and ships nowhere.

## Fetched files

| BLAKE3 | File |
|---|---|
| `4eb15dd5719f807ae6a9dd8d1d37a04cc0dd980a0cd5f2d29a0bd54c8f66d719` | AME2020 `mass_1.mas20.txt` |
| `8a3f13b6d365dd4a5025cc0ca25fad31c0dd4f34a0f5edca9b4850c473bb6d3d` | CIAAW atomic masses CSV |
| `8d867196de03df41c1e753f97a0816a9ceb096a8f85450509ef60ebeba36d2e2` | CIAAW standard atomic weights page |
| `03e5f91abc92c714e785678475116a6367c41fc35f18bb4327d2f05263457837` | CIAAW isotopic abundances page |
| `82b77d88960690ef19964748ca1fbec5d915ada2408984413e42ddeaaa68c750` | NIST CODATA molar mass constant page |
| `c2cb071a6be154ebdbae16d2ff8a0856f41fe188460e327c9108af1473d83874` | `openff-2.1.0.offxml` |

No-claim: a located number shows faithful transcription, not that the source is right.
