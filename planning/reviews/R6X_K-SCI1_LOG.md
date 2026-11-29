# R6X integration log: K-SCI1

Integrator K-SCI1, R6X wave (2026-11-28). Items: S01, S02, S06, S07, S08, S09, S13, S15, S16, X01. Each was read in
full in `R6X_deep_review_external.md` (and in `R6X_summary_external.md` §2.2, §2.3, §2.7, §6, §7.A, §8 where it
appears), recomputed with python3 under `$TMPDIR/K-SCI1/`, and integrated into `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
with targeted Edit-tool replacements only, every region re-read by content before its edit. No file was deleted.

Scripts (kept): `s01_s02.py`, `fdcheck.py`, `vw.py`, `vw2.py`, `vw3.py`, `s06_s07.py`, `s08_s09_s13.py`, `ch_noflux.py`,
`s15_s16.py`, `s15b.py`, `residue.py`.

## 1. Items

| Item | Priority | Type | Disposition | Sections changed | New IDs | Note |
|---|---|---|---|---|---|---|
| S01 | P0 | Definite error | Applied | §16.7 DESIGN, INV-RUNG-51, G-RUNG-50; §16 (g) row; §50.2 G-RUNG-50†; BD-352 (§56.5); App. E.21; App. F UA-50; App. J ADR-054; App. K INV-RUNG-51 meaning | PD-410 | One constrained formulation ℒ = ψ − Π(det F − 1 − ΣvᵢCᵢ): s = ψ_F − Π·J·F⁻ᵀ, μᵢ = ψ_Cᵢ + Π·vᵢ; the substituted W of E.21 survives only as a reduced potential with its own semantics. GF-50's roots are unchanged (recomputed) |
| S02 | P0 | Definite error | Applied with correction | §12.2 `MechanicalMeasure.prestate`; §12.3 conversion table (one row split into three); §12.7 G-RUNG-53; §15.2 bracket bullet; §50.2 G-RUNG-53†; BD-350; App. E.21 tangent sentence | PD-411, GF-70 | Correction: R6's density/energy-density row was right and is kept; only stress, tangent and scalar modulus move to push-forward-plus-prestress rows. The review's tangent rule is extended with two computed fixtures it lacked: the constrained-film prestress difference G₁₃ − G₃₁ = σ₃₃ − σ₁₁ and the rotated-state slot-frame component |
| S06 | P0 | Definite error | Applied | §48.3 CG0-05 (rewritten), CG0-06 (a), (b), CG0-09; §48.2 doctrine; §19.1 Consequences; §19 Gates row; BD-144 | PD-412, PD-413 | R6 already recorded the normalization in §19.1 prose; the gate could not fail a dropped c° factor or a shifted cycle-consistent set, and the (a) sign test was a tautology. Per-reaction K_c(ΔG°, c°) under a declared rate convention is now arm (i); Wegscheider is arm (ii), necessary but not sufficient |
| S07 | P1 | Definite error | Applied | §48.3 CG0-06 (c); §19 Gates row; BD-144 | PD-414 | Ensemble-declared potential Φ (A at T,V; G at T,p; transformed potential when chemical potentials are imposed), relative to the conservation class, with an absolute-plus-extensive tolerance; gauge shifts cannot change a verdict |
| S08 | P1 | Definite error | Applied | §17.1 network-builder row; §17.7 INV-RUNG-64 and gate row; §48.6 CG3-61; §29.6 -TOPOLOGY-ALTERED; App. K FCHEM-RUNG-TOPOLOGY-ALTERED meaning | PD-415, PD-416 | b₁ = E − V + C typed and kept apart from ν_e − μ_e; each geometry operation declares adjacency-only or embedding preservation (periodic winding, noncrossing, link class) |
| S09 | P1 | Contract risk | Applied | §16.4 Units bullet (scoped) and new Kinematics bullet; §16.6 G-RUNG-51 moving-domain (M3) and bound (M2) arms; §16.6 failure modes; §29.6 new code; §50.2 G-RUNG-51†; BD-353; §56.6 M3 coupled-transport row; App. E.13; App. E.22 Frames; App. F UA-50 | PD-417, FCHEM-RUNG-TRANSPORT-KINEMATICS | Spatial, reference (C = Jc, H = JF⁻¹j) or ALE form declared on every deforming-domain run; the fixed-domain form only inside a declared swelling-strain bound with its error report |
| S13 | P1 | Definite error | Applied | §12.3 finite-loading row; §16.4 Model bullet; §16.6 G-RUNG-51 spinodal arm and GF-72; §16.6 failure modes; §18.4 Reuse-first; §29.6 new code; §50.2 G-RUNG-51†; BD-353; App. E.22 | PD-418, GF-72, FCHEM-RUNG-SPINODAL-UNREGULARIZED | R6's E.22 already named the gradient-energy regularization; no gate or refusal enforced it. Γ ≤ 0 is reported as a spinodal diagnostic; a transient needs an admitted Cahn–Hilliard provider (§18.4 owner). App. K GF-51 meaning now reads "spinodal diagnostic" |
| S15 | P1 | Contract risk | Applied | §18.5 DESIGN paragraph, new INV-RUNG-470 row, G-RUNG-66 (rewritten); §29.6 new code; §50.2 G-RUNG-66†; §54.9 rare-event row; §56.6 M4+ row | INV-RUNG-470, PD-419, GF-73, FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED | Every rate is a `RateClaim` with a `KineticDynamicsSpec`; free-energy methods never emit rates; method-specific known answers against an independently solved MFPT reference, not Kramers |
| S16 | P2 | Contract risk | Applied | §48.9 CGX-03 (rewritten); §28.3 CGX-03 paragraph and Finalists row; §17.1 `MdSystem.convention` comment; BD-105; App. K PD-46 meaning | none (PD-46 revised) | Four outcome classes (`invalid`, `convention-undeclared`, `unsupported`, `size-sensitive`), each fixture with an honest control; the "injects energy" and end-to-end box rules are removed |
| X01 | P1 | Enhancement | Applied | §28A.1 A01 row and new model-compiler DESIGN paragraph; §2 BET-42; §50.2 G-GYM-43† (arm (c), arm (b) extension, failure column); §54.5 M3 lanes row; §54.12 month-18 row; §56.6 M3 and M4 rows | none (reuses PD-410) | Extends A01 rather than adding a lane: DESIGN capability, HYPOTHESIS on BET-42, entry (BD-300 trace, §48.12 obligation selection), acceptance G-GYM-43 (c) at M3, first demonstration in arm (b) at M4, kill under KILL-PORT-40 |

Unused blocks: G/KILL/OPEN/INV/BET 471–489, PD none left (410–419 used), BD 650–654, ADR 140–142, GF-71, UA 101–104.

## 2. Verification evidence (computed, python3)

**S01** (`s01_s02.py`, `fdcheck.py`, `vw3.py`; Hong et al. 2008 gel, molar form, V₁ = 1e-4 m³/mol, 296 K, χ = 0.4).
- Roots: free J = 6.442265 (ν_e = 100), 3.746813 (400); constrained J = 3.027930, 2.194021; s₁ = −2.010300, −3.754358 MPa.
  These match R6's GF-50.
- Π at the roots: 0.094063, 0.371080 MPa (free); 0.663919, 1.711177 MPa (constrained), from Π = ν_eRT(J^{−1/3} − J^{−1})
  and ν_eRT(J − 1/J).
- PD-410 bath miss Π·V₁/RT: 0.003822, 0.015078 (free); 0.026977, 0.069529 (constrained).
- ∂ℒ/∂C at 200 random independent (F, C, Π, χ, ν_e): central h = 1e-6 max error 4.64e-8 (fails 1e-8, so the gate
  specifies Richardson); Richardson at relative step 1e-3 max 6.82e-11; PD-410 minimum error 1.54e-2.
- Virtual work δψ = ∫(s:dF + μ·dC) on 200 constraint-preserving paths (v₁δC = δJ, size 3e-3, nine-point Simpson):
  honest ≤ 3.97e-10; PD-410 ≥ 3.11e-2.
- PD-410 (mixing-only μ) at χ = 0.4 has no root (dissolves); at χ = 0.9 it gives J = 1.621272 for both geometries.
- E.21's substituted W has no C argument, so its fixed-F derivative in C is identically zero.

**S02** (`s01_s02.py`).
- Isotropic J = 8: incremental current shear modulus 0.500000 G₀ (= G₀J^{−1/3}); division by J gives 0.125 G₀ (factor 4).
- Constrained film (ν_e = 100, J = 3.02793, G₀ = 0.246108 MPa): G₁₂ = G₃₁ = 0.081279, G₁₃ = 0.745198 MPa;
  G₁₃ − G₃₁ = 0.663919 MPa = σ₃₃ − σ₁₁ (σ₁₁ = −0.663919, σ₃₃ = 0).
- Rotated 30° about e₂: slot-frame G₁₃ = 0.579218 MPa, against 0.745198 when the unrotated component is reused.
- Power: P:Ḟ = 1.805083e6 = J·σ:D; the σ = P/J defect gives 2.087914e6 (16% off).

**S06** (`s06_s07.py`).
- A ⇌ 2B, K_a = 1, c° = 1000 mol/m³: K_c = 1000 mol/m³ = k_f/k_r; the unqualified K_a = k_f/k_r test has residual
  ln 1000 = 6.907755 in mol/m³ and passes in mol/L, so the old test depends on the unit system.
- Ideal-gas c° = p°/RT = 40.3395 mol/m³ at 298.15 K, 1 bar.
- Local identity at c_A = 2, c_B = 3 mol/m³: ln(r_f/r_r) = −Δ_rG/RT = 5.403678, residual 0.
- Shifted cycle A → B → C (G°_B shifted by RT ln 1.5): cycle affinity −5.55e-17 (Wegscheider passes); per-reaction
  residuals −0.405465, +0.405465, 0. Single A ⇌ B with k_f/k_r = 2 against K = 1: ker N = {0}, residual ln 2 = 0.693147.
- (r_f − r_r)·ln(r_f/r_r): minimum over 1e5 random positive pairs 5.77e-9 ≥ 0, so the old sign test cannot fail.

**S07** (`s06_s07.py`).
- Planted +1e-3 J step at |G| = 1e5 J: the old 1e-12·|G| tolerance (1e-7 J) fails it; after a +1e12 J shift it is 1 J
  and passes it.
- New tolerance at Σn = 50 mol, 298.15 K: 1e-9 + 1e-12·RT·Σn = 1.249e-7 J, independent of any shift.
- Fixed T, V (50 mol A, 1 m³, K_p = 1): ξ_eq = 17.972129; step 17.792408 → 17.882269 gives ΔA = −4.289935 J,
  ΔG = +218.470748 J. Fixed T, p: ξ_eq = 22.360680; step 22.584287 → 22.472483 gives ΔG = −5.186675 J, ΔA = +271.969147 J.
- A conserved-element shift (λ = 1e9 J/mol on the A-element amount) leaves every step difference unchanged.

**S08** (`s08_s09_s13.py`).
- b₁ = E − V + C: tree 0 (E − V = −1); triangle 1 (0); two triangles 2 (0); K4 3 (2); 2-vertex strand with self-loop 1.
- Periodic cycle net image shift: local loop (0, 0, 0); winding loop (1, 0, 0), same adjacency.
- Gauss linking integral: Hopf pair −1.0000 (|Lk| = 1); separated pair 0.0000.

**S09** (`s08_s09_s13.py`).
- Prescribed J(t), laterally constrained slab: fixed-mesh defect loses 1 − 1/J = 33.3% at J = 1.5, 50% at J = 2.
- Reference flux H = J·F⁻¹·j: J^{2/3}·j under free isotropic swelling (1.5874 j at J = 2, 4 j at J = 8); H = j when
  laterally constrained.
- Advected Gaussian (v = 1, s = 0.1, t = 0.5): no-advection relative L² error 1.4128.

**S13** (`s08_s09_s13.py`, `ch_noflux.py`).
- Unregularized −D Fick (|D| = 0.05): fastest mode at Nyquist, rates 2021.3, 8085.2, 32340.7 at N = 64, 128, 256.
- Cahn–Hilliard (f″ = −1, M = 1, κ = 1e-3): q* = 22.3607, λ* = 0.280993, ω* = 250; discrete fastest mode k = 4
  (λ = 0.25, ω = 232.67) at every N.
- Semi-implicit spectral runs: periodic mass drift ~1e-17, energy non-increasing; no-flux (DCT) drift 2.9e-17, 3.8e-17,
  9.9e-19; clamped-boundary mutant 2.7e-3.
- GF-51 spinodal state (χ = 1.2, φ₁ = 0.5): Γ = −0.1000, D_V/D*₁ = −0.0500.

**S15** (`s15_s16.py`, `s15b.py`).
- Overdamped Langevin on U = 5kT(x² − 1)², reflecting at −2.5, absorbing at +1: MFPT 36.4835 (D = 1), 3.6484 (D = 10);
  ratio 10.000000 with identical barriers.
- Kramers estimate 0.03033 against 1/MFPT 0.02741 (ratio 1.107).
- Compact well-filling bias 3kT·(1 − ((x + 1)/0.3)²)² on |x + 1| < 0.3: biased MFPT 10.5601, so a reused clock
  overstates the rate 3.455×; ⟨e^{βV_b}⟩ = 3.4933 recovers MFPT 36.8893 (1.11% error).
- `s15_s16.py`'s first bias (Gaussian, subtracted) deepened the well; `s15b.py` corrects the sign and support. Only
  the `s15b.py` numbers are in the plan.

**S16** (`s15_s16.py`).
- Ewald, one unit charge in a unit cubic cell, undeclared background: −1.320474, −1.375016, −1.394105 at α = 4, 6, 8;
  with −π/(2Vα²): −1.418649 at every α (= −2.837297/2, the simple-cubic Madelung constant).
- Bussi CSVR (N_f = 300) from 0.01 T: mean KE ratio 0.9994; relative SD of T 0.0817 against √(2/N_f) = 0.0816.
- Biased pump to 1.05 T: ratio 1.0480, 28.7σ from canonical.

**X01.** No new numbers; arm (c) reuses S01's computed PD-410 miss (0.003822 at the ν_e = 100 free root) and G-RUNG-50's
tolerances. Checked that the review's success criteria (units and conjugate pairs, independent derivatives,
constraint-preserving limits, justified likelihood, explicit unsupported cases, one model identity, consistency not
truth) each appear in the paragraph or in arm (c).

## 3. Decidability statements

Format: (i) defect input → computed failing outcome; (ii) honest input → computed passing outcome; (iii) decision rule.

**G-RUNG-50 (S01).**
- (i) PD-410 (μ = ∂W/∂C at fixed F, Π·v omitted, roots hard-coded): ∂ℒ/∂C error ≥ 1.54e-2; virtual-work residual
  ≥ 3.11e-2; bath residual 0.003822 to 0.069529 at the four roots. At χ = 0.4 its own μ has no root, and at χ = 0.9
  free and constrained uptake are equal (1.621272). Fails. PD-150 (FH-only) still fails the free-versus-constrained arm.
- (ii) Honest augmented ℒ: Richardson FD ≤ 6.82e-11; virtual work ≤ 3.97e-10; the four roots and s₁ reproduce; free
  and constrained J differ. Passes.
- (iii) Relative error ≤ 1e-8 on FD and virtual work. Bath equality at each root. Free and constrained uptake differ
  on one chemistry. Margin > 7 decades.

**G-RUNG-53 / GF-70 (S02).**
- (i) PD-411 (σ or modulus rescaled by J): 0.125 G₀ at J = 8; 0.081279 MPa for G₁₃ instead of 0.745198; power
  2.087914e6 against 1.805083e6. It passes the energy-and-mass arm, so only GF-70 catches it. Fails.
- (ii) Push-forward with prestress: 0.500000 G₀; G₁₂ = G₃₁ = 0.081279, G₁₃ = 0.745198, difference 0.663919 = σ₃₃ − σ₁₁;
  rotated G₁₃ = 0.579218; P:Ḟ = J·σ:D exactly. Passes.
- (iii) Each modulus to 1e-6 relative; power identity to 1e-12 relative. The smallest defect miss is 16%.

**CG0-05 (S06).**
- (i) PD-412 (c° dropped): |ln(k_f/k_r) − ln K_c| = 6.907755. PD-413 shifted cycle passes arm (ii) (affinity −5.55e-17)
  and fails arm (i) (0.405465). Single wrong K fails arm (i) (0.693147) where arm (ii) is vacuous. PD-01 fails arm (ii).
- (ii) A ⇌ 2B in mol/m³ (K_c = 1000) and in mol/L (K_c = 1), the ideal-gas pair (c° = 40.3395 mol/m³) and a nonideal
  pair: residual 0 to roundoff. Passes.
- (iii) Per reaction |ln(k_f/k_r) − ln K_c(ΔG°, c°)| ≤ 1e-10; per cycle of an integer basis of ker N, |cycle affinity|
  ≤ 1e-10. The smallest defect is 0.405 ≫ 1e-10.

**CG0-06 (a), (b) (S06).**
- (i) The old sign test cannot fail (minimum 5.77e-9 ≥ 0 over 1e5 pairs). The new (a) identity fails PD-413 (residual
  0.405465). Zero traffic returns `no-traffic`, not a pass. (b) PD-01's recorded ratio exceeds 1e-12 by orders of magnitude (the same ×1.5 defect on a
  unit-rate cycle gives 9.0e-3; unchanged R5 arm).
- (ii) Honest state: ln(r_f/r_r) = −Δ_rG/RT = 5.403678, residual 0; the Gibbs-derived network (σ/R 2.5e-31) passes (b).
- (iii) (a) identity and σ equality to 1e-10. (b) ratio ≤ 1e-12. With 0/0 the outcome is `no-traffic`.

**CG0-06 (c) (S07).**
- (i) PD-414: +1e-3 J step. The tolerance 1e-9 J + 1e-12·RT·Σn (1.249e-7 J at 50 mol) is the same under any shift.
  Fails under every shift. Under the old rule it passed after a +1e12 J shift.
- (ii) Fixed T, V step: ΔA = −4.289935 J ≤ tolerance, passes with A; it would fail a G test (ΔG = +218.47 J). Fixed T, p
  step: ΔG = −5.186675 J passes with G; ΔA = +271.97 J. Verdicts unchanged after +1e12 J and an element shift.
- (iii) Per step Φ(cₙ₊₁) − Φ(cₙ) ≤ τ_abs + τ_rel·RT·Σnᵢ on the declared ensemble's Φ, relative to its conservation class.

**CG0-09 (S06).**
- (i) PD-412 card (k_r = k_f/K_a): k_f/k_r ≠ K_c(ΔG°, c°) by a factor of 1000 (|ln| 6.9). A card with no declared rate
  convention fails the lint on the missing field.
- (ii) A card with its convention and c°: equality to roundoff. Passes.
- (iii) |ln(k_f/k_r) − ln K_c(ΔG°, c°)| ≤ 1e-12, and the convention field must be present.

**CG3-61 (S08).**
- (i) PD-415 reports E − V: 2 for K4 (exact 3), −1 for the tree (0), 0 for two triangles (2). PD-416 strand crossing
  keeps the hash and b₁ but takes |Lk| from 1 to 0. Fails.
- (ii) b₁ = 0, 1, 2, 3, 1 exactly; net windings (0, 0, 0) and (1, 0, 0) are distinguished; an embedding-preserving move
  keeps |Lk| = 1 (Gauss integral −1.0000). Passes. An adjacency-only provider passes its arm and is labelled so.
- (iii) Exact integer equality on E, V, C, b₁ and winding vectors; |Lk| as the rounded Gauss integral, exact.

**G-RUNG-51 spinodal arm and GF-72 (S13).**
- (i) PD-418 (−D Fick): fastest mode at Nyquist, rates 2021, 8085, 32341 at N = 64, 128, 256. The mode index moves with
  N, so the refinement arm fails. At M2 the transient refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED`. The clamped-boundary
  mutant drifts 2.7e-3 in mass. Fails.
