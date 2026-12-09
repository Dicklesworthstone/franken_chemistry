# FW-55.05 Unscripted *De Novo* Virtual Chemistry Discovery Report

- **Bead:** `FW-55.05` (`fc-fw-55-mlip-nanoreactor-scout-dlmy7.5`, P1)
- **Run receipt:** `docs/delivery/FW-55/denovo_discovery_benchmark.json` (`b3:4942be7283f10a539f8609f5f999b02a3d9b5ed91f42351e00ae11695484a6e1`; supersedes pre-quench `b3:7841ae74…` from `j-30143996625946066`)
- **Verification job:** `j-30145091876159627` on `vmi1227854` (`cargo clippy --no-deps --all-targets -- -D warnings` exit `0`, `--release --test de_novo_discovery_e2e` `2/2 PASS` in `1,173.55 s <= 2,400 s` with isolated 80-step topology-preserving participant-subgraph BFGS relaxation `fmax = 0.05 eV/Å`; prior `nanoreactor_e2e` regression `3/3 PASS` in `156.92 s` on `j-30143996625946066`)
- **MLIP checkpoint (out-of-git, MIT draft `T-QUARANTINE`):** `isayevlab/aimnet2-rxn` `ensemble_0.safetensors` (`b3:a3d4db4e787f73d65067be0776692022601e1808af6d509f11cbc52cf694480b`)
- **Stage-A DFT cross-check:** `probes/r004-abinitio` pure-Rust `RKS/UKS-PBE/def2-SVP` (sph, `Coarse`), **unmodified** `OodThresholds::default()` (`max_abs_delta_delta_e = 25 kJ/mol`, `max_force_rmse = 0.50 eV/Å`, `max_atom_force_err = 1.00 eV/Å`, `barrier_sign_flip_floor = 2 kJ/mol`, `max_dft_atoms = 16`)
- **Epistemic label:** Strictly **`Estimated`** (`admitted: false`, `grants: []`, `writes_to_chemdb: false`). Every nanoreactor event carries `HIGH_T_HYPOTHESIS_REQUIRES_NEB_DFT`. Zero cherry-picking: **100% of screened candidates and OOD rejections are reported below.**

---

## 1. `no_preprogrammed_products` & Structural Guarantees

