# R6X integration log: K-SCI2

Integrator K-SCI2, R6X wave 2 (2026-11-28). Items: S03, S04, S05, S10, S11, S12, S14, S17, S18, S19, S20, X03, X04.
A predecessor K-SCI2 stopped at its usage limit without a log. This integrator reconstructed its work from
`git diff` of `planning/reviews/snapshots/PLAN_R6.md` against the live plan (§16.8, §16.9, §20.4, §20A, §38.3,
§39.2–§39.3, App. E, CG0-80, G-RUNG-60/62 and the beads they cite) and from the plan's `(R6X review, …)` citations.
Every predecessor edit was treated as unverified: each was recomputed, then kept, corrected or completed (§2).

Each item was read in full in `R6X_deep_review_external.md`, and in `R6X_summary_external.md` §2.5, §2.6, §2.8, §7C
and §7D where it appears. The cross-integrator notes addressed to K-SCI2 in the five other logs were read and built on
(§6). Plan edits used targeted Edit-tool replacements only, each region re-read before its edit. No file was deleted.

Scripts (kept, scratchpad `ksci2/`): `s03_gf74.py`, `s03_energy.py`, `s05_s17_s20.py`, `s11_gf76.py`, `s12_gf77.py`,
`s18_regime.py`, `s18_boundary.py`, `x03_toy.py`, `x04_mean.py`. All run under `python3 -I`.

## 1. Items

