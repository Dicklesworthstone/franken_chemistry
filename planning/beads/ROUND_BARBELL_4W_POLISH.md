# Beads Creation & Polishing Log — 4-Week Barbell Strategy (`FW-50`..`FW-55`)

- **Date:** 2026-12-06 (UTC)
- **Authorization:** Owner Rule 0 directive (`2026-12-06T17:47:50-05:00`: *"ok I follow all of your suggestions exactly. Use /beads-workflow , /beads-br , and /beads-bv to make comprehensive beads for implementing everything you said as a priority. Do several round of beads polishing as per the skill"*).
- **Partition:** Forward epics **`FW-50` through `FW-55`** (`label: track:barbell-4w`, `6` epics + `49` child tasks = **`55` new issues**, `262,641` chars of self-contained task bodies, `min=2,296`, `med=4,732`, `max=8,501`, **`267`** verifiable acceptance checklist items, `7,800` min = `130.00 h` total estimates) plus priority alignment on **`14` existing backbone `BD-*` issues** (`label: track:barbell-4w-backbone`; zero modifications to `BD-*` titles, `external_ref`s, verbatim Done-when clauses, or `BD -> BD` `blocks` edges).
- **Repository invariant compatibility:** All new issues use the native `FW-NN` / `FW-NN.MM` hierarchy validated by `docs/delivery/import_beads.py verify` and `lint`. Zero `BD-*` issues depend on `FW-*` issues. No `blocks` edges are placed on `FW-NN` epic containers so immediately runnable tasks surface cleanly in `br ready` and `bv --robot-triage`. Every mutation executed strictly via `br create`, `br update`, `br dep add`, and `br sync --flush-only` (`RUST_LOG=error`, `--lock-timeout 60000`).

---

## 1. Epic & Effort Summary (`track:barbell-4w`)