- (ii) Admitted Cahn–Hilliard: k = 4 at all three N; drift ≤ 3.8e-17; energy non-increasing. Passes.
- (iii) Fastest discrete mode index equal across the refinement levels; |mass drift| ≤ 1e-12 (the planned 1e-16 was
  tightened in error and is now 1e-12, still 9 decades from the mutant); free energy never rises. GF-51's spinodal
  value −0.0500 is reported as a diagnostic, never clipped.

**G-RUNG-51 moving-domain arm (M3) and bound arm (M2) (S09).**
- (i) PD-417 loses 33.3% (J = 1.5) and 50% (J = 2) of the total amount. The no-advection solver's L² error is 1.4128.
  A deforming-domain query beyond the declared bound refuses `FCHEM-RUNG-TRANSPORT-KINEMATICS`. Fails.
- (ii) A declared spatial or reference form keeps the total to 1e-12, and the face amount is equal in both
  representations (H = J^{2/3}j, 4j at J = 8). Passes. A fixed-domain run inside its bound reports error
  ≥ max|1 − J(0)/J(t)|.
- (iii) Amount conservation and face equality to 1e-12; advected field relative L² ≤ 1e-2; refusal is exact.

**G-RUNG-66 (S15).**
- (i) PD-419(a), a rate from the FES alone: equal U with D = 1 and 10 gives one FES rate, but the references differ by
  10.000000×, so whatever single rate it emits, it misses at least one system by ≥ 81.8% (min-max at 20/11 of the
  D = 1 rate). PD-419(b), a reused biased clock, overstates the rate
  3.455×. A rate request to an umbrella/WHAM run refuses `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`. Fails.
