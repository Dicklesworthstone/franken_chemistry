# B6 — Verification gauntlet and chemistry invariants

| Field | Value |
|---|---|
| Pass | **B6** (gap pass), pane cc_1. Session `RS-20261127-how-should-frankenchemistry-be`. Marching order `intake/MO-ADJ-B6-B7.md`. |
| Pivotal question | What must FrankenChemistry's equivalent of FrankenSim's Gauntlet G0–G5 (`COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md` §13) contain, so that chemistry code is trustworthy **before** any measurement-based validation? |
| Inputs read | Question of record; `MOR_CASE.md`; B1–B5 and X1–X5 (for names). FrankenSim: plan §12–§13; `docs/{DETERMINISM_CLASSES,CONVENTIONS,GOLDEN_POLICY}.md`; both claims registries and their xtask gates; `fs-qty/src/chemistry.rs`; fs-thermochem contract, kinetics, solution and equilibrium sources; `fs-material/src/visco/temperature.rs`; `fs-evidence/src/claim_class.rs`; the manifests of fs-mms, fs-casebook, fs-detaudit, fs-vvreg and fs-eproc; `data/vv-corpus/kitchen/kitchen-v1.tsv`. asupersync README §5 and `src/lab/`; frankenscipy README; franken_robotics §16.10. |
| Commits checked | frankensim `f3656d0ebd`. Every cited FrankenSim path has an empty `git diff --stat` against `0b3e064440`, the pin used by the X passes. asupersync `935bab0be`; frankenscipy `67351c891`; franken_networkx `16d42659c`; frankensympy `62d3fbbc`; franken_robotics `4ae4b6ee`. |
| Executions | `scratchpad/b6/b6_probes.py` and `b6_probes2.py`, run with Python 3.15.0, numpy 2.5.4 and scipy 1.18.1, are offline oracle code, never product code. Outputs are in `b6_probes{,2}.out` in the same directory. I ran no cargo builds: rch refuses out-of-tree probes (B1 G-B1-0), and FrankenSim is read-only. |
| Beads | H-B6-A `bb-yq8`, H-B6-B `bb-twi`, H-B6-C `bb-i8i`, H-B6-D `bb-nh8`, H-B6-E `bb-3yr` (third alternative). |
| Labels | **FACT**: verified here, with a citation or a command. **DESIGN**: proposed. **HYPOTHESIS**: testable claim. **TARGET**: measurable goal, with numbers proposed for calibration at M0. **OPEN**: unresolved, with a fail-closed default. **[U]**: literature or standard not verified locally. |

Scratchpad root: `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/148a5240-9f3f-440f-bc93-57124a106ff5/scratchpad/b6/`.

---

## 0. Verdict (one screen)

| ID | Hypothesis | Verdict | Decisive evidence | Role in the design |
|---|---|---|---|---|
| H-B6-A `bb-yq8` | Inherit G0–G5 verbatim; chemistry tests ad hoc | **KILL** (as sufficient) | Planted chemistry defects pass every generic tier. A Wegscheider-violating network passes `verify_conservation` for **any** rates, which it never sees (P13; `chemistry.rs:885-889`), yet sits 16.2% off equilibrium with a perpetual cycle flux (P1). Loose stiff solvers keep the invariant (≤6.6e-12) and go negative (P2). | The skeleton and harnesses are reused as dev-dependencies; all asupersync-free |
| H-B6-B `bb-twi` | Differential testing against established codes is primary | **DOWNGRADE** | Agreement certifies conventions: LJ tails differ by 0.32 ε per particle between r_c 2.5σ and 4σ (P5). An oracle sharing the code under test (fsci-fft for PME, B2 §5.5) is not independent. | CGO lane: offline, convention-matched, never alone |
| H-B6-C `bb-i8i` | Consistency by construction makes runtime gates unnecessary | **DOWNGRADE** | Construction is exact for Gibbs-derived reverses (P1, perturb 1), but not for integrator positivity (P2), the finite-step second law, imported constants or `irreversible()` channels (`kinetics.rs:265-268`) | "Construct where possible, gate the residue" |
| H-B6-D `bb-nh8` | Metamorphic relations are primary | **DOWNGRADE** | An inconsistent network passes every listed relation (P1, P13). Honest laws fail naive ones: closed-cell Gibson–Ashby gives 0.84 at ρ*/ρ_s = 1 (P8). PBC breaks arbitrary rotation. f64 sums are order-dependent (P9). | CG3, with per-law domains and canonical reductions |
| **H-B6-E** `bb-3yr` (third alternative) | Claim rows select gate batteries by ClaimClass and rung; a gate counts only if it kills a planted defect | **SURVIVE (amended)** | Each defect in §2.2 is killed by its own gate and missed by the generic tiers. Precedent both ways: kitchen registry 19/19 ungated; instrument registry 23/61 green with 191 test refs. | **Core (§5):** `fchem-claims.json` with `check-chem-claims`; 64 gate IDs; CI liveness; K-B6-1 |

**Answer in one paragraph (DESIGN).** FrankenChemistry's gauntlet keeps FrankenSim's six tier names. It reuses FrankenSim's harnesses (fs-mms for the 0.2 slope gate, fs-casebook for case records, fs-detaudit for G5, fs-vvreg for G2 pins, fs-eproc for the statistics) as **dev-dependencies**. On top it adds chemistry content the generic tiers cannot supply:
- **CG0 exact invariants.** Integer element and charge balance at functional-group level; linear-invariant and positivity audits on every accepted integration step; an exact simplex; Wegscheider cycle affinity; closed-system entropy production decaying to zero; Gibbs–Duhem residuals; Onsager symmetry and positive semidefiniteness; Kramers–Kronig and Prony passivity.
- **CG1 order verification.** An asymptotic-range rule, and declared non-smooth orders for moving fronts.
- **CG3 per-law metamorphic relations.**
- **CG4 cancellation tests** using asupersync's `LabInjectionRunner` at every await point, plus checkpoint-resume bit identity.
- **CG5 determinism classes** reconciled across B2, B3 and FrankenSim. Fixed-partition MD replay has no FrankenSim class today.
- **CGX** planted artefact exploits for the gym.
- **CGR** a claims registry whose rows go green only when every obligated gate has executed evidence and a live planted defect.

Nothing goes green before its oracle runs, which is FrankenSim's "Verification-Tooling Honesty" (`xtask/src/kitchen_claims.rs:6-9`).

---

## 1. Hypotheses

Each bead carries the full claim, mechanism, falsifier and expected evidence.

| ID | Claim | Sharp falsifier | Cheapest test |
|---|---|---|---|
| H-B6-A (baseline) | FrankenSim's G0–G5 plus per-crate unit tests suffice | A planted chemistry defect passes every generic tier | Planted-defect matrix (§2.2) through generic gates only |
| H-B6-B | Agreement with OpenMM, LAMMPS, GROMACS, Cantera, RDKit or SciPy, run offline, earns trust | Agreement is reachable only by matching an artefact convention, or the oracle shares code with the implementation under test | Size of convention-dependent terms (P5) |
| H-B6-C | Gibbs-derived reverses, positive Prony weights, an exact simplex and typed non-negative amounts make runtime gates unnecessary | A structurally consistent model goes negative, or breaks the finite-step second law, under a standard integrator | Robertson's problem at loose tolerance (P2) |
| H-B6-D | Metamorphic relations are the primary tier | A wrong model satisfies every relation, or an honest law fails one | P1/P13; P8/P4 |
| **H-B6-E** (origin: third_alternative) | The unit of trust is a registry **row** (owner crates, rung, observable, `ClaimClass`, exactness, determinism). The row's class selects a mandatory battery, and a gate counts only if its planted defect keeps failing in CI (liveness). | A planted defect escapes its battery; or rows stay ungated for two milestones; or cost exceeds the CI budget | §2.2, plus the state of FrankenSim's two registries |

---

## 2. Refuter-first tests

### 2.1 What FrankenSim already supplies (FACT; this attacks the need for anything new, i.e. H-B6-A)

