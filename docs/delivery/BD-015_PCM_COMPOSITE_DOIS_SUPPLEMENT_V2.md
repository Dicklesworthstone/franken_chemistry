# PCM-composite DOI search — Supplement V2 (BD-015; G-DATA-17 (b); OPEN-DATA-12)

Dated 2026-12-05. **Append-only supplement** to the BLAKE3-pinned baseline
[`BD-015_PCM_COMPOSITE_DOIS.md`](BD-015_PCM_COMPOSITE_DOIS.md) (2026-11-30, retained unmodified so
`docs/delivery/G-DATA-17_BRANCH_INPUT.toml` and `planning/tools/check_branch_input.py` stay intact).
Plan §34.1 target: at least six CC-BY DOIs on paraffin-in-polymer composites, each with DSC and either a contact-cooling
or an effusivity measurement (or `e = sqrt(k * rho * cp)` / `k / sqrt(alpha)` derivable from tabulated values, matching
baseline `10.3390/jcs10010010`). No branch choice is made here, and no value enters `data/chemdb/` (§34.4; NL-01, NL-05).

## Summary update (baseline + V2)

- **Qualifying CC-BY-4.0 DOIs rise from 1/6 → 3/6** (`+ 2` new verified polymer-foam paraffin composites):
  1. `10.3390/jcs10010010` (baseline, TPU + MPCM28D paraffin microcapsules + MWCNT; derivable effusivity).
  2. **`10.3390/polym13121987`** (**NEW**, recycled LLDPE / 30 wt% paraffin wax foam, 4 members `PW1, PW05, P1, P05`):
     DSC heating & cooling with SD (Table 5), density `ρ` (Table 3), and thermal conductivity `λ`, diffusivity `α`, and
     specific heat `c_p` (Table 4) all tabulated. Both derivations of effusivity agree to 4 significant digits (e.g.
     `PW1`: `sqrt(0.066 * 84 * 2920) = 127.2` vs `0.066 / sqrt(0.269e-6) = 127.3 W·s^(1/2)·m^(-2)·K^(-1)`).
  3. **`10.3390/ma11101896`** (**NEW**, crude-glycerol PU composite foams + BASF Micronal DS 5008 X microencapsulated
     paraffin wax, `Tm = 26.2 °C`, 11 formulations incl. 5 PCM loadings): DSC enthalpy ± SD (Table 2), density ± SD and
     thermal conductivity ± SD (Table 3), plus sensible `c_p` for `PUF` (`833 J/(kg·K)`) and `PUF-PCM5.0`
     (`1620 J/(kg·K)`; apparent `5242 J/(kg·K)`) in main text citing Table S1 (`e` derivable directly for `PUF` and
     `PUF-PCM5.0`; other loadings await Table S1 retrieval).
- **Shortfall narrows from 5 → 3 DOIs** (`3/6` verified CC-BY; `2` strong new syntactic-foam borderline leads below).
- **Licence firewall catch (fail-closed):** OpenAlex tagged `10.1016/j.est.2024.110675` as `cc-by`, but Crossref returned
  Elsevier's proprietary TDM licence (`elsevier.com/tdm/userlicense/1.0/`). Placed in `T-QUARANTINE` and **not counted**.

## Method

- Screened 220+ Europe PMC open-access CC-BY `fullTextXML` records across three query rounds (keyword, body+table,
  author-cluster, and OpenAlex citation snowballing) across *Polymers*, *Materials*, *Molecules*, *Energies*,
  *Applied Sciences*, *J. Compos. Sci.*, *Nanomaterials*, *Scientific Reports*, *RSC Advances*, and *Micro*.
  (Round-2/3 non-polymer false positives such as cement/gypsum `10.1617/s11527-024-02556-y`, recycled-Al
  `10.3390/ma18040728`, concrete SSPCM `10.3390/ma16030964`, and Fe/Al/Si-wax `10.3390/nano13192635` were excluded
  after full-text XML table inspection.)
- Verified version-of-record Crossref `license` records (`cache/raw/licence-evidence/searches/<doi>.crossref.json`,
  out of git) with BLAKE3 hashes below. (Also caught and discarded a web-search-hallucinated DOI `10.3390/app8101831`;
  the real DOI for the crude-glycerol PU foam paper is `10.3390/ma11101896`.)

## New DOI table (V2)

