# R3X integration log: I-S1 (S02–S09, Part VIII, minor scientific/document defects)

Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Every change was made with targeted Edit replacements. Numbers
marked "recomputed" come from my own scripts in the session scratchpad (`stefan.py`, `checks.py`, `swell.py`,
`swell2.py`, `gel2.py`). FrankenSim facts were read at frankensim HEAD `b21249bd88` (read-only).

## S02: crosslinked-network uptake needs elastic swelling thermodynamics

- **Disposition:** Adopted as capability, with OPEN-RUNG-50 for ownership beyond the first slice.
- **Verification (own derivation):** Hong et al. 2008 free energy per dry volume, with J = 1 + vC. μ = ∂W/∂C, and it
  matches a finite-difference derivative of W in both the free and the laterally constrained case.
  - Free swelling: ln a = ln(1−φ) + φ + χφ² + ν_eV₁(φ^{1/3} − φ).
  - Constrained swelling: ln a = … + ν_eV₁(1/φ − φ), with in-plane nominal stress s₁ = −ν_eRT(J² − 1).
  - At V₁ = 1e-4 m³/mol, 296 K and χ = 0.4: J_free = 6.44227 / 3.74681 and J_constrained = 3.02793 / 2.19402 at
    ν_e = 100 / 400 mol/m³, with |s₁| = 2.0103 / 3.7544 MPa. The uncrosslinked polymer dissolves.
  - At χ = 0.9: J_free = 1.60942 / 1.57875 and J_constrained = 1.57700 / 1.49667. The FH root 1.62127 is recovered
    at ν_e → 0.
  - Dry limit: J → 1.001012 at ln a = −5. The small-strain modulus is ν_eRT, consistent with GF-05.
  - The review's claim holds: equal mixing parameters with different ν_e or constraint give different uptake.
- **Sections:**
  - §16 module row (g).
  - New §16.7, with the ψ table, the stages, J-B and the ID table.
  - §19.2 UA-08 extended; §19.3 network row.
  - §23.3 Solubility/Hansen row; §36.5 isotherm.
  - §39.2 migrant model status; §39.4 stage 5; §39.5 item 4.
  - App. E.21; App. F UA-08 extended, plus UA-50.
  - §50.2, §53.1, App. J and App. K rows; §56.5 BD-352; §56.6 stage-2 row.
- **New IDs:** G-RUNG-50, INV-RUNG-51, OPEN-RUNG-50, UA-50, GF-50, PD-150, ADR-054, BD-352,
  `FCHEM-RUNG-SWELLING-NO-NETWORK`.
- **Cross-references:** §16.9 (I-S2, S14 debonding lane) as the consumer of swelling stress. OPEN-RUNG-07's default
  (no local FH solve) is kept unchanged.

## S03: MD self-diffusion is not the Fick coefficient

- **Disposition:** Applied.
- **Verification:** Γ = ∂ln a₁/∂ln φ₁ = (1 − φ₁)(1 − 2χφ₁) for FH with N → ∞. This is checked against the numerical
  derivative. Darken: D_V = (φ₂D*₁ + φ₁D*₂)Γ, which with D*₂ ≈ 0 reduces to the Vrentas–Duda form D*₁φ₂²(1 − 2χφ₁).
  - At φ₁ = 0.1: D_V/D*₁ = 0.7614 (χ = 0.3) and 0.6156 (χ = 1.2).
  - At φ₁ = 0.5, χ = 1.2: −0.0500, so transport is uphill. The spinodal is at 0.4167.
  - Dilute limit: D_V → D*₁.
  - A network term shifts Γ, from 0.846 to 0.8486 at ν_eV₁ = 0.04.
- **Sections:**
  - §12.1 diagram; §12.2 `SlotSemantics::Diffusion(DiffusionSpec)`; §12.2 diffusivity and W3 rows.
  - §12.3 conversion table: dilute closure, Darken/MS with Γ, frame change.
  - §16.4 model; §16.6 G-RUNG-51 and failure modes.
  - §17 header row; §17.1 analysis (self-D; Yeh–Hummer applicability); §17.5 migration row; §17 failure modes.
  - §23.3 apparent D; §36.5; App. E.13 units and kinds; App. E.22.
  - §50.2; App. K; §29.6 code.
- **New IDs:** G-RUNG-51, GF-51, PD-151, `FCHEM-RUNG-DIFFUSION-KIND`. BD-353 is shared with S04.

## S04: scalar sol fraction → species-resolved MobileSpeciesInventory

- **Disposition:** Applied.
- **Verification:** At equal total mass, early-time sink uptake per species is 2c₀√(Dt/π). A 50/50 split at D = 1e-13
  and 1e-15 m²/s gives 0.55 of the single-species value (GF-52), so equal w_sol does not fix the flux. The
  Macosko–Miller terms wᵢP^{fᵢ} are species shares, but not the fragment-size distribution; that limit is stated in
  §15.2.