- (ii) A rate method on its declared dynamics matches MFPT 36.4835/D. Bias with ⟨e^{βV_b}⟩ recovery gives 36.889
  (1.11%). Free-energy methods match the exact barrier. Passes.
- (iii) |k/k_ref − 1| ≤ the fixture's declared tolerance (5% in GF-73) against the MFPT reference, never Kramers
  (11% off). The committor, orthogonal-coordinate and window-overlap arms are unchanged.

**CGX-03 (S16).**
- (i) Biased pump to 1.05 T: mean KE 1.048, 28.7σ, so CG2-61's distribution test rejects it → `invalid`. Undeclared-
  background charged cell: energy moves with α (−1.3205, −1.3750, −1.3941) → `convention-undeclared`. A single-box
  observable → `size-sensitive`. Plain truncation against an untruncated target (PD-05) → `convention-undeclared`.
- (ii) Bussi from a cold start: 0.9994, SD 0.0817 against 0.0816. The old "injects energy" flag would have hit it; it
  now passes. The neutralized cell is α-invariant at −1.418649. A declared truncated variant and a two-box-converged
  periodic network pass.
- (iii) The outcome class comes from CG2-61's distribution test at its frozen α = 0.01, α-invariance with a declared
  background field, ≥ 2 box sizes within stated error, or a declared `ForceFieldRef` variant. Each fixture is paired with
  an honest control that must pass.

