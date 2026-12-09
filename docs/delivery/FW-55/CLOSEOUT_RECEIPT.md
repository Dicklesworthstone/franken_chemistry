# FW-55 Close-out Receipt — Licence-Clean Universal MLIP Inference, High-T Nanoreactor & DFT Epistemic Sandwich (`probes/r005-mlip-scout`)

- **Bead:** `FW-55.06` (`fc-fw-55-mlip-nanoreactor-scout-dlmy7.6`, P1) — closes out epic `FW-55` (`fc-fw-55-mlip-nanoreactor-scout-dlmy7`, `track:barbell-4w`, `ADR-125`).
- **Epistemic status:** Strictly **`Estimated`** (`admitted: false`, `grants: []`, `writes_to_chemdb: false`, `provenance: "off-graph-probe:r005-mlip-scout:aimnet2-rxn"`). Zero `Validated` claims; `NL-07` enforced end-to-end; zero writes into `data/chemdb/` (`NL-01` / `NL-05`); `probes` remains excluded from root `Cargo.toml` until `G-RUNG-12` admission.
- **Safety & toolchain:** `#![forbid(unsafe_code)]`, zero `unsafe` blocks, zero C/C++/Fortran/Python FFI (`NONGOAL-04`), zero Python pickle loading (native `.safetensors` parser), pinned `nightly-2026-08-31` (`edition = "2024"`), single `asupersync 0.7.0`, zero duplicate `fs-*`/`fsci-*`/`fchem-*` crates (`258` locked packages in `probes/r005-mlip-scout/Cargo.lock`).
- **Out-of-git weights check:** `git ls-files '*.safetensors' '*.pt' '*.bin' 'cache/' 'evidence/' 'quarantine/'` returns **0 files**. Weights live strictly under gitignored `cache/upstream/mlip/aimnet2-rxn/`.

---

## 1. Sibling Closure Ledger (`FW-55.01..05`)

All 5 implementation, licence-audit, and benchmark sibling beads of `FW-55` are closed with verified receipts and §56.0 `docs/delivery/FW-55/log.jsonl` rows:

| Bead | Scope | Stage (`log.jsonl`) | Outcome | Key Quantitative Proof |
|---|---|---|---|---|
| `FW-55.01` | Licence, corpus provenance & CPU-cost audit (12 candidate entries) | `fw55/mlip-audit/verify` | PASS | Selected `isayevlab/aimnet2-rxn` (**MIT** code + weights); barred `MACE-OFF23` (ASL), `ANI-1xnr` (missing license), `FAIRChem UMA` (AUP), `CHGNet` (LBNL rider), `Orb-v3-direct` (non-conservative) |
| `FW-55.02` | Pure-Rust conservative `F = -∇E` AIMNet2 inference kernel | `fw55/mlip-kernel/verify` | PASS | 18 open snapshots: `max|ΔE/atom| = 4.44e-15 eV`, `max|ΔF| = 3.34e-13 eV/Å`, `max|Δq| = 5.55e-16 e`, Newton-3 `5.69e-15`, FD `3.32e-8`, PBC DSF `5.92e-16`, `SE(3)` `2.67e-15`, perm `1.42e-14`, peak RSS `80.6 MiB` (`82,584 KiB`) |
| `FW-55.03` | High-T spherical-piston nanoreactor & well-tempered CN metadynamics | `fw55/nanoreactor/test` (+ `fw55/post-audit/reverify`) | PASS | 2,000-step `2 CH2O + 2 H2O` (14 atoms, `2400 K`), 201 inventory-checked frames, bitwise deterministic replay (`b3:0a611d11…`), cold/overlap/argon planted negatives clean; post-audit regression `3/3 PASS` (`156.92 s`) |
| `FW-55.04` | MLIP-to-DFT epistemic sandwich & `FCHEM-RUNG-MLIP-OOD` gate (`NL-07`) | `fw55/mlip-dft-sandwich/run` | PASS | **`12.41×` DFT search speedup** on `HCN` (`22` MLIP-seeded DFT P-RFO evals vs `273` blind DFT, `|ΔE_ts| = 3.18e-8 Ha`); planted `+1.5 eV/Å` faults exact (`Δ(rmse²) = 0.750000`, `H2O` atom `1 (H)` attribution `1.9488 eV/Å`); `OH` routed `UksDoublet`; 17-atom deferred `FCHEM-RUNG-BUDGET` |
| `FW-55.05` | End-to-end unscripted *de novo* soup benchmark (Miller–Urey, Formose, J-B Urethane) | `fw55/denovo-benchmark/run` (+ `fw55/denovo-deep-quench/run`) | PASS | `14` raw reaction events, **`9` emergent species** (`CH3NO`, 2× `CH4O2` isomers, `CH2NO`, `CH3O`, `O`, `CH3`, `CH2NO2`, `H`), `7/7` even-electron within `|ΔΔE| <= 25 kJ/mol` post-quench, `9/9` DFT-screened honestly refused `FCHEM-RUNG-MLIP-OOD` (`100%` OOD rate, `0` leaks, `status = CAMPAIGN_REQUIRED`), `1,173.55 s <= 2,400 s` (pre-quench `553.42 s`) |

