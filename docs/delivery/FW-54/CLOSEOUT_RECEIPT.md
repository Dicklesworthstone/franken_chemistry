# FW-54 Close-out Receipt — Pure-Rust *Ab Initio* QM/DFT, TS Search, RRHO→NASA-9 Compiler & Standalone CLI (`probes/r004-abinitio`)

- **Bead:** `FW-54.10` (`fc-fw-54-abinitio-dft-compiler-h4d77.10`, P0) — closes out epic `FW-54` (`fc-fw-54-abinitio-dft-compiler-h4d77`, `track:barbell-4w`, `ADR-125`).
- **Epistemic status:** Strictly **`Estimated`** (`admitted: false`, `grants: []`, `writes_to_chemdb: false`, `provenance: "off-graph-probe:r004-abinitio"`). Zero `Validated` claims; zero writes into `data/chemdb/` (`NL-01` / `NL-05`); `probes` remains excluded from root `Cargo.toml` until `G-RUNG-08` admission.
- **Safety & toolchain:** `#![forbid(unsafe_code)]` across all crates/binaries/tests, zero `unsafe` blocks, zero C/C++/Fortran/Python FFI (`NONGOAL-04`), pinned `nightly-2026-08-31` (`edition = "2024"`), single `asupersync 0.7.0`, zero duplicate `fs-*`/`fsci-*`/`fchem-*` crates (`263` locked packages in `probes/r004-abinitio/Cargo.lock`).
- **Resource law (`RULE 1.1`):** Every verification run stayed strictly inside `<= 8 cores`, `<= 16 GiB` RAM, and `<= 3600 s` wall clock.

---

## 1. Sibling Closure Ledger (`FW-54.01..09, 11, 12`)

All 11 implementation, oracle-data, and CLI sibling beads of `FW-54` are closed with verified receipts and §56.0 `docs/delivery/FW-54/log.jsonl` rows:

| Bead | Scope | Stage (`log.jsonl`) | Outcome | Key Quantitative Proof |
|---|---|---|---|---|
| `FW-54.01` | Off-graph probe scaffold & oracle contract | `fw54/r004-scaffold/verify` | PASS | `0` FFI crates, `0` ORCA fixtures, CWD isolation verified |
| `FW-54.02` | 3-D distance-geometry embedder & XYZ/extXYZ I/O | `fw54/geom3d/test` | PASS | 20 molecules: max bond err `0.0338 Å`, min nonbonded `1.487 Å`, chiral volume sign inversion exact |
| `FW-54.03` | BSE `BSD-3-Clause` basis registry (H–Ar) & exact Boys `F_m(T)` | `fw54/basis-boys/test` | PASS | 5 basis sets (`545` shells, `1177` components), Boys `m=0..20` max rel err `3.153e-15` |
| `FW-54.11` | Offline PySCF + mpmath reference fixtures (`<= 5 MiB`, zero ORCA) | `fw54/oracle-fixtures/verify` | PASS | `0.961 MiB` total (`1,007,644 B`), `5/5` fixture packs, `0` ORCA hits, `9/9` negatives rejected |
| `FW-54.04` | Obara–Saika 1e & 2e Gaussian integrals (`s, p, d`) + Schwarz | `fw54/integrals/verify` | PASS | 7 PySCF systems (`N_ao=2..47`): `max_err_eri <= 3.62e-14 Ha`, bitwise `1t == 8t` |
| `FW-54.05` | RHF & UHF SCF with Pulay DIIS, level shift & `<S²>` audit | `fw54/scf/verify` | PASS | 23 PySCF fixtures: `max|ΔE| = 9.09e-13 Ha`, `max|Δμ| = 1.47e-6 D`, `max|Δ<S²>| = 1.23e-8` |
| `FW-54.06` | RKS/UKS KS-DFT (`SVWN5`, `PBE`, `PBE0`) + `D3(BJ)` on Becke–Lebedev grids | `fw54/dft/verify` | PASS | 63 PySCF fixtures: `max|ΔE| = 4.78e-8 Ha` (Fine) / `1.23e-6 Ha` (Medium), `max|Δ<S²>| = 1.73e-7`, `D3(BJ)` err `2.17e-19 Ha`, `1t == 4t` bitwise |
| `FW-54.07` | Analytic nuclear gradients (incl. Becke weights), BFGS, Hessian & NVE AIMD | `fw54/grad-opt-aimd/run` | PASS | 15 FD checks (`<= 3.04e-10` HF / `<= 7.11e-9` DFT), Becke ablation `0.7662 → 1.24e-9 Ha/Bohr`, 12 PySCF gradients (`<= 2.85e-6`), 9 opt minima, 200-step NVE AIMD `max|ΔE| = 1.03e-5 Ha` |
| `FW-54.08` | IDPP + CI-NEB, P-RFO saddle polish & `±IRC` basin confirmation | `fw54/cineb-ts/run` | PASS | 3 classic TS vs PySCF (`ΔE <= 2.2e-7 Ha`, `±IRC <= 1.4e-7 Ha`), `4/4` planted negatives refused (`FCHEM-RUNG-BARRIER-STATE-MISMATCH`) |
| `FW-54.09` | RRHO/Grimme-2012 stat-mech → 2-region `C¹` `NASA-9` + Eyring TST → live `fs-gas` | `fw54/e2e-abinitio-reactor/run` | PASS | All 5 live reactions (`rel_err <= 2.79e-14`), 14 `NASA-9` cards (`seam <= 1.42e-14`), honest `GRI-3.0` MAE reported, `NL-01` refused |
| `FW-54.12` | Standalone `r004-abinitio` JSON-lines CLI (7 subcommands + preflight) | `fw54/r004-cli/e2e` | PASS | `21/21` `fchem.cli-envelope.v1` envelopes (`0` schema errors, `0` proposed codes), `2 ms` C40 preflight (`exit 3`), `HCN` `reactor` with `±IRC` `Q = K_eq = 4.230354e-4` |

