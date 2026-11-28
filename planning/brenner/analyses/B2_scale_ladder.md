# B2 — Scale ladder: which rungs, in what order, to what depth, and how they hand off

| Field | Value |
|---|---|
| Pass | **B2** (pane cc_2), session `RS-20261127-how-should-frankenchemistry-be`, parent Q-001 |
| Pivotal question | **PQ-2 Scale ladder.** Which bottom-up rungs to build, in which order and to what depth, how they hand off, what each can honestly predict for the two flagships, pure-Rust feasibility and cost on the reference hardware, and a numeric Fermi budget for at least the MD rung. |
| Inputs read | `intake/MO-PASS-B1-B5.md`; `intake/question_of_record.md`; `MOR_CASE.md` (E001–E046); FrankenSim: `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md` §5.8, §5.12, §5.13, §7.6, §7.7, §14; `docs/MATURITY_LEVELS.md`; `docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md` MR46–MR47; `crates/fs-evidence/src/{color.rs,lib.rs,claim_class.rs,discrepancy.rs}`; `crates/fs-material/src/{visco.rs,visco/temperature.rs,thermovisco.rs,coating.rs,healing.rs,phase.rs,phase/composite.rs,phase/crystallization.rs,porous.rs}` module docs; `xtask/src/matdb_pack/constitutive.rs`; `data/matdb/seed-v1` manifests (census below) and three foam/Prony packs; `moonshot-portfolio.json`; READMEs of frankenscipy and frankentorch; `frankentorch/crates/ft-autograd/src/lib.rs` (create_graph). |
| Commits checked (`git -C <repo> log -1 --format=%h`) | frankensim `6383b27aa3`; asupersync `f7ef0be32`; franken_mining `5f6659c3`; franken_accounting `13469530`; franken_robotics `5cc48c94`; frankenscipy `67351c891`; frankentorch `ad57e72b`; frankenjax `fa93fb77`; franken_numpy `5298f1e3`; franken_networkx `16d42659c`; frankensympy `d0b505e8` |
| Executions | X-B2-1 pure-Rust MD timing probe (std only; 270 lines, scratchpad, not in any repo) run through `rch` as `cargo test --release` on a remote **AMD Ryzen Threadripper PRO 5975WX, 32 cores / 64 threads** worker, which counts as the "many-core x86" reference hardware (E004 §5.1). X-B2-2 matdb property census. X-B2-3 consuming-law census. Failed attempt: an Apple-silicon timing. `rch` refused to return a foreign artifact (`RCH-E327: artifact release/mdbench is incompatible with aarch64-apple-darwin`), and a local fallback is refused by policy, so **no M-series number was measured**. |
| Beads | H-B2-A `bb-ky3`, H-B2-B `bb-9z9`, H-B2-C `bb-mxt`, H-B2-D `bb-5rv`, H-B2-E `bb-rhm` (third alternative) |

