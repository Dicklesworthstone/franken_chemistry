# FW-78.01 · Forecastable-Quantity Inventory for the Three Requested Author Datasets

Recorded `2026-12-22`, before any corresponding-author email in `data/chemreg/leads/requests.toml` is sent (all three remain `QUEUED`). Machine-readable source of truth: [`inventory.toml`](inventory.toml). Validator and §56.0 emitter: [`test_inventory.py`](test_inventory.py).

Every quantity below comes strictly from the three sealed BD-561 eligibility reports (`data/chemreg/leads/{palle-2023,serrano-2021,vevere-2025}.v1.toml`) and the drafted requests (`docs/delivery/BD-561/REQUEST_DRAFTS.md`). All prospective model forecasts remain **Estimated, unadmitted**, and never enter the measured corpus (`NL-01`, `NL-05`).

## Summary by Lead

| Lead | DOI / Root Work | Flagship / Scope | Entries | Forecastable Now | `"none"` | Prior Repo Exposure |
|---|---|---|---:|---:|---:|---|
| `palle-2023` | `10.3390/polym15051154` (1 dependence group, 4 NCO/OH films) | J-B (`§34.7` audit fixture; ordinal network series) | 7 | 4 | 3 | `synthetic_fixture_and_article_metadata` (`g_data_99_palle.rs`, `BD-014_CROSSLINKED_PU_SERIES.md`, `.v1.toml`); 0 values in FW-50 packs or lab-notebook; raw data unretrieved |
| `serrano-2021` | `10.3390/polym13142328` (root `thesis:serrano-angel-doctoral-thesis`, 1 dependence group) | J-A (`S01` process/morphology candidate; rigid insulation, NOT cushion validation) | 7 | 6 | 1 | `article_metadata_only` (`.v1.toml`, §34.8, R3X:1507, Crossref metadata); 0 values in FW-50 packs or lab-notebook; raw data unretrieved |
| `vevere-2025` | `10.3390/polym17060729` (1 dependence group, poured & sprayed) | J-A (submodel stress tests ONLY; NEVER cooling-duty validation) | 11 | 5 | 6 | `article_metadata_only` (`.v1.toml`, §34.8, R3X:1508, Crossref metadata); 0 values in FW-50 packs or lab-notebook; raw data unretrieved |
| **Total** | **3 leads (3 dependence groups)** | — | **25** | **15** | **10** | **0/25 in FW-50 packs, 0/25 in `docs/lab-notebook/`, 0/25 raw retrieved** |

## Method-Keyed Quantities and Model Coverage

Per §8.1 (`INV-ID-02`), every `method_key` is `snake_case`, carries no `fchem_` prefix, omits specimen state, and embeds an explicit method axis (`dma`, `solvent_extraction`, `ftir`, `gravimetric`, `astm_d1621`, `sem`, `dsc`, `heat_flux`, `reactivity`, `thermocouple`, `rheometer`, `uniaxial_foam`, `substrate_pull`, `iso8301`).

### 1. `palle-2023` (`doi:10.3390/polym15051154`)

| Entry | Method Key | Unit | Target Class | Primary Model | Null Companions |
|---|---|---|---|---|---|
| `palle-2023/tg-dma-tan-delta` | `tg_dma_tan_delta_peak` | `K` | `IndependentEndpoint` | `annex:fchem-rung-network::tg` | `NULL-0` (`fchem-pu-polym13081255`, `fchem-pu-ijms23147904`); `NULL-1` (Fox) |
| `palle-2023/storage-modulus-dma` | `storage_modulus_dma` | `Pa` | `IndependentEndpoint` | `annex:fchem-rung-network::plateau` | `NULL-0` (`fchem-pu-polym13081255` `Eprime_DMA_Talpha_plus50`); `NULL-1` |
| `palle-2023/loss-modulus-dma` | `loss_modulus_dma` | `Pa` | `IndependentEndpoint` | `none` | `none` |
| `palle-2023/loss-tangent-dma` | `loss_tangent_dma` | `1` | `IndependentEndpoint` | `none` | `none` |
| `palle-2023/sol-fraction` | `sol_fraction_solvent_extraction` | `1` | `IndependentEndpoint` | `annex:fchem-rung-network::recursion` | `NULL-0` (`1 - GC_pct`, `1 - gel_content_toluene_pct`); `NULL-1` (`1 - min(r, 1)`) |
| `palle-2023/crosslink-density-dma` | `crosslink_density_dma_affine` | `mol/m^3` | `IndirectUnderModel` | `annex:fchem-rung-network::recursion` (conditional only; never independent alongside `E'`) | `NULL-0` (`crosslink_density_dma_affine`); `NULL-1` |
| `palle-2023/ftir-spectrum` | `ftir_absorbance_spectrum_ir` | `1` | `IndependentEndpoint` | `none` | `none` |

### 2. `serrano-2021` (`doi:10.3390/polym13142328`, root `thesis:serrano-angel-doctoral-thesis`)

