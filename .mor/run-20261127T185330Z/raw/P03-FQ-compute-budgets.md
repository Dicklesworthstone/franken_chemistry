RESULT_STATUS: MATERIAL_INCREMENT

# P03-FQ-compute-budgets — Fermi / Quantitative (run 20261127T185330Z)

Scope: affordability and fidelity of the bottom-up rungs for the five flagship estimands under FrankenSim RULE 1.1
(one run at most 16 GiB RAM, 8 cores, 3600 s wall). The estimates are order-of-magnitude ranges, not point forecasts.
No person-hours are estimated. `[U]` marks values used without a fetched or local source.

## WHAT I CHECKED

**Budget rule (local, read-only).**
- `frankensim/AGENTS.md:135-136`: "No run on any host ... may use more than **16 GiB of RAM, 8 cores, or 1 hour of
  wall time**. Builds and test runs count."
- `frankensim/AGENTS.md:137`: "Bigger runs need the owner's explicit approval, in writing, before they start."
- `frankensim/AGENTS.md:142-143`: "When a check would need more than this, the answer is a cheaper method (fewer
  nodes, a coarser mesh, a smaller solver, a read of existing results), not a bigger run."
- `frankensim/kitchen-claims.json:3`: "live_default=yes requires gate=green, implementation_status=implemented, and a
  non-null budget_row within <= 16 GiB RAM, <= 8 cores, and <= 3600 s wall time."

**Suite capability (local, read-only).**
- `frankentorch/crates/ft-kernel-metal/src/{lib,fused,compute}.rs`: every Metal kernel takes `float` or `half`
  arguments (grep count: 46 `device const float`, 24 `device float`, 3 `device const half`, 0 double). The kernels
  are NN kernels: matmul_tiled (`lib.rs:331`), matmul_bias*, im2col, layernorm, gelu, softmax, attn_*. There is no
  neighbour-list, pair-force or SCF kernel.
- `frankensim/crates/fs-la/CONTRACT.md:10`: the eigen surface is `symmetric_eigenvalues3` (3x3 only).
  `frankenscipy/crates/fsci-linalg/src/lib.rs:10167` has a general dense `pub fn eigh` (not benchmarked; building it
  would write into that checkout).
- `frankensim/crates/fs-conduction/src/adjoint.rs:25,260`: steady conduction assembles an `fs_sparse::Csr` operator
  and solves it with PCG on a Kuhn-tetrahedral box mesh (CONTRACT.md head).
- `frankensim/crates/fs-rep-voxel/CONTRACT.md:14`: names "lattice/infill homogenization" as a consumer. No dedicated
  voxel conduction-homogenization solver was found (rg "homogeniz" over crates).
- `frankensim/crates/fs-material/src/phase.rs:23`: a fixed-mass PCM-in-matrix model exists.
- `rg` over `data/matdb/seed-v1/*.tsv` finds no foam cell-size or strut-size fields.

**External anchors (fetched and quoted below).**
- LAMMPS docs `https://docs.lammps.org/Speed_measure.html`.
- `bench/in.rhodo` (raw GitHub).
- Kutzner et al. 2019, "More bang for your buck" (arXiv PDF, Table 1 and hardware table, extracted with pdftotext).
- Gudla & Zhang 2024, JPCB (PMC11533182).
- Bujok et al. 2025, arXiv 2501.05090 (PDF extracted).
- GPU4PySCF, arXiv 2404.09452 v2 HTML, plus the README speedup table via search.
- Darouich et al. 2025, arXiv 2507.16521 (PDF extracted).
- Fetches that failed (403, bot check or access denied): Soft Matter 2022 d2sm00851c, Chem Sci d3sc02408c, PeerJ
  pchem-15, PMC12183765 table, McMaster LiCES22. None of these is load-bearing below.

**Measurements in disposable scratch** (`/Volumes/SANDISK_SSD/fchem-mor-p03-scratch`). The code and commands are in
the appendix.
- Machine: Apple M5 Ultra, `hw.ncpu=36` (12 perflevel0 + 24 perflevel1 cores), 256 GiB, rustc 1.101.0-nightly,
  `-C opt-level=3 -C target-cpu=native`.
- **The host was heavily loaded by other jobs: load average 105–373 during the runs.** Single-thread runs got 93% of
  a core (`/usr/bin/time`: 5.85 s user / 6.27 s real) but may have run on efficiency cores. Treat all timings as
  pessimistic bounds.

| Benchmark (std-only Rust, f64, half Verlet list, velocity Verlet NVE, list rebuilt every 20 steps) | Result |
|---|---|
| LJ 32,000 atoms, rc 2.5σ, ρ*=0.8442 (LAMMPS "lj" geometry), 1 thread, minimum image via `round()` | 335 ns/atom-step; 8.98 ns per in-cutoff pair; 27.5 pairs/atom |
| same, per-pair image-shift codes (`ljbench_opt`) | 287 ns/atom-step; 7.32 ns/pair; identical E/N trajectory (physics check) |
| same at 4,000 atoms (cache-resident) | 7.28 ns/pair: compute-bound, not memory-bound |
| "all-atom-like" density: rc 5.88σ gives 356 in-cutoff half-pairs/atom (equivalent to a 1.2 nm cutoff at ~98 atoms/nm³), LJ only, 1 thread | 2,470 ns/atom-step; 5.06 ns/pair |
| same plus erfc-damped real-space Ewald Coulomb, 1 thread | **4,340 ns/atom-step**; 10.24 ns/pair |
| same, 8 threads, two runs (serial list build) | 1,667–2,082 ns/atom-step wall; force loop 2.66–3.55 ns/pair, i.e. 2.9–3.9x over 1 thread |
| same, 4 threads | 2,419 ns/atom-step |
| Dense symmetric eigensolver, Householder tridiagonalisation + implicit QL (tred2/tql2), 1 thread, N = 150 / 250 / 500 / 1000 | 4.07 / 16.98 / 145.5 / 1,631 ms; residual ≤ 2.2e-14 |
| numpy `eigh` (Accelerate LAPACK, ≤8 threads), same N | 2.45 / 2.78 / 16.5 / 121.6 ms |

The energy drift was below 2e-3 per atom over 800 steps in every MD run, which is the sanity check on the integrator
and list.

## CANDIDATE CLAIMS

### P03-1 — How many atom-steps one RULE 1.1 run buys
- **Claim type:** forecast.
- **Statement:** One 8-core, 3600 s run buys about the following all-atom force-field atom-steps:
  - **1×10⁹–4×10⁹** with a straightforward scalar pure-Rust MD engine;
  - **5×10⁹–7×10⁹** at LAMMPS-default kernel efficiency;
  - **1.6×10¹⁰–3.6×10¹⁰** at GROMACS-class SIMD efficiency.

  Memory never binds for MD at these sizes (≤ 60k atoms is far below 1 GiB). Per core, a naive pure-Rust engine is
  within about 1.5x of LAMMPS's default CHARMM path once the PME and bonded overhead is added (4.34 µs short-range
  only, against 4.38 µs for full rhodo). The gap to GROMACS-class kernels is about 4–9x against the uncontended naive
  estimate, and up to about 36x against the contended measurement.
- **Scope:** classical fixed-charge force fields with PME, 1–2 fs timestep, on an M-series host in the default
  budget. The figures are for 2026 Rust kernels without hand-written SIMD.
