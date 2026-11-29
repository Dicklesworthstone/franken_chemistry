# R7 fix integration — F-SCI-A log (equations, constants and fixtures)

Integrator: F-SCI-A (Claude, pane 2). Brief: `planning/reviews/R7_FIX_INTEGRATION_BRIEF.md` (Partition row F-SCI-A;
reconciliation rules 1–3). Plan at start: byte-identical to `snapshots/PLAN_R6X.md` (`cmp` clean). Recomputation
scripts: `$TMPDIR/F-SCI-A/recompute_R.py` (every R-dependent fixture under three values of R), `verify_edits.py`
(content check of every edit below). Every edit is a targeted Edit-tool replacement. Plan locations are given by
section and content, since other integrators edited the file at the same time.

## 1. Dispositions

| Finding | Sev. | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R7-agy_1-04 | High | Applied with correction | App. E preamble | — | The constant of record is the exact SI R = N_A·k_B = 8.31446261815324, not the reviewer's 8.314462618; `fsci-constants` stores the truncated value (FACT recorded). Every R-dependent fixture in the plan was already computed with exact SI R (§2.1), so no fixture changes. |
| R7-agy_1-02 | High | Applied with correction | §20A.2 (DESIGN first law; GF-77 (a), (b), new (f)); §20A.6 G-RUNG-41 DESIGN; §50.2 G-RUNG-41†; App. K GF-77 | — | Pressure term corrected to α_T·T·V·dp/dt with α_T for the whole volume and h̄ᵢ partial molar. GF-77 (a) rewritten in molar form with positive outflow ṅ_out = −dn/dt. No ideal-gas arm can fail V·dp/dt (α_T·T = 1), so I added condensed-phase arm (f), as reconciliation rule 2 allows. |
| R7-agy_1-03 | High | Applied with correction | §12.7 G-RUNG-53 (GF-70, PD-411 digits); §50.2 G-RUNG-53†; §56 BD-350 "Done when"; App. E.21 *Tangent* | — | The protocol is defined operationally (∂uᵢ/∂xⱼ = γ, Gᵢⱼ = ∂σᵢⱼ/∂γ = (G₀/J)(F₀F₀ᵀ)ⱼⱼ), not by naming a tensor component (§2.3). The reference is the closed form at GF-50's root recorded to full binary64 precision. That keeps the M1 bead BD-350 satisfiable without BD-352's solver. A pure-shear modulus written to the slot now fails. |
| R7-agy_1-10 | Med | Applied, plus a negative control | §48.3 CG0-05 (ii) and planted column; §48 gate-registry TOML arm "ii" comment; §48 certificate table (`algebraic-identity` row); §56 BD-144; App. K | PD-505 | The old summed residual is implied by (i), so it was redundant. It also passes Hess-violating reaction-level Δ_rG° whose rates follow them. The split (Wegscheider on rates, Hess closure on the declared Δ_rG°) is made decidable by PD-505. |
| R7-agy_1-11 | Med | Applied with correction | §16.4 `MobileSpecies` and Units bullet; §39.2 `MigrantState`; App. E.13 units; App. A `MobileSpeciesInventory`; §20A.6 G-RUNG-41 DESIGN; §50.2 G-RUNG-41† | — | The field is `amount: InventoryAmount` (Moles or Mass), not `amount_or_mass: SpeciesInventoryQty`. Moles wherever a booked reaction or stoichiometric binding touches the species, including a bin on a reacting-group basis. Reason recorded: a mass converted through `fchem-elements`' atomic-weight intervals has about 1e-4 relative width, against G-DUR-50 (d)'s 1e-12. G-RUNG-41's per-species balance becomes initial + generated − consumed = retained + escaped. |
| R7-agy_1-12 | Low | Applied | §48.3 CG0-80 | — | "Three results, recorded separately (R5 review; (iii) R6X review, S14)." |
| R7-cc_9-09 | Low | Applied with correction | §48.3 CG0-06 honest column (ensemble pair) | — | Steps given as exact fractions of ξ_eq, with each ξ_eq's defining equation. Two last digits the plan rounded wrongly are corrected (ΔA −4.28993, ΔG −5.18667). The shift claim now names the relative form, and its float argument is restated as "can hide or invent" (§2.5). |

## 2. Corrections to the proposed fixes, with evidence

### 2.1 The gas constant (agy_1-04; reconciliation rule 1)