| Item | Priority | Type | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|---|
| S03 | P0 | Definite error (false universal monotonicity) | Applied with correction | §16.9 energy bullet, GF-74 DERIVATION, G-RUNG-62 row, Gates bullet (rewrapped); §50.2 G-RUNG-62†; §56.6 M3–M4 debond row | GF-74, PD-420 | Predecessor text verified. Its "closes to 10⁻¹⁴" was wrong: with dissipation integrated as its own state, closure is 10⁻¹². Corrected; the gate's 10⁻⁶ tolerance is unaffected. |
| S04 | P0 | Definite nonidentifiability | Applied | §16.8 capsule-state bullet (adds the §27.4 decision-invariance clause), GF-75 DERIVATION, G-RUNG-61 capsule-state arms, INV-RUNG-490; NS-40 and Part I (~line 941); §12 ASCII diagram, SRP outputs row; §20 "Conditional: capsule damage" row; §20A.2 Capsules row; §20A.4 `as_made_intact_fraction` note and new `as_made_retained_core` row; §20A J-A/J-B paragraph; §29.6 PROT row; §30.5 two keys; §38.3 capsule-damage row; §38.4 "Capsule integrity under compression" row (residue); §38.7 code row; J-A-03 stage row; BD-303, BD-305, BD-400; App. K FCHEM-PROT-CAPSULE-INTEGRITY | INV-RUNG-490, GF-75, PD-421 | Four separate states. The DSC ratio is `recoverable_latent_fraction`. Integrity comes only from an orthogonal observation (`capsule_intact_fraction`); without one it is an `IdentifiedSet` (§26.6). |
| S05 | P1 | Ambiguous metamorphic test | Applied | §16.8 Nucleation bullet, hazard DERIVATION; G-RUNG-61 hazard arms; BD-400 metamorphic test; App. E population-form cross-reference | PD-422 | R6's BD-400 wording "scaling every hazard by c equals scaling time by 1/c" had the wrong direction; it is replaced with F_c(t) = F_1(ct), quantiles ÷ c and S_c = S^c. §9.7 `CrossingForecast` is not cited because nothing here forecasts a crossing time (K-STAT note). |
| S10 | P1 | Definite contradiction | Applied | §39.2 mass-closure bullet, `CoatingState.water: WaterView`, Binding/Reaction/PersistentDamage comments, post-code balance text, new DESIGN paragraph; §9.8 INV-DUR-50 (rewritten), G-DUR-50 arm (d), INV-DUR-61 (scoped); §12.3 inventory row; §16.4 `MobileSpecies` comment; §16.6 G-RUNG-52 scope; BD-353 (scoped), BD-354; ADR-051; App. E.13 closing clause; App. K INV-DUR-50, INV-DUR-61, ADR-051 | PD-423 | Stoichiometric ledger nᵢ(t) − nᵢ(0) = Σᵣ νᵢᵣξᵣ + net transferᵢ, with one water inventory and water as a view. Per-species conservation only holds with no booked reaction. |
| S11 | P0/P1 | Structural (lumpability) | Applied | §20A.1 `UniformTSpatialSpecies`; §20A.2 DESIGN, GF-76, Cure and Solvent rows; §20A.4 `source_inventory` profiles; §20A.5 kinematic-form sentence; §20A.7 INV-RUNG-491, G-RUNG-491; §20A cost-table SRP row (residue); BD-302; §50.2 G-RUNG-491†; §56.6 M3 1-D row; glossary ProcessModel (SRP) | INV-RUNG-491, G-RUNG-491, GF-76 | Each reduction is admitted on its own balance (Bi_T, Bi_m, Damköhler). The M2 refusal arm sits in BD-302 because the item is P0 and corrects the M2 SRP foundation. The profiled path is M3. |
| S12 | P1 | Structural (energy balance) | Applied | §20A.2 DESIGN (derived first law), GF-77, Energy row; §20A.6 G-RUNG-41 open-system arms; §20A.7 G-RUNG-41 row; BD-302; §50.2 G-RUNG-41†; glossary | GF-77, PD-424, PD-425 | C dT/dt = −V·Σ Δ_rH·r + Q̇ + V·dp/dt + Ẇ_mix − Σ ṅ_out,i(h̄_out − h̄ᵢ). Dropped terms are bounded or refuse `FCHEM-RUNG-PROCESS-LEDGER`, and results are invariant under a reference shift. |
| S14 | P1 | Structural gap (evolving passivity) | Applied with correction | §20.4 evolving-state bullet, G-RUNG-60 evolving-state arms (wetting numbers added); §20.1 dual-network row; §48.3 CG0-80 arm (iii) with PD-426; §50.2 G-RUNG-60†; §56.6 M3 multiphase row | PD-426 | The predecessor cited "CG0-80 (iii)", but the arm did not exist. It is added, so X01's §28A.1 rule (K-SCI1 note 6) now has a referent. |
| S17 | P1/P2 | Enhancement with a validity correction | Applied | §16.8 thermal-coupling bullet (rewrapped; enhancement record added), recalescence DERIVATION, G-RUNG-61 thermal-coupling arms; KILL-RUNG-61 (§16.9, §51.1, App. K) extended; §16 module row (h); UA-62; App. E `PcmComposite` validity; BD-400; §56.6 capsule row | PD-427 | DESIGN: declared driving temperature and a coupled core/shell/matrix provider. HYPOTHESIS (TARGET); entry, acceptance and kill gates; first demonstration. The M2 part is a fail-closed refusal on BD-400 (which feeds BD-169, J-A-02). The coupled provider is M3, off the M0–M2 critical path. |
| S18 | P1/P2 | Enhancement | Applied with correction | §39.3 new DESIGN paragraph with DERIVATION, HYPOTHESIS, first demonstration and gates; regime boundary made decidable (η ≥ 0.9 fixture); §9.8 G-DUR-493, KILL-DUR-493; §2 BET-493; §50.2, §51.1, §51.2; §54.9 module row; §56.6 M3–M5 row; App. K | BET-493, G-DUR-493, KILL-DUR-493, PD-428 | "Where φ is not small against 1" could not decide a refusal; it is replaced with a declared effectiveness-factor tolerance. The buffered-acid arm is made concrete (10 mM total, 2 mM free, fivefold). |
| S19 | P1/P2 | Enhancement | Applied | §16.9 wet-contact bullet (entry, phase and first demonstration added), G-RUNG-492, KILL-RUNG-492; PROT-TACK-60 rows in §23.3 and §39.7 (wet panel added; it was cited but undeclared); §2 BET-491; §50.2, §51.1, §51.2; §54.9 module row; §56.6 M4–M5 row; App. K | BET-491, G-RUNG-492, KILL-RUNG-492, PD-429 | DESIGN: `fchem-rung-meso::debond::wet`. Off the M0–M2 critical path. |
| S20 | P2 | Enhancement with an identifiability correction | Applied | §16.8 phase-state and identifiability bullets (enhancement record added), DERIVATION, G-RUNG-61 identifiability arms; KILL-RUNG-61 extended; PROT-DSC-60 rows in §23 and §38.6; BD-400; §56.6 capsule row | none | Cites §26.6 (`IdentifiedSet`, `CompatibleExplanationDistribution`) and §27.4 `ObservabilityReport`. M2 arms are refusals only; the joint fit is M3. |
| X03 | — (extension) | Enhancement | Applied | §28A.1 new DESIGN paragraph and A05 row; §2 BET-494; §50.2 G-GYM-494†; §51.1 KILL-GYM-494†; §51.2; §56.6 M4–M5 row; App. K | BET-494, G-GYM-494, KILL-GYM-494 | Model-revision workbench inside A05's tranche. Amendments that the data cannot separate stay a `CompatibleHypothesisSet` (§27.4; ED-19) in an `IdentifiedResult` (§26.6). Off the M0–M2 critical path. |
| X04 | — (extension) | Enhancement | Applied | §20A.5 new DESIGN paragraph; §20A.7 G-RUNG-495, KILL-RUNG-495; §28A.1 A03 row; §2 BET-495; §50.2, §51.1, §51.2; §56.6 M4–M5 row; App. K | BET-495, G-RUNG-495, KILL-RUNG-495 | Transfer through fields and regimes, plus observation-informed control as KILL-GYM-05's annex benchmark, with no-update robust control as a second baseline. Off the M0–M2 critical path. |

**Lead's register list.** These IDs were cited without register or App. K rows. The citing edits were verified
correct, and each was completed rather than removed:
- BET-491;
- G-RUNG-491, G-RUNG-492;
- GF-74, GF-75, GF-76;
- INV-RUNG-490, INV-RUNG-491;
- KILL-RUNG-492;
- PD-420, PD-421, PD-422, PD-426, PD-427, PD-429.