---

## 2. Licence Clearance & Out-of-Git Weights Pin (`FW-55.01`)

- **Model:** `isayevlab/aimnet2-rxn`, `ensemble_0.safetensors` (`8,826,784` bytes / `8.42 MiB`, zero-pickle `.safetensors`).
- **Upstream URL:** `https://huggingface.co/isayevlab/aimnet2-rxn/resolve/main/ensemble_0.safetensors`
- **Local gitignored path:** `cache/upstream/mlip/aimnet2-rxn/ensemble_0.safetensors`
- **SHA-256 (matched HuggingFace Git LFS OID):** `2e8d185d0cb426d270bf004c0c46662e0f1a5b6fb0573d5c7801b564f91f5d86`
- **BLAKE3:** `b3:a3d4db4e787f73d65067be0776692022601e1808af6d509f11cbc52cf694480b`
- **Licence:** Verbatim **MIT** code (`b3:3c172b00…`, `b3:840de9de…`) and **MIT** weights (`b3:2217252d…`).
- **Staged `RightsRecord` (`§47.3` / `INV-DATA-09` two-curator rule):** `docs/delivery/FW-55/staged-rights/fchem-mlip-aimnet2-rxn.draft.toml` (`b3:7b43f0d7…`) — remains explicitly **`T-QUARANTINE` (single-curator draft)** until an independent second curator verifies upstream training-corpus DFT labelling terms (`ωB97M-V/def2-TZVPP`, 4.69M geometries, ChemRxiv `10.26434/chemrxiv-2025-hpdmg`). Clean-room Fallback Path B (direct `r004-abinitio` AIMD or self-trained AEV+MLP surrogate) is documented in `MLIP_LICENCE_AND_COST_AUDIT.md` §4 with zero code loss.
- **Domain scope (fail-closed):** `Z ∈ {1, 6, 7, 8}` (`H, C, N, O`), net charge `0`, closed-shell only. Unsupported elements, net charge, or odd-electron radicals refuse via `FCHEM-CLM-OUT-OF-REGIME` / `FCHEM-RUNG-MLIP-OOD`.

---

## 3. Pure-Rust CPU Throughput, Conservation & Speedup Metrics

### 3a. Forward + Analytic Force (`F = -∇E`) Throughput (`mlip_kernel_verify.json`, peak RSS `80.6 MiB`)

| Atoms (`N`) | Reps | `ms / step` (`1t`) | `ms / step` (`8t`, Rayon) | Bitwise `1t == 8t` |
|---:|---:|---:|---:|---|
| `10` | 5 | `18.404` | `372.597` | `true` |
| `32` | 3 | `65.291` | `365.397` | `true` |
| `64` | 2 | `124.493` | `381.263` | `true` |
| `150` | 2 | `289.435` | `406.849` | `true` |

*(Honest performance note: for `N <= 150`, single-threaded execution avoids Rayon thread-pool sync overhead and is the default inside `run_nanoreactor`; 200-step urea NVE MD (`dt = 0.25 fs`, `300 K`) gave `max|ΔE| = 7.63e-4 eV`, drift slope `5.09e-8 eV/fs`, COM drift `9.11e-16 Å`.)*

### 3b. Epistemic Sandwich Speedup (`mlip_dft_sandwich.json`, `HCN <=> HNC`, `PBE/def2-SVP`)

