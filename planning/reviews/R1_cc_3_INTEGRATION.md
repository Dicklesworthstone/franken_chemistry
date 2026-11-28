# R1_cc_3 integration log (integrator I3)

Review: `planning/reviews/R1_cc_3.md` (polymer and materials-science reviewer; 17 findings: 0 critical, 6 high,
4 medium, 7 low). Target: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, edited in place with targeted Edit
replacements only. I1 and I2 were editing at the same time. Where I1 had already reworded a sentence (§9.6,
INV-DUR-05, G-DUR-04, §10.5, G-RUNG-03, CG0-11), I appended to their text and reverted nothing. Part IX was not
touched.

Recomputation scripts (python3, R = 8.314462618) are in the session scratchpad: `net.py` (gel points, w_sol, μ_e/ν_e),
`neumann.py` (Stefan problem, fixed-flux cap) and `misc.py` (binomial counts, decades, Gibson–Ashby, CO₂, b_T, GF-03 × ε,
Dahlquist units).

## Verdict counts

| Verdict | Count | Findings |
|---|---|---|
| Wholeheartedly agree (applied, some adapted to plan conventions) | 14 | 01, 02, 03, 05, 06, 07, 09, 10, 11, 12, 13, 15, 16, 17 |
| Somewhat agree (core applied; one clause changed or rejected) | 3 | 04, 08, 14 |
| Disagree | 0 | none |

No finding was rejected outright. Three clauses were rejected or changed:

- **04:** "pooling … except by exact basis conversion" was rejected. A basis conversion fixes only the denominator. The
  specimens, strains, dwells and recovery times still differ, so DR-X1-11 forbids pooling across keys.
- **04:** D3574-D maps to a key of its own instead of a `method_variant` of `compression_set_iso1856`.
- **14:** the re-key of the Henkel row to `tg_dma_storage_onset` was not made. The TDS names no edition and does not
  say it followed E1640's assignment.

## Per finding

### R1-cc_3-01 (high): group-fraction weighting of f and g. Wholehearted.

**Recomputation.** The §31.5 recipe gives a₃ = 0.2866 and f_w = 2.2866. The number average f_n is 2.2113 and the
mass-weighted value 2.1249.

| Weighting | p_A,c with HDI trimer (g = 3) | p_A,c with a diisocyanate (g = 2) |
|---|---|---|
| Group fractions (correct) | 0.6388 | 0.9034 |
| Number averages (PD-20) | 0.6584 | 0.9311 |
| Mass fractions | 0.6832 | 0.9661 |

- The squared gel points p_c² are exact rationals: 108901191/266883640 (g = 3) and 108901191/133441820 (g = 2).
- w_sol with the diisocyanate (B mass 23.94 g), correct against mass-weighted:
  - at p_A = 1: 0.0280 against 0.1510 (5.4×);
  - at p_A = 0.95: 0.3059 against 1.0 (mass weighting reports no gel);
  - at p_A = 0.92: 0.6881 against 1.
- Mass weighting and PD-20 err on the same side of the correct value, and mass weighting errs further, so a gate
  built only to catch PD-20 does not catch it. Hence a separate defect.