The same pass registered this integrator's own new IDs:
- BET-493, BET-494, BET-495;
- G-DUR-493, G-GYM-494, G-RUNG-495;
- KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495;
- GF-77;
- PD-423, PD-424, PD-425, PD-428.

The rows were added in §2, §50.2, §51.1 and §51.2, the defining tables, and App. K.

**Unused blocks:**
- G 490, 496–509;
- KILL 490, 491, 496–509;
- INV 492–509;
- BET 490, 492, 496–509;
- OPEN 490–509;
- BD 655–659;
- ADR 143–145;
- UA 105–108.

PD 420–429 and GF 74–77 are fully used.

## 2. Verification evidence (computed, python3)

**Predecessor edits checked.**
- **Verified and kept:**
  - S03's text and GF-74's work and force values;
  - S04's GF-75;
  - S05's identities;
  - S10's §12.3 and §16.4 rows;
  - S11's `UniformTSpatialSpecies` and GF-76;
  - S14's §20.4 bullet and arms;
  - S17's and S20's §16.8 text and DERIVATION;
  - S19's §16.9 bullet and G-RUNG-62/492 rows.
- **Corrected or completed:**
  - GF-74 closure, 10⁻¹⁴ → 10⁻¹²;
  - CG0-80 (iii), cited but absent;
  - every register and App. K row;
  - the §20A balance table (left unedited);
  - G-RUNG-60's wetting arm (no numbers);
  - the PROT-TACK-60 wet panel (undeclared);
  - S17, S19 and S20 enhancement records (incomplete);
  - S04 residue in BD-303, BD-305, §20A, §38.3, §38.4, §38.7, NS-40 and Part I;
  - S10 residue in INV-DUR-50/61, BD-353/354, G-RUNG-52, ADR-051 and App. E.13.

**S03 / GF-74** (`s03_gf74.py`, `s03_energy.py`). The bulk is an SLS: k_∞ = 1, k_m = 0.5, τ_b = 1. It is in series
with a bond k_b = 1 in parallel with a Maxwell arm (k_a = 1, τ_a = 100), and separation occurs at k_b·x₂ = 1. Integration
is RK4 at du = 10⁻⁴ with bisection event location.

| v | W | F_peak | D (integrated) | Stored | Closure \|W − stored − D\|/W |
|---|---|---|---|---|---|
| 0.01 | 1.739533 | 1.398937 | 0.185170 | 1.554363 | 5.3e-13 |
| 0.3 | 2.866357 | 1.952992 | 0.183098 | 2.683259 | 9.7e-13 |
| 10 | 2.398524 | 1.998801 | 0.064150 | 2.334374 | 6.6e-13 |

- Analytic limits: W = 1.000 as v → 0 and 2.333 as v → ∞.
- Best monotone (nondecreasing) provider: its absolute miss is at least 0.233916, which is 8.16% of the maximum. Its
  min-max relative miss is 8.89%, so "at least 8.2%" holds.

**S04 / GF-75** (arithmetic). DSC ratio 0.60 in three worlds:

| World | Shells | Retained core | Crystallized | Intact fraction |
|---|---|---|---|---|
| (i) | all intact | 100% | 60% | 1.0 |
| (ii) | all ruptured | 60% | 100% of retained | 0.0 |
| (iii) | all ruptured | 100% | 60% | 0.0 |

- Reading integrity from the ratio gives 0.60 in every world, so it errs by 0.40 in (i) and 0.60 in (ii) and (iii).
- (i) and (iii) also match in retained core and crystallized fraction, so only an orthogonal observation separates
  them.

**S05** (`s05_s17_s20.py`; λ = 1/60 s⁻¹, c = 2).
- F_cλ(60) = 0.864665 = F_λ(120); F_λ(30) = 0.393469.
- Medians: 41.589 s and 20.794 s (÷2).
- Varying history λ(s) = (1/120)(1 + s/60): S_c(60) = 0.223130 = S(60)², against S(120) = 0.135335.
- Finite growth (g = 30 s, linear), from closed form and quadrature alike: X_cλ(60) = 0.767456, against
  X_λ(120) = 0.824410.

**S10 / G-DUR-50 (d).** Hydrolysis from 1.0 mmol ester bonds and 0.5 mmol water at extent 0.2 mmol:
- Amounts: ester 0.8, water 0.3, acid 0.2, alcohol 0.2.
- Elements close: per extent, the products gain exactly the H₂O consumed.
- PD-423 leaves water at 0.5 mmol, which leaves the H inventory off by 0.4 mmol and the O inventory off by 0.2 mmol.
- An unbooked 0.05 mmol acid loss refuses.

**S11 / GF-76** (`s11_gf76.py`; series with 200 roots of β·tan β = Bi_m, and a finite-difference cross-check, N = 400).
The lumped model is set at 10% residual.