- **FACT.** `git -C ../frankenscipy show f16c708bc:crates/fsci-constants/src/lib.rs` (the rev the plan cites for
  frankenscipy) gives `pub const GAS_CONSTANT: f64 = 8.314_462_618;` at line 98, and the same at HEAD `71411a43f`.
  Its own test (lines 1528–1533) compares that value with `8.31446261815324` at 2e-10 absolute. Relative to exact SI R,
  the stored value is low by 1.843e-11, and App. E's old 8.314 is low by 5.564e-5.
- I recomputed every R-dependent printed fixture with R = 8.314, the exact SI value and the `fsci-constants` value.
  Every one matches exact SI R, and several fail or misround with 8.314:

| Fixture (site) | Printed | Exact SI R | R = 8.314 | Verdict |
|---|---|---|---|---|
| GF-70 G₀, G₁₂, G₁₃, rotated G₁₃, Π (G-RUNG-53) | 0.24611, 0.08128, 0.74520, 0.57922, 0.66392 | 0.246108093, 0.081279316, 0.745198122, 0.579218420, 0.663918806 | 0.2460944, 0.0812748, 0.7451567, 0.5791862, 0.6638819 | SI; 8.314 fails 1e-6 by 5.6e-5 |
| GF-77 (d) T_p, T_V; Δ_rH with C_v; (e) shifted (G-RUNG-41, 10⁻³ K) | 385.909, 480.272, 420.272, 351.545 | 385.9088, 480.2724, 420.2724, 351.5453 | 385.9136, 480.2790, 420.2790, 351.5482 | SI; 8.314 fails by 4.6e-3 to 7e-3 K |
| GF-77 (a) shift arm | 648.1 | 648.1089 | 648.1116 | both |
| GF-50 \|s₁\|, Π free and constrained (E.21; G-RUNG-50) | 2.0103 / 3.7544; 0.09406 / 0.37108; 0.66392 / 1.71118 | 2.010300 / 3.754358; 0.094063 / 0.371080; 0.663919 / 1.711177 | 2.010188 / 3.754149; 0.094058 / 0.371060; 0.663882 / 1.711082 | SI |
| GF-50 χ = 0.9 \|s₁\| | 0.3659 / 1.2207 | 0.365948 / 1.220713 | 0.365928 / 1.220645 | both |
| CG0-05 p°/RT at 298.15 K, 1 bar | 40.3395 | 40.339546 | 40.341790 | SI |
| CG0-06 ξ_eq fixed V | 17.97213 | 17.972129 | 17.972520 | SI |
| GF-05 ν for 1 MPa at 300 K; 400.9·RT (E.3, E.21) | 400.9; 1.0000 MPa | 400.908; 0.99998 MPa | 400.930; 0.99992 MPa | SI (8.314 prints 0.9999) |
| §36 ν_e = E′/(3RT), ∂E/∂T | 1,002.27; 0.024943 | 1,002.2696; 0.0249434 | 1,002.3254; 0.024942 | SI |
| §39.3 S18 φ at 70 / 80 °C (G-DUR-493) | 2.308 / 3.033 | 2.30835 / 3.03274 | 2.30855 / 3.03304 | SI (8.314 prints 2.309) |
| E.15 exp(δ/RT) at 300 K; 1 atm → 1 M | 5.4×, 14×, 88×, 4,390×; 1.894 kcal/mol | 5.352, 14.16, 88.56, 4,389.6; 1.8944 | 5.352, 14.16, 88.58, 4,391.6; 1.8943 | SI (4,390) |
| E.3 G_aff, ν thresholds; C144 AF 19.7 / 198 | 0.58–2.9 MPa; 39 / 79 / 118; 19.7 | same to printed digits | same to printed digits | both |

So the constant was wrong and the fixtures were right; no fixture or tolerance changes (rule 1). The reviewer's claim
that `fsci-constants` matches the value it proposed is not quite right (it stores the truncated 8.314462618), so the
plan records the truncation as a FACT and says the dev-oracle comparison allows it.

### 2.2 The open-system first law (agy_1-02; rule 2)

- **Form checked.** This is the temperature form of the enthalpy balance for a well-mixed control volume, with
  H(T, p, n), C = Σ nᵢ c̄_p,i and partial molar h̄ᵢ. From dH/dt = Q̇ + V dp/dt + Ẇ − Σ ṅ_out,i h̄_i,out and
  (∂H/∂p)_T,n = V − T(∂V/∂T)_p,n, the pressure term is T(∂V/∂T)_p,n·dp/dt = α_T·T·V·dp/dt. The plan's V·dp/dt is
  exact only for an ideal gas. I wrote α_T for the whole volume, so a multiphase control volume (a rising foam) is
  covered.
