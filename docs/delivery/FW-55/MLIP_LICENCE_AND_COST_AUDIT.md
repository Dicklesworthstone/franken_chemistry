# MLIP Licence, Reactive-Coverage & CPU-Cost Audit (`FW-55.01`)

- **Bead:** `FW-55.01` (`fc-fw-55-mlip-nanoreactor-scout-dlmy7.1`, parent `FW-55`, owning plan `§18.3` / `§33` / `ADR-125`)
- **Date:** 2026-12-07 UTC (`git rev 873b852aecaa9ffc0681062273282cce7cf90062`)
- **Epistemic Status:** `DESIGN` / `FACT` (audit of verbatim upstream licence texts fetched into gitignored `cache/upstream/mlip/licenses/`; all downstream MLIP energies/forces are strictly `Estimated`, never admitted to `data/chemdb/`).
- **Hard Gates Applied:**
  1. `KILL-DATA-05` / `§33.2` / `registries/licences.toml`: NC, ND, GPL/LGPL, AGPL, ASL (Academic Software Licence), missing/unlisted (`null`), or proprietary weights are **hard-rejected** (`FCHEM-RUNG-LICENCE`).
  2. **Conservative forces (`F = -∇E`):** Mandatory so NVE molecular dynamics, geometry optimization, and CI-NEB path integrals conserve energy (non-conservative direct-force heads are rejected).
  3. **Out-of-git storage rule:** Model weight binaries (`> 5 MB`) MUST NEVER be committed to git; they live under gitignored `cache/upstream/mlip/` pinned by URL + SHA-256 + BLAKE3.
  4. **Two-curator rule (`§47.3`, `INV-DATA-09`):** Single-curator draft `RightsRecord`s remain `T-QUARANTINE` until independent second-curator verification.

---

## 1. Candidate Screening Matrix (11 Models Evaluated)