---

## 2. PySCF / mpmath Offline Oracle Parity Ledger

All comparisons use frozen, unmodified PySCF (Apache-2.0) and mpmath (BSD-3-Clause) offline reference fixtures under `probes/r004-abinitio/tests/oracles/` (`0` runtime imports in `src/` per `G-VV-CGO-01`).

| Layer | Oracle Scope | Metric | Observed Max Error | Pass Bound | Artifact |
|---|---|---|---:|---:|---|
| Boys `F_m(T)` (`m=0..20`) | 500-point mpmath grid (`T ∈ [0, 10⁴]`) | Relative error / branch seam | `3.153e-15` / `1.90e-15` | `1e-13` | `log.jsonl` (row 2) |
| 1e & 2e Gaussian integrals | 7 PySCF systems (`H2`..`CH3Cl`, `N_ao=2..47`) | `S` / `T` / `V` / `ERI` / dipole | `6.66e-16` / `2.49e-14` / `1.19e-13` / `3.62e-14` / `8.88e-16` | `1e-11` | `integrals_report.json` |
| RHF / UHF SCF | 23 PySCF fixtures (`STO-3G`..`def2-SVP`, `6-31+G*`) | `|ΔE|` / `|Δμ|` / `|Δ<S²>|` | `9.09e-13 Ha` / `1.47e-6 D` / `1.23e-8` | `1e-10 Ha` | `scf_parity.json` |
| RKS / UKS KS-DFT | 63 PySCF fixtures (`SVWN5`, `PBE`, `PBE0`) | `|ΔE|` Fine / Medium / `|Δ<S²>|` / Becke partition | `4.78e-8 Ha` / `1.23e-6 Ha` / `1.73e-7` / `0.0` | `5e-6 Ha` / `1e-5` | `dft_parity.json` |
| Grimme `D3(BJ)` | `H2O` dimer + `CH3Cl` analytic FD | `|ΔE_dimer|` / `|Δg|` / FD err | `2.17e-19 Ha` / `3.39e-20` / `4.09e-13` | `1e-12` | `log.jsonl` (row 7) |
| Analytic nuclear gradients | 15 FD checks + 12 PySCF (`HF` & `PBE/def2-SVP`) | FD (`HF`/`DFT`) / PySCF (`HF`/`DFT`) / trans. sum | `3.04e-10` / `7.11e-9` / `3.68e-8` / `2.85e-6` / `4.65e-14` | `1e-9` / `1e-7` / `5e-5` | `grad_opt_aimd.json` |
| Becke weight-derivative ablation | `H2O` `PBE/STO-3G` gradient vs FD | Off (`∂w_i/∂R_A = 0`) → On | `0.7662 Ha/Bohr` → `1.237e-9 Ha/Bohr` | `< 1e-8` | `log.jsonl` (row 8) |
| Harmonic frequencies (`H2O` RHF/STO-3G) | PySCF harmonic reference + `H2O/D2O` isotope shift | Max `|Δν|` / `H2O:D2O` stretch ratios | `0.048 cm⁻¹` / `1.386, 1.366` | `1.0 cm⁻¹` | `grad_opt_aimd.json` |
| NVE Born–Oppenheimer AIMD | `H2O` `PBE/STO-3G`, 200 steps (`dt=0.25 fs`, 50 fs) | `max|ΔE|` / drift slope / COM drift | `1.03e-5 Ha` / `-1.17e-10 Ha/fs` / `2.16e-14 Bohr` | `< 1e-4 Ha` | `grad_opt_aimd.json` |
| Transition states (`CI-NEB`+`P-RFO`+`±IRC`) | `HCN`, `H2+F` (`UKS-PBE0`), `F-+CH3Cl` (`PBE0/6-31+G*`) | `|ΔE_ts|` / `|Δν_imag|` vs PySCF / `±IRC |ΔE|` | `6.5e-8..2.2e-7 Ha` / `0.02..1.45 cm⁻¹` / `<= 1.40e-7 Ha` | `1e-5 Ha` | `ts_benchmarks.json` |