- **Sections:**
  - §12.2 `Source(SourceSpec)`; the slot renamed `source_sol_fraction` → `source_inventory` (old name recorded in
    the row); §12.3 inventory → flux row; §12.6 aging.
  - §15.2 recursion note, the Outputs row and the J-B paragraph.
  - §16 row (d); §16.4 `MobileSpeciesInventory` struct, source, units and outputs; §16.6 G-RUNG-52.
  - §8 and §30 key rows (`extractables_fraction` separate); the glossary "Sol fraction".
  - §39.6 sol-migration and cleaner rows; §39.7 PROT-SOL-01 (chemical sol versus protocol-dependent extractables).
- **New IDs:** G-RUNG-52, GF-52, PD-152, `FCHEM-RUNG-SOURCE-UNRESOLVED`, BD-353 (shared with S03).

## S05: migrant uptake is not intrinsically irreversible

- **Disposition:** Applied.
- **Verification:** Conceptual. The C067 FACT is kept: water, network and migrant are separate states. Only its
  reversible/irreversible labels are reframed as per-transition properties. Ethanol and IPA are volatile solvents
  that can extract sol and leave damage behind. Oils can desorb to a liquid or a wipe.
- **Sections:**
  - §0.5; §6.8 example 4; §9.3 table; §9.8 (INV-DUR-50, G-DUR-50).
  - §24.2 checkpoint comment; §23.3 humidity chamber.
  - §39.0 row; §39.2 FACT/DESIGN, the `MigrantState` and `MigrantTransition` types, and the migrant table row.
  - §39.4 stage 5; §39.6 cleaner row; §39.10 refusal row.
  - §53.1 OPEN-DUR-01 default; glossary "Blooming"; H004 row.
- **New IDs:** INV-DUR-50, G-DUR-50, GF-53, PD-153, ADR-051, BD-354, `FCHEM-DUR-TRANSITION-UNDECLARED`.
- **Cross-references:** The wipe and surface reservoirs are those of I-S2's S15 (INV-DUR-61, G-DUR-61). That
  overlap is recorded in INV-DUR-50.

## S06: GF-11 is a scenario, not a universal surface-flux claim; four ledgers

- **Disposition:** Applied.
- **Verification (recomputed independently):** Two-phase Stefan problem with equal properties: k = 0.035, ρ = 50,
  c_p = 1500, L = 60 kJ/kg and the hot face at T_m + 4 K. The root was found by Brent and by bisection, which agree to
  1e-12.

  | Subcooling | λ | Surface coefficient | Latent-front coefficient |
  |---|---:|---:|---:|
  | 0 K | 0.220016273 | 473.262846 | 450.899183 |
  | 4 K | 0.189133632 | 548.251342 | 387.608603 |
  | 8 K | 0.164309394 | 629.254760 | 336.734055 |

  - Ratios at 8 K: surface +33.0%, latent −25.3%.
  - Stefan jump at 8 K: liquid-side flux 612.494 minus solid-side flux 275.760 equals the latent flux 336.734.
  - Ledgers at 300 s, 0 K: 16,394.306 = 774.700 sensible + 15,619.606 latent J/m².
  - Ledgers at 300 s, 8 K: 21,798.024 = 10,133.214 sensible (liquid 2,913.583, solid 7,219.632) + 11,664.810 latent.
  - Energy residual below 1.5e-11 J/m². The review states below 1.3e-10, so ours is consistent.
  - One-phase checks reproduce the plan's figures: 473.263–588.580 and 450.899–547.970 W·m⁻²·s^½; t100 = 22.4–34.6 s;
    t50 = 89.6–138.6 s; a 1 cm melt in 1,107–749 s; the fixed-flux cap holds for 176–271 s.
  - Melt depth at 300 s: 5.21, 4.48 and 3.89 mm.
- **Sections:**
  - §16.3: foam initially at T_m; the "favourable drive / sensible heating lowers flux" sentence replaced by a DESIGN
    and FACT paragraph citing GF-54.
  - §16.6 failure modes; §23.5 G-GYM-01 (GF-11 meaning; GF-54).
  - §38.0 row; §38.1 qualification, the falsifier replaced, the FACT table and the four-ledger DESIGN.
  - §38.6 PROT-TOUCH-02 observables and axes; §38.7 refusal row; §38.8 stage 8; §38.9 OPEN-WEDGE-03 default.
  - §48 CG2-02 (two-phase oracle, PD-154).
  - §50.2 G-GYM-01; App. E.12 counterexample; BD-088 and BD-130 done-when.