| DOI | PMCID | Matrix & PCM | Members | DSC | Contact cooling | Effusivity | Licence (Crossref) | Tier | Counts | Crossref BLAKE3 | Notes |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 10.3390/polym13121987 | PMC8235355 | Recycled LLDPE foam + 30 wt% paraffin wax | 4 (`PW1,PW05,P1,P05`) | yes ± SD (Table 5, heat+cool + Table 6 post-leakage) | no | **yes, derivable** (`ρ, λ, α, c_p` in Tables 3–4; self-consistent) | CC-BY-4.0 | T-OPEN | **yes (2)** | `8facdaaad63dfb9c4335b6a536e15394aed2a6f16c58b9f2cddcc938bc06eb36` | Full-text XML verified. Strongest foam thermal triple with DSC uncertainty. |
| 10.3390/ma11101896 | PMC6212961 | Crude-glycerol PU foam + Micronal DS 5008 X paraffin (`Tm = 26.2 °C`) + EG | 11 (5 w/ PCM) | yes ± SD (Table 2, 2.60–10.38 J/g) | no | **yes, derivable** for `PUF` & `PUF-PCM5.0` (`ρ, k` ± SD Table 3; `c_p` in text / Table S1) | CC-BY-4.0 | T-OPEN | **yes (3)** | `f82452c3df8b583d8a6d2d517150736995052fdab949624a3ec5f8f44835a289` | Directly in J-A `~26 °C` cooling window; full-text XML verified. Confirm Table S1 for remaining 4 PCM loadings before pack seal. |
| 10.3390/polym13111790 | PMC8199081 | Epoxy syntactic foam + MPCM43D paraffin microcapsules + HGM | 15 | yes (Table 2: `cp30`, `Tm1`, `ΔHm1`, `Tg1`, `Tc`, `ΔHc`) | transient inner-T | partial (LFA `α`, `λ`, `ρ` in ternary plots/text, not table) | CC-BY-4.0 | T-OPEN | borderline, no | `83f6ddcc9c2b066ee49643da6ae7404414fbda008b1502b5eb0972e5b981fe30` | Full 15-member DSC + DMTA + LFA study; counts only if authors supply raw LFA/density table. |
| 10.3390/molecules27238520 | PMC9737642 | PP syntactic foam + paraffin microcapsules + HGM | 10 | yes (Table 3, heat+cool) | transient `t_35-80`, `t_80-35` (Table 4) | no (`c_p` measured but omitted from paper) | CC-BY-4.0 | T-OPEN | borderline, no | `ddbeff649d52948a089e8fbd41c8e41318946e38c517f2b0d4c1f775aa3bfe67` | Full DSC + density + tensile/compressive/`K_IC` ± SD; author request could unlock `c_p`/`λ`. |
| 10.3390/ma15155380 | PMC9369899 | Paraffin + hybrid graphene aerogel | 4 | yes (figures) | no | no | CC-BY-4.0 | T-OPEN | no | `ea542631dc47344d78f03202d6ffe32838045284ce3a0a6a4ce1b1c3a7e805b5` | Aerogel matrix (not polymer foam); thermal table absent. |
| 10.3390/micro2030026 | — | Carbon-based hybrid foams + PCM | not read | not read | not read | not read | CC-BY-4.0 | T-OPEN | no (lead) | `390b84e0e909a108656f230e689ea50928f8c0e58aa7dda35f27a2b54e13bca8` | OpenAlex `effusivity` hit; full text not on Europe PMC. |
| 10.1016/j.est.2024.110675 | — | Paraffinic/biobased MPCM + rGO | not read | not read | not read | not read | Elsevier TDM (NOT CC-BY) | T-QUARANTINE | **no** | `f3cce02671077efbd476c00c025d302b4994c2b2768c326c536255ba2305039c` | OpenAlex mis-tagged `cc-by`; Crossref license check rejected fail-closed. |
| 10.3390/polym14194058 | PMC9573468 | EPDM rubber foam + Rubitherm RT70HC paraffin (20/40/60 wt%) | 13 (9 w/ PCM; 6 DSC) | yes (Table 7, heat1+cool+heat2) | no | no (no `k`/`α`/`c_p` table) | CC-BY-4.0 | T-OPEN | no | `3c4b2b378e9dfada2008d066e39adcc34f9e36d1aed373f790ab6ef8e396b241` | High-value M2 `J-A-03` foam-mechanics asset: open/closed porosity `OP/CP ± SD`, `ρ ± SD`, tensile/compressive `E* ± SD`, Shore A ± SD at 25 & 90 °C. |
| 10.3390/ma11020195 | PMC5848892 | Epoxy + paraffin (5–40 wt%) + Cu (10–30 wt%) | 7 (Table 5) + 9 PB | yes ± 2% (Table 5) | no | no (no `k`/`α`/`c_p` table) | CC-BY-4.0 | T-OPEN | no | `af6f7c4adcc9283fdeb626715a1c9e4291dd5c69a4e15c1bdcb3b2ef749f9336` | Full-text XML + Crossref verified; lacks `k`/effusivity. |