| Asset | Fact (citation) | Use here |
|---|---|---|
| Gauntlet G0–G5, §13.2 | Six tiers. G3 needs unit rescaling "through runtime paths (compile-time `Qty` can't cover data files)". "If a certificate can be fooled, that is a Sev-0 bug." (`COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:606-617`) | Tier names adopted; K-B6-2 |
| `fs-mms` (L1, deps fs-math) | Fails the build if observed order deviates "by more than 0.2". It "does not generate forcing terms". (`fs-mms/src/lib.rs:1-29`) | CG1 dev-dependency |
| `fs-casebook` (UTIL, 0 deps) | `ToleranceSpec {Exact, Ulps, RelativeLe, AbsoluteLe, Structural}` (`lib.rs:545-556`) | Record format for every CG case |
| `fs-detaudit` (UTIL, **0 runtime deps**) | G5 worker-matrix and cross-ISA audits (`Cargo.toml:12-19`) | CG5 dev-dependency |
| `fs-vvreg` (UTIL) | "only the seeded registry … can mint a `CitationReceipt` — caller-built rows and registries are validation/lint-only". A benchmark earns "at most numerical `Verified`". (`lib.rs:8-12, 21-25`) | CG2 pins; UA-B6-1 |
| `fs-eproc` (L4) | Runtime deps **fs-math only**; fs-obs, fs-rand and fs-surrogate are dev-deps (`Cargo.toml:13-19`). **This corrects my X1 §3.4**: the closure is {fs-eproc, fs-math}, so that OPEN is closed. | Sequential statistics |
| Closures and churn | Runtime closures: fs-detaudit 1, fs-mms 2, fs-casebook 1, fs-vvreg 5, fs-eproc 2. None contains asupersync, and all lie within B1's V0 leaf plus these five. 30-day commits: 0, 0, 0, 6, 0 (fs-thermochem 208, for contrast). | Consume by path as dev-dependencies |
| Determinism taxonomy | `Deterministic` (four quadrants); `DeterministicPerIsa` (bit-identical across runs, **worker counts** and build modes on one ISA); `Fast` (`DETERMINISM_CLASSES.md:10-16`). The libm doctrine routes cross-ISA transcendentals through `fs_math::det` (`CONVENTIONS.md:86-105`). Goldens are coupled to versioned surfaces (`GOLDEN_POLICY.md:13-25`). | §5.4; CG5 |
| Authority lints | "a direct positive `Color::Verified`/`Color::Validated` literal outside the admission authorities is capability fabrication" (`xtask/src/main.rs:1213-1221`); `check-no-promotion` (`:17`) | CGR-03/04 (enforces X1 I-1) |
| Dev-only oracles | "dev-only oracles are permitted when isolated" but must stay "VISIBLE" (`main.rs:471-474`); fs-math takes `fsci-special` as a "Constellation reference oracle (test-only)" (`fs-math/Cargo.toml:15-19`) | CGO-01 |
| Claims registries | Kitchen: 19 rows, all `ungated`/`unimplemented`, no evidence. Instrument: 61 rows, 23 `green`, 37 `ungated`, 1 `refused`; 191 test refs. Rules: D21 non-deletion, D25 live-default, weakest-owner determinism, ≥25% `holdout-locked` vv manifest (`kitchen_claims.rs:1-20, 33-84`). | Template for `fchem-claims.json` |
| fs-thermochem determinism | "fixed-order deterministic … under the same compiled arithmetic target" (`CONTRACT.md:2547`); the kitchen ceiling is `one-host` (`kitchen_claims.rs:74-80`) | CG5-01 cap |
| asupersync lab | Seeded schedules, replay, DPOR-style exploration; "checks 12 of the 24 built-in oracles … Nothing in the runtime feeds the other 12 yet" (`README.md:350-365`); `LabInjectionRunner` with `InjectionStrategy::AllPoints` (`src/lab/injection.rs:1-25`) | CG4-01 |
| frankenscipy | BDF, Radau and LSODA (`README.md:424-426`); CODATA 2022; "No function takes a `Cx`" (`:584`) | Dev oracle |

**Gap (FACT).** No FrankenSim crate supplies chemistry content:
- condensed-phase kinetics (fs-thermochem is ideal-gas only, E020);
- Flory–Huggins with chain length (only the regular solution `chi_ij(T)`, `fs-thermochem/CONTRACT.md:643-651`; `rg -i flory` hits only `fs-porous/src/solver1d.rs`);
- an fs-mms order gate on any reaction–diffusion or front owner (fs-porous has only refinement liveness, `tests/porous_cooking_oracles.rs:498`).

### 2.2 Planted-defect × gate matrix (decisive for A, C, D and E)

Each probe below was executed (FACT, from `b6_probes{,2}.out`). In the table, "Generic" means FrankenSim's tiers as they would apply to the code unchanged.

| # | Planted defect (or honest case) | Generic conservation (`verify_conservation`, linear invariant) | Generic MMS (0.2 gate) | Generic metamorphic (relabel, units, frame) | Chemistry gate that kills it | Measured |
|---|---|---|---|---|---|---|
| P1 | One reverse rate "fitted" ×1.5 in A⇌B⇌C⇌A | **passes** (isomers; A·N = 0 for any rates, P13) | n/a | **passes** (affinity is invariant) | CG0-05 cycle affinity; CG0-06 closed-system σ → 0 | ln(cycle ratio) = −0.405465; steady state 16.233% off Boltzmann; cycle flux −4.24e-2; σ/R at steady state 1.72e-2. Honest case: 0, 0%, −2.2e-16, 2.5e-31. |
| P2 | Robertson problem, scipy BDF, Radau or LSODA at rtol 1e-3, atol 1e-6 | **passes** (max\|Σy−1\| = 5.8e-13, 7.1e-15, 6.6e-12) | n/a | passes | CG0-03 positivity | min y = −3.5e-7, −3.9e-8, −4.1e-7 (22, 15 and 14 negative samples). BDF at 1e-8/1e-12: min 8.3e-14, 0 negatives. |
| P3 | Crank–Nicolson reaction–diffusion with forcing at tₙ instead of tₙ₊½ | passes | **FAIL** (p = 1.015) | passes | CG1-01 (generic is enough here) | Honest: p = 2.000; errors 2.55e-4 → 9.96e-7 |
| P4 | Honest explicit enthalpy-method Stefan solver | — | **false FAIL** if gated at smooth order 2 (front p = 1.008) | — | CG1-03 declared order: front p = 1; T away from the front p = 2, asymptotic only | Local front orders 0.99–1.05. T local orders 0.66, 1.22, 2.71, 2.00, 2.00; global fit 1.81. |
| P5 | LJ truncated at 2.5σ without tail correction, ρ* = 0.8 | passes | n/a | passes | CG3-09 cutoff convergence with declared tail convention | U_tail/N = −0.4283 ε (2.5σ) vs −0.1047 ε (4σ). P_tail −0.6844 vs −0.1675. Plain-truncation jump −0.01632 ε per pair crossing. |
| P6 | D from a 3 nm box with no finite-size correction | passes | n/a | passes | CG3-09 size convergence, CGX-03 | Yeh–Hummer term [U formula]: 10.2% of D (water-like), 24.9% (η = 50 mPa·s, L = 5 nm) |
| P7b | WLF re-referenced to T₀ without transforming C₁ | passes | n/a | passes units and frame | CG3-05 re-reference identity | Honest max\|Δlog a_T\| = 2.66e-15; planted 5.573 decades. WLF→VFT 4.4e-15; Arrhenius re-reference 1.0e-15. |
| P8 | Honest closed-cell Gibson–Ashby form (C = 1) at ρ*/ρ_s = 1 | — | — | **false FAIL** of the naive endpoint relation "ρ* → 1 recovers the solid": 0.75 at φ = 0.5, 0.84 at φ = 0.8 | CG3-08 endpoint-or-refuse; Hashin–Shtrikman bounds recover both endpoints (0.025 and 0.200 W/m/K) | — |
| P9 | f64 mass fractions; unsorted summation | passes | n/a | **bitwise permutation fails**: 0.1+0.2+0.3 = 0.6000000000000001 ≠ 0.3+0.2+0.1 = 0.6; 29 distinct sums over 200 permutations of 1,000 values; spread 1.7e-12 | CG0-04 exact simplex; CG3-01 canonical-order reduction | Σ[0.7, 0.2, 0.1] = 0.9999999999999999 in f64 and exactly 1 as rationals. Sorting by species id first gives 1 distinct sum (P11). |
| P10 | Velocity Verlet, harmonic oscillator | — | order: error ratio 0.25 under dt halving (6.25e-4 → 2.5e-3 from ω·dt 0.05 to 0.1) | — | CG1-05, CG3-09; NVE bound CG0-02 | Bounded shadow-energy error up to ω·dt = 1.9 (0.90); blow-up at 2.01 (2.2e6) |
| P12 | Binary activity model with ln γ₁ = A·x₂², ln γ₂ = B·x₁², A ≠ B, fitted separately | passes | n/a | passes | CG0-07 Gibbs–Duhem | Consistent residual 2.8e-11 (finite-difference limited); inconsistent 0.150 = 2(B−A)·x₁x₂ at x₁ = 0.5 |