**Sections changed:**
- §15.1 (f_n and group-weighted f_w defined; "mass fractions never weight a functionality")
- §15.2 (Flory–Stockmayer and Macosko–Miller bullets)
- §15.4 failure modes and G-RUNG-03 (I1's text, appended)
- §31.2 `Functionality` row
- §39.11 stage 3
- §48.3 CG0-11 (criterion, planted, honest, live column M1/M2 as in §48.14)
- §50 G-RUNG-03†
- App. E.1, E.2
- App. A (Functionality, Gel point)
- App. K (PD-20 meaning, PD-64)

**IDs:** new **PD-64**. The review's "PD-20b" was renumbered in the existing format, never renumbering.

### R1-cc_3-02 (high): strands against junctions; phantom (ν_e − μ_e)RT; trapped entanglements. Wholehearted.

**Recomputation.**
- ν_e = Σ_{m≥3}(m/2)[X_m] and μ_e = Σ_{m≥3}[X_m], so ν_e ≥ 1.5 μ_e.
- A perfect f = 3 network gives (ν − μ)/ν = 1/3 = 1 − 2/f.
- The E.3 crossing values recheck at 305 K: 39 (affine), 79 (phantom, f = 4) and 118 mol/m³ (phantom, f = 3). They
  are now labelled as perfect-network values.
- I tightened the review's bound 0 ≤ μ_e ≤ ν_e to 0 ≤ μ_e ≤ (2/3)ν_e, which follows from the definitions.

**Sections changed:**
- §15 outputs row (ν_e strands, μ_e junctions; `crosslink_density_effective` = ν_e)
- §15.2 plateau bracket (three members: affine, phantom, trapped-entanglement (ν_e − hμ_e)RT + G_N⁰T_e)
- §15.4 (PD-65 failure mode)
- §39.4 stage 3; §39.11 stage 3
- §48.3 CG0-11
- App. E.2, E.3
- App. A (Crosslink density, Plateau modulus)
- App. K

**IDs:** new **PD-65**.

### R1-cc_3-03 (high): sustained PCM uptake is conduction-limited. Wholehearted; adapted.

**Recomputation.** One-phase Neumann problem, λe^{λ²}erf λ = Ste/√π, at k = 0.035 W/(m·K) and c_p = 1,500 J/(kg·K):

| Skin above T_m | Ste | λ | q(t) | 100 W/m² until | 50 W/m² until | Full 1 cm melted | Fixed-flux cap, 50 / 100 W/m² |
|---|---|---|---|---|---|---|---|
| 4 K | 0.10 | 0.2200 | 473/√t W/m² | 22.4 s | 89.6 s | 1,107 s | 176 s / 44 s |
| 6 K | 0.15 | 0.2674 | 589/√t W/m² | 34.6 s | 138.6 s | 749 s | 271 s / 68 s |

- q(300 s) = 27.3 W/m² at 4 K.
- The fixed-flux cap is the quasi-steady front s ≤ kΔT/q.
- Robustness: c_p = 1,650 changes almost nothing (475/√t and 591/√t W/m²). With k × 5, q is 1,058–1,316/√t W/m², and
  50 W/m² holds until 448–693 s.
- The capacity is correct at 30 kJ/m². "300–600 s at 50–100 W/m²" is a capacity quotient and cannot be reached at that
  k_eff.

**Adaptations:**
- Added the fixed-flux cross-check (3–4.5 min) and the k × 5 sensitivity case.
- Attached GF-11 to G-GYM-01, CG2-02, PROT-TOUCH-02 and §37.5's G-WEDGE-01 row 2.
- Added a per-flux "skin-temperature exceedance time" output to §38.8 stage 8 and to OPEN-WEDGE-03's default.
- §38.1's clause on the apparent-capacity effusivity is made conditional ("if that window is GF-02a's").

**Sections changed:**
- §16.3 (DERIVATION block), §16 failure modes, the J-A paragraph
- §23.5 (G-GYM-01; J-A needs)
- §37.5 G-WEDGE-01 row 2
- §38.0 summary row; §38.1 HYPOTHESIS and falsifiers
- §38.6 PROT-TOUCH-02; §38.8 stage 8; §38.9 OPEN-WEDGE-03
- §48.5 CG2-02; §50 G-GYM-01; §53.1 OPEN-WEDGE-03†
- App. E.12; App. A (PCM); App. K (GF index)

**IDs:** new **GF-11**.

### R1-cc_3-04 (high): the J-A foam compression set uses the wrong standard family and basis. Somewhat agree.

**Recomputation.**
- CS_orig = CS_defl × ε, with ε = (h₀ − h_s)/h₀.
- GF-03's 0.3894 becomes 0.0974, 0.1947 and 0.3505 at ε = 0.25, 0.50 and 0.90, a 1.1–4× difference.

**Standards checked:**
- ISO 1856:2018: 4th edition; flexible latex and PU foams over 2 mm; methods A (70 °C), B and C; confirmed 2024.
  The clause-8 basis was not seen (the iso.org page returned 403), so it stays [U].
- ASTM D3574 Test D basis and Test M: [U].
- ISO 815-1 is the rubber method and ISO 7214 the PE-foam method (consistent with the Plastazote pack).

**Applied:**
- New PROT-CS-04 (flexible PU foam) as J-A-04's card.
- `compression_set_iso1856` and a new, separate `compression_set_astm_d3574_d`, each with a mandatory `basis` axis and
  `basis_known [0,0]` while the clause text is unread.
- New `recovery_time_to_fraction`† for TASK-J-A-03-01's slow-recovery counter-requirement.
- PROT-CS-01/-02 kept for rubber and PE foils and comparators.

**Changed or rejected:**
- **Pooling.** "Pooling except by exact basis conversion" is rejected. Conversion is exact within one key and is a
  reporting view only; it never licenses pooling across keys (DR-X1-11; the specimens, strains, dwells and recovery
  times differ).
- **Key for D3574-D.** It gets its own key rather than a `method_variant` of the ISO 1856 key: the plan keeps one key
  per standard family.

**Sections changed:**
- §8.3 compression-set row; §8.7 OPEN-ID-02
- §23.2 kernel table (`load_unload`)
- §23.3 PROT-CS-01, -03, -04
- §23.5 (J-A needs)
- §30.5 (flagship row and three extension rows)
- §36.4
- §38.5 TASK-J-A-03-01, TASK-J-A-04-01
- §38.6 (CS-04 row, CS-01/-02 scoped to foils, CS-03 keys, standards note)
- §53.1 OPEN-ID-02†
- App. A (Compression set)
- App. K (PROT-CS-01/-02 meanings, PROT-CS-04, OPEN-ID-02)

**IDs:**
- New **PROT-CS-04**.
- New keys `compression_set_astm_d3574_d` and `recovery_time_to_fraction`†.
- New axes `basis` and `basis_known`.

### R1-cc_3-05 (high): light and oxidation channel. Wholehearted; adapted.

**Recomputation:** none (chemistry and standards). The claims are [U] where unverified: ISO 4892-2 / ASTM G155, ISO
11357-6, the photo-lability of aromatic isocyanates, and the oxidation of ether segments.

**Applied:**
- New PROT-AGE-06 light card: xenon arc, filtered, mandatory dark control at matched specimen T and RH, measured only,
  no virtual provider.
- An `Irradiance` segment kind and an `Expose{irradiance}` stage.
- Network scission tagged {Hydrolysis, Oxidation, Unattributed}.
- §39.3 HYPOTHESIS on the hydrolysis-against-oxidation trade. NULL-R's ester rule is scoped to humid service and never
  read as a durability ranking.
- New §39.6 thermo-oxidation row; the photo-oxidation row upgraded to MechanismDiscrimination from measured markers.
- New PROT-DSC-04 OIT card (measured only).
- Oxidation markers in PROT-SPEC-01; air against N₂ in PROT-AGE-02.
- New refusal FCHEM-DUR-NO-DARK-CONTROL.

**Adaptation:** no oxidation kinetics anywhere (stage 5 states that "oxidative scission has no kinetics owner"). That
keeps the seven-kernel closure (INV-SUB-06) and adds no law.

**Sections changed:**
- §8.3 durability-cards axes (`radiant_dose_known`, `oxygen_availability`, `cleaner_exposure_known`)
- §9.3 (network row)
- §11.2 KU row
- §23.1 Stage enum; §23.2; §23.3 (AGE-06, DSC-04, SPEC-01); §23.5
- §24 identity table; §24.2 ExposureSegment; §30.2
- §29.6 refusal catalogue
- §30.5 (`oxidation_induction_time`)
- §39.2 (network comment and row); §39.3; §39.4 stages 4–5; §39.6; §39.7 (AGE-02, AGE-06, DSC-04); §39.8 plan step 2
- App. A (ExposureHistory)
- App. K (PROT, FCHEM)

**IDs:**
- New **PROT-AGE-06**, **PROT-DSC-04**, **FCHEM-DUR-NO-DARK-CONTROL**.
- New key `oxidation_induction_time`†.
- New axes `radiant_dose_known`, `oxygen_availability`, `atmosphere`, `pan_type`.

### R1-cc_3-06 (high): the coating has no surface state. Wholehearted; adapted.

**Applied:**
- `surface: SurfaceState` in CoatingState, labelled DESIGN.
- §39.6 rows: matting burnish, slip-additive depletion and bloom, cleaner swelling and extraction, substrate-side
  plasticizer.
- Migrant sources: cleaners and substrate plasticizer, with a declared source face (§16.4, E.13; an undeclared face
  refuses).
- New PROT-SURF-01 (no kernel, measured only).
- New PROT-AGE-07 cleaner wipe as an `isothermal_hold` Expose stage, never an eighth kernel.
- Four surface keys† in §30.5.
- A cleaner-wipe step in the §39.8 measurement plan.

**Adaptations:**
- The surface is a measured-only slot, explicitly "not a fourth modelled variable". This keeps C067's three-variable
  FACT intact.
- The rub program fits `isothermal_hold`, so no new OPEN was needed, as the review itself allowed.

**Sections changed:**
- §8.3; §9.3 (surface slot row; migrant row)
- §11.2
- §16.4
- §23.3 (AGE-07, SURF-01)
- §24.2 StateCheckpoint slots
- §30.5
- §39.0 state-variable row; §39.2 (struct, table and DESIGN paragraph); §39.4 stage 5; §39.6; §39.7; §39.8
- App. E.13
- App. K

**IDs:**
- New **PROT-SURF-01** and **PROT-AGE-07**.
- New keys `surface_roughness_sq`†, `specular_gloss_60`†, `water_contact_angle`† and `kinetic_friction_coefficient`†.

### R1-cc_3-07 (medium): missing J-A loss routes. Wholehearted; adapted.

**Applied: §38.3 rows**
- Capsule damage or core loss in the foaming exotherm. The capsule state is measured on excised foam as
  Δh/(w_core·Δh_core), never inherited.
- Core loss through the shell in hot storage (PROT-TGA-01 plus PROT-DSC-02 around PROT-AGE-02).
- Dynamic fatigue (ISO 3385 / D3574 Test I [U]) as PROT-CFD-01 before and after a `load_unload` pounding stage.

**Applied: other sections**
- §38.3 supercooling row: volume-limited nucleation in micron capsules [U].
- §38.6 PROT-DSC-02: an isothermal hold at T_return, with the key `crystallization_induction_time`†.
- §38.4: the contact row is evaluated at the loaded state.
- §31.6: usable capacity may also fall from capsule damage in the foaming exotherm.

**Adaptations:**
- No new card for fatigue: the existing PROT-CFD-01 plus a staged `load_unload` covers it.
- The existing FCHEM-PROT-CAPSULE-INTEGRITY is broadened ("inherited from the capsule card") rather than a new code.

**Sections changed:**
- §9.3 (J-A capsule-integrity row)
- §23.3 (DSC row, contact row)
- §30.5 (`crystallization_induction_time`)
- §31.6
- §38.3, §38.4, §38.6, §38.7
- App. K (PROT-DSC-02, FCHEM-PROT-CAPSULE-INTEGRITY meanings)

**IDs:**
- New key `crystallization_induction_time`†.
- New axes `hold_temperature`, `capsule_size_distribution`, `contact_pressure` and `compressive_strain` (contact).

### R1-cc_3-08 (medium): TTS vertical shift and first-order transitions. Somewhat agree.

**Recomputation.** 353.15/303.15 = 1.165, a 16.5% plateau rise between 30 and 80 °C.

**Applied:**
- §36.1: a `first-order-in-window` refusal reason on FCHEM-PROT-TTS-INVALID, covering PCM bands and PCL/PTMO
  soft-segment crystallization [U].
- §36.1: a declared `vertical_shift` ∈ {`rho_t`, `t`, `none`}, with b_T = ρ(T)T/(ρ_r T_r) [U: Ferry].
- A path for single-temperature Prony cards, valid only at their own temperature.

**Changed:**
- **Default when no ρ(T) card exists.** The review would refuse. The plan falls back to `t`, records the omitted
  density factor (a few percent) as an assumption, and allows `none` only by flagged declaration. Refusing every
  master curve that lacks a density card would block J-B's only DMA path for a few-percent factor.
- **Refusal code.** The review's new `-OFF-TEMPERATURE` code is replaced by the existing `FCHEM-PROT-OUT-OF-BOX`. A
  single-temperature card queried elsewhere is outside its condition box.

**Sections changed:**
- §36 workflow table
- §36.1
- §38.4 (G′ row)
- §38.6 (PROT-DMA-01)
- App. E.7
- App. A (TTS)
- App. K (FCHEM-PROT-TTS-INVALID meaning)

**IDs:** new axis `vertical_shift`; new refusal reason `first-order-in-window` (not a new code).

### R1-cc_3-09 (medium): DUR4 holds only with zero failures. Wholehearted.

**Recomputation.**
- The smallest n with a one-sided 95% Clopper–Pearson bound ≤ 5% is 59, 93, 124 and 153 for 0, 1, 2 and 3 failures.
- One failure in 59 gives 0.0779; one failure in 93 gives 0.04999.

**Applied:** I1 had already integrated the rule and the planted refusal ("59 enrolled with one failure … refused") in
§9.6, INV-DUR-05, G-DUR-04 and §50. I appended "(two or three failures: n ≥ 124 or 153; computed here)" to §9.6.

**IDs:** none.

### R1-cc_3-10 (medium): missing condition axes. Wholehearted.

**Axes added:**
- Probe tack: `probe_geometry`, `probe_surface_finish`, `temperature`, `relative_humidity`, `film_thickness`,
  `substrate`.
- DMA:
  - `specimen_support` and `film_thickness` (films);
  - `static_precompression` (compression mode, foams);
  - open-cell foam ν is not 0.5 [U].
- Contact: `contact_pressure`, `compressive_strain`.

**Adaptation:** the axes are conditional by specimen class, so a rigid query on another class is not refused for an
irrelevant axis.

**Sections changed:**
- §8.3 (rows for probe tack, dynamic modulus and durability cards)
- §23.3 (probe-tack and contact rows)
- §30.5 (`storage_modulus`, effusivity and probe-tack rows)
- §38.6 (PROT-TOUCH-01, PROT-DMA-01)
- §39.4 stage 8
- §39.7 (PROT-DMA-01, PROT-TACK-01)

**IDs:** axes only.

### R1-cc_3-11 (low): label corrections. Wholehearted.

**Changes:**
- §8.2: HYPOTHESIS → FACT (E087 two Tg values).
- §9.5: C141 is printed beside each claim's own curvature-test power (INV-DUR-03), never in place of it.
- §15.3 and §39.1: split into three labels.
  - FACT: two Tg values, method to be recorded.
  - DESIGN: the plateau premise fails.
  - HYPOTHESIS: a two-phase composite, with the soft phase 71–76 K above its Tg and the hard phase 20–25 K below.
- §16.5: "FACT (C069) for the screen used here; attribution [U]". Dahlquist's 1 s compliance of 10⁻⁶ cm²/dyn equals
  10⁻⁵ Pa⁻¹ (recomputed).
- §39.0 tack-threshold row: same label as §16.5.
- App. A Dahlquist entry: same attribution caveat.

**IDs:** none.

### R1-cc_3-12 (low): φ is the edge fraction; plant the swap. Wholehearted.

**Recomputation.** At ρ*/ρ_s = 0.05 and φ = 0.8:
- correct: 0.64 × 0.0025 + 0.2 × 0.05 = 0.0116;
- swapped: 0.0401 (3.46×).
- Both forms give 0.75 and 0.84 at ρ*/ρ_s = 1, so the endpoint gate cannot see the swap.

**Applied:**
- §16.1 now uses E.9's definition.
- CG3-08 gains one interior value and planted PD-66.

**Sections changed:**
- §16.1; §16 failure modes
- §48.6 CG3-08
- App. E.9 (already correct; swap note added)
- App. A (Gibson–Ashby)
- App. K

**IDs:** new **PD-66**.

### R1-cc_3-13 (low): ISO 8067 and ISO 8301 are not compression-set methods. Wholehearted.

**Verified:** `frankensim/data/matdb/seed-v1/zotefoams-plastazote-ld33-2026/properties.tsv:2` lists "ISO 7214:2012,
ISO 8067:2008 method B, ISO 8301:1991" for the whole datasheet. The titles of ISO 8067 (tear) and ISO 8301 (heat-flow
meter) are [U].

