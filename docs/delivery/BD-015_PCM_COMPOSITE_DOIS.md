# PCM-composite DOI search (BD-015; G-DATA-17 (b); OPEN-DATA-12)

Dated 2026-11-30. Plan §34.1 target: at least six CC-BY DOIs on paraffin-in-polymer composites, each with DSC and
either a contact-cooling or an effusivity measurement. Only CC-BY counts toward the six. Counting rule (§34.8): open
articles are not raw datasets, and formulations in one article are not independent sources.

## Result

**Shortfall: 1 of 6.** One CC-BY article meets every condition, with effusivity *derivable* rather than measured:
J. Compos. Sci. 10, 10 (TPU with microencapsulated paraffin, DSC plus LFA diffusivity, MDSC c_p and density). Two
more are borderline and not counted: their PCM sits in or on a nonwoven rather than a continuous polymer matrix, and
their contact measurements are a transient skin-model heat flux and a two-fabric Qmax without instrument or
uncertainty.

Per OPEN-DATA-12's default: F-E2 is unscored, and the thermal half of G-WEDGE-01 rests on synthetic oracles and the
seed-v1 anchors. With zero qualifying DOIs and no lab, the freeze branch would apply (G-DATA-17 "On fail"; D-003);
that decision belongs to the branch owner, not to this report.

## Method and effort

