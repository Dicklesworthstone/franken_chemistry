# B7 — Prior-art survey: adopt / adapt / reject

| Field | Value |
|---|---|
| Pass | **B7** (gap pass), pane `agy_1`, session `RS-20261127-how-should-frankenchemistry-be`, parent Q-001 (`bb-uqo`) |
| Pivotal question | What should FrankenChemistry adopt (algorithms, file formats, conventions), adapt, or reject from existing chemistry and materials software and data infrastructure, given that it must be pure memory-safe Rust on the Franken suite? |
| Inputs read | `intake/MO-ADJ-B6-B7.md`; `intake/question_of_record.md`; `MOR_CASE.md` (E001–E046); `analyses/B1_substrate_and_consumption.md` through `B5_wedge_data_premortem.md`; `analyses/X2_cc2_on_B5.md`, `X3_cc3_on_B2.md`, `X5_agy1_on_B1.md`. Web verification run 2026-11-27 for licences and spec statuses across all 10 tool families and 5 interop formats. |
| Sibling commits checked (`git -C <repo> log -1 --format=%h`) | `frankensim` `6383b27aa3` (B1–B5 baseline; HEAD observed at `f3656d0ebd` on 2026-11-27, untouched); `asupersync` `f7ef0be32`; `frankensqlite` `891d46197`; `frankenscipy` `67351c891`; `frankentorch` `ad57e72b`; `frankenjax` `fa93fb77`; `franken_numpy` `5298f1e3`; `frankenpandas` `2a7395a35`; `franken_networkx` `16d42659c`; `frankensympy` `d0b505e8`; `frankengraphdb` `2be9e1312`; `frankensearch` `17bf5286`; `fastmcp_rust` `83e91863`; `franken_lean` `c01a838c8`; `franken_mining` `5f6659c3`; `franken_accounting` `13469530`; `franken_robotics` `5cc48c94`. All sibling repos stayed read-only. |
| Label legend | **FACT**: verified locally (`path:line`/command) or via web check of upstream repo/docs (`FACT [web]`; legal interpretation for commercial deployment still requires counsel, `OPEN-B7-LIC`). **DESIGN**: proposed decision. **HYPOTHESIS**: testable claim with falsifier. **TARGET**: measurable acceptance goal. **OPEN**: unresolved with fail-closed default. **[U]**: unverified literature/practice or unverified data licence. |

---

## 0. One-screen verdict table

### 0.1 Ten tool families

| # | Family | Verified Licence (`FACT [web]` unless `[U]`) | Adopt Spec / Format | Reimplement Natively (Pure Rust) | Offline Test Oracle Only | Reject |
|---|---|---|---|---|---|---|
| **1** | **Cheminformatics** (RDKit, Open Babel, OpenSMILES, InChI, SELFIES) | RDKit **BSD-3**; Open Babel **GPL-2.0**; OpenSMILES spec **GFDL-1.2**; InChI **MIT** (≥v1.07); SELFIES **Apache-2.0** | OpenSMILES grammar; CTfile V2000/V3000; SMARTS subset | Graph, canonicalization, rings (`fnx-algorithms`), valence/kekulize, stereo, SMARTS (`fchem-molgraph`, `fchem-io`) | **RDKit** (primary); **InChI** (tautomer audit) | **Open Babel** (GPL-2.0 + loose valence); native **InChI** rewrite; **SELFIES** as primary rep (silent valence truncation) |
| **2** | **MD** (OpenMM, LAMMPS, GROMACS, HOOMD) | OpenMM **MIT** (core/CPU) + **LGPL** (GPU); LAMMPS **GPL-2.0**; GROMACS **LGPL-2.1**; HOOMD-blue **BSD-3** | OpenMM System/Integrator split; triclinic PBC, SPME, SHAKE, CSVR, extXYZ | Minimal `Cx`-free classical MD (`fchem-md`, R3: Verlet, cell+Verlet lists, SPME via `fsci-fft`, SHAKE, NPT) | **OpenMM** MIT CPU (primary); **LAMMPS** CLI (black-box secondary); **GROMACS** (optional) | Porting **LAMMPS/GROMACS** (GPL/LGPL C++); **HOOMD** GPU colloid model; MD for 1 Hz DMA or aging (B2 Fermi kill) |
| **3** | **Force Fields** (GAFF/2, OPLS-AA, TraPPE, MARTINI, COMPASS, ReaxFF; +OpenFF) | OpenFF/SMIRNOFF **CC-BY-4.0**; MARTINI 3 **Apache-2.0**; GAFF2/AmberTools **GPL-2.0+**; OPLS-AA lit / OPLS3e/4 **Prop.**; TraPPE UMN (MCCCS **GPL**); ReaxFF lit / AMS **Prop.**; COMPASS **Prop.** | **SMIRNOFF (`.offxml`)** direct SMARTS typing; Class I & TraPPE-UA forms | SMIRNOFF assignment + Class I/UA kernels (`fchem-md`); tables only as audited packs (`fchem-packs`) | **OpenFF + OpenMM** (primary); **GAFF2/AmberTools** (isolated CLI); **MARTINI 3** (`[M]` CG) | **COMPASS** & **OPLS3e/4** (proprietary); bundling **`gaff2.dat`** (GPL); **ReaxFF** (non-transferable, slow); **MARTINI** in M0–M12 |
| **4** | **Electronic Structure** (xtb/GFN2-xTB, DFTB+, PySCF, Psi4, ORCA) | xtb **LGPL-3.0**; DFTB+ **LGPL-3.0** (`mio`/`3ob` **CC-BY-SA-4.0**); PySCF **Apache-2.0**; Psi4 **LGPL-3.0**; ORCA **Prop./Academic EULA** | extXYZ energy/force/charge exchange; Basis Set Exchange JSON (`[U]`) | **None in M0–M12.** Post-M12 `[M] fchem-qm` tight-binding/charge kernel only if O2/W3 blocks | **PySCF** (Apache-2.0 primary); **xtb** CLI (LGPL secondary); **Psi4** (optional) | **ORCA** (academic-only EULA — banned even in CI); bundling **`mio`/`3ob`** (CC-BY-SA); native DFT/CCSD(T) (B2 §2.5) |
| **5** | **ML Potentials** (MACE, NequIP, ANI / TorchANI) | MACE code & `MACE-MP-0` **MIT**, **`MACE-OFF23` ASL (non-commercial!)**; NequIP **MIT**; TorchANI **MIT** (data `OPEN`) | extXYZ training schema; equivariant MPNN & symmetry-function patterns; committee OOD | **None in M0–M12.** Post-M12 `[M] fchem-mlip` on `frankentorch` CPU (gated on `create_graph`) | **TorchANI** (MIT) & **MACE** (`MACE-MP-0` MIT weights only) | **`MACE-OFF23` / `MACE-OMAT-0`** weights (ASL non-commercial); PyTorch runtime; MLIP-first architecture (B2 H-B2-C kill) |
| **6** | **Thermochemistry & Kinetics** (Cantera, RMG) | Cantera **BSD-3**; RMG-Py **MIT** (optional DASPK separate) | **Cantera YAML** mechanism schema; exact detailed-balance reverse rates; RMG template metadata pattern | **Consume `fs-thermochem` (V1)** via `fchem-thermo-bridge` (do not rewrite!); add Cantera YAML adapter + `constitutive-v1` polymer kinetics cards | **Cantera** (BSD-3 primary for `fs-thermochem` & batch ODEs); **RMG** (gas sanity only) | Rewriting `fs-thermochem` (B1 violation); **RMG** gas-phase auto-generation for solid polymer aging |
| **7** | **CALPHAD** (OpenCalphad, pycalphad) | OpenCalphad **GPL-3.0+**; pycalphad **MIT**; **TDB** open text format; **SGTE unary** copyrighted (no redistribution) | `.tdb` grammar subset (CEF / Redlich–Kister) deferred to `[F]` | **None for Flagships A & B** (use `fs-material::phase` + Flory–Huggins `fchem-meso`). Deferred `[F]` | **pycalphad** (MIT — only if `[F]` alloy/salt-hydrate lane opens) | **OpenCalphad** (GPL-3.0); bundling **SGTE `.tdb`** (copyrighted); CALPHAD on M0–M12 critical path |
| **8** | **Materials Data** (pymatgen, ASE, Materials Project, OPTIMADE, CIF, matminer) | pymatgen **MIT**; ASE **LGPL-2.1+**; Materials Project **CC-BY-4.0**; OPTIMADE spec **CC-BY-4.0** (tools **MIT**; provider data varies); CIF IUCr open; matminer **Modified BSD** | **CIF 1.1/2.0**; **extXYZ**; **OPTIMADE v1.x** JSON; matminer citation-tagged featurizer trait pattern | Native CIF/extXYZ/OPTIMADE codecs (`fchem-io`); lattice/symop ops (`fsci-linalg`); polymer descriptors (`fchem-gc`) | **pymatgen** (MIT primary for CIF/symops); **ASE** CLI (LGPL secondary for extXYZ) | Python runtime coupling; blind OPTIMADE ingestion without per-provider licence gate; inorganic crystal featurizers for amorphous PU; laundering MP DFT as `Validated` |
| **9** | **Polymer Informatics** (Polymer Genome, PoLyInfo, BigSMILES; +RadonPy, PolyMetriX) | Polymer Genome **Prop./Academic**; PoLyInfo **Restricted NIMS ToS**; BigSMILES open / Olsen tools **MIT/BSD-3**; RadonPy **BSD-3**; PolyMetriX **MIT** code (dataset **`[U]`**) | **BigSMILES** stochastic notation; RadonPy equilibration protocol as `ProtocolCard` | Native **BigSMILES** parser/serializer (`fchem-polymer`, `fchem-io`); GC engine (`fchem-gc`); Flory–Stockmayer/Macosko–Miller/kMC (`fchem-network`) | **Olsen BigSMILES** parser (MIT/BSD-3); **RadonPy** (BSD-3 offline protocol benchmark) | **PoLyInfo** scraping/bulk ingest (`T-QUARANTINE`); **Polymer Genome** API/scraping; unverified **PolyMetriX** dataset (X2 A-23); plain SMILES for networks |
| **10** | **Formulation & DOE** (Design-Expert, JMP, BoTorch/Ax, BayBE, EDBO+, Optuna, skopt, pyDOE3) | Design-Expert **Prop.**; JMP **Prop.**; BoTorch/Ax/EDBO+/Optuna **MIT**; BayBE **Apache-2.0**; skopt/pyDOE3 **BSD-3** | Scheffé mixture polynomials, Extreme-Vertices / D-optimal DOE; BayBE simplex + chemical-kernel BO | Mixture-simplex DOE (`fchem-formulation`) + chemistry GP / multi-fidelity VOI BO on **`fs-bo`, `fs-voi`, `fs-race`, `fs-surrogate`** (`fchem-gym`) | **BayBE** (Apache-2.0) & **BoTorch/Ax** (MIT) for BO/Pareto; **pyDOE3** (BSD-3) for classical DOE | **Design-Expert / JMP** (proprietary — reject even in CI); **Optuna/skopt** as primary mixture optimizer; **RL/PPO** formulation steps (B3 kill) |