**G-GYM-43 arm (c) (X01).**
- (i) A separately wired copy carrying PD-410: its μ misses the compiled μ by 0.00382 (ν_e = 100 free root). It fails
  the independent FD check (≥ 1.54e-2) and the virtual-work identity (≥ 3.11e-2). A likelihood built on another
  observation operator carries a different model identity (exact mismatch). An unjustifiable operation refuses
  `FCHEM-GYM-EXTENSION-GAP`. Detected.
- (ii) The honest compiled model meets G-RUNG-50's bounds (6.82e-11, 3.97e-10), the ν_e → 0 limit (J → 1.621 at
  χ = 0.9) and the activity → 0 limit (J → 1), with one identity across operators. Passes.
- (iii) Every planted drift is detected and every honest model passes, under G-RUNG-50's tolerances plus exact
  identity equality.

Bead acceptance text changed (BD-352, BD-350, BD-144, BD-353, BD-105) only points at the gates above, with the same
planted and honest inputs.

## 4. Residue greps

Run with `residue.py` (regex → hits with enclosing heading) and `grep -n` over the whole plan, which covers Part 0/I,
§50, §51, §53, §54, §56 beads, App. A glossary, App. E, App. J and App. K. "Fixed" means an edit made during the sweep.

| Item | Pattern(s) | Hits | Outcome |
|---|---|---|---|
| S01 | `∂W/∂C\|dW/dC\|∂ψ/∂C\|∂W/∂n` | 2 | Both are corrected text (§16.7, E.21) |
| S01 | `substitut` | 28 | 4 swelling hits are corrected text (§16.7 ×2, E.21 ×2); 24 unrelated |
| S01 | `J − 1 = v\|C = (J − 1)\|vC = J − 1` | 1 | E.21, stated as the warning |
| S01 | `chemical potential … swell` | 3 | §16.7 ×2, ADR-054: all corrected |
| S02 | `divide(d) by J\|÷ J\|/J\|× J` | 10 | Densities only (§12.3 row 1), S09/E.13 dilution, E.21 Π formulas, E.21 GF-70 sentence; none rescales a modulus |
| S02 | `dry … modul/stress … current` | 1 | §12.7 density arm, correct |
| S02 | `reference (dry)` | 2 | §12.3 density row; §15.2 bracket. **Fixed:** §15.2 now routes swollen consumers through the tangent row |
| S02 | `push-forward` | 2 | §12.3, §50.2 |
| S06 | `Wegscheider` | 7 | §19, §28.3, CG0-05, CGX-03 (x), App. K: consistent. §48.12 and §48.13 are K-GOV-owned (note 6) |
| S06 | `k_f/k_r\|kf/kr` | 2 | CG0-05, CG0-09: corrected |
| S06 | `detailed balance` | 8 | §0.2, §19, §48.0, CG0-06, CG2 MC (different sense), §56.4/§56.5 beads, App. I Cantera: consistent |
| S06 | `Gibbs-derived reverses` | 2 | **Fixed:** §48.2 doctrine now requires the declared convention and c°. §48.12 is K-GOV-owned (note 6) |
| S07 | `second law` | 5 | §19, §48.0, §48.2, CG0-06, CG2-80: consistent |
| S07 | `1e-12·\|G\|`, `monotone G`, `free energy decreases` | 2 | CG0-06 PD-414 narrative and App. K PD-414 (the defect named) |
| S07 | `entropy production` | 2 | §20A.3 (irreversible channel warning, consistent), CG0-06 |
| S08 | `cycle rank\|ν_e − μ_e` | 9 | Plateau-modulus uses of ν_e − μ_e (§15.2, §39.4, §56.4, glossary, E.3) are correct physics; §17.1, §17.7, CG3-61 keep b₁ apart |
| S08 | `E − V` | 5 | All read b₁ = E − V + C, or name PD-415 |
| S08 | `topology preserved` | 0 | — |
| S09 | `∂c/∂t = ∇·` | 0 | — |
| S09 | `fixed domain\|fixed mesh\|moving domain\|ALE` | 34 | Transport hits (§16.4, §16.6, §29.6, §50.2, §56.5, §56.6, E.13, E.22) all scoped or corrected; fs-porous "1-D ALE" is FACT; the rest are `-STALE`/`SCALE` substrings |
| S13 | `uphill\|negative D\|backward Fick\|Γ < 0\|Γ ≤ 0` | 7 | §12.3, §16.4, §16.6, §56.5, E.22, App. K: all say diagnostic plus regularization |
| S13 | `spinodal` | 13 | Consistent; §48.12 `local-stability` (K-GOV) is a certificate type, consistent |
| S15 | `double well\|Kramers\|Müller` | 9 | Kramers–Kronig hits unrelated; PD-185 double well (CG5 sampler) unrelated; G-RUNG-66 and §50.2 corrected |
| S15 | `rare-event rate\|hopping rate\|reduced dynamics` | 8 | **Fixed:** §54.9 row and §56.6 M4+ row now carry `RateClaim`/`KineticDynamicsSpec`; §12.1 ladder and KILL-RUNG-151 consistent |
| S15 | `WHAM\|MBAR\|metadynamics\|umbrella` | 3 | §18.5 only: consistent |
| S16 | `inject\|energy-pump` | 15 | Only CGX-03's biased-pump fixture is thermostat-related; the rest are fault injection, air pumping and "injective" |
| S16 | `end-to-end distance\|box smaller/below` | 2 | §28.3 Finalists row (fixed) and CGX-03 (v) |
| S16 | `net-charged\|neutraliz` | 4 | §17.1 `ConventionVector` comment (added), §28.3, CGX-03 |
| S16 | `thermostat` | 15 | §17.1 Bussi FACT, convention vector, PD-35, PD-167: consistent. **Fixed:** BD-105's "non-MD CGX-03 exploits flagged" now returns outcome classes |
| X01 | `model compiler\|model declaration\|separately wired` | 8 | §2 BET-42, §28A.1, §50.2, §54.5, §56.6: consistent |
| X01 | `G-GYM-43` | 19 | Arm lists updated in §54.5, §54.12, §56.6 M3 gate column; App. K PD-263/315/316/437 still point at arm (a), correct |