- **Evidence:**
  - My measurement: 4.34 µs/atom-step single-thread for the short-range LJ + erfc-Coulomb part at 356 pairs/atom,
    and 1.67–2.08 µs/atom-step with 8 contended threads.
  - LAMMPS Speed_measure, rhodopsin ("a system of 32000 atoms using the CHARMM force field and long-range
    electrostatics"), on one Threadripper PRO 9985WX core: "228.197 katom-step/s", i.e. 4.38 µs/atom-step.
    `in.rhodo` uses `lj/charmm/coul/long 8.0 10.0`, `pppm 1e-4`, `timestep 2.0` and shake.
  - Kutzner 2019, Table 1: MEM is "81,743" atoms, 2 fs timestep, 1.0 nm cutoff, PME spacing 0.12 nm. The hardware
    table has two CPU-only rows: "E3-1240v6 ... 1×4 ... 3.7 ... – ... 11.7" ns/d and "Epyc 7401P ... 1 × 24 ... 2.0
    ... – ... 28.71" ns/d. These convert to 0.72 µs/atom-step/core and 1.77 µs/atom-step/core.
  - Arithmetic: `derive.py` §1.
- **Inference:**
  - The per-core cost is multiplied by 8 cores × 0.7–1.0 parallel efficiency × 3600 s.
  - My benchmark covers short-range forces only, so I multiply it by 1.3–1.6 for PME, bonded terms, constraints and
    thermostat [assumption].
- **Assumptions:**
  - An uncontended M-series performance core is within about 2x of the 2017 Xeon and 2025 Zen 5 cores per core [U].
  - The 356-pairs/atom geometry represents a 1.2 nm cutoff at polymer atom density. A PU at ρ ≈ 1.15 g/cm³ with mean
    atomic mass ≈ 6.8 g/mol has ≈ 102 atoms/nm³.
- **Alternative / defeater check:**
  - (a) Contention or efficiency-core placement may inflate my figures 2–3x [HYPOTHESIS]. Even so, naive Rust stays at
    ≤ ~1×10¹⁰ atom-steps per run, and none of P03-2/-4/-7 changes verdict at that size.
  - (b) A Metal GPU path could raise throughput. It is not credited: there is no MD kernel in frankentorch, its Metal
    kernels are f32/f16 NN kernels, and CUDA-code throughput does not transfer.
  - (c) An ML interatomic potential raises the cost per atom-step [U]; it is not a way to buy more time.
- **Resolution / reversal:** Time a pure-Rust MD with PME on an uncontended M-series host. If it exceeds about 10¹¹
  atom-steps/h, the minimal Tg protocol in P03-2 fits with margin. The verdicts on stepwise Tg, migrant D and E′
  would not change.
- **Materiality:** high. Every MD-rung verdict scales from this number.
- **Uncertainty basis:** cross-hardware extrapolation; contended measurement; assumed full-force-field overhead.

### P03-2 — Tg from all-atom cooling scans does not fit the default budget at standard protocols
- **Claim type:** forecast.
- **Statement:**
  - A standard stepwise cooling scan of a crosslinked PU-like network (15 temperatures × (2 ns equilibration + 2 ns
    production), 10k–20k atoms, 1–2 fs) costs **3×10¹¹–1.2×10¹² atom-steps per replica**. That is 8–74x the budget at
    GROMACS-class efficiency and 74–1,100x with naive Rust.
  - Only a single continuous fast quench fits: 300 K at 100 K/ns (3 ns) on about 10k atoms costs 1.5–3×10¹⁰ atom-steps.
    That is 0.4–1.8x the budget at GROMACS-class and 3.7–28x with naive Rust.
  - Both figures exclude network building (a crosslinking procedure) and the ≥ 3 independent networks needed for
    replicate statistics.
- **Scope:** one Tg determination per run, all-atom.
- **Evidence:**
  - Gudla & Zhang 2024 protocol: "At each temperature, a 2 ns equilibration followed by a 2 ns production run is
    performed"; continuous cooling runs of "0.1, 1, 10, and 100 ns".
  - P03-1 budgets; `derive.py` §2.
- **Inference:** atom-steps = simulated time / dt × N. The ratio to the budget follows.
- **Assumptions:** 10k–20k atoms is the minimum for a representative crosslinked box [U]; 15 temperatures span about
  300 K.
- **Alternative / defeater check:**
  - United-atom models cut the sites by roughly 2–3x and may allow 2 fs steps [U]. Stepwise scans would still be
    roughly 1.5–25x over at GROMACS-class.
  - Coarse-grained MD fits easily. My rc = 2.5σ LJ figure of about 0.3 µs/bead-step on one thread suggests
    10⁷–10⁸ bead-steps per hour per 10k beads. But a CG Tg is not chemistry-transferable without per-family
    calibration [U].
  - Chaining runs is a policy question, raised as P03-10.
- **Resolution / reversal:** the measured wall time of one full protocol on the reference host. Reverse if a pure-Rust
  engine completes the stepwise scan inside 3600 s, which needs 10¹¹–10¹² atom-steps/h.
- **Materiality:** high. It decides whether "Tg from MD" can ever be a live-default claim (kitchen-claims.json:3
  convention).
- **Uncertainty basis:** protocol choices span about 4x; the throughput range spans about 10x.

### P03-3 — The MD cooling-rate offset in Tg cannot be corrected a priori to decision precision
- **Claim type:** deductive (with a cited empirical cross-check).
- **Statement:**
  - MD cooling at 5×10⁹–10¹¹ K/s is **10.5–11.8 decades** faster than 10 K/min DSC.
  - With universal WLF constants (C1 = 17.44, C2 = 51.6 K) the implied Tg offset is **78–108 K**.
  - Over a plausible constant range (C1 15–20, C2 30–80 K; my grid) the offset spans **33–295 K**.
  - The WLF slope is about 3 K/decade at laboratory rates but about 16 K/decade 10 decades away. A small extrapolation
    error in the constants therefore produces a large Tg error.
  - An MD Tg can be used only as a protocol-defined descriptor, Tg_MD(q, protocol), calibrated per chemistry family
    against measured Tg. It is not an estimate of Tg itself.
- **Scope:** amorphous and crosslinked polymers, density-kink Tg.
- **Evidence:**
  - `derive.py` §2 (x = C2·Δ/(C1 − Δ)).
  - Gudla & Zhang 2024: "The calculated glass transition temperatures differ by approximately 30 K between the
    various cooling rates" (5–5000 K/ns), and "The computed values of Tg in polymer systems derived from MD
    simulations tend to exhibit an overestimation averaging between 80 and 120 K when compared to experimental
    measurements."
  - MOR_CASE E013: 97.2% of matdb uncertainty rows are `unstated`, so the calibration footing is thin.
- **Assumptions:**
  - WLF holds across the gap. It is approximate, so this is a bounding illustration, not a correction model.
  - The decision window for coating Tg is of order ±10 K [assumption about the design need].
- **Alternative / defeater check:** A Soft Matter 2022 paper (abstract seen via search only; the fetch returned 403)
  argues a cooling-rate correction is "unnecessary for accurate Tg prediction" given typical MD scatter. That view
  supports the descriptor-plus-calibration framing rather than an a priori correction, so it does not defeat this
  claim. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a first-principles correction with uncertainty below 10 K.
- **Resolution / reversal:** a calibration study of ≥ 10 PU-like networks, MD Tg(q) against DSC/DMA Tg. Reverse if the
  within-family residual SD is ≤ 10 K. MD Tg would then become a calibrated within-family estimator.
- **Materiality:** high. It bounds what any MD-Tg claim may say (MOR loss item 2).
- **Uncertainty basis:** WLF constants; force-field bias; the Tg-extraction method.

### P03-4 — Migrant diffusion at 300–340 K is out of MD reach by 10²–10⁴x; the binding limit is time, not box size
- **Claim type:** forecast + deductive.
- **Statement:**
  - Reaching a Fickian mean-square displacement (MSD) of 1 nm² takes t = 1 nm² / (6D):
    - 1.7 ns at D = 10⁻¹⁰ m²/s;
    - 167 ns at 10⁻¹²;
    - 17 µs at 10⁻¹⁴.
  - A 10 nm² target takes 10x longer.
  - One run gives a 15k-atom box 1.1–4.8 ns at GROMACS-class throughput, or 0.07–0.54 ns with naive Rust. The
    smallest D measurable in one run is therefore **≈ 3.5×10⁻¹¹–1.5×10⁻¹⁰ m²/s** (GROMACS-class) or
    3×10⁻¹⁰–2×10⁻⁹ (naive), at the weak 1 nm² criterion.
  - The one verified anchor has D ≈ 2×10⁻¹⁴ m²/s: DBP (278 g/mol) in 30 wt% plasticised PVC at 298 K. Its published
    MD protocol (59,840 atoms, 140 ns) is **8.4×10¹² atom-steps: 234–514x** the GROMACS-class budget and
    2,000–7,700x naive.
  - Even that 120 ns production reached an MSD of only 0.015–0.066 nm² (0.12–0.26 nm rms), less than a molecular
    diameter. The reported long-time D is an extrapolation of the anomalous regime, not a measured Fickian regime.
- **Scope:** 300–500 g/mol migrants (plasticisers, oligomers) in rubbery or near-Tg matrices.
- **Evidence:** Bujok et al. 2025 (arXiv 2501.05090):
  - Table S2: "Total number of atoms 59840", "LJ and Coulomb cutoff 1.2nm", PME, "Integration timestep 0.001fs". I
    read this as 1 fs; the printed unit looks like a typo.
  - "The full production run spanned a trajectory of 120 ns and comprised six 20 ns runs".
  - Cumulative D was still falling: 8.48×10⁻¹⁴ at 80 ns, 6.26×10⁻¹⁴ at 120 ns.
  - "the D value at 25 °C predicted from the logistic fit to MD results (4.9·10⁻¹⁴ m²/s) is in line with the value
    estimated from Equation 2 (2.1·10⁻¹⁴ m²/s)". Equation 2 is their NMR/literature fit.
  - "the time scale of hundreds of ns is practically inaccessible to MD, which is the main limitation of this method".
  - Arithmetic: `derive.py` §3.
- **Inference:** The box size needed (5–9 nm) is cheap: memory is trivial and the cost is linear in N. The Yeh–Hummer
  hydrodynamic finite-size correction scales as 1/η, so it is negligible in a polymer matrix [formula U]. Simulated
  time is the binding term.
- **Assumptions:** D for 300–500 g/mol migrants in a soft-touch PU at 300–340 K is ≤ 10⁻¹¹ m²/s [U; one anchor in
  near-Tg PVC]. The verdict holds for any D ≤ 10⁻¹¹: that is ≥ 3.5x over budget at 1 nm² and ≥ 35x at 10 nm².
- **Alternative / defeater check:**
  - Elevated-temperature MD with Arrhenius extrapolation is affordable, but E042 applies and Bujok note the slope
    changes near Tg.
  - The sigmoid extrapolation from short MD came within a factor of about 2.3 of NMR in that single case. That is
    useful for ranking, not for proof.
  - CG MD with a time-mapping factor [U] needs per-system calibration.
  - Free-volume or empirical continuum D models: cheap, but their accuracy was not checked here [U].
- **Resolution / reversal:** a measured D of a target migrant in the target matrix. Reverse if D ≥ 10⁻¹⁰ m²/s at
  300–340 K.
- **Materiality:** high. Migration is a named stickiness mechanism (E041), so this decides the MD rung's role for the
  coating flagship.
- **Uncertainty basis:** D spans orders of magnitude across matrices; there is one anchored case.

### P03-5 — Hydrolysis barriers: tight-binding fits per pathway; DFT fits only as single points on TB geometries
- **Claim type:** forecast.
- **Statement:**
  - **Tight-binding (TB).** A GFN2-class TB on a 30–60-atom model compound uses N_basis ≈ 100–250.
    - The measured naive-Rust eigensolver takes 4–17 ms per diagonalisation; LAPACK takes 2.5–2.8 ms.
    - One energy+gradient costs 0.14–0.70 s with naive Rust.
    - A transition-state (TS) workflow needs 1.5×10³–6.5×10³ gradients: endpoint optimisations, CI-NEB, numerical
      Hessian, IRC and thermochemistry. That is **≈ 200–4,500 s per pathway** with naive Rust, about 3–6x less with a
      LAPACK-class eigensolver.
    - One pathway fits. Sampling conformers and explicit-water arrangements (×10–100) is what binds.
  - **DFT.** A 50-atom model compound has ≈ 475 basis functions at def2-SVP and ≈ 925 at def2-TZVP.
    - With mature density-fitted CPU code on 8 cores, one B3LYP/def2-SVP SCF is ≈ 50–300 s.
    - A TS optimisation (100–300 gradients) takes 2–35 h and does not fit. A DFT Hessian (≈ 25x an SCF) does not fit
      either.
    - Three to five DFT single points on TB geometries (DFT//TB) take ≈ 150–1,500 s and fit at mature-code efficiency.
      They are marginal for pure-Rust code if it is 2–10x slower [HYPOTHESIS].
  - **Memory.** Stored ERIs are N⁴/8 × 8 B = 47 GiB at N = 475, so they are excluded. Density fitting needs ≈ 1.2 GiB
    (SVP) to ≈ 9 GiB (TZVP, N_aux ≈ 3N); it fits, with TZVP close to the limit.
  - **No GPU route.** These methods need f64, so the f32-only Metal path cannot carry them.
- **Scope:** gas-phase or implicit-solvent model compounds with 30–60 atoms; one run.
- **Evidence:**
  - My eigensolver measurements (table above).
  - Darouich et al. 2025 CI-NEB protocol: "until convergence ... or a maximum of 500 iterations", and "Tight-binding
    methods are approximately three orders of magnitude faster than DFT".
  - GPU4PySCF (arXiv 2404.09452 v2) for Vitamin C (20 atoms, def2-TZVPP, B3LYP, A100): "SCF, gradient, and Hessian
    take 1.7, 0.68, and 43 seconds respectively". README: "Speedup with GPU4PySCF v0.6.0 on A100-80G over Q-Chem 6.1
    on 32-cores CPU" is ≈ 24x for B3LYP on 95–113-atom molecules.
  - Arithmetic: `derive.py` §4.
- **Inference chain (DFT):** GPU to 32 cores ×20–30; 32 to 8 cores ×4; integration grid ×2.5 for 50 against 20 atoms.
  Vitamin C at def2-TZVPP has ≈ 484 basis functions by my count, close to a 50-atom def2-SVP compound. The lower end
  allows a smaller GPU advantage on small molecules.
- **Assumptions:**
  - Basis counts per atom: def2-SVP 14 (C/N/O) and 5 (H); def2-TZVP 31 and 6.
  - TB Fock build 2–5 ms and TB gradient 0.05–0.15 s per evaluation [assumption, op-count].
- **Alternative / defeater check:**
  - A fast pure-Rust integral engine with seminumerical exchange could cut DFT cost about 2–5x [U]. Full TS
    optimisation would still be over budget at the upper end and marginal at the lower end.
  - Using TB Hessians for the free-energy correction is the standard way round the DFT Hessian cost [U].
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a route that makes DFT TS plus frequencies on 50 atoms fit in 1 h on 8
    CPU cores.
- **Resolution / reversal:** time a pure-Rust TB energy+gradient and a DFT SCF on a 50-atom ester model. Reverse the
  DFT verdict if SCF ≤ 20 s at def2-SVP on 8 cores.
- **Materiality:** medium. TB is the only affordable bottom-up chemistry rung.
- **Uncertainty basis:** a long cross-hardware inference chain for DFT; the gradient-count range.

### P03-6 — Barrier fidelity supports ranking at most, not service-life rates
- **Claim type:** deductive.
- **Statement:**
  - Rate error is exp(δ/RT). At 300 K a barrier error δ of 1 / 1.58 / 2.67 / 5 kcal/mol multiplies the rate by
    5.4 / 14 / 88 / 4,400x; at 340 K by 4.4 / 10 / 52 / 1,600x.
  - The quantified anchor for GFN2-xTB: CI-NEB against ωB97x/6-31G(d) on Transition1x gave a **median absolute barrier
    error of 2.67 kcal/mol (an 88x rate factor), with only 25% within 1.58 kcal/mol**. Those are small gas-phase
    C/H/N/O reactions.
  - Ester or urethane hydrolysis in a coating adds water networks, acid/base catalysis and autocatalysis that a 30–60
    atom gas-phase model omits.
  - A computed barrier at any affordable rung therefore cannot yield absolute hydrolysis rates for service life. At
    best it ranks linkages or mechanisms within a calibrated family. This is consistent with FrankenSim MR47 (E007)
    and F9.
- **Evidence:**
  - Darouich et al. 2025: "Of these, 945 calculations converged successfully, yielding samples with a mean RMSD of
    0.31 Å and a median absolute error in barrier height of 2.673 kcal mol−1"; "only 25% of the original
    GFN2-xTB-generated structures meet this threshold" (1.58 kcal/mol, defined there as one order of magnitude in
    rate at 70 °C). The reference is "ωB97x/6-31G(d)".
  - Arithmetic: `derive.py` §4.
- **Assumptions:**
  - The text I read does not make explicit whether that 2.67 kcal/mol is computed with xTB energies or with DFT
    energies at xTB geometries. Either way it is an error of at least that scale against an imperfect DFT reference.
  - DFT's own error against CCSD(T) is additional [U].
- **Alternative / defeater check:** Error cancellation in congeneric comparisons (ester against carbonate against
  ether linkages) could make relative barriers better than absolute ones [HYPOTHESIS]. That would support a ranking
  role, not defeat this claim.
- **Resolution / reversal:** benchmark computed ΔΔG‡ against measured hydrolysis kinetics for ≥ 5 linkages. Reverse
  (allow quantitative rate claims) only if the residual is ≤ 1 kcal/mol in the condensed-phase setting.
- **Materiality:** high for MOR loss item 2.
- **Uncertainty basis:** one benchmark set, out-of-domain chemistry.

### P03-7 — E′ at 1 Hz from MD stress relaxation is structurally unavailable, not merely expensive
- **Claim type:** deductive.
- **Statement:**
  - The response at 1 Hz corresponds to t ≈ 1/(2π) ≈ 0.16 s. The 1–5 ns window one run affords is **7.5–8.2 decades**
    short of that.
  - Time–temperature superposition (TTS) could in principle bridge the gap by simulating hotter. Under universal WLF,
    that needs T_sim ≈ 441–484 K for an elastomer with Tg = 280 K, which is outside WLF validity and above typical
    urethane thermal stability [U].
  - For Tg = 250 K the required shift exceeds the WLF asymptote (C1 = 17.44 decades), so no simulation temperature
    reaches it.
  - More throughput does not change this: the gap is about 3×10⁷x in time.
- **Evidence:** `derive.py` §5; WLF form per E042.
- **Assumptions:**
  - Universal WLF constants.
  - The use temperature (32 °C) lies within about 80 K above Tg.
- **Alternative / defeater check:** MD at elevated T can estimate the entropic plateau modulus of a modelled network,
  which scales with T. That estimates the same quantity as network theory (P03-8) at far higher cost; it does not give
  E′(1 Hz, 32 °C) directly. NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an affordable direct MD route.
- **Resolution / reversal:** none expected within the horizon; it would take ≥ 10⁷x faster dynamics.
- **Materiality:** medium–high. It removes MD from the E′ ladder.
- **Uncertainty basis:** WLF constants (but the verdict is robust to them).

### P03-8 — For E′ and tack onset, network theory plus DMA fitting is affordable and in-regime
- **Claim type:** design_option.
- **Statement:**
  - Affine network theory at 305 K, G = ν_e·RT, gives G = 0.58–2.9 MPa (E = 3G = 1.75–8.8 MPa) for strand masses
    Mc = 5–1 kg/mol at ρ = 1150 kg/m³.
  - Crossing the Dahlquist threshold (E040: 0.1 MPa) requires **ν_e < 39 mol/m³ (affine) to 118 mol/m³ (phantom,
    f = 3)**, i.e. Mc > 9.7–29 kg/mol. Tack onset through bulk softening therefore means losing roughly one to two
    orders of magnitude of elastically effective strands (scission, or crosslinks lost).
  - Near the threshold the material is on its rubbery plateau, which is where network theory is valid. The calculation
    costs microseconds (Miller–Macosko style) to minutes (kinetic Monte Carlo network formation) [U for kMC cost].
  - Fitting measured DMA with the existing fs-material visco and thermovisco laws (Prony / generalised Maxwell,
    fractional Zener, WLF; E019) remains the authority inside the measured range. The bottom-up role is the
    *change* in modulus under degradation.
- **Evidence:** `derive.py` §5; MOR_CASE E019, E040, E041.
- **Assumptions:**
  - E040's threshold is a shear modulus. If it is read as tensile E′, the ν_e thresholds rise 3x.
  - The 1 Hz / 32 °C point is on the plateau. This fails for Tg within about 30–50 K of use [U].
- **Alternative / defeater check:**
  - Entanglements, PU hard-segment physical crosslinks or filler effects, and dangling chains are not in ideal network
    theory. They can shift the modulus by an affine-to-phantom factor of 2–3, or more for hard segments [U].
  - Surface tack from a migrated liquid layer is a different mechanism that no bulk-modulus rung captures; it is
    P03-4's territory.
- **Resolution / reversal:** compare network-theory ν_e from formulation stoichiometry with the DMA rubbery-plateau
  ν_e for ≥ 5 PU coatings.
- **Materiality:** high. It gives the coating flagship an affordable, honest bottom-up link from formulation and
  degradation to modulus.
- **Uncertainty basis:** model-form factor of 2–3 or more.

### P03-9 — PCM-foam conduction fits as two-scale homogenisation; single-scale, capsule-resolved fits only at ≤ 2 mm RVE
- **Claim type:** forecast + design_option.
- **Statement:**
  - **Two-scale homogenisation fits easily.** One stage is a strut-plus-capsule representative volume element (RVE);
    the second is a foam-skeleton RVE at ~10 µm voxels (300³). Each is < 1 GiB and takes < 2 min for three steady load
    cases.
  - **Single-scale, capsule-resolved:**
    - A 2 mm RVE at 3 µm (667³ = 3×10⁸ voxels) needs ≈ 11.3 GiB with a matrix-free f64 PCG, and 8–16 min if 8 cores
      sustain 100 GB/s [U]. It fits.
    - A 3 mm RVE at 3 µm needs 38 GiB (f64) or 20 GiB (f32). It does not fit.
  - **FrankenSim's assembled-matrix route.** fs-conduction assembles CSR and solves with PCG. With ~15 nnz per row on
    Kuhn tetrahedra, I infer ≳ 330 B per node before any COO-assembly peak. That caps it at roughly ≤ 5×10⁷ nodes
    (≈ 370³) in 16 GiB [inference; assembly internals not read]. Capsule-resolved RVEs therefore need either the
    two-scale route or a new matrix-free voxel operator.
  - **Transient contact** resolved at the microstructure does not fit: air has α = 2.2×10⁻⁵ m²/s, so at 3 µm the
    explicit step is dt ≈ 6.8×10⁻⁸ s and 10 s takes 1.5×10⁸ steps. A homogenised 1-D/2-D enthalpy transient is
    trivially affordable.
  - **Fidelity limits:**
    - Thermal penetration depth is δ(1 s) ≈ 0.6–0.7 mm and δ(10 s) ≈ 2 mm, comparable to cell sizes of order
      0.2–1 mm [U]. Scale separation is therefore weak for second-scale "cool touch" contact.
    - Radiative conductivity is ≈ 4 mW/(m·K) (Glicksman-type estimate [U]), about 10% of k_eff, and is absent from a
      conduction-only model.
    - PCM supercooling and cycling (E043) are not represented by k_eff.
    - Foam effusivity is ≈ 51–82 W·s^½/(m²·K) for k = 0.035–0.05 and ρ = 50–90 kg/m³ [typical values U].
    - matdb has no cell-size data, so microstructure inputs must be added as data.
- **Evidence:** `derive.py` §6; fs-conduction adjoint.rs:25,260; fs-rep-voxel CONTRACT.md:14; fs-material phase.rs:23;
  matdb grep (no cell-size fields).
- **Alternative / defeater check:** Multigrid preconditioning (fs-sparse lists the SpGEMM for AMG Galerkin products)
  would cut iterations about 20–50x. That improves the time verdict but not the memory one. NONE_IDENTIFIED for a
  reason the two-scale route would not fit.
- **Resolution / reversal:** a measured RVE solve on the host; foam micro-CT cell and strut statistics.
- **Materiality:** medium. This is the one flagship estimand where the FrankenSim continuum is clearly sufficient
  within budget.
- **Uncertainty basis:** sustained-bandwidth and iteration-count assumptions; unmeasured cell sizes.

### P03-10 — RULE 1.1 chained-restart interpretation must be decided by the owner
- **Claim type:** question.
- **Statement:** Several MD rungs fit only as campaigns of sequential ≤ 1 h restarts:
  - stepwise Tg: 8–74 runs per replica at GROMACS-class;
  - a Bujok-type diffusion study: ≥ 234 runs.

  Does such a campaign count as one "bigger run" needing the owner's written approval (`AGENTS.md:137`)? Or does
  "the answer is a cheaper method ..., not a bigger run" (`:142-143`) forbid it as a default path? The kitchen
  convention (`kitchen-claims.json:3`) ties live-default claims to a single ≤ 3600 s budget row.
- **Why it matters:** Under the conservative reading, all-atom MD for (i) and (ii) leaves the default path entirely.
  It would survive only as owner-approved offline calibration studies whose outputs enter matdb as sourced claims
  (E017/E030 pattern).
- **Resolution:** an owner ruling. No agent can grant it (`AGENTS.md:137-138`).
- **Materiality:** high. It decides whether an MD engine has any default-budget consumer.

### P03-11 — Scale-ladder verdict: which rung serves which estimand within budget
- **Claim type:** design_option. It summarises P03-1 to P03-9; the evidence is in those claims.

| Estimand | Rung | Fits one RULE 1.1 run? | Binding term | Fidelity limit |
|---|---|---|---|---|
| (i) Tg | all-atom stepwise cooling | No (8–1,100x) | simulated time × replicas | +33–295 K cooling-rate offset; descriptor only |
| (i) Tg | single fast quench (100 K/ns, 10k atoms) | Only at GROMACS-class (0.4–1.8x); naive 4–28x | kernel efficiency | Tg_MD(q) descriptor needing calibration |
| (ii) D at 300–340 K | all-atom MD | No (10²–10⁴x for D ≤ 10⁻¹¹–10⁻¹⁴) | time to Fickian MSD | anomalous regime; extrapolation within ~2–3x in one anchored case |
| (iii) barrier | TB (GFN2-class) | Yes, per pathway (≈ 200–4,500 s naive) | gradient count × conformers | ≈ 2.7 kcal/mol median (88x in rate); gas-phase model |
| (iii) barrier | DFT TS + Hessian | No (2–35 h) | ERI/XC cost per gradient | better, but still ≥ 10x in rate [U] |
| (iii) barrier | DFT//TB single points | Yes at mature efficiency; marginal for pure Rust | SCF cost | inherits TB geometry error |
| (iv) E′(1 Hz, 32 °C) | MD stress relaxation | Structurally no (7.5–8.2 decades; TTS unreachable) | timescale | — |
| (iv) E′ | network theory from formulation | Yes (µs–min) | — | plateau only; factor 2–3+ |
| (iv) E′ | DMA fit (existing fs-material) | Yes | data | inside measured range only |
| (v) k_eff, effusivity | two-scale voxel homogenisation | Yes (< 1 GiB, minutes) | — | weak scale separation at ~1 s contact; radiation ~10%; no supercooling |
| (v) | single-scale capsule-resolved | Only ≤ 2 mm RVE, matrix-free | memory | as above |

- **Consequence for the build order (deductive from the table):**
  - Inside the default budget, an all-atom MD engine serves no flagship estimand at decision grade. Its admissible
    outputs are calibrated descriptors (Tg_MD(q), elevated-T D ratios, plateau-modulus checks).
  - To deliver even the minimal Tg descriptor it must reach GROMACS-class SIMD kernel efficiency, about 4–9x above an
    uncontended naive implementation.
  - The affordable, in-regime bottom-up rungs are TB barriers (for ranking), network theory, and continuum two-scale
    homogenisation.
- **Bounded alternative:** The owner's "bottom-up" requirement (E002) may value an MD rung regardless of budget. The
  plan could carry MD as a research ([M]) lane under E036's moonshot cap. That is a values choice for the owner; the
  arithmetic does not settle it.
- **Reversal:** a measured pure-Rust MD reaching ≥ 10¹¹ atom-steps/h (Tg descriptor becomes comfortable), or an owner
  ruling for chained campaigns (P03-10).
- **Materiality:** high. It changes which rungs are built first and what each may claim.

## NULL OR BLOCKED RESULT
Not applicable. The increment is material: the estimates change the MD rung's role from estimator to calibrated
descriptor. They also show E′(1 Hz) has no MD route at any throughput, and that migrant D at service temperature is
10²–10⁴x out of reach. Not done:
- pure-Rust PME or bonded terms (assumed overhead 1.3–1.6x);
- an uncontended host;
- a DFT integral benchmark;
- group-contribution Tg accuracy (the data-only baseline) — its error is not established here, so this output does
  not claim MD is worse or better than it.

## APPENDIX — measurement code and commands (preserved; scratch `/Volumes/SANDISK_SSD/fchem-mor-p03-scratch`)

Commands run (all under `timeout -k 10 600`, at most 8 threads, < 100 MB RSS):

```
rustc -C opt-level=3 -C target-cpu=native --edition 2021 -o ljbench ljbench.rs
rustc -C opt-level=3 -C target-cpu=native --edition 2021 -o ljbench_opt ljbench_opt.rs
./ljbench 20 2.5 200 1 0 4                # LJ bench geometry, round() minimum image
./ljbench_opt 20 2.5 200 1 0 4            # shift-code variant
./ljbench_opt 10 2.5 1600 1 0 4           # 4,000 atoms (cache-resident)
./ljbench_opt 20 5.88 60 {1,8} {0,1} 3    # all-atom-like pair density, +/- erfc Coulomb
./ljbench_opt 20 5.88 60 {4,8} 1 3        # repeat threaded
rustc -C opt-level=3 -C target-cpu=native --edition 2021 -o eigbench eigbench.rs
./eigbench {150,250,500,1000} 3
OMP_NUM_THREADS=8 VECLIB_MAXIMUM_THREADS=8 python3 -I eig_numpy.py
python3 -I derive.py
```

`ljbench.rs` is identical to `ljbench_opt.rs` below except that the list build stores no shift codes, the force loop
uses `dx -= l*(dx*linv).round()` minimum image, and the integrator wraps positions every step. The optimised variant
was produced from it by a scripted text substitution.

### ljbench_opt.rs

```
// Disposable micro-benchmark for MOR run 20261127T185330Z, assignment P03.
// Lennard-Jones fluid (reduced units), FCC start, rho*=0.8442, T*~0.72,
// half Verlet neighbor list built from a cell list, velocity Verlet NVE,
// list rebuilt every 20 steps (same protocol as the LAMMPS "lj" bench input).
// Optional real-space Ewald (erfc-damped) Coulomb on alternating +/-q charges
// to mimic the per-pair cost of an all-atom force field's short-range part.
// Multithreading: contiguous i-chunks, thread-local force buffers, then reduction.
// Usage: ljbench <ncell> <rc> <nsteps> <nthreads> <coul 0|1> <reps>
use std::time::Instant;

fn erfc_as(x: f64) -> (f64, f64) {
    // Abramowitz & Stegun 7.1.26, |err| < 1.5e-7; returns (erfc(x), exp(-x^2))
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let e = (-x * x).exp();
    let poly = t * (0.254829592 + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    (poly * e, e)
}

struct Sys {
    n: usize,
    l: f64,
    x: Vec<f64>, y: Vec<f64>, z: Vec<f64>,
    vx: Vec<f64>, vy: Vec<f64>, vz: Vec<f64>,
    fx: Vec<f64>, fy: Vec<f64>, fz: Vec<f64>,
    q: Vec<f64>,
    off: Vec<u32>, nb: Vec<u32>, sc: Vec<u8>, shifts: [[f64;3];27],
}

fn build_list(s: &mut Sys, rlist: f64) {
    let nc = ((s.l / rlist).floor() as usize).max(3);
    let cs = s.l / nc as f64;
    let mut head = vec![u32::MAX; nc * nc * nc];
    let mut next = vec![u32::MAX; s.n];
    let cidx = |v: f64| -> usize { let c = (v / cs) as isize; (c.rem_euclid(nc as isize)) as usize };
    for i in 0..s.n {
        let c = (cidx(s.x[i]) * nc + cidx(s.y[i])) * nc + cidx(s.z[i]);
        next[i] = head[c];
        head[c] = i as u32;
    }
    let rl2 = rlist * rlist;
    let l = s.l; let linv = 1.0 / l;
    s.off.clear(); s.nb.clear(); s.sc.clear();
    for i in 0..s.n { s.x[i] = s.x[i].rem_euclid(l); s.y[i] = s.y[i].rem_euclid(l); s.z[i] = s.z[i].rem_euclid(l); }
    s.off.push(0);
    for i in 0..s.n {
        let (cx, cy, cz) = (cidx(s.x[i]) as isize, cidx(s.y[i]) as isize, cidx(s.z[i]) as isize);
        for dx in -1..=1isize { for dy in -1..=1isize { for dz in -1..=1isize {
            let c = ((((cx + dx).rem_euclid(nc as isize)) as usize * nc + ((cy + dy).rem_euclid(nc as isize)) as usize) * nc
                + ((cz + dz).rem_euclid(nc as isize)) as usize) as usize;
            let mut j = head[c];
            while j != u32::MAX {
                let ju = j as usize;
                if ju > i {
                    let mut ddx = s.x[i] - s.x[ju]; ddx -= l * (ddx * linv).round();
                    let mut ddy = s.y[i] - s.y[ju]; ddy -= l * (ddy * linv).round();
                    let mut ddz = s.z[i] - s.z[ju]; ddz -= l * (ddz * linv).round();
                    if ddx * ddx + ddy * ddy + ddz * ddz < rl2 {
                        s.nb.push(j);
                        let ix = (-( (s.x[i] - s.x[ju]) * linv).round()) as i32 + 1;
                        let iy = (-( (s.y[i] - s.y[ju]) * linv).round()) as i32 + 1;
                        let iz = (-( (s.z[i] - s.z[ju]) * linv).round()) as i32 + 1;
                        s.sc.push(((ix * 3 + iy) * 3 + iz) as u8);
                    }
                }
                j = next[ju];
            }
        }}}
        s.off.push(s.nb.len() as u32);
    }
}

// returns (potential energy, pairs inside cutoff) for atoms lo..hi into the given buffers
fn force_chunk(s: &Sys, lo: usize, hi: usize, rc2: f64, coul: bool, alpha: f64,
               fx: &mut [f64], fy: &mut [f64], fz: &mut [f64]) -> (f64, u64) {
    let two_a_rpi = 2.0 * alpha / std::f64::consts::PI.sqrt();
    let mut pe = 0.0; let mut cnt = 0u64;
    for i in lo..hi {
        let (xi, yi, zi, qi) = (s.x[i], s.y[i], s.z[i], s.q[i]);
        let (mut fxi, mut fyi, mut fzi) = (0.0, 0.0, 0.0);
        for k in s.off[i] as usize..s.off[i + 1] as usize {
            let j = s.nb[k] as usize;
            let sh = &s.shifts[s.sc[k] as usize];
            let dx = xi - s.x[j] + sh[0];
            let dy = yi - s.y[j] + sh[1];
            let dz = zi - s.z[j] + sh[2];
            let r2 = dx * dx + dy * dy + dz * dz;
            if r2 < rc2 {
                cnt += 1;
                let sr2 = 1.0 / r2;
                let sr6 = sr2 * sr2 * sr2;
                let mut fr = 48.0 * sr6 * (sr6 - 0.5) * sr2;
                pe += 4.0 * sr6 * (sr6 - 1.0);
                if coul {
                    let r = r2.sqrt();
                    let qq = qi * s.q[j];
                    let (ec, ex) = erfc_as(alpha * r);
                    let rinv = 1.0 / r;
                    pe += qq * ec * rinv;
                    fr += qq * (ec * rinv + two_a_rpi * ex) * sr2;
                }
                fxi += fr * dx; fyi += fr * dy; fzi += fr * dz;
                fx[j] -= fr * dx; fy[j] -= fr * dy; fz[j] -= fr * dz;
            }
        }
        fx[i] += fxi; fy[i] += fyi; fz[i] += fzi;
    }
    (pe, cnt)
}

fn forces(s: &mut Sys, rc2: f64, coul: bool, alpha: f64, nth: usize, bufs: &mut Vec<[Vec<f64>; 3]>, bounds: &[usize]) -> (f64, u64) {
    let n = s.n;
    if nth == 1 {
        let (mut fx, mut fy, mut fz) = (std::mem::take(&mut s.fx), std::mem::take(&mut s.fy), std::mem::take(&mut s.fz));
        fx.iter_mut().for_each(|v| *v = 0.0); fy.iter_mut().for_each(|v| *v = 0.0); fz.iter_mut().for_each(|v| *v = 0.0);
        let r = force_chunk(s, 0, n, rc2, coul, alpha, &mut fx, &mut fy, &mut fz);
        s.fx = fx; s.fy = fy; s.fz = fz;
        return r;
    }
    let sref: &Sys = s;
    let results: Vec<(f64, u64)> = std::thread::scope(|sc| {
        let mut hs = Vec::new();
        for (t, b) in bufs.iter_mut().enumerate() {
            let (lo, hi) = (bounds[t], bounds[t + 1]);
            hs.push(sc.spawn(move || {
                let [bx, by, bz] = b;
                bx.iter_mut().for_each(|v| *v = 0.0); by.iter_mut().for_each(|v| *v = 0.0); bz.iter_mut().for_each(|v| *v = 0.0);
                force_chunk(sref, lo, hi, rc2, coul, alpha, bx, by, bz)
            }));
        }
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for i in 0..n {
        let (mut a, mut b, mut c) = (0.0, 0.0, 0.0);
        for t in 0..nth { a += bufs[t][0][i]; b += bufs[t][1][i]; c += bufs[t][2][i]; }
        s.fx[i] = a; s.fy[i] = b; s.fz[i] = c;
    }
    results.iter().fold((0.0, 0u64), |acc, r| (acc.0 + r.0, acc.1 + r.1))
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ncell: usize = a.get(1).map(|v| v.parse().unwrap()).unwrap_or(20);
    let rc: f64 = a.get(2).map(|v| v.parse().unwrap()).unwrap_or(2.5);
    let nsteps: usize = a.get(3).map(|v| v.parse().unwrap()).unwrap_or(200);
    let nth: usize = a.get(4).map(|v| v.parse().unwrap()).unwrap_or(1);
    let coul: bool = a.get(5).map(|v| v == "1").unwrap_or(false);
    let reps: usize = a.get(6).map(|v| v.parse().unwrap()).unwrap_or(3);
    let rho = 0.8442; let skin = 0.3; let dt = 0.005; let every = 20;
    let alpha = 3.2 / rc; // erfc(alpha*rc) ~ 6e-6
    let lat = (4.0f64 / rho).cbrt();
    let n = 4 * ncell * ncell * ncell;
    let l = lat * ncell as f64;
    let mut s = Sys { n, l, x: vec![0.0; n], y: vec![0.0; n], z: vec![0.0; n], vx: vec![0.0; n], vy: vec![0.0; n], vz: vec![0.0; n],
        fx: vec![0.0; n], fy: vec![0.0; n], fz: vec![0.0; n], q: vec![0.0; n], off: Vec::new(), nb: Vec::new(), sc: Vec::new(), shifts: [[0.0;3];27] };
    for ix in 0..3 { for iy in 0..3 { for iz in 0..3 {
        s.shifts[(ix*3+iy)*3+iz] = [(ix as f64 - 1.0) * l, (iy as f64 - 1.0) * l, (iz as f64 - 1.0) * l];
    }}}
    let basis = [(0.0, 0.0, 0.0), (0.5, 0.5, 0.0), (0.5, 0.0, 0.5), (0.0, 0.5, 0.5)];
    let mut idx = 0;
    let mut seed: u64 = 0x9E3779B97F4A7C15;
    let mut rnd = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5 };
    for i in 0..ncell { for j in 0..ncell { for k in 0..ncell { for b in basis.iter() {
        s.x[idx] = (i as f64 + b.0) * lat; s.y[idx] = (j as f64 + b.1) * lat; s.z[idx] = (k as f64 + b.2) * lat;
        s.vx[idx] = rnd(); s.vy[idx] = rnd(); s.vz[idx] = rnd();
        s.q[idx] = if idx % 2 == 0 { 0.4 } else { -0.4 };
        idx += 1;
    }}}}
    // remove COM velocity, scale to T*=1.44 (melts FCC; equilibrates near 0.72 like LAMMPS lj bench)
    let (mx, my, mz) = (s.vx.iter().sum::<f64>() / n as f64, s.vy.iter().sum::<f64>() / n as f64, s.vz.iter().sum::<f64>() / n as f64);
    for i in 0..n { s.vx[i] -= mx; s.vy[i] -= my; s.vz[i] -= mz; }
    let ke: f64 = (0..n).map(|i| s.vx[i] * s.vx[i] + s.vy[i] * s.vy[i] + s.vz[i] * s.vz[i]).sum::<f64>() * 0.5;
    let t0 = 2.0 * ke / (3.0 * n as f64); let sc = (1.44 / t0).sqrt();
    for i in 0..n { s.vx[i] *= sc; s.vy[i] *= sc; s.vz[i] *= sc; }
    let rc2 = rc * rc; let rlist = rc + skin;
    let mut bufs: Vec<[Vec<f64>; 3]> = (0..nth).map(|_| [vec![0.0; n], vec![0.0; n], vec![0.0; n]]).collect();
    let bounds: Vec<usize> = (0..=nth).map(|t| t * n / nth).collect(); // rebalanced below by pair count
    let mut bounds = bounds;
    build_list(&mut s, rlist);
    // balance by list length (half list is triangular in index)
    if nth > 1 {
        let tot = s.nb.len(); let mut t = 1; bounds = vec![0];
        for i in 0..n { if t < nth && s.off[i] as usize >= t * tot / nth { bounds.push(i); t += 1; } }
        while bounds.len() < nth { bounds.push(n); } bounds.push(n);
    }
    let (pe0, _) = forces(&mut s, rc2, coul, alpha, nth, &mut bufs, &bounds);
    let ke0: f64 = (0..n).map(|i| s.vx[i] * s.vx[i] + s.vy[i] * s.vy[i] + s.vz[i] * s.vz[i]).sum::<f64>() * 0.5;
    println!("N={} L={:.3} rc={} rlist={} coul={} threads={} list_pairs_per_atom={:.1}", n, l, rc, rlist, coul, nth, s.nb.len() as f64 / n as f64);
    let mut best = f64::MAX; let mut best_force = 0.0; let mut best_list = 0.0; let mut pairs_in = 0u64;
    let mut e_first = (pe0 + ke0) / n as f64; let mut e_last = e_first;
    for rep in 0..reps {
        let (mut tf, mut tl) = (0.0, 0.0); let mut cnt_tot = 0u64; let mut pe = 0.0;
        let t_all = Instant::now();
        for step in 0..nsteps {
            for i in 0..n {
                s.vx[i] += 0.5 * dt * s.fx[i]; s.vy[i] += 0.5 * dt * s.fy[i]; s.vz[i] += 0.5 * dt * s.fz[i];
                s.x[i] += dt * s.vx[i]; s.y[i] += dt * s.vy[i]; s.z[i] += dt * s.vz[i];
            }
            if step % every == 0 { let t = Instant::now(); build_list(&mut s, rlist); tl += t.elapsed().as_secs_f64(); }
            let t = Instant::now();
            let (p, c) = forces(&mut s, rc2, coul, alpha, nth, &mut bufs, &bounds);
            tf += t.elapsed().as_secs_f64(); pe = p; cnt_tot += c;
            for i in 0..n { s.vx[i] += 0.5 * dt * s.fx[i]; s.vy[i] += 0.5 * dt * s.fy[i]; s.vz[i] += 0.5 * dt * s.fz[i]; }
        }
        let tall = t_all.elapsed().as_secs_f64();
        let ke: f64 = (0..n).map(|i| s.vx[i] * s.vx[i] + s.vy[i] * s.vy[i] + s.vz[i] * s.vz[i]).sum::<f64>() * 0.5;
        if rep == 0 { e_first = (pe + ke) / n as f64; }
        e_last = (pe + ke) / n as f64;
        let tstar = 2.0 * ke / (3.0 * n as f64);
        println!("rep {} wall={:.3}s force={:.3}s list={:.3}s ns/atom-step={:.1} ns/pair(in-cut)={:.2} pairs_in_cut/atom={:.1} T*={:.3} E/N={:.5}",
            rep, tall, tf, tl, tall * 1e9 / (n * nsteps) as f64, tf * 1e9 / cnt_tot as f64, cnt_tot as f64 / (n * nsteps) as f64, tstar, e_last);
        if tall < best { best = tall; best_force = tf; best_list = tl; pairs_in = cnt_tot; }
    }
    println!("BEST wall={:.3}s ns/atom-step={:.1} force_ns/pair={:.2} list_frac={:.2} pairs_in_cut/atom={:.1} E/N drift (rep0->last)={:.2e}",
        best, best * 1e9 / (n * nsteps) as f64, best_force * 1e9 / pairs_in as f64, best_list / best, pairs_in as f64 / (n * nsteps) as f64, e_last - e_first);
}
```

### eigbench.rs

```
// Disposable micro-benchmark (MOR run 20261127T185330Z, P03): dense symmetric
// eigendecomposition (eigenvalues + eigenvectors), Householder tridiagonalization
// + implicit QL (JAMA/EISPACK tred2/tql2 algorithm), straightforward scalar Rust.
// Usage: eigbench <n> <reps>
use std::time::Instant;

fn tred2(n: usize, v: &mut [f64], d: &mut [f64], e: &mut [f64]) {
    let idx = |i: usize, j: usize| i * n + j;
    for j in 0..n { d[j] = v[idx(n - 1, j)]; }
    for i in (1..n).rev() {
        let mut scale = 0.0; let mut h = 0.0;
        for k in 0..i { scale += d[k].abs(); }
        if scale == 0.0 {
            e[i] = d[i - 1];
            for j in 0..i { d[j] = v[idx(i - 1, j)]; v[idx(i, j)] = 0.0; v[idx(j, i)] = 0.0; }
        } else {
            for k in 0..i { d[k] /= scale; h += d[k] * d[k]; }
            let mut f = d[i - 1];
            let mut g = h.sqrt(); if f > 0.0 { g = -g; }
            e[i] = scale * g; h -= f * g; d[i - 1] = f - g;
            for j in 0..i { e[j] = 0.0; }
            for j in 0..i {
                f = d[j]; v[idx(j, i)] = f; g = e[j] + v[idx(j, j)] * f;
                for k in j + 1..i { g += v[idx(k, j)] * d[k]; e[k] += v[idx(k, j)] * f; }
                e[j] = g;
            }
            f = 0.0;
            for j in 0..i { e[j] /= h; f += e[j] * d[j]; }
            let hh = f / (h + h);
            for j in 0..i { e[j] -= hh * d[j]; }
            for j in 0..i {
                f = d[j]; g = e[j];
                for k in j..i { v[idx(k, j)] -= f * e[k] + g * d[k]; }
                d[j] = v[idx(i - 1, j)]; v[idx(i, j)] = 0.0;
            }
        }
        d[i] = h;
    }
    for i in 0..n - 1 {
        v[idx(n - 1, i)] = v[idx(i, i)]; v[idx(i, i)] = 1.0;
        let h = d[i + 1];
        if h != 0.0 {
            for k in 0..=i { d[k] = v[idx(k, i + 1)] / h; }
            for j in 0..=i {
                let mut g = 0.0;
                for k in 0..=i { g += v[idx(k, i + 1)] * v[idx(k, j)]; }
                for k in 0..=i { v[idx(k, j)] -= g * d[k]; }
            }
        }
        for k in 0..=i { v[idx(k, i + 1)] = 0.0; }
    }
    for j in 0..n { d[j] = v[idx(n - 1, j)]; v[idx(n - 1, j)] = 0.0; }
    v[idx(n - 1, n - 1)] = 1.0; e[0] = 0.0;
}

fn tql2(n: usize, v: &mut [f64], d: &mut [f64], e: &mut [f64]) {
    let idx = |i: usize, j: usize| i * n + j;
    for i in 1..n { e[i - 1] = e[i]; }
    e[n - 1] = 0.0;
    let mut f = 0.0; let mut tst1: f64 = 0.0; let eps = f64::EPSILON;
    for l in 0..n {
        tst1 = tst1.max(d[l].abs() + e[l].abs());
        let mut m = l;
        while m < n { if e[m].abs() <= eps * tst1 { break; } m += 1; }
        if m > l {
            loop {
                let mut g = d[l];
                let mut p = (d[l + 1] - g) / (2.0 * e[l]);
                let mut r = p.hypot(1.0); if p < 0.0 { r = -r; }
                d[l] = e[l] / (p + r); d[l + 1] = e[l] * (p + r);
                let dl1 = d[l + 1]; let mut h = g - d[l];
                for i in l + 2..n { d[i] -= h; }
                f += h;
                p = d[m];
                let (mut c, mut c2, mut c3) = (1.0, 1.0, 1.0);
                let el1 = e[l + 1]; let (mut s, mut s2) = (0.0, 0.0);
                for i in (l..m).rev() {
                    c3 = c2; c2 = c; s2 = s;
                    g = c * e[i]; h = c * p; r = p.hypot(e[i]);
                    e[i + 1] = s * r; s = e[i] / r; c = p / r;
                    p = c * d[i] - s * g; d[i + 1] = h + s * (c * g + s * d[i]);
                    for k in 0..n {
                        h = v[idx(k, i + 1)];
                        v[idx(k, i + 1)] = s * v[idx(k, i)] + c * h;
                        v[idx(k, i)] = c * v[idx(k, i)] - s * h;
                    }
                }
                p = -s * s2 * c3 * el1 * e[l] / dl1; e[l] = s * p; d[l] = c * p;
                if e[l].abs() <= eps * tst1 { break; }
            }
        }
        d[l] += f; e[l] = 0.0;
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a.get(1).map(|v| v.parse().unwrap()).unwrap_or(250);
    let reps: usize = a.get(2).map(|v| v.parse().unwrap()).unwrap_or(3);
    let mut seed: u64 = 12345;
    let mut rnd = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5 };
    let mut a0 = vec![0.0; n * n];
    for i in 0..n { for j in 0..=i { let x = rnd(); a0[i * n + j] = x; a0[j * n + i] = x; } }
    let mut best = f64::MAX; let mut resid = 0.0;
    for _ in 0..reps {
        let mut v = a0.clone(); let mut d = vec![0.0; n]; let mut e = vec![0.0; n];
        let t = Instant::now();
        tred2(n, &mut v, &mut d, &mut e); tql2(n, &mut v, &mut d, &mut e);
        let dt = t.elapsed().as_secs_f64();
        if dt < best { best = dt; }
        // residual check on first eigenpair column: ||A v - lambda v||
        let mut r2 = 0.0;
        for i in 0..n { let mut s = 0.0; for k in 0..n { s += a0[i * n + k] * v[k * n]; } r2 += (s - d[0] * v[i * n]).powi(2); }
        resid = r2.sqrt();
    }
    println!("n={} best_seconds={:.5} residual_col0={:.2e}", n, best, resid);
}
```

### eig_numpy.py

```
import sys, time, numpy as np
np.show_config(mode="dicts") if False else None
rng = np.random.default_rng(1)
for n in (150, 250, 500, 1000):
    a = rng.random((n, n)) - 0.5; a = (a + a.T) / 2
    best = 1e9
    for _ in range(3):
        t = time.perf_counter(); w, v = np.linalg.eigh(a); best = min(best, time.perf_counter() - t)
    print(f"numpy n={n} best_seconds={best:.5f}")
cfg = np.__config__.CONFIG if hasattr(np.__config__, "CONFIG") else {}
print("blas:", cfg.get("Build Dependencies", {}).get("blas", {}).get("name"), cfg.get("Build Dependencies", {}).get("lapack", {}).get("name"))
```

### derive.py

```
import math
print("== 1. Per-run MD budget B_run (atom-steps per 3600 s on 8 cores)")
g_ns_day, g_cores, g_atoms, g_dt = 11.7, 4, 81743, 2.0           # Kutzner 2019, E3-1240v6, MEM
g_as = g_ns_day*1e6/g_dt*g_atoms/86400
print(f"GROMACS2018 E3-1240v6: {g_as:.3e} atom-steps/s on 4 cores = {g_as/4:.3e}/core = {4/g_as*1e6:.2f} us/atom-step/core")
e_as = 28.71*1e6/2*g_atoms/86400
print(f"GROMACS2018 EPYC7401P 24c: {e_as:.3e} atom-steps/s = {e_as/24:.3e}/core")
gro = (8*e_as/24*3600, 8*g_as/4*0.9*3600)
print(f"  -> 8 cores x 3600 s: {gro[0]:.2e} .. {gro[1]:.2e}")
l1 = 228197
lam = (8*0.7*l1*3600, 8*1.0*l1*3600)
print(f"LAMMPS rhodo 1 core {l1} atom-steps/s -> 8 cores x 3600 s: {lam[0]:.2e} .. {lam[1]:.2e}")
# naive Rust: measured short-range 4.34 us/atom-step (1 thr), 1.67-2.08 us (8 thr, contended); full-FF factor 1.3-1.6 (assumption)
rust_lo = 3600/(2.08e-6*1.6)
rust_hi = 3600/(4.34e-6*1.3/(8*0.8))
print(f"naive Rust (measured, x1.3-1.6 for PME/bonded): {rust_lo:.2e} (contended 8-thr) .. {rust_hi:.2e} (ideal 0.8-efficient 8-thr)")
B = {"naive-Rust": (rust_lo, rust_hi), "LAMMPS-class": lam, "GROMACS-class": gro}

print("\n== 2. Tg cooling scans")
cases = {"stepwise 15T x 4 ns, 10k-20k atoms, 1-2 fs": (15*4e-9, (1e4, 2e4), (1e-15, 2e-15)),
         "continuous 300 K @100 K/ns (3 ns), 10k atoms, 1-2 fs": (3e-9, (1e4, 1e4), (1e-15, 2e-15))}
for name, (t, (na, nb), (dta, dtb)) in cases.items():
    lo, hi = t/dtb*na, t/dta*nb
    print(f"{name}: {lo:.2e} .. {hi:.2e} atom-steps per replica")
    for k, (bl, bh) in B.items():
        print(f"    / {k}: {lo/bh:.1f} .. {hi/bl:.1f} x budget")
q_dsc = 10/60
for q in (5e9, 1e11):
    print(f"cooling {q:.0e} K/s vs DSC 10 K/min: {math.log10(q/q_dsc):.1f} decades")
def wlf_x(D, C1, C2):
    return C2*D/(C1-D) if C1 > D else float('inf')
for D in (10.5, 11.8):
    vals = {(C1, C2): wlf_x(D, C1, C2) for C1 in (15, 17.44, 20) for C2 in (30, 51.6, 80)}
    print(f"  WLF Tg offset for {D} decades: universal(17.44,51.6)={wlf_x(D,17.44,51.6):.0f} K; grid min {min(vals.values()):.0f} K max {max(vals.values()):.0f} K")
print(f"  WLF dTg/dlog q at lab rate: {51.6*17.44/17.44**2:.1f} K/decade; at 10 decades: {51.6*17.44/(17.44-10)**2:.1f} K/decade")

print("\n== 3. Migrant diffusion")
for D in (1e-10, 1e-11, 1e-12, 1e-13, 1e-14):
    print(f"D={D:.0e} m2/s: t(MSD=1 nm2)={1e-18/(6*D)*1e9:.3g} ns, t(MSD=10 nm2)={1e-17/(6*D)*1e9:.3g} ns")
for k, (bl, bh) in B.items():
    tl, th = bl/1.5e4*1e-15, bh/1.5e4*2e-15
    print(f"{k}: 15k-atom box gets {tl*1e9:.2f} .. {th*1e9:.2f} ns per run; D_min(1 nm2) = {1e-18/(6*th):.1e} .. {1e-18/(6*tl):.1e} m2/s")
bj = 59840*140e-9/1e-15
print(f"Bujok 2025 protocol: {bj:.2e} atom-steps")
for k, (bl, bh) in B.items():
    print(f"    / {k}: {bj/bh:.0f} .. {bj/bl:.0f} x budget")
for D in (2.1e-14, 4.9e-14, 9.2e-14):
    m = 6*D*120e-9*1e18
    print(f"  MSD over 120 ns at D={D:.1e}: {m:.3f} nm2 (rms {math.sqrt(m):.2f} nm)")

print("\n== 4. Barrier rung")
lo = 15*(4.07e-3+2e-3)+0.05
hi = 25*(16.98e-3+5e-3)+0.15
print(f"naive TB energy+gradient: {lo:.2f} .. {hi:.2f} s (diag measured; Fock 2-5 ms and gradient 0.05-0.15 s assumed)")
for ng in (1500, 6500):
    print(f"  {ng} gradients: {ng*lo:.0f} .. {ng*hi:.0f} s")
for T in (300, 340):
    RT = 1.987204e-3*T
    print(f"T={T} K RT={RT:.3f} kcal/mol: rate factor for barrier error 1,1.58,2.67,5,10 kcal/mol = " + ", ".join(f"{math.exp(d/RT):.3g}" for d in (1, 1.58, 2.67, 5, 10)))

print("\n== 5. Network-theory modulus vs Dahlquist (G' = 0.1 MPa), T = 305 K, rho = 1150 kg/m3")
R, T, G = 8.314462618, 305.15, 1e5
for label, fac in (("affine", 1.0), ("phantom f=4", 0.5), ("phantom f=3", 1/3)):
    nu = G/(fac*R*T)
    print(f"  {label}: nu_e < {nu:.0f} mol/m3  <=> Mc > {1150/nu:.1f} kg/mol")
for Mc in (1.0, 2.0, 5.0):
    nu = 1150/Mc
    g = nu*R*T
    print(f"  Mc={Mc} kg/mol: nu={nu:.0f} mol/m3, G_affine={g/1e6:.2f} MPa, E=3G={3*g/1e6:.2f} MPa")
print("  MD window vs 1 Hz: log10(0.159 s / 1 ns) = %.1f, / 5 ns = %.1f decades" % (math.log10(1/(2*math.pi)/1e-9), math.log10(1/(2*math.pi)/5e-9)))
for Tg in (250, 280):
    x = 305.15-Tg
    L0 = -17.44*x/(51.6+x)
    for need in (7.5, 8.2):
        L = L0-need
        if -L >= 17.44:
            print(f"  Tg={Tg} K: log aT(305)={L0:.1f}; need {L:.1f} -> beyond WLF asymptote (-17.44): unreachable by heating")
        else:
            xs = 51.6*(-L)/(17.44+L)
            print(f"  Tg={Tg} K: log aT(305)={L0:.1f}; need {L:.1f} -> T_sim = {Tg+xs:.0f} K")

print("\n== 6. PCM-foam microstructure conduction")
for rve_mm, vox_um in ((2, 3), (3, 3), (2, 5), (3, 10)):
    n = rve_mm*1e-3/(vox_um*1e-6)
    N = n**3
    print(f"  RVE {rve_mm} mm @ {vox_um} um: {n:.0f}^3 = {N:.2e} voxels; f64 PCG 41 B/vox = {N*41/2**30:.1f} GiB; f32 21 B/vox = {N*21/2**30:.1f} GiB; "
          f"t/iter @100 GB/s (80 B/vox) = {N*80/100e9:.2f} s; 3 loads x {n:.0f}-{2*n:.0f} its = {3*n*N*80/100e9/60:.0f}-{6*n*N*80/100e9/60:.0f} min")
for k, rho, c in ((0.035, 50, 1500), (0.05, 90, 1500)):
    a = k/(rho*c)
    print(f"  foam k={k} rho={rho}: alpha={a:.1e} m2/s, delta(1 s)={math.sqrt(a*1)*1e3:.2f} mm, delta(10 s)={math.sqrt(a*10)*1e3:.2f} mm, e={math.sqrt(k*rho*c):.0f} W s^0.5/m2K")
fs, d = 60/1150, 0.5e-3
beta = 4.1*math.sqrt(fs)/d
krad = 16*5.670374e-8*300**3/(3*beta)
print(f"  Glicksman-type radiative estimate: f_s={fs:.3f}, d=0.5 mm: beta={beta:.0f} 1/m, k_rad={krad*1e3:.1f} mW/mK")
dx = 3e-6
print(f"  explicit dt limit (air alpha 2.2e-5, dx 3 um): {dx**2/(6*2.2e-5):.1e} s -> steps for 10 s contact: {10/(dx**2/(6*2.2e-5)):.1e}")
```

### Raw outputs

```
--- run_lj_rc2.5_t1.txt
N=32000 L=33.592 rc=2.5 rlist=2.8 coul=false threads=1 list_pairs_per_atom=39.0
rep 0 wall=2.154s force=1.625s list=0.460s ns/atom-step=336.5 ns/pair(in-cut)=9.24 pairs_in_cut/atom=27.5 T*=0.759 E/N=-4.62263
rep 1 wall=2.287s force=1.665s list=0.552s ns/atom-step=357.3 ns/pair(in-cut)=9.44 pairs_in_cut/atom=27.6 T*=0.736 E/N=-4.62208
rep 2 wall=2.482s force=1.925s list=0.488s ns/atom-step=387.8 ns/pair(in-cut)=10.93 pairs_in_cut/atom=27.5 T*=0.723 E/N=-4.62169
rep 3 wall=2.144s force=1.579s list=0.494s ns/atom-step=335.0 ns/pair(in-cut)=8.98 pairs_in_cut/atom=27.5 T*=0.711 E/N=-4.62064
BEST wall=2.144s ns/atom-step=335.0 force_ns/pair=8.98 list_frac=0.23 pairs_in_cut/atom=27.5 E/N drift (rep0->last)=1.99e-3
--- run_opt_lj_rc2.5_t1.txt
N=32000 L=33.592 rc=2.5 rlist=2.8 coul=false threads=1 list_pairs_per_atom=39.0
rep 0 wall=1.839s force=1.288s list=0.495s ns/atom-step=287.4 ns/pair(in-cut)=7.32 pairs_in_cut/atom=27.5 T*=0.759 E/N=-4.62263
rep 1 wall=1.905s force=1.327s list=0.517s ns/atom-step=297.6 ns/pair(in-cut)=7.52 pairs_in_cut/atom=27.6 T*=0.736 E/N=-4.62208
rep 2 wall=1.936s force=1.361s list=0.516s ns/atom-step=302.6 ns/pair(in-cut)=7.73 pairs_in_cut/atom=27.5 T*=0.723 E/N=-4.62169
rep 3 wall=1.916s force=1.318s list=0.540s ns/atom-step=299.4 ns/pair(in-cut)=7.50 pairs_in_cut/atom=27.5 T*=0.711 E/N=-4.62064
BEST wall=1.839s ns/atom-step=287.4 force_ns/pair=7.32 list_frac=0.27 pairs_in_cut/atom=27.5 E/N drift (rep0->last)=1.99e-3
--- run_opt_lj_rc2.5_t1_N4000.txt
rep 3 wall=1.998s force=1.289s list=0.646s ns/atom-step=312.1 ns/pair(in-cut)=7.35 pairs_in_cut/atom=27.4 T*=0.705 E/N=-4.62012
BEST wall=1.969s ns/atom-step=307.6 force_ns/pair=7.28 list_frac=0.32 pairs_in_cut/atom=27.4 E/N drift (rep0->last)=-5.09e-4
--- run_opt_matrix.txt
== rc=5.88 threads=1 coul=0
N=32000 L=33.592 rc=5.88 rlist=6.18 coul=false threads=1 list_pairs_per_atom=443.0
rep 0 wall=5.275s force=3.837s list=1.415s ns/atom-step=2747.4 ns/pair(in-cut)=5.67 pairs_in_cut/atom=352.6 T*=0.752 E/N=-5.02496
rep 1 wall=4.741s force=3.456s list=1.269s ns/atom-step=2469.5 ns/pair(in-cut)=5.06 pairs_in_cut/atom=356.0 T*=0.760 E/N=-5.02502
rep 2 wall=4.889s force=3.530s list=1.337s ns/atom-step=2546.4 ns/pair(in-cut)=5.16 pairs_in_cut/atom=356.5 T*=0.762 E/N=-5.02506
BEST wall=4.741s ns/atom-step=2469.5 force_ns/pair=5.06 list_frac=0.27 pairs_in_cut/atom=356.0 E/N drift (rep0->last)=-1.06e-4
real 15.49
user 14.10
== rc=5.88 threads=1 coul=1
N=32000 L=33.592 rc=5.88 rlist=6.18 coul=true threads=1 list_pairs_per_atom=443.0
rep 0 wall=8.718s force=7.257s list=1.443s ns/atom-step=4540.8 ns/pair(in-cut)=10.72 pairs_in_cut/atom=352.6 T*=0.752 E/N=-5.08322
rep 1 wall=8.329s force=6.998s list=1.315s ns/atom-step=4338.1 ns/pair(in-cut)=10.24 pairs_in_cut/atom=356.0 T*=0.761 E/N=-5.08329
rep 2 wall=8.766s force=7.297s list=1.448s ns/atom-step=4565.6 ns/pair(in-cut)=10.66 pairs_in_cut/atom=356.4 T*=0.763 E/N=-5.08333
BEST wall=8.329s ns/atom-step=4338.1 force_ns/pair=10.24 list_frac=0.16 pairs_in_cut/atom=356.0 E/N drift (rep0->last)=-1.03e-4
real 26.42
user 23.93
== rc=5.88 threads=8 coul=1
N=32000 L=33.592 rc=5.88 rlist=6.18 coul=true threads=8 list_pairs_per_atom=443.0
rep 0 wall=3.500s force=1.883s list=1.594s ns/atom-step=1822.8 ns/pair(in-cut)=2.78 pairs_in_cut/atom=352.6 T*=0.752 E/N=-5.08322
rep 1 wall=3.219s force=1.886s list=1.307s ns/atom-step=1676.7 ns/pair(in-cut)=2.76 pairs_in_cut/atom=356.0 T*=0.761 E/N=-5.08329
rep 2 wall=3.200s force=1.818s list=1.358s ns/atom-step=1666.5 ns/pair(in-cut)=2.66 pairs_in_cut/atom=356.4 T*=0.763 E/N=-5.08333
BEST wall=3.200s ns/atom-step=1666.5 force_ns/pair=2.66 list_frac=0.42 pairs_in_cut/atom=356.4 E/N drift (rep0->last)=-1.03e-4
real 10.48
user 26.63
== rc=2.5 threads=8 coul=0
N=32000 L=33.592 rc=2.5 rlist=2.8 coul=false threads=8 list_pairs_per_atom=39.0
rep 0 wall=0.734s force=0.554s list=0.156s ns/atom-step=382.2 ns/pair(in-cut)=10.57 pairs_in_cut/atom=27.3 T*=0.751 E/N=-4.62139
rep 1 wall=0.623s force=0.441s list=0.156s ns/atom-step=324.7 ns/pair(in-cut)=8.35 pairs_in_cut/atom=27.5 T*=0.759 E/N=-4.62222
rep 2 wall=0.553s force=0.357s list=0.172s ns/atom-step=287.9 ns/pair(in-cut)=6.76 pairs_in_cut/atom=27.6 T*=0.761 E/N=-4.62264
BEST wall=0.553s ns/atom-step=287.9 force_ns/pair=6.76 list_frac=0.31 pairs_in_cut/atom=27.6 E/N drift (rep0->last)=-1.25e-3
real 1.99
user 1.89
--- run_opt_threads_repeat.txt
== threads=4
BEST wall=4.643s ns/atom-step=2418.5 force_ns/pair=4.41 list_frac=0.35 pairs_in_cut/atom=356.0 E/N drift (rep0->last)=-1.03e-4
real 15.03
user 26.19
== threads=8
BEST wall=3.998s ns/atom-step=2082.2 force_ns/pair=3.55 list_frac=0.39 pairs_in_cut/atom=352.6 E/N drift (rep0->last)=-1.03e-4
real 13.32
user 27.07
--- run_eig_rust.txt
n=150 best_seconds=0.00407 residual_col0=3.58e-15
n=250 best_seconds=0.01698 residual_col0=6.37e-15
n=500 best_seconds=0.14547 residual_col0=1.13e-14
n=1000 best_seconds=1.63095 residual_col0=2.24e-14
--- run_eig_numpy.txt
numpy n=150 best_seconds=0.00245
numpy n=250 best_seconds=0.00278
numpy n=500 best_seconds=0.01650
numpy n=1000 best_seconds=0.12158
blas: accelerate accelerate
--- derive_out.txt
== 1. Per-run MD budget B_run (atom-steps per 3600 s on 8 cores)
GROMACS2018 E3-1240v6: 5.535e+06 atom-steps/s on 4 cores = 1.384e+06/core = 0.72 us/atom-step/core
GROMACS2018 EPYC7401P 24c: 1.358e+07 atom-steps/s = 5.659e+05/core
  -> 8 cores x 3600 s: 1.63e+10 .. 3.59e+10
LAMMPS rhodo 1 core 228197 atom-steps/s -> 8 cores x 3600 s: 4.60e+09 .. 6.57e+09
naive Rust (measured, x1.3-1.6 for PME/bonded): 1.08e+09 (contended 8-thr) .. 4.08e+09 (ideal 0.8-efficient 8-thr)

== 2. Tg cooling scans
stepwise 15T x 4 ns, 10k-20k atoms, 1-2 fs: 3.00e+11 .. 1.20e+12 atom-steps per replica
    / naive-Rust: 73.5 .. 1109.3 x budget
    / LAMMPS-class: 45.6 .. 260.8 x budget
    / GROMACS-class: 8.4 .. 73.6 x budget
continuous 300 K @100 K/ns (3 ns), 10k atoms, 1-2 fs: 1.50e+10 .. 3.00e+10 atom-steps per replica
    / naive-Rust: 3.7 .. 27.7 x budget
    / LAMMPS-class: 2.3 .. 6.5 x budget
    / GROMACS-class: 0.4 .. 1.8 x budget
cooling 5e+09 K/s vs DSC 10 K/min: 10.5 decades
cooling 1e+11 K/s vs DSC 10 K/min: 11.8 decades
  WLF Tg offset for 10.5 decades: universal(17.44,51.6)=78 K; grid min 33 K max 187 K
  WLF Tg offset for 11.8 decades: universal(17.44,51.6)=108 K; grid min 43 K max 295 K
  WLF dTg/dlog q at lab rate: 3.0 K/decade; at 10 decades: 16.3 K/decade

== 3. Migrant diffusion
D=1e-10 m2/s: t(MSD=1 nm2)=1.67 ns, t(MSD=10 nm2)=16.7 ns
D=1e-11 m2/s: t(MSD=1 nm2)=16.7 ns, t(MSD=10 nm2)=167 ns
D=1e-12 m2/s: t(MSD=1 nm2)=167 ns, t(MSD=10 nm2)=1.67e+03 ns
D=1e-13 m2/s: t(MSD=1 nm2)=1.67e+03 ns, t(MSD=10 nm2)=1.67e+04 ns
D=1e-14 m2/s: t(MSD=1 nm2)=1.67e+04 ns, t(MSD=10 nm2)=1.67e+05 ns
naive-Rust: 15k-atom box gets 0.07 .. 0.54 ns per run; D_min(1 nm2) = 3.1e-10 .. 2.3e-09 m2/s
LAMMPS-class: 15k-atom box gets 0.31 .. 0.88 ns per run; D_min(1 nm2) = 1.9e-10 .. 5.4e-10 m2/s
GROMACS-class: 15k-atom box gets 1.09 .. 4.78 ns per run; D_min(1 nm2) = 3.5e-11 .. 1.5e-10 m2/s
Bujok 2025 protocol: 8.38e+12 atom-steps
    / naive-Rust: 2051 .. 7745 x budget
    / LAMMPS-class: 1275 .. 1821 x budget
    / GROMACS-class: 234 .. 514 x budget
  MSD over 120 ns at D=2.1e-14: 0.015 nm2 (rms 0.12 nm)
  MSD over 120 ns at D=4.9e-14: 0.035 nm2 (rms 0.19 nm)
  MSD over 120 ns at D=9.2e-14: 0.066 nm2 (rms 0.26 nm)

== 4. Barrier rung
naive TB energy+gradient: 0.14 .. 0.70 s (diag measured; Fock 2-5 ms and gradient 0.05-0.15 s assumed)
  1500 gradients: 212 .. 1049 s
  6500 gradients: 917 .. 4547 s
T=300 K RT=0.596 kcal/mol: rate factor for barrier error 1,1.58,2.67,5,10 kcal/mol = 5.35, 14.2, 88.1, 4.39e+03, 1.93e+07
T=340 K RT=0.676 kcal/mol: rate factor for barrier error 1,1.58,2.67,5,10 kcal/mol = 4.39, 10.4, 52, 1.64e+03, 2.68e+06

== 5. Network-theory modulus vs Dahlquist (G' = 0.1 MPa), T = 305 K, rho = 1150 kg/m3
  affine: nu_e < 39 mol/m3  <=> Mc > 29.2 kg/mol
  phantom f=4: nu_e < 79 mol/m3  <=> Mc > 14.6 kg/mol
  phantom f=3: nu_e < 118 mol/m3  <=> Mc > 9.7 kg/mol
  Mc=1.0 kg/mol: nu=1150 mol/m3, G_affine=2.92 MPa, E=3G=8.75 MPa
  Mc=2.0 kg/mol: nu=575 mol/m3, G_affine=1.46 MPa, E=3G=4.38 MPa
  Mc=5.0 kg/mol: nu=230 mol/m3, G_affine=0.58 MPa, E=3G=1.75 MPa
  MD window vs 1 Hz: log10(0.159 s / 1 ns) = 8.2, / 5 ns = 7.5 decades
  Tg=250 K: log aT(305)=-9.0; need -16.5 -> T_sim = 1166 K
  Tg=250 K: log aT(305)=-9.0; need -17.2 -> T_sim = 4111 K
  Tg=280 K: log aT(305)=-5.7; need -13.2 -> T_sim = 441 K
  Tg=280 K: log aT(305)=-5.7; need -13.9 -> T_sim = 484 K

== 6. PCM-foam microstructure conduction
  RVE 2 mm @ 3 um: 667^3 = 2.96e+08 voxels; f64 PCG 41 B/vox = 11.3 GiB; f32 21 B/vox = 5.8 GiB; t/iter @100 GB/s (80 B/vox) = 0.24 s; 3 loads x 667-1333 its = 8-16 min
  RVE 3 mm @ 3 um: 1000^3 = 1.00e+09 voxels; f64 PCG 41 B/vox = 38.2 GiB; f32 21 B/vox = 19.6 GiB; t/iter @100 GB/s (80 B/vox) = 0.80 s; 3 loads x 1000-2000 its = 40-80 min
  RVE 2 mm @ 5 um: 400^3 = 6.40e+07 voxels; f64 PCG 41 B/vox = 2.4 GiB; f32 21 B/vox = 1.3 GiB; t/iter @100 GB/s (80 B/vox) = 0.05 s; 3 loads x 400-800 its = 1-2 min
  RVE 3 mm @ 10 um: 300^3 = 2.70e+07 voxels; f64 PCG 41 B/vox = 1.0 GiB; f32 21 B/vox = 0.5 GiB; t/iter @100 GB/s (80 B/vox) = 0.02 s; 3 loads x 300-600 its = 0-1 min
  foam k=0.035 rho=50: alpha=4.7e-07 m2/s, delta(1 s)=0.68 mm, delta(10 s)=2.16 mm, e=51 W s^0.5/m2K
  foam k=0.05 rho=90: alpha=3.7e-07 m2/s, delta(1 s)=0.61 mm, delta(10 s)=1.92 mm, e=82 W s^0.5/m2K
  Glicksman-type radiative estimate: f_s=0.052, d=0.5 mm: beta=1873 1/m, k_rad=4.4 mW/mK
  explicit dt limit (air alpha 2.2e-5, dx 3 um): 6.8e-08 s -> steps for 10 s contact: 1.5e+08
```
