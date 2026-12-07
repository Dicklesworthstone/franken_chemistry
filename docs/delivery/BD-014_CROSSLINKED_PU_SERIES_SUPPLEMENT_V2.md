# Crosslinked-PU series search — Supplement V2 (BD-014; G-DATA-17 (a); OPEN-DATA-11)

Dated 2026-12-05. **Append-only supplement** to the BLAKE3-pinned baseline
[`BD-014_CROSSLINKED_PU_SERIES.md`](BD-014_CROSSLINKED_PU_SERIES.md) (2026-11-30, retained unmodified so
`docs/delivery/G-DATA-17_BRANCH_INPUT.toml` and `planning/tools/check_branch_input.py` stay intact).
Plan §34.1 target: at least 8 crosslinked-PU members varying isocyanate index, polyol Mn, or functionality, each with a
DSC `Tg` **and** a DMA rubbery plateau. No branch choice is made here (D-003 belongs to `BD-123` and `OPEN-OWN-06`), and
no value enters `data/chemdb/` (§34.4, two-key curation; NL-01, NL-05).

## Summary update (baseline + V2)

- **Best neat crosslinked-PU series with *direct raw* DMA rubbery-plateau `E'` rises from 5 → 6 members:**
  `10.3390/polym13081255` (`L1, L2, T1, T2, D1, D2`; CC-BY-4.0), with full-text-verified DSC `Tg`, DMA `Tα`, glassy
  `E'(Tα − 50 °C)`, rubbery plateau `E'(Tα + 50 °C)`, `νe`, THF swelling index, gel content, Shore A ± SD, and rheology
  gelation times ± SD.
- **First pure-organic 8-member crosslinked-PU family with both DSC `Tg` and DMA-derived crosslink density:**
  `10.3390/ijms23147904` (`PMC9319899`; CC-BY-4.0), **10** neat covalent sucrose-crosslinked PU films (`SUPUR 1–5`:
  `PCD-2000`/`PEG-600`/`HDI` + sucrose `10/1`; `SUPUR 6–10`: `PCD-2000`/`PLAD-1000`/`HDI` + sucrose `10/1`; solid
  films used for Tables 1–4, salt-leached scaffolds made separately in §3.2.4). All 10 have DSC `Tg` (Table 3, −55.1 to
  −37.6 °C), toluene swelling `Q`, gel content `G` (74.8–97.7%), Flory–Rehner `νe`, density `ρ` (Table 1), and uniaxial
  tensile `E, ε_R, σ_R` ± SD (Table 2); **8 of 10** (`SUPUR 1–4, 6–9`) tabulate DMA rubbery-plateau `ν_d = E'/(3RT)`
  (Table 4). Reported honestly as **borderline for direct raw `E'`** because Table 4 reports model-derived `ν_d`
  (`IndirectUnderModel`, raw `E'` plotted in Fig. 6/S10) across two 5-member co-diol sub-series (`PEG-600` & `PLAD-1000`)
  at fixed `10/1` sucrose ratio.
- **Borderline 8-member hybrid series:** `10.3390/polym13234256` (`8` crosslinked PU xerogels, `6` with `TEOS = 0` + `2`
  silica-hybrid with `TEOS > 0`; CC-BY-4.0), varying `NCO/OH` (`2, 4, 6`), diisocyanate (`HDI` vs `DDI`), `Rw`, and
  `TEOS/SPU`. All 8 members tabulate **both** `DSC Tg` and `DMA Tα` + `νe` / `Mc`, **but** crosslinking is sol-gel
  siloxane/APTMS (not pure urethane/allophanate), and `νe` is `IndirectUnderModel` (DMA plateau `E'` curves are not
  tabulated directly).
- **Polycarbonate-urethane (PCU) family covered (`OPEN-OWN-10`):** `10.3390/polym13244381` adds **4** crosslinked PCU
  networks (`PCU-1H, 1M, 3H, 3M`; CC-BY-4.0) with both DSC `Tg` and raw DMA rubbery plateau `E'`.
- **Total compliant neat-PU members across distinct series (not independent clusters, §34.8):** `5 + 3 + 2` (baseline)
  `+ 6 + 4` (V2 raw `E'`) = **20** neat raw-`E'` members (`+ 8` pure-organic sucrose-PU `ν_d` members in
  `10.3390/ijms23147904` = **28** pure-organic; `+ 8` siloxane-hybrid in `10.3390/polym13234256` = **36**), with single-series
  max **6** (direct raw `E'`, `< 8` target) and **8** (pure-organic `ν_d` / siloxane-hybrid `νe`, both `IndirectUnderModel`).

## Method

- Screened 90+ Europe PMC open-access CC-BY records (`fullTextXML` table parsing across three rounds) plus OpenAlex CC-BY queries.
- Verified every new DOI's version-of-record `license` via `https://api.crossref.org/works/<doi>`, saving raw JSON bytes
  out of git under `cache/raw/licence-evidence/searches/<doi>.crossref.json` and recording their BLAKE3 digests below.
- Read full `<table-wrap>` HTML/XML tables and footnotes directly for every row marked "full-text XML" below.

## New per-hit table (V2)