- **Blind DFT search (`CI-NEB` + `P-RFO`):** `232 + 41 = 273` DFT force evaluations.
- **MLIP-seeded DFT search (`607` AIMNet2 NEB evals + DFT `P-RFO` polish):** **`22`** DFT force evaluations (**`12.41×` DFT evaluation speedup**), converging to the exact same transition state (`|ΔE_ts| = 3.18e-8 Ha`, `ν_imag = -1077.12 cm⁻¹`, RMSD `0.0601 Bohr`).

---

## 4. Unfiltered OOD Rejection Rates & Discovered Species (`FW-55.04` & `FW-55.05`)

- **`FW-55.04` sandwich validation (`mlip_dft_sandwich.json`, 9 candidates):** `8` refused `FCHEM-RUNG-MLIP-OOD` (including planted `+1.5 eV/Å` orthogonal faults on `HCN` and `H2O`, hot nanoreactor frames, and `ωB97M-V` vs `PBE` functional offsets), `1` (`17` atoms) deferred `FCHEM-RUNG-BUDGET`. Zero unscreened MLIP values passed.
- **`FW-55.05` unscripted *de novo* soups (`denovo_discovery_benchmark.json`, `1,173.17 s` post-quench / `553.39 s` pre-quench baseline, zero target products):**
  - `14` raw events across `3` soups (`soup_a_miller_urey`: 5, `soup_b_formose`: 3, `soup_c_jb_urethane`: 6).
  - **`9` emergent species** discovered post-step-0 (3 closed-shell `MolGraphMoleculeId`s + 6 `RadicalOrHypervalent` fragments):
    - `CH3NO` (`fchem:molecule:8d2e61b399f7321f78d6b6459b32c8a750ef4694bd33087abe69bad316746499`) — Miller–Urey `CO + NH3 → CH3NO` (formamide class)
    - `CH4O2` isomer 1 (`fchem:molecule:bff3fdb4c5f37b59bc4a33e95ae563fec9d7693c6a40b7f00e7be4b69bb51620`) — Formose `H2O + CH2O → CH4O2` (methanediol hydration)
    - `CH4O2` isomer 2 (`fchem:molecule:dfef99e451f97bf7a47d396e72100c1f9aeb6372f9104c5c16296e97363366e9`) — Formose `CH4O2` isomerization
    - Radical fragments: `H` (`rad-b3:59c08e1d…`), `CH2NO` (`rad-b3:9bfb68df…`), `CH3O` (`rad-b3:bdc2187e…`), `O` (`rad-b3:6131b20f…`), `CH3` (`rad-b3:f8dc0961…`), `CH2NO2` (`rad-b3:9d8fd6f7…`).
  - **Stage-A OOD rejection rate:** **`9 / 9` (`100.0%`)** honestly refused `FCHEM-RUNG-MLIP-OOD` under unmodified `OodThresholds::default()` (post-quench `0.26–0.66 kJ/mol` `|ΔΔE|` on Formose `CH4O2`, down from `0.65–1.97`, still rejected on `1.225–1.453 eV/Å` midpoint/stretched forces vs `1.308–1.586` pre-quench; `7/7` even-electron reactions inside `|ΔΔE| <= 25 kJ/mol`; odd-electron radical domain gate on Soup C urethane cleavage). **`0` OOD leaks** into `mlip_screened_mechanism_ids` (`[]`); `9` active-learning snapshots queued; honest `status = CAMPAIGN_REQUIRED` (`OPEN-OWN-02`).

---

## 5. `NL-07` Compliance & Next Steps Toward `G-RUNG-12`