### 0.2 Five mandatory interoperability formats

| Format | Direction | Owning Crate | Scope & Losslessness | Fail-Closed Refusals |
|---|---|---|---|---|
| **SMILES / BigSMILES** | **Read & Write** | `fchem-io` + `fchem-molgraph` / `fchem-polymer` | OpenSMILES + BigSMILES `{...}` (`[$]`, `[<]`, `[>]`); lossless for topology & declared stereo; explicitly omits 3D, MWD, index, history | `FCHEM-IO-SMILES-{SYNTAX,VALENCE,STEREO-AMBIG}`, `FCHEM-IO-BIGSMILES-DESC` |
| **mol / SDF (V2000 & V3000)** | **Read & Write** | `fchem-io` | V2000 (≤999 atoms) & V3000 (extended, enhanced stereo, Sgroups); SD `> <TAG>` fields quarantined as `UntrustedSdMetadata`, never `fs-matdb` | `FCHEM-IO-SDF-{V2000-OVERFLOW,QUERY-FEATURE,SGROUP-UNMAPPED}` |
| **CIF (IUCr 1.1 & 2.0)** | **Read & Write** (subset) | `fchem-io` | Unit cell (preserving uncertainty), symops, fractional coords, occupancy for PCM polymorphs & inorganic fillers | `FCHEM-IO-CIF-{DISORDER,MISSING-SYMOPS,CELL-INVALID}` |
| **XYZ / extXYZ** | **Read & Write** | `fchem-io` + `fchem-md` | Standard XYZ + ASE extXYZ (`Lattice`, `pbc`, `Properties`, `energy`, `forces`, `stress`, `virial`, streaming frames) | `FCHEM-IO-XYZ-{UNIT-AMBIG,COLUMN-MISMATCH,PBC-MISMATCH}` |
| **OPTIMADE JSON (v1.x)** | **Read & Write** (offline/import) | `fchem-io` + `fchem-packs` | JSON:API `structures` payloads + filter generator; zero live network calls inside solver/gym runs; provider-licence gated | `FCHEM-IO-OPTIMADE-{LIC,DISORDER}` |

---

## 1. Constitutional rules for prior art & crate-name alignment

### 1.1 Four non-negotiable engineering rules (`DESIGN`)

1. **Zero foreign runtime dependencies (MOR_CASE E001/E004/B1).** FrankenChemistry ships as pure memory-safe Rust (`#![deny(unsafe_code)]`) whose runtime dependencies are restricted to the owner's Franken suite (`frankensim` V0/V1 leaf + worker-isolated L3, `asupersync` 0.7.0, `frankensqlite`, `frankenscipy`, `franken_networkx`, `frankentorch` `[M]`). Zero C/C++/Fortran/Python FFI, PyO3 bridges, or runtime subprocess calls to RDKit, OpenMM, LAMMPS, Cantera, PySCF, pymatgen, or BoTorch.
2. **Offline test oracle ≠ runtime dependency.** Licence-cleared external tools may execute solely in offline dev/test harnesses (`xtask oracle-*`, golden fixtures in `tests/oracles/`) to validate pure-Rust reimplementations under B6 differential gates. Oracle outputs carry `(tool, version, input_hash)` receipts and never enter runtime packs or `fs-matdb` observations.
3. **Clean-room boundary by licence class:**
   - *Permissive (`MIT`, `BSD-3`, `Apache-2.0`):* Algorithms, schemas, and test vectors may be studied and cleanly reimplemented in idiomatic Rust; allowed in automated offline CI oracles.
   - *Weak copyleft (`LGPL-2.1`, `LGPL-3.0` — GROMACS, OpenMM GPU, xtb, DFTB+, Psi4, ASE):* Allowed **only** as out-of-process offline CLI test oracles. Reimplement strictly from published papers and format specs, never line-by-line translation.
   - *Strong copyleft (`GPL-2.0`, `GPL-3.0` — Open Babel, LAMMPS, OpenCalphad, AmberTools `gaff2.dat`):* Strict clean-room wall. Zero code or parameter-file copying. LAMMPS is restricted to black-box CLI numeric reference runs; Open Babel and OpenCalphad are rejected outright in favor of permissive alternatives (RDKit, pycalphad).
   - *Proprietary / Academic-Only / Non-Commercial (`ORCA`, `COMPASS`, `MACE-OFF23` ASL, `Design-Expert`, `JMP`, `Polymer Genome`, `PoLyInfo`, `SGTE unary`):* **Hard reject** across runtime, bundled data, AND automated CI oracles.
4. **Licence firewall alignment with B5 & X2 (`DESIGN`).** Data packs inherit B5's 4-tier provenance gate, amended per X2 (§0.5, A-23):
   - **`T-OPEN`** (`MIT`, `BSD`, `Apache-2.0`, `CC0`, `CC-BY-4.0` — e.g., OpenFF SMIRNOFF `.offxml`, MARTINI 3, Materials Project): default-admissible with attribution receipt.
   - **`T-SHAREALIKE`** (`CC-BY-SA-3.0/4.0` — e.g., ChEMBL, DFTB+ `mio`/`3ob`): isolated in opt-in, separately packaged crates; never merged into permissive core.
   - **`T-FACTS`** (manually extracted numerical facts from primary peer-reviewed papers with DOI; counsel review required per `OPEN-B7-LIC`; note X2 finding: **NIST WebBook / Standard Reference Data** carries U.S. Secretary of Commerce SRDA copyright and is **not** `T-OPEN`).
   - **`T-QUARANTINE`** (`PoLyInfo`, `MatWeb`, `UL Prospector`, `COMPASS`, `SGTE`, `MACE-OFF23` ASL, unverified datasets like `PolyMetriX` pending audit per X2 A-23): build-time hard refusal in `fchem-packs`.

### 1.2 Crate-name reconciliation across B1–B5 & X1–X5 (`FACT` / `DESIGN`)