- **New IDs:** GF-54, PD-154, ADR-052, `FCHEM-PROT-SCENARIO-AS-ENVELOPE`.

## S07: reverse the §38.5 recharge counter-requirement; operating window

- **Disposition:** Applied.
- **Verification:** Logic check. A PCM melting above the maximum actual interface temperature never melts under the
  skin, so "melting onset above skin-analog temperature" as a counter admits the useless card and rejects the useful
  one. The review is right.
- **Sections:**
  - §38.5 TASK-J-A-02-01 counter, rewritten as two clauses: `melts` below T_interface_max − dT_margin from the full
    h(T) chart, and `refreezes` at T_return within the rest time from the induction-time distribution.
  - §38.5 DESIGN on positive controls and joint satisfiability, with GF-55 (cards A, B, C).
  - §23.5 G-GYM-50; §38.7 refusal row; BD-103 done-when.
  - App. K TASK row.
- **New IDs:** G-GYM-50, GF-55, PD-155, ADR-055, `FCHEM-GYM-TASK-UNSATISFIABLE`.

## S08: G_N against `e_inf`; slot types encode mechanical semantics

- **Disposition:** Applied.
- **Verification:** E = 2G(1 + ν) = 9KG/(3K + G); E = 3G only as ν → ½ (K → ∞). E* = 9K*G*/(3K* + G*) at one
  frequency. A melt has G(t → ∞) = 0 whatever its plateau, so a finite-frequency plateau modulus is not an equilibrium
  modulus.
- **Sections:**
  - §12.2: the `SlotSpec.semantics` field; the `SlotSemantics`, `MechanicalMeasure`, `DiffusionSpec` and
    `SourceSpec` types; the equal-units DESIGN paragraph; the `e_inf` row (never G_N; a melt keeps 0).
  - §12.3: the SR1b uncertainty row and the conversion table.
  - §12.6 DMA; §12.7 INV-RUNG-50, G-RUNG-53 and failure mode (6); J-B text.
  - §15.2 plateau-bracket DESIGN and the Outputs row.
  - §20 `GeneralizedMaxwell` row; App. E.3.
  - BD-116 done-when; §29.6; §50.2; App. J; App. K.
- **New IDs:** INV-RUNG-50, G-RUNG-53, GF-56, PD-156, ADR-050, BD-350, `FCHEM-RUNG-SLOT-SEMANTICS`.
- **Cross-references:** `SlotSemantics` is described as the slot-level instance of §6.0's quantity semantics
  (I-EP1). The text at §8 line "slot quantity semantics (§12.3)" (G-ID-70) already points here.

## S09: linear Prony compression recovery is not a product model at 25–90%

- **Disposition:** Applied with correction.
- **Correction:** The review routes high strain to "the finite-strain owner", and I checked that owner. At frankensim
  `b21249bd88`, `crates/fs-material/src/hyper.rs` offers Neo-Hookean, Mooney–Rivlin, Gent, decoupled Ogden with U(J)
  and HGO. The `visco_hyper.rs` branches relax isochorically (det F_v = 1), and there is no compressible cellular
  (hyperfoam) energy. So the route would land on an owner that cannot represent densifying foam. I added UA-51 (a
  compressible cellular energy) and kept the review's alternative, a protocol-specific surrogate validated on
  hold-out data, as the near-term path. The CS_orig = CS_defl·ε identity and GF-03 are kept; I recomputed 0.0974,
  0.1947 and 0.3505.
- **Sections:**
  - §20 `GeneralizedMaxwell` and `ViscoHyperelastic` rows, the latter stating the FACT about the HEAD.
  - §12.6; §23.5 INV-PROT-50 and G-PROT-50; G-GYM-01 GF-03 note; CG2-01 note.
  - §36.4 strain-domain DESIGN.
  - §37.5/§38 J-A-04 row; §38.0, §38.2 stage 8, §38.3 and §38.4 rows; §38.6 PROT-CS-04; §38.7 refusal.
  - App. F UA-51; §56.4 BD-351 (and BD-186 edge and done-when); §56.6 finite-strain row.
- **New IDs:** INV-PROT-50, G-PROT-50, GF-57, PD-157, UA-51, ADR-053, BD-351, `FCHEM-PROT-STRAIN-DOMAIN`.

## Part VIII: thermal counterexample and the checks that should survive

- **Disposition:** Applied.
- **Verification:** The counterexample is as under S06. The survivors I reproduced:
  - 59 zero-failure bound 0.0495076 and 58 → 0.0503393;
  - one failure, first n = 93 (59 gives 0.0778979);
  - 14/14 → 0.807364; sign test 4/4 = 0.0625;
  - foam pMDI 45.7271 / CO₂ 3.5721–4.3972 / capsule 0.0933097–0.0937911 / core 0.0746478–0.0844120 at the old EW;
  - TB 4,550 s = 75 min 50 s, 950 s (26.4%) over;
  - C14–C24 = 11; OpenFF 0.8333 against 5/6 differs by 4.0e-5 relative;
  - gel point; WLF; CS basis.