- Every soup is configured via `PrecursorSoupConfig` (`18` fields exhaustively enumerated in `schema_field_names()` and enforced by compiler destructuring inside `validate_precursor_only()`): **only** precursor SMILES + copy counts, thermostat temperature, soft-ramp spherical piston radii (`0.708–0.714 >= 0.70`, checked at runtime by `run_nanoreactor`'s `MIN_PISTON_COMPRESSION_RATIO`; `validate_precursor_only()` checks `0.5 < r_inner <= r_outer`), generic elemental-pair well-tempered coordination-number metadynamics (`CN_C_N`, `CN_C_O`, `CN_C_C`), timestep, step count, perception hysteresis, and deterministic seed. **Zero target products, zero SMIRKS reaction templates, zero atom maps.**
- Reaction-arrow (`>>`) and atom-mapped (`[CH2:1]=[O:2]`) strings fail closed with `FCHEM-IO-SCHEMA-INVALID` *(note: probe-local validation code pending §29.6 catalogue alignment)*.
- `data/chemdb/` recursive BLAKE3 verified **before and after** via `CARGO_MANIFEST_DIR` at run time (pre-`FW-50.05` sealing): `1` file (`SEAL`), `124` bytes, `b3:4dfeed82959c7ffe6fc19d6941e4ef630f2fb432b627bf662437624711d7bbf5` (unchanged; nonexistent path refuses `FCHEM-RUNG-SOURCE-UNRESOLVED`).
- Deterministic 80-step seeded replay (`soup_c_replay_check`): byte-identical `trace_digest = b3:95f468cef71739df988bc46f5d402f19b2df7d00aab4326c5d5707616ae66d64`, initial/emergent species IDs, event counts, and screened verdicts.

---

## 2. Unfiltered Summary Ledger Across All 3 Soups

| Soup | Precursors | Atoms | `T_target` / `T_mean` (K) | `R_outer → R_inner` (Å) | Steps (`dt=0.25 fs`) | Raw Events | Unique Species (`Emergent`) | DFT Screened | Passed DFT | `FCHEM-RUNG-MLIP-OOD` | Deferred | OOD Rate | Confirmed TS (`MLIP` / `Reopt`) | Compiled `NASA-9` Cards | Status |
|---|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| **A: Miller–Urey** (`soup_a_miller_urey`) | `2 H2O + 2 NH3 + CH4 + 2 CO + 2 H2` | 27 | 3000 / 3833.2 | `4.20 → 3.00` (`0.714`) | 1,200 (`60` hills) | **5** | 7 (**2**) | 4 | 0 | **4** | 0 | **100.0%** | `0` (`0` / `0`) | 0 | `CAMPAIGN_REQUIRED` |
| **B: Formose** (`soup_b_formose`) | `3 CH2O + 2 H2O` | 18 | 3200 / 4192.8 | `3.60 → 2.55` (`0.708`) | 1,600 (`106` hills) | **3** | 5 (**2**) | 3 | 0 | **3** | 0 | **100.0%** | `0` (`0` / `0`) | 0 | `CAMPAIGN_REQUIRED` |
| **C: J-B Urethane** (`soup_c_jb_urethane`) | `1 COC(=O)N + 1 H2O` | 13 | 2800 / 3318.6 | `3.60 → 2.55` (`0.708`) | 1,400 (`70` hills) | **6** | 7 (**5**) | 2 | 0 | **2** | 0 | **100.0%** | `0` (`0` / `0`) | 0 | `CAMPAIGN_REQUIRED` |
| **Totals** | — | — | — | — | **4,200** | **14** | — (**9**) | **9** | **0** | **9** | **0** | **100.0%** | **0** | **0** | `CAMPAIGN_REQUIRED` |

*Sample XYZ snapshots saved:* `denovo_soup_a_miller_urey.xyz`, `denovo_soup_b_formose.xyz`, `denovo_soup_c_jb_urethane.xyz`.
*`mlip_screened_mechanism_ids`:* `[]` across all 3 soups — **zero** OOD-refused reactions leaked into `fs-gas` execution.

---

## 3. All 9 Emergent Species Discovered (Post-Step-0, Unfiltered)

| Soup | Formula | Identity Kind | First Step (`fs`) | Frames | Canonical ID |
|---|---|---|---:|---:|---|
| **A: Miller–Urey** | `CH3NO` | `MolGraphMoleculeId` | 72 (`18.0`) | 14 | `fchem:molecule:8d2e61b399f7321f78d6b6459b32c8a750ef4694bd33087abe69bad316746499` |
| **A: Miller–Urey** | `H` | `RadicalOrHypervalent` | 760 (`190.0`) | 47 | `rad-b3:59c08e1d9c84066e037cf753f8921a830ad6740973391c142de20c5424a19cf9` |
| **B: Formose** | `CH4O2` | `MolGraphMoleculeId` | 1,360 (`340.0`) | 8 | `fchem:molecule:bff3fdb4c5f37b59bc4a33e95ae563fec9d7693c6a40b7f00e7be4b69bb51620` |
| **B: Formose** | `CH4O2` | `MolGraphMoleculeId` | 1,424 (`356.0`) | 23 | `fchem:molecule:dfef99e451f97bf7a47d396e72100c1f9aeb6372f9104c5c16296e97363366e9` |
| **C: J-B Urethane** | `CH2NO` | `RadicalOrHypervalent` | 728 (`182.0`) | 29 | `rad-b3:9bfb68dfe011fddb86bd502802119b676868bffbbe83c4090a6d38c511e63658` |
| **C: J-B Urethane** | `CH3O` | `RadicalOrHypervalent` | 728 (`182.0`) | 24 | `rad-b3:bdc2187e980ffc1f79b2e2e3efc611fe75f05157d9af6cdcf127b168afbf678f` |
| **C: J-B Urethane** | `O` | `RadicalOrHypervalent` | 864 (`216.0`) | 5 | `rad-b3:6131b20f1ac107a6ea0dd6bac1ec253d8dcf12690e8310c4b674551ba4dd960c` |
| **C: J-B Urethane** | `CH3` | `RadicalOrHypervalent` | 864 (`216.0`) | 6 | `rad-b3:f8dc09618fb98a8cfa838247dbb89cfe4cadc453eb41cc7fbbcfaab32a4517a4` |
| **C: J-B Urethane** | `CH2NO2` | `RadicalOrHypervalent` | 904 (`226.0`) | 1 | `rad-b3:9d8fd6f77e9962fefadfcbbf4f7770724a9312e48f7e3b3a71ddce7cb351048e` |

*Disclosure on step-0 `C2H4O2` in Soup B:* Because `pack_min_gap_ang = 1.40 Å` sits below the covalent bond-formation cutoff `1.20 × (r_C + r_O) ≈ 1.66 Å`, two tightly packed `CH2O` molecules registered as a single step-0 contact dimer (`rad-b3:c5e18079...`) that separated cleanly into `CH2O + CH2O` at step 56. It is **not** counted as emergent; both `CH4O2` species above are genuine post-step-0 closed-shell `MolGraphMoleculeId`s formed from `H2O + CH2O` hydration and subsequent isomerization.

---

## 4. Complete Unfiltered Stage-A DFT Cross-Check Ledger (`9 / 9` Screened)

Updated after adding **80-step topology-preserving isolated participant-subgraph BFGS relaxation** (`fmax = 0.05 eV/Å`, `min_dist_brake = 0.55 Å`, `perceive_basin_identity` invariant, `max_pair_distance` growth `<= 4.0 Bohr`, closed-shell even-electron only; `OodThresholds::default()` **100% unmodified**).

| Candidate ID | Step (Occ.) | Atoms | Participating Formula Change | Relaxed `(R,P)` | `|ΔΔE|` pre → post (kJ/mol) | Worst Force RMSE pre → post (`eV/Å`) | Worst Atom `|ΔF|` post (`eV/Å`, el) | Verdict (`Code`) |
|---|---:|---:|---|---|---:|---:|---:|---|
| `soup_a_miller_urey__ev002` | 760 (2) | 2 | `H2 -> H + H` | `(true, true)` | `1.20 → 0.15` | `0.771 → 0.837` | `0.837 (H)` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_a_miller_urey__ev003` | 968 (1) | 2 | `H + H -> H2` | `(true, true)` | `1.19 → 0.07` | `0.807 → 0.816` | `0.816 (H)` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_a_miller_urey__ev000` | 72 (1) | 6 | `CO + H3N -> CH3NO` | `(true, true)` | `27.98 → 18.58` | `5.099 → 4.001` | `6.968 (C)` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_a_miller_urey__ev001` | 184 (1) | 6 | `CH3NO -> CO + H3N` | `(true, true)` | `30.38 → 20.10` | `5.135 → 3.918` | `6.792 (C)` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_b_formose__ev001` | 1,360 (1) | 7 | `H2O + CH2O -> CH4O2` | `(true, true)` | `0.65 → 0.66` | `1.353 → 1.225` | `1.759 (O)` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_b_formose__ev002` | 1,424 (1) | 7 | `CH4O2 -> CH4O2` | `(true, true)` | `1.97 → 0.26` | `1.586 → 1.453` | `2.018 (C)` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_b_formose__ev000` | 56 (1) | 8 | `C2H4O2 -> CH2O + CH2O` | `(true, true)` | `8.28 → 3.20` | `1.308 → 1.215` | `1.508 (H)` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_c_jb_urethane__ev001` | 864 (1) | 5 | `CH3O -> O + CH3` | `(false, false)` | `null` (radical gate) | `null` | `null` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |
| `soup_c_jb_urethane__ev002` | 904 (1) | 6 | `O + CH2NO -> CH2NO2` | `(false, false)` | `null` (radical gate) | `null` | `null` | `RefusedMlipOod` (`FCHEM-RUNG-MLIP-OOD`) |

**Key quantitative outcome (`j-30145091876159627`):** `7 / 7` **even-electron** screened reactions (`4` strictly closed-shell `MolGraphMoleculeId` pairs `CO+NH3 <=> CH3NO`, `H2O+CH2O -> CH4O2`, `CH4O2 -> CH4O2`, plus `2` even-electron `2e⁻` `H2 <=> H• + H•` homolysis `rad-b3:` pairs and `1` `C2H4O2` contact dimer) now **pass `|ΔΔE| <= 25 kJ/mol`** (`0.067–20.10 kJ/mol`, up from `5 / 7` pre-quench — `CO + NH3 <=> CH3NO` dropped from `27.98–30.38` to `18.58–20.10 kJ/mol` and `CH4O2 -> CH4O2` dropped `8×` from `1.97` to `0.26 kJ/mol`!), yet all `7` are still honestly refused on **midpoint/stretched-bond force RMSE** (`0.816–4.001 eV/Å > 0.50 eV/Å` default) reflecting the `AIMNet2-rxn` (`ωB97M-V/def2-TZVPP`) vs Stage-A `RKS-PBE/def2-SVP` functional/basis gap along bond-breaking midpoints. *(Follow-on hardening note: `relax_participant_endpoint` currently checks `z_sum % 2 == 0` only, so `H2 <=> H• + H•` diradical `rad-b3:` endpoints were also relaxed and should be gated out in Phase 2 alongside open-shell `aimnet2-nse`.)* Energy-only screening would have silently passed all 7!

---

## 5. Scientific Interpretation & Mandatory Caveats (`NL-07`)

1. **Why every single event was rejected (`9/9` `FCHEM-RUNG-MLIP-OOD`) — and why that validates the architecture:**
   - **Soup B (`H2O + CH2O -> CH4O2`, `CH4O2 -> CH4O2`):** After 80-step isolated participant-subgraph BFGS relaxation (`j-30145091876159627`), relative endpoint energies between `AIMNet2-rxn` (`ωB97M-V/def2-TZVPP`) and `r004-abinitio` (`PBE/def2-SVP`) agreed to **`0.26–0.66 kJ/mol`** (`0.26–3.20 kJ/mol` including `ev000` contact-dimer separation; pre-quench `0.65–1.97 kJ/mol`), yet **stretched/midpoint forces** still disagreed by **`1.225–1.453 eV/Å` RMSE** (`1.215–1.453 eV/Å` incl. `ev000`, down from `1.308–1.586 eV/Å` pre-quench, still `> 0.50 eV/Å` default threshold). A functional-matched range-separated hybrid DFT rung (`ωB97X-D` / `PBE0`) is required to narrow the `ωB97M-V` vs `PBE` force offset.
   - **Soup A (`CO + NH3 -> CH3NO`):** Compressed high-T adduct formation (`min_d = 0.604 Å`, `max_F = 38.9 eV/Å`) dropped from `27.98` to **`18.58 kJ/mol`** `|ΔΔE|` and from `5.10` to **`4.001 eV/Å` RMSE** (`6.968 eV/Å` on C, down from `8.91 eV/Å` pre-quench), still reflecting `ωB97M-V` vs `PBE` mismatch and strained midpoint geometry.
   - **Soup C (`COC(=O)N + H2O`):** Urethane `C–O` bond homolysis (`C2H5NO2 -> CH2NO + CH3O`, step 728) generated odd-electron doublet radicals (`CH3O`, `CH2NO`). The Stage-A sandwich refused them upfront (`FCHEM-RUNG-MLIP-OOD`, `rel=(false,false)`) rather than trusting closed-shell `AIMNet2-rxn` on open-shell spin states.
2. **Gas-phase high-T caveat:** Spherical-piston high-T (`2,800–3,200 K`) gas-phase compression (Wang et al. 2014 nanoreactor regime) dramatically accelerates barrier crossings and favors unimolecular radical homolysis over solvated low-T ionic/hydrolytic mechanisms. All findings are strictly **`HIGH_T_HYPOTHESIS_REQUIRES_NEB_DFT`** and `Estimated`.
3. **Why `status = CAMPAIGN_REQUIRED` (`OPEN-OWN-02`):** No Stage-A-consistent (`DftConsistentEstimated`) event survived unmodified default thresholds inside this `1,173.17 s` (`1,173.55 s` test suite wall time; pre-quench baseline `553.42 s`) single-run `RULE 1.1` envelope, and separate pure-DFT `PBE/STO-3G` re-optimization of the smallest quenched OOD pairs collapsed back to single basins (`id_r == id_p`). In strict keeping with anti-ceremony & `NL-07`, **zero target products were injected and zero thresholds were loosened**; all 9 active-learning snapshots are content-addressed and ready for a `ωB97M-V`/`PBE0` active-learning campaign under `OPEN-OWN-02` (and `aimnet2-nse` for open-shell radicals).