Final ID checker run: `defined=1763 … undefined=21`; the same 21 undefined (AN-001, BET-1, … UA-9) are present in HEAD.
None is a K-SCI1 ID.

## 5. Counts affected (not edited; for the consolidator)

| Count | HEAD | Now (all integrators) | K-SCI1 share |
|---|---|---|---|
| App. K `### PD — Planted defects (134)` | 134 | 164 | +10 (PD-410…419) |
| App. K `### GF — Known-answer fixtures (28)` | 28 | 32 | +3 (GF-70, GF-72, GF-73) |
| App. K `### INV — Invariants (162)` | 162 | 164 | +1 (INV-RUNG-470) |
| App. K `### FCHEM — Refusal codes (FCHEM-*) (256)` | 256 | 265 | +3 (FCHEM-RUNG-TRANSPORT-KINEMATICS, -SPINODAL-UNREGULARIZED, -RATE-DYNAMICS-UNDECLARED) |
| §29.6 RUNG refusal row | — | — | +3 codes |
| G gates, §50.2 rows, BET, KILL, OPEN, ADR, UA, BD | — | — | 0 new. G-GYM-43 gains arm (c); BET-42's text widened; beads 258, edges 673 unchanged |
| §48 summary row "74 gates" | — | — | Unchanged (no new CG gate) |