- **Reviewer's numbers.** For a liquid at ρ = 1,100, c_p = 1,800, α_T = 6e-4 and T = 300 K, with Δp = 10 MPa, the
  wrong term gives 5.0505 K and the right one 0.9105 K (ratio 1/(α_T·T) = 5.56). Confirmed. I did not put the
  reviewer's "violates the second law" wording in the plan; the defect is that the wrong term contradicts the
  isentrope dT = T·α_T·V·dp/C_p.
- **GF-77 (a) sign.** I integrated n·c̄_v·dT/dt = s·ṅ_out·R·T numerically. With ṅ_out = −dn/dt > 0 and s = −1 it gives
  227.357553 K; the dn/dt reading gives 395.852096 K. Both confirmed. The molar form removes the mass/molar mismatch.
- **Arm (f).** The ideal-gas arms (a), (b), (d) and (e) all have α_T·T = 1, so none can fail an implementation that
  writes V·dp/dt for a condensed phase. Rule 2 permits a condensed-phase arm in that case, so I added one with closed
  form ln(T/T₀) = α_T·Δp/(ρ·c_p).

### 2.3 GF-70's protocol (agy_1-03; rule 3)

- I checked the closed form against a finite-difference derivative of σ = (G₀/J)(B − I) − Π·I under
  F = (I + γ eᵢ⊗eⱼ)F₀ with Π held (undrained, isochoric). G₁₂ = G₃₁ = 0.081279316 and G₁₃ = 0.745198122 MPa. After a
  30° rotation about e₂, G₁₃ = 0.579218420 (and G₃₁ = 0.247259018). A symmetric (pure-shear) increment gives
  0.413238719 for both. These confirm the reviewer's numbers and the plan's rotation formula.
- **Correction.** The reviewer labels the modulus "Ogden's first elasticity tensor 𝒜₀,ᵢⱼᵢⱼ". In the convention
  𝒜₀piqj = J⁻¹F_pαF_qβ ∂²W/∂F_iα∂F_jβ, the neo-Hookean network gives 𝒜₀piqj = (G₀/J)δᵢⱼB_pq, so 𝒜₀₁₃₁₃ = G₀/J,
  which is the plan's G₃₁ and not its G₁₃. Naming the tensor would have reintroduced the index ambiguity. The plan
  defines the protocol by its increment and derivative instead. I did not verify the reviewer's Truesdell and
  Jaumann values and did not use them.