| Canonical Crate | B1–B5 Aliases Reconciled | Workspace / Layer | Prior-Art Ownership |
|---|---|---|---|
| `fs-qty`, `fs-evidence`, `fs-matdb`, `fs-blake3`, `fs-obs`, `fs-ivl`, `fs-math` | FrankenSim V0 leaf (`B1` §5.1) | Consumed L1 (zero `asupersync`, zero registry) | Units, `SpeciesId`, `ElementalMatrix`, `verify_conservation`, `Evidence<T>`, `AdmittedColor`, `PropertyClaim`, `FSMATPK` |
| `fs-thermochem` | FrankenSim V1 (`B1` §5.1) | Consumed via `fchem-thermo-bridge` only | NASA-9, Peng–Robinson, NRTL/UNIQUAC, Arrhenius/Troe, GRI-Mech 3.0, IF97, transport |
| `franken_networkx`, `frankenscipy`, `frankensqlite`, `frankentorch` (`[M]`) | Suite primitives (`B1` X-B1-7/8) | Consumed by path/pin (`asupersync` 0.7.0 unified) | `fnx-algorithms` (`is_isomorphic`, `minimum_cycle_basis`), `fsci-{constants,linalg,spatial,special,integrate,opt,fft}`, `fsqlite`, `ft-autograd` |
| `fchem-elements`, `fchem-formula` | Identical in `B1`/`B2` | Main L0–L1 | IUPAC/CIAAW atomic weights (sourced pack), formula → `ElementalMatrix` |
| `fchem-molgraph` | `B2` `fchem-graph`; `B5` `fchem-mol` | Main L1 | Molecular graph, canonicalization, rings (`fnx-algorithms`), valence, stereo, SMARTS |
| `fchem-polymer`, `fchem-formulation` | `B1`/`B4` | Main L1 | BigSMILES repeat units, MWD, network descriptors; exact mass-simplex + mixture DOE |
| `fchem-io` | Focused L1 codec crate (split from `fchem-molgraph`/`fchem-polymer`) | Main L1 | OpenSMILES, BigSMILES, CTfile mol/SDF (V2000/V3000), CIF (1.1/2.0), XYZ/extXYZ, OPTIMADE JSON |
| `fchem-registry` (+ B4 `specimen`/`durability`) | `B1` `fchem-registry`, `B4` logical modules | Main L1 | Content-addressed `StructureRef`, `SpecimenRef`, ordered `ExposureHistory`, durability endpoint adapters |
| `fchem-claim` | Unifies `B1` `fchem-claim`, `B2` `fchem-ladder`, `B5` `fchem-provenance` (`X3`/`X5`) | Main L1 | `SlotClaim`, `UseClass`, sealed `Color`/`AdmittedColor` derivation, 4-tier licence tags, RAG |
| `fchem-packs`, `fchem-thermo-bridge` | `B5` `fchem-corpus`; `B1` §5.2 | Main L1 | `FSMATPK` export, FF/GC packs, licence & no-laundering linter; sole `fs-thermochem` importer + Cantera YAML |
| `fchem-gc`, `fchem-network`, `fchem-meso`, `fchem-md` | `B2` R1a, R1b, R2, R3 (`B1` `fchem-rung-*`) | Main L2–L3 (`Cx`-free via `&mut dyn Checkpoint`, `X5`) | GC packs, Flory–Stockmayer/Macosko–Miller/kMC, cellular/composite/migration/tack adapters, classical MD |
| `[M] fchem-cg`, `fchem-qm`, `fchem-mlip`, `fchem-phasefield` | `B2` post-M12 moonshots (own portfolio cap, `X3`) | Main `[M]` | Deferred CG, semi-empirical QM, `frankentorch` MLIP, phase-field |
| `fchem-protocol`, `fchem-arena`, `fchem-gym`, `fchem-ir`, `fchem-fsim-client`, `fchem-ledger`, `fchem-runtime`, `fchem-cli`, `fchem-mcp`, `annex/fchem-gymnasium` | Identical in `B1`/`B3` | Main L4–L6 (MCP subprocess until `fastmcp_rust` > `=0.6.2`) | Protocols, requirements, BO/VOI orchestration over `fs-bo`/`fs-voi`/`fs-race`, single `asupersync::Cx` |
| `workers/fsim-worker/` (`fchem-fsim-worker`, `fchem-laws`) | `B1` H-B1-E (`X2`/`X3`/`X5` confirmed `fs-material` pulls `asupersync`) | Separate worker workspace until RECONV | Batched continuum execution over `fs-material` (`visco`, `thermovisco`, `phase::composite`, `crystallization`, `coating`), `fs-porous`, `fchem-laws` |

---

## 2. Detailed family-by-family prior-art survey

### 2.1 Cheminformatics: RDKit, Open Babel, OpenSMILES, InChI, SELFIES

- **Verified licences (`FACT [web]`):** RDKit **BSD-3**; Open Babel **GPL-2.0**; OpenSMILES spec (`opensmiles.org`) **GFDL-1.2** (implement grammar cleanly; do not copy spec prose into MIT/Apache docs); InChI (`IUPAC-InChI/InChI`) **MIT** starting at v1.07 (earlier versions LGPL/custom); SELFIES (`aspuru-guzik-group/selfies`) **Apache-2.0**.
- **Adopt as spec/format (`DESIGN`):** OpenSMILES grammar as canonical small-molecule line notation; RDKit's ordered sanitization pipeline contract (valence check → Kekulization/aromaticity → SSSR/rings → H reconciliation → stereo perception), tightened to fail closed on invalid valences; SMARTS pattern subset for `fchem-gc` functional groups and SMIRNOFF force-field typing.
- **Reimplement natively (`DESIGN`):** `fchem-molgraph` (atom/bond graph, charges, isotopes, tetrahedral & E/Z stereo, Hückel aromaticity + blossom/augmenting-path Kekulization, Morgan/Weininger canonical ordering + BLAKE3 identity, VF2 SMARTS matcher) and `fchem-io` (OpenSMILES + CTfile V2000/V3000). **Suite reuse (`FACT`, B1 X-B1-8):** Consume `franken_networkx::fnx-algorithms` (`is_isomorphic`, `cycle_basis`, `minimum_cycle_basis`) rather than rewriting graph isomorphism/cycle basis.
- **Offline test oracle only (`DESIGN`):** **RDKit (BSD-3)** as primary differential oracle in `xtask oracle-chem` (canonical SMILES permutation invariance, ring perception, aromaticity, and SMARTS match parity across ≥5,000 monomer/PCM/additive molecules). **InChI v1.07+ (MIT)** as secondary offline CLI oracle to flag tautomer/protonation collisions during `fchem-registry` curation tests.
- **Reject (`DESIGN`):** **Open Babel** (GPL-2.0 copyleft contamination + historically permissive 3D bond-guessing `[U]` incompatible with fail-closed provenance); **native Rust InChI rewrite** (complex version-coupled C tautomer engine `[U]` that still cannot represent stochastic polymers — keep external `inchi_key` solely as an unverified alias string on `IngredientRef`); **SELFIES** as primary representation (silently truncates/repairs overflowing valences to force syntactic validity `[U]`, violating conservation and refusal invariants).

### 2.2 Molecular Dynamics: OpenMM, LAMMPS, GROMACS, HOOMD-blue

- **Verified licences (`FACT [web]`):** OpenMM **MIT** (core API, Reference, CPU, Python) + **LGPL** (CUDA/OpenCL); LAMMPS **GPL-2.0**; GROMACS **LGPL-2.1** (≥v4.6); HOOMD-blue **BSD-3**.
- **Adopt as spec/format (`DESIGN`):** OpenMM's separation of System (topology/forces), Integrator, Context/State, and double-precision deterministic Reference path; standard periodic triclinic cell matrix $\mathbf{H}$, minimum-image convention, SPME electrostatics, Verlet skin neighbor lists, SHAKE/RATTLE constraints, Bussi–Donadio–Parrinello CSVR thermostat (`[U]`), Parrinello–Rahman / MC barostat, and extXYZ trajectory exchange (§3.4).
- **Reimplement natively (`DESIGN`):** `fchem-md` (R3, M6–M15, gated on B2 β3 & K2): compact, `Cx`-free pure-Rust classical MD engine targeted solely at 3k–50k atom condensed-phase organic liquids & polymer segments (X3-confirmed primary slot **W3** small-molecule $D(T>T_g)$, plus **W1** CED/$\delta$/$\chi$ and gated **W2** $\Delta T_g$ pilot):
  - Velocity Verlet (NVE), Langevin / Bussi CSVR (NVT), MC & Parrinello–Rahman barostat (NPT).
  - Parallel cell-linked Verlet lists (mandatory per B2 X-B2-1 Amdahl finding), LJ 12-6 + analytical dispersion tail corrections (`[U]`), Lorentz–Berthelot & geometric combining rules, SPME via `frankenscipy::fsci-fft` (verified against direct Ewald sum), harmonic bonds/angles, Fourier & Ryckaert–Bellemans torsions, 1-4 scaling (OPLS 0.5/0.5 & OpenFF 0.5/0.8333), SHAKE/RATTLE for X–H bonds (2 fs step).
  - Cooperative cancellation via `&mut dyn Checkpoint` (B1 I-2 + X5; zero `asupersync` dependency in `fchem-md`) and fixed-order force-reduction trees for thread-partition determinism (B2 §5.6).
- **Offline test oracle only (`DESIGN`):** **OpenMM MIT Reference/CPU** as primary single-point energy/force/virial (`<1e-6` rel. `TARGET`), NVE drift, and NPT n-alkane/ester density oracle. **LAMMPS (GPL-2.0)** strictly as an isolated black-box CLI oracle for amorphous polymer compression/annealing protocols (`[U]`) and TraPPE parity (zero source inspection!). **GROMACS (LGPL-2.1)** optional secondary transport check.
- **Reject (`DESIGN`):** Porting **LAMMPS/GROMACS** code (GPL/LGPL + multi-million-line C++/MPI monoliths); **HOOMD-blue** architecture (GPU hard-particle/colloid focus `[U]`, irrelevant to M0–M12 polymer PME; revisit only for `[M] fchem-cg`); GPU/CUDA/Metal kernels before CPU `fchem-md` clears B2 K1/K2; all-atom MD for 1 Hz DMA, compression set, or multi-year aging (3×10⁶–10¹⁴× time-scale deficit, B2 §2.3).

### 2.3 Force Fields: GAFF/GAFF2, OPLS-AA, TraPPE, MARTINI, COMPASS, ReaxFF (+ OpenFF)