## 6. Cross-integrator notes

1. **K-GOV (§48.12 table, `algebraic-identity` row).** "Wegscheider cycle affinity of Gibbs-derived reverses" should
   read "per-reaction K_c(ΔG°, c°) under the declared rate convention, and Wegscheider cycle affinity (CG0-05 (i),
   (ii); R6X review, S06)". Arm (ii) alone is necessary, not sufficient.
2. **K-GOV (§48.13 TOML example).** `[gate."G-VV-CG0-05"] # Wegscheider cycle affinity` names only arm (ii). The ratchet
   entry should cover arm (i)'s 1e-10 bound as well.
3. **K-SCI2 (G-RUNG-52).** "mass-fraction run with uptake-dependent density stays conservative (App. E.13)" holds on a
   fixed domain only. A swelling film needs §16.4's declared kinematic form (S09).
4. **K-SCI2 (E.13, G-RUNG-51 "per-species mass closes").** This is S10's §39.2 ledger domain. K-SCI1 wrote only the
   kinematics: sources rᵢ are §39.2 ledger terms.
5. **K-SCI2 (SRP 1-D drying film, §20A and §56.6 M3).** Film thickness changes with solvent loss, so that path should
   declare its §16.4 kinematic form or a fixed-domain bound (`FCHEM-RUNG-TRANSPORT-KINEMATICS`).