---

## 3. Five-Reaction End-to-End `SMILES → DFT → TS → NASA-9 + TST → fs-gas` Results

Every species card and rate constant below was generated bottom-up from SMILES/atomic coordinates alone (`probes/r004-abinitio/tests/thermo_compile_e2e.rs`, artifact `docs/delivery/FW-54/abinitio_to_reactor_e2e.json`):

| # | Reaction | Electronic Model | TS `ν_imag` (`cm⁻¹`) | `ΔH°_rxn(298 K)` (`kJ/mol`) | Live `fs-gas` Outcome | Conservation / Equilibrium Parity |
|---|---|---|---:|---:|---|---|
| 1 | `HCN <=> HNC` | `RKS-PBE/def2-SVP` | `-1077.30` | `+61.68` (`ΔE`) | `T: 1600.0 → 1580.13 K`, `[HNC]/[HCN] = 0.0151473777` | `rel_err = 1.83e-15` (analytic), `2.86e-15` (Gibbs), `ΔS = +0.1287 J/K` |
| 2 | `H2 + F <=> H + HF` | `UKS-PBE0/def2-SVP` | `-243.10` | `-122.04` | Adiabatic ignition `T: 350.0 → 1270.99 K`, `HF = 0.1500 mol` | `ΔS = +28.581 J/K` (strictly `> 0`) |
| 3 | `F⁻ + CH3Cl <=> CH3F + Cl⁻` | `RKS-PBE0/6-31+G*` (cart) | `-354.61` | `-141.42` (`PBE0`) / `-129.10` (`PBE`) | `T: 400.0 → 1156.06 K`, `CH3F = 0.2500 mol`, Walden inversion `vol = (-6.045, -3.333, +6.557) Bohr³` | `charge_residual = 3.33e-15`, `Na⁺` spectator eq exact (`0.2500`) |
| 4 | `HCOOH → CO + H2O` vs `CO2 + H2` | `RKS-PBE/def2-SVP` | `-1498.04` (dehyd) vs `-1979.97` (dehydrog) | Barriers `288.98` vs `260.78` (`ΔE`) | Competing 2-channel selectivity `CO/(CO+CO2)`: `1.10%` (`700 K`) → `4.37%` (`900 K`) → `10.13%` (`1100 K`) → `21.21%` (`1400 K`) | Honest `PBE/def2-SVP` branching reported without fudging (small-basis PBE overbinds `CO2` vs `CO+H2O`) |
| 5 | Emergent 2-step `RWGS`: `CO2 + H2 <=> HCOOH <=> CO + H2O` | `RKS-PBE/def2-SVP` | Both TS above | `+130.45` (`PBE/def2-SVP`) vs `+41.15` (`GRI-3.0`) | `T: 1600.0 → 1527.56 K`, `Q_RWGS = 0.00217395973` | `rel_err(Q vs K_eq) = 2.79e-14` |