- **Verified licences (`FACT [web]`):** **OpenFF / SMIRNOFF** (`openff-forcefields`, e.g., Sage) **CC-BY-4.0**; **MARTINI 3** (`marrink-lab` / `Martini-Force-Field-Initiative`) **Apache-2.0**; **GAFF / GAFF2** (`gaff2.dat` in AmberTools) **GPL-2.0+** (core AMBER proprietary); **OPLS-AA** academic papers open, **OPLS3e/OPLS4** **Proprietary (Schrödinger)**; **TraPPE** UMN academic database (`© Regents of UMN`, MCCCS-MN **GPL**, commercial redistribution requires UMN check `OPEN-B7-LIC`); **ReaxFF** mixed paper SIs / SCM AMS **Proprietary** / LAMMPS **GPL-2.0**; **COMPASS** **Proprietary (Dassault Systèmes / BIOVIA)**.
- **Adopt as spec/format (`DESIGN`):** **SMIRNOFF (`.offxml`)** direct chemical-perception parameter format (CC-BY-4.0) — assigns parameters directly via ordered SMARTS patterns instead of brittle indirect atom-typing tables; Class I additive + TraPPE united-atom functional forms.
- **Reimplement natively (`DESIGN`):** SMIRNOFF SMARTS perception engine + Class I / united-atom evaluators in `fchem-md`, loading all parameter tables strictly as licence-audited `fchem-packs` bundles (starting with OpenFF Sage `CC-BY-4.0` and, once UMN-cleared, TraPPE-UA). **Partial charges (`OPEN-B7-CHG` / B2 O2):** Without runtime QM, support fixed functional-group library charges (TraPPE/OPLS-style) plus pure-Rust QEq / OpenFF NAGL-style graph charges explicitly capped at `UseClass::Prior` (`discrepancy = +∞`) until benchmarked against offline AM1-BCC/RESP.
- **Offline test oracle only (`DESIGN`):** **OpenFF Toolkit + OpenMM** to verify exact SMIRNOFF typing priority and energies; **AmberTools/GAFF2 + OpenMM** (GPL-isolated CLI) for comparative density/conformer benchmarks only (never bundle `gaff2.dat`); **MARTINI 3** (Apache-2.0) for future `[M] fchem-cg`.
- **Reject (`DESIGN`):** **COMPASS** & **Schrödinger OPLS3e/4** (strictly proprietary — zero use even as oracle); **bundling `gaff2.dat`** (GPL provenance when CC-BY-4.0 OpenFF Sage replaces it cleanly); **ReaxFF** (severe functional-group non-transferability, 0.1–0.25 fs step + dynamic QEq 10–50× overhead `[U]`, poor polyurethane hydrolysis barriers); **MARTINI** in M0–M12 (loses atomistic urethane H-bonding `[U]`, deferred to `[M] fchem-cg`).

### 2.4 Electronic Structure: xtb/GFN2-xTB, DFTB+, PySCF, Psi4, ORCA

- **Verified licences (`FACT [web]`):** **xtb / GFN2-xTB** **LGPL-3.0**; **DFTB+** **LGPL-3.0**, with Slater-Koster **`mio`/`3ob`** parameter sets on `dftb.org` under **CC-BY-SA-4.0** (ShareAlike!); **PySCF** **Apache-2.0**; **Psi4** **LGPL-3.0**; **ORCA** **Proprietary / Free-for-Academic-Only EULA** (excludes commercial & military use; commercial via FACCTs).
- **Adopt as spec/format (`DESIGN`):** extXYZ for geometry/energy/gradient/charge interchange with offline QM oracles; open `Basis Set Exchange` JSON schema (`[U]`) if `[M] fchem-qm` opens post-M12.
- **Reimplement natively (`DESIGN`):** **Zero native QM code in M0–M12.** B2 §2.5 (arithmetic verified X3 row 21) proved ±2–3 kcal/mol barrier error causes 28–154× rate error at 300 K, while moisture uptake and autocatalysis co-control coating hydrolysis. Only post-M12 (`[M] fchem-qm`), if `OPEN-B7-CHG` fails W3 diffusivity, consider a clean-room semi-empirical tight-binding / charge kernel using `fsci-linalg::eigh` (never full Gaussian DFT).
- **Offline test oracle only (`DESIGN`):** **PySCF (Apache-2.0)** as primary offline reference for oligomer torsion scans and ESP/RESP partial-charge benchmarks; **xtb (LGPL-3.0, CLI)** for fast conformer/charge sanity checks; **Psi4 (LGPL-3.0)** optional secondary (SAPT interaction checks `[U]`).
- **Reject (`DESIGN`):** **ORCA** (**hard ban** even from dev/CI oracles due to academic-only EULA); bundling **DFTB+ `mio`/`3ob`** in core packs (`CC-BY-SA-4.0` ShareAlike → `T-SHAREALIKE` quarantine only); native Rust DFT/HF/CCSD(T) (decades of effort, wrong accuracy/cost ratio for both flagships).

### 2.5 Machine Learning Interatomic Potentials: MACE, NequIP, ANI

- **Verified licences (`FACT [web]`):** **MACE (`ACEsuit/mace`)** code & **`MACE-MP-0`** foundation weights **MIT**, whereas **`MACE-OFF23`** (organic weights!) & `MACE-OMAT-0` use the **Academic Software License (ASL — non-commercial only!)**; **NequIP (`mir-group/nequip`)** **MIT**; **TorchANI (`aiqm/torchani`)** **MIT** (ANI-2x training dataset licences require audit, `OPEN-B7-MLIP`).
- **Adopt as spec/format (`DESIGN`):** extXYZ (`energy`, `forces`, `stress`, `config_type`) dataset schema; Behler–Parrinello/ANI local symmetry functions & MACE higher-order equivariant body-order patterns; ensemble/committee force-variance OOD detection mapped to `fs-evidence::DiscrepancyModel` (`FCHEM-MLIP-OOD`).
- **Reimplement natively (`DESIGN`):** **Zero native MLIP in M0–M12.** B2 killed H-B2-C: MLIPs remain 10–100× slower than Class I MD on CPU (`[U]`), cannot reach 1 Hz DMA or aging, and `frankentorch` is 0.1.0 (E035) with `ft-autograd` `create_graph` untested for force-matching (B2 §7; X3 row 17). Post-M12 `[M] fchem-mlip` runs inference/training on `frankentorch` CPU using exclusively self-generated or `T-OPEN` PySCF/QCArchive data.
- **Offline test oracle only (`DESIGN`):** **TorchANI (MIT)** and **MACE (`MACE-MP-0` MIT weights / code only)** to benchmark `frankentorch` gradient correctness and small-cluster energy/force accuracy.
- **Reject (`DESIGN`):** **`MACE-OFF23` / `MACE-OMAT-0` weights** (**hard ban** — ASL non-commercial licence); Python/PyTorch/`e3nn` runtime dependency; foundation MLIPs as substitutes for calibrated mesoscale/continuum physics (also require explicit dispersion corrections for polymer density `[U]`).

### 2.6 Thermochemistry & Kinetics: Cantera, RMG

- **Verified licences (`FACT [web]`):** **Cantera (`Cantera/cantera`)** **BSD-3**; **RMG-Py (`ReactionMechanismGenerator/RMG-Py`)** **MIT / X11** (optional external solvers like DASPK carry separate terms).
- **Adopt as spec/format (`DESIGN`):** **Cantera YAML** (`phases`, `species`, `NASA7`/`NASA9`, elementary/three-body/Troe falloff reactions) for external mechanism interchange; exact thermodynamic consistency ($k_r = k_f / K_c(T)$) enforcing detailed balance (B6 invariant); RMG's functional-group reaction-family metadata pattern (`[U]`) for indexing comparative polymer-degradation mechanism cards in B4 `durability`.
- **Reimplement natively (`DESIGN`):** **Consume `fs-thermochem` (V1) via `fchem-thermo-bridge` — ZERO duplication (`FACT`, B1 §5.1–5.2).** `fs-thermochem` (113,871 lines, zero `asupersync`) already provides NASA-9, Peng–Robinson, NRTL/UNIQUAC, modified Arrhenius & Troe kinetics, GRI-Mech 3.0, IF97, transport, and `fs-qty::verify_conservation`. Build only: (1) a pure-Rust **Cantera YAML importer/exporter** in `fchem-thermo-bridge` (failing closed `FCHEM-THERMO-UNSUPPORTED` on unsupported rate forms); (2) condensed-phase cure (Kamal–Sourour) & comparative hydrolysis/oxidation kinetics as **`constitutive-v1` data cards** integrated via `fsci-integrate` (`BDF`/`Radau`), strictly respecting MR47.
- **Offline test oracle only (`DESIGN`):** **Cantera (BSD-3)** as primary differential oracle for `fs-thermochem` ($C_p/H/S < 10^{-10}$ rel. `TARGET`, detailed balance, equilibrium, batch reactor ODEs); **RMG-Py (MIT)** strictly for gas-phase/blowing-agent sanity orders of magnitude.
- **Reject (`DESIGN`):** Rewriting `fs-thermochem` primitives; **RMG automatic gas-phase mechanism generation** for solid-state polymer aging (ideal-gas radical pyrolysis physics `[U]` misses water plasticization, diffusion, and autocatalysis).

### 2.7 CALPHAD: OpenCalphad, pycalphad