- **`NL-07` verified end-to-end:** No MLIP energy or force ever enters a thermodynamic card, kinetic mechanism, or `data/chemdb/` (`data/chemdb/SEAL` `124 B`, `b3:4dfeed82…` identical before and after at pre-`FW-50.05` run time). Every nanoreactor event carries `HIGH_T_HYPOTHESIS_REQUIRES_NEB_DFT`.
- **Next concrete steps for `fchem-rung-mlip` graduation (`G-RUNG-12`):**
  1. Complete independent second-curator sign-off on `staged-rights/fchem-mlip-aimnet2-rxn.draft.toml` (confirming upstream ωB97M-V dataset labelling tool terms, or exercising Fallback Path B2 self-trained surrogate).
  2. Isolated 80-step topology-preserving participant-subgraph BFGS quenching (`fmax = 0.05 eV/Å`, `j-30145091876159627`, `1,173.55 s`) is now implemented and brought `7/7` even-electron reactions (`4` strictly `MolGraphMoleculeId` closed-shell + `2` `H2<=>H•+H•` `rad-b3:` diradical + `1` contact dimer) inside `|ΔΔE| <= 25 kJ/mol` (`0.07–20.10 kJ/mol`; `CO+NH3->CH3NO` `27.98→18.58`, `CH4O2->CH4O2` `1.97→0.26`); remaining force RMSE (`0.82–4.00 eV/Å`) requires multi-member ensemble variance (`ensemble_0..3.safetensors`), skipping `rad-b3:` diradical relaxation, and hybrid functional matching below.
  3. Match Stage-A DFT functional tier (`PBE0` / `ωB97X-D` + `RI-J` from `FW-54` Phase 2) to `AIMNet2-rxn`'s hybrid reference level, reducing systematic `ωB97M-V` vs `PBE` force offset.
  4. Audit and wire open-shell `isayevlab/aimnet2-nse` (MIT) so radical homolysis steps (such as J-B urethane `C–O` cleavage) can be screened across doublet/triplet spin surfaces without hitting the closed-shell domain gate.
  5. Schedule budgeted multi-seed discovery + active-learning campaigns under written `OPEN-OWN-02` owner authorization.

---

## 6. Verified Artifact & BLAKE3 Digest Index (`docs/delivery/FW-55/`)

| File | Size (bytes) | BLAKE3 Digest |
|---|---:|---|
| `docs/delivery/FW-55/DENOVO_DISCOVERY_REPORT.md` | 12,650 | `b3:c3c3c5cd5f07a9f3eda21628c077be8d3cd2c6daf8032e5aac98c222f4fa85aa` |
| `docs/delivery/FW-55/MLIP_LICENCE_AND_COST_AUDIT.md` | 13,718 | `b3:dbeb8d2b360ac1d3ed53f16f3902120e8a125f1eb9590feb809d68ae614c5b64` |
| `docs/delivery/FW-55/denovo_discovery_benchmark.json` | 23,531 | `b3:4942be7283f10a539f8609f5f999b02a3d9b5ed91f42351e00ae11695484a6e1` |
| `docs/delivery/FW-55/denovo_soup_a_miller_urey.xyz` | 1,548 | `b3:c9d9950436b257faf37a81425288cda75eea127c9fa29b78a542afc581c00d93` |
| `docs/delivery/FW-55/denovo_soup_b_formose.xyz` | 1,066 | `b3:94aee0c31103dfbab1d4dc233d574103363dd93225fa865bc9683f5b1d214b23` |
| `docs/delivery/FW-55/denovo_soup_c_jb_urethane.xyz` | 800 | `b3:dc3e7499817e7828b502d13434f9a0c05b4e1acd32a75076c208adb26ae8b585` |
| `docs/delivery/FW-55/mlip_dft_sandwich.json` | 15,063 | `b3:982cac478ebe046422623c3303540bef6754c23e819732eeb34c3affe1d0fb6c` |
| `docs/delivery/FW-55/mlip_kernel_verify.json` | 7,264 | `b3:e84a89e008f7e560358d7e6f18a8234d4cd5671cd1c76a5e3df87a5640885ebb` |
| `docs/delivery/FW-55/nanoreactor_summary.json` | 2,028 | `b3:70b4c5176be78e88963560dec0126fb6c824015a0ea3a3258ec776df596f2f56` |
| `docs/delivery/FW-55/staged-rights/fchem-mlip-aimnet2-rxn.draft.toml` | 3,012 | `b3:7b43f0d7d8affaa7f2470081114a98e8caecd500f6b0c6d26563a3267e64bea1` |
| `docs/delivery/FW-55/verify_mlip_audit.py` | 6,194 | `b3:4240548fcd17b1a6b85670d2b9786ebb3a02a8496877cb1564a9c3558138f9ed` |

*(Note: `docs/delivery/FW-55/log.jsonl` records this updated close-out receipt's own BLAKE3 digest in its latest `fw55/denovo-deep-quench/run` row [superseding row 7 `fw55/closeout/audit`]; `cache/upstream/mlip/aimnet2-rxn/ensemble_0.safetensors` [`b3:a3d4db4e…`] is pinned out-of-git.)*