### Honest `GRI-3.0` Thermochemistry Comparison (`300 K`, 1 bar, `RKS-PBE/def2-SVP`, `5` species)

| Species | `S°_DFT` (`J/mol·K`) | `S°_GRI3.0` | `ΔS°` | `ΔH_f°_DFT` (`kJ/mol`) | `ΔH_f°_GRI3.0` | `Δ(ΔH_f°)` |
|---|---:|---:|---:|---:|---:|---:|
| `H2` | `131.11` | `130.97` | `+0.14` | `+29.19` | `+0.05` | `+29.14` |
| `H2O` | `189.38` | `189.15` | `+0.23` | `-216.49` | `-241.76` | `+25.27` |
| `CO` | `197.98` | `197.95` | `+0.03` | `-163.99` | `-110.48` | `-53.52` |
| `CO2` | `214.71` | `214.13` | `+0.58` | `-540.12` | `-393.44` | `-146.68` |
| `HCN` | `202.05` | `202.15` | `-0.10` | `+70.20` | `+130.88` | `-60.68` |
| **MAE** | | | **`0.22 J/(mol·K)`** | | | **`63.06 kJ/mol`** |

*Physical interpretation:* RRHO entropies match `GRI-3.0` to `0.22 J/(mol·K)`, confirming exact translational/rotational/vibrational/symmetry partition-function algebra (`14` compiled `NASA-9` cards, `max seam err <= 1.42e-14`, `min c_v >= 12.47 J/(mol·K)`). Raw isolated-atom GGA (`PBE/def2-SVP`) atomization enthalpies carry the textbook ~50–150 kJ/mol GGA/double-zeta double-bond overbinding bias (`CO2`, `HCN`), reported verbatim without empirical bond-additivity fudging (`NL-01`).

### Standalone `r004-abinitio` CLI (`FW-54.12`, `docs/delivery/FW-54/r004_cli_e2e.jsonl`)

- **`21/21` single-line `fchem.cli-envelope.v1` outputs** verified with **`0` schema errors** and **`0` unregistered (`proposed`) codes** against `docs/delivery/FW-51/validate_envelope_v1.py`.
- All 7 subcommands (`energy` with `+d3bj` & `UKS` doublet XYZ, `opt`, `freq` `H2O` vs `D2O --isotopes 1:2H,2:2H` giving ZPE ratio `1.3748`, `aimd`, `thermo --out-nasa9` with `{v:.17e}` coefficients, `neb --polish --irc` confirming `-1187.48 cm⁻¹` with `thermocycle_residual = 0.0`, and `reactor` with full `±IRC` confirming `Q = K_eq = 4.230354e-4`), `--help-json`, `--format table`, and byte-identical `--canonical-timing` replay verified.
- `C40` (`def2-svp`) refused preflight in **`2 ms`** (`5.32 MiB` RSS, `FCHEM-RUNG-BUDGET`, exit `3`); direct and `..`-traversal `--out-nasa9` writes into `data/chemdb/` refused (`FCHEM-CLM-OUT-OF-REGIME`, exit `2`).