- Run by a research subagent of the lead session on 2026-11-30 (about 20 minutes against a 1–2-day budget; §34.1,
  OPEN-DATA-12's cheapest step). No compute.
- **This search used under 5 % of its budget, so the shortfall is a floor, not a census.** A fuller pass (textile
  journals' Qmax literature, C-Therm application notes with DOIs, citation chasing from J. Compos. Sci. 10, 10) could
  raise the count.
- The lead re-fetched each hit's Crossref record and confirmed its title and `license` field. The BLAKE3 values are
  of those bytes, kept out of git under `cache/raw/licence-evidence/searches/`. The measurement columns come from the
  subagent's full-text reading (single reading).

| # | Query | Where |
|---|---|---|
| 1 | (paraffin\|microencapsulated phase change\|MPCM\|microPCM) AND (polyurethane\|silicone\|PDMS\|EPDM\|polyethylene\|foam\|elastomer\|rubber) AND DSC AND (Qmax\|cool feeling\|cool touch\|thermal effusivity\|thermal manikin\|contact cooling\|skin contact) AND LICENSE cc by/cc0 | Europe PMC REST |
| 2 | microencapsulated paraffin polyurethane foam OR silicone composite Qmax cool touch contact cooling DSC open access | web search |
| 3 | "Qmax" phase change microcapsules paraffin coating polyurethane fabric "cool feeling" DSC (Polymers, Materials, Scientific Reports, ACS Omega) | web search (extended) |
| 4 | (phase change material\|PCM\|paraffin) AND (effusivity\|Qmax\|cool touch\|contact cooling\|thermal manikin\|sweating guarded hot plate\|skin model) AND (polymer\|polyurethane\|silicone\|foam\|composite) AND (DSC\|latent heat) AND OPEN_ACCESS:y | Europe PMC REST |
| 5 | "thermal effusivity" paraffin phase change material polymer composite measured C-Therm OR "transient plane source" DSC latent heat open access | web search; Crossref lookup |
| 6 | TITLE_ABS (paraffin\|microencapsulated phase change\|phase change microcapsules\|octadecane) AND (polyurethane\|silicone\|PDMS\|EPDM\|SEBS\|olefin block copolymer\|rubber\|elastomer) AND thermal conductivity AND (specific heat\|heat capacity) AND OPEN_ACCESS:y | Europe PMC REST |
| 7 | (paraffin OR "phase change") AND (polyurethane OR silicone OR elastomer OR foam OR polymer) AND (DSC OR "latent heat") AND ("thermal conductivity" OR effusivity OR Qmax OR "contact cooling") | Zenodo API |

No hard-reject source surfaced.

## DOI table (BD-015.02)

Tier is the one `data/chemreg/licence-map.toml` gives the SPDX id (`CC-BY-4.0` → T-OPEN); an id the map does not
carry is T-QUARANTINE (fail closed, §33.2). Article tables are numerical facts, not raw datasets.

| DOI | Matrix | Members | DSC | Contact cooling | Effusivity | Licence (SPDX, from Crossref) | Tier | Counts | Evidence BLAKE3 (Crossref record) | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| 10.3390/jcs10010010 | TPU + MPCM28D (paraffin core) + MWCNT | not confirmed (tables did not render) | yes | no | derivable (α·ρ·c_p) | CC-BY-4.0 | T-OPEN | **yes (1)** | `d3f4429ddffd4e2402ae2140dd7d23b0797db2cb57d68321b9c41ca4c023da26` | No uncertainties except constituent densities |
| 10.3390/ma15062307 | PES/BICO nonwoven with MPCM layers | 6 (3 with PCM) | yes | transient skin-model heat flux | no | CC-BY-4.0 | T-OPEN | borderline, no | `0230a88468e918a3a74d3e20a6f23c6b17bbe10d1f3371bfbced007a4f589314` | Paraffin core not stated in text; not a continuous matrix |
| 10.3390/polym16233291 | MF capsules (n-octadecane) on PP nonwoven | 6 | yes (capsules) | Qmax, 2 fabrics | no | CC-BY-4.0 | T-OPEN | borderline, no | `87bb481a7f392adf1a9d713a5f4cc19f96cd3c1c524fa5b45598b86a71bd1ade` | No instrument, standard or uncertainty for Qmax |
| 10.3390/polym16030362 | POE/paraffin/Al2O3/GNP | 7 | melting only | no | not derivable from published numbers | CC-BY-4.0 | T-OPEN | no | `51854785b2d06ee06fd67a7bf41e42a977ba580f1a78da736f3a4e83355f2865` | k partly in figures only |
| 10.3390/ma17040888 | rigid PU foam + paraffin microcapsules | 7 | 2 samples | no | no | CC-BY-4.0 | T-OPEN | no | `369aa79f480c1934393dae9ee6c55ce0393e25c254f12cee73b3f78fec0a9403` | Rigid foam |
| 10.3390/ma13153285 | SEBS + hexadecane | 9 | yes | no | no | CC-BY-4.0 | T-OPEN | no | `5729effd2a64b5e09be73a4e4a85ad3909e08121bb8c3c6afb5d2b0e137d867b` | Form-stable PCM |
| 10.3390/ma18235317 | viscose (bio-based PCM) | 18 | yes | steady manikin only | no | CC-BY-4.0 | T-OPEN | no | `07f8b313e962d2cfebfa5e780a5c2679dbc26108bae59b34bd77746c043554c3` | Not paraffin |
| 10.1016/j.energy.2025.139857 | rigid PU foam + ethyl palmitate | not read | not read | not read | not read | CC-BY-NC-ND-4.0 | T-QUARANTINE | no | `cacc3dc1bde31f2a6980127a2e110fbb9fbbf044987330f3700b2395a4629669` | Not paraffin; CC-BY-NC-ND-4.0 on the version of record is not in the licence map, so T-QUARANTINE (fail closed) |
| 10.15587/1729-4061.2023.273437 | HDPE + paraffin | not read | yes (abstract) | no (storage unit) | not read | CC-BY-4.0 | T-OPEN | no | `5f3e5408419b1ce4153ef753af105012233c5507c7ac2c8d50a5145986f46b2d` | Full text not read |
| 10.3390/polym11101616 | multilayer fabric with microPCM | not read | yes (abstract) | not confirmed | not confirmed | CC-BY-4.0 | T-OPEN | no | `bdc5d05ba4282ac6d3fff6847372d15efb900e2f0f6c9d6de8c37aef46e301c6` | Abstract only |