**What the matrix shows.**
1. **H-B6-A is killed.** Defects P1, P2, P5, P6, P7b and P12 pass every generic tier. Only P3, a discretisation bug, is caught generically.
2. **H-B6-D is downgraded.** P1 is invariant under every listed relation. P8 and P9 show that relations stated without their domain or arithmetic model fail honest code. A gauntlet that fails honest code teaches agents to weaken it. That is a reward-hacking pressure on the coding agents themselves (§5.7).
3. **H-B6-C is downgraded, not killed.** P1 at perturb = 1 shows construction working exactly. P2 shows a property that no constructor can guarantee under a standard integrator.
4. **H-B6-E survives.** Each defect is caught by exactly the gate written for it, and P4 and P8 show that a mis-declared gate is itself a defect. Liveness must therefore cover both directions: the planted defect fails, and the honest control passes.

### 2.3 Attacks on B, C, D and E

**B, oracle-first: DOWNGRADE.**
- **Conventions dominate agreement (FACT, P5).** At ρ* = 0.8 the gap between r_c = 2.5σ and 4σ is 0.32 ε per particle (and 0.52 ε/σ³ in pressure). Truncating, shifting, switching or tail-correcting decides the comparison, so oracle agreement certifies matching conventions.
- **Independence.** B2 §5.5 builds `fchem-md` on frankenscipy FFT, so an fsci-fft-backed PME cannot be checked against fsci-fft. The PME oracle is a direct Ewald or direct sum (CG2-03). FrankenSim's own words make frankenscipy "the conformance oracle" where semantics **overlap** (`plan:594`); overlap implies independence.
- **Runtime limits (FACT).** P1 limits runtime to the constellation (`plan:64`), so external codes are offline fixture generators only, as in frankenscipy's capture workflow (`README.md:628-650`). Their licences are B7's scope [U].
- Oracles become one lane (CGO); no row goes green on agreement alone.

**C, construction-first: DOWNGRADE.**
- **Positivity is not structural (FACT, P2).** Three production stiff integrators go negative while the linear invariant holds to ≤6.6e-12. Clipping would break the invariant, so the step must be rejected or the run refused.
- **Admitted bypasses (FACT).** fs-thermochem's `irreversible()` channels can have negative entropy production, and "callers must retain their physical-domain and finite-step entropy gates" (`kinetics.rs:265-268`). Its instantaneous outputs are "not a finite-step entropy or global passivity certificate" (`CONTRACT.md:2042-2044`).
- **Imported mechanisms.** Imported kinetics carry fitted constants (E016).
- Rule kept: "construct, then gate the residue". Each constructor still has a liveness test showing it refuses the planted bad input.

**D, metamorphic-first: DOWNGRADE.**
- **Blind to thermodynamic inconsistency (P1, P13).** Cycle affinity is invariant under every listed relation.
- **Rigid motion under PBC (derivation).** The symmetry group is translations plus the lattice point group. Rotating coordinates without the cell changes the image set, so SE(3) invariance is exact only for isolated systems.
- **The Gibbs paradox.** Splitting a component into two same-identity halves changes ideal mixing entropy by R·ln 2 per mole unless identities merge first.
- **Arithmetic model (P9, P11).** Bitwise permutation invariance needs canonical-order reductions.
- D stays as CG3, with per-law domains. It is primary only for R3 ensemble observables.

**E, registry plus liveness: SURVIVE (amended).**
- **Ceremony risk (FACT).** The kitchen registry has 19 rows and zero green, evidence or implementations, by its Wave-0 design.
- **Counter-evidence (FACT).** The instrument registry turned 23 rows green with 191 test refs, and its gate refuses removal (`instrument_claims.rs:9-16`).
- **Liveness.** It turns "gate exists" into an executable fact. What remains is the risk of planted defects that are too easy (§3).
- Amendments: kill criterion K-B6-1, an independent mutation audit (β-B6-2), and two-directional liveness (P4, P8).

---

## 3. Self-attack on the favoured design (H-B6-E)

1. **The planted set grades itself.** Abandon or redesign if an independent offline mutation pass, run by another agent with a `cargo-mutants`-class tool [U], leaves more than 20% of non-equivalent mutants alive in CG0-gated code at month 6 (β-B6-2).
2. **Battery cost.** MD convergence relations multiply runs by about 4–8. If nightly cost exceeds 64 core-hours (TARGET), tier the battery: CG0 and the lints nightly, CG1–CG3 weekly, MD convergence per release. CG0 is never dropped.
3. **Registry without catches.** Drop the registry layer and keep per-crate gates if no closed bug bead cites a CG gate by month 6 (FrankenSim `check-closures` precedent).
4. **Wrong obligation table.** `LongHorizonMeanLoad` suits MD averages, not rare-event transitions. The battery is a floor only.
5. **Abandon E if,** for two milestones, a real defect found by B5 coupons or the gym traces to code that passed every obligated gate.

## 4. Verdicts and bead updates

Bead states: `bb-yq8` (A) **killed**, confidence high. `bb-twi` (B), `bb-i8i` (C) and `bb-nh8` (D) **downgraded**, medium. `bb-3yr` (E) **survived (amended)**, medium. Each role is as in §0.

---

## 5. Recommended design

### 5.1 Tier map (DESIGN)

| fchem tier | FrankenSim tier | Content | Runs |
|---|---|---|---|
| **CG0** Exact chemistry invariants | G0 | Conservation, positivity, simplex, detailed balance, second law, Gibbs–Duhem, Onsager, passivity, gel identities, species-thermo consistency | Every CI run; audits also run on every gym record (INV-GYM-10) |
| **CG1** Order verification | G1 | MMS for reaction–diffusion, migration, coupled heat and PCM; declared non-smooth orders; stiff order reduction; integrator order | Nightly |
| **CG2** Known answers and canonical benchmarks | G2 | B3 GF-1…GF-7; B5 MVC-0 item 4; Ewald; LJ EOS; TraPPE implementation reproduction; GC test-set statistics | Nightly (closed form), weekly (MD) |
| **CG3** Metamorphic | G3 | Permutation, canonicalisation completeness, rigid motion (PBC-correct), units through data paths, TTS, Arrhenius, mixing limits, density endpoints, dt/cutoff/size/length convergence, extraction identity | Nightly; MD weekly |
| **CG4** Chaos and cancellation | G4 | LabRuntime oracles under AllPoints injection; checkpoint-resume identity; NoClaim partials; worker faults; budget exhaustion | Nightly |
| **CG5** Determinism | G5 | Declared class per crate and row; goldens on both ISAs; fs-detaudit worker matrix; libm and powi lints; seed-ensemble reproducibility | Lints on every run; audits nightly; cross-ISA per release |
| **CGX** Anti-exploitation | (robotics §16.10) | Detector liveness for planted artefact exploits; all-run guards | Per release, and before any campaign is admitted |
| **CGR** Registry and meta-gates | (xtask checks) | `check-chem-claims`, vv-manifest parity, color admission, no-promotion, tolerance ratchet, gate liveness | Every CI run |
| **CGO** Oracle policy | (plan §12) | Dev-only oracles; fixture provenance; independence; disagreement handling | Per fixture capture |

The gates live in the crate under test: `tests/` plus its `CONTRACT.md` conformance list. Cross-crate drivers, planted-defect fixtures and convention vectors live in `fchem-vv`, B5's governance crate, so no new crate is added (B5 PM-1: 44 crate names are already in play, X2 §PM-1). FrankenSim's fs-mms, fs-casebook, fs-detaudit, fs-vvreg and fs-eproc are dev-dependencies, admitted after G-B1-0.

### 5.2 Gate register (DESIGN; thresholds are TARGET, calibrated at M0 on the planted and honest fixtures)

Crate names follow B1 §5.2, plus B2 rungs under B1's `fchem-rung-*` convention (X3 §5.5 amendment), B3's `fchem-protocol`, `fchem-arena`, `fchem-gym` and `fchem-ir`, B4/X1's `fchem-specimen` and `fchem-durability`, and B5's `fchem-vv`, `fchem-provenance` and `fchem-corpus`. "Worker" means `workers/fsim-worker/fchem-fsim-worker` (B1). "Due" is months from program start; B5's M0 is months 0–2.