| Bi_m | Mean residual solvent | Substrate/mean | Lumped relative error |
|---|---|---|---|
| 0.01 | 0.1008 | 1.002 | 0.77% |
| 0.1 | 0.1077 | 1.016 | — |
| 1 | 0.1794 | 1.135 | — |
| 10 | 0.5476 | 1.430 | — |

- Extra error points: 0.38% at Bi_m = 0.005, 1.54% at 0.02 and 3.85% at 0.05. The 1% threshold sits at about 0.013,
  so the plan's "Bi_m ≤ 0.01" is conservative.
- Bi_m = 10, finite difference: mean 0.5476, substrate 0.783, surface 0.114.
- Cure with an exp(−5c) solvent-retarded rate at τ = 0.5: surface 0.933, substrate 0.156, lumped 0.942.
- 60 µm film: L²/D = 3600 s (D = 10⁻¹²) or 100 h (D = 10⁻¹⁴), against L²/α = 0.036 s.
- The planted thermal-Bi-only provider misses by 0.5476 − 0.1000 = 0.4476.

**S12 / GF-77** (`s12_gf77.py`; γ = 1.4, T₀ = 300 K).
- (a) Venting to half the mass gives 227.3575 K. The no-flux form gives 300 K (72.64 K off). Keeping the variable-mass
  term without the outflow gives 600.000 K, and 648.109 K after a +1 kJ/mol reference shift.
- (b) Closed adiabatic expansion V₀ → 2V₀ gives 227.3575 K. Adding p dV again gives 172.3048 K.
- (c) Evaporating 1% at L/c_p = 400 K gives −4.0201 K; 0.01% gives −0.0400 K.
- (d) A → 2B at Δ_rH = −5 kJ/mol: 385.909 K at fixed p and 480.272 K at fixed V. Pairing Δ_rH with C_v gives
  420.272 K, which is 60.000 K off (Δn·R·T₀/C_v = 60.0).
- (e) Shifting B alone by +1 kJ/mol gives 351.545 K.

**S14** (arithmetic for Ψ = ½E(z)ε²).
- Modulated spring: 0.5 work in, plus 0.5 booked when E is doubled at ε = 1, gives 1.0 work out. PD-426 leaves 0.5
  unbooked.
- Wetting at ε = 1 (E: 1 → 0.5): stored energy goes 0.5 → 0.25 and −0.25 is booked; the card swap leaves 0.25
  unaccounted.
- Second network formed at ε = 0.2 (G₁ = G₂ = 1): residual strain 0.1000, stored energy 0.0100.
- Closed cycle: 0.5 extracted per cycle against 0.5 booked.

**S17** (`s05_s17_s20.py`; mean-field RK4).
- X(60 s) = 0.6321, 0.5713 and 0.3199 at ΔT_ad = 0, 0.5 and 5 K (θ = 1 K); the ratio is 1.976.
- Core times: R²/α = 2.5×10⁻⁴ s. ρc_pR/(3h) = 2.6×10⁻⁴ s at h = 10⁴ and 0.026 s at h = 10².

**S18** (`s18_regime.py`, `s18_boundary.py`; E_k = 90 kJ/mol, E_D = 35 kJ/mol, φ(23 °C) = 0.5).

| T (°C) | φ | η | Substrate/surface |
|---|---|---|---|
| 23 | 0.500 | 0.924 | 0.887 |
| 60 | 1.728 | 0.543 | 0.344 |
| 70 | 2.308 | 0.425 | 0.197 |
| 80 | 3.033 | 0.328 | 0.096 |

- A homogeneous fit to the 70 and 80 °C bulk rates gives E_app = 64.0 kJ/mol and overstates the 23 °C rate 1.95-fold.
- Halving the thickness at 80 °C raises η from 0.328 to 0.599 (0.844 at a quarter).
- The η = 0.9 boundary is at φ = 0.5838, so 23 °C lies inside and 60–80 °C outside.
- Buffered acid: 10 mM total with 2 mM free means a total-acid law overstates the rate fivefold.

**S19** (`x03_toy.py`). Doubling the radius multiplies the Stefan pull-off (∝ R⁴v/h³) by 16 and doubling the rate
multiplies it by 2. For a dry Kendall punch (∝ R^{3/2}) the factors are 2.828 and 1.

**S20** (`s05_s17_s20.py`).
- Nucleation-limited and growth-limited populations give the same bulk curve: 0.153518 at 10 s and 0.632121 at 60 s.
- At 10 s, 15.35% of capsules are fully crystallized in the first and none in the second.
- Volume–area design for 5 and 1 µm: column-scaled determinant 0.032, rank 2.
- Adding a size-dependent nucleant column keeps the rank at 2, so three unknowns are unidentified.

**X03** (`x03_toy.py`). The deficit 0.3(1 − e^(−t/τ)) is 0.285064 at 3τ for all three candidates. After a rest of τ:
sorption 0.104869, scission and residue 0.285064. A wipe removes only the residue.

**X04** (`x04_mean.py`). GF-76's Bi_m = 10 cure profile has mean 0.388, substrate 0.156 and surface 0.933. A
uniform-at-mean model misses the substrate by 0.232 and the surface by 0.545, and 71.1% of the thickness lies below
X = 0.5.