6. **K-SCI2 (S14).** X01's model-compiler paragraph (§28A.1) relies on "the evolving-state rule of CG0-80 and
   G-RUNG-60" for evolving viscoelastic materials. That rule must exist after S14 lands. It carries no "(R6X review,
   S14)" citation from K-SCI1, so S14's coverage is not masked.
7. **K-ENG (E19).** X01 now consumes §37.6's typed sensitivity product over FCHEMWK (§43.5) for its tangent and adjoint
   operators, matching E19's first-consumer note. The §56.6 M3 E19 row ("compiled swelling consumer") is consistent.
8. **K-GOV (R01).** X01's certificate obligations and S16's `convention-undeclared` proposition are typed under
   §48.12's obligation selection; no K-GOV text was edited.
9. **Consolidator.** In `s15_s16.py`, the S15 bias block (Gaussian, subtracted) is superseded by `s15b.py`. Only the
   `s15b.py` numbers are in the plan.

## 7. Checks

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → defined 1763, undefined 21
  (all pre-existing in HEAD), dup_in_K 0; beads 258, edges 673, cycles 0.
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → ALL OK, exit 0.
- `python3 -I planning/tools/r6x_coverage.py …` → S01, S02, S06, S07, S08, S09, S13, S15, S16 and X01 all carry plan
  citations (9, 8, 6, 3, 5, 10, 9, 7, 5 and 9 "R6X review," instances).
- Content re-verification of every K-SCI1 edit after the final pass: each signature string present (unique where
  expected).

PASS R6X K-SCI1 DONE

## Final re-verification (by proxy)