- **Sections:** App. E.12 and the new App. E.23, a "recomputed checks that survive" paragraph that keeps each item
  as stated, with section pointers.
- **Cross-references:** TB is §18.1 (I-S2, S21); C14–C24 and water are §34.3 and §31.2 (I-D, D10); OpenFF is
  §17.1/CG2-60 (I-S2, S17). The base task-graph facts and the App. K index are preserved as stated (I-AR,
  consolidation).

## Minor scientific/document defects (Part I list)

- **Disposition:** Applied. The gel-point item is applied with correction to the plan narrative only.
- **Gel point (§15.2; CG0-11 note):** Recomputed. My first pass gave 0.6364 because it excluded water; with water
  counted as an f = 2 A-component (a₃ = 0.2866) I reproduce 0.6388/0.9034, 0.6832/0.9661 and 0.6584/0.9311. Both
  wrong values lie above the correct one. The false "other side … PD-20 cannot catch it" sentence is replaced. Both
  PDs are kept as distinct errors, each failed by the two-sided tolerance.
- **WLF pole:** §36.1 now uses T₀ − C₂′ = T_r − C₂ (example: 248.4 K, not 278.4 K). Re-referencing is exact to 1e-15.
  Also fixed: CG3-05, App. E.7 and the App. K `FCHEM-PROT-WLF-POLE` row.
- **GF-02b tolerance:** 0.1 K absolute (1% of the 10 K drive), in §23.5, §37.5 row 2, §38.8 stage 7, CG2-01, BD-088
  and BD-130.
- **§38.4 "exact":** now "the exact solution of the idealized model".
- **Water 9.008 against 18.015:** I-D (D10) had already pinned EW = 9.0075 in §31.2, §31.5 and §31.6, and I built on
  that text. On top of it:
  - §31.6 water eq 0.199834 → 0.199833 (1.8/9.0075 = 0.1998335). Total 0.374870 confirmed.
  - §15.1 constant set; glossary "Isocyanate index".
  - App. E.20, whose worked example is unchanged at display precision (0.3331 eq, 61.60 pphp).

## Consolidation notes

1. **PD numbering:** PD-50…59 already existed (§48.9 and §48.10), so my planted defects are PD-150…157, a
   three-digit extension of block 50–59. Rename them if the final pass prefers a different convention. GF-50…57 and
   all other IDs sit inside the block.
2. **App. E numbering:** I added E.21–E.23 after E.20, and they were free when added. If another integrator also
   appended E.21+, renumber one set and update the pointers. Mine are cited from §16.4, §16.7, App. E.13 and E.23.
3. **Counts not edited:** the App. K headers and total (new rows: 2 INV-RUNG, 1 INV-DUR, 1 INV-PROT, 4 G-RUNG,
   1 G-DUR, 1 G-PROT, 1 G-GYM, 6 ADR, 1 OPEN, 2 UA, 8 GF, 8 PD, 8 FCHEM), the §50/§51/§53 summary lines, the §56.0 "193
   units" and the §56.1 graph facts.
4. **Freeze closure:** BD-352…354 were added to the §56.5 D-003 freeze closure list. The §56.1 "16 gated" count must
   become 19 under the freeze.
5. **New dependency edges:**
   - BD-116 ← BD-350.
   - BD-186 ← BD-351.
   - BD-190 ← BD-353.
   - BD-172 ← BD-352, BD-354.
   - New beads' own edges: BD-350 ← BD-048; BD-351 ← BD-088, BD-350; BD-352 ← BD-144, BD-145, BD-116;
     BD-353 ← BD-350, BD-116, BD-145; BD-354 ← BD-146, BD-353.
   - By hand, the longest chains to BD-172 and BD-180 are unchanged: BD-353 and BD-354 sit at depth(BD-143) + 2 and
     + 3, at or below BD-191's + 4. The graph check should confirm this [U].
6. **Rename:** the slot `source_sol_fraction` is now `source_inventory`. Its old name stays in the §12.2 row. No
   other plan text used the old slot name.
7. **Overlaps cross-referenced, not duplicated:**
   - S15 wipe and surface reservoirs (INV-DUR-61) with S05.
   - S14 §16.9 with S02.
   - §6.0 quantity semantics (I-EP1) with S08.
   - D10 water (I-D).
   - S17 and S21 (I-S2).
8. **OpenFF:** §17.1's "0.5/0.8333 OpenFF-style" shorthand is S17's (CG2-60) and was left for I-S2.