**CG0: exact chemistry invariants**

| ID | Gate | Owner | Pass / fail criterion | Planted defect (must FAIL) / honest control (must PASS) | Due |
|---|---|---|---|---|---|
| CG0-01 | Element and charge balance | `fchem-formula` (construction); every crate that builds a stoichiometric matrix (`fchem-rung-network`, `fchem-thermo-bridge`, `fchem-durability`) | `fs_qty::verify_conservation` returns `Ok` for every shipped reaction set (FACT: exact i128, `chemistry.rs:876-886`). Rational coefficients are scaled by their exact LCM. Polymers are balanced at **functional-group** level (NCO + OH → urethane), and Mn or DPn are never rounded into counts. | A urethane step missing one H is refused, with the element named. Mn as an integer is refused by type. | 0–2 |
| CG0-02 | Linear-invariant (mass) audit | kinetics and transport integrators: `fchem-rung-meso`, `fchem-rung-network` (kinetic MC in integer counts), `fchem-durability`, worker consumers | ‖A·c(t) − A·c(0)‖∞ ≤ 1e-11·‖A·c(0)‖∞ for closed volumes (P2 achieved ≤6.6e-12); exchange terms are explicit | A product dropped from the RHS fails; Robertson at rtol 1e-8 passes | 2–6 |
| CG0-03 | Positivity | as CG0-02, plus `fchem-formulation` | No accepted state has a negative amount: reject and retry, else a typed refusal. Silent clipping is a defect; recorded clipping marks the record `invalid` in confirmation. | BDF at rtol 1e-3 (P2: −3.5e-7) is flagged; rtol 1e-8 passes | 2–6 |
| CG0-04 | Exact simplex | `fchem-formulation` (replaces B1's "closure tolerance", X1 I-7) | Exact rationals or decimals with Σ = 1 exactly; f64 views are derived; basis conversions are exact or carry an interval | f64 `[0.7, 0.2, 0.1]` (Σ = 0.9999999999999999, P9) is refused | 0–2 |
| CG0-05 | Detailed balance and Wegscheider | `fchem-thermo-bridge`; `fchem-durability` and `fchem-rung-meso` (condensed phase) | Reverses come from Gibbs energies (FACT, `kinetics.rs:5-7`). Otherwise, for every cycle in an exact integer basis of ker N, \|Σν ln(k_f/k_r) + Σν ΔG°/RT\| ≤ 1e-10. Driven networks declare their chemostats. | P1 ×1.5 (−0.405) fails; Gibbs-derived passes | 3–6 |
| CG0-06 | Second law | as CG0-05, plus `fchem-rung-meso` | (a) R·r_net·ln(r_f/r_r) ≥ 0 per reversible reaction. (b) A closed isothermal system has σ(t_end)/σ(0) ≤ 1e-9. (c) Finite step: G(cₙ₊₁) ≤ G(cₙ) + 1e-12·\|G\|. (d) Prony E_i ≥ 0 and τ_i > 0. Irreversible channels are labelled, and their σ sign is reported. | P1 (σ_ss/R = 1.72e-2) fails; a negative Prony weight is refused | 3–6 |
| CG0-07 | Gibbs–Duhem | `fchem-thermo-bridge` (via `gibbs_duhem_column_residuals`, `solution.rs:1011-1016`); `fchem-rung-meso` (Flory–Huggins with N, until UA-B6-4) | Analytic column residuals ≤ 1e-12 at 1,000 simplex points; Euler G = Σnᵢμᵢ to 1e-12 | P12 (0.150) fails; Margules passes | 4–9 |
| CG0-08 | Onsager reciprocity and passivity | `fchem-rung-meso`; worker consumers of fs-flux | L symmetric to 1e-12 and PSD in an independent-flux basis; Maxwell–Stefan pairs symmetric (`fs-thermochem/CONTRACT.md:3289`); not applied under fields or rotation, or to frame-dependent Fick D | An asymmetric Soret/Dufour pair fails | 6–12 |
| CG0-09 | Species-thermo consistency | `fchem-thermo-bridge`; card owner `fchem-packs` | dh/dT = c_p and ds/dT = c_p/T to 1e-10; g = h − Ts; range-boundary jumps ≤ the declared bound; K(ΔG°) = k_f/k_r to 1e-12 | An h-coefficient inconsistent with c_p fails | 2–6 |
| CG0-10 | Viscoelastic causality | `fchem-rung-meso`; B3 `kk-violation` | Prony passes KK by construction (test kept). Non-Prony sources need declared tail and model support (X4 §4), otherwise `kk-unsupported`. | High G′ with low G″ (PO-GYM-04) fails | 4–9 |
| CG0-11 | Network and gel identities | `fchem-rung-network` | Exact rational gel point (B2 G-R1); w_sol ∈ [0, 1], = 1 below p_c, continuous at p_c; ν_e ≥ 0; Macosko–Miller within the kinetic-MC CI | Number-average functionality in place of weight average fails | 3–7 |
| CG0-12 | Statistical inputs | `fchem-polymer` | Mw ≥ Mn > 0, Đ ≥ 1, exact or interval normalisation | Đ < 1 is refused | 0–3 |

**CG1: order verification** (harness `fs-mms`; the 0.2 gate is `ORDER_GATE_TOLERANCE`, `fs-mms/src/lib.rs:29`)

| ID | Gate | Owner | Criterion | Planted / honest | Due |
|---|---|---|---|---|---|
| CG1-01 | MMS battery declared in data (`MmsMatrix`-style rows; gaps explicit) | `fchem-rung-meso` (migration with partition, moisture plus hydrolysis, heat plus PCM); `fchem-durability`; worker compositions | \|p_obs − p_th\| ≤ 0.2 on ≥ 4 rungs; hand-derived forcing with a discrete-residual self-check (O-B6-2) | P3 (p = 1.015) fails; honest 2.000 | 3–6 |
| CG1-02 | Asymptotic-range rule | `fchem-vv` (harness) | The slope gate applies only when the last three local orders agree within 0.2. Dropped pre-asymptotic rungs are recorded in the case record. | P4 T-ladder: the global fit of 1.81 must not be used, and local orders 2.00/2.00 qualify | 3–6 |
| CG1-03 | Non-smooth and moving-front orders | owner of each front solver (worker for fs-material phase enthalpy; `fchem-rung-meso` for solvent or Case II fronts [U]) | Expected order is declared per method and metric (enthalpy method: front position p = 1, T away from the front p = 2), against an exact Neumann similarity solution | An honest solver gated at p = 2 for the front must be reported as a **mis-declared gate** (P4: front 1.008) | 4–9 |
| CG1-04 | Stiff order and order reduction | kinetics integrator owners | Prothero–Robinson y′ = λ(y − φ) + φ′ at λ ∈ {−1, −1e3, −1e6}; the observed order is recorded and the declared order reduction [U] is honoured | Gating every λ at classical order is a mis-declared gate | 3–6 |
| CG1-05 | MD integrator order | `fchem-rung-md` | Velocity Verlet: energy-error ratio under dt halving in [3.6, 4.4] (P10: 4.0); constrained dynamics: the declared order after SHAKE/RATTLE tolerance | Half-kick omitted, giving first order, fails | 6–12 |
| CG1-06 | Sensitivity order | any rung exposing gradients to fs-bo or the gym | Adjoint (or forward-mode) vs central difference along random directions; slope 2 for central difference until the roundoff floor (FrankenSim G3 text) | A gradient with a dropped chain-rule term fails | 6–12 |

**CG2: known answers and canonical benchmarks**

| ID | Gate | Owner | Criterion | Due |
|---|---|---|---|---|
| CG2-01 | B3 analytic fixtures GF-1…GF-7 | `fchem-protocol`, `fchem-arena` | As in B3 §6.15. I re-derived GF-1 (E′ = 5.5, E″ = 4.5, tan δ = 0.81818), GF-2b (26.5 °C), GF-3 (CS = 0.3894; recovery τ_r = τ₁(E∞+E₁)/E∞ checked), GF-4 (Fox 272.7 → 285.7 K) and GF-5 (ν = 400.9 and 115.2 mol/m³). All reproduce. | 1–3 |
| CG2-02 | B5 MVC-0 item 4 planted-truth oracles: Stefan slab, contact step, generalized-Maxwell harmonic plus WLF, `PcmComposite` enthalpy and entropy closure | `fchem-wedge`, worker | Exact solution within 1e-9 relative for closed forms; within the CG1 order gate for discretised forms | 2–6 |
| CG2-03 | Ewald vs direct sum | `fchem-rung-md` | Small neutral cells: \|E_Ewald − E_direct\|/\|E\| ≤ 1e-8 with converged parameters; Madelung constant of rock salt to 1e-6 [U reference value]; result invariant to the splitting parameter α within 1e-8 (CG3-09). **The oracle must not use fsci-fft when PME does** (§2.3). | 6–12 |
| CG2-04 | LJ fluid reference states | `fchem-rung-md` | NVT U/N and P at published reduced state points within combined stated uncertainty, under an **identical declared cutoff and tail convention** [U datasets] | 6–12 |
| CG2-05 | Force-field implementation reproduction | `fchem-rung-md` | Reproduce the FF authors' **simulated** values (e.g. TraPPE-UA n-alkane densities [U]). This is verification of implementation. Agreement with experiment is validation and belongs to B5 MVC-1/2, not here. | 9–15 |
| CG2-06 | Group-contribution cards | `fchem-rung-gc` | Each method card reproduces its source paper's reported test-set statistics (B2 G-R1) on the source's own set; groups outside the set are refused | 4–9 |
| CG2-07 | Ideal-gas equilibrium | `fchem-thermo-bridge` | fs-thermochem Gibbs minimisation equals a frankenscipy-minimised Gibbs (`fsci-opt` dev oracle) to 1e-10 relative in mole fractions | 2–6 |
| CG2-08 | Cross-code MD (B5 "B-axis") | `fchem-vv`, `fchem-rung-md` | RadonPy PI1070 rows reproduced under a matched protocol, tagged `Computed-MD`, never counted as experimental (B5 §5.2) | 12–18 |

All CG2 rows are pinned in `data/vv-corpus/chem/chem-v1.tsv` with the kitchen header (`schema_version … status partition`, FACT `kitchen-v1.tsv:1`). They are **lint-only** until FrankenSim seeds them (UA-B6-1): `validate_entry` checks them, but no `CitationReceipt` is minted (FACT, `fs-vvreg/src/lib.rs:10-12`). That is acceptable, because verification rows need only numerical evidence.

**CG3: metamorphic**

| ID | Relation | Owner | Criterion | Planted / honest | Due |
|---|---|---|---|---|---|
| CG3-01 | Permutation | `fchem-molgraph`, `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-md` | Hash bitwise-invariant over 1,000 permutations; C0/C1 properties bitwise via sorted-id reductions, else a declared tolerance | Unsorted summation fails (P9: 29 sums); sorted passes (P11: 1) | 0–3 |
| CG3-02 | Canonicalisation completeness | `fchem-molgraph`, `fchem-registry` | On regular and strongly regular graphs, cages, symmetric repeat units and stereo pairs: hash equality ⇔ `is_isomorphic`; full 256-bit identities (X1 §3.8) | Ties broken by input order fails | 0–3 |
| CG3-03 | Rigid motion | `fchem-rung-md` | Isolated: SE(3) invariance to 1e-12, equivariant forces, ΣF = 0. PBC: translations, cell-consistent rotations or lattice operations only. | A pair force violating Newton's third law fails | 6–12 |
| CG3-04 | Units through data paths | `fchem-packs`, `fchem-corpus`, `fchem-rung-md` | kcal/mol·Å, kJ/mol·nm and SI inputs agree within 4 ulp per conversion | kcal read as kJ fails | 0–6 |
| CG3-05 | Time–temperature superposition | `fchem-rung-meso`; worker over `TemperatureShift` | a_T(T_ref) = 1; re-reference C₁′ = C₁C₂/(C₂+T₀−T_r), C₂′ = C₂+T₀−T_r within 1e-13 in log₁₀ a_T; transitivity; WLF ↔ VFT; pole refusal (`visco/temperature.rs:33-37`); only inside a simple window (B4 C) | P7b (5.57 decades) fails; honest 2.7e-15 | 3–6 |
| CG3-06 | Arrhenius consistency | `fchem-durability`, `fchem-thermo-bridge` | Re-reference invariance to 1e-14 (P7: 1e-15); exact two-point E_a; curvature detector on ≥3 temperatures (MR47) | A two-mechanism dataset trips the detector | 4–9 |
| CG3-07 | Mixing-rule limits | `fchem-formulation`, `fchem-rung-gc`, `fchem-rung-meso` | Pure endpoint recovered (bitwise under exact arithmetic); χ = 0 → ideal; FH with N = 1 → regular solution; a zero-fraction component changes nothing; a same-identity split equals the merged result | Skipping identity merging fails (ΔS = R ln 2) | 3–9 |
| CG3-08 | Foam density endpoints | `fchem-rung-meso` | **Endpoint or refuse**: recover the solid at ρ*/ρ_s = 1 and the gas at 0, or declare ρ_max < 1 in the `ValidityDomain` and refuse beyond it; Hashin–Shtrikman bounds bracket in-domain estimates; monotone | Undomained closed-cell Gibson–Ashby fails (P8: 0.84); HS passes | 4–9 |
| CG3-09 | Convergence relations | `fchem-rung-md`, `fchem-rung-network` | dt/2: ratio in [3.6, 4.4]; r_c + 1σ: Δ ≤ tolerance under the declared tails (P5); box ×2 consistent with the declared finite-size correction (P6); length ×2: SE ∝ t^(−1/2); Ewald α ±20%: ΔE ≤ 1e-8 | Each P5/P6 configuration is flagged | 9–15 |
| CG3-10 | Extraction and protocol relations | `fchem-protocol` | PO-GYM-05 bitwise; DSC integral invariant under the realistic instrument; PCM onset monotone in scan rate | A dropped latent term (40 kJ/kg) fails | 1–3 |
| CG3-11 | Representation-path independence | `fchem-formulation`, `fchem-polymer` | Every admissible conversion path agrees within the composed bound (plan `:611`) | Dropped end groups fail | 3–6 |

**CG4: chaos and cancellation**

| ID | Gate | Owner | Criterion | Due |
|---|---|---|---|---|
| CG4-01 | Runtime under the lab | `fchem-runtime`, `fchem-gym`, `fchemd` | `LabRuntime` with `LabInjectionRunner` `InjectionStrategy::AllPoints` over study, experiment and worker-session regions: the 12 fed oracles (task leak, obligation leak, quiescence, loser drain, finalizer, region tree, deadline monotonicity, cancellation protocol, …) all pass. Coverage claims are limited to the **fed** 12 (FACT, README `:358-365`). | 2–6 |
| CG4-02 | Checkpoint-resume identity | `fchem-rung-md`, `fchem-rung-network`, `fchem-durability` (long integrations); harness `fchem-runtime` | Pause at a seeded random step, serialise, resume: bit-identical trajectory and receipts to the uninterrupted run, in the declared class (C1 or C2). The checkpoint includes RNG, thermostat, barostat, neighbour-list epoch and integrator history. Planted: omit thermostat RNG state, which must fail. | 6–12 |
| CG4-03 | Cancelled partials are NoClaim | `fchem-gym`, `fchem-ledger` | A cancelled MD or kinetic run never yields a `SlotClaim` or `ObservationRecord` above NoClaim (B2 §5.6); the ledger records a tombstone, not a result | 3–9 |
| CG4-04 | Worker-boundary faults | `fchem-fsim-client` | Killed worker, truncated FSMATPK or corrupted frame each give a typed refusal and no partial ingestion | 2–6 |
| CG4-05 | Budget exhaustion | `fchem-runtime`, `fchem-gym` | Hard envelopes refuse; failed and retried attempts are charged (X4 §4 "Budget and outcomes") | 3–6 |

**CG5: determinism**

| ID | Gate | Owner | Criterion | Due |
|---|---|---|---|---|
| CG5-01 | Declared class per crate and row | every crate (`CONTRACT.md`); `fchem-vv` (registry) | One class per crate, per the template; the row class is ≤ the weakest owner's ceiling. **fs-thermochem-backed rows are capped at `one-host`** (FACT, ceilings table `kitchen_claims.rs:74-80`). | 0–2 |
| CG5-02 | Goldens and coupling registry | crates claiming `cross-isa` | Golden digests reproduce on aarch64 and x86-64, debug and release; `fchem-golden-couplings.json`, with bumps under GOLDEN_POLICY (FACT `docs/GOLDEN_POLICY.md:13-25`) | 2–6 |
| CG5-03 | libm and powi doctrine lints | `xtask` (`check-libm`, `check-powi` analogues over `fchem-*`) | Cross-ISA crates use only `fs_math::det` transcendentals; no `powi` in deterministic paths; `// det-ok:` escapes only in oracle comparisons | 0–2 |
| CG5-04 | Worker-matrix audit | same-ISA crates; harness fs-detaudit | Bit identity across worker counts {1, 2, 4, 8, 16, 32} with first-divergence localisation | 3–9 |
| CG5-05 | Stochastic reproducibility | `fchem-rung-md`, `fchem-rung-network` | C2 replay is bitwise at a fixed worker count. C3: ≥ 3 seeds, whose observable CIs agree at the declared level; seed variance recorded. Mode tag on every C3/C4 result; C4 is never cited (B3 FCHEM-REF-405). | 6–12 |

**CGX: anti-exploitation (gym agents)**

| ID | Gate | Owner | Criterion | Due |
|---|---|---|---|---|
| CGX-01 | Detector liveness | `fchem-arena` | Every B3 §6.10 detector flags its planted exploit and passes an honest control (B3 GATE-GYM-03), on both arms, with full denominators (X4 §4) | 3–6 |
| CGX-02 | All-run cheap guards | `fchem-gym` | CG0 audits, unit and identity checks, FF coverage and applicability domain run on **every** run; expensive perturbations run on declared finalists (X4 amendment) | 3–6 |
| CGX-03 | Chemistry artefact exploits (added to B3's list) | `fchem-arena`, `fchem-rung-md` | Each is flagged: (i) a thermostat that injects energy ("flying ice cube" [U]); (ii) plain truncation (P5); (iii) a net-charged Ewald cell; (iv) a kcal/kJ swap; (v) a box smaller than the chain's end-to-end distance; (vi) D from a 3 nm box (P6); (vii) MD-rate Tg compared with DSC Tg without a rate card (WLF: 3.1 K per decade, 69 K over 10 decades extrapolated [U], P7); (viii) runs under 10 autocorrelation times; (ix) negative concentrations (P2); (x) a non-Wegscheider mechanism (P1) | 6–12 |
| CGX-04 | Identity and cache poisoning | `fchem-registry`, `fchem-gym` | An agent-submitted structure cannot alias a cached record: full hashes; canonical-identity collisions are checked against `is_isomorphic` on insert | 3–6 |
| CGX-05 | Surrogate holes | `fchem-gym` | A BO optimum in a surrogate hole is flagged `surrogate-exploited` (B3); out-of-domain refusal via `DiscrepancyModel` (FACT, B2 §5.1 cites `fs-evidence/src/discrepancy.rs`) | 6–12 |

**CGR: registry and meta-gates (the coding agents' reward-hacking surface)**

| ID | Gate | Owner | Criterion | Due |
|---|---|---|---|---|
| CGR-01 | `check-chem-claims` | `xtask`, `fchem-vv` | All §5.6 rules. Named `check-chem-claims`, because FrankenSim's `check-claims` already means "README hashes/crates/sentinels must exist in code" (`main.rs:37`). Amends B5 §6.1. | 0–2 |
| CGR-02 | vv-manifest parity | `xtask`, `fchem-vv` | `chem-v1.tsv` header, unique `chem-*` ids, ≥ 25% `holdout-locked` among value-bearing rows (kitchen floor); every `vvreg:chem-*` reference resolves, fail-closed | 0–2 |
| CGR-03 | Color admission | `xtask` | No positive `Color::Verified` or `Color::Validated` literal in `fchem-*/src` outside `fchem-claim` (the admission adapter) and tests. Cross-pass structs carry `AdmittedColor` or a receipt handle (X1 I-1). | 0–2 |
| CGR-04 | No promotion | `xtask` | Numerical-only public APIs (rungs, kernels) cannot return types that carry validation authority (FrankenSim `check-no-promotion` analogue) | 0–2 |
| CGR-05 | Tolerance ratchet | `xtask`, `fchem-vv` | Every gate tolerance lives in `fchem-gate-tolerances.toml`. Loosening one fails CI unless the same change adds a justification row naming a bead and the evidence. Tightening is free. | 0–2 |
| CGR-06 | Gate liveness | `xtask`, `fchem-vv` | For every gate id in a green row's battery, its planted-defect test exists, is not `#[ignore]`d, and **fails the gate**, and its honest control passes. A gate whose planted defect stops failing turns the row `ungated`. | 0–2 |
| CGR-07 | Non-deletion and contract shrink | `xtask` | D21 non-deletion of rows and gate ids against HEAD; no `CONTRACT.md` cut below 80% unless the text moved (FrankenSim `check-contracts` rule, `main.rs:8-12`) | 0–2 |
| CGR-08 | Closure evidence | `xtask` | A closed bug bead in a gated crate cites a regression test or a disposition (FrankenSim `check-closures`). The hit rate per gate family is counted for K-B6-1. | 2–6 |

**CGO: oracle policy**

| ID | Rule | Owner | Criterion |
|---|---|---|---|
| CGO-01 | Dev-only Franken oracles | every crate | frankenscipy and franken_networkx appear as `[dev-dependencies]` for oracle use; the xtask emits a visible note per external dev-dependency (FrankenSim `main.rs:471-474` precedent). A library used at runtime on a path cannot be that path's oracle. |
| CGO-02 | Offline external fixtures | `fchem-vv` | Output from OpenMM, LAMMPS, GROMACS, Cantera, RDKit or similar enters only as committed fixtures. Each records tool, version, input-deck hash, **convention vector** (cutoff, tail, switching, thermostat, barostat, constraint tolerance, Ewald precision, units) and licence class [B7]. Fixtures are never generated in CI; nothing external is linked (FrankenSim P1). |
| CGO-03 | Parameter transcription | `fchem-packs`, `fchem-rung-md` | FF and GC parameter files are checked against the primary publication's tables, by an agent other than the transcriber (two-source rule). A mismatch is a CG2 failure, not a tolerance issue. |
| CGO-04 | Disagreement | `fchem-vv` | Disagreement with an oracle opens a bead against one side (FrankenSim plan `:594`) and turns the row `ungated` until it is resolved. It never raises the tolerance (CGR-05). |

### 5.3 Obligation selection: ClaimClass and exactness → mandatory battery (DESIGN)

`fs_evidence::ClaimClass` and its required regimes are FACT (`claim_class.rs:9-26, 86-98`). The battery is a floor: rows may add gates and may not remove them.

| ClaimClass (required regime) | Typical chemistry rows | Mandatory gates |
|---|---|---|
| `ConservedQuantity` (`DiscreteBalanceCertificate`) | Element balance, mass closure, enthalpy closure of the PCM composite | CG0-01…04, CG0-09, CG5-01 |
| `RootOrEventTime` (`IntervalRootOrTaylorEnclosure`) | Gel point or gel time, PCM onset temperature | CG0-11, CG2-01; interval enclosure of the root (fs-ivl, B1 V0) |
| `LocalStability` (`SpectralOrLyapunovCertificate`) | Miscibility, spinodal direction (fs-thermochem curvature) | CG0-07; Hessian sign certificate; "not a global stability certificate" kept (`fs-thermochem/CONTRACT.md:663-664`) |
| `LongHorizonMeanLoad` (`StatisticalObservableWithModelEvidence`) | MD density, D, δ, ΔTg (B2 §5.4) | CG1-05, CG2-03…05, CG3-03, CG3-09, CG4-02, CG5-05, CGX-03 |
| `DutyCycleReliability` (`SequentialRareEventStatistics`) | B4 R4 durability (X1: fs-govern CR-07) | Pre-measurement, only the machinery is verified: fs-eproc type-I error at adversarial stopping times ≤ α under simulated nulls (FrankenSim §13.2). No physical row goes green before B5 MVC-2. |
| `ExactLongChaoticTrajectory` (`NoUsefulBound`) | Any request for a specific MD trajectory as a claim | A refusal gate: FCHEM-REF-304 fires (B3) |

| Exactness (registry vocabulary, FACT `kitchen_claims.rs:35`) | Additional obligation |
|---|---|
| X-Exact | An exact fixture (rational or closed form) plus the CG0 construction-liveness test |
| X-Consist | A CG1 order gate with a declared expected order and an asymptotic range |
| X-Struct | A structure-preservation certificate (passivity, KK, positivity) plus a residual |
| X-Est | CG3 relations, a CGO oracle fixture with a matched convention vector, and declared uncertainty. Never `use_class: Absolute` (B2 UseClass) |

### 5.4 Determinism classes per rung (DESIGN, reconciling B2 §5.6, B3 §6.11 and FrankenSim)

| Rung or crate | B3 class | FrankenSim CONTRACT class | Registry `determinism` | Gate | Note |
|---|---|---|---|---|---|
| R0 identity: `fchem-elements`, `-formula`, `-molgraph`, `-polymer`, `-formulation`, `-registry` | C0 | `Deterministic` | `cross-isa` | CG5-02 goldens | Integer, rational and BLAKE3 only |
| R1a `fchem-rung-gc` | C1 → cross-ISA | `Deterministic` | `cross-isa` | CG5-02/03 | Canonical-order sums (P9 and P11 force this) |
| R1b `fchem-rung-network`, recursion | C1 | `Deterministic` | `cross-isa` | CG5-02/03 | `fs_math::det` roots and logs |
| R1b kinetic MC | C1 per seed, C3 ensemble | `DeterministicPerIsa` (single stream) | `same-isa`; `statistical` for ensembles | CG5-04/05 | Counter-based RNG; no thread-order dependence |
| R2 `fchem-rung-meso` and worker-side FrankenSim laws | C1 | ≤ weakest owner | **`one-host`** wherever fs-thermochem is an owner | CG5-01 | FACT ceiling; lifts when FrankenSim lands goldens (UA-B6-5) |
| R3 `fchem-rung-md`, trajectory | **C2** (fixed worker partition, B2 §5.6) | **no class**: `DeterministicPerIsa` requires worker-count invariance (`DETERMINISM_CLASSES.md:14`) | `one-host`, with the worker count stated in the row | CG4-02, CG5-05 | O-B6-4. TARGET: C1 by month 12 through a decomposition fixed independently of thread count (β-B6-3). |
| R3 MD, ensemble observables | C3 | `Fast` (envelopes) | `statistical` | CG5-05, CG3-09 | ClaimClass `LongHorizonMeanLoad` |
| R4–R7 moonshots | C3/C4 | `Fast` | `statistical` / `fast-mode` | CG5-05 | Never cited from C4 |
| `fchem-protocol` extraction | C0/C1 | `Deterministic` | `cross-isa` | CG3-10 | PO-GYM-05 bit for bit |
| `fchem-arena` verdicts | C1 | `Deterministic` | `cross-isa` | CG5-02 | INV-GYM-01: a pure function of the records |

### 5.5 Oracle strategy (DESIGN)

The **dev-only Franken oracles** are:
- `fsci-integrate` (Radau, BDF and LSODA) for stiff kinetics; LSODA is bit-identical to SciPy 1.17.1 on its diff lane (`frankenscipy/README.md:426`);
- `fsci-special` and `fsci-integrate` quadrature;
- `fsci-opt` for Gibbs minimisation (CG2-07);
- `fsci-constants` against the `fchem-elements` pack, as a two-source check;
- franken_networkx `is_isomorphic` for CG3-02.

Because `fchem-molgraph` links franken_networkx at runtime (B1), the independent oracle for that path is exhaustive permutation on graphs with n ≤ 9. The **in-crate slow paths** are direct Ewald for PME, and dense exact rational arithmetic for simplex and stoichiometry. **Offline external fixtures** (CGO-02) come from MD codes, Cantera and RDKit/InChI [U, B7]. Each records its convention vector, and a disagreement opens a bead rather than defining truth.

### 5.6 The chemistry claims registry (DESIGN)

`fchem-claims.json`, schema `franken-chemistry-claims-v1`, owned by `fchem-vv` and checked by `xtask check-chem-claims`. A claim is a `(subject_family, numerical_image, qoi)` row, never prose (FrankenSim D19).

```json
{ "subject_family": "pu-network", "numerical_image": "r1b-macosko-miller-ideal", "qoi": "sol-fraction",
  "owner_crates": ["fchem-rung-network", "fchem-polymer"], "rung": "R1b",
  "claim_class": "conserved-quantity", "exactness": ["X-Exact"], "use_class_ceiling": "Rank",
  "implementation_status": "unimplemented", "gate": "ungated",
  "gate_battery": ["CG0-01","CG0-11","CG0-12","CG2-01","CG3-07","CG5-02"],
  "live_default": "no", "determinism": "cross-isa", "evidence": [], "budget_row": null,
  "corpus_refs": [], "notes": "Seed row; ideal-network model only; kinetic-MC bracket is a separate row." }
```

Rules (DESIGN). Rules 1–5 are inherited from the FrankenSim registries (FACT, `kitchen_claims.rs:1-20`, `instrument_claims.rs:1-27`); rules 6–10 are new.
1. D21: rows and gate ids are never deleted relative to HEAD.
2. Verification-Tooling Honesty: `green` requires `implemented` plus resolvable in-tree evidence for **every** id in `gate_battery`.
3. D25: `live_default: "yes"` requires green plus a budget row. MD rows are campaign jobs and never `live_default`.
4. Determinism composes by the weakest owner, with the CG5-01 ceilings table, which includes `fs-thermochem: one-host`.
5. Flags are string enums.
6. `gate_battery` ⊇ the §5.3 floor for the row's `claim_class` and `exactness`.
7. CGR-06 liveness for every battery id.
8. `use_class_ceiling: "Absolute"` is refused for X-Est rows and for any R3 Tg row (B2: "absolute Tg always NoClaim").
9. `claim_class: "exact-long-chaotic-trajectory"` is refused as a target.
10. `corpus_refs` resolve into `chem-v1.tsv`.

Seed rows at M0 (all `ungated` and `unimplemented`, with empty evidence, per Verification-Tooling Honesty):

| subject_family / numerical_image / qoi | claim_class | Exactness | Battery highlights |
|---|---|---|---|
| elements / r0-ciaaw-pack / standard-atomic-weight-interval | conserved-quantity | X-Exact | CG0-01, CG3-04, CG5-02 |
| molgraph / r0-canonical-label / structure-identity | conserved-quantity | X-Exact | CG3-01/02, CGX-04 |
| formulation / r0-exact-simplex / composition-closure | conserved-quantity | X-Exact | CG0-03/04, CG3-07/11 |
| species-thermo / nasa9-bridge / cp-h-s-consistency | conserved-quantity | X-Exact | CG0-09, CG2-07 |
| reaction-network / gibbs-derived-reverse / cycle-affinity | conserved-quantity | X-Exact | CG0-05/06, CG3-06 |
| pcm-composite / worker-phase-composite / dsc-integrated-enthalpy | conserved-quantity | X-Consist | CG2-01 (GF-2a), CG1-03, CG3-10 |
| touch / contact-transient / contact-temperature | root-or-event-time | X-Consist | CG2-01 (GF-2b), CG1-01 |
| viscoelastic / prony-wlf / storage-modulus-1hz | conserved-quantity (evaluation) | X-Exact (numeric); X-Est (physical) | CG0-06(d), CG0-10, CG3-05 |
| network / r1b-flory-stockmayer / gel-point | root-or-event-time | X-Exact | CG0-11 |
| foam / r2-gibson-ashby / relative-modulus | long-horizon-mean-load | X-Est | CG3-08 |
| film-migration / r2-fick-partition / mass-loss-curve | conserved-quantity | X-Consist | CG1-01/02, CG0-02/03, CG0-07 |
| md-alkane / r3-trappe-ua-nvt / liquid-density | long-horizon-mean-load | X-Est | CG2-04/05, CG3-09, CG5-05, CGX-03 |

### 5.7 Anti-reward-hacking: two populations (DESIGN)

- **Gym agents** exploit simulator artefacts. Covered by CGX-01…05, B3's detectors (whose liveness the CG gates prove), and X4's all-run guards. The robotics precedent is "a velocity d/h from nothing" (`franken_robotics/…:6105-6110`). Its chemistry analogues are thermostat energy, a truncation jump (P5: −0.01632 ε per crossing), and free energy from a non-Wegscheider mechanism (P1).
- **Coding agents** exploit the gauntlet itself: they loosen tolerances, delete gates, re-freeze goldens, mark rows green, or write gates that cannot fail. Covered by CGR-05/06/07, CG5-02 and K-B6-2. P4 and P8 are the honest-control half: a gate that fails correct code is fixed by correcting its declaration (domain or order), never by deleting it.

### 5.8 Interfaces and invariants (DESIGN)

- **No new runtime crate.** Gates live in each crate's `tests/`. Shared drivers (planted fixtures, convention vectors, the asymptotic-range fitter, the closed-system σ auditor) live in `fchem-vv` behind a non-release `gauntlet` feature. `xtask` owns the lints.
- **Audit API:** `trait ChemAudit { fn audit(&self, s: &StateView) -> AuditVerdict }`, with `AuditVerdict { Pass, Fail { gate: GateId, residual, bound }, NotApplicable { reason } }`. NotApplicable is never counted as a pass (X4). Gym records carry the verdict list (INV-GYM-10). `GateId` is a closed enum generated from the register; an unknown id fails CGR-01.
- **INV-B6-1.** No green row has a battery gate whose planted defect does not fail.
- **INV-B6-2.** Every tolerance is read from `fchem-gate-tolerances.toml`; no literal tolerance appears in a test.
- **INV-B6-3.** An oracle is never linked into the runtime path it verifies.

### 5.9 Bets, kill criteria, OPEN items and upstream asks

| Bet | Statement (HYPOTHESIS) | Falsifier | Tested at |
|---|---|---|---|
| β-B6-1 | Gates catch real defects | No closed bug bead cites a CG gate as its catching evidence by month 6 (CGR-08) | Month 6 |
| β-B6-2 | Planted sets are not self-grading | Independent offline mutation audit: > 20% of non-equivalent mutants survive in CG0-gated kinetics and thermo code | Month 6, then quarterly |
| β-B6-3 | Worker-count-invariant MD is cheap | C1 (fixed decomposition independent of thread count) costs > 25% throughput vs C2 at 30k atoms | Month 12 (with B2 β3) |
| β-B6-4 | The gauntlet fits CI | Nightly CG0–CG5 cost > 64 core-hours (TARGET) | Month 6 |

| Kill | Trigger | Fallback |
|---|---|---|
| **K-B6-1 Ceremony** | At month 6, fewer than 50% of the rows B5 G-FC-1 needs are green with live batteries | Freeze new rows and new crates (B5 PM-1); work only wedge rows until the ratio holds |
| **K-B6-2 Fooled gate** | Any gate is shown to pass a defect it is declared to catch (FrankenSim §13.2 Sev-0) | Every row whose battery contains that gate turns `ungated` until a planted defect reproducing the escape fails it |
| **K-B6-3 Cost** | β-B6-4 falsified | Tier the battery (§3 item 2); CG0 and CGR never move off every-run |

| OPEN | Fail-closed default |
|---|---|
| O-B6-1 One crate map (44 names in play; adjudication pending) | Gates belong to the crate under test; this file uses B1 names, and §5.2 is a crosswalk input for synthesis |
| O-B6-2 frankensympy derivative programs are pre-certification (`frankensympy/README.md:6`) | Hand-derived MMS forcing plus a discrete-residual self-check; no symbolic generation in CI |
| O-B6-3 fs-vvreg chemistry seeding | CG2 rows are lint-only and no `CitationReceipt` is minted; verification needs no Validated color |
| O-B6-4 Class for fixed-partition MD replay | Registry `one-host` with the worker count stated; `Fast` for any claim that would need worker invariance |
| O-B6-5 Compile health of the V0 leaf (B1 G-B1-0) | Dev-dependencies on fs-mms and the others are admitted only after G-B1-0 passes |
| O-B6-6 Holdout fraction (kitchen 25% vs B5 cohort rules, X4 §5) | `chem-v1.tsv` enforces ≥ 25% mechanically; stricter cohort rules from B5 apply on top |
| O-B6-7 Standard texts (ASTM, ISO) unverified | Protocol fixtures are `InspiredBy`, as B3 OPEN-GYM-1 says |
| O-B6-8 Tolerances in §5.2 are proposals | Calibrated at M0 between the honest and planted residuals (CG0-05: 0 vs 0.405); recorded in the ratchet |

Upstream asks (records only; FrankenSim is read-only):
- **UA-B6-1.** fs-vvreg: a seeding path for domain-extension entries, so that chemistry benchmarks can mint numerical-only `CitationReceipt`s.
- **UA-B6-2.** `DETERMINISM_CLASSES.md`: name a fixed-partition replay class, or confirm that `one-host` with a stated worker count is the sanctioned scope.
- **UA-B6-3.** fs-mms: an asymptotic-range or local-order-stability helper (P4 evidence). Optional; `fchem-vv` can wrap it downstream.
- **UA-B6-4.** fs-thermochem: Flory–Huggins with chain-length asymmetry as a domain-general owner, Gibbs–Duhem-tested like the regular solution.
- **UA-B6-5.** fs-thermochem cross-ISA goldens, to lift the `one-host` ceiling.

### 5.10 Corrections and cross-pass amendments surfaced by this pass

| Item | Source | Correction |
|---|---|---|
| fs-eproc closure | my X1 §3.4 | Runtime deps fs-math only (`Cargo.toml:13-19`); OPEN closed (for cc_2) |
| `check-claims` | B5 §6.1 | Collides with FrankenSim's check; use `check-chem-claims` |
| C2 class | B3 §6.11, B2 §5.6 | No FrankenSim class; O-B6-4 default |
| "closure tolerance" | B1 §5.2 | Exact simplex (CG0-04; X1 I-7); P9 is direct evidence |
| fsci-fft in `fchem-md` | B2 §5.5 | Fine at runtime; PME needs a non-FFT oracle (CG2-03) |
| franken_networkx in `fchem-molgraph` | B1 §5.2 | CG3-02 needs an independent small-graph oracle |
| "rigid-motion invariance" | MO bullet | Isolated systems or cell-consistent PBC operations only (CG3-03) |
| "ρ* → 1 recovers the solid" | MO bullet | Endpoint or refuse (CG3-08; P8) |

---

## 6. Flagship check and the "malformed" falsifier

The gauntlet verifies **implementations** of models. For each Q-001 property:

| Decisive property | Model (owner) | Pre-measurement gates | Side of the line |
|---|---|---|---|
| E′ near 1 Hz at skin T | Prony / fractional Zener plus WLF (FrankenSim; R2) | GF-1; CG0-06(d), CG0-10, CG3-05 | Model; verifiable |
| Tg and drift | Fox, DiBenedetto, GC; MD ΔTg | GF-4; CG2-06; CG3-07; CGX-03(vii) | Model; absolute MD Tg refused |
| Hydrolysis or oxidation rate | Arrhenius networks (`fchem-durability`) | CG0-05/06, CG1-04, CG3-06 | Model; long-term extrapolation refused (MR47) |
| Plasticizer migration | Fick plus Flory–Huggins partition | CG1-01/02, CG0-07 | Model; verifiable |
| Effusivity, latent heat | Analytic contact; `PcmComposite` | GF-2a/2b; CG1-03 | Model; verifiable |
| Compression set | SLS recovery (GF-3) | GF-3; `mechanism-incomplete` refusal | Physical part only; chemical set has no model |
| Cell-gas diffusion | Fick (fs-porous) | CG1-01 | Model; verifiable |
| Tack beyond the Dahlquist screen (E040 [U]) | None (fs-tribo excludes adhesion) | Refusal gate only | No model |

**Not malformed for B6.** Every decisive property except tack and chemical set has a published model whose implementation CG0–CG3 verify, exactly or by order, before measurement. For those two, the gate proves that the refusal fires.
- **Foam:** the PCM closure, contact, Stefan-order, density-endpoint and migration gates are due by month 9.
- **Coating:** the WLF and Prony, gel, detailed-balance, Arrhenius-curvature and migration gates are due by month 9. Durability rows stay `ungated` until B5 MVC-2.

---

## 7. Residuals

**What would change my mind:**
- an independent mutation audit showing that CG0 gates add nothing over generic tiers (β-B6-2 falsified);
- evidence that FrankenSim already intends chemistry gates upstream, which would move CG0-05/06/07 into fs-thermochem;
- a FrankenSim ruling that dev-dependency consumption of fs-mms and the others is disallowed for sibling programs, which would mean lifting with provenance (≈ 5 small crates);
- B7 finding a licence barrier on every MD oracle, which would leave CG2-04/05 with only published-table fixtures.

**What I could not check:**
- No Rust was compiled. fs-mms, fs-casebook and fs-detaudit admission as dev-deps is reasoned from manifests, not built (B1 G-B1-0 is still OPEN).
- The asupersync `LabInjectionRunner` usage is from its docs and module headers. It was not executed.
- The Yeh–Hummer constant, the LJ tail formulas, the Gibson–Ashby closed-cell form, the WLF "universal" constants and the Prothero–Robinson order-reduction literature are [U]. My numbers are computed from those formulas, not verified against the sources.
- External tool conventions and licences are B7's scope.
- Tolerance values are proposals (O-B6-8).