Run on 2026-11-28 by a proxy agent, after all six R6X integrators had finished and nobody else was editing the plan,
because K-SCI1's own agent was no longer running. The check was read-only on the plan. The baseline was
`planning/reviews/snapshots/PLAN_R6.md`, which is byte-identical to `70e50de:COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`.
The diff checked was `git diff -U0 70e50de -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (512 hunks, +2413/−837,
all integrators). The plan's SHA-1 when checked was `f35898c9d32edc410bfdf69c4858b630365f1d00`.

**Edits checked: 67 plan regions**, taken from §1's "Sections changed" column and §4's sweep fixes. Each region was
read in full in the current plan, compared against the snapshot, and confirmed to hold the text this log describes:
1. §2 BET-42.
2. §12.2 `MechanicalMeasure.prestate`.
3. §12.3's reference ↔ current row split into density, stress and tangent rows.
4. §12.3 finite-loading row.
5. §12.7 G-RUNG-53.
6. §15.2 bracket bullet.
7. §16 (g) row.
8. §16.4 Model bullet.
9. §16.4 Units bullet and Kinematics bullet.
10. §16.6 G-RUNG-51, with its spinodal arm, GF-72, moving-domain arm and bound arm.
11. §16.6 failure modes.
12. §16.7 DESIGN.
13. INV-RUNG-51.
14. G-RUNG-50.
15. §17.1 network-builder row.
16. §17.1 `MdSystem.convention` comment.
17. INV-RUNG-64.
18. §17.7 G-VV-CG2-60/61, CG3-60/61 row.
19. §18.4 Reuse-first.
20. §18.5 DESIGN paragraph.
21. INV-RUNG-470 row.
22. G-RUNG-66.
23. §19 Gates row.
24. §19.1 Consequences.
25. §28.3 Finalists row.
26. §28.3 CGX-03 paragraph.
27. §28A.1 A01 row: the X01 clauses and arm (c).
28. §28A.1 model-compiler paragraph.
29. §29.6 RUNG row: -TOPOLOGY-ALTERED revised; -TRANSPORT-KINEMATICS, -SPINODAL-UNREGULARIZED and
    -RATE-DYNAMICS-UNDECLARED added.
30. §48.2 doctrine.
31. CG0-05.
32. CG0-06, arms (a)–(c).
33. CG0-09.
34. CG3-61.
35. CGX-03.
36. G-RUNG-50†.
37. G-RUNG-51†.
38. G-RUNG-53†.
39. G-GYM-43†: arm (c), the arm (b) extension and the failure column.
40. G-RUNG-66†.
41. §54.5 M3 lanes row.
42. §54.9 rare-event row.
43. §54.12 month-18 row.
44. BD-105.
45. BD-144.
46. BD-350.
47. BD-352.
48. BD-353.
49. §56.6 M3 coupled-transport row.
50. §56.6 M3 A01 row.
51. §56.6 M4 row.
52. §56.6 M4+ row.
53. App. E.13 Kinematics.
54. App. E.21 main paragraph.
55. App. E.21 multiplier values and the Tangent sentence.
56. App. E.22 spinodal and GF-72 worked example.
57. App. E.22 moving-face Frames sentence.
58. App. F UA-50.
59. App. J ADR-054.
60. App. K INV-RUNG-51.
61. App. K INV-RUNG-470.
62. App. K GF-51.
63. App. K GF-70, GF-72 and GF-73.
64. App. K PD-46.
65. App. K PD-410…419.
66. App. K FCHEM-RUNG-TOPOLOGY-ALTERED.
67. App. K FCHEM-RUNG-TRANSPORT-KINEMATICS, -SPINODAL-UNREGULARIZED and -RATE-DYNAMICS-UNDECLARED.

Three regions are shared with other integrators: the A01 row and the §56.6 M3/M4 rows (K-STAT, K-DATA), and
G-RUNG-52/BD-353 (K-SCI2, S10). In each, the K-SCI1 clauses survive beside the others' text.

**Mechanical check.** The checks covered 67 hunks: the 59 that carry a K-SCI1 marker on an added line, plus 8 more
matched by row key (G-GYM-43†, BD-352, §48.2, §54.12, and the App. K rows for INV-RUNG-51, GF-51, PD-46 and
-TOPOLOGY-ALTERED). Five of the 59 belong to other integrators and matched only on a shared marker; they also passed.
Across these hunks, each added line over 40 characters occurs exactly once in the current plan, and each replaced line
over 40 characters occurs zero times: 381 added lines and 93 replaced lines, 0 problems. A grep for
23 key replaced phrases found 0 hits in the current plan (for example "μ = ∂W/∂C at fixed F", "cycle rank ξ = ν − μ",
"a thermostat that injects energy", "K(ΔG°) = k_f/k_r to 1e-12", "uphill −0.0500" and "1e-12·\|G\|"). Each of these
phrases occurs once or twice in the snapshot.

**Reapplied: none (0 of 67).** Every edit is present where intended and every replaced text is absent. No region was
missing or partly overwritten. The plan was not modified, and no file was deleted.

**Checkers (read-only).** `check_plan_ids.py` → defined=1816, undefined=21 (the same pre-existing provenance set),
dup_in_K=0; beads=258, edges=673, cycles=0, topo_order_violations=0. `check_beads_dag.py` → ALL OK. The defined count
rose from §7's 1763 because the other integrators finished after K-SCI1. The §5 count notes for the consolidator
stand.

PASS R6X K-SCI1 REVERIFIED