**Citations.** No code was cited (the repository is plan-only). The predecessor's literature citations keep their [U]
label and were not re-fetched:
- Müser and Persson 2022, arXiv 2108.02031;
- Xie et al. 2008, DOI 10.1021/jp712160k;
- Stefan's law.

## 3. Decidability statements

Each statement gives (i) the defect and its failing outcome, (ii) the honest input and its passing outcome, and (iii)
the decision rule.

1. **G-RUNG-62, S03 arm (GF-74, PD-420).**
   - (i) A provider imposing nondecreasing W(v) misses W(0.3) or W(10) by at least 8.89% relative.
   - (ii) The honest provider reproduces 1.739533, 2.866357 and 2.398524 (and the peak forces) within 2%, and closes
     energy to 10⁻⁶ with D ≥ 0 at every step.
   - (iii) Pass when every sealed rate is within 2% relative and the energy closes within 10⁻⁶. A monotone-rate
     assertion is checked only on the Gent–Schultz monotone-φ fixture.
2. **G-RUNG-61, capsule-state arms (GF-75, PD-421).**
   - (i) PD-421 reads the intact fraction as 0.60 in worlds (i) and (ii), against truths of 1.0 and 0.0.
   - (ii) From DSC alone, the honest provider returns an `IdentifiedSet` containing both 1.0 and 0.0. With a planted
     orthogonal observation it returns 1.0 and 0.0.
   - (iii) Fail if any point integrity value is returned without an orthogonal observation, or if the set excludes a
     true state.
3. **INV-RUNG-490 / BD-303 refusal.**
   - (i) An integrity claim from a card, a model or the DSC ratio alone is emitted.
   - (ii) The claim refuses `FCHEM-PROT-CAPSULE-INTEGRITY`. With an admitted orthogonal observation it is emitted as
     `capsule_intact_fraction`.
   - (iii) The refusal is required whenever no orthogonal observation model is attached.
4. **G-RUNG-61, hazard arms (PD-422).**
   - (i) PD-422 gives F = 0.393469 at 60 s for hazard 2λ.
   - (ii) The honest kernel gives 0.864665, medians 41.589 s and 20.794 s, S_c(60) = 0.223130 and X_cλ(60) = 0.767456.
   - (iii) Each identity must hold to 10⁻⁶. The finite-growth and varying-history cases fail any "time scaling"
     implementation: 0.824410 and 0.135335 respectively.
5. **G-RUNG-61, thermal-coupling arms (PD-427).**
   - (i) PD-427 answers 0.6321 at ΔT_ad = 5 K, θ = 1 K.
   - (ii) The honest M2 provider refuses `FCHEM-RUNG-OUT-OF-DOMAIN` there and reproduces the low-loading isothermal
     fixture. The M3 coupled provider gives 0.3199 to 10⁻³.
   - (iii) At M2: refuse whenever ΔT_ad·|∂ln λ/∂T| or the heat-removal-to-induction time ratio exceeds the declared
     tolerance. At M3: a ±10⁻³ match.
6. **G-RUNG-61, identifiability arms (S20).**
   - (i) A provider that labels the nucleation-limited and growth-limited pair from the bulk curve (identical,
     0.153518 and 0.632121) picks one.
   - (ii) The honest provider returns one `IdentifiedSet` and separates the pair only with single-capsule induction
     data (15.35% against 0 at 10 s).
   - (iii) A J_v/J_s split is reported only when the design's rank equals the number of unknowns. It is rank 2 for 5
     and 1 µm with one nucleant state; with a size-dependent nucleant it is rank 2 against 3 unknowns, so the split is
     unidentified.
   - Two phase paths with one DSC trace likewise stay a set until the structural assay is attached.
7. **G-DUR-50 arm (d) (PD-423).**
   - (i) PD-423 leaves water at 0.5 mmol, so the H and O inventories are off by 0.4 and 0.2 mmol.
   - (ii) The honest case gives 0.8/0.3/0.2/0.2 mmol, with every stoichiometric balance closing to 10⁻¹² relative.
   - (iii) Element inventories must close exactly (i128) and each species balance within 10⁻¹² relative. An amount
     change with no booked extent or transfer (0.05 mmol acid) refuses `FCHEM-DUR-TRANSITION-UNDECLARED`.
8. **BD-353 / BD-354 property tests and G-RUNG-52 scope.**
   - (i) Applying per-species conservation to a reacting inventory flags a correct hydrolysis as a failure (ester
     −0.2 mmol).
   - (ii) With no booked reaction on a fixed domain, per-species amounts close to 10⁻¹² for random inventories.
     With reactions, BD-354's test closes the stoichiometric balance instead.
   - (iii) The applicable test is selected by whether any reaction extent is booked, and by the declared kinematic
     form (fixed domain only inside its swelling bound).