**Label legend.** **FACT** = verified here and cited (`path:line`, command and output, or E### from MOR_CASE). **DESIGN** = a proposal. **HYPOTHESIS** = testable, with its test named. **TARGET** = a measurable goal. **OPEN** = unresolved, with a fail-closed default. **DERIVATION** = arithmetic from stated inputs (inputs labelled). **[U]** = literature or common practice I could not verify locally; it is context, not proof.

---

## 0. Verdict table (one screen)

| H | One line | Verdict | Confidence | Role in the final design |
|---|---|---|---|---|
| **H-B2-A** (status quo) | Data-only: measured matdb cards feed existing FrankenSim continuum laws; novel chemistry refused | **KILL as architecture. SURVIVES as the mandatory comparator R∅** | high (as comparator) | Every computed rung must beat R∅ for a slot before it is admitted for that slot. Measurement is the only calibration authority. Today R∅ covers **zero** decisive flagship QoIs: 0 packs with storage modulus, WLF, tack, hydrolysis, solubility parameter or crosslink data; 2 Tg packs, neither PU; PCM latent heat only for metals and solders (X-B2-2). |
| **H-B2-B** | Atoms-first: build every rung bottom-up in order; all-atom MD as the workhorse | **KILL as ladder order. MD SURVIVES as a targeted R3 rung (amended)** | medium | MD is admitted per slot, gives anchored deltas only, and runs in the confirmation lane. Direct E′(1 Hz) is short by ≥3×10⁶ in simulated time even at the optimized target; compression set by ~10¹¹; multi-year tack by ~10¹⁴ (§2.3). Tg costs ~7 box-days per candidate at the target. |
| **H-B2-C** | Learned-first: QSPR/ML surrogates and MLIPs trained on open data as primary predictor | **KILL as primary. DOWNGRADE to an [M] emulator lane** | medium | Learned emulators are trained on FrankenChemistry's own rung outputs (no licence exposure) and gated by fs-evidence's out-of-domain refusal. There is no admissible labelled corpus for any decisive durability QoI (X-B2-2; external datasets [U]). |
| **H-B2-D** | Electronic structure decides durability: QM barriers for hydrolysis and oxidation | **DOWNGRADE to an [M] ranking-prior lane** | medium | Affordable barrier error of ±2–3 kcal/mol becomes a 28–154× error in k at 300 K (DERIVATION §2.5). Film hydrolysis also depends on water uptake, acid autocatalysis and catalyst residue [U], none of which a barrier captures. Not started before M12. |
| **H-B2-E** (third alternative) | Middle-out parameter-slot ladder: meso structure rungs first over a group-contribution floor; every rung fills a typed slot of an existing continuum law; molecular rungs admitted per slot by beating R∅ | **SURVIVE (amended)** | medium | **The recommended ladder (§5).** Amendments: (i) a tack criterion consumer and a film-migration consumer must be added, since no FrankenSim law consumes them (X-B2-3); (ii) ideal network theory is bracketed against a non-ideal kinetic Monte Carlo; (iii) rank claims cross scales only through declared monotone maps. |

**Answer in one paragraph.** Build the ladder **middle-out**, not bottom-up and not top-down. The decisive physics of both flagships is mesoscale: network strand density, sol fraction and gel statistics for the coating; cellular scaling, PCM composite calorics and effusivity for the foam. Each of these has a published quantitative model that costs microseconds per candidate. The order is R0 identity (formula, graph, polymer repeat unit) → R1 group contribution plus network/gel statistics → R2 meso adapters (cellular, composite, film migration) → FrankenSim continuum laws that already exist (Prony/fractional Zener, WLF/Arrhenius shift, enthalpy-coordinate PCM composite). Classical MD (R3) arrives second, at M6–M15, for four named slots only: χ/CED, small-molecule D at elevated T, density, and an anchored Tg delta. Each MD slot must beat R1 and R∅ on held-out measured pairs before admission. CG/DPD, QM, MLIP and phase-field are [M] moonshot lanes inside FrankenSim's five-lane cap (E036). The handoff contract is a typed **SlotClaim**: one value, one consuming-law slot, one use class (Rank / Prior / AnchoredDelta / Absolute) and one fs-evidence colour. A computed slot is `Estimated` by construction and can never become `Validated` without an in-regime measurement (FACT: `fs-evidence/src/color.rs:209-239`; plan §5.8 Tier 3, `COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1707`).

---

## 1. Competing hypotheses

Each hypothesis is filed as a bead in this workspace. Descriptions are condensed here; the bead text is canonical.

### H-B2-A — Data-only ladder (status quo / baseline) · `bb-ky3` · origin: proposed
- **Claim.** Every decisive flagship QoI is better served by measured matdb cards fed to existing FrankenSim continuum laws (GeneralizedMaxwell/WLF, enthalpy-coordinate phase, conduction) than by any computed rung. Candidates outside the measured corpus are refused.
- **Mechanism.** The decisive properties depend on process and mesostructure, measurement beats computation inside the corpus, and FrankenSim already executes the consuming laws.
- **Falsifier.** (a) A decisive QoI where a structure-based model beats leave-one-family-out nearest-neighbour interpolation on held-out measurements; or (b) a flagship design query whose candidate set has zero measured coverage, so the baseline answers nothing.
- **Expected evidence.** Thin polymer coverage (E014), cured-state scalars only (E015), 97% unstated uncertainty (E013).
- **Cheapest discriminating test.** Count the matdb packs that carry each decisive QoI (X-B2-2).

### H-B2-B — Atoms-first full ladder · `bb-9z9` · origin: proposed
- **Claim.** Build periodic table → graph → force field → all-atom MD → coarse-grained → continuum in that order. MD produces Tg, E′, D and k, and coarse-graining carries them upward. This yields a bottom-up predictor for both flagships.
- **Mechanism.** Transferable force fields encode chemistry, ensemble averages give properties, and coarse-graining hands them up.
- **Falsifier.** A Fermi budget shows a decisive QoI needs ≥10⁶ more simulated time than is affordable; or the MD Tg offset versus DSC exceeds the Tg gap between competing candidates.
- **Expected evidence.** MD reaches ns–µs, while the QoIs live at 1 Hz and over years; MD cooling rates are 10⁹–10¹² times DSC rates [U]; no MD exists in the suite (E026).
- **Cheapest discriminating test.** A per-QoI Fermi budget anchored on a measured pure-Rust kernel timing (X-B2-1).

### H-B2-C — Learned-first ladder · `bb-mxt` · origin: proposed
- **Claim.** QSPR/ML surrogates (frankentorch) and ML interatomic potentials trained on open polymer and molecular data predict the decisive QoIs; physics rungs only verify.
- **Mechanism.** Data-driven interpolation over large labelled corpora screens faster than physics.
- **Falsifier.** Fewer than ~10² licence-admissible labelled measurements exist for any decisive durability QoI; or out-of-domain error on held-out chemistry families exceeds R∅.
- **Expected evidence.** frankentorch is 0.1.x (E035); the matdb corpus has no tack, aging or DMA data (X-B2-2).
- **Cheapest discriminating test.** A census of admissible labelled data per decisive QoI.

### H-B2-D — Electronic-structure-led durability · `bb-5rv` · origin: proposed
- **Claim.** Tack onset in soft-touch PU is decided by hydrolysis and oxidation rates. A semi-empirical or DFT rung that computes barriers for candidate linkages is therefore the decisive bottom-up contribution.
- **Mechanism.** Transition-state theory turns barriers into rate constants, and linkage choice (ester, carbonate, ether) sets the rate.
- **Falsifier.** The barrier error of an affordable method exceeds the rate ratio between candidate linkages; or tack onset is controlled by migration or sol fraction rather than by scission rate.
- **Expected evidence.** E041 lists migration and scission as co-causes; MR47 forbids service-life prediction from a single formula (E007).
- **Cheapest discriminating test.** Propagate the barrier error to the rate ratio; take a mechanism census of E041 together with the network-rung mechanics (§2.6).

### H-B2-E — Middle-out parameter-slot ladder · `bb-rhm` · **origin: third_alternative**
- **Claim.** The decisive physics of both flagships is mesoscale: network and gel statistics, foam cells, PCM capsule composites, film migration. Build those rungs first, over a cheap group-contribution floor. Every rung emits a typed SlotClaim that an existing FrankenSim law consumes. A molecular rung is admitted per slot only after it beats R∅ on held-out measurements.
- **Mechanism.** Closed-form and recursive meso models take microseconds per candidate. They map formulation variables (index, functionality, M_c, sol fraction, porosity, capsule fraction) onto continuum-law parameters, and calibration flows down from measurement.
- **Falsifier.** For both flagships the meso rungs change no candidate ranking relative to R∅ on held-out measured pairs; or the slot contract cannot express a decisive QoI (for example, tack needs a surface variable that no continuum law consumes).
- **Why it is outside the binary.** The obvious binary is "first-principles bottom-up" against "data-only". H-B2-E rejects both premises. The bottom of the ladder is not where the value is, and data alone cannot design. The ladder is indexed by *consumer slots*, not by *length scale*.
- **Cheapest discriminating test.** A slot map from decisive QoIs to consuming laws (X-B2-3). Then a rank test of network theory against measured plateau modulus and Tg on a small PU series (needs B5's anchor data; not runnable today).

---

## 2. Refuter-first tests

### 2.1 X-B2-2 — corpus census: what can R∅ answer today? (attacks H-B2-A and H-B2-C)

Command (FrankenSim read-only):

```
cd ~/projects/frankensim/data/matdb
for k in glass-transition storage-modulus loss-modulus latent melting compression-set diffusiv \
         permeab prony-modulus wlf tack hydroly solubility-parameter crosslink shore effusiv \
         water-absorption swelling gel; do
  grep -l -i "^property.*$k" */*/manifest.tsv | wc -l; done
```

FACT (output, all packs in `seed-v1`, `kitchen-v1` and `textile-examples`):

| Property keyword | Packs | Which ones / remark |
|---|---|---|
| glass-transition | 2 | `glass-borosilicate-duran-…`, `henkel-loctite-ea9466-seven-day-film-2025` (epoxy). **No PU, no elastomer, no coating Tg.** |
| storage-modulus / loss-modulus | 0 / 0 | No DMA data anywhere. |
| prony-modulus | 2 | Includes `hongda-pu65-deng2025-prony-reference` (5-branch PU seat foam, uncertainty `unstated`, test temperature and moisture flagged unknown: validity rows `source_test_temperature_known 0`). |
| wlf | 0 | No shift constants. |
| latent | 7 | All metals or solders (Al, Cu, Pb, Zn, Sn fusion; SAC305 and Sn63Pb37 DSC). **No paraffin or PCM.** |
| compression-set | 7 | NBR, EPDM, Zotefoams EVA/PE (4), Rogers Bisco HT800 silicone foam. **No PU memory foam.** |
| tack / hydroly / solubility-parameter / crosslink / gel / effusiv / permeab | 0 each | — |
| diffusiv | 18 | Mostly thermal diffusivity (keyword collision); no species-in-polymer diffusivity was found in the spot check. |

**Result.** Falsifier (b) of H-B2-A fires. For both flagships R∅ has zero coverage of the decisive QoIs today, and by construction it can never evaluate a new formulation, which the owner requires (E002). H-B2-A is killed as the architecture. It is kept as R∅, because it remains the right comparator once B5 acquires anchors. The same census kills H-B2-C as the primary predictor: nothing in the local corpus could train a learned predictor for tack, hydrolysis or E′(1 Hz). External datasets are [U] and B5's to survey.

### 2.2 X-B2-3 — consuming-law census: what slots can a rung hand off into? (attacks H-B2-E)

FACT: these laws exist and take parameters that a lower rung could supply:

| FrankenSim consumer | Evidence | Parameter slots it exposes |
|---|---|---|
| `TemperatureShiftModel::WilliamsLandelFerry { c1, c2_k }` and `::Arrhenius { activation_energy_j_mol }`, with a declared calibration temperature band | `crates/fs-material/src/visco/temperature.rs:30-50` | C1, C2 at T_ref; E_a; validity band |
| `GeneralizedMaxwell` (Prony, runtime), `FractionalZener` (fitting form), `lower_to_prony` with a measured in-band error and an out-of-band refusal `FS-MAT-VISCO-OUT-OF-BAND` | `visco.rs:1-27, 276, 391, 805` | E_∞ (equilibrium or rubbery modulus), (E_j, τ_j), fractional order |
| `ThermoMaxwell` (uniaxial thermoviscoelasticity; "no glass-transition plateau … calibration … inferred") | `thermovisco.rs:1-21, 91` | Same branches, plus a modulus multiplier table |
| `coating` (isotropic viscoelastic film; "no missing … curing or moisture data is inferred") | `coating.rs:1-8` | Film spectrum, Poisson ratio, strain envelope |
| Enthalpy-coordinate equilibrium phase state, "neither recognizes material names nor invents melting points, latent heats" | `phase.rs:1-11` | h(T) curve |
| Sensible-matrix / PCM composite calorics (local equilibrium, additive enthalpy and volume) | `phase/composite.rs:1-12` | PCM mass fraction, constituent h(T) |
| Finite-rate crystallization (kinetic crystal fraction as an independent variable) | `phase/crystallization.rs:1-8` | Parent and crystal h(T), rate law (supercooling) |
| Polymer welding mobility dose using the same WLF/Arrhenius shifts | `healing.rs:1-14` | Mobility table |

FACT: these consumers are **absent**. A grep over `crates/**/*.rs` for Flory, Stockmayer, gel point, crosslink density, rubber elasticity, phantom, affine and Macosko returns only a Flory–Rehner poroelastic remark (`fs-porous/src/solver1d.rs:2068`). Grepping for Gibson, Ashby and "cellular solid" returns nothing, and so does Dahlquist|tack. No general solid-film species-diffusion owner with partitioning was found; `fs-porous` is 1-D ALE reactive porous media, food-oriented (E024), and MR46 (moisture and diffusion) is still at [F] (`docs/MATERIAL_REALITY_IMPLEMENTATION_PLAN.md:1431-1445`).

**Result.** H-B2-E's slot contract can express Tg, WLF, Prony, the rubbery modulus and PCM h(T) **today**. It cannot yet express (i) a tack criterion, (ii) surface-layer migration or (iii) cellular scaling, because no consumer exists. This is a partial hit on falsifier clause (b). It amends H-B2-E rather than killing it: those three consumers become FrankenChemistry-owned meso adapters (R2), plus upstream asks (§5.9). The tack criterion is a *derived predicate over E′(ω, T)*, not a new law. It reuses `GeneralizedMaxwell` and `TemperatureShift`.

### 2.3 X-B2-1 — MD Fermi budget, anchored on a measured pure-Rust kernel (attacks H-B2-B)

**What was run.** A std-only Rust velocity-Verlet MD with a cell-list-built full Verlet list (rebuilt every 10 steps), periodic minimum image, deterministic xorshift initial velocities and an fcc start, in reduced LJ units at ρ*=0.8442 and T*₀=0.72. Two kernels:

- `lj-rc2.5` is the classic LJ liquid benchmark.
- `aa-equiv` is a proxy for an all-atom organic polymer. Its cutoff r_c = 5.88σ gives ~720 neighbours inside r_c, which matches ~100 atoms/nm³ with a 1.2 nm cutoff. The kernel adds an erfc-damped Coulomb term (Ewald real space, A&S 7.1.26 erfc).

PME reciprocal space, bonded terms, constraints, thermostat and barostat are **not** included. Build and run: `cargo test --release -- --nocapture` through rch (`CARGO_TARGET_DIR=$BUILD_SSD/fchem-brenner-target`, `RCH_CANONICAL_PROJECT_ROOT=<scratchpad>`). The worker was a shared build host with other builds active, so the numbers are conservative.

FACT (verbatim output, 93.6 s):

```
cpu: model name : AMD Ryzen Threadripper PRO 5975WX 32-Cores | available_parallelism=64
lj-rc2.5             N=32000 threads=1  steps=200  neigh_per_atom=78.0  ns_per_atom_step=1891.7  list_frac=0.342 drift_per_atom=8.54e-5
lj-rc2.5-nve         N=32000 threads=64 steps=1000 neigh_per_atom=78.0  ns_per_atom_step=807.9   list_frac=0.801 drift_per_atom=8.62e-5
aa-equiv-rc5.88+erfc N=32000 threads=1  steps=40   neigh_per_atom=886.0 ns_per_atom_step=28430.0 list_frac=0.230 drift_per_atom=6.81e-5
aa-equiv-rc5.88+erfc N=32000 threads=64 steps=60   neigh_per_atom=886.0 ns_per_atom_step=7372.1  list_frac=0.884 drift_per_atom=7.96e-5
```

Reading the output (DERIVATION from those lines):
- **Integrator sanity.** Over 1000 steps the NVE energy drift is 8.6×10⁻⁵ ε/atom on |E| = 5.25 ε/atom, a relative drift of 1.6×10⁻⁵. The kernel computes real dynamics, so these timings are not timings of a broken loop. The temperature falls to 0.39 because the fcc start melts; that does not matter for cost per pair.
- **Force kernel alone.** `aa-equiv` takes 28.43 × (1 − 0.230) = **21.9 µs/atom-step on one core**, or 24.7 ns per list entry. On 64 threads it takes 7.37 × (1 − 0.884) = **0.86 µs/atom-step aggregate**, a force-kernel speedup of 25.6× on 32 physical cores.
- **Amdahl lesson (DESIGN requirement).** The serial neighbour-list build is 80–88% of wall time at 64 threads. The list build must be parallel from day one.
- **Optimization headroom.** Optimized SIMD cluster-pair CPU MD codes are reported at ~1–2 ns per pair interaction per core [U]. That is 12–25× better than this naive 24.7 ns.

**Cost model (DERIVATION).** All-atom polymer, N = 30,000 atoms. That is a ≈6.7 nm cube: ρ ≈ 1.1 g/cm³ and mean atomic mass ≈ 6.6 g/mol for H-rich organics give 0.100 atoms/Å³. Timestep dt = 2 fs with X–H constraints [U standard practice].

| Quantity | Naive-but-parallel pure Rust (measured kernel ×1.4 for PME, bonded and constraints [U split] ×1.1 for a parallel list) | **TARGET**: optimized pure Rust (10× the naive kernel) |
|---|---|---|
| Aggregate cost per atom-step on the 32-core reference box | 0.86 × 1.4 × 1.1 ≈ **1.3 µs** | **0.13 µs** |
| Wall time per step at N = 30,000 | 39 ms | 3.9 ms |
| Throughput | 2.2×10⁶ steps/day = **4.4 ns/day** | **44 ns/day** |

**Per-QoI budget for one candidate formulation (DERIVATION; protocol lengths are typical published practice [U]).**

| MD workload | Simulated time | Box-days at target (44 ns/day) | Box-days naive (4.4 ns/day) | Honest output |
|---|---|---|---|---|
| W1 density + cohesive energy density → δ, χ (3 boxes × 5 ns × 3 replicas) | 45 ns | 1.0 | 10 | Rank / Prior for compatibility, partition and plasticizer selection |
| W2 Tg by stepwise cooling (16 T × 5 ns × 3 replicas, plus network build and anneal 3 × 20 ns) | 300 ns | **6.8** | 68 | **AnchoredDelta** only (see the cooling-rate gap below) |
| W3 small-molecule D in a rubbery matrix (2 elevated T × 50 ns × 3 replicas) | 300 ns | 6.8 | 68 | Rank at T ≫ Tg; prior for free-volume extrapolation. A D of ~10⁻¹³ m²/s near Tg is out of reach (Fickian MSD needs ~µs). |
| W7 n-alkane PCM melting (TraPPE-UA [U], ~10k united-atom sites, no Coulomb, 150 ns) | 150 ns | <1 (UA ≈ 0.1× the all-atom cost per site, estimate) | ~5 | Sanity check against DSC tables; data wins |
| W4 **E′ at 1 Hz** directly | ≥1 s = 5×10¹⁴ steps | **≈2.3×10⁷ box-days (≈6×10⁴ box-years)** | 10× worse | **Impossible.** One week at target (308 ns) falls short by **3.2×10⁶** |
| W5 compression set (22 h at 70 °C, ASTM D395-type [U]) | 7.9×10⁴ s | — | — | Short by 2.6×10¹¹ |
| W6 tack after 2 years | 6.3×10⁷ s | — | — | Short by 2×10¹⁴ |

**Cooling-rate gap (DERIVATION).** The MD protocol cools at 20 K per 5 ns = 4×10⁹ K/s; DSC runs at 10 K/min = 0.167 K/s. The ratio is 2.4×10¹⁰, i.e. **10.4 decades**. With universal WLF constants (C1 = 17.44, C2 = 51.6 K [U]), 10.4 = 17.44 ΔT/(51.6 + ΔT) gives ΔT ≈ **76 K** of rate-induced Tg shift. Reported MD overestimates are smaller and chemistry-dependent [U]. Either way, the offset dwarfs typical candidate Tg gaps (5–30 K [U]). So an absolute MD Tg is `NoClaim`. Only `Tg_meas(anchor) + [Tg_MD(cand) − Tg_MD(anchor)]` within one chemistry family can be claimed. Its resolution is limited by replica scatter (±5–10 K per 30k-atom realization [U]; √2 × 7 K ≈ 10 K for a delta). That is the same ~20 K (2σ) resolution group contribution gives in microseconds [U]. **MD Tg therefore earns admission only if it beats GC on held-out anchored pairs. Being computable is not enough.**

**Result.** Falsifier clause 1 of H-B2-B fires for three of the seven decisive properties (E′(1 Hz), compression set, multi-year tack), by 6–14 orders of magnitude, even at the optimized target. Clause 2 fires for absolute Tg. H-B2-B is killed as the ladder order. MD survives only for slots where its time window matches the physics: W1, W3 above Tg, W7, and the W2 delta.

**Cheaper rungs, for scale (DERIVATION, not measured).** Group-contribution sums are O(groups), about 1 µs per candidate. Macosko–Miller network statistics solve one polynomial root (degree f−1) per reactive species, about 1 µs. A FrankenSim 1-D transient conduction run with an enthalpy-coordinate PCM is expected to take well under a second (estimate). The ratio from the MD Tg protocol (~5.9×10⁵ s) to GC Tg (~10⁻⁶ s) is ~6×10¹¹.

### 2.4 What can MD honestly do on this hardware?

Combining the TARGET with W1–W3, one 32-core box gives about **25 MD-characterized candidates per year** across W1+W2+W3 (1.0 + 6.8 + 6.8 ≈ 14.6 box-days each). **FACT (hardware):** the owner's Apple M5 Ultra has 36 cores (12 + 24 across two performance levels) and 256 GiB of RAM (`sysctl machdep.cpu.brand_string hw.ncpu hw.perflevel0.physicalcpu hw.perflevel1.physicalcpu hw.memsize`). Its MD throughput was **not measured** (RCH-E327). MD is therefore a **confirmation-lane instrument**: it checks shortlisted candidates and fills slots no anchor covers. It is not a screening engine. Screening is done by R1 and R2.

### 2.5 Electronic-structure budget and accuracy (attacks H-B2-D)

- **Accuracy (DERIVATION).** At 300 K, RT = 0.596 kcal/mol, so an error of δ kcal/mol in ΔG‡ multiplies k by exp(δ/RT). That is 5.4× for 1 kcal/mol, 28.5× for 2 and 154× for 3. Routine hybrid-DFT plus implicit-solvation barrier errors are ~2–3 kcal/mol [U]. A 2σ rank resolution therefore needs rate ratios above ~10³ between candidate linkages.
- **Mechanism coverage.** In a coating film, the observed hydrolysis rate also depends on water solubility and diffusion, acid end-group autocatalysis and catalyst residue [U]. A gas-phase or implicit-solvent barrier contains none of these. E041 lists **migration** and **scission** as co-causes of tack. §2.6 shows that bulk scission alone produces Dahlquist-level softening only near network breakdown.
- **Build cost (estimate).** A pure-Rust Gaussian-basis HF/DFT needs integrals (Obara–Saika/HGP), a Boys function, DIIS, Becke/Lebedev grids, a functional set, dispersion and implicit solvation: tens of kLOC. The suite supplies the linear algebra (`fsci-linalg` `eigh`, complex `eig`; `fsci-sparse` `eigsh`; `fsci-special` gamma family; `fsci-fft`; FACT: `frankenscipy/README.md:95-103`) but no quantum chemistry (E026). Semi-empirical tight-binding parameter sets have licences B5 would need to clear [U].
- **Result.** H-B2-D's falsifier fires on accuracy and on mechanism coverage. QM is downgraded to an [M] ranking-prior lane for linkage stability, where data is absent. The ester < carbonate ≈ ether hydrolysis ordering is already documented (E041 [U]), so v1 does not need QM to obtain it.

### 2.6 Can the meso rung discriminate mechanisms? (supports and attacks H-B2-E)

DERIVATION. The inputs are rubber elasticity and the Dahlquist criterion (E040 [U], E′(1 Hz) ≲ 0.1 MPa ⇒ tacky).
- A cured 2K-PU soft-touch network with M_c = 2 kg/mol and ρ = 1100 kg/m³ has strand density ν = ρ/M_c = 550 mol/m³.
- The affine rubbery modulus is E = 3νRT = 3 × 550 × 8.314 × 305 ≈ **4.2 MPa**. The phantom modulus for f = 3 is (1 − 2/f) of that, ≈ **1.4 MPa**.
- Reaching E′ = 0.1 MPa needs ν_eff ≈ 13 mol/m³ (affine) or ≈ 39 mol/m³ (phantom), a **14–42× loss** of elastically effective strands.
- Under random scission (Miller–Macosko recursion [U]), such a loss occurs only near the *reverse gel point*, i.e. near-total network breakdown.

**HYPOTHESIS (mechanism discrimination; the test belongs to B4).** If a cured network turns tacky *early*, while bulk E′ remains above ~1 MPa, the cause is a **surface liquid layer**: migrated sol, oligomer, plasticizer or hydrolysis fragments. It is not bulk softening. A *late* tack coinciding with bulk E′ collapse indicates network scission. The ladder can compute both branches. The network rung gives w_sol(r, p, p_s) and ν_e(p_s); the migration adapter gives the surface accumulation. This is the "screening, ranking and mechanism discrimination" value posited in H-000, delivered at the meso rung. **Falsifier:** aged specimens that turn tacky with bulk E′(1 Hz) < 0.1 MPa and no solvent-extractable surface layer would refute the surface-layer-first ordering.

Flagship A has a parallel meso/continuum Fermi (DERIVATION; typical property values [U]):
- **Contact temperature.** For semi-infinite bodies, T_c = (e_s T_s + e_f T_f)/(e_s + e_f). Take skin e_s ≈ 1500 W s^½ m⁻² K⁻¹ [U] and a PU foam with e_f = √(kρc) = √(0.035 × 50 × 1500) ≈ 51. With T_s = 34 °C and T_f = 22 °C, T_c ≈ **33.6 °C**: the foam feels thermally neutral or warm.
- **Adding PCM.** Take 30 wt% PCM, L = 200 kJ/kg, smeared over a 4 K melting window. The apparent heat capacity rises ~11×, e_f rises to ≈170 and T_c ≈ **32.8 °C**. The instantaneous touch effect is under 1 K.
- **Sustained buffering.** A 1 cm surface layer holds 0.01 m × 50 kg/m³ × 0.3 × 200 kJ/kg = 30 kJ/m². Against 50–100 W/m² of body heat flux [U] that lasts **5–10 min**.
- **HYPOTHESIS.** "Cooling" in Flagship A is governed by PCM mass loading, latent heat, melting window and the effective conductivity of the surface layer: continuum and composite variables. Molecular rungs matter only for PCM selection (data dominates there) and for PCM–matrix compatibility and leakage (χ, D: R1/R3). **Falsifier:** a measured contact-temperature drop >3 K at matched loading in a probe like ISO-type thermal-touch tests [U], which would show the semi-infinite-plus-apparent-capacity model missing physics.

---

## 3. Self-attack on the favoured hypothesis (H-B2-E)

Devil's-advocate case against the middle-out ladder:

1. **"It is textbook formulas, not bottom-up."** Formulators already run Flory–Stockmayer, Fox and Gibson–Ashby in spreadsheets, so the ladder adds little over a good engineer. *Response:* it adds three things a spreadsheet lacks: typed provenance and validity domains, refusals outside validated regimes, and composition with FrankenSim's continuum solvers inside a gym. The owner's "bottom-up" is honoured as structure → property → performance by published mechanism models, with molecular simulation where a model needs a parameter no measurement supplies. This narrows the meaning of "bottom-up", which is reading (i) of the QoR paradox, and it is stated rather than hidden.
2. **Ideal network theory may be wrong for PU.** Allophanate, biuret and urea side reactions, moisture–isocyanate reactions, cyclization and unequal OH reactivity break the equal-reactivity, no-loop assumptions [U]. ν_e could be off by ~2×. *Mitigation:* bracket the recursive (ideal) result against kinetic-MC (non-ideal) runs with fs-evidence `ModelBracket` (`discrepancy.rs:13-16, 645`), and carry the spread as model-form discrepancy.
3. **Cellular scaling needs per-family calibration.** Gibson–Ashby exponents and prefactors vary with cell-wall fraction and anisotropy (E039 [U]). So the R2 foam rung is a calibrated interpolator, not a predictor. *Accepted:* its use class is Prior, or AnchoredDelta within a family.
4. **Transferring the transition-region shape is an assumption.** A candidate's Prony spectrum is the anchor's spectrum shifted by ΔTg and rescaled to the network plateau. That presumes thermorheological similarity within a family (E042 [U]). *Mitigation:* the assumption is attached to the SlotClaim, and transition-region E′(1 Hz) verdicts stay Indeterminate unless the anchor is in-family.
5. **The rank test has not been run.** No PU anchor series exists in the corpus (X-B2-2). H-B2-E's central bet is untested today.

**The observation that would make me abandon H-B2-E.** On a measured series of ≥8 PU formulations varying index, polyol M_n and crosslinker functionality, the R1 network and GC rungs fail to rank plateau modulus *or* Tg better than R∅ (lower 95% bound of Kendall τ ≤ 0, or no better than R∅'s family-nearest-neighbour τ). If that happens, the ladder collapses to data-led design with physics-guided interpolation, and the molecular-rung program is deferred entirely. This is kill criterion K1 at M9 (§5.8).

---

## 4. Verdict table (detailed) and bead updates

| H | Bead | Kill attempt | Outcome | New state / confidence | Final-design role |
|---|---|---|---|---|---|
| A | `bb-ky3` | X-B2-2: zero decisive-QoI coverage; cannot evaluate novel chemistry | Falsifier (b) fired | killed (as architecture) / high | R∅ comparator; calibration authority; admission baseline |
| B | `bb-9z9` | X-B2-1 Fermi: E′(1 Hz) short by 3.2×10⁶ at target; Tg offset ~76 K (WLF derivation) | Both clauses fired | killed (as order); MD retained → R3 / medium | R3 targeted MD for W1, W3, W7 and the W2 AnchoredDelta; confirmation lane |
| C | `bb-mxt` | X-B2-2: no admissible labelled data for durability QoIs; frankentorch 0.1.x | Fired (local evidence) | downgraded / medium | [M] emulator of own rungs (fs-surrogate, fs-bo, E027); `create_graph` exists (`frankentorch/crates/ft-autograd/src/lib.rs:754, 1619`) but maturity unproven |
| D | `bb-5rv` | §2.5: 28–154× rate error; mechanism coverage gap; §2.6 shows migration-first | Fired | downgraded / medium | [M] linkage-stability ranking prior, after M12 |
| E | `bb-rhm` | X-B2-3 partial hit: three consumers missing; rank test untestable today | Survives, amended | survived / medium | **Recommended ladder** |

---

## 5. Recommended design — the middle-out slot ladder

### 5.1 Rungs, order, depth, honest predictions

The ladder is indexed by consumer slots. Length scale is a property of a rung, not the organizing axis. Months are from program start, aligned with B5's wedge; B5 owns the calendar and the dates here are proposals.

| Rung | Content (depth in v1) | Order | Pure-Rust feasibility and cost (reference box) | Honest prediction, Flagship A (cooling viscoelastic foam) | Honest prediction, Flagship B (non-sticky soft-touch coating) |
|---|---|---|---|---|---|
| **R0 Identity** | Periodic table (IUPAC atomic weights, isotopes) feeding `fs-qty` `ElementId` and `ElementalMatrix` (E021: fs-qty explicitly does *no* periodic-table lookup or formula parsing). Formula parser; molecular graph (canonical ordering, rings, valence; SMILES subset I/O; no stereo in v1). Polymer repeat unit with attachment points, functionality and MWD (Flory–Schulz, Schulz–Zimm). B4 owns the representation; R0 supplies the graph algebra. | M0–M3 | Trivial cost. ~5–8 kLOC (estimate). Exact element conservation via `fs-qty::verify_conservation` (E021). | Identity only | Identity only |
| **R1a Group contribution** | van Krevelen and Bicerano-type Tg (Y_g), molar volume and density, cohesive energy and solubility parameter (Fedors, Hoy, van Krevelen), c_p, Joback for small molecules (T_b, T_c, ΔH_f) [U]. Each method is a data pack (group table plus its published test-set statistics) with a typed refusal on unknown groups. | M2–M6 | ~1 µs per candidate. Group tables are licence-gated (B5). | Matrix Tg (memory-foam slow recovery sits near the use temperature [U]); PCM–matrix δ mismatch (leakage risk): **Prior / Rank** | Coating Tg; plasticizer and oligomer δ mismatch (migration driving force): **Prior / Rank** |
| **R1b Network and gel statistics** | Flory–Stockmayer gel point (exact, G0); Macosko–Miller recursion for sol fraction w_sol, elastic strand density ν_e and dangling fraction from functionality distribution, stoichiometric ratio r and conversion p. Scission extension giving ν_e(p_s) and w_sol(p_s). Affine and phantom plateau modulus. DiBenedetto Tg(p); Fox Tg(plasticizer or water). A kinetic-MC network former as the non-ideal bracket. | M3–M7 | Recursion ~1 µs; kinetic MC ~seconds per 10⁶ monomers (estimate). | Foam matrix plateau modulus feeding the R2 cellular rung: **Prior** | **Decisive:** E_rubbery, w_sol (migration source), critical scission p_s* at the Dahlquist crossing (§2.6), Tg drift with plasticizer loss: **Rank / Prior; mechanism discrimination** |
| **R2 Meso adapters** | (a) Cellular: Gibson–Ashby open/closed-cell power laws applied to the matrix complex modulus (correspondence assumption flagged), and foam effective conductivity (gas + solid + radiation) [U]. (b) Composite: PCM capsule loading feeding `phase/composite.rs` calorics; Maxwell–Eucken / Hashin–Shtrikman bounds for k; effusivity and contact temperature. (c) Film migration: 1-D Fick with a partition coefficient and a surface-accumulation predicate. (d) Tack predicate: E′(1 Hz, T_skin) of the surface layer against the Dahlquist threshold, evaluated through `GeneralizedMaxwell` + `TemperatureShift`. | M4–M9 | ms–s per virtual test (estimate). Uses FrankenSim solvers where they exist (B1 decides how they are consumed). | **Decisive:** touch contact temperature, buffering minutes, foam modulus vs density, leakage risk: **AnchoredDelta / Prior** | **Decisive:** surface-layer accumulation and the tack predicate; mechanism branch (surface vs bulk): **Rank / mechanism** |
| **FrankenSim continuum (consumed, not rebuilt)** | Prony / fractional Zener / WLF / Arrhenius (`visco*.rs`), `thermovisco`, `coating`, enthalpy phase, composite and crystallization, conduction. | Available | Exists at L1–L2 (E008) | Executes virtual DMA, touch and compression protocols (B3) | Executes virtual DMA, tack-probe and humidity-aging protocols (B3), with B4's durability ladder |
| **R3 Classical MD** | Velocity Verlet with a parallel cell/cluster pair list; Ewald real space plus PME (via `fsci-fft`); SHAKE/LINCS-type constraints; Bussi-type thermostat; stochastic cell-rescaling-type barostat [U]; TraPPE-UA first (alkanes: PCM and alkyl plasticizers), then one all-atom set whose licence B5 clears; a reactive crosslink builder. Slots: δ/χ (W1), D at T ≫ Tg (W3), density, Tg AnchoredDelta (W2), PCM sanity (W7). | M6–M15 | 20–40 kLOC (estimate). Naive-parallel ≈ 4.4 ns/day at 30k atoms; **TARGET ≥ 20 ns/day by M12, 44 ns/day stretch** (X-B2-1). | PCM–matrix compatibility, PCM leakage D: **Rank, confirmation lane** | Plasticizer and oligomer D at elevated T; δ; Tg delta: **Rank / AnchoredDelta, confirmation lane** |
| **R4 CG / DPD** [M] | Mapping χ to DPD a_ij (Groot–Warren type [U]); microphase morphology of hard and soft segments | ≥ M15, moonshot lane | Feasible: large timesteps, 10⁶ beads (estimate) | Hard-segment domain morphology: qualitative only | Little (2K networks are less microphase-separated [U]) |
| **R5 Semi-empirical / DFT** [M] | Linkage barriers for hydrolysis and oxidation | ≥ M12, moonshot lane | Tens of kLOC; 1–10 core-hours per barrier, optimized [U] | None decisive | Linkage-stability **Rank prior** only (§2.5) |
| **R6 MLIP** [M] | Potentials trained on R5 or admissible external QM data | After R5 | frankentorch double backward exists (FACT above); maturity unproven | None in v1 | None in v1 |
| **R7 Phase-field / mesoscale kinetics** [M] | Crystallization in capsules (supercooling), microphase separation | After R4 | — | Capsule supercooling (data first; `phase/crystallization.rs` consumes the rate) | — |

**Emulator lane (from H-B2-C, [M]).** Learned emulators of R1, R2 and R3 outputs are trained on FrankenChemistry's own rung outputs. They feed fs-surrogate and fs-bo for design search (E027), and are guarded by `DiscrepancyModel`'s out-of-domain refusal (`fs-evidence/src/discrepancy.rs:1-11, 331, 386`).

### 5.2 The handoff contract: `SlotClaim` (DESIGN)

Everything that crosses a rung boundary is a SlotClaim. The `fchem-ladder` core owns the types; B1 decides where they live.

```rust
/// One computed or measured value for one named parameter slot of one consuming law.
pub struct SlotClaim {
    pub slot: SlotId,                    // e.g. "fs-material::visco::TemperatureShift::WLF.T_ref"
    pub subject: CandidateId,            // content hash of B4's candidate representation
    pub value: SlotValue,                // fs-qty Quantity, interval, or sampled distribution
    pub provider: ProviderRef,           // rung id + method card id + version + params hash
    pub use_class: UseClass,             // see below; NEVER inferred, always declared
    pub color: fs_evidence::Color,       // computed ⇒ Estimated{estimator, dispersion} by construction
    pub numerical: fs_evidence::NumericalKind,
    pub model: fs_evidence::ModelEvidence,   // cards, assumptions, ValidityDomain, discrepancy_rel, in_domain
    pub anchor: Option<AnchorRef>,       // measured in-family anchor + its PropertyUsageReceipt (E017)
    pub rank_validity: Option<RankValidity>, // held-out Kendall τ with CI, family, QoI, n_pairs
    pub calibration: Option<CalibrationReceipt>, // split ids; calibration set ≠ validation set
    pub claim_family: fs_evidence::ClaimClass, // MD ensemble averages ⇒ LongHorizonMeanLoad (claim_class.rs:18-19)
}

pub enum UseClass {
    Rank,          // only orderings within `rank_validity.family` may be read
    Prior,         // may seed calibration / BO; may not decide a requirement verdict
    AnchoredDelta, // value = measured(anchor) + [rung(cand) − rung(anchor)], same rung, same protocol
    Absolute,      // permitted only with a CalibrationReceipt whose regime contains `subject`
}

pub struct SlotSpec {                    // registered once per consuming-law slot
    pub slot: SlotId,
    pub consumer: LawRef,                // e.g. visco/temperature.rs::TemperatureShiftModel::WilliamsLandelFerry
    pub kind: fs_qty::QuantityKind,
    pub admitted_providers: Vec<Admission>, // per provider: AdmissionVerdict + evidence refs
    pub monotone_maps: Vec<MonotoneMapDecl>, // declared monotone downstream maps that preserve Rank
}
```

**Invariants (DESIGN; each becomes a G0 test):**
1. **No laundering.** A SlotClaim from a computed provider has `color = Estimated` at construction. Promotion to `Validated` happens only through fs-evidence's regime-bound path, with an in-regime measured dataset (`color.rs:217-224`). Calibration data are never reused as validation evidence (`COMPREHENSIVE_PLAN_TO_EXTEND_FRANKENSIM_TO_NEW_DOMAINS.md:1707`). Computed SlotClaims **never enter the matdb corpus**: they live in the FrankenChemistry ledger (fs-ledger pattern, E023). This keeps matdb's rule that a citation-only claim is never Validated (E017) intact.
2. **Use class is sticky and weakest-wins.** A composite inherits the weakest use class of its inputs (Rank < Prior < AnchoredDelta < Absolute), just as `NumericalKind` composes weakest-wins (`fs-evidence/src/lib.rs:181-196`).
3. **Rank crosses scales only through declared monotone maps.** A Rank claim on Tg may become a Rank claim on E′(1 Hz, T) only if the map is declared monotone over the validity domain (E′ at fixed T rises with Tg in the transition region). Non-monotone or multi-input maps, such as Gibson–Ashby with differing densities, drop the claim to Prior.
4. **Out-of-domain is a refusal, not a warning.** If any input has `in_domain = false`, the consuming law returns a typed refusal (as `FS-MAT-VISCO-OUT-OF-BAND` does today, `visco.rs:25`). Only an explicit exploratory study flag lets it run, and then the result is marked NoClaim.
5. **Anchored deltas need same rung, same protocol, same family.** The anchor's measured value carries its own PropertyUsageReceipt (E017). Dispersion adds the replica scatter of both runs and the anchor uncertainty. An `unstated` anchor uncertainty (E013) makes the delta's absolute value NoClaim. Its Rank use survives.
6. **Discrepancy is measured, not assumed.** `discrepancy_rel` for a provider comes from `DiscrepancyModel::fit` on (rung, measured) pairs once ≥1 exists. With no pairs it is `+∞` (`lib.rs:705-708` admits an explicit unbounded band), which forbids Absolute use.

### 5.3 Rung admission gate (RAG) (DESIGN)

A provider P is admitted for slot S, at use class U, only if **all** of the following hold:
- **Verification.** P's implementation is at L2 for its method card: an independent oracle, closed form or exact check (MATURITY_LEVELS L2). Examples: the Flory–Stockmayer gel point exact; Macosko–Miller w_sol against kinetic MC on the same ideal model; MD NVE drift bound and Ewald against direct sum; a GC method reproducing its source's published test-set statistics.
- **Beats the comparator.** On ≥ n_min held-out measured pairs for S within a declared family, P's rank accuracy beats both R∅ (family nearest neighbour) and every cheaper admitted provider. The lower 95% bound of Kendall τ must exceed the comparator's point estimate. n_min = 8 for Rank, with an AnchoredDelta error budget stated per slot (TARGET values are fixed with B5's corpus).
- **Supplies the uncovered.** If no measured anchor exists for S in the family, P may be admitted as **Prior only**, never Rank or Absolute, and the gym (B3) must label any verdict using it Indeterminate.

A failed admission is recorded as a ledger tombstone (E023: tombstones for falsified hypotheses). It is not deleted. Re-admission needs new evidence.

### 5.4 Uncertainty that crosses each boundary

| Boundary | What crosses | Uncertainty carried | Use class ceiling until calibrated |
|---|---|---|---|
| R0 → R1 | Group decomposition, functionality, MWD moments | Exact (graph), or an MWD interval from the supplier spec | — |
| R1a → continuum | Tg, ρ, δ, c_p | Method test-set residual (per method card); refusal on unknown groups | Prior (Rank once RAG passes) |
| R1b → R2/continuum | ν_e, w_sol, E_rubbery, p_s*, Tg(p) | ModelBracket spread (ideal vs kinetic MC) plus input stoichiometry and conversion intervals | Rank / Prior |
| R2 → continuum | Foam E*(ω, T), k_eff, h(T) composite, migration flux, tack predicate | Exponent and prefactor calibration posterior per family; HS bounds as an enclosure where valid | AnchoredDelta / Prior |
| R3 → R1/R2 | δ, χ, D(T), ρ, ΔTg | Replica scatter (≥3 independent builds), block-averaged SE, finite-size flag, cooling-rate flag; ClaimClass = LongHorizonMeanLoad | Rank / AnchoredDelta; **absolute Tg always NoClaim** |
| Measurement → any rung | Anchors and calibration | matdb receipts; `unstated` stays marked (E017) | Calibrates; never doubles as validation |

### 5.5 Crate and module boundaries (DESIGN; placement and consumption posture are B1's call)

| Crate (proposed) | Owns | Depends on | Must not |
|---|---|---|---|
| `fchem-elements` | IUPAC table, isotopes, atomic weights as a sourced pack | fs-qty (ElementId), fs-evidence | Duplicate fs-qty dimensions |
| `fchem-graph` | Molecular graph, canonicalization, SMILES subset, rings, valence, polymer repeat-unit graph | fchem-elements | Infer properties |
| `fchem-ladder` | `SlotId`, `SlotSpec`, `SlotClaim`, `UseClass`, RAG, ladder registry | fs-evidence, fs-qty, fs-ledger types | Execute physics |
| `fchem-gc` | GC method engine; methods as data packs | fchem-graph, fchem-ladder | Hard-code group tables in code (they are licence-gated data) |
| `fchem-network` | Gel/network statistics, scission, plateau modulus, Tg(p), kinetic-MC bracket | fchem-graph, fchem-ladder | Touch fs-material's enumerated surface (E009 ratchet) |
| `fchem-meso` | Cellular, composite, migration and tack adapters | fchem-ladder; consumes FrankenSim laws per B1 posture | Add `*_with_*` fns or Candidate types to fs-material (E009) |
| `fchem-md` | Integrator, lists, Ewald/PME, constraints, thermostat, barostat, FF typing, network builder | fchem-graph, fchem-ladder, frankenscipy (fft, spatial), asupersync `Cx` for cancellation, budgets and replay (E034) | Ship any FF parameter set without a B5 licence admission |
| [M] `fchem-cg`, `fchem-qm`, `fchem-mlip`, `fchem-phasefield` | Moonshot lanes | as above + frankentorch for MLIP | Start before their gate; exceed the status-quo cap (E036) |

Precedent: the kitchen plan put new physics in new domain-general crates and made zero edits to fs-material (E028). Whether `fchem-network` and `fchem-meso` should be upstreamed as domain-general `fs-*` crates is B1's decision. Nothing in them is chemistry-company-specific.

### 5.6 Determinism, budgets and the agent surface for rungs (DESIGN)

- Every rung run is an asupersync region with an explicit budget (wall time, steps, memory) and cancellation that drains, then finalizes (E034). An MD run cancelled mid-trajectory leaves a checkpoint artifact. Its partial ensemble average is NoClaim.
- Determinism class per rung: R0–R2 are bit-deterministic. R3 is deterministic for a fixed thread partition, through fixed-order reductions and seeded thermostat noise. Cross-partition reproducibility is statistical only and is declared so.
- Each rung exposes `estimate_cost(slot, candidate) -> Budget` before running. B3's gym prices actions with it, so a design agent can see that W2 costs ~7 box-days and W1 ~1 box-day at the target.

### 5.7 Bets, each with a falsifier and a test milestone

| Bet | Statement | Falsifier | Milestone |
|---|---|---|---|
| β1 Meso beats atoms | R1b and R1a rank PU plateau modulus and Tg better than R∅ | Lower-bound τ ≤ R∅ τ on a ≥8-member measured PU series (from B5) | M9 (K1) |
| β2 MD delta beats GC | W2 AnchoredDelta Tg beats GC Tg in-family | MD-delta abs error ≥ GC abs error on ≥6 held-out pairs | M15 |
| β3 Pure-Rust MD throughput | ≥20 ns/day at 30k atoms all-atom on the 32-core reference box | Measured <10 ns/day at M12 after optimization (naive-parallel derived baseline 4.4 ns/day, X-B2-1) | M12 (K2) |
| β4 Surface-first tack (HYPOTHESIS for B4) | Early tack is surface-layer driven; bulk scission needs a 14–42× ν loss | Tacky aged specimens with bulk E′ < 0.1 MPa and no extractable layer | B4's aging lane |
| β5 Foam cooling is continuum-bounded | Instantaneous touch benefit of PCM ≲1 K; buffering ~5–10 min at 30 wt% in 1 cm | Measured contact-T drop >3 K at matched loading | First virtual-vs-physical touch test (B5 wedge) |

### 5.8 Gates and kill criteria

- **G-R0.** Formula and graph round-trip; elemental conservation exact through `fs-qty`.
- **G-R1.** Gel-point closed forms exact. Macosko–Miller matches ideal kinetic MC within its sampling error. Each GC card reproduces its source's test-set statistics. These are L2 only. L4 needs B5's held-out corpus.
- **G-R2.** Composite calorics conserve enthalpy (reuse `phase/composite.rs` checks); contact temperature matches the analytic semi-infinite solution; HS bounds bracket the Maxwell–Eucken output.
- **G-R3.** NVE drift ≤ declared bound per ns; Ewald against direct sum on small cells; TraPPE n-alkane liquid density against NIST-type reference data [U] (L4 path); parallel list required (X-B2-1 Amdahl result).
- **K1 (M9).** β1 fails ⇒ abandon middle-out as a *predictive* ladder. Fall back to data-led design with physics-guided interpolation, and freeze R3 planning.
- **K2 (M12).** β3 fails ⇒ freeze MD to the united-atom PCM and alkyl tasks (W7, W1-UA). No all-atom polymer MD.
- **K3 (always).** Any computed SlotClaim found in a `Validated` colour, an Absolute requirement verdict without a CalibrationReceipt, or the matdb corpus is a stop-ship defect.
- **K4.** No [M] lane (R4–R7, emulators) starts before M12. Each enters `moonshot-portfolio.json`'s cap of 5 (`status_quo_cap: 5`, line 10) with its own measured kill criterion. Under E036, an unmeasured kill criterion counts as killed.

### 5.9 Upstream asks (records only; sibling repos are read-only)

- **UA-1 (FrankenSim).** A domain-general 1-D solid-film species-diffusion law with a partition coefficient and a surface-accumulation output, adjacent to MR46. Fail-closed default: a `fchem-meso` local implementation, never an edit to fs-material.
- **UA-2 (fs-evidence).** Optionally lift `UseClass` into fs-evidence next to the closed `ClaimClass` (`claim_class.rs:1` calls it "Closed E09"). Default: keep it FrankenChemistry-local.
- **UA-3 (matdb, coordinate with B1).** Pack families for DMA master curves (WLF C1/C2/T_ref with band), PCM DSC h(T) curves, and compression-set versus time and temperature. Measured data only; computed claims stay out (invariant 1).

### 5.10 OPEN items with fail-closed defaults

| OPEN | Default |
|---|---|
| O1 Force-field parameter licences (TraPPE, OPLS-type, GAFF-type [U]) | The MD rung refuses to run any parameter set without a B5 licence admission |
| O2 Partial charges without a QM rung (AM1-BCC-type charges need semi-empirical QM [U]) | Graph-based charge equilibration flagged as model form; discrepancy stays +∞ until benchmarked; charged-FF slots are Prior only |
| O3 Owner of the film-migration consumer | `fchem-meso` local (UA-1 pending) |
| O4 Non-ideal network corrections for PU | Report ν_e and w_sol as a ModelBracket (ideal, kinetic MC); the use class never exceeds Rank |
| O5 WLF constants for candidates without DMA | Universal constants are Prior only; transition-region E′(1 Hz) verdicts are Indeterminate without an in-family master curve |
| O6 Apple-silicon MD throughput (not measured, RCH-E327) | Plan on the Threadripper figure; re-measure when a darwin build path is sanctioned |
| O7 Whether foam viscoelasticity has a pneumatic (air-flow) contribution that needs a poroelastic rung | Exclude it; flag low-airflow foams outside the validity domain of the R2 cellular rung |

---

## 6. Flagship check, and the "malformed" falsifier

The question is **malformed** if every decisive property lacks a published quantitative model. Per property ("published model" means a quantitative structure–property or mechanism model in the open literature; existence is [U] unless the code is cited):

| Decisive property (Q-001) | Published quantitative model? | Which rung | Which side of the line |
|---|---|---|---|
| Storage modulus near 1 Hz at skin temperature | **Yes.** Rubber elasticity (affine/phantom) with network statistics for the plateau; WLF/TTS for the transition region, calibration required (E042) [U]. Consumers exist (`visco.rs`, `visco/temperature.rs:33-44`). | R1b + R2 + continuum; MD cannot reach it (short by 3.2×10⁶) | Has a model (semi-quantitative in the transition region) |
| Tg and its drift | **Yes.** Group contribution (van Krevelen, Bicerano), DiBenedetto (conversion), Fox (plasticizer or water) [U]; MD with anchored deltas | R1a, R1b, R3 | Has a model (±~20 K GC; rank-level) |
| Hydrolysis or oxidation rate | **Partial.** Phenomenological Arrhenius plus humidity laws are calibrated, not predicted; QM barriers carry 28–154× rate error (§2.5) | Data (B4) + [M] R5 | **No predictive first-principles model at the needed accuracy.** Data-led |
| Plasticizer or oligomer migration | **Yes, semi-quantitative.** Fickian diffusion with free-volume D (Vrentas–Duda type [U]) or MD D at T ≫ Tg; driving force from δ/χ; source from w_sol (R1b) | R1a, R1b, R2(c), R3 | Has a model |
| Thermal effusivity and latent heat | **Yes.** e = √(kρc); composite bounds (HS, Maxwell–Eucken); additive latent heat; consumer exists (`phase/composite.rs`) | R2(b) + continuum; data for PCM h(T) | Has a model (mostly continuum) |
| Compression set | **Partial.** Viscoelastic recovery (Prony + shift) is modelled; chemical stress relaxation via two-network or scission bookkeeping [U] needs calibration | Continuum + R1b bookkeeping + data | Weak model; data-led |
| Foam cell-gas diffusion | **Yes** for closed cells (solution–diffusion through cell walls [U]); largely irrelevant for open-cell memory foam | R2(a) | Has a model |

**Verdict on "malformed".** **Not malformed.** Five of the seven decisive properties have published quantitative models. Four of those five live at the **meso rung**, which neither FrankenSim nor the suite implements today (X-B2-3). Hydrolysis/oxidation rate and compression set are the two without predictive models. For those the system must be data-led, with mechanism-indexed claims (B4) and the MR47 no-claim on service life (E007). The bottom-up layer adds value, but at the mesoscale: in ranking, priors and mechanism discrimination (§2.6), not in absolute prediction. This confirms H-000's reading.

**How the ladder serves each flagship.**
- **A (cooling viscoelastic foam).** R1a gives matrix Tg (slow-recovery window). R1b gives the matrix plateau. R2(a) gives foam modulus versus density. R2(b) gives PCM loading → h(T) → touch contact temperature and buffering minutes. R3 (W1/W3/W7) gives PCM–matrix compatibility and leakage. The decisive cooling physics is continuum and composite (§2.6 Fermi: <1 K instantaneous benefit, 5–10 min buffering). The ladder says so instead of overselling a molecular origin.
- **B (non-sticky soft-touch coating).** R1b gives ν_e, w_sol and p_s*. R2(c) and R2(d) give surface accumulation and the tack predicate. R1a and R3 give δ/χ and D for plasticizer and oligomer migration, and the Tg delta. Durability rates come from data under B4's evidence ladder. The ladder's distinctive output is the **mechanism branch** (surface layer vs bulk collapse) with its falsifiable signature.

---

## 7. Residuals

**What would change my mind.**
- A measured PU series where ideal network theory misranks plateau modulus (K1). That would demote R1b to Prior and push the program toward data-led design.
- An optimized pure-Rust MD kernel at ≥100 ns/day for 30k atoms on the reference box. That would make W2 and W3 roughly a day per candidate and could move MD into a fast-confirmation lane; it would still not reach E′(1 Hz).
- Evidence that early tack in soft-touch coatings follows bulk scission rather than surface layers. That would raise the priority of B4's kinetics data and of R5 as a linkage prior.
- Discovery of a licence-admissible open dataset of ≥10² aged-coating tack or DMA measurements. That would revive H-B2-C as a calibrated emulator lane earlier.

**What I could not check.**
- MD throughput on the owner's Apple M5 Ultra: rch refuses darwin artifacts (RCH-E327) and local builds are disallowed.
- The X-B2-1 numbers come from a shared Threadripper worker with other builds active. PME, bonded terms and constraints were estimated (×1.4 [U]), not measured. The 10× optimization factor is a TARGET justified by [U] literature, not a measurement.
- All literature-derived constants and practices are [U]: Gibson–Ashby, Dahlquist, WLF universal constants, GC error bars, DFT barrier errors, TraPPE, protocol lengths, skin effusivity, body heat flux.
- Whether `fs-qty`, `fs-evidence` and `fs-material` build in a consumer workspace (MOR_CASE A1; B1's domain).
- Licences of group-contribution tables and force-field parameter sets (B5).
- The 18 `diffusiv` packs were spot-checked as thermal diffusivity, not exhaustively read.
- frankentorch's `create_graph` path exists (`ft-autograd/src/lib.rs:754, 1619`). Its correctness and maturity for force-matching training were not tested.

**Reproduction.** The X-B2-1 probe source is at `<scratchpad>/mdbench/src/main.rs` (session scratchpad, not durable). The method is in §2.3 and is reproducible from its description: ρ*=0.8442, T*=0.72, N=32,000 fcc start, r_c ∈ {2.5, 5.88}σ, skin 0.3σ, rebuild every 10 steps, dt=0.005, A&S 7.1.26 erfc, α=0.53, alternating charges ±0.05.