| # | Model / Checkpoint | Code Licence (verbatim) | Weights Licence (verbatim) | Training Dataset / Reference | Reactive / TS Bond-Breaking Coverage | Conservative `F = -∇E`? | Elements | Params (approx.) | Architecture Complexity | Est. CPU ms/step (8 cores, N=50 / N=100) | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | **`isayevlab/aimnet2-rxn`** (`ensemble_0..3.safetensors`) | **MIT** (`AIMNet2` `b3:3c172b00…`, `aimnetcentral` `b3:840de9de…`) | **MIT** (`README.md` `b3:2217252d…`) | 4,685,165 geom (AIMNet2 base + RGD-1) at ωB97M-V/def2-TZVPP (`VV10` baked in; see §3 caveat) | **High** (closed-shell organic reactions, TS, IRC, `~2 kcal/mol` barrier RMSD) | **Yes** (`-dE/dR` autograd) | **4** (`H, C, N, O`) | **~2.2 M** (`8.83 MB` f32 safetensors per member) | **Low** (scalar/vector AEV `rc=5.0 Å` + 3 GELU MLP blocks + `SRCoulomb`; **no** SO(3) Clebsch–Gordan) | **~3–8 ms / ~8–18 ms** (pure-Rust SIMD f32) | **SELECTED PRIMARY (T-OPEN draft, closed-shell HCNO)** |
| 2 | **`isayevlab/aimnet2-2025`** (`ensemble_0..3.safetensors`) | **MIT** (`b3:3c172b00…`) | **MIT** (HF YAML + README `license: mit`) | AIMNet2 intermolecular/organic set at B97-3c + external D3BJ | Low–Medium (equilibrium, clusters, solvation, distorted conformers; not TS-focused) | **Yes** (`-dE/dR`) | **14** (`H, B, C, N, O, F, Si, P, S, Cl, As, Se, Br, I`) | **~2.2 M** (`8.83 MB` f32 safetensors) | **Low** (same AIMNet2 AEV+MLP; requires external D3BJ analytical formula) | **~3–8 ms / ~8–18 ms** | **SECONDARY COMPANION (14-element equilibrium/coating/PCM)** |
| 3 | **`isayevlab/aimnet2-nse`** | **MIT** (`isayevlab` HF catalog) | **MIT** (verify per-file README before download) | Open-shell / spin-equilibrated organic & radical DFT | **High for radicals** (open-shell spin channels) | **Yes** (`-dE/dR`) | Organic + heteroatoms (check `config.json`) | ~2.2–3 M | Low–Medium (AIMNet2 + spin-charge equilibration) | ~4–10 ms / ~10–22 ms | **CANDIDATE FOLLOW-UP (open-shell radical nanoreactor)** |
| 4 | **`MACE-MP-0`** (`ACEsuit/mace-foundations`, `L0`/`L1`) | **MIT** (`b3:3d8c24d7…`) | **MIT** (`b3:8b7ef6ba…`) | MPtrj (`CC-BY-4.0`, Materials Project PBE+U) | Low for organic TS (inorganic bulk relaxation trajectories) | **Yes** (`-dE/dR`) | **89** (H–Pu) | `32.6–44.4 MB` PyTorch `.model` (pickle) | High (SO(3) equivariant `e3nn` Clebsch–Gordan symmetric tensor contractions) | ~60–180 ms / ~150–450 ms | **Backup (inorganic only; pickle `.model`, heavy CPU)** |
| 5 | **`Orb-v3-conservative-omol`** (`orbital-materials/orb-models`) | **Apache-2.0** (`b3:9b13a92b…`) | **Apache-2.0** (`b3:9b13a92b…`) | OMol25 (`CC-BY-4.0`, ωB97M-V/def2-TZVPD) | **High** (broad organic, reactivity, ions, metals in OMol25) | **Yes** (`conservative` variant; note `direct` variants rejected!) | 83+ (OMol25 coverage) | **~25.5 M** (`~100+ MB`) | High (deep GNS + attention/smoothing layers) | ~120–350 ms / ~300–900 ms | **Backup (T-OPEN, too heavy for fast pure-Rust CPU scout)** |
| 6 | **`Orb-v2` / `Orb-v3-direct`** | **Apache-2.0** (`b3:9b13a92b…`) | **Apache-2.0** | MPTraj / OMat24 / OMol25 | Medium–High | **NO** (direct non-conservative force head!) | 83+ | ~25 M | High | ~50–150 ms | **REJECTED (`FCHEM-RUNG-CONSERVATIVE-REQUIRED`: non-conservative forces break NVE MD & NEB)** |
| 7 | **`SevenNet-0`** (`MDIL-SNU/SevenNet`) | **MIT** (`b3:d56f6caa…`) | **MIT** (`b3:d56f6caa…`) | MPtrj (`CC-BY-4.0`) | Low for organic TS (inorganic crystal relaxations) | **Yes** (`-dE/dR`) | 89 | ~0.84–1.2 M | High (NequIP SO(3) equivariant tensor products) | ~40–120 ms / ~100–300 ms | **Backup (inorganic equilibrium only)** |
| 8 | **`MatterSim`** (`microsoft/mattersim`) | **MIT** (`LICENSE.txt` `b3:8cfc995d…`) | **MIT** (`b3:8cfc995d…`) | Proprietary MSFT DFT trajectories (trained weights MIT) | Low for organic TS (inorganic crystals across T/P) | **Yes** (`-dE/dR`) | 89 | ~1–4.5 M (M3GNet/Graphormer) | Medium–High (3-body spherical harmonics / M3GNet) | ~35–100 ms / ~90–250 ms | **Deferred (inorganic crystal focus; unverified raw DFT corpus openness)** |
| 9 | **`CHGNet`** (`CederGroupHub/chgnet`) | **BSD-3-Clause-LBNL** (`b3:868bb5a3…` — enhancement grant-back rider!) | **BSD-3-Clause-LBNL** | MPtrj (`CC-BY-4.0`) | Low (inorganic bulk/battery oxides + magmom) | **Yes** (`-dE/dR`) | 89 | ~0.41 M | Medium (3-body angle message passing) | ~20–60 ms / ~50–140 ms | **QUARANTINED (`FCHEM-RUNG-LICENCE`: non-standard LBNL grant-back rider absent from `registries/licences.toml`)** |
| 10 | **`FAIRChem UMA / OMol25`** (`facebookresearch/fairchem`) | **MIT** (GitHub API reports `NOASSERTION` at repo root) | **FAIR Chemistry License v1** (gated HF registration + AUP) | OMol25 dataset is `CC-BY-4.0` | **High** | Mixed (`conservative` vs `direct`) | 83+ | 150M+ (MoE) | Very high (eSEN/equiformer + MoE) | >500 ms (GPU-oriented) | **REJECTED (`FCHEM-RUNG-LICENCE`: custom gated AUP weight licence not on §33.2 `T-OPEN` allow-list)** |
| 11 | **`ANI-1xnr`** (`atomistic-ml/ani-1xnr`) | **NONE (`HTTP 404` / GitHub API `license: null`)** | **NONE (`null` — all rights reserved by default!)** | Dataset on ColabFit/HF `CC-BY-4.0`; paper `CC-BY-4.0` | **High** (condensed-phase nanoreactor CHNO) | **Yes** (`-dE/dR`) | 4 (`C, H, N, O`) | ~0.4 M per member | Low (Behler–Parrinello AEV + small MLP) | ~1–3 ms / ~3–8 ms | **REJECTED (`FCHEM-RUNG-LICENCE`: missing LICENSE file -> fail-closed `T-QUARANTINE`)** |
| 12 | **`MACE-OFF23`** (`ACEsuit/mace-off`) | **MIT** (`mace` core) | **Academic Software Licence (ASL)** (`b3:d465bc8e…`, non-commercial academic only!) | SPICE / organic molecules | Low–Medium (equilibrium organic) | **Yes** (`-dE/dR`) | 10 (`H, C, N, O, F, P, S, Cl, Br, I`) | Small/Med/Large | High (SO(3) equivariant) | ~50–200 ms | **HARD-REJECTED (`KILL-DATA-05` / `FCHEM-RUNG-LICENCE`: ASL explicitly barred!)** |

