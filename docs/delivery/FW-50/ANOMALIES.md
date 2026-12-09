# FW-50.05 Second-Curator Anomalies & Exclusions (`FCHEM-CLM-ANOMALY-OPEN`)

Recorded during independent read-only second-curator verification (`subagent 2b91487a-cdb5-4b33-97a6-8db7e269685f`, `INV-DATA-09` / `§47.3`, `2026-12-09`) prior to emitting and sealing the first four real `CC-BY-4.0` literature packs into `data/chemdb/`.

| Pack ID | Claim / Specimen | Code | Nature of Anomaly | Action Taken |
|---|---|---|---|---|
| `fchem-pcm-ma11101896` (`10.3390/ma11101896`, `PMC6212961`) | `PUF-PCM5.0.cp_apparent` (`obs-text-cp-PUF-PCM5.0`, `specific_heat_capacity_apparent_melting`, `5242 J/kg/K`) | `FCHEM-CLM-ANOMALY-OPEN` | Literal unit typo in `PMC6212961.xml` prose: *"latent heat capacity of PUF-PCM5.0 model is 5242 J·kg⁻¹·K⁻¹"*. Table 2 reports `PUF-PCM5.0` melting enthalpy as `5.2420 ± 0.1266 J/g = 5242 J/kg` (energy/mass, not energy/(mass·K) unless assuming an unstated `ΔT = 1 K` Gaussian/window width). | **Excluded from emitted `data/chemdb/fchem-pcm-ma11101896` (`properties.tsv`)** so no dimensionally defective claim is sealed (`87` verified claims emitted instead of `88` staged). Immutable `FW-50.03` staged file under `docs/delivery/FW-50/staged-packs/fchem-pcm-ma11101896/` is preserved untouched for audit traceability. |
| `fchem-pu-polym13081255` (`10.3390/polym13081255`, `PMC8069015`) | `D1.nu_affine_dma` | `FCHEM-CLM-ANOMALY-OPEN` | Source paper lists rubbery plateau / crosslink density for specimen `D1` as `n.d.` (not determined). | Already omitted in `FW-50.04` staged pack and omitted from emitted `data/chemdb/fchem-pu-polym13081255` (`77` verified claims emitted). |

## Non-Blocking Notes Confirmed by Second Curator

1. **Quarantined Elsevier DOI (`10.1016/j.est.2024.110675`):** Zero data bytes or references inside any emitted `data/chemdb/` pack (including `provenance_ext.bin`, keeping `check-corpus-licenses` check 2 clean).
2. **`PCM.pcm_wt_pct_dsc = 100 %` (`fchem-pcm-ma11101896`):** Tagged `DirectMeasured` (neat PCM reference = 100%), while the 5 composite foam `pcm_mass_fraction_dsc_eq4` rows are tagged `IndirectUnderModel`.
3. **ASCII transliteration in citations/attribution notices:** Diacritics normalized to ASCII (`Sobolciak`, `Minarik`, `Kordovan`, `Hegedus`, `Czifrak`, `Kalman-Szabo`, `Daroczi`, `Keki`) matching `material-tsv-v1` ASCII portability.
4. **Total emitted verified claims across the 4 `T-OPEN` `CC-BY-4.0` packs:** `87 + 75 + 77 + 105 = 344` claims across `121` observations (`obs-text-cp-PUF-PCM5.0` remains referenced by valid `PUF-PCM5.0.cp_sensible = 1620 J/kg/K`).