- **Tolerance.** The printed literals have rounding errors of 8.4e-6, 2.5e-6 and 2.7e-6 relative, against a 1e-6
  tolerance. The reviewer's 6-decimal replacement (0.081279) still has a 3.9e-6 error. The plan now prints 0.0812793
  (2e-7) and names the reference: the closed form at GF-50's root recorded to full binary64 precision, with App. E's
  R. BD-350 (M1, ancestors BD-048 and so on) does not descend from BD-352 (G-RUNG-50's solver, M2), so a reference
  "at the solved root" would have made BD-350's "Done when" depend on code it does not have. The recorded root avoids
  that.

### 2.4 CG0-05 (ii) (agy_1-10)

- Σⱼ wⱼ ln((k_f,j/k_r,j)/Πᵢ(c°ᵢ)^νᵢⱼ) = Σⱼ wⱼ ln(k_f,j/k_r,j) − Σᵢ ln c°ᵢ·(Σⱼ νᵢⱼwⱼ), and the last sum is 0 on ker N.
  So the normalization changes no cycle value; it only makes every log argument dimensionless.
- The old residual Σw ln(k_f/k_r) + Σw ΔG°/RT is the w-weighted sum of (i)'s per-reaction residuals, so it is
  implied by (i) and adds nothing. It is identically 0 whenever rates follow the declared Δ_rG°, even when those
  Δ_rG° violate Hess's law on the cycle, which a per-reaction-declared thermodynamic set can do. PD-505 is that case.

### 2.5 The CG0-06 ensemble pair (cc_9-09)

- Exact steps: ΔA_V = −4.289934968, ΔG_V = 218.470748, ΔG_p = −5.186674864, ΔA_p = 271.969147. The plan printed
  −4.28994 and −5.18668, which are wrong in the last digit; corrected to −4.28993 and −5.18667. From the printed ξ the
  values are −4.289855, 218.469224, −5.186985 and 271.985201, so the fixed-p ΔA is 0.016 J off. Confirmed.
- **Float argument.** np.spacing(1e12) = 1.2207e-4 J. The fixed-V tolerance is 1.6905e-7 J and the fixed-p tolerance
  1.8093e-7 J. In 2,000 random states:
  - a single +1e12 J constant added to the total, then subtracted, hid a planted +1e-6 J increase 1,980 times;
  - an element-consistent per-species shift (s_A = 2s_B for A ⇌ 2B), formed by absolute subtraction, reported an
    honest non-increasing step as an increase above the tolerance 441 times.

  Rounding a single sum is monotone, so the first case only hides increases. The plan's wording is therefore "can
  hide or invent", not cc_9's "turn an honest step into an increase" alone.

## 3. Decidability statements

1. **GF-77 (a), restated (G-RUNG-41, 10⁻³ K).**
   - (i) Defect: the rate read as dn/dt in −(rate)·R·T flips the sign and gives T = 395.852 K. |395.852 − 227.357| =
     168.5 K, so it fails.
   - (ii) Honest: n·c̄_v·dT/dt = −ṅ_out·R·T with ṅ_out = −dn/dt gives 227.35755 K. |Δ| = 5.5e-4 K against the printed
     227.357, so it passes.
   - (iii) Rule: |T − 227.357 K| ≤ 1e-3 K.
2. **GF-77 (f), new (G-RUNG-41, 10⁻³ K).**
   - (i) Defect: the ideal-gas V·dp/dt for the compressed liquid gives 305.0505 K. |Δ| = 4.14 K, so it fails.
   - (ii) Honest: α_T·T·V·dp/dt gives 300.91047 K. |Δ| = 4.7e-4 K against 300.910, so it passes. The α_T = 0 limit
     gives exactly 300 K.
   - (iii) Rule: |T − 300.910 K| ≤ 1e-3 K.
3. **G-RUNG-41's per-species balance (1e-9 relative).**
   - (i) Defect PD-140 (escaped CO₂ dropped): initial 0, generated 1 mol, retained 0.7, escaped 0.3 but unbooked. The
     residual is 0.3 relative, so it fails.
   - (ii) Honest solvent route: initial 1 mol, 0.9 evaporated (escaped), 0.1 retained, nothing generated or consumed.
     The new form's residual is 0, so it passes. The old form, generated = retained + escaped, gave 0 against 1.0 (a
     residual of 1) and so failed correct code; that is the defect fixed.
   - (iii) Rule: |initial + generated − consumed − retained − escaped| ≤ 1e-9·scale, per species.
4. **GF-70 (G-RUNG-53, 1e-6 relative against the closed form at the recorded root).**
   - (i) Defects:
     - a pure-shear modulus in the slot (0.413239) is off 0.445 from G₁₃ and 4.08 from G₃₁;
     - PD-411 (G₀/J for G₁₃) is off 0.891;
     - the unrotated 0.745198 reported for the rotated state is off 0.287;
     - R = 8.314 is off 5.6e-5.

     All fail.
   - (ii) Honest: the analytic tangent matches its closed form to ≤ 1e-12 relative (the FD check agrees to 1e-9), so
     it passes. Before this fix, honest code compared with the printed 0.08128 was off 8.4e-6 and failed; that is the
     defect fixed.
   - (iii) Rule: |G − G_closed(J_recorded, R_App.E)| ≤ 1e-6·G_closed for each modulus.
5. **CG0-05 (ii), split, with PD-505 (1e-10 each).**
   - (i) Defects:
     - PD-505 passes (i) (residuals 0, 0, 0) and the old summed form (0), but gives Wegscheider −0.405465 and Hess
       +0.405465, so both new checks fail;
     - PD-01 gives Wegscheider −0.405465 (fails) and Hess 0.
   - (ii) Honest: Gibbs-derived rates from species potentials give Wegscheider 0, Hess 0 and (i) 0, so they pass.
     Computed, python3.
   - (iii) Rule: |Σⱼ wⱼ ln((k_f,j/k_r,j)/Πᵢ(c°ᵢ)^νᵢⱼ)| ≤ 1e-10 and |Σⱼ wⱼ Δ_rG°ⱼ/RT| ≤ 1e-10 for every basis vector w
     of ker N.