*(12 rows including the `Orb-v3` direct vs conservative split; verbatim licence captures stored out-of-git under `cache/upstream/mlip/licenses/`.)*

---

## 2. Verbatim Licence File Evidence (Out-of-Git `cache/upstream/mlip/licenses/`)

| Upstream File | HTTP | Observed Licence | BLAKE3 |
|---|---|---|---|
| `isayevlab/AIMNet2/main/LICENSE` | 200 | `MIT` (Copyright 2024 Isayev Lab @ CMU) | `b3:3c172b005193cbabff98a244aecc01996c9dae3fbfa19084ad73c756d0c34568` |
| `isayevlab/aimnetcentral/main/LICENSE` | 200 | `MIT` (Copyright 2024 Roman Zubatyuk) | `b3:840de9defbb6cbd9e8d2c4d68a080ce715318f3d1dfd5749de50dd2b49edf96e` |
| `ACEsuit/mace/main/LICENSE.md` | 200 | `MIT` (Copyright 2022 ACEsuit/mace) | `b3:3d8c24d704a57b4a5e545e4061a87161a28f900dd0bd457e900cc492f72116b3` |
| `ACEsuit/mace-foundations/main/LICENSE` | 200 | `MIT` (Copyright 2024 MACE-MP) | `b3:8b7ef6ba4a9c5bfb249026c7c9b01d495089d82af968309fd56d60a7c8ff8160` |
| `orbital-materials/orb-models/main/LICENSE` | 200 | `Apache-2.0` | `b3:9b13a92b04b89fc6db2f19270ba6be66492cfdaab6ab91c8c410d51ba47abb98` |
| `MDIL-SNU/SevenNet/main/LICENSE` | 200 | `MIT` (Copyright 2024 Yutack Park) | `b3:d56f6caa8720ed308dadb2e2b69a7eb45efe94411df33f6c20368f89e72a99cf` |
| `microsoft/mattersim/main/LICENSE.txt` | 200 | `MIT` | `b3:8cfc995d47921ff2e5e233c919c3af63608fe698f768d5b128783416f8159b42` |
| `CederGroupHub/chgnet/main/LICENSE` | 200 | `BSD-3-Clause-LBNL` (enhancement grant-back rider) | `b3:868bb5a32615188fd19056bae49fd0232b1c62ede3ea0735bfe2702e2968e984` |
| `ACEsuit/mace-off/main/LICENSE.md` | 200 | `Academic Software Licence ("ASL")` — **BARRED** | `b3:d465bc8eedb0724b676f9a888f0fb280f5191bc05b0d723b4a9c13566da15586` |
| `atomistic-ml/ani-1xnr/main/LICENSE` | 404 | `null` (confirmed via GitHub API) — **BARRED** | *(absent)* |

---

## 3. Selected Primary Candidate & Exact Out-of-Git Pin

- **Winner:** **`isayevlab/aimnet2-rxn`**, `ensemble_0.safetensors` (with `ensemble_1..3.safetensors` optional for 4-member epistemic disagreement).
- **URL:** `https://huggingface.co/isayevlab/aimnet2-rxn/resolve/main/ensemble_0.safetensors`
- **Local gitignored path:** `cache/upstream/mlip/aimnet2-rxn/ensemble_0.safetensors`
- **Size:** `8,826,784` bytes (`8.42 MiB`) — **pure `.safetensors` format** (zero Python pickle deserialization risk!).
- **SHA-256 (verified vs HuggingFace Git LFS OID):** `2e8d185d0cb426d270bf004c0c46662e0f1a5b6fb0573d5c7801b564f91f5d86`
- **BLAKE3:** `b3:a3d4db4e787f73d65067be0776692022601e1808af6d509f11cbc52cf694480b`
- **Companion metadata pins (gitignored):**
  - `config.json`: `b3:736875fde6b0ac12c61d6fcba974371c539bf9da810d9fcb5946a15375e52ac8` (`1,916 B`)
  - `README.md`: `b3:2217252dc35c9d92f787964e9b9b75601356bb4997bf50d23a41b9d1ef94dcca` (`9,511 B`)