---

## 4. Scaling Receipt vs `N_ao` under `RULE 1.1` (Input to `FW-47` / `G-RUNG-64`)

Measured on remote `x86_64` worker `vmi1264463` (`<= 8` cores, `<= 16 GiB`, `<= 3600 s`):

### 4a. Integral & 2-Electron J/K Build Scaling (`def2-SVP`, `integrals_report.json`)

| Molecule | Basis | `N_ao` | Shells | Kept Quartets | ERI Mode (`AUTO_DIRECT=120`) | Est. In-Core RAM (`MiB`) | `t_1e` (`ms`) | `t_2e_setup` (`ms`) | `t_JK (4t)` (`ms`) |
|---|---|---:|---:|---:|---|---:|---:|---:|---:|
| `H2O` | `def2-SVP` (sph) | `24` | `12` | `3,081` | `incore` | `0.34` | `0.431` | `21.068` | `1.057` |
| `CH4` | `def2-SVP` (sph) | `34` | `18` | `14,706` | `incore` | `1.35` | `1.069` | `112.615` | `4.543` |
| `HCOOH` | `def2-SVP` (sph) | `52` | `24` | `44,850` | `incore` | `7.25` | `2.961` | `460.308` | `9.611` |
| `C6H6` | `def2-SVP` (sph) | `114` | `54` | `1,069,938` | `direct` (forced bench) | `163.94` | `23.619` | `29.131` | `3,473.744` |

### 4b. End-to-End Suite & CLI Wall-Time / Peak RSS Envelope (`RULE 1.1` Compliance)

| Workload | `N_ao` Range | Peak RSS (`MiB`) | Wall Time (`s`) | Cores | `RULE 1.1` Headroom (`<= 8c / 16384 MiB / 3600 s`) |
|---|---|---:|---:|---:|---|
| `r004-abinitio` CLI preflight (`C40`, `def2-svp`) | `> 250` (refused) | `5.32` | `0.002` | `8` | Refused `< 1 s` (`exit 3`, `FCHEM-RUNG-BUDGET`) |
| `r004-abinitio energy` (`OH`, `UKS-PBE/STO-3G`) | `6` | `9.81` | `0.244` | `2` | PASS |
| `r004-abinitio opt` (`H2O`, `PBE/STO-3G`) | `7` | `12.74` | `4.284` | `2` | PASS |
| `r004-abinitio freq` (`H2O` / `D2O`, `PBE/STO-3G`) | `7` | `13.19` | `8.801` | `2` | PASS |
| `r004-abinitio thermo` (`HCOOH`, `PBE/STO-3G`, opt+Hess+NASA-9) | `17` | `10.21` | `31.084` | `2` | PASS |
| `r004-abinitio neb --polish --irc` (`HCN->HNC`, `PBE/STO-3G`) | `11` | `14.07` | `141.148` | `2` | PASS |
| `r004-abinitio reactor` (`HCN<=>HNC`, opt+Hess+NEB+P-RFO+IRC+`fs-gas`) | `11` | `13.86` | `168.436` | `2` | PASS |
| `grad_oracle` full suite (15 FD + 12 PySCF grads + 9 `def2-SVP` opts + 5 Hessians + 200-step AIMD) | `7..52` | `< 512` | `522.80` | `8` | PASS (`14.5%` wall budget) |
| `thermo_compile_e2e` (all 5 live reactions, `def2-SVP` + `6-31+G*`) | `10..63` | `< 1,024` | `1,460.47` | `8` | PASS (`40.6%` wall budget) |
| `neb_oracle` full suite (`HCN`, `H2+F` `UKS-PBE0`, `F-+CH3Cl` `PBE0/6-31+G*` + `±IRC`) | `29..63` | `< 1,024` | `3,173.02` | `8` | PASS (`88.1%` wall budget) |