**Sections changed:**
- §8.3 (compression set: ISO 7214 only; the other two named as the datasheet's tear and thermal methods)
- App. A (Compression set)

**IDs:** none.

### R1-cc_3-14 (low): the E1640 convention. Somewhat agree.

**Verified:** the store.astm.org scope of E1640-13 reads "uses the extrapolated onset temperature of the storage
modulus change", over a modulus range of 0.5 MPa–100 GPa. Other editions are [U]. The Henkel pack line 2 cites "ASTM
E1640" with no edition.

**Applied:**
- OPEN-ID-05 reworded to "whether a TDS citing E1640 (edition unstated) followed its assignment", with the E1640-13
  FACT.
- §8.5 and §30.6 row 2 name `tg_dma_storage_onset` as the candidate target.
- §53.1 OPEN-ID-05† and App. K updated.

**Changed:** the row stays on the legacy key with `dma_convention_known [0,0]` instead of being re-keyed with
`source_follows_standard_known`.
- Re-keying would assert a convention the source never states.
- The legacy key plus `unstated` uncertainty already blocks anchoring.

**IDs:** none.

### R1-cc_3-15 (low): one basis for the W4 gap. Wholehearted.

**Recomputation.** One radian at 1 Hz is 0.159 s.

| Run length | Source | Decades short |
|---|---|---|
| 0.046–0.46 ns | D-001 | 8.54–9.54 |
| 1–5 ns | C107 | 7.50–8.20 |

**Sections changed:** both bases are now printed in:
- §12.2 W4 (kept "≥ 1 s (one period)")
- §40.4 OPEN-OWN-04 row
- §53 OPEN-OWN-04 text
- App. E.8

**Pre-existing defect fixed:** App. K rows W5 and W6 both read "W4 E′ at 1 Hz"; they now read "Compression set, 22 h at
70 °C" and "Tack after 2 years" (from §12.2).

**IDs:** none.

### R1-cc_3-16 (low): PU-CONV-1 constants; irrational gel point. Wholehearted.

**Recomputation.** The relative differences between §15.1's constants and PU-CONV-1 are 0.009%, 0.007% and 0.02%.
They are negligible physically but break G-DATA-15's bit-identical requirement.

**Applied:**
- §15.1 cites PU-CONV-1 (56 105; 4 201.7; 9.008) and adds "no other constant set" (G-DATA-15).
- The gel point now has an exact radicand and an fs-ivl enclosure of its root (r = 1/2, f = g = 3 gives 1/√2) in:
  - §15.2, §39.11, CG0-11 and App. E.1;
  - G-RUNG-03, already worded by I1.

**IDs:** none.

### R1-cc_3-17 (low): §31.6 CO₂ assumption, balanced equation, polyol names. Wholehearted.

**Recomputation:**
- NCO available: 0.9 × 0.374859 = 0.337373 eq.
- Leaving 0.175037 eq for the polyols and DEOA, 0.162336 eq remains for water.
- Water reacted: 0.081168 mol.
- CO₂: 3.572 pphp, against 4.40 at complete conversion.
- Final mass 160.76; capsule fraction 15/160.76 = 0.0933.
- Core fraction [0.80, 0.90] × [0.0933, 0.0938] gives [0.0746, 0.0844].

**Applied:**
- §31.6: H₂O + 2 NCO; the assumption is stated; a lower-bound row added; intervals [3.57, 4.40], [0.0933, 0.0938] and
  [0.0746, 0.0844].
- §31.5: ILLUSTRATIVE-ESTER-DIOL; §31.6: ILLUSTRATIVE-ETHER-TRIOL-56.
- §31.6: a DERIVATION note on the interval and on the polyol class.

**IDs:** none.

## Registers and counts after this integration

### Appendix K

| Index | Before | After | What changed |
|---|---|---|---|
| PROT | 27 | 32 | Added CS-04, AGE-06, AGE-07, DSC-04, SURF-01. Meanings updated for AGE-02, CS-01, CS-02, DSC-02. |
| GF | 11 | 12 | Added GF-11. |
| PD | 63 | 66 | Added PD-64, PD-65, PD-66. PD-20 meaning updated. |
| FCHEM | 38 | 39 | Added FCHEM-DUR-NO-DARK-CONTROL. Meanings updated for CAPSULE-INTEGRITY and TTS-INVALID. |
| Total | 823 | 833 | Section headings and table rows both sum to 833. |

Other Appendix K meanings updated: OPEN-ID-02, OPEN-ID-05, W5, W6. New meanings are kept to 12 words or fewer.

### Other registers

- **§50:** G-GYM-01 now includes GF-11; G-RUNG-03† carries the μ_e bound and PD-64. No gate was added or renumbered,
  so the 67-gate totals and the §48.14 staging are unchanged.
- **§48 header:** "63 planted defects" becomes 66.
- **§53.1:** OPEN-ID-02†, OPEN-ID-05† and OPEN-WEDGE-03† updated.
- **§29.6:** new row for FCHEM-DUR-NO-DARK-CONTROL.
- **App. A:** entries edited, no terms added. The edited entries are Compression set, Crosslink density, Dahlquist
  criterion, ExposureHistory, Functionality, Gel point, Gibson–Ashby scaling, PCM, Plateau modulus and TTS.

### Checks run

- Every markdown table checked for cell-count consistency: no mismatches.
- Stale strings grepped:
  - These are now gone: "weight-average" as a standalone definition, "PE-DIOL", "PE-TRIOL", "ISO 7214/8067".
  - "300–600 s" remains only inside sentences that mark it superseded.
- Edited prose and code lines kept within about 118–120 characters.

## Follow-ups for Part IX (milestones and beads; owned by the Part IX drafter)

### Beads to update

- **BD-116 (WP-12):**
  - "Exact rational gel point" becomes "exact radicand p_c² with an fs-ivl enclosure of the root".
  - Macosko–Miller outputs w_sol, ν_e **and μ_e**, with 0 ≤ μ_e ≤ (2/3)ν_e.
  - The "G = νRT affine/phantom bracket" becomes the three-member bracket: affine; phantom (ν_e − μ_e)RT;
    trapped-entanglement.
  - "G-VV-CG0-11 fails PD-20" becomes "fails PD-20, PD-64 and PD-65".
  - Group-fraction f_w; PU-CONV-1 constants only.
- **BD-145 (WP-13):** "G-VV-CG3-08 fails PD-08" gains "and PD-66 (interior value 0.0116 at ρ*/ρ_s = 0.05, φ = 0.8)".
- **BD-088 (WP-18) and the M1 Artifacts row:**
  - The M1 card list gains PROT-CS-04, as J-A-04's card. PROT-CS-01/02 remain as foils.
  - The G-GYM-01 list "(GF-01, GF-02a, GF-02b, GF-03 on C1)" gains GF-11.
- **BD-089:** `-TTS-INVALID` also fires with the reason `first-order-in-window` on a planted PCM-band set.
- **BD-165 (WP-36):**
  - a planted first-order-in-window refusal;
  - the `vertical_shift` axis, declared and recorded;
  - the single-temperature Prony card path (`FCHEM-PROT-OUT-OF-BOX` off its temperature).
- **BD-130 (J0-touch worker stages):** sustained absorption is reported per flux, with the time at which the surface
  would need to exceed the skin-analog temperature (GF-11; OPEN-WEDGE-03 default).
- **BD-152 (`isothermal_hold`, `mass_tracking`):**
  - PROT-AGE-01…07, including `Irradiance` segments (AGE-06) and the cleaner-wipe Expose stage (AGE-07);
  - PROT-DSC-02's isothermal hold at T_return.
- **BD-169 (J-A-02 recharge):** `crystallization_induction_time` at T_return is part of the supercooling evidence.
- **BD-066 (J-B-02 refusal journey):** the measurement plan now also cites PROT-AGE-06 (with its dark control),
  PROT-SURF-01 and PROT-AGE-07.
- **BD-146 (`fchem-durability` schema):** CoatingState gains:
  - the measured-only `surface` slot (`Unknown`, never zero);
  - scission tagged by source;
  - oxidizable-ether concentrations;
  - cleaner and substrate-side migrant sources.
  The "three state variables" acceptance stays true: the surface is not a modelled variable.
- **BD-147:** G-DUR-04 machinery also refuses 59 enrolled units with one failure (n ≥ 93/124/153 for 1/2/3
  failures), alongside "58 units refused".
- **Film-migration bead (WP-13 / §16.4):** a migrant without a declared source face refuses; the substrate-face
  (x = 0) reservoir is supported.

### New bead candidates

- PROT-CS-04 card (M1, physical part, GF-03 × ε on the original-thickness basis).
- PROT-AGE-06, PROT-AGE-07, PROT-SURF-01 and PROT-DSC-04 cards (M2, measured ingest only; virtual runs refuse).
- The GF-11 fixture (M1, under G-GYM-01 and CG2-02).
- FCHEM-DUR-NO-DARK-CONTROL fires on a planted light-only plan.
- §30.5 key-registry rows (all marked † in the plan):
  - `compression_set_astm_d3574_d`
  - `recovery_time_to_fraction`
  - `crystallization_induction_time`
  - `oxidation_induction_time`
  - the four surface keys

### Work-package gate lists

- **WP-12:** no gate change. CG0-11 gains planted defects PD-64 and PD-65.
- **WP-13:** no gate change. CG3-08 gains PD-66.
- **WP-32 (J-A-04 compression-set journey):** keyed to `compression_set_iso1856` (or `_astm_d3574_d`, declared before
  any data) via PROT-CS-04.
- **M1 acceptance (G-GYM-01):** now covers GF-11. The gate list itself is unchanged.