| DOI | PMCID | Members | Chemistry & Varied | DSC Tg each | DMA plateau each | Uncertainty | Licence (Crossref) | Tier | Crossref BLAKE3 | Status / Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| 10.3390/polym13081255 | PMC8069015 | 6 (`L1,L2,T1,T2,D1,D2` of 9) | Neat bio-based thermoset PU; polyisocyanate (`LDI`, `Tolonate X FLO 100`, `Desmodur eco N 7300`) & polyol/chain extender | yes (Table 3 fn `a`, −41 to +21 °C) | yes (`E'(Tα+50 °C)` = 1.2–21 MPa; `νe` 160–710 mol/m³, `D1` n.d.) | Shore A ± SD, `t_gel` ± SD | CC-BY-4.0 | T-OPEN | `3c254df805d392acb9b7da8afcbc4a561da480b25de48fc838aeb356e8cb4428` | **New best neat series (6 members)**. Table 4 also gives THF swelling & gel content (75–98%). Full-text XML verified. |
| 10.3390/polym13234256 | PMC8659847 | 8 (6 `TEOS=0` + 2 `TEOS>0`) | Siloxane/APTMS-crosslinked PU xerogels; `NCO/OH` 2/4/6, `HDI`/`DDI`, `Rw` 1/2/8, `TEOS/SPU` | yes (Table 2, −14 to +20 °C) | `νe` & `Mc` tabulated (926–13,234 mol/m³); `E'` curves only | no | CC-BY-4.0 | T-OPEN | `9b4499d79be565a52e4ac3977222c00477a39c43a26e816cded5a225cf5abe98` | **Borderline (8 members, sol-gel siloxane hybrid, not pure urethane)**. `νe` is `IndirectUnderModel`. Full-text XML verified. |
| 10.3390/polym13244381 | PMC8707029 | 4 (`PCU-1H,1M,3H,3M`) | Crosslinked polycarbonate-urethane (`FCD-1/3` + erythritol + `HDI`/`HMDI`) | yes (Table 2 fn `3`, 12–69 °C) | yes (Table 2 fn `6`, `E'` = 0.54–122 MPa) | no | CC-BY-4.0 | T-OPEN | `09a568ed165403e8b10f4a311182a40492b355c7dc01ead07b8f787a4843efdf` | Compliant **4-member PCU series** (relevant to `OPEN-OWN-10` carbonate family). Full-text XML verified. |
| 10.3390/polym16111578 | PMC11175127 | 7 | UV-cured crosslinked PU acrylate coatings (`HEMA-Htri`, `PETA-PCDL`, `IBOA`, `DVE-3`) | no (DSC on monomers only) | yes (Table 2: `E'` plateau 26.6–52.0 MPa, `νe` 2,724–5,429 mol/m³) | simulant retention ± SD | CC-BY-4.0 | T-OPEN | `b89ff4c8df4ffafed6f11bf242bee3109380f16a257a2467f1f892cdd83dfbb8` | Excluded from DSC+DMA count (no cured-film DSC `Tg`). Useful DMA plateau + organic uptake dataset. Full-text XML verified. |
| 10.3390/polym13050795 | PMC7961895 | 3 (`JPU 161,188,217`) | Waterborne jatropha-oil PU dispersion films | yes (Table 6 `Tg*`, −34.7 to −28.6 °C) | no (`E'` at 25 °C only) | swelling/sol/gel/water uptake ± SD | CC-BY-4.0 | T-OPEN | `eb8162662b715658d5bae7ee08abc79dfcee945b569a5c5a9f32397fc519bf60` | Excluded (no rubbery plateau `E'`). Useful `UA-08` toluene swelling + Flory–Huggins `χ12` + water uptake set. Full-text XML verified. |
| 10.3390/ma16031072 | PMC9921888 | 3 | Bio-based thermoplastic shape-memory PU (`MP`) | yes (Table 6 `SS Tg`, `HS Tg`) | no (thermoplastic, `G'` at 25 °C) | tensile ± SD | CC-BY-4.0 | T-OPEN | `d5946934f7a7875aebbf774714063e5c3d8bd3bdcdca6d8bf611cfc8f04b53b6` | Excluded (linear TPU, not crosslinked). Full-text XML verified. |
| 10.3390/polym10050504 | PMC6415404 | 24 made (2 w/ both) | Diels–Alder epoxy-PU co-networks (`EP-PU 1–24`, `PCD`/`PCL` + `HDI` + `DGEBA`) | 3 of 13 in Table 4 (`EP-PU 1,2,6`) | 4 in Table 7 (`EP-PU 2,3,6,13`) | tensile ± SD | CC-BY-4.0 | T-OPEN | `5962169862820b4cf52edc374b8f88895a7334b8c6c2a4ff45f6ec027ceb2151` | Only 2 members (`EP-PU 2, 6`) have both DSC `Tg` and DMA `E'`/`νe` tabulated. Full-text XML + Crossref verified. |
| 10.3390/ijms23147904 | PMC9319899 | 10 made (**8 w/ DSC + DMA `ν_d`**; `SUPUR 1–4, 6–9`) | Neat pure-organic sucrose-crosslinked PU films (`PCD-2000`/`PEG-600`/`HDI` `SUPUR 1–5` & `PCD-2000`/`PLAD-1000`/`HDI` `SUPUR 6–10`, prepolymer/sucrose `10/1` mol ratio; salt-leached scaffolds made separately in §3.2.4) | yes (Table 3: all 10, −55.1 to −37.6 °C) | DMA `ν_d = E'/(3RT)` in Table 4 for **8** (`1.9–3.9 × 10⁻³ mol/cm³`; `E'` curves in Fig. 6/S10, not raw MPa table) | tensile `E, ε_R, σ_R` ± SD (Table 2); `ρ, Q, G%, v_1, ν_e` in toluene for all 10 (Table 1) | CC-BY-4.0 | T-OPEN | `065b5d41a74c35c6effaaf8909e2687cd9b98fd1f576bcd22ca057035e096e80` | **Strongest pure-organic 8-member DMA + 10-member DSC/swelling candidate** (varying co-diol fraction / avg polyol Mn across two 5-member sub-series `PEG-600` & `PLAD-1000` at fixed `10/1` sucrose). Flagged honestly: `ν_d` is `IndirectUnderModel` unless raw `E'` is digitized/obtained from authors. Full-text XML + Crossref verified. |