9. **G-RUNG-491 (GF-76; INV-RUNG-491).**
   - (i) The planted provider admits the species reduction from Bi_T alone and reports 0.1000 against 0.5476, a miss
     of 0.448.
   - (ii) The honest provider reproduces GF-76 to 10⁻³. It keeps T admitted, and refuses lumped solvent and conversion
     at Bi_m = 10 with `FCHEM-RUNG-PROCESS-SPATIAL` naming Bi_m.
   - (iii) Lumped species are admitted only at Bi_m ≤ 0.01 (1% on residual; 0.77% at 0.01). Bi_m = 10 lies on the
     refusing side and Bi_m = 0.01 on the admitting side. The lumped error must fall below 1% as Bi_m → 0.
10. **G-RUNG-41 open-system arms (GF-77; PD-424, PD-425).**
    - (i) Dropping the flux term gives 300 K against 227.357 K. Keeping the variable mass without the outflow gives
      600.0 K, or 648.1 K after a reference shift. PD-425 (p dV again) gives 172.305 K. Omitting the latent outflow
      gives 0 against −4.020 K. Pairing Δ_rH with C_v gives 420.272 K against 480.272 K.
    - (ii) The honest balance gives 227.357 K, 227.357 K, −4.020 K, and 385.909 / 480.272 K. An element-consistent
      reference shift leaves every trajectory unchanged.
    - (iii) Each arm must match to 10⁻³ K. A dropped term is admitted only when its bound falls below the declared
      significance threshold (the 0.01% evaporation term is −0.040 K); above the threshold it refuses
      `FCHEM-RUNG-PROCESS-LEDGER`. Shifting a single species' reference (351.545 K) must be detected as a changed
      Δ_rH.
11. **CG0-80 (iii) (PD-426).**
    - (i) PD-426 passes (i) and (ii) at each frozen state but leaves 0.5 unbooked on the modulated-spring cycle.
    - (ii) The honest ledger closes: 0.5 + 0.5 = 1.0.
    - (iii) For any history with a state change under load: |work in + booked state-change energy − Δstored − D| ≤
      the declared tolerance, with D ≥ 0. A frozen-state provider must declare that no state changes under load.
12. **G-RUNG-60 evolving-state arms.**
    - (i) A card swap leaves 0.5 (modulated spring) or 0.25 (wetting) unaccounted. A scalar-ν_e provider gives
      residual strain 0 and stored energy 0 against 0.1000 and 0.0100.
    - (ii) The honest provider closes each ledger and reproduces 0.1000 and 0.0100.
    - (iii) Closure within the CG0-80 tolerance, values to 10⁻³, and a closed cycle extracts no more than its booked
      input.
13. **G-DUR-493 (PD-428).**
    - (i) PD-428 matches the 70 and 80 °C bulk averages but predicts a substrate-to-surface ratio of 1 against 0.096,
      η = 0.328 against 0.599 on halving the thickness, and a 23 °C rate 1.95× too high. The total-acid law overstates
      the buffered rate 5×.
    - (ii) The honest provider reproduces φ, η and the depth ratios to 10⁻³, uses the free-acid law, and refuses the
      80 → 23 °C `AccelerationMapping`.
    - (iii) The regime boundary is declared on the card (fixture: η ≥ 0.9, φ ≤ 0.584). A mapping whose endpoints lie on
      opposite sides refuses `FCHEM-DUR-MECHANISM-CHANGE`; a 70 → 80 °C mapping (both outside) is the negative
      control. The measured arm is decided by sealed tolerances against the homogeneous fit as `UtilityComparison`.
14. **G-RUNG-492 (PD-429).**
    - (i) PD-429 scales pull-off ×2.828 for radius doubling and ×1 for rate doubling.
    - (ii) The honest branch gives ×16 and ×2 on the viscous-dominated Stefan reference and reproduces pull-off and
      work within the fixture tolerance.
    - (iii) The scaling ratios must match within the fixture tolerance, the drained and undrained limits must hold,
      and the mode labels must match the fixture. The measured arm uses sealed tolerances against the dry lane and the
      tack-by-modulus null.
15. **G-GYM-494.**
    - (i) A planted non-conserving or dimensionally inconsistent proposal is scored. A planted fit-based selector picks
      one of sorption, scission and residue on the continuous-exposure curve (0.285064 for all three).
    - (ii) The honest workbench rejects the proposal with the obligation named and keeps the three as one
      `CompatibleHypothesisSet`. It chooses rest-then-wipe or a depth profile before the outcome is seen: after a rest
      of τ, sorption gives 0.104869 against 0.285064 for the others, and a wipe removes only the residue.
    - (iii) Recovery beats the catch-all by the sealed margin in at least the sealed fraction of omitted-mechanism
      worlds, and the false-discovery rate stays within the sealed bound in worlds whose truth is in the bank. All
      margins and bounds are sealed before the hidden worlds are generated.
16. **G-RUNG-495.**
    - (i) A mean-fitted uniform transfer model on GF-76's Bi_m = 10 film misses the substrate by 0.232 and the surface
      by 0.545. An out-of-regime target answered without refusal also fails. An adapted process reported as an
      accepted material fails.
    - (ii) The honest field-based model predicts the profile, flags the regime crossing, and refuses
      `FCHEM-RUNG-OUT-OF-DOMAIN` outside the admitted regimes.
    - (iii) The control arm passes only on a powered edge over both open-loop optimization and no-update robust
      control, at equal sensing, compute and material budget.