6. **CG0-06 (c) ensemble pair and shift invariance.**
   - (i) Defects:
     - testing G on the fixed-V step gives ΔG = +218.471 J, above τ = 1.69e-7 J, so it fails;
     - testing A on the fixed-p step gives ΔA = +271.969 J, above 1.81e-7 J, so it fails;
     - absolute subtraction after the shifts hides a +1e-6 J increase (1,980 of 2,000) or invents an increase (441 of
       2,000).
   - (ii) Honest, relative form:
     - ΔA_V = −4.28993 J ≤ τ, which passes with A;
     - ΔG_p = −5.18667 J ≤ τ, which passes with G;
     - the verdicts are identical after +1e12 J and an element-consistent shift, since the shift cancels algebraically
       before rounding.
   - (iii) Rule: per step Φ(cₙ₊₁) − Φ(cₙ) ≤ τ_abs + τ_rel·RT·Σᵢnᵢ, with Φ formed relative to the reference state.
7. **`MobileSpecies.amount` (-11).** This adds no test; it makes G-DUR-50 (d) decidable.
   - (i) Defect: a hydrolysis fixture's species held in kg and converted through atomic-weight intervals (C
     [12.0096, 12.0116], H [1.00784, 1.00811]) has about 1e-4 relative width. A 1e-12 balance can then be neither
     passed nor failed.
   - (ii) Honest: booked in mol (1.0 mmol ester, 0.5 mmol water, extent 0.2 mmol), the balance closes exactly.
   - (iii) Rule: G-DUR-50 (d)'s 1e-12 relative per species, as written.

## 4. Counts affected (for the consolidation pass)

- App. K: +1 PD row (PD-505). The PD family count and any App. K summary that totals planted defects go up by one.
- GF-77 now has six known answers: the in-text count in §20A.6 was edited from "five" to "six". That is a content
  count, not a register summary.
- No new G, KILL, OPEN, INV, BET, BD, ADR or NL IDs; no §50–§53 register rows added; no bead or edge changes.
- Checker after my edits: `check_plan_ids` defined count rises by 1 for PD-505 (other integrators' IDs also land);
  undefined = 21 (the known provenance aliases, unchanged); dup_in_K = 0; beads 258, edges 673, cycles 0,
  topo_order_violations 0. `check_beads_dag` exits 0 with `ALL OK`. `r3x_coverage` and `r6x_coverage` report 0
  missing.

## 5. Cross-integrator notes

- **F-SCI-B (R7-agy_1-14, G-RUNG-50).** Under rule 1, G-RUNG-50's R-dependent numbers are mine to recompute. They
  need no change: 2.010 / 3.754 MPa and Π = 0.09406 / 0.37108 / 0.66392 / 1.71118 MPa all match exact SI R. The
  Π·v₁/RT values (0.00382, 0.01508, 0.02698, 0.06953) do not depend on R; they equal ν_eV₁(…). Their "Π·v₁/RT →
  Π·V₁/RT" case fix is F-SCI-B's.
- **F-SCI-B (R7-agy_1-07, BD-353).** BD-353's property test reads "per-species mass closes across reservoirs to 1e-12
  … with no booked reaction". That is still correct, since nothing reacts. If F-SCI-B edits BD-353 for GF-72, it may
  write "amount" to match §16.4's `InventoryAmount`. I left the row alone to avoid a concurrent edit.
- **Consolidation.** GF-77's other printed answers are rounded too. Their rounding uses at most 0.55 of the 10⁻³ K
  tolerance ((a): 227.35755 printed 227.357), so they pass. If a later round tightens that tolerance, apply GF-70's
  "against the closed form" rule there as well.
- No §50 phase columns were touched (rule 11). No refusal codes were added or edited.

PASS R7-FIX F-SCI-A DONE

## Final re-verification

Script (rerun after the other integrators finish):
`python3 -I /var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/F-SCI-A/verify_edits.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
(run from `/Users/jemanuel/projects/franken_chemistry`). It checks that each of my 34 edited strings occurs exactly
once in the plan and that none of the 13 replaced strings survives.

Output against the current plan:

```
checked 34 present and 13 absent; problems: 0
```

No edit was missing, so nothing was reapplied.

PASS R7-FIX F-SCI-A REVERIFIED