- **Why `aimnet2-rxn` wins for `FW-55.02..05`:**
  1. Verbatim **MIT** code & weights (`registries/licences.toml` allow-listed).
  2. Trained explicitly on **4.69M bond-breaking/forming reaction, TS, and IRC geometries** at `ωB97M-V/def2-TZVPP` with VV10 dispersion baked in (`needs_dispersion: false`, `d3_params: null`).
  3. **Conservative analytical forces (`F = -∇E`)** derivable in pure `#![forbid(unsafe_code)]` Rust via explicit reverse-mode backpropagation through AEV (`rc_s = 5.0 Å`, `nshifts_s = 16`), 3 GELU MLP message-passing blocks (`[512,380]`, `[512,380]`, `[512,380,380]`, `aim_size = 256`), and `SRCoulomb` (`rc = 4.599999904632568 Å`, `exp` envelope) — **zero** `e3nn` Clebsch–Gordan SO(3) complexity!
  4. Native zero-pickle `.safetensors` (`8.42 MiB`) instead of untrusted PyTorch pickle `.model` archives.

### Mandatory Technical & Provenance Caveats (Fail-Closed in `FW-55.02`)
1. **Element & electronic scope:** `Z ∈ {1, 6, 7, 8}` (`H, C, N, O`), net charge `0` (zwitterions permitted), **closed-shell only**. Any unsupported element (`Z ∉ {1,6,7,8}`), nonzero net charge, or open-shell radical MUST refuse with `FCHEM-CLM-OUT-OF-REGIME` (note `afv.weight` rows outside `[1,6,7,8]` are also NaN-padded inside the safetensors file).
2. **Relative energy scale:** `aimnet2-rxn` outputs a **learned per-element shifted energy scale (eV)** valid ONLY for relative energy differences (`ΔE`, `ΔE‡`, IRC profiles) between geometries sharing the exact same composition — never mix single-point energies with `aimnet2-2025` or `aimnet2-wb97m-d3`.
3. **Training-data provenance review before promoting beyond draft:** `aimnet2-rxn` recomputed 4.69M geometries at ωB97M-V/def2-TZVPP (ChemRxiv `10.26434/chemrxiv-2025-hpdmg`). Confirm upstream DFT labelling code terms (and dataset redistribute terms) during the independent second-curator sign-off; until signed off, the staged `RightsRecord` ([fchem-mlip-aimnet2-rxn.draft.toml](staged-rights/fchem-mlip-aimnet2-rxn.draft.toml)) remains `T-QUARANTINE` (`off-graph-probe:r005-mlip-scout` prototype only). Note: if upstream training data used ORCA or Q-Chem and the owner interprets §18.1 as extending to distilled external MIT weights, invoke **Fallback Path B** immediately with zero code loss!

---

## 4. Clean-Room Fallback Path B (Zero Third-Party Weight Taint)

If the second curator rejects external distilled weights (`FCHEM-RUNG-LICENCE`) or a user invokes elements/open-shell radicals outside `aimnet2-rxn`'s domain (`H, C, N, O` closed-shell):

1. **Path B1 — Direct small-box AIMD nanoreactor (`10–24` atoms):** Run high-temperature spherical-piston velocity-Verlet Born–Oppenheimer MD directly on **`probes/r004-abinitio/` (`FW-54.06`/`FW-54.07`)** pure-Rust `RKS/UKS PBE/STO-3G` (or `3-21G`) analytical gradients (`F = -∇E`). 100% clean-room `T-OPEN`, handles open-shell radicals and arbitrary elements natively, zero external weights.
2. **Path B2 — Compact pure-Rust self-trained conservative surrogate:** Reuse the exact `FW-55.02` pure-Rust AEV + GELU MLP conservative-force kernel, trained strictly on `r004-abinitio` self-generated PBE/STO-3G energies and analytical gradients (optionally supplemented with `CC-BY-4.0` PySCF-generated reference frames). 100% clean-room `T-OPEN`, zero third-party licence taint, same `.safetensors` weight layout.
3. **Every candidate reaction discovered by `r005-mlip-scout`** (whether via `aimnet2-rxn` or Path B2) is only a *proposal* (`Estimated`): barrier heights and transition states must be re-optimized with pure-Rust DFT CI-NEB (`FW-54.08`) before compiling RRHO/TST channels (`FW-54.09`).