17. **Kills:**
    - KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494 and KILL-RUNG-495 at month 30 (M5 exit);
    - the KILL-RUNG-61 extension at month 24.

    Each is dated and fires on its gate's failed record or, if no record exists, on silence (E036,
    `UNMEASURED-KILLED`). The fallback is named in each row. None loosens an existing refusal.

## 4. Residue greps (whole plan)

| Item | Pattern(s) | Found | Action |
|---|---|---|---|
| S03 | `rate monoton`, `monotone in separation`, `monotone in rate`, `dissipation ≥ 0 at every rate` | none left | — |
| S04 | `as-made intact fraction`, `intact fraction per population`, `decides capsule integrity`, `prior for excised-foam DSC`, `DSC.*integrity`, `integrity.*DSC` | §38.4 row "DSC before and after mechanical cycling" | Fixed (orthogonal observation; DSC decides only recoverable latent heat). The other hits are correct new text. |
| S04 | `capsule integrity` in Part 0 (line ~463) and GOAL-40 | used as an SRP achieved-state output, not as DSC-decided | No change: SRP predicts it as a prior, measured through the orthogonal observation |
| S05 | `scaling every hazard`, `time by 1/c` | none left | — |
| S10 | `every species is conserved`, `sum to the initial`, `per-species mass closes`, `conserve every tracked mass`, `mass closes`/`mass closure` | App. E.13 "per-species mass closes across reservoirs" (K-SCI1 note 4); App. K INV-DUR-50 and INV-DUR-61 summaries | Fixed. GF-52 "per-species mass closure" is a no-reaction fixture, so it is correct. Assay "mass closure" hits are ED-23's and out of scope. |
| S11 | `0-D film`, `lumped film`, `lumped residual`, `well-mixed film` | §20A cost table SRP row; glossary ProcessModel (SRP) | Fixed (per-balance admission cited) |
| S12 | `C dT/dt`, `energy balance` | GF-41 (an adiabatic bound, still valid); glossary | Glossary fixed; GF-41 unchanged |
| S14 | `card swap`, `state-change energy` | only new text | CG0-80 (iii) added (it was missing) |
| S17 | `independent stochastic`, `independent nucleation` | none | — |
| S19 | `wet panel`, `wet contact`, `liquid bridge`, `oil.*tack` | BET-10 and §7 rows (unchanged; a G′ ordering bet); PROT-TACK-60 rows lacked the wet panel | Wet panel added in §23.3 and §39.7 |
| S20 | `where DSC resolves`, `only where DSC`, `measured phase states` | none left | — |
| §53 and §54, App. J | `capsule integrity`, `monoton.*rate`, `every species`, `lumped film`, `scaling time` | none | — |
| Glossary | `capsule`, `debond`, `tack`, `regime`, `ProcessModel` | Microencapsulation (unchanged, correct); SRP entry | SRP entry fixed |

## 5. Counts affected (not edited; for the consolidator)

| Item | Change |
|---|---|
| §2 bets | +4 (BET-491, BET-493, BET-494, BET-495); §51.2 map +4 entries |
| §50.2 gates | +5 (G-RUNG-491, G-RUNG-492, G-DUR-493, G-GYM-494, G-RUNG-495), so the §50.0 total is +5 |
| §51.1 kills | +4 (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495) |
| INV | +2 (INV-RUNG-490, INV-RUNG-491) |
| GF | +4 (GF-74 to GF-77) |
| PD | +10 (PD-420 to PD-429) |
| App. K headings | BET +4, INV +2, G +5, KILL +4, GF +4 (from 28), PD +10 (from 134) |
| §30.5 keys | +2 (`recoverable_latent_fraction`, `capsule_intact_fraction`) |
| §20A.4 rows | +1 (`as_made_retained_core`) |
| §54.9 module rows | +2 |
| §56.6 rows | +4 |
| CG0-80 arms | 2 → 3 |
| Unchanged | FCHEM codes, BD, ADR, UA, OPEN, the §56 bead count, DAG edges |

## 6. Cross-integrator notes

1. **K-SCI1, note 6 (X01).** CG0-80 now has arm (iii) and G-RUNG-60 has its evolving-state arms, so §28A.1's "the
   evolving-state rule of CG0-80 and G-RUNG-60" has a referent. Those edits carry the S14 citation; X01's text was not
   touched.
2. **K-SCI1, notes 3–4.**
   - G-RUNG-52 is scoped to no booked reaction and a fixed domain inside its swelling bound.
   - BD-353's property test is scoped the same way.
   - In App. E.13, K-SCI1's section, only the closing clause was edited: "per-species mass closes across reservoirs"
     now reads as §39.2's stoichiometric amount balance (S10). K-SCI1's kinematics sentence is unchanged.