- **Verified licences (`FACT [web]`):** **OpenCalphad (`sundmanbo/opencalphad`)** **GPL-3.0-or-later**; **pycalphad (`pycalphad/pycalphad`)** **MIT**; **TDB (`.tdb`) format** open text convention (Thermo-Calc origin); **SGTE Pure Element / Unary Database (`unary50.tdb`/`PURE5`)** **copyrighted by SGTE** — free personal download does **not** permit bundling or redistribution!
- **Adopt as spec/format (`DESIGN`):** `.tdb` grammar subset (ELEMENT, PHASE, CONSTITUENT, Redlich–Kister / Compound Energy Formalism `G(...)`) documented solely as a deferred `[F]` target if metallic/ceramic/salt-hydrate alloys enter future scope.
- **Reimplement natively (`DESIGN`):** **Zero CALPHAD code in M0–M12.** Flagship A organic PCM melting/crystallization runs on worker-side `fs-material::phase::{composite,crystallization}` with measured DSC $h(T)$ curves; organic polymer/plasticizer mixing uses NRTL/UNIQUAC (`fs-thermochem`) + Flory–Huggins $\chi$ (`fchem-meso`). Any future `[F] fchem-calphad` would use `fsci-linalg`/`fsci-opt` convex-hull + constrained Newton Gibbs minimization with zero bundled SGTE files.
- **Offline test oracle only (`DESIGN`):** **pycalphad (MIT)** only if a future `[F]` CALPHAD lane is opened, tested against open non-SGTE synthetic TDBs.
- **Reject (`DESIGN`):** **OpenCalphad** (GPL-3.0 Fortran; MIT `pycalphad` dominates as oracle); bundling **SGTE `.tdb`** files (`T-QUARANTINE`); shoehorning polymer–plasticizer Flory–Huggins chain-entropy physics into metallic Redlich–Kister sublattices (`[U]`).

### 2.8 Materials Data & Infrastructure: pymatgen, ASE, Materials Project, OPTIMADE, CIF, matminer

- **Verified licences (`FACT [web]`):** **pymatgen** **MIT**; **ASE** **LGPL-2.1+**; **Materials Project** **CC-BY-4.0**; **OPTIMADE** spec **CC-BY-4.0** (`optimade-python-tools` **MIT**; individual federated databases retain independent licences); **CIF 1.1/2.0** IUCr open specification; **matminer** **Modified BSD**.
- **Adopt as spec/format (`DESIGN`):** CIF 1.1/2.0 (PCM crystal polymorphs, inorganic fillers like BN/$\text{Al}_2\text{O}_3$/$\text{SiO}_2$), extXYZ, OPTIMADE v1.x JSON/filter schema (§3), Materials Project CC-BY-4.0 (`T-OPEN`, tagged `Color::Estimated` when DFT-computed, never `Validated`!), and matminer's citation-bearing featurizer trait pattern (`[U]`).
- **Reimplement natively (`DESIGN`):** Native CIF, extXYZ, and OPTIMADE JSON codecs + affine symmetry-operation expansion (`fsci-linalg`) in `fchem-io`; attribution-preserving ingestion + per-provider licence allow-list in `fchem-packs`; polymer/formulation featurizers in `fchem-gc`.
- **Offline test oracle only (`DESIGN`):** **pymatgen (MIT)** primary offline oracle for CIF parsing, symmetry expansion, and reduced formula; **ASE (LGPL-2.1+, CLI)** secondary oracle for extXYZ headers and periodic wrapping.
- **Reject (`DESIGN`):** Runtime Python coupling; blind OPTIMADE queries without per-provider licence firewall (`FCHEM-IO-OPTIMADE-LIC`); inorganic crystal featurizers (matminer Magpie/Voronoi) for amorphous crosslinked PU; laundering DFT entries as `Validated` (B2 K3 / B1 G-B1-5).

### 2.9 Polymer Informatics: Polymer Genome, PoLyInfo, BigSMILES (+ RadonPy, PolyMetriX)

- **Verified licences (`FACT [web]`):** **BigSMILES** open spec / Olsen Lab tools **MIT / BSD-3**; **PoLyInfo (NIMS MatNavi)** **Restricted NIMS ToS** (explicitly prohibits mass downloading, scraping, and redistribution); **Polymer Genome (Ramprasad / Matmerize)** **Proprietary / Academic Web Terms**; **RadonPy** **BSD-3** code (`data/PI1070.csv` in-repo, X2 A-24); **PolyMetriX** **MIT** code, **dataset licence unverified (`[U]`, X2 A-23)**.
- **Adopt as spec/format (`DESIGN`):** **BigSMILES** (`{...}`, `[$]`, `[<]`, `[>]`, end groups) as the stochastic topological backbone inside B4's richer `PolymerSpec` + `NetworkModel` + `FormulationSpec` + `ProcessRoute` records (BigSMILES alone omits MWD, stoichiometry, conversion, and aging history `[U]`); **RadonPy** multi-stage amorphous equilibration sequence (`[U]`) as a declarative `ProtocolCard`.
- **Reimplement natively (`DESIGN`):** Pure-Rust BigSMILES parser, descriptor-compatibility validator, and canonicalizer (`fchem-polymer`, `fchem-io`); externalized, licence-audited van Krevelen & Bicerano GC engine (`fchem-gc`, zero hard-coded tables per B2 §5.5); Flory–Stockmayer, Macosko–Miller ($w_\text{sol}, \nu_e, p_s^*$), DiBenedetto, Fox/Gordon–Taylor, and non-ideal kinetic Monte Carlo `ModelBracket` (`fchem-network`, B2 O4).
- **Offline test oracle only (`DESIGN`):** **Olsen Lab BigSMILES parser (MIT/BSD-3)** for grammar conformance; **RadonPy (BSD-3)** solely as an offline amorphous-polymer MD protocol benchmark.
- **Reject (`DESIGN`):** **PoLyInfo** bulk ingest/scraping (`T-QUARANTINE`); **Polymer Genome** scraping/API dependency (proprietary black-box); **PolyMetriX dataset** until upstream licence & zero-PoLyInfo provenance are verified (`OPEN-B7-POLYMETRIX`); plain monomer SMILES as polymer/network identity (violates B4).

### 2.10 Formulation & Design of Experiments (DOE) Tools

- **Verified licences (`FACT [web]`):** **Design-Expert (Stat-Ease)** **Proprietary**; **JMP (SAS)** **Proprietary**; **BoTorch (Meta)** **MIT**; **Ax (Meta)** **MIT**; **BayBE (Merck KGaA)** **Apache-2.0**; **EDBO / EDBO+ (Doyle Lab)** **MIT** (web-app notes separate); **Optuna** **MIT**; **scikit-optimize (`skopt`)** **BSD-3**; **pyDOE3** **BSD-3**.
- **Adopt as spec/format (`DESIGN`):** Classical constrained mixture-simplex DOE math (Scheffé canonical polynomials, Simplex-Lattice, Simplex-Centroid, McLean–Anderson **Extreme Vertices** for $L_i \le x_i \le U_i, \sum x_i = 1$, and **D-/I-optimal** coordinate exchange `[U]`); **BayBE's** formulation-space design (simplex constraints + chemical-descriptor encoding of categorical ingredients + process-crossed factors + batch Pareto acquisition `qLogNEHVI` `[U]`); **FrankenSim's** `fs-bo`, `fs-voi` (`ActionKind::Test`), `fs-race`, and `fs-surrogate` (`FACT`, B3 §3.2).
- **Reimplement natively (`DESIGN`):**
  - `fchem-formulation`: exact rational/decimal mass-simplex closure check (B4: never silently normalize away balance errors), Extreme-Vertices polytope enumerator (for $q \le 12$ ingredients + NCO/OH ratio bounds), Fedorov/coordinate-exchange D-/I-optimal design generator (`fsci-linalg` rank-1 Cholesky/QR) exporting bench-ready 12–36 coupon lab matrices, and constrained LHS.
  - `fchem-gym` (over `fs-bo`/`fs-voi`/`fs-race`): chemistry-kernel GP (Matérn-5/2 over `fchem-gc`/`fchem-network` descriptors + categorical Tanimoto/Gower + process variables), hard stoichiometric/viscosity feasibility masks, and multi-fidelity VOI evidence purchase choosing between R1/R2 screens, R3 MD, and wet-lab coupons/assays (B3 H-B3-F).
- **Offline test oracle only (`DESIGN`):** **BayBE (Apache-2.0)** & **BoTorch/Ax (MIT)** for GP posterior, constrained simplex acquisition, and Pareto regret parity; **pyDOE3 (BSD-3)** for classical factorial/RSM/LHS matrices.
- **Reject (`DESIGN`):** **Design-Expert & JMP** (proprietary — zero runtime or CI oracle use; core mixture-DOE statistics is public textbook math `[U]`); **Optuna / skopt** as primary mixture optimizer (poor native linear-equality simplex & chemical-kernel handling `[U]`); fixed finite-grid **EDBO** assumption for continuous simplex formulations; **RL/PPO** formulation steps (B3 H-B3-B kill).

---

## 3. Interoperability formats specification (`DESIGN`)

All five mandatory formats live in **`fchem-io`** (main workspace L1, zero `asupersync`, `#![deny(unsafe_code)]`), delegating semantics to `fchem-elements`, `fchem-formula`, `fchem-molgraph`, `fchem-polymer`, and `fchem-claim`. Every codec enforces deterministic serialization, explicit lossy boundaries, and fail-closed `FCHEM-IO-*` refusals.