*Key `FW-47` / `G-RUNG-64` takeaway:* Exact 4-center `O(N_ao⁴)` direct/in-core ERI evaluation is fast and sub-20 MiB RSS for `N_ao <= 65` (2–10 heavy atoms at `def2-SVP`/`6-31+G*`), enabling complete `SMILES → TS → IRC → fs-gas` workflows inside a single `RULE 1.1` run. Beyond `N_ao ~ 120` (where direct `J/K` rises to `3.5 s`/SCF iteration on benzene), preflight `FCHEM-RUNG-BUDGET` cleanly gates the single-run envelope until RI/density fitting lands.

---

## 5. Licence, Safety, Zero-FFI & Epistemic Hygiene Audit

- **Basis sets:** All 5 embedded basis sets (`sto-3g`, `3-21g`, `6-31g*`, `6-31+g*`, `def2-svp`, H–Ar `Z = 1..=18`) originate from MolSSI Basis Set Exchange (Pritchard et al. 2019, **`BSD-3-Clause`**), pinned in `probes/r004-abinitio/data/basis/MANIFEST.toml` (`b3:984134c0...`) with verbatim `LICENSE.BSE.txt` (`b3:33fc606c...`).
- **Offline oracles:** Total size of `probes/r004-abinitio/tests/oracles/` is **`1,007,644 bytes` (`0.961 MiB <= 5.0 MiB`)**. `validate_oracle_fixture.py --verify-all --self-test` passes (`5/5` packs, `0` runtime `src/` imports, `9/9` planted negatives rejected). Case-insensitive `rg -in "\borca\b"` across `probes/r004-abinitio/tests/oracles/` returns **`0` oracle fixture hits** (only the schema/validator/doc denylist rejecting `orca` with `FCHEM-RUNG-LICENCE`).
- **Zero FFI & `#![forbid(unsafe_code)]`:** `probes/r004-abinitio/Cargo.lock` (`263` packages) contains zero chemistry C/Fortran/Python FFI crates (`libcint`, `libxc`, `openblas`, `lapack`, `pyo3`, `pyscf`, `psi4`, `orca`, `xtb`, `torch`, `onnx`); only standard Rust OS/WASM target bindings (`linux-raw-sys`, `windows-sys`, `wasm-bindgen`). `rg` confirms zero `unsafe` blocks, zero `#[ignore]`, and zero `todo!()`/`unimplemented!()` across `probes/r004-abinitio/src/`.
- **Measured corpus & workspace isolation:** Root `Cargo.toml` line 18 explicitly excludes `probes` (`exclude = [..., "probes", ...]`), preventing `fchem-rung-qm` main-workspace import before `G-RUNG-08`. `git status --porcelain data/chemdb` is clean (`1` file, `data/chemdb/SEAL`, `124` bytes untouched).

---

## 6. Phase-2 Graduation Roadmap (`fchem-rung-qm` / `G-RUNG-08` / `BET-11`)

1. **RI / Density-Fitting `O(N³)` Coulomb (`RI-J`) & COSX/RI-K:** Replaces `O(N⁴)` 4-center direct ERI loops above `N_ao ~ 80`, cutting benzene-to-25-atom `def2-SVP` gradient wall times by ~15–40× inside `RULE 1.1`.
2. **Shell-quartet SIMD & vectorized Lebedev grid batching:** Batching `(pp|pp)`/`(dd|dd)` recurrences and XC quadrature over 64–256 grid points per cache block.
3. **Implicit continuum solvation (SMD / COSMO):** Required to bring gas-phase ion-dipole double wells (e.g., aqueous `S_N2`, J-B urethane hydrolysis) into condensed-phase free-energy regimes (`+100 kJ/mol` solvation shift).
4. **Higher-rung functionals & basis sets (`r²SCAN`, `ωB97X-D`, `def2-TZVP`) + composite thermochemistry:** Eliminates the honest `63 kJ/mol` `PBE/def2-SVP` atomization enthalpy bias before `G-RUNG-08` admission.

---

## 7. Verified Artifact & BLAKE3 Digest Index (`docs/delivery/FW-54/`)