| Entry | Method Key | Unit | Target Class | Primary Model | Null Companions |
|---|---|---|---|---|---|
| `serrano-2021/bulk-density` | `bulk_density_gravimetric` | `kg/m^3` | `IndependentEndpoint` | `NULL-0 lookup` | `NULL-0` (`fchem-pcm-ma11101896`); `NULL-1` (`rho_atm * P/P_atm`) |
| `serrano-2021/compressive-modulus-astm-d1621` | `compressive_modulus_astm_d1621` | `Pa` | `IndependentEndpoint` | `annex:fchem-rung-meso::cellular` | `NULL-0` (`fchem-pcm-ma11101896` `compressive_young_modulus`); `NULL-1` |
| `serrano-2021/compressive-stress-astm-d1621` | `compressive_stress_astm_d1621` | `Pa` | `IndependentEndpoint` | `NULL-0 lookup` | `NULL-0` (`fchem-pcm-ma11101896` `compressive_stress_10pct`); `NULL-1` |
| `serrano-2021/cell-size-sem` | `cell_size_sem_2d` | `m` | `IndirectUnderModel` | `none` | `none` |
| `serrano-2021/dsc-enthalpy` | `latent_heat_fusion_dsc` | `J/kg` | `IndependentEndpoint` | `annex:fchem-rung-meso::pcm_inventory` | `NULL-0` (`fchem-pcm-ma11101896`, `fchem-pcm-polym13121987`); `NULL-1` (`w_pcm * w_core * dH_core`) |
| `serrano-2021/dsc-melting-onset` | `melting_onset_temperature_dsc` | `K` | `IndependentEndpoint` | `docs:FW-73/neighbour.py` | `NULL-0` (`fchem-pcm-ma11101896`, `fchem-pcm-polym13121987`); `NULL-1` (unshifted) |
| `serrano-2021/effective-k` | `effective_thermal_conductivity_heat_flux` | `W/(m*K)` | `IndirectUnderModel` | `annex:fchem-rung-meso::conductivity` | `NULL-0` (`thermal_conductivity_kd2pro`, `thermal_conductivity_tps`); `NULL-1` (Wiener) |

### 3. `vevere-2025` (`doi:10.3390/polym17060729`)

| Entry | Method Key | Unit | Target Class | Primary Model | Null Companions |
|---|---|---|---|---|---|
| `vevere-2025/foaming-start-time` | `foaming_start_time_reactivity` | `s` | `IndependentEndpoint` | `none` | `none` |
| `vevere-2025/foaming-rise-time` | `foaming_rise_time_reactivity` | `s` | `IndependentEndpoint` | `none` | `none` |
| `vevere-2025/max-exotherm-temp` | `max_exotherm_temperature_thermocouple` | `K` | `IndependentEndpoint` | `none` | `none` |
| `vevere-2025/component-a-viscosity` | `component_a_viscosity_rheometer` | `Pa*s` | `IndependentEndpoint` | `none` | `none` |
| `vevere-2025/dsc-enthalpy` | `latent_heat_fusion_dsc` | `J/kg` | `IndependentEndpoint` | `annex:fchem-rung-meso::pcm_inventory` | `NULL-0` (`fchem-pcm-ma11101896`, `fchem-pcm-polym13121987`); `NULL-1` (`w_pcm * dH_pcm`) |
| `vevere-2025/dsc-melting-onset` | `melting_onset_temperature_dsc` | `K` | `IndependentEndpoint` | `docs:FW-73/neighbour.py` | `NULL-0` (`fchem-pcm-ma11101896`, `fchem-pcm-polym13121987`); `NULL-1` (unshifted) |
| `vevere-2025/dma-storage-modulus` | `storage_modulus_dma` | `Pa` | `IndependentEndpoint` | `annex:fchem-rung-meso::cellular` | `NULL-0` (`fchem-pu-polym13081255` scaled by foam relative density); `NULL-1` |
| `vevere-2025/compressive-stress` | `compressive_stress_uniaxial_foam` | `Pa` | `IndependentEndpoint` | `NULL-0 lookup` | `NULL-0` (`fchem-pcm-ma11101896` `compressive_stress_10pct`); `NULL-1` |
| `vevere-2025/tensile-strength` | `tensile_strength_uniaxial_foam` | `Pa` | `IndependentEndpoint` | `none` | `none` |
| `vevere-2025/adhesion-strength` | `adhesion_strength_substrate_pull` | `Pa` | `IndependentEndpoint` | `none` | `none` |
| `vevere-2025/k-iso-8301` | `thermal_conductivity_iso8301` | `W/(m*K)` | `IndependentEndpoint` | `annex:fchem-rung-meso::conductivity` | `NULL-0` (`thermal_conductivity_kd2pro`, `thermal_conductivity_tps`); `NULL-1` (Wiener) |

## Prior Exposure Audit

1. **FW-50 packs (`data/chemdb/*`):** All four sealed packs (`fchem-pcm-ma11101896`, `fchem-pcm-polym13121987`, `fchem-pu-polym13081255`, `fchem-pu-ijms23147904`) contain **zero** observations or claims from `palle-2023`, `serrano-2021`, or `vevere-2025`.
2. **Lab notebook (`docs/lab-notebook/`):** Zero references or measurements from any of the three papers.
3. **`palle-2023` repository exposure:** `crates/fchem-vv/tests/g_data_99_palle.rs` mirrors the four NCO/OH ratios (`0.5, 0.6, 0.7, 0.8`), 10 Hz DMA operator, and `E' = 3 nu_e R T` structure using §34.7 synthetic fixture values (`10 MPa` at `400 K`). `docs/delivery/BD-014_CROSSLINKED_PU_SERIES.md` records a single subagent full-text scan noting `Tg` from `tan delta` and a text-vs-Table-4 discrepancy (without archiving raw sweeps). Every `palle-2023` entry carries `class = "synthetic_fixture_and_article_metadata"` (or `"article_metadata_only"` for FTIR) so `FW-78.02` copies that exposure verbatim into each forecast's `threat` block.
4. **Published open-access pretraining caveat:** All three articles are CC BY 4.0 papers in *Polymers* (2021, 2023, 2025). Published article summary numbers cannot be claimed strictly zero-exposure for LLM-assisted analysis; raw author-held instrument sweeps, replicates, and full mass-basis recipes remain strictly unretrieved (`raw_data_retrieved = false`), and `FW-78.03` labels all seals `"Estimated, sealed-scored (unwitnessed)"` (§27.3).