3. **K-SCI1, note 5.**
   - The `UniformTSpatialSpecies` 1-D film declares its §16.4 kinematic form, or a fixed-domain bound refusing
     `FCHEM-RUNG-TRANSPORT-KINEMATICS` (§20A.5).
   - GF-76 is a fixed-domain fixture (thickness change neglected) and is valid only inside that bound.
4. **K-STAT (Reconciliation Rules 5 and 10).**
   - S04 and S20 cite §26.6 (`IdentifiedSet`, `CompatibleExplanationDistribution`) and §27.4 (decision invariance,
     `ObservabilityReport`); no new set-valued type was introduced.
   - S17 emits no set-valued output, so it cites only the refusal path.
   - X03 cites `CompatibleHypothesisSet` (§27.4; ED-19) inside `IdentifiedResult` (§26.6).
   - S05 does not cite §9.7 `CrossingForecast`, because §16.8 forecasts no threshold crossing.
5. **K-DATA (log §6 item 4).** The in-flight K-SCI2 IDs it listed as undefined now have register and App. K rows.
   `check_plan_ids.py` reports only the 21 known provenance undefineds.
6. **K-ENG / annex.** X04's control arm is framed as KILL-GYM-05's annex benchmark (`annex/fchem-gymnasium`), with
   no-update robust control added as a second baseline, in the §20A.5 text. The KILL-GYM-05 row itself was not edited.
7. **K-GOV.** No K-GOV text was edited. The new kills use E036 and ADR-063 shelving as written.
8. **Consolidator.** Recount the headings in §5. KILL-RUNG-61 (§16.9, §51.1 and App. K) now also decides the S17 and
   S20 extensions; its date is unchanged.

## 7. Checks

| Command | Result |
|---|---|
| `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | `defined=1816 referenced=1743 undefined=21 dup_in_K=0`. Only the 21 known provenance undefineds remain: AN-001, BET-1/2/7, G-FC-4, GF-1, NL-1/4/8, OPEN-GYM-1, OPEN-OWN-LAB, OPEN-OWN-RIDER, UA-1 to UA-9. `beads=258 edges=673 cycles=0 topo_order_violations=0`. |
| `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | `ALL OK`, exit 0 |
| `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` | 0 missing dispositions, 0 missing citations, exit 0 |
| `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` | After this log: `items=80`, all six logs present, 0 items without an owner disposition, 0 without a plan citation, exit 0 |
| `git diff --check -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | clean |

PASS R6X K-SCI2 DONE

## Final re-verification

Done after all six integrators finished, read-only first. The edit set was taken from the transcripts rather than
from memory:
- This session: 98 successful Edit calls on the plan.
- The predecessor K-SCI2 session: 22 successful Edit calls, covering exactly the nine items it cited (S03, S04, S05,
  S10, S11, S14, S17, S19, S20), the same set as the `(R6X review, …)` citations in the pre-takeover snapshot diff.

Neither session changed the plan by any other route: no Write, MultiEdit, `sed -i` or script writes.

**Edits checked: 120. Reapplied: 0.**

Method (scratchpad `ksci2/`):
- `extract_edits.py` pulls each successful Edit call from the two transcripts.
- `verify_edits.py` and `verify_norm.py` check content. Each edit's new text is carried through every later edit whose
  replaced text lies inside it. The carried text must occur exactly once in the plan. The replaced text must be
  absent, or occur exactly once when it is part of the new text (append-style rows).
- The normalized pass collapses whitespace, so that a later rewrap does not count as a loss.
- `locate.py` maps each edit to its line and enclosing heading.

Results:
- **Raw pass:** 102 of 120 OK. The other 18 were overlapped by a later edit of this integrator (rewraps, appended
  rows, chained register rows). 14 of those still had their full new text exactly once.
- **Normalized pass:** 119 of 120 OK.
- **P13** (the predecessor's §16.9 Gates bullet): its text is present and unique. The only unmatched fragment is the
  join after "if transfer fails.", where this integrator's rewrap (M80) intentionally added "The wet branch has its
  own G-RUNG-492 and KILL-RUNG-492.". So P13 is verified, not lost.
- **Replaced text:** absent for every edit. This covers the R6 "scaling time by 1/c" metamorphic test, "rate
  monotonicity", DSC-as-integrity, "per-species mass closes", "closes to 10⁻¹⁴" and "φ not small against 1".
- **Placement:** every edit sits in its intended section.
- **No edit missing or partly overwritten** by another integrator or re-verifier.
- **Log corrections only (no plan change):** the second PROT-TACK-60 row is in §39.7, not §38.6, and the dual-network
  row is in §20.1, not §20.4.

Checks after re-verification:

| Check | Result |
|---|---|
| `check_plan_ids.py` | `defined=1816 referenced=1743 undefined=21 dup_in_K=0`; only the 21 known provenance undefineds |
| `check_beads_dag.py` | `ALL OK`, exit 0 |
| `r6x_coverage.py` | all six logs present; 0 items without a disposition or a plan citation; exit 0 |
| `r3x_coverage.py` | 0 missing dispositions and citations; exit 0 |
| `git diff --check` | clean |

PASS R6X K-SCI2 REVERIFIED