| File | Size (bytes) | BLAKE3 Digest |
|---|---:|---|
| `docs/delivery/FW-54/abinitio_to_reactor_e2e.json` | 10,128 | `b3:8d591e9ab936e520e3f0036ee1a6e7680d4a99c2f6d95cfbae7623ec0006a37d` |
| `docs/delivery/FW-54/dft_parity.json` | 29,600 | `b3:0630cd571739b6895cc15235b58638c77b000fa77279fb73ebe4d192456d6a13` |
| `docs/delivery/FW-54/geom3d_benchmark.json` | 4,307 | `b3:869c51ec448871f12558a9233d6b57843a42881965e16ed461ed8670947802c8` |
| `docs/delivery/FW-54/grad_opt_aimd.json` | 6,011 | `b3:27c115db6d698e2732c3274ec9b36f43e542632aade9b4478f782beb3222240d` |
| `docs/delivery/FW-54/h2f_mep.xyz` | 1,813 | `b3:365e74e35b23d4eb9408c1626180570858e2715f252fa9411b87e17c9630c909` |
| `docs/delivery/FW-54/hcn_mep.xyz` | 1,778 | `b3:e41d017441ba9e95fd08425402bf464d3610d624a774cb56ac7a2d826cb3e62e` |
| `docs/delivery/FW-54/integrals_report.json` | 5,799 | `b3:9676394a994e141dfdd88b341e66263e06e203fd380b2061ef686747b1f02d9e` |
| `docs/delivery/FW-54/r004_cli_e2e.jsonl` | 42,549 | `b3:669c4271802c7f543fe13b37faf270a2547a8607a222666e1b52d241f1affcd3` |
| `docs/delivery/FW-54/scf_parity.json` | 16,127 | `b3:0801a35568d8d882795bb0cdbb2b6a9c685ef3ef146bbb3088ec46a1ce07254b` |
| `docs/delivery/FW-54/sn2_mep.xyz` | 2,926 | `b3:4b83701002e43d3c63253976fdfd048f990bae4b36d564f52bb92933a9176db1` |
| `docs/delivery/FW-54/ts_benchmarks.json` | 3,726 | `b3:679cb3a99fd3b65f80f32976ae5c6889879e57a240b5e23b80702e176cadd81d` |
| `probes/r004-abinitio/data/basis/sto-3g.json` | 39,406 | `b3:42ea484f726b9949c8e6ec90d276bbddde4c79ec018462710edfb7ab15b39827` |
| `probes/r004-abinitio/data/basis/3-21g.json` | 50,957 | `b3:472e3f287523ae0792f570e95ba189f354fb8bea0e3365dc5698cece5870aaef` |
| `probes/r004-abinitio/data/basis/6-31gs.json` | 70,786 | `b3:c0a5f43f2f071f70513841061891014631458a48bdcf513702f6fd14dfd9f139` |
| `probes/r004-abinitio/data/basis/6-31pgs.json` | 84,219 | `b3:c0d33044376cb1a567bc6ba8fd2bc44779f654f1a65f9ac9472fae9701ce39c0` |
| `probes/r004-abinitio/data/basis/def2-svp.json` | 71,180 | `b3:2e58d7c3653c8eab6fa48bb28e59f4b27d65f01aaa0701d0cfe2fe74b5be9a29` |
| `probes/r004-abinitio/data/basis/LICENSE.BSE.txt` | 1,505 | `b3:33fc606c5e97b52f47e51bcd4afd5eee55a32a3b65153a6ba1577676e6fc8d21` |
| `probes/r004-abinitio/data/basis/MANIFEST.toml` | 1,866 | `b3:984134c082dcb8e6d228ddd3dcfbbd400f0b346979af67b33d00bb53b6512660` |

*(Note: `docs/delivery/FW-54/log.jsonl` records this close-out receipt's own BLAKE3 digest in its final `fw54/closeout/audit` row to avoid self-referential hashing.)*