### 3.1 SMILES and BigSMILES

- **Direction:** **Read & Write** (core).
- **Subset:** Full OpenSMILES organic subset + bracket atoms (isotope, `@`/`@@`, H-count, formal charge, atom-class), bond orders (`-`, `=`, `#`, `$`, `:`), rings `1`–`9` & `%10`–`%99`, E/Z `/` `\`, disconnected fragments `.` (kept explicit as multi-component graph/formulation, never silently merged); plus BigSMILES `{[desc] repeat_units; end_groups [desc]}` with `[$]`, `[<]`, `[>]`, indexed descriptors (`[$1]`, `[<2]`), nested graft/block objects, and ladder/network annotations.
- **Identity & lossy boundary:** `fchem-molgraph` / `fchem-polymer` emit canonical OpenSMILES/BigSMILES + BLAKE3 `StructureRef`. Explicitly **non-authoritative** for 3D coords, MWD ($M_n, M_w, \text{Đ}$), NCO/OH index, cure state, or exposure history (produces `IngredientRef` / `PolymerSpec.topology` only, per B4).
- **Refusals:** `FCHEM-IO-SMILES-SYNTAX` (malformed grammar), `FCHEM-IO-SMILES-VALENCE` (impossible valence or non-kekulizable aromatic ring — zero silent repair), `FCHEM-IO-SMILES-STEREO-AMBIG` (contradictory/unspecified stereo in strict mode; default preserves explicit `UnknownStereo`), `FCHEM-IO-BIGSMILES-DESC` (unmatched `[<]`/`[>]` or empty stochastic object).

### 3.2 mol / SDF (CTfile V2000 & V3000)

- **Direction:** **Read & Write**.
- **Subset:** Read V2000 (atom/bond blocks, 2D/3D flag, wedge/hash stereo, `M  CHG`/`ISO`/`RAD`) and V3000 (`M  V30` counts/atoms/bonds/collections, enhanced stereo, polymer Sgroups) plus multi-record `$$$$` SDF streams. Write defaults to **V3000** when >999 atoms/bonds or using V3000 features; optional explicit **V2000** when within legacy limits.
- **Epistemic quarantine (`DESIGN`, B1/B5):** SDF property blocks (`> <FIELD>`) routinely lack units, protocols, uncertainty, and licences. `fchem-io` stores them exclusively as **`UntrustedSdMetadata(BTreeMap<String, String>)`**; promotion to `PropertyClaim` / `ObservationRecord` requires an explicit typed mapping schema audited by `fchem-packs`. Direct writes into `fs-matdb` are structurally blocked.
- **Refusals:** `FCHEM-IO-SDF-V2000-OVERFLOW` (>999 atoms/bonds requested as V2000), `FCHEM-IO-SDF-QUERY-FEATURE` (query bonds `4`–`8` or Markush R-groups when physical molecule required), `FCHEM-IO-SDF-SGROUP-UNMAPPED` (ambiguous polymer Sgroup).

### 3.3 CIF (IUCr STAR / CIF 1.1 & 2.0)

- **Direction:** **Read & Write** (crystal subset for organic PCM polymorphs and inorganic fillers).
- **Subset:** Full IUCr STAR lexer covering CIF 1.1 (`data_`, `loop_`, `;` multiline, `?`/`.`) and CIF 2.0 UTF-8 / list-table syntax; parses `_cell_*` (capturing parenthesized uncertainties like `4.952(3)` as explicit intervals!), `_space_group_symop_operation_xyz`, IT/Hall/H–M symbols, `_atom_site_*`, and occupancy; native affine symmetry expansion + site deduplication via `fsci-linalg` (verified against `pymatgen` oracle). Writes canonical P1 or reduced CIF 1.1 with explicit `_audit_creation_method` provenance header.
- **Refusals:** `FCHEM-IO-CIF-DISORDER` (partial occupancy `< 1.0 - eps` or disorder groups without explicit ordered-supercell policy), `FCHEM-IO-CIF-MISSING-SYMOPS` (absent symops + unrecognized space-group symbol — never silently assumes `P 1`), `FCHEM-IO-CIF-CELL-INVALID` ($\det \mathbf{H} \le 0$ or invalid cell angles).

### 3.4 XYZ and extXYZ

- **Direction:** **Read & Write** (core atomistic trajectory and offline-oracle exchange).
- **Subset:** Standard XYZ + ASE/libAtoms extXYZ key-value header (`Lattice="9 floats"`, `pbc="T T T"`, `Properties=...`, `energy`, `forces`, `stress`, `virial`, `time_fs`, `temperature_k`, `pressure_bar`, `config_type`) + FrankenChemistry provenance keys (`fchem_units`, `fchem_rung`, `fchem_hash`). Streaming multi-frame iterator for multi-GB `fchem-md` runs; lossless conversion to/from internal binary checkpoint codec (`FCHEMTRJ`).
- **Refusals:** `FCHEM-IO-XYZ-UNIT-AMBIG` (energy/forces/stress present without `fchem_units` or caller-pinned unit convention — eliminates silent eV vs. kcal/mol bugs), `FCHEM-IO-XYZ-COLUMN-MISMATCH` (row disagrees with `Properties` or `NaN`/`Inf`), `FCHEM-IO-XYZ-PBC-MISMATCH` (periodic `T` without valid `Lattice`).

### 3.5 OPTIMADE JSON (v1.x)

- **Direction:** **Read (Import) & Write (Export)** — **strictly offline/import-stage** (zero live HTTP calls inside solver or gym loops).
- **Subset:** Parses `GET /v1/structures` JSON:API payloads (`elements`, `chemical_formula_reduced`, `lattice_vectors`, `cartesian_site_coordinates`, `species_at_sites`, `species`, `dimension_types`, `meta.provider`); generates OPTIMADE filter strings for reproducible `fchem-cli ingest optimade` harvests logged with URL + BLAKE3 digest; exports 0D molecules and 3D crystals with `_fchem_*` provenance extension keys (`[U]`).
- **Refusals:** `FCHEM-IO-OPTIMADE-LIC` (provider prefix absent from explicit `ProviderLicenseMap` mapping into `T-OPEN` / opt-in `T-SHAREALIKE`), `FCHEM-IO-OPTIMADE-DISORDER` (partial `concentration` or `vacancy` sites unless explicitly opted into disordered metadata-only storage).

### 3.6 Secondary format bridges

- **`FSMATPK` / `FSMODPK` / `constitutive-v1` (`FACT`, B1 §5.4):** Native runtime IPC boundary to `workers/fsim-worker/`; computed packs always carry empty `ObservationDataset` so `fs-matdb` bars `Validated`.
- **Cantera YAML (`DESIGN`, §2.6):** Read/write adapter in `fchem-thermo-bridge` targeting `fs-thermochem`.
- **CALPHAD `.tdb` (`DESIGN`, §2.7):** Deferred to `[F]`; zero code in M0–M12.

---

## 4. Minimum native pure-Rust implementations per flagship (`DESIGN`)

Aligned with B2's middle-out parameter-slot ladder (H-B2-E, amended X3) and B1's process airlock (H-B1-D/E, amended X2/X5), each flagship's minimum bill of materials separates native Rust crates from consumed suite/FrankenSim primitives and explicit exclusions.

### 4.1 Flagship A — Cooling viscoelastic foam with PCM

| Rung / Layer | Minimum Native Pure-Rust Implementation | Owning Crate | Consumed from Suite / FrankenSim |
|---|---|---|---|
| **R0 — Identity & IO** | OpenSMILES & BigSMILES for PU precursors (polyol, MDI/TDI, extender, additives) & PCM core/shell; exact mass-simplex `FormulationSpec` (dry-solids + PCM wt%/vol%); ordered `ProcessRoute` & `SpecimenRef` (foam density, open-cell fraction, skin/cut orientation, **thermal recharge history** per B4). | `fchem-elements`, `fchem-formula`, `fchem-molgraph`, `fchem-polymer`, `fchem-formulation`, `fchem-io`, `fchem-registry` | `fs-qty` (`Qty`, `ElementalMatrix`, `verify_conservation`), `fs-blake3`, `fnx-algorithms` |
| **R1a — GC** | SMARTS matcher + audited van Krevelen / Bicerano data packs for PU matrix $T_g$ (slow-recovery window near skin $T$), $\rho_s$, $c_p$, Hansen $\delta_d/\delta_p/\delta_h$ (PCM–PU compatibility). | `fchem-gc`, `fchem-packs` | `fs-evidence` (`Color::Estimated`, `DiscrepancyModel`) |
| **R1b — Network** | Flory–Stockmayer gel point, Macosko–Miller ($\nu_e, M_c, w_\text{sol}$), affine/phantom $E_\text{rubbery}$, DiBenedetto $T_g(p)$, and non-ideal kMC `ModelBracket` (B2 O4). | `fchem-network` | `fsci-linalg`, `fsci-special` |
| **R2 — Mesoscale** | **(a) Cellular:** Gibson–Ashby scaling ($E_\text{foam}/E_s = C_1(\rho^*/\rho_s)^2$, $\rho^*\to\rho_s$ solid limit); **(b) Composite thermal/effusivity:** Maxwell–Eucken & Hashin–Shtrikman bounds for $k_\text{eff}$, effusivity $e_\text{eff}=\sqrt{k_\text{eff}\rho_\text{eff}c_{p,\text{eff}}}$, semi-infinite skin-contact $T_\text{contact}$ & buffering-time model (B2 β5); **(c) Bleed prior:** Flory–Huggins $\chi$ from $\Delta\delta$. | `fchem-meso` (closed forms + worker drivers) | **Worker-side `fs-material`** (`workers/fsim-worker/`): `phase::composite::PcmComposite`, `phase::crystallization` (Nakamura supercooling/recharge), `visco::GeneralizedMaxwell` + WLF `TemperatureShiftModel`, `fs-conduction` 1D enthalpy solver |
| **R3 — MD (Gated)** | United-atom classical MD (`TraPPE-UA`/`OpenFF`) **only** for W1 (PCM–matrix $\chi$) and W3 (PCM diffusivity through shell/matrix above $T_g$), gated on K1/K2. PCM melting/latent heat $h(T)$ uses **measured DSC data** (W7: data wins, X3 §2.2), never MD. | `fchem-md` (`Cx`-free) | `fsci-fft`, `fsci-spatial`, `fs-matdb` (measured DSC/Prony anchors) |
| **L4–L5 — Protocols & DOE** | Protocol cards for virtual DSC (with recharge cycle), virtual skin-touch flux transient, virtual DMA/creep recovery; Extreme-Vertices / D-optimal mixture-simplex DOE + multi-objective constrained BO over `(polyol blend, index, PCM wt%, foam density)`. | `fchem-protocol`, `fchem-arena`, `fchem-formulation`, `fchem-gym`, `fchem-fsim-client` | `fs-bo`, `fs-voi`, `fs-race`, `fs-surrogate`, `asupersync` (`fchem-runtime`) |

**Explicitly excluded for Flagship A:** No QM/DFT/xtb, no MLIP, no ReaxFF, no MARTINI, no CALPHAD, no 3D foaming-rise CFD (morphology enters as process-conditioned measured/prior state per B4; low-airflow pneumatic poroelasticity flagged outside R2 domain per B2 O7).

### 4.2 Flagship B — Soft-touch electronics coating that does not turn sticky over time

| Rung / Layer | Minimum Native Pure-Rust Implementation | Owning Crate | Consumed from Suite / FrankenSim |
|---|---|---|---|
| **R0 — Identity, History & IO** | OpenSMILES & BigSMILES for polyol (ester/carbonate/ether/caprolactone), isocyanate (HDI/IPDI/MDI), crosslinker ($f\ge 3$), plasticizer/additives, and skin-oil simulant; `FormulationSpec` (dry-film + kit stoichiometry); **ordered `ExposureHistory` & `StateCheckpoint`** distinguishing non-commutative sequences (`wet→hot` ≠ `hot→wet`, B4 H-B4-C) and substrate/backing lineage (`SpecimenRef`). | `fchem-elements`, `fchem-formula`, `fchem-molgraph`, `fchem-polymer`, `fchem-formulation`, `fchem-io`, `fchem-registry` (`specimen`/`durability`) | `fs-qty`, `fs-blake3`, `fnx-algorithms`, `fs-evidence` (`AdmittedColor::from_receipt`) |
| **R1a — GC** | van Krevelen / Bicerano packs for backbone $T_g$, Hansen $\delta_d/\delta_p/\delta_h$ (plasticizer mismatch & skin-oil/water swelling affinity), Fox / Gordon–Taylor $T_g$ depression. | `fchem-gc`, `fchem-packs` | `fs-evidence` |
| **R1b — Network & Scission** | Macosko–Miller $\nu_e(0)$, **initial extractable sol fraction $w_\text{sol}(0)$** (endogenous tack reservoir), critical scission $p_s^*$, and $\nu_e(t), w_\text{sol}(t)$ under declared scission extent $s(t)$; non-ideal kMC `ModelBracket`. | `fchem-network` | `fsci-linalg`, `fsci-special` |
| **R2 — Migration, Kinetics & Tack Predicate** | **(a) 1D solid-film species diffusion & partitioning** (`fchem-meso` local until FrankenSim UA-1/MR46 matures): Fickian PDE with free-volume $D(c,T)$ & surface partition tracking oligomer/plasticizer exudation and oil ingression; **(b) Comparative mechanism kinetics cards** (`constitutive-v1` + `fsci-integrate` ODE): calibrated moisture-Arrhenius ester/carbonate/ether channels (rank/mechanism-branch only; strictly MR47-compliant — **zero** uncalibrated years-to-failure claim); **(c) Dahlquist tack-margin predicate:** evaluates bulk & swollen-surface $G'(1\text{ Hz}, T_\text{skin})$ against calibrated Dahlquist threshold ($\sim 0.1\text{–}0.3\text{ MPa}$ `[U]`) outputting a **mechanism branch** (surface exudation vs. oil-swelling vs. bulk collapse) with falsifiable marker signature (extractables/ATR-FTIR vs. bulk DMA, B2 β4 & B4 §2). | `fchem-meso`, `fchem-registry` (`durability`), `fchem-packs` | **Worker-side `fs-material`** (`workers/fsim-worker/`): `coating`, `visco::GeneralizedMaxwell`, `visco::TemperatureShiftModel`, `thermovisco::ThermoMaxwell`; `fsci-integrate` |
| **R3 — MD (Unique Slot W3)** | Classical MD (`OpenFF Sage` CC-BY-4.0 / `TraPPE`) strictly for **W3: small-molecule diffusivity $D(T>T_g)$** (plasticizers, cyclic oligomers, water, oleic acid in PU) + **W1** ($\chi$) — the single slot X3 (§2.2) confirmed has no GC substitute; gated on K1/K2 & OpenMM parity. | `fchem-md` (`Cx`-free) | `fsci-fft`, `fsci-spatial` |
| **L4–L5 — Protocols & Active DOE** | Virtual DMA master curve, extractable/surface-migration marker assay, sequence-reversal damp-heat/oil exposure protocols, and **anchored paired contrasts** (`UseClass::AnchoredDelta`, B3 H-B3-E); Extreme-Vertices / D-optimal mixture+process DOE (`fchem-formulation`) + **`fs-voi` evidence-purchase loop** (`fchem-gym`) selecting the next lab coupon & diagnostic assay to resolve `Indeterminate` verdicts. | `fchem-protocol`, `fchem-arena`, `fchem-formulation`, `fchem-gym`, `fchem-fsim-client` | `fs-bo`, `fs-voi`, `fs-race`, `fs-evidence::assess_requirement`, `asupersync` (`fchem-runtime`) |

**Explicitly excluded for Flagship B:** No QM/DFT/ORCA/xtb reaction barriers in M0–M12 (B2 §2.5), no ReaxFF, no COMPASS/OPLS4, no atomistic probe-tack peeling simulation (`fs-tribo` explicitly excludes normal adhesion, B4 §1), no CALPHAD, no MLIP, no RL/PPO formulation steps.

### 4.3 Shared minimum native core (~85% overlap)

Both flagships share the exact same R0 (`fchem-elements`, `fchem-formula`, `fchem-molgraph`, `fchem-polymer`, `fchem-io`, `fchem-formulation`, `fchem-registry`), L1 epistemic/pack layer (`fchem-claim`, `fchem-packs`), R1 (`fchem-gc`, `fchem-network`), worker bridge (`workers/fsim-worker/`), R3 classical MD kernel (`fchem-md`), and L4–L5 gym/DOE (`fchem-protocol`, `fchem-gym`). Only two domain-general R2 modules in `fchem-meso` diverge: cellular/composite thermal-effusivity (Flagship A) vs. 1D solid-film migration + Dahlquist tack predicate (Flagship B) — honoring B1 R-RAT-4 (zero flagship-named physics crates).

---

## 5. Bets, gates, kill criteria, and OPEN decisions

### 5.1 Bets & falsifiers (`HYPOTHESIS`)

| ID | Bet | Falsifier | Milestone |
|---|---|---|---|
| **BET-B7-1** | Pure-Rust `fchem-molgraph` + `fchem-io` (consuming `fnx-algorithms`) reaches ≥99.9% canonical SMILES, ring, and SMARTS parity with RDKit in <15k LOC. | >0.1% unexplained discrepancy on curated monomer/PCM/additive suite (excluding intentional fail-closed valence refusals) or >30k LOC before M3. | M3 (`G-B7-CHEM`) |
| **BET-B7-2** | OpenFF Sage (`CC-BY-4.0`) + SMIRNOFF eliminates any need for GPL `gaff2.dat` or proprietary COMPASS for condensed-phase PU/alkane/plasticizer MD. | OpenFF Sage liquid density / $\delta$ / W3 $D$ error exceeds GAFF2 by >2× on ≥10 benchmark alkanes/esters/urethanes in offline OpenMM tests. | M9 (`G-B7-FF`) |
| **BET-B7-3** | Native constrained mixture-simplex DOE + chemistry-kernel GP (`fchem-formulation` + `fchem-gym` over `fs-bo`/`fs-voi`) matches BayBE/BoTorch regret on 5–8 component benchmarks. | Native optimizer needs >1.5× evaluations for equal Pareto hypervolume vs. BayBE/BoTorch on ≥3 planted simplex benchmarks. | M6 (`G-B7-DOE`) |
| **BET-B7-4** | Pure-Rust `fchem-md` matches OpenMM MIT CPU single-point energies/forces (`<1e-6` rel.) with zero C++/FFI and meets B2 K2 throughput. | Residual force/virial discrepancy >`1e-5` rel. after PME/1-4 audit, or throughput <10 ns/day at 30k atoms on 32-core host (B2 K2). | M12 (`G-B7-MD`) |

### 5.2 Gate register (`TARGET` / `DESIGN`)

| Gate ID | Owning Crate | Pass / Fail Criterion | Linked Gate |
|---|---|---|---|
| **G-B7-LIC** | `fchem-packs` (`xtask audit-licenses`) | Zero GPL/LGPL/ASL/Proprietary code, weights, or packs in workspace/`data/`; every pack carries verified `T-OPEN`, isolated `T-SHAREALIKE`, or cleared `T-FACTS` receipt; zero `T-QUARANTINE` hits (`PoLyInfo`, `COMPASS`, `MACE-OFF23`, `SGTE`, unverified `PolyMetriX`). | B5 firewall + X2 A-23 |
| **G-B7-CLEANROOM** | Workspace CI (`xtask check-cleanroom`) | Zero runtime/build-script FFI or process links to external chemistry/ML tools outside `tests/oracles/` & `xtask/oracle-*`. | B1 zero-foreign-runtime |
| **G-B7-CHEM** | `fchem-molgraph`, `fchem-polymer`, `fchem-io` | 100% pass on ≥5,000-molecule RDKit offline oracle (permutation-invariant canonical SMILES, rings, stereo, SMARTS) + Olsen BigSMILES grammar suite + zero SD-tag laundering. | B6 permutation + B2 G-R0 |
| **G-B7-IO** | `fchem-io` | Lossless round-trip + adversarial refusal tests for all `FCHEM-IO-*` codes; `pymatgen` CIF parity (≥200 CIFs incl. n-alkane polymorphs); ASE extXYZ parity with unit-ambiguity refusal verified. | B6 unit-invariance |
| **G-B7-THERMO** | `fchem-thermo-bridge` | Cantera YAML round-trip + offline Cantera (BSD-3) parity on `fs-thermochem` ($C_p/H/S < 10^{-10}$ rel., detailed balance, batch ODEs). | B6 conservation & detailed balance |
| **G-B7-MD** | `fchem-md` | OpenMM MIT CPU single-point energy/force parity `<1e-6` rel., Ewald vs. direct sum `<1e-8` rel., NVE drift bound, alkane density parity; `cargo tree` confirms `fchem-md` is `asupersync`-free. | B2 G-R3 + B1 I-2 / X5 |
| **G-B7-DOE** | `fchem-formulation`, `fchem-gym` | Exact rational simplex closure (`sum == 1`, zero silent normalization); D-optimal efficiency within 1% of exact/`pyDOE3` references; constrained BO within 1.5× BayBE/BoTorch budget. | B4 simplex + B3 KILL-VOI |

### 5.3 Kill criteria (`DESIGN`)

- **KILL-B7-1 (Licence/IP Contamination):** Any GPL translation, `gaff2.dat`, `SGTE`, `PoLyInfo`, `COMPASS`, `ORCA`, or `MACE-OFF23` ASL weight in repo or commercial CI is a stop-ship defect; purge and regenerate cleanly.
- **KILL-B7-2 (Partial-Charge Blocker):** If `OPEN-B7-CHG` shows QM-free charges fail W3 diffusivity rank parity (`τ` ≤ R1a/R2) vs. OpenMM+AM1-BCC on ≥8 plasticizer/oligomer pairs, freeze polar all-atom MD until a clean-licence charge pack passes `G-B7-MD` and restrict R3 to nonpolar TraPPE-UA.
- **KILL-B7-3 (Codec Bloat):** If `fchem-io` exceeds 25% of L1 LOC due to exotic CIF 2.0 / CTfile V3000 corner cases unrelated to flagships, freeze non-flagship extensions behind explicit `FCHEM-IO-*-UNSUPPORTED` refusals.

### 5.4 OPEN decisions with fail-closed defaults (`OPEN`)

| ID | Open Question | Cheapest Decisive Check | Fail-Closed Default |
|---|---|---|---|
| **OPEN-B7-LIC** | Counsel clearance on: (a) `frankensim/LICENSE` OpenAI/Anthropic rider (X2 A-22); (b) `T-FACTS` extraction of printed van Krevelen/Bicerano GC tables & SRDA-copyrighted NIST WebBook (X2 §0.5); (c) commercial bundling of UMN TraPPE tables. | Legal review + written UMN/NIST scope confirmation. | Bundle zero NIST WebBook, zero scraped textbook GC tables, and zero UMN TraPPE files by default; ship only explicit `T-OPEN` packs (e.g., OpenFF Sage `CC-BY-4.0`) + user-supplied local packs. |
| **OPEN-B7-CHG** | Which licence-clean, QM-free charge scheme achieves W3 diffusivity parity without runtime `xtb`/`sqm`? | Offline OpenMM test of library charges, QEq, and OpenFF NAGL (verify weights licence!) vs. PySCF RESP / AM1-BCC on 15 urethane/ester/plasticizer molecules. | Cap polar `fchem-md` slots at `UseClass::Prior` (`discrepancy = +∞`, B2 O2); start R3 with TraPPE-UA nonpolar systems. |
| **OPEN-B7-POLYMETRIX** | Upstream licence & zero-PoLyInfo provenance of the PolyMetriX 7,367-$T_g$ dataset (X2 A-23 verified MIT code only). | Audit upstream dataset metadata / author confirmation. | Hold PolyMetriX dataset in `T-QUARANTINE`; use RadonPy BSD-3 + verified `T-OPEN` primary-paper tables. |
| **OPEN-B7-MLIP** | Commercial-safe training dataset licence (`ANI-2x` vs. `QCArchive` BSD-3 vs. `SPICE` CC0 `[U]`) & `frankentorch` `create_graph` verification. | Licence audit + finite-difference force-matching test on `ft-autograd`. | Keep `fchem-mlip` dormant (post-M12 `[M]`); permanently ban `MACE-OFF23` ASL weights. |
| **OPEN-B7-SMARTS** | Minimal SMARTS primitive subset covering 100% of OpenFF Sage `.offxml` + GC packs. | Parse `openff-2.x.offxml` offline and enumerate exact SMARTS tokens (`[U]`). | Implement enumerated primitives + depth-bounded `$(...)`; refuse unknown tokens (`FCHEM-IO-SMARTS-UNSUPPORTED`). |

---

## 6. Residuals

### 6.1 What would change our mind

1. **Commercially licensed open organic MLIP (`MIT`/`Apache-2.0`/`CC-BY-4.0`) + ≥50 ns/day `frankentorch` inference:** Would accelerate `[M] fchem-mlip` for R3 torsion/charge refinement, though still unable to bridge 1 Hz DMA or multi-year aging.
2. **Written UMN confirmation of `CC-BY`/open redistribution for TraPPE (or explicit commercial restriction):** Directly flips TraPPE between bundled `T-OPEN` pack and user-supplied-only pack for Flagship A alkane PCM MD.
3. **`OpenFF Sage` failing polyurethane H-bond density/diffusivity vs. OPLS-AA:** Would trigger a clean-room literature/PySCF-refit OPLS-AA urethane/ester pack rather than relying on Sage.
4. **Upstream FrankenSim adding pure-Rust `fs-cif`/`fs-smiles`/`fs-polymer`:** Would convert corresponding `fchem-io`/`fchem-molgraph` crates from *Own* to *Consume* (verified absent today: E026, E046, B4 §1).
5. **Flagship C entering alloys, batteries, or inorganic ceramics:** Would promote CALPHAD (`.tdb` + `pycalphad` oracle), OPTIMADE crystal pipelines, and `MACE-MP-0` (MIT) from deferred `[F]`/`[M]` to active roadmap.

### 6.2 What could not be verified locally (`[U]` register)

- Exact SMARTS primitive inventory in current `openff-forcefields` Sage `.offxml` files (`OPEN-B7-SMARTS`).
- Exact dataset licence of `PolyMetriX` (`OPEN-B7-POLYMETRIX`, X2 A-23) and underlying training corpora for `ANI-2x` / `SPICE` (`OPEN-B7-MLIP`).
- Exact licence of `Basis Set Exchange` JSON schema and individual OPTIMADE providers beyond Materials Project (`CC-BY-4.0`, verified) — structurally handled by `ProviderLicenseMap` fail-closed gate.
- Reproduction rights for specific printed tables in van Krevelen and Bicerano (`OPEN-B7-LIC`).
- Literature performance/error estimates cited as context only (ReaxFF 10–50× cost, MLIP 10–100× CPU cost, GC ±20 K, Dahlquist 0.1–0.3 MPa, RadonPy 21-step equilibration, Open Babel 3D bond-guessing) — none is load-bearing for a `FACT` verdict; all architectural thresholds are enforced via `G-B7-*` and B2/B5 kill gates.
- Zero external oracle binaries (RDKit, OpenMM, LAMMPS, Cantera, PySCF, pymatgen, BayBE) were executed locally in this pass; numeric parity tolerances (`<1e-6`, `<1e-10`) are labelled `TARGET`, not measured receipts.