| Epic | `br` ID | Prio | Week | Tasks | Est | Immediately ready entry tasks |
|---|---|---:|---|---:|---:|---|
| `FW-50` | `fc-fw-50-unblock-chemdb-adr-5uflt` | P0 | W1 | 7 (`01..07`) | 8.50 h | `FW-50.01`, `FW-50.02` (**track `bv --robot-next` #1**), `FW-50.03`, `FW-50.04` |
| `FW-51` | `fc-fw-51-unified-fchem-cli-miygj` | P0 | W1–W2 | 7 (`01..07`) | 17.25 h | `FW-51.01` |
| `FW-52` | `fc-fw-52-emergent-thermochem-lab-a6oec` | P0 | W1–W2 | 10 (`01..10`) | 28.50 h | *(opens on `FW-50.02` `ADR-125` `max_live: 2 -> 5`)* |
| `FW-53` | `fc-fw-53-mechanism-discrim-oed-2mxy7` | P1 | W3 | 7 (`01..07`) | 16.75 h | *(opens on `FW-51.01` & `FW-52.01`)* |
| `FW-54` | `fc-fw-54-abinitio-dft-compiler-h4d77` | P0 | W3–W4 | 12 (`01..12`) | 41.00 h | *(opens on `FW-50.02` `ADR-125`)* |
| `FW-55` | `fc-fw-55-mlip-nanoreactor-scout-dlmy7` | P1 | W4 | 6 (`01..06`) | 18.00 h | *(opens on `FW-50.02` `ADR-125`)* |

**Backbone `BD-*` priority alignment (`track:barbell-4w-backbone`, 14 issues):**
- `P1 -> P0`: `BD-003` (`fc-bd-003-1sz`), `BD-003.01` (`fc-bd-003-1sz.1`), `BD-004` (`fc-bd-004-vhh`).
- `P2 -> P1`: `BD-078` (`fc-bd-078-yy2`), `BD-079` (`fc-bd-079-qei`), `BD-107` (`fc-bd-107-pzd`), `BD-108` (`fc-bd-108-lhk`), `BD-115` (`fc-bd-115-n70`), `BD-125` (`fc-bd-125-6fz`).
- `P3 -> P1`: `BD-144` (`fc-bd-144-h1oh`), `BD-145` (`fc-bd-145-zjco`), `BD-162` (`fc-bd-162-lltt`), `BD-163` (`fc-bd-163-wn6x`), `BD-302` (`fc-bd-302-yntd`).

---

## 2. Iterative Polishing Rounds

### Pass 0 — Initial Creation
- Verified exact upstream APIs on disk before drafting (`fs-thermochem`: `IdealGasEquilibriumV1`, `EquilibriumEnthalpySolveV1`, `cantera_h2o2`, `cantera_gri30`, `PengRobinsonFlashV1`, `NrtlModelV1`, `UniquacModelV1`, `Nasa9StandardStateModelV1`; `fs-gas`: `IsobaricReactor`, `HeatBath`, `IsochoricKineticsMethod`, `advance_adiabatic*`; `fsci-integrate`: **`lebedev::{LebedevRule, lebedev_rule}`**, `BdfSolver`, `radau`, `LsodaSolver`; `fsci-special`: `igam_temme`; `fsci-opt`: `bfgs`, `lbfgsb`, `chandrupatla`; `fs-voi`; `frankentorch`).
- Verified all cited `FCHEM-*` refusal codes against `plan/rendered/sec29_6_refusal_catalogue.md` (292 registered codes) and highest ADR (`ADR-123`).
- Created 6 epics + 46 initial child tasks + 73 `blocks` edges (`VERIFY OK`, `lint: 0 problems`, `0 cycles`).

### Polish Round 1 — Structural, `bv` Graph & Missing-Seam Audit
Triggered by `bv --robot-triage`, `bv --robot-insights`, `bv --robot-plan`, `bv --robot-priority`, and `bv --robot-alerts`:
- **Added `FW-52.10`** (`fc-fw-52-emergent-thermochem-lab-a6oec.10`, P0, `kind:cli`, 120m): standalone off-graph `r003-lab` JSON-lines CLI so chemists & agents can run `equilibrate|reactor|peninsula|flash|mix|cure|bz|titrate` *before* M2 (`BD-144`/`BD-302`) opens.
- **Added `FW-54.11`** (`fc-fw-54-abinitio-dft-compiler-h4d77.11`, P0, `kind:data`, 90m): dedicated offline PySCF (Apache-2.0) / Psi4 (BSD-3) / `mpmath` 50-digit quantum oracle fixture pack (zero ORCA, `<= 5 MB`) eliminating duplicate oracle work across `FW-54.04..09`, placed **3-way parallel** with `FW-54.02` & `FW-54.03` (keeping keystone critical path flat at depth `11`!).
- **Added `FW-54.12`** (`fc-fw-54-abinitio-dft-compiler-h4d77.12`, P0, `kind:cli`, 120m): standalone off-graph `r004-abinitio` JSON-lines CLI delivering `energy|opt|freq|aimd|neb|thermo|reactor` promised in `FW-51.01`, with `< 1 s` preflight `FCHEM-RUNG-BUDGET` rejection.
- **Added 5 missing `blocks` edges:** `FW-52.08 -> FW-51.02` (CLI edits require `fchem-cli` `main.rs`), `FW-52.09 -> FW-52.10` (close-out coverage), `FW-53.02 -> FW-52.01` (buildable Rust workspace), `FW-54.04 -> FW-54.11` (minimal Hasse-DAG join of frozen oracle pack), `FW-54.10 -> FW-54.12` (close-out coverage).
- Updated `FW-52` and `FW-54` `## Decomposition` tables + close-out acceptance criteria.

### Polish Round 2 — Deep Scientific, Physics, Numerical & Epistemic Rigor (19 beads upgraded)
- `FW-50.01`: Folded in Priority-2 checklist items from `OWNER_FAST_UNBLOCK_CARD.md` (26 upstream asks incl. `OPEN-RUNG-10`, 3 author email drafts `BD-561.05`, `OPEN-OWN-06`).
- `FW-50.03`, `FW-50.04`: Atomic `RightsRecord` staging rule for `check-corpus-licenses` checks 9–10 (`1,768` cases); exact `PMC9319899` column-coverage verification (`8/10` DMA `ν_d`, `10/10` DSC `Tg`/swelling/gel%/tensile).
- `FW-51.01`: Added mandatory `provenance` envelope field distinguishing `"workspace:fchem"` from `"off-graph-probe:*"` (`FW-52.10`, `FW-54.12`).
- `FW-52.03`: Specified exact resistance-in-series wall-termination law `1/k_wall = R^2/(D*pi^2) + 4R/(gamma*v_bar)` with `D ~ 1/p` (required for an authentic 1st explosion limit!) + Semenov `psi`.
- `FW-52.04`: Specified exact `(1e-6)^(order - 1)` CGS->SI Arrhenius pre-exponential scaling (1st/2nd/3rd-order & third-body) + `1 cal_th = 4.184 J`, and removed parallel ambiguity vs `FW-52.02`.
- `FW-52.07`: Pinned exact Field–Noyes dimensionless Oregonator ODEs (`eps=1e-2, eps_p=1e-4, q=8e-4`, `f ∈ {0.3, 1.0, 3.0}`) and exact monotonic `H3PO4` charge-balance equation solved via bracketing (`< 1e-14 mol/L`).
- `FW-53.02`: Pinned exact pre-M2 crate home `probes/r003-thermochem/crates/fchem-oed-probe/` (keeping `src/lib.rs` empty & root `Cargo.toml` clean).
- `FW-53.03`: Mandated Common Random Numbers (CRN) across continuous `fs-bo` EIG evaluations for smooth GP surrogates + exact nats/bits identity.
- `FW-54.01`: Added `fs-gas` dependency, CWD `FRANKENSIM_DEPGRAPH_SALT`, and `asupersync_count == 1` singleton gate for `FW-54.09`.
- `FW-54.03`: Added **`6-31+G*`** diffuse `sp` basis on `Li–Ar` (prevents `~80–120 kJ/mol` anion destabilization on `F-`/`Cl-` `S_N2`!).
- `FW-54.04`: Added `boys_ref.json` (`500` 50-digit `mpmath` points) cross-check, `F-/6-31+G*` diffuse shell test, and explicit spherical `5d` `m`-ordering.
- `FW-54.05`: Added isolated open-shell atom SCF tests (`H(2S), C(3P), N(4S), O(3P), F(2P), Cl(2P)`) preventing degenerate `p`-shell DIIS oscillation!
- `FW-54.06`, `FW-54.07`: Added clean-room pure-Rust **Grimme DFT-D3(BJ)** London dispersion (`PBE` & `PBE0` constants) + exact analytic gradient incl. `∂CN_A/∂R_B` chain rule (`< 1e-10 Ha/Bohr` vs FD), plus UKS isolated-atom parity.
- `FW-54.08`: Documented gas-phase **Brauman double-well** `[F-...CH3Cl] -> [F...CH3...Cl]- -> [FCH3...Cl-]` with `6-31+G*` reporting both `ΔE‡_complex (> 0)` and `ΔE‡_separated`.
- `FW-54.09`: Pinned exact Curtiss atomization-to-`ΔH_f°(298.15 K)` formula subtracting CODATA standard-element thermal increments `H°_elem(298.15) - H°_elem(0)` (`H: 4.234, C: 1.050, N: 4.335, O: 4.340, F: 4.413, Cl: 4.591 kJ/mol`).
- `FW-55.01`, `FW-55.02`: Added resilient **Clean-Room Fallback Path B** (small-box high-T `PBE/STO-3G` AIMD or self-generated DFT-trained surrogate) + `ConservativePotential` trait decoupling if zero external MLIP passes `T-OPEN` rights.

### Polish Round 3 — Mechanical Cross-Bead Parity & Steady-State Check (12 issues updated)
- Eliminated all **10** prose-vs-live-edge dependency drift rows introduced by Round 1 (`FW-52`, `FW-53`, `FW-54` Decomposition tables + `FW-52.08`, `FW-52.09`, `FW-53.02`, `FW-54.04`, `FW-54.10` prose headers -> **0 drift**).
- Updated `FW-52.09` & `FW-54.10` close-out range text to include `FW-52.10` and `FW-54.11/.12`.
- Fixed duplicate `N` typo in `FW-54.11` and added Round-2 oracle entries (isolated open-shell atoms, `H2O`-dimer D3(BJ), Brauman `S_N2` complexes, CODATA elemental thermal increments).
- Clarified `FW-54.05` `[PROPOSED §29.6: FCHEM-QM-SCF-UNCONVERGED]` with registered fallback `FCHEM-RUNG-BUDGET`.
- Expanded `FW-53.07` close-out (`1,896 -> 2,430` chars, `3 -> 4` acceptance items, exact artifact list + `SR0.md` + `ee remember`).
- Added `provenance == "workspace:fchem"` assertion to `FW-51.06`.
- Post-Round-3 mechanical audit: `empty_fields = 0`, `dep_drift = 0`, `short_bodies (<2000) = 0`, `low_acc (<4) = 0`, all `FCHEM-*` codes verified against `sec29_6_refusal_catalogue.md` except the 1 explicitly tagged `[PROPOSED]` code.

### Polish Round 4 — Adversarial Source-Code, Gate & Formula Audit (22 issues + 1 edge + 1 receipt fixed)
Verified every formula numerically in Python (`65`-digit `Decimal` Boys function, Routh–Hurwitz Oregonator Jacobian, PBE constants, Müller–Brown saddle gradients), every upstream API against `.deps/{frankensim,frankenscipy,frankentorch}`, every CLI flag/layout rule against `xtask/src/` and `crates/`, every plan ID against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (`0` missing), and every `BD-008` BLAKE3 digest/byte size on disk:
- **Repo-gate & filesystem layout blockers:**
  - `registries/schedule.toml:79` (`max_live = 2`) & hardcoded `xtask/src/check_schedule.rs:24` (`ADR_016_8_MAX_LIVE_PROBES = 2`, plus `schedule.rs:1284`, `check_schedule.rs:1344,1359`, `g_sub_05_schedule.rs:233,265`) already have both slots occupied on disk (`r002-tierb`, `w7-md-pilot`). Updated `FW-50.02` (`ADR-125` amending `max_live: 2 -> 5` across all 3 sites, negative control firing on 6th live probe), `FW-52`, `FW-52.01`, `FW-54.01`, `FW-55.02`, and added **`FW-52.01 -> FW-50.02` (`blocks`)** edge (100% synced in `FW-52` table & `FW-52.01` header).
  - `data/chemreg/SEAL` hashes all 59 files under `data/chemreg/` (`chemreg_seal.rs` & `sealed_corpus.rs:133` fail on stray files). Moved `FW-50.03`/`.04` staging outside `data/chemreg/` to `docs/delivery/FW-50/staged-{packs,rights}/` until `FW-50.05` atomic promotion + reseal.
  - `xtask/src/check_corpus_licenses/corpus.rs:48-59, 986` only accepts flat packs directly under `data/chemdb/<pack-name>/` (plus `models/` and `sharealike/`); fixed `FW-50.05` from invalid `data/chemdb/packs/t-open/` to `data/chemdb/<pack-name>/`. Also fixed non-existent `fchem-pack verify` -> `fchem-pack seal --root .` (read-only verify, both description & acceptance criteria), added `fchem-pack census` / `seal-record` + `sealed_corpus.rs:133` note, and split `xtask journey --check-schema` / `--lint`.
- **Physics & numerical formula blunders:**
  - `FW-54.09`: Fixed inverted Eyring TST exponent `(c°)^{1-Δν‡}` -> **`(c°)^{Δν‡} = (c°)^{1-n} = (R T / p°)^{n-1}`** (`65,642×` error on bimolecular SI rates!), noted `ArrheniusRateV1` `c_ref = 1 mol/m³` alignment, Wigner `h|ν‡|/(k_B T) < 2` validity warning, `1 bar` vs `1 atm` (`0.03263 kJ/mol`), spin-orbit `ΔE_SO` & `²P` degeneracy (`He/H` vs `F` `C_p = 2.5 R`), and CODATA `F: 4.4125`, `Cl: 4.5905` kJ/mol (also in `FW-54.11`).
  - `FW-54.07`: Fixed missing closed-shell factor of `2` in Pulay `W = 2 sum_i^{occ} ε_i C_{μi} C_{νi}` (vs `W_α + W_β` for UHF/UKS), clarified spin-traced 2-RDM ERI gradient & moving-grid parent-atom XC gradient (`-2 sum_{μ∈A}` + JGP 1993 Eq. 9), and explicit `ν(H2O)/ν(D2O) ≈ 1.37`.
  - `FW-54.06`: Fixed **`VWN5`** mislabeled as `RPA` (now correctly **Ceperley–Alder QMC functional V**, `x_0=-0.10498, b=3.72744, c=12.9352`, NOT `VWN_RPA`!), pinned `lebedev_rule(n: i64)` takes algebraic **order** (`n=17->110, 23->194, 29->302, 35->434, 41->590` pts, NOT point count!) with weights summing to **`4π`**, and clarified Grimme D3(BJ) `a_2` / `R_0` / `R_{AB}` units in **Bohr** (`k_1=16, k_2=4/3`) + clean-room table licence check.
  - `FW-54.03`: Clarified verified 65-digit Boys recursion behavior (upward recursion retaining `- exp(-t)` hits `< 7e-16` at `t >= 25..30` across `m=0..20`, whereas dropping `exp(-t)` gives `2.87%` error at `t=30, m=20` and requires `t_asymp(m) >= 38.0 + 2.3*m`!) and `lx == 0 -> (-1)!! = 1` `usize` underflow guard.
  - `FW-55.03`: Eliminated `0/0` `NaN` singularity at `r == r_0` in metadynamics CV: `(1 - u^6)/(1 - u^12)` -> `1 / (1 + (r/r_0)^6)`.
- **Upstream API, valence-gate & precision catches:**
  - `FW-52.03`: Noted `ElementaryReactionV1` (`kinetics.rs:174-184`) requires `u32` integer stoichiometry, so fractional linear 1st-order wall recombination (`H -> 0.5 H2`, `O -> 0.5 O2`, `OH -> 0.5 H2O + 0.25 O2`) runs via `fsci-integrate` `BdfSolver` wrapping `IdealGasKineticsV1` rates alongside pure homogeneous `fs-gas::chemistry`.
  - `FW-54`, `FW-54.03`: Fixed private `fsci_special::igam_temme` -> public `fsci_special::gammainc_scalar` / `erf_scalar`.
  - `FW-54.01`: Distinguished exact 2019 SI (`NA, KB, H_PLANCK, E_CHARGE, C_LIGHT, R`) from CODATA 2022 measured values (`BOHR_TO_ANGSTROM`, `HARTREE_TO_J`, `AMU_TO_KG`).
  - `FW-54.02`, `FW-54.08`, `FW-54.09`, `FW-54.12`: Noted `valence_table.txt` allows `[C-]#[NH+]`/`[F-]`/`[Cl-]` but refuses neutral atomic radicals (`[H]`, `[F]`, `[C]`, `[N]`, `[O]`, `[Cl]`) -> support explicit `(Z, xyz, charge, mult)` / XYZ input & connectivity-graph IRC matching for radical endpoints; replaced `CHBrClF` (`Br Z=35` outside `Z=1..18`!) with `C[C@H](F)Cl` / `C[C@@H](F)Cl`; added implicit-H expansion & doubly-centered centroid Gram matrix in `FW-54.02`; fixed Müller–Brown 2nd saddle rounding `(0.212487, 0.292988)` & explicit `(charge, mult)` in `FW-54.08`.
  - `FW-54.04`, `FW-54.05`, `FW-54.11`, `FW-52.07`: Bumped Hermite recursion bound `i,j <= 4 -> 5` (`∂T/∂R` on `d`-shells, `m_max >= 9`), aligned `F-/6-31+G*` in `FW-54.04`/`.11`, fixed `10 molecules -> 11 species/states` in `FW-54.11`, made AO overlap `S` explicit in UHF `<S²>` `(C_α^T S C_β)_{ij}` (`FW-54.05`), and recorded exact finite-`(eps, eps_p, q)` Oregonator Hopf thresholds `f_1 ≈ 0.507, f_2 ≈ 2.39` (`FW-52.07`).
  - `docs/delivery/BD-008/G-WK-00_PROBE_RECEIPT.md:213`: Fixed `jb_coating_dma.json` byte-size typo `8,405 B -> 8,413 B` (all 11 BLAKE3 prefixes verified verbatim on disk via `b3sum`).

---

## 3. Proposals Requiring Plan / Owner Registration

1. **`ADR-124` [PROPOSED]** (`FW-50.01`): Ratify `BD-003.01` Option A (direct `main` + `master` mirror, retaining hermetic DSR clean-export qualification) vs Option B (external bare integration repo + detached checkout), plus explicit `AGENTS.md` Rule-6 commit/push command. *Fail-closed default in force:* `BD-003.01` remains open and tree uncommitted until verbatim option text arrives (`§53.0 rule 2`).
2. **`ADR-125` [PROPOSED]** (`FW-50.02`): Record the 2026-12-06 Rule-0 override of `D-014` (scoping `NONGOAL-06` and amending `ADR-016.8` `[probes].max_live: 2 -> 5` across `registries/schedule.toml` and `xtask/src/check_schedule.rs`) authorizing off-graph probes `probes/r003-thermochem/`, `probes/r004-abinitio/`, and `probes/r005-mlip-scout/` strictly as `Estimated` with `NONGOAL-04`, `NL-01/NL-05`, `NL-07`, and the ORCA ban unchanged.
3. **`FCHEM-QM-SCF-UNCONVERGED` [PROPOSED §29.6]** (`FW-54.05`): Optional dedicated SCF non-convergence refusal code if `probes/r004-abinitio/` promotes to `fchem-rung-qm` at M3; use registered `FCHEM-RUNG-BUDGET` in the meantime.

---

## 4. Verification Outputs (Post-Round-4, 2026-12-06T23:46Z)

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  `issues by kind: child 2276, fw 55, fwchild 477, plan 258, wp 41` — `plan: 258 beads, 694 edges; br: 3107 issues, 694 blocks edges between BD issues` — **`VERIFY OK`**.
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  `lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems` — `lint (hierarchy): 313 of 258 plan beads decomposed; 2753 children; 0 with problems`.
- `br dep cycles --json`: `{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}`.
- `br sync --status`: `Dirty issues: 0`, `Status: In sync` (`10,727` dependencies exported cleanly).
- `br stats`: `3107` total, `2892` open, `158` in_progress, `3036` blocked, `57` closed, **`14` ready** (`5` Barbell P0: `FW-50.01..04`, `FW-51.01` + `BD-003.01` P0 + `8` Month-6 P2 owner ADRs).
- `bv --robot-next`: global **`fc-bd-003-1sz.1`** (`BD-003.01`, `score = 0.165`); inside `track:barbell-4w`: **`fc-fw-50-unblock-chemdb-adr-5uflt.2`** (`FW-50.02`, `score = 0.462`, `unblocks = 3` — `FW-52.01`, `FW-54.01`, `FW-55.01`!).
- `bv --robot-insights --label track:barbell-4w`: `cycles = []`, `ClusterDensity = 0.0256` (`<< 0.30`), top keystones `FW-50.02` (`11`), `FW-54.01` (`10`), `FW-54.11` & `FW-54.03` (`9`), `FW-54.04` (`8`), `FW-51.01` (`7`).
- Post-Round-4 regression audit (`verify_r4.py`): `0` remaining forbidden patterns, `0` table/prose-header vs graph dependency drift, `0` `BD -> FW` edges, `0` missing plan IDs, `jb_coating_dma.json` `8,413 B` matched.
- `xtask check-closures`: `PASS (57 closed, 0 findings)`.
- `xtask check-schedule`: `PASS (highest_open_row=M0, breadth_crates=12/12, live_probes=2/2)`.
- `xtask check-non-deletion`: `PASS (registries=91, contracts=16, removed ids=0, findings=0)`.
- `xtask check-corpus-licenses`: `PASS (all live checks, findings=0)`.
- `xtask check-log`: `docs/delivery/BD-008/log.jsonl` (`14/14 PASS`) and `docs/delivery/BD-008/bd_008_02_log.jsonl` (`7/7 PASS`).
- `git diff --diff-filter=D --name-only | wc -l`: **`0`**.

PASS BEADS R4 barbell_4w DONE
