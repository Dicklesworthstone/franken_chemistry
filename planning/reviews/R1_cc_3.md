# R1 review, pane cc_3: physical chemistry, polymer and materials science

| Field | Value |
|---|---|
| Reviewer | cc_3 (Claude family), fresh eyes, no prior context |
| Marching order | `planning/brenner/intake/MO-07-plan-review-R1.md`, row cc_3 |
| Plan reviewed | `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, v0.1 draft, 8,799 lines, 905,046 bytes (`wc -l -c`) |
| Read in full | Part 0 §0.1–0.4; §2; §1.5–1.6; §5; Part II §8–§11; Part III §12–§21; Part IV §22–§28 (§29 skimmed); Part V §30–§36; Part VI §37.0–37.1, §38–§40; Part VIII §48.3–§48.6; App. A (chemistry entries), App. E (all), App. K (GF, PROT) |
| Not reviewed | Part VII (substrate), Part IX (placeholder), App. B–D and F–J beyond spot checks |
| Arithmetic | Every recomputed number is shown below. Scripts are in the session scratchpad (`c1.py` … `c8.py`) and were run with `python3 -I` (scipy 1.x) |
| External checks | Three web searches (ISO 1856 scope; ASTM D3574 Test M; ASTM E1640 convention), cited where used. Everything else external is marked **[U]** |

Line numbers below refer to the plan at the size above. Diffs quote the current text exactly. Where two findings touch
the same paragraph, one hunk carries both and the other finding says so.

---

## 1. Verdict

The plan's physical chemistry is sound in most of what it states, and its epistemic fences are the right ones. Of
about 90 numbers I recomputed, every one reproduces except two small rounding differences: the Arrhenius
extrapolations, the zero-failure and exact-binomial sample sizes, the C141 two-channel world, the Kendall power
arithmetic, both formulator worked examples, the rubber-elasticity strand densities, the contact temperatures, the MD
budgets and the WLF offsets. The defects are of three kinds. (a) Network-statistics definitions that a fresh agent
would implement wrongly: the Macosko–Miller and Flory–Stockmayer averages are written as mass-weighted, and ν_e is
defined as a junction count but used as a strand density. (b) Physics a closed form hides: the J-A "5–10 min of
buffering at 50–100 W/m²" ignores conduction through the low-k foam and cannot be reached with the plan's own inputs.
(c) Missing mechanisms and wrong standards. J-B's coating state has no oxidation or light channel and no surface
state, though matting, slip additives and cleaners drive much real "turned sticky" behaviour. J-A's compression set is
keyed to the rubber standard ISO 815-1 and the PE-foam standard ISO 7214, not to the flexible-PU-foam standard ISO
1856 or ASTM D3574. **The single most important change is to complete J-B's state model.** It needs an oxidation
channel with a light-exposure card and segment kind (R1-cc_3-05), and a surface state for matting, slip-additive and
cleaner effects (R1-cc_3-06). Without them the months-12–36 measurement campaigns, the plan's binding constraint,
would be designed against an incomplete hypothesis set, and NULL-R would steer toward ether polyols on hydrolysis
grounds alone. The most important correctness fix in code is R1-cc_3-01 (group-fraction weighting).

---

## 2. Findings table

| id | severity | section | one-line problem | one-line fix |
|---|---|---|---|---|
| R1-cc_3-01 | high | §15.2; App. E.1–E.2; App. A; §48.3 CG0-11 | Macosko–Miller and gel-point "distributions … sum over weight fractions"; mass weighting gives a 7% (B3) or 25% (B2) wrong gel point and a 5.4× wrong w_sol, worse than the PD-20 defect and uncaught by it | Define group fractions a_f = f·N_f/Σf·N_f and f_w = Σf·a_f; mass fractions only in the w_sol sum; add a mass-weighting planted defect |
| R1-cc_3-02 | high | §15.2; App. E.2–E.3 | ν_e is "junctions with ≥ 3 paths" but is used as a strand density (G = ν_eRT, M_c = ρ/ν_e); the phantom form (1 − 2/f) assumes a perfect network; trapped entanglements are absent, so the bracket can sit below reality | Output μ_e (junctions) and ν_e (strands); G_ph = (ν_e − μ_e)RT; add a trapped-entanglement member (Langley/Dossin–Graessley) to the ModelBracket |
| R1-cc_3-03 | high | §16.3; §38.0; §38.1; App. E.12 | "30 kJ/m² lasts 300–600 s at 50–100 W/m²" is a capacity quotient; with k = 0.035 W/m·K the melt front carries 100 W/m² for only 22–35 s and 50 W/m² for 90–139 s | Replace with the conduction-limited (Neumann) result; add a Neumann fixture GF-11; say that k_eff decides sustained absorption too |
| R1-cc_3-04 | high | §23.3; §38.5; §38.6; §30.5; §8.3; OPEN-ID-02 | The J-A foam compression set uses ISO 815-1 (rubber) or ISO 7214 (PE foam) keys; flexible PU foam is ISO 1856 or ASTM D3574 Test D, on an original-thickness basis (a 1.1–4× difference at 90–25% strain) | Add PROT-CS-04 (ISO 1856 / D3574-D) with `compression_set_iso1856`; make it J-A-04's key; store the exact basis conversion |
| R1-cc_3-05 | high | §23.3; §24.2; §39.3; §39.6; §39.8; §8.3 | No light-exposure card or `Irradiance` segment kind, yet §39.8's plan cites a "light-only" arm. No thermo- or photo-oxidation channel, so the ether polyol family looks safe because only hydrolysis is modelled | Add PROT-AGE-06 (xenon arc, dark control) and `SegmentKind::Irradiance`; tag the scission source; add an ether-oxidation mechanism card with OIT and carbonyl markers |
| R1-cc_3-06 | high | §39.2 `CoatingState`; §39.6; §8.3 | §39.6 uses a "surface" state that `CoatingState` lacks. Matting-texture burnishing, slip-additive depletion by alcohol cleaners, additive bloom and substrate-side plasticiser migration are absent | Add `surface: SurfaceState`, cleaner and substrate migrant sources, mechanism rows and PROT-SURF-01 (measured only) |
| R1-cc_3-07 | medium | §38.3; §38.6 | Missing J-A loss routes: capsule damage in the foaming exotherm, core loss through the shell, dynamic fatigue (height and hardness loss), loaded-contact thermal properties, volume-limited nucleation | Add failure-mode rows and an isothermal-induction segment to PROT-DSC-02 |
| R1-cc_3-08 | medium | §36.1; §36 workflow table | TTS has no vertical shift b_T (16% over 30→80 °C), and no refusal for a first-order transition (PCM melting, PCL or PTMO soft-segment melting) inside the shift window; Prony input is "master curve" only | Declare b_T; refuse a first-order transition in the window; admit single-temperature cards |
| R1-cc_3-09 | medium | §9.6; INV-DUR-05; G-DUR-04 | "≥ 59 units" is sufficient only with zero failures; 1, 2 or 3 failures need 93, 124 or 153 units, and 1 failure in 59 bounds the rate only at 7.8% | State the failure-count rule; add a planted case (59 units with 1 failure must be refused) |
| R1-cc_3-10 | medium | §8.3; §30.5 | Probe-tack keys lack temperature, RH, probe geometry, probe finish, film thickness and substrate. DMA keys lack film support and thickness, and foam pre-compression. Contact keys lack compressive strain | Add the axes so containment refuses incomplete queries |
| R1-cc_3-11 | low | §9.5; §15.3; §39.1; §16.5; §8.2 | Label errors: the C141 constructed case is printed as universal; "governed by the glass transition" (an inference) is labelled FACT; the Dahlquist attribution is labelled FACT; two transitions in PU are labelled HYPOTHESIS against the plan's own two-Tg FACT | Relabel as given |
| R1-cc_3-12 | low | §16.1 vs App. E.9 | φ is "solid fraction in faces" in §16.1 but "in struts" in E.9 (Gibson–Ashby: edges); the endpoint fixture cannot tell them apart; the swap gives 3.5× at ρ*/ρ_s = 0.05 | Use the E.9 definition; add a swap planted defect |
| R1-cc_3-13 | low | §8.3; App. A | "Plastazote ISO 7214 / 8067 B / 8301" lists the datasheet's tear-strength and thermal-resistance standards as if they were compression-set methods | Compression set: ISO 7214 only |
| R1-cc_3-14 | low | OPEN-ID-05; §30.6 row 2 | The ASTM E1640 convention is decidable: the standard assigns the extrapolated onset of the E′ decrease | Close OPEN-ID-05 with that default (the row is still not an anchor) |
| R1-cc_3-15 | low | §12.2 W4; §40.4 | "≥ 1 s … 7.5–8.2 decades beyond one run" mixes C107's 0.16 s and 1–5 ns with the plan's 0.046–0.46 ns runs; on the plan's own figures the gap is 8.5–9.5 decades | Restate on one basis |
| R1-cc_3-16 | low | §15.1; CG0-11 | §15.1 constants (56,100; 4,202; 9.01) differ from PU-CONV-1 (56,105; 4,201.7; 9.008), which G-DATA-15 needs bit-identical; "exact rational gel point" is irrational in general | Cite PU-CONV-1; make p_c² exact and the root an enclosure |
| R1-cc_3-17 | low | §31.6 | The CO₂ loss assumes complete water conversion at index 90 (interval 3.57–4.40 pphp), and the reaction is written unbalanced; "PE" means polyester in example A and a polyether-type triol in example B | Label the assumption and carry the interval; balance the equation; spell out the polyol class |

Counts: critical 0, high 6, medium 4, low 7.

---

## 3. Revisions in full

### R1-cc_3-01 (high): group-fraction, not mass-fraction, weighting in the network recursion

**Analysis.** In Flory–Stockmayer and Macosko–Miller theory for mixtures, each functionality class is weighted by the
fraction of *reactive groups* it carries, a_f = f·N_f / Σ f·N_f (N_f = moles of f-functional molecules). The
"weight-average" functionality is defined from these group fractions, f_w = Σ f²N_f / Σ fN_f = Σ f·a_f [U, standard
texts]. Mass fractions enter only the final sol sum, w_sol = Σᵢ wᵢ·P(F^out)^{fᵢ}. §15.2 (line 1822) says
"distributions of f and g sum over weight fractions". E.2 (line 7342) and the glossary (lines 7020, 7023) say
"weight-average" without defining it, which invites mass weighting. The planted defect PD-20 tests only number
averages.

**Recomputed on the plan's own recipe (§31.5, example A).** OH equivalents: diol 0.139738 (f = 2), triol 0.058818
(f = 3), water 0.006661 (f = 2); Σ = 0.205217; r = 1/1.05 = 0.95238.

- Group fraction a₃ = 0.058818/0.205217 = 0.2866, so f_w = 2 + 0.2866 = **2.2866**. Number average f_n = 0.205217 /
  (0.139738/2 + 0.058818/3 + 0.006661/2) = 0.205217/0.0928055 = **2.2113**. Mass-weighted (70.06 g at f = 2, 10 g
  at f = 3) "f" = (2·70.06 + 3·10)/80.06 = **2.1249**.
- B = HDI trimer, g = 3: p_A,c = 1/√(r(f_w − 1)(g − 1)) = 1/√(0.95238 · 1.2866 · 2) = **0.6388** (correct). Mass
  weighting gives 0.6832 (+7%); the number average (PD-20) gives 0.6584.
- J0-network's own case (diol + triol + diisocyanate, g = 2; B mass from an IPDI-like EW of 111.1 g/eq): p_A,c = 0.9034
  (correct) against 0.9661 (mass). Ideal w_sol at full OH conversion (p_A = 1, p_B = 0.952) is **0.028** (correct)
  against **0.151** (mass), 5.4× too high. At p_A = 0.95 the correct network has gelled, with w_sol = 0.306; mass
  weighting reports no gel (w_sol = 1). (Script `c7.py`; the recursion is the plan's own, with a_f as the weights.)

The mass-weighted error is larger than PD-20's and lies on the other side of the correct value, so PD-20 cannot catch
it. G-RUNG-03's "recursion within the kMC CI" would catch it, but only from M2, while the minimal recursion ships at
M1 (ADR-016.3). The SR1b outputs are J-B's decisive slots (§12.7), so this is high.

```diff
@@ §15.2 Models (line 1815)
-- **Flory–Stockmayer gel point.** For A_f + B_g step growth with stoichiometric ratio r = N_A/N_B ≤ 1, gelation
-  occurs at p_A,c = 1 / √(r (f_w − 1)(g_w − 1)), with **weight-average** functionalities. Using number averages is
-  the planted defect of G-VV-CG0-11. The arithmetic is exact rational where inputs are (C0), and the root carries an
-  interval enclosure. The colour is still `Estimated`: the gel point is a model output, not an enclosure of a
-  measured quantity (D-005).
-- **Macosko–Miller recursion.** For each group type, P(F_out) is the probability that a path leaving that group is
-  finite. For A_f + B_g: P(F_A^out) = p_A·P(F_B^out)^(g−1) + (1 − p_A) and P(F_B^out) = p_B·P(F_A^out)^(f−1) +
-  (1 − p_B), with p_B = r·p_A; distributions of f and g sum over weight fractions. Then
-  w_sol = Σᵢ wᵢ·P(F_out)^(fᵢ), and ν_e counts junctions with ≥ 3 paths to infinity. Roots are solved with
-  `fs_math::det` and enclosed with fs-ivl (C1).
+- **Flory–Stockmayer gel point.** For A_f + B_g step growth with stoichiometric ratio r = N_A/N_B ≤ 1 (N = moles of
+  groups), gelation occurs at p_A,c = 1 / √(r (f_w − 1)(g_w − 1)). Here f_w is the **group-weighted** ("weight-average")
+  functionality, f_w = Σ_f f·a_f with a_f = f·N_f / Σ_f f·N_f the fraction of A groups carried by f-functional
+  molecules (N_f in moles of molecules); g_w likewise. Mass fractions never enter f_w. Two planted defects of
+  G-VV-CG0-11: number averages (PD-20), and mass-fraction weighting (PD-20b; §31.5's recipe with a diisocyanate gives
+  p_A,c = 0.9661 instead of 0.9034). p_A,c² is exact rational where the inputs are (C0); the root carries an interval
+  enclosure. The colour is still `Estimated`: the gel point is a model output, not an enclosure of a measured
+  quantity (D-005).
+- **Macosko–Miller recursion.** For each group type, P(F_out) is the probability that a path leaving that group is
+  finite. For A_f + B_g: P(F_A^out) = p_A·Σ_g b_g·P(F_B^out)^(g−1) + (1 − p_A) and P(F_B^out) = p_B·Σ_f a_f·P(F_A^out)^(f−1)
+  + (1 − p_B), with p_B = r·p_A and a_f, b_g the **group** fractions defined above. Mass fractions enter only the sol
+  sum: w_sol = Σᵢ wᵢ·P(F_X^out)^(fᵢ) over species i, with wᵢ the mass fraction of species i and X its group type. The
+  same recursion gives μ_e (elastically effective junctions: sites with ≥ 3 paths to infinity) and ν_e (elastically
+  effective strands, ν_e = Σ_{m≥3} (m/2)·[X_m], X_m being junctions with exactly m infinite paths); see §15.2's
+  plateau bracket. Roots are solved with `fs_math::det` and enclosed with fs-ivl (C1).
@@ App. E.1 (line 7335)
 **E.1 Flory–Stockmayer gel point.** p_A,c = 1 / √( r (f_w − 1)(g_w − 1) ), r = N_A / N_B ≤ 1. p_A,c: critical
-conversion of A groups [–]; N_A, N_B: moles of A and B groups; f_w, g_w: weight-average functionalities [–].
+conversion of A groups [–]; N_A, N_B: moles of A and B groups; f_w = Σ f·a_f, a_f = f·N_f/Σ f·N_f (group fractions,
+never mass fractions), g_w likewise [–].
@@ App. E.2 (line 7340)
 **E.2 Macosko–Miller recursion.** For A_f + B_g with p_B = r·p_A, the probabilities that a path out of a group is
-finite: P(F_A^out) = p_A·P(F_B^out)^(g−1) + (1 − p_A) and P(F_B^out) = p_B·P(F_A^out)^(f−1) + (1 − p_B). Then w_sol =
-Σᵢ wᵢ·P(F_out)^(fᵢ) over monomer weight fractions wᵢ, and ν_e counts junctions with ≥ 3 paths to infinity. *Validity:*
+finite: P(F_A^out) = p_A·Σ b_g·P(F_B^out)^(g−1) + (1 − p_A) and P(F_B^out) = p_B·Σ a_f·P(F_A^out)^(f−1) + (1 − p_B),
+with a_f, b_g group fractions (E.1). Then w_sol = Σᵢ wᵢ·P(F_X^out)^(fᵢ) over species mass fractions wᵢ; μ_e counts
+junctions with ≥ 3 paths to infinity and ν_e = Σ_{m≥3}(m/2)·[X_m] counts elastically effective strands. *Validity:*
@@ §48.3 CG0-11 (line 6042)
-| CG0-11 | Network and gel identities | `fchem-rung-network` | Exact rational gel point; w_sol ∈ [0, 1], = 1 below p_c, continuous at p_c; ν_e ≥ 0; Macosko–Miller inside the kinetic-MC CI | PD-20 number-average functionality in place of weight-average | Flory–Stockmayer closed form | M2 |
+| CG0-11 | Network and gel identities | `fchem-rung-network` | Exact rational p_c² with an interval-enclosed root; w_sol ∈ [0, 1], = 1 below p_c, continuous at p_c; 0 ≤ μ_e ≤ ν_e; Macosko–Miller inside the kinetic-MC CI | PD-20 number-average functionality; PD-20b mass-fraction weighting of f and g (§15.2 recipe: p_A,c 0.9661 against 0.9034) | Flory–Stockmayer closed form with group-fraction f_w | M1 (closed forms, with the minimal rung); M2 (kMC CI) |
@@ App. A (lines 7020, 7023)
-| **Functionality (f)**⁺ | Reactive groups per molecule. The gel point uses weight-average f_w; using the number average is planted defect G-VV-CG0-11. |
-| **Gel point**⁺ | The conversion at which an infinite network first forms; Flory–Stockmayer gives it from weight-average functionalities and the stoichiometric ratio r (App. E.1). |
+| **Functionality (f)**⁺ | Reactive groups per molecule. The gel point uses the group-weighted f_w = Σ f·a_f (a_f = fraction of groups on f-functional molecules); number averages (PD-20) and mass-fraction weighting (PD-20b) are planted defects of G-VV-CG0-11. |
+| **Gel point**⁺ | The conversion at which an infinite network first forms; Flory–Stockmayer gives it from group-weighted functionalities and the stoichiometric ratio r (App. E.1). |
```

PD-20b needs a row in App. K's PD index and in §48.3; the PD count becomes 64.

### R1-cc_3-02 (high): strands against junctions, the imperfect-network phantom modulus, trapped entanglements

**Analysis.** §15.2 and E.2 define ν_e as "junctions with ≥ 3 paths to infinity", which is μ_e in Macosko–Miller and
Flory notation. E.3 then uses ν_e as a strand density: G_aff = ν_eRT and M_c = ρ/ν_e. A fresh agent following E.2
under-counts strands by m/2 (1.5× for trifunctional junctions, 2× for tetrafunctional), so G_aff is 1.5–2× too low
and M_c 1.5–2× too high. Check for a perfect trifunctional network: μ = 2ν/3, so ν − μ = ν/3 = (1 − 2/3)ν, the plan's
phantom form. Using μ in place of ν gives G_aff = (2/3)νRT. Two further physics points:

1. (1 − 2/f)·ν_eRT holds for a *perfect* network of uniform f. Macosko–Miller networks are imperfect: they have mixed
   m = 3, 4, … junctions, dangling ends and sol. The general phantom result is G_ph = (ν_e − μ_e)RT, which the
   recursion supplies directly [U, Flory 1977; Macosko & Miller 1976].
2. Trapped entanglements. For long-polyol strands (M_c ≳ M_e), the modulus has a trapped-entanglement term,
   G = (ν_e − h·μ_e)RT + G_N⁰·T_e with 0 ≤ h ≤ 1 and T_e the Langley trapping factor (itself from P(F^out)). That term
   can put a measured G *above* the affine end [U, Langley 1968; Dossin & Graessley 1979]. PPG and PTMO entanglement
   masses of roughly 2–3 kg/mol are [U]. The plan already says the bracket is not a physical bound (§12.3). As
   written, though, [phantom, affine] does not span even the ideal-model space, so K1 (BET-01) could fail for a known,
   avoidable reason.

The ν_e sentence itself is replaced in the R1-cc_3-01 hunk. This hunk covers the plateau bracket and E.3.

```diff
@@ §15.2 Plateau-modulus bracket (line 1827)
-- **Plateau-modulus bracket.** Affine G = ν_e·R·T; phantom G = (1 − 2/f)·ν_e·R·T. E = 3G holds only under an
-  incompressible, isotropic, elastic idealization; it is not a conversion for a dissipative film measured at another
-  frequency (ADJ_cod1 check 4). Fixture GF-05 (corrected to νRT, DR-X4-12): G = 1 MPa at 300 K needs
-  ν = 400.9 mol/m³.
+- **Plateau-modulus bracket.** Three members, each from the same recursion: affine G = ν_e·R·T; phantom
+  G = (ν_e − μ_e)·R·T, which reduces to (1 − 2/f)·ν_e·R·T only for a perfect network of uniform f; and
+  trapped-entanglement G = (ν_e − h·μ_e)·R·T + G_N⁰·T_e (0 ≤ h ≤ 1, T_e the Langley trapping factor from P(F^out),
+  G_N⁰ the precursor's entanglement plateau, a SeedPrior slot [U]). ν_e is a strand density and μ_e a junction
+  density, both in mol/m³; reporting a junction count as ν_e is planted defect PD-20c (G low by m/2). E = 3G holds
+  only under an incompressible, isotropic, elastic idealization; it is not a conversion for a dissipative film
+  measured at another frequency (ADJ_cod1 check 4). Fixture GF-05 (corrected to νRT, DR-X4-12): G = 1 MPa at 300 K
+  needs ν = 400.9 mol/m³ of strands.
@@ App. E.3 (line 7346)
-**E.3 Strand density and plateau modulus.** G_aff = ν_e·R·T; G_ph = (1 − 2/f)·ν_e·R·T; M_c = ρ/ν_e; E = 3G only for an
+**E.3 Strand density and plateau modulus.** G_aff = ν_e·R·T; G_ph = (ν_e − μ_e)·R·T (= (1 − 2/f)·ν_e·R·T for a perfect
+uniform-f network); G_trap = (ν_e − h·μ_e)·R·T + G_N⁰·T_e; ν_e strands, μ_e junctions; M_c = ρ/ν_e; E = 3G only for an
```

### R1-cc_3-03 (high): sustained PCM absorption is conduction-limited, not capacity-limited

**Analysis.** §16.3, §38.0, §38.1 and E.12 divide the latent capacity (30 kJ/m²) by a stipulated body heat flux
(50–100 W/m²) and get 300–600 s, "5–10 min" of buffering. The capacity itself is correct: 0.01 m × 50 kg/m³ × 0.30 ×
200 kJ/kg = 30 kJ/m². But heat reaches the PCM only by conduction through the foam, at the plan's k = 0.035 W/(m·K).
With the skin side held at T_m + ΔT and the PCM at its melting point, the one-phase Neumann (Stefan) solution
applies [U, Carslaw & Jaeger]. This is the same family as the plan's own CG1-03 oracle.

Inputs from §38.1: k = 0.035 W/(m·K), ρc_p = 50 × 1,500 = 75,000 J/(m³·K), latent per volume ρ·w·L = 3.0 MJ/m³,
α = k/ρc_p = 4.67×10⁻⁷ m²/s. ΔT = T_skin − T_m = 4–6 K (skin 34 °C; GF-02a's PCM melts at 26–30 °C).

| ΔT | Ste = ρc_pΔT/(ρwL) | λ, from λe^{λ²}erf λ = Ste/√π | surface flux q(t) = kΔT/(√(παt)·erf λ) | q ≥ 100 W/m² until | q ≥ 50 W/m² until | q at 300 s / 600 s | time to melt 1 cm, (d/2λ)²/α |
|---|---|---|---|---|---|---|---|
| 4 K | 0.10 | 0.2200 | 473/√t W/m² | 22 s | 90 s | 27 / 19 W/m² | 1,107 s |
| 6 K | 0.15 | 0.2674 | 589/√t W/m² | 35 s | 139 s | 34 / 24 W/m² | 749 s |

(Script `c8.py`.) A constant-temperature skin boundary is the *most favourable* drive. Real skin has finite
effusivity and perfusion, which lowers the flux. Under a fixed-flux framing, the interface would have to rise above
skin temperature to push 50 W/m² through a melted 1 cm layer: ΔT = q·d/k = 50 × 0.01/0.035 = 14 K. So the layer does
absorb its 30 kJ/m², but over 12–18 min at a flux falling from about 100 to about 20 W/m²; it does not hold 50–100
W/m² for 5–10 min. The design consequence is substantive: k_eff is co-decisive for *sustained* absorption, not only
for initial touch. That favours a thin PCM-rich top layer or a conductive filler, and §16.2 notes the latter only for
contact temperature. The worker's fs-thermal enthalpy solver will compute this correctly. The fix is to the
HYPOTHESIS text, the E.12 worked number, and a fixture that pins the right expectation.

```diff
@@ §16.3 (line 1924)
 additive enthalpy and specific volume, no heat of mixing and one melting constituent (part-04:1857-1900). Latent
-capacity is a capacity limit, m_PCM × L (C077): a 1 cm layer at 50 kg/m³ with 30 wt % PCM and L = 200 kJ/kg holds
-30 kJ/m², or 300–600 s at a stipulated 50–100 W/m² (DR-X3-15).
+capacity is a capacity limit, m_PCM × L (C077): a 1 cm layer at 50 kg/m³ with 30 wt % PCM and L = 200 kJ/kg holds
+30 kJ/m². The rate at which it can be used is conduction-limited, not capacity-limited. With k = 0.035 W/(m·K) and
+the skin 4–6 K above T_m, the one-phase Neumann solution gives q(t) ≈ 470–590/√t W/m²: 100 W/m² for only 22–35 s,
+50 W/m² for 90–139 s, and the whole 1 cm melts in 750–1,100 s at a falling flux (GF-11). The quotient "300–600 s at
+50–100 W/m²" (DR-X3-15) is therefore not attainable at that k_eff, and k_eff is co-decisive for sustained absorption.
@@ §38.0 (line 4482)
-| Instantaneous touch benefit of PCM | Under 1 K in a semi-infinite Fermi estimate; sustained buffering 5–10 min | **HYPOTHESIS** ([U] inputs) | B2 §2.6 β5 |
+| Instantaneous touch benefit of PCM | Under 1 K in a semi-infinite Fermi estimate; sustained absorption conduction-limited (≈ 470–590/√t W/m² at k = 0.035 W/(m·K), ΔT = 4–6 K; full 1 cm layer in 12–18 min) | **HYPOTHESIS** ([U] inputs) | B2 §2.6 β5; GF-11 |
@@ §38.1 (line 4498)
 T_c ≈ 33.6 °C. Adding 30 wt% PCM with L = 200 kJ/kg over a 4 K window raises e_f to ≈ 170 and gives T_c ≈ 32.8 °C:
-under 1 K of instantaneous benefit. A 1 cm surface layer holds 30 kJ/m², which lasts 5–10 min against 50–100 W/m² of
-body heat flux. **Falsifier:** a measured contact-temperature drop > 3 K at matched loading (B2 β5).
+under 1 K of instantaneous benefit. A 1 cm surface layer holds 30 kJ/m², but conduction through the melted foam
+limits uptake to about 470–590/√t W/m² for ΔT = 4–6 K above T_m: it sustains 50 W/m² for about 1.5–2.3 min and needs
+12–18 min to melt fully (Neumann one-phase solution; GF-11). The apparent-heat-capacity effusivity above is valid only
+if the resulting T_c lies inside the declared melting window; otherwise the enthalpy solver decides. **Falsifiers:** a
+measured contact-temperature drop > 3 K at matched loading (B2 β5); a measured session heat-flux trace outside the
+Neumann band at the measured k_eff.
@@ App. E.12 (line 7397)
 φ_l the melt fraction from a measured h(T) chart. h [J·kg⁻¹], L [J·kg⁻¹]. Latent capacity per area: Q = ρ·d·w_PCM·L; 1
-cm at 50 kg·m⁻³, 30 wt %, 200 kJ·kg⁻¹ holds 30 kJ·m⁻², 300–600 s at 50–100 W·m⁻² (C077; DR-X3-15). *Validity
+cm at 50 kg·m⁻³, 30 wt %, 200 kJ·kg⁻¹ holds 30 kJ·m⁻² (C077). *Rate limit (Neumann, one phase):* s(t) = 2λ√(αt),
+λe^{λ²}erf λ = Ste/√π, Ste = ρc_pΔT/(ρw_PCM L), q(t) = kΔT/(√(παt)·erf λ); at k = 0.035, ρc_p = 7.5×10⁴, ΔT = 4–6 K:
+q ≈ 473–589/√t W·m⁻², full 1 cm in 1,107–749 s (GF-11; supersedes DR-X3-15's 300–600 s at 50–100 W·m⁻²). *Validity
@@ App. K, GF index (after the GF-10 row)
 | GF-10 | Equal-gap tests: margins alone cannot rank; VOI needs calibration | §27.4 |
+| GF-11 | Neumann one-phase PCM melt front: q(t) = kΔT/(√(παt)·erf λ); 473/√t W/m² at Ste = 0.10 and 589/√t at Ste = 0.15 (§38.1 inputs) | §16.3 (also §38.1, App. E.12) |
```

(The heading "GF — Known-answer fixtures (11)" becomes "(12)".)

### R1-cc_3-04 (high): J-A compression set uses the wrong standard family and basis

**Analysis.** ISO 815-1 is the compression-set standard for vulcanized or thermoplastic *rubber*. Its result is the
fraction of the applied deflection not recovered, (h₀ − h_r)/(h₀ − h_s). ISO 7214 is the *polyethylene*-foam test
standard (it is the method of the Plastazote pack). The flexible-PU-foam standards are ISO 1856, "Flexible cellular
polymeric materials — Determination of compression set" (current edition 2018, confirmed 2024), and ASTM D3574 Test
D. ISO 1856's scope covers latex and polyurethane foams over 2 mm thick, with method A at 70 °C, B at standard
temperature and C under specified conditions
([ISO 70213](https://www.iso.org/standard/70213.html); the clause-8 formula text was not read, **[U]**). D3574 Test D
reports against original thickness, C_t = (t₀ − t_f)/t₀ **[U, text not re-read]**; the plan itself records D3574's
90%, 70 °C, 22 h conditions (E094, line 4607). The plan knows all this: `compression_set_iso1856` is proposed in §30.5
with "enters only with a consumer", and J-A-04 is that consumer. Yet TASK-J-A-04-01, PROT-CS-01/02 and §38.6 key J-A
to ISO 815-1 or ISO 7214.

**The basis difference is exact and large.** CS_orig = (h₀ − h_r)/h₀ = CS_815 × ε, with ε = (h₀ − h_s)/h₀. For GF-03's
CS_815 = 0.3894: ε = 0.25 gives 0.0974, ε = 0.50 gives 0.1947 and ε = 0.90 gives 0.3505, a 1.1–4× difference. The
plan stores raw heights, so the conversion is exact, but only if the key and card say which basis was measured. ASTM
D3574 also has Test M, a recovery-time test aimed at viscoelastic foam (its procedure details differ between sources,
**[U]**; [D3574-16 sample](https://cdn.standards.iteh.ai/samples/96183/a17f4b5d3a0d44ec8fdd969c5d07c8d8/ASTM-D3574-16.pdf)).
It is the natural measured anchor for J-A's "slow recovery time within a window" counter-requirement (§38.5). The
§8.3 row also carries R1-cc_3-13's correction.

```diff
@@ §8.3 (line 1038)
-| Compression set | `compression_set_iso815_1`, `compression_set_iso7214`; `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` | **FACT.** The corpus pools methods today: Parker E3609 is ISO 815-1 method A, Plastazote ISO 7214 / 8067 B / 8301 (DR-X1-11). Plastazote recovery is 0.09 at 1,800 s and 0.04 at 86,400 s, so `recovery_time` is load-bearing (B4). **DESIGN.** Raw heights h0, hs, hr are stored so either basis computes. |
+| Compression set | `compression_set_iso815_1` (rubber), `compression_set_iso7214` (PE foam), `compression_set_iso1856` (flexible PU and latex foam; ASTM D3574 Test D maps here with `method_variant = astm_d3574_d`); `method_variant`, `basis`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` | **FACT.** The corpus pools methods today: Parker E3609 is ISO 815-1 method A; Plastazote's compression set is ISO 7214 (the pack's method field also lists ISO 8067 method B and ISO 8301, which are its tear and heat-flow-meter methods, `frankensim/data/matdb/seed-v1/zotefoams-plastazote-ld33-2026/properties.tsv:2`) (DR-X1-11). Plastazote recovery is 0.09 at 1,800 s and 0.04 at 86,400 s, so `recovery_time` is load-bearing (B4). **DESIGN.** Raw heights h0, hs, hr are stored, so either basis computes exactly: CS_orig = CS_815 × (h0 − hs)/h0. |
@@ OPEN-ID-02 (line 1117)
-| OPEN-ID-02 | PU-foam compression-set basis: original thickness vs (h0−hr)/(h0−hs) [U] (DR-X1-11) | **Default:** separate keys; raw heights stored |
+| OPEN-ID-02 | Confirm the ISO 1856:2018 clause-8 basis against the text (expected original thickness, (h0−hr)/h0, as for ASTM D3574 Test D) [U] (DR-X1-11) | **Default:** `compression_set_iso1856` with `basis = original_thickness`; raw heights stored; conversion to the ISO 815-1 basis is exact given strain |
@@ §23.3, after the PROT-CS-02 row (line 2623)
 | **Compression set, ISO 7214 family** | PROT-CS-02 · `load_unload` | `compression_set_iso7214` (same axes) | As PROT-CS-01 | As PROT-CS-01, its own convention | As PROT-CS-01. A separate key, so values can never pool (DR-X1-11) | M1 |
+| **Compression set, flexible PU foam (ISO 1856 / ASTM D3574 Test D family)** | PROT-CS-04 · `load_unload` | `compression_set_iso1856` (axes as PROT-CS-01 plus `basis`); `recovery_time_to_fraction`† for viscoelastic foam (D3574 Test M family [U]) | As PROT-CS-01 | CompressionSet{original_thickness}; recovery time to a declared height fraction | As PROT-CS-01; pooling with PROT-CS-01/-02 except by the exact basis conversion from stored raw heights | M1 (physical) |
@@ §23.5, J-A and J-B (line 2665)
 **J-A and J-B.** J-A needs PROT-TOUCH-01/02, PROT-DSC-02/03, PROT-DMA-01 (slow recovery near skin temperature),
-PROT-CS-01/02 and PROT-CFD-01. J-B needs PROT-DMA-01/02, PROT-DSC-01, PROT-TACK-01, PROT-AGE-01/03, PROT-SOL-01,
+PROT-CS-04 (PROT-CS-01/02 only for rubber or PE foils) and PROT-CFD-01. J-B needs PROT-DMA-01/02, PROT-DSC-01, PROT-TACK-01, PROT-AGE-01/03, PROT-SOL-01,
@@ §30.5 extension keys (line 3470)
-| `compression_set_iso1856` | Flexible-PU-foam constant-deflection set is commonly reported against original thickness, a different basis from ISO 815-1 [U] (X1 §3.7) | as the other compression-set keys, plus `basis = original_thickness`; OPEN-ID-02 |
+| `compression_set_iso1856` | Flexible-PU-foam constant-deflection set (ISO 1856; ASTM D3574 Test D) is reported against original thickness, a different basis from ISO 815-1 (X1 §3.7; OPEN-ID-02 for the clause text). Consumer: TASK-J-A-04-01 via PROT-CS-04 | as the other compression-set keys, plus `basis = original_thickness` |
@@ §38.5 (line 4586)
-| TASK-J-A-04-01 compression set | `compression_set_iso815_1 ≤ X` with all method axes. A physical-only answer is flagged `mechanism-incomplete`. | Recovery-time series declared |
+| TASK-J-A-04-01 compression set | `compression_set_iso1856 ≤ X` (PROT-CS-04) with all method axes and `basis`. A physical-only answer is flagged `mechanism-incomplete`. | Recovery-time series declared; recovery time to a declared height fraction within a window (viscoelastic foam) |
@@ §38.6 (line 4603)
-| PROT-CS-01/-02 compression set | `load_unload` | `compression_set_iso815_1` or `compression_set_iso7214` (never pooled; DR-X1-11) | `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` | `visco` recovery; GF-03 | M1 (physical) |
+| PROT-CS-04 compression set (flexible PU foam) | `load_unload` | `compression_set_iso1856` (never pooled with `_iso815_1` or `_iso7214` except by exact basis conversion; DR-X1-11) | `method_variant`, `basis`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature` | `visco` recovery; GF-03 (815-1 basis; × ε on the original-thickness basis) | M1 (physical) |
```

### R1-cc_3-05 (high): oxidation and light, the missing J-B degradation channel

**Analysis, from the plan's own text.**

- §39.8 step 2 of the honest measurement plan is "humidity-only / migrant-only / light-only factorial PROT-AGE-01,
  PROT-AGE-03" (line 4844). No light card exists: App. K lists PROT-AGE-01 to -05 (damp heat, dry heat, contact
  medium, cycling, dry-and-retest), and `SegmentKind` is "Thermal | Humid | Medium | Strain | Recovery | Cycle" (line
  2701).
- §39.4 stage 4 nonetheless promises "Ordered T, RH, medium and light segments" (line 4746).
- J-B-02 is green only if "the plan cited only existing protocol cards" (line 4896). So J-B-02 either fails on its own
  text or drops the light arm silently.
- The plan does recognise photo-oxidation as an open question: OPEN-DUR-01 (line 1385) and H004 (line 7744) both name
  a "dark vs light pair" discriminator, and PROT-SPEC-01 already tracks oxidation IR markers (line 2632). The gap is
  therefore specific. The discriminator the plan names has no card or segment kind to run it, and the state model has
  no oxidation channel for the ether family.

**Chemistry.**

1. Polyether soft segments (PPG, PTMO) are the classic thermo-oxidation-prone PU segments. Abstraction at the CH₂
   α to the ether oxygen gives hydroperoxides, then formate and ester products and chain scission, and the surface can
   turn sticky [U, standard degradation literature].
2. Photo-oxidation acts mainly at the surface. Aromatic (MDI, TDI) urethanes are far more photo-labile than aliphatic
   (HDI, IPDI) ones [U]. The plan already has surface-localised UV change in a poly(urethane-urea) (E097) and
   formulators' HALS/UVA (E087).

Polyol class therefore trades hydrolysis (ester) against oxidation (ether). NULL-R's rule "ester polyol in humid
service ranks worse" and §39.3's E041 ranking ("polycarbonate and polyether more hydrolysis-resistant") are
hydrolysis-only. A user who reads J-B's output could infer that ether is durable. The three-state model can hold
oxidative scission inside `network`, but its markers differ: carbonyl growth (which overlaps the ester band),
formate, and the oxidation-induction time by DSC, which ISO 11357-6 covers [U]. A light arm also needs radiant dose
and black-standard temperature as axes. `ExposureSegment.boundary` already carries "oxygen availability" (line 2703),
so the thermo-oxidation lane needs no new physics owner, only cards, markers and a segment kind.

```diff
@@ §23.3, after the aging-chamber row (line 2626)
 | **Humidity / thermal aging chamber** | PROT-AGE-01 damp heat ("85/85"-style [U]); PROT-AGE-02 dry heat; PROT-AGE-03 contact-medium exposure (artificial sebum card, OPEN-GYM-03); PROT-AGE-04 cycling; PROT-AGE-05 dry-and-retest, dry-control arm mandatory (E092; added for J-B-05, §39.7) · `isothermal_hold` | **No observable.** Produces a `StateCheckpoint`; always composed with a readout card | `fchem-durability` with three separate state variables (water uptake, irreversible scission, non-volatile migrant; C067); kinetics only via the bridge (ADR-010; D-007) | — | "Years" as an observable (INV-GYM-09); service equivalence (FCHEM-DUR-SERVICE-LIFE; MR47); extrapolation below the lowest tested temperature (C042) | M2 |
+| **Light exposure** | PROT-AGE-06 filtered xenon-arc exposure (InspiredBy ISO 4892-2 / ASTM G155 [U editions]), dark-control arm at matched specimen T and RH mandatory · `isothermal_hold` with `Irradiance` segments | **No observable.** Produces a `StateCheckpoint`; composed with PROT-TACK-01, PROT-DMA-01, PROT-SPEC-01 (carbonyl, formate) and PROT-SURF-01 | `fchem-durability`; scission tagged `oxidation` (R1-cc_3-05); no photochemical kinetics (measured markers only) | — | Any equivalence of radiant dose to field time (FCHEM-DUR-SERVICE-LIFE); a light claim without its dark control (FCHEM-DUR-NO-DARK-CONTROL) | M2 |
@@ §24.2 (line 2701)
-pub struct ExposureSegment { pub kind: SegmentKind,            // Thermal | Humid | Medium | Strain | Recovery | Cycle
+pub struct ExposureSegment { pub kind: SegmentKind,            // Thermal | Humid | Medium | Strain | Recovery | Cycle | Irradiance{band, W/m², filter, black_standard_T}
@@ §39.2 CoatingState (line 4709)
     water: MassFraction,                 // w: reversible plasticization; own sorption and diffusion kinetics
-    network: NetworkState,               // irreversible: hydrolysable-bond and acid concentrations, ν_e, w_sol
+    network: NetworkState,               // irreversible: hydrolysable-bond, acid and oxidizable-ether concentrations, ν_e, w_sol;
+                                         //   scission tagged by source {Hydrolysis, Oxidation, Unattributed}
     migrant: Vec<(MigrantRef, MassFraction)>, // c_m: sunscreen, insect repellent (DEET), sebum / oleic acid
@@ §39.3 (line 4730)
 "too weak and slow" to matter within 1 year at 60 °C (E096). E041's broader ranking (polycarbonate and polyether more
-hydrolysis-resistant) is [U].
+hydrolysis-resistant) is [U]. Hydrolysis resistance is not durability: polyether soft segments are the PU segments
+most prone to thermo- and photo-oxidation (α-ether CH₂ → hydroperoxide → scission) [U], and aromatic isocyanates
+photo-oxidize far faster than aliphatic ones [U]. Each family therefore carries both the hydrolysis and the oxidation
+mechanism cards, and NULL-R's hydrolysis rule never decides a pair on durability alone.
@@ §39.6 (line 4782)
-| Surface photo-oxidation | **HYPOTHESIS** (C071). Formulators add HALS/UVA (Tinuvin 292, 1130; E087); surface-localized UV change in a poly(urethane-urea) (E097). No light→tack source. | atlas card (IW-07), not a state variable | Dark against light at equal T and RH; ATR-FTIR depth profile | Refused; mechanism card only |
+| Surface photo-oxidation | **HYPOTHESIS** (C071). Formulators add HALS/UVA (Tinuvin 292, 1130; E087); surface-localized UV change in a poly(urethane-urea) (E097). No light→tack source. | `network` (scission tagged `Oxidation`) + `surface` | PROT-AGE-06 against its dark control at equal specimen T and RH; ATR-FTIR depth profile (carbonyl, formate) | MechanismDiscrimination from measured markers; no rate claim |
+| Thermo-oxidation of ether soft segments | **HYPOTHESIS** for soft-touch films [U]; well known for polyether PUs in general [U] | `network` (scission tagged `Oxidation`) | PROT-AGE-02 at two oxygen availabilities (air against N₂ boundary); oxidation-induction time by DSC (ISO 11357-6 family [U]); antioxidant depletion | MechanismDiscrimination; ether family only |
@@ §39.8 measurement plan (line 4844)
-    2  humidity-only / migrant-only / light-only factorial              PROT-AGE-01, PROT-AGE-03
+    2  humidity-only / migrant-only / light-only factorial              PROT-AGE-01, PROT-AGE-03, PROT-AGE-06 (+ dark control)
@@ §8.3 durability cards (line 1043)
-| Durability cards | any key above on a durability card | Required axes `skin_oil_exposure`, `sebum_condition_known`, `recovery_time`, `counterface_class`; `fchem-packs lint` refuses a card missing its endpoint contract's axes (G-ID-03) |
+| Durability cards | any key above on a durability card | Required axes `skin_oil_exposure`, `sebum_condition_known`, `recovery_time`, `counterface_class`, `radiant_dose_known`, `oxygen_availability`, `cleaner_exposure_known`; `fchem-packs lint` refuses a card missing its endpoint contract's axes (G-ID-03) |
```

App. K's PROT index gains PROT-AGE-06 (and PROT-SURF-01 from R1-cc_3-06; the count becomes 29). The refusal catalogue
gains FCHEM-DUR-NO-DARK-CONTROL.

### R1-cc_3-06 (high): the coating has no surface state

**Analysis.** §39.6 lists a chain "Surface liquid layer with unchanged bulk G′" whose State column says `surface`
(line 4784), and §16.4 emits a "surface-layer existence flag". `CoatingState` (lines 4707–4713) has no surface field,
so a fresh agent has nowhere to put either. Soft-touch haptics come mostly from the surface, not the bulk: matting
agents (silica, polymeric beads) set roughness and real contact area, and silicone or fluoro slip additives set
friction and surface energy [U, formulation practice]. The following routes to "it feels sticky" change the surface
with little or no change in bulk G′:

1. Burnishing or wear of the matting texture. Gloss rises and real contact area rises, so instrumental and perceived
   tack rise.
2. Depletion of the slip additive by wiping with alcohols. Hand-sanitiser ethanol and IPA cleaners are routine on
   handheld devices. Friction rises.
3. Bloom of additive, wax or oligomer, giving a greasy or tacky film. This overlaps the plan's sol-migration
   HYPOTHESIS, but its source is the additive package, not w_sol.
4. Alcohol or cleaner swelling that extracts sol and plasticiser.
5. Plasticiser migration from the substrate or from adjacent parts (PVC cables, rubber feet). The plan's 1-D
   migration model has its reservoir on the top surface only (§16.4, E.13).

Probe tack against a smooth probe is itself sensitive to roughness and confinement (R1-cc_3-10). The fix adds a state
slot, migrant sources and a measured-only surface readout card. A rub or wipe exposure fits the existing
`isothermal_hold` Expose stage with `medium` and `cycles` plus a declared rub load. If the reviewer of the kernel
ratchet judges that a rub cannot be expressed there, it becomes an OPEN, not an eighth kernel.

```diff
@@ §39.2 CoatingState (line 4710)
     migrant: Vec<(MigrantRef, MassFraction)>, // c_m: sunscreen, insect repellent (DEET), sebum / oleic acid
+                                         //   + alcohol cleaners (ethanol, IPA) and substrate-side plasticizer (source face declared)
+    surface: SurfaceState,               // roughness Sq/Sa and gloss (matting texture), slip-additive surface coverage,
+                                         //   surface-layer mass per area (bloom, exudate); measured or Unknown, never zero
     temperature: Temperature,
@@ §39.6, after the "Surface liquid layer" row (line 4784)
 | Surface liquid layer with unchanged bulk G′ | Open defeater (C068); surface-first ordering is a hypothesis (DR-X3-13) | surface | Bulk DMA plus surface extract on the same specimen | MechanismDiscrimination only |
+| Matting-texture burnishing (rising real contact area) | **HYPOTHESIS** [U]: gloss and contact area rise with wear | `surface` | PROT-SURF-01 roughness and gloss before and after a rub program; probe tack at matched roughness | Measured only |
+| Slip-additive depletion or additive bloom | **HYPOTHESIS** [U]: alcohol wiping removes silicone slip additives; additives bloom on ageing | `surface`, `migrant` | Water contact angle or ATR or XPS surface signal before and after cleaner wipes (PROT-AGE-07); friction coefficient | Measured only |
+| Substrate-side plasticizer migration | **HYPOTHESIS** [U] | `migrant` (source face = substrate) | Coated against uncoated-substrate control; extract of the coating after exposure | 1-D migration with the reservoir on the substrate face; Rank only |
@@ §23.3, after the Spectroscopy row (line 2632)
+| **Surface state [measured only]** | PROT-SURF-01 roughness (Sq, Sa), specular gloss (60°/85°), water contact angle, kinetic friction against a declared counterface · **no kernel** | `surface_roughness_sq`†, `specular_gloss_60`†, `water_contact_angle`†, `kinetic_friction_coefficient`† | Measured only | Declared instrument conventions | Every virtual run (FCHEM-PROT-KERNEL-CLOSED) | Measured ingest M2 |
+| **Wipe / rub with a cleaner** | PROT-AGE-07 · `isothermal_hold` (Expose{medium = cleaner, cycles} with a declared rub load and counterface) | **No observable**; composed with PROT-SURF-01 and PROT-TACK-01 | `fchem-durability` (`surface`, `migrant`) | — | Cycle count equated to use time (INV-DUR-06) | M2 |
```

### R1-cc_3-07 (medium): J-A loss-of-function routes the plan omits

**Analysis.** §38.3 has capacity exhaustion, supercooling, capsule rupture under compression (HYPOTHESIS), thermal
cycling, compression set, humid decay, cell gas and contact misfit. Five routes are missing, all [U] as to magnitude:

1. **Processing exotherm.** The capsules are dispersed before pMDI is added (§31.6 route) and so experience the foam's
   curing exotherm, far above T_m. The paraffin core expands by thermal expansion and by its volume change on melting,
   about 10–15% [U]. Shells can crack or become permeable before first use, and the capsules also perturb rise and
   cell opening. So `capsule_state` must be measured on excised foam, as Δh_measured/(w_core·Δh_core), not inherited
   from the capsule card.
2. **Core loss through the shell** (diffusion and evaporation) during hot storage or service, for example in a car:
   isothermal mass loss plus DSC before and after.
3. **Dynamic fatigue.** Height loss and hardness loss under repeated loading are the standard cushion-durability
   tests (ISO 3385; ASTM D3574 Test I [U]). They are distinct from static compression set.
4. **Loaded contact.** A body on a cushion compresses the contact zone by tens of percent, which raises local density,
   ρc_p and k. Contact and absorption must be evaluated at the loaded state, so `contact_condition` needs strain or
   pressure (axes in R1-cc_3-10).
5. **Volume-limited nucleation.** In micron capsules crystallization is often limited by nucleation in a small
   volume, so slow service cooling may not remove supercooling. The plan's "expected to be smaller at slow service
   cooling [U]" (line 4546) is optimistic. An isothermal hold at T_return, measuring the induction-time distribution,
   decides it better than slower ramps.

```diff
@@ §38.3, after the "Thermal-cycling enthalpy loss" row (line 4548)
 | Thermal-cycling enthalpy loss | Latent loss | Defeater for the row above | Thermal-only arm | Measured DUR1 observations only | Measured values |
+| Capsule damage or core loss during foaming | Latent loss before first use | **HYPOTHESIS** [U]: the cure exotherm exceeds T_m; core expansion on melting | DSC of excised foam against w_core·Δh_core of the capsule card; SEM of capsules in struts | `capsule_state` measured after foaming, never inherited | Measured values; refused if absent (`FCHEM-PROT-CAPSULE-INTEGRITY`) |
+| Core loss through the shell in hot storage | Latent loss | **HYPOTHESIS** [U] | Isothermal mass loss plus DSC before and after a declared hot hold | Measured DUR1 only | Measured values |
+| Dynamic fatigue (height and hardness loss) | Mechanical | Standard cushion test family (ISO 3385; ASTM D3574 Test I) [U] | CFD before and after a declared pounding program | `load_unload` cycles; physical part only, like compression set | Measured; Prior for the physical part |
@@ §38.6 (line 4598)
-| PROT-DSC-02 slow-rate cooling segment | `thermal_scan` | `crystallization_onset_temperature`, `supercooling_degree` | as above | `phase/crystallization` via the `fchem-laws` variant | M2 |
+| PROT-DSC-02 slow-rate cooling segment, plus an isothermal hold at T_return | `thermal_scan` | `crystallization_onset_temperature`, `supercooling_degree`, `crystallization_induction_time`† (distribution at T_return) | as above, plus `hold_temperature`, `capsule_size_distribution` | `phase/crystallization` via the `fchem-laws` variant | M2 |
```

### R1-cc_3-08 (medium): TTS validity, vertical shift and first-order transitions in the window

**Analysis.** §36.1's tests (van Gurp–Palmen, Cole–Cole, two-Tg refusal, WLF pole, exact re-referencing) are right,
and I verified CG3-05's re-reference identities. Three gaps:

1. **No vertical shift b_T.** In standard (Ferry) TTS the moduli are scaled by b_T = ρ(T)·T / (ρ_r·T_r) before
   horizontal shifting [U, Ferry]. On a network's rubbery region G ∝ ν_eRT, so horizontal-only shifting turns the 16%
   rise from 30 to 80 °C (353.15/303.15 = 1.165) into a spurious horizontal shift. The density part is a few percent.
2. **First-order transitions inside the shift window break simplicity while showing one Tg.** In J-A, the PCM
   capsules melt at 26–30 °C (GF-02a), which lies inside any foam master curve spanning skin temperature: capsule
   stiffness changes on melting. In J-B, PCL and PTMO soft segments can crystallize and melt near use temperature
   [U]. Coarse isotherm spacing can hide a narrow melt from vGP and Cole–Cole collapse tests. The aging lane already
   has a transition screen (FCHEM-DUR-TRANSITION-IN-WINDOW); DMA needs the analogue.
3. The Prony workflow's input is "master curve" only (line 4134). A thermorheologically complex film still yields
   valid single-temperature cards. §38.4 ("card-condition values") and §39.4 stage 6 rely on these, but §36 does not
   list the path.

§15.3 and §39.1 call the two-phase film (−39 °C, 57 °C) "governed by the glass transition". It is better described
as a two-phase composite at 32–37 °C: the soft phase is 71–76 K above its Tg (rubbery) and the hard phase 20–25 K
below its Tg. The refusal still holds; see R1-cc_3-11.

```diff
@@ §36.1 (line 4141)
 **36.1 DMA master curve (TTS and WLF) (DESIGN).** Thermorheological simplicity is tested before shifting: van
 Gurp–Palmen (phase angle vs |G*|) and Cole–Cole (E″ vs E′) curves must collapse within a declared tolerance [U: metric
 and tolerance, fixed before data are seen]. Phase-separated PU (hard and soft segments) often fails; two Tg events are
-refused (E087). Shift factors are fitted per temperature, then WLF or Arrhenius is fitted to a_T. A WLF card is
+refused (E087). Any first-order transition band declared for the same specimen (by DSC: PCM melting or
+crystallization, soft-segment crystallization) that intersects the shift window refuses TTS across it
+(`FCHEM-PROT-TTS-INVALID`, reason `first-order-in-window`). The vertical shift is a declared card axis
+(`vertical_shift` ∈ {none, T, ρT}; default ρT = ρ(T)T/(ρ_r T_r), with ρ(T) from a card or refused). Shift factors are
+fitted per temperature after the vertical shift, then WLF or Arrhenius is fitted to a_T. A refused master curve
+leaves single-temperature cards (below) usable at their own temperature. A WLF card is
@@ §36 workflow table (line 4134)
-| Prony fit | master curve | GeneralizedMaxwell card, E_i ≥ 0, τ_i > 0 | Measured-derived | `-PRONY-NEGATIVE`, `-KK-FAIL`, `FS-MAT-VISCO-OUT-OF-BAND` |
+| Prony fit | master curve, or one isothermal frequency sweep (single-temperature card, valid only at its temperature) | GeneralizedMaxwell card, E_i ≥ 0, τ_i > 0 | Measured-derived | `-PRONY-NEGATIVE`, `-KK-FAIL`, `FS-MAT-VISCO-OUT-OF-BAND`, `-OFF-TEMPERATURE` |
```

### R1-cc_3-09 (medium): DUR4's 59 units hold only with zero failures

**Analysis.** 1 − 0.05^{1/59} = 0.049508 ≤ 0.05 requires **zero** failures. With f failures, the smallest n whose
one-sided 95% Clopper–Pearson upper bound is ≤ 5% (P(X ≤ f | n, 0.05) ≤ 0.05) is n = 59, 93, 124 and 153 for f = 0, 1,
2 and 3 (`c5.py`). One failure in 59 bounds the failure rate only at Beta⁻¹(0.95; 2, 58) = 0.0779. The plan says
"DUR4 needs ≥ 59 units observed through the full horizon" (§0.4 item 10, §9.6, INV-DUR-05, §38.7, §39.10). G-DUR-04
refuses 58 units, but nothing refuses 59 units with one failure.

```diff
@@ §9.6 (line 1213)
-0.258866; 30 → 0.095034; 58 → 0.050339; 59 → 0.049508 (B4; reproduced here). A ≤ 5% claim needs ≥ 59 units through the
-full horizon (ln 0.05 / ln 0.95 = 58.40; DR-X1-8). **DESIGN (D-015; ADR-017).** Every DUR4 claim states its horizon
+0.258866; 30 → 0.095034; 58 → 0.050339; 59 → 0.049508 (B4; reproduced here). A ≤ 5% claim needs ≥ 59 units through the
+full horizon with **zero** failures (ln 0.05 / ln 0.95 = 58.40; DR-X1-8); with 1, 2 or 3 failures it needs 93, 124 or 153
+units (exact binomial), and 1 failure in 59 bounds the rate at 7.8%, which is reported as such and never as ≤ 5%.
+**DESIGN (D-015; ADR-017).** Every DUR4 claim states its horizon
@@ §9.8 INV-DUR-05 (line 1243)
-| INV-DUR-05 | DUR4 needs ≥ 59 independent units through the full horizon and CR-07 admission | G-DUR-04 |
+| INV-DUR-05 | DUR4 needs n independent units through the full horizon with P(X ≤ f | n, p*) ≤ γ for the observed failures f (59 at f = 0 for p* = 5%, γ = 0.05) and CR-07 admission | G-DUR-04 |
@@ §9.8 G-DUR-04 (line 1248)
-| G-DUR-04 | DUR4 refuses 58 units or any unit censored before H; machinery: fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | M2 machinery; no physical row before MVC-2 |
+| G-DUR-04 | DUR4 refuses 58 units, 59 units with one failure (bound 0.0779), or any unit censored before H; 93 units with one failure pass; machinery: fs-eproc type-I error ≤ α at adversarial stopping times (B6 §5.3) | M2 machinery; no physical row before MVC-2 |
```

### R1-cc_3-10 (medium): mandatory axes missing from probe-tack, DMA and contact keys

**Analysis.** Containment refuses a query that omits a *declared* axis (§8.1). An undeclared axis is never refused,
so a missing axis lets observations pool silently.

- **Probe tack** depends strongly on temperature (TASK-J-B-02-01 quantifies over 15–40 °C, line 2868, but T is not an
  axis of the key), humidity, probe geometry (flat punch diameter or sphere radius), probe surface finish, film
  thickness relative to probe size (confinement), and substrate [U, probe-tack practice].
- **DMA** of coatings differs between free and supported films, and with film thickness. Foam DMA in compression needs
  its pre-compression.
- **Contact transients** on cushions need the loaded strain or pressure (R1-cc_3-07).

```diff
@@ §8.3 (lines 1039–1040)
-| Probe tack | `probe_tack_max_stress`, `probe_tack_work`; `probe_material`, `contact_time`, `contact_pressure`, `debond_rate`, `contamination` | The no-tack acceptance keys (DR-X4-7); failure mode and residue are categorical fields; G′ is never acceptance (D-006) |
-| Dynamic modulus | `storage_modulus`, `loss_modulus`, `loss_tangent`; `frequency`, `temperature`, `deformation_mode`, `strain_amplitude` | E′ and G′ differ; conversion records ν as an assumption (C069); PU spectra under `varnish_*` are forbidden (DR-X1-9) |
+| Probe tack | `probe_tack_max_stress`, `probe_tack_work`; `probe_material`, `probe_geometry` (flat diameter or sphere radius), `probe_surface_finish`, `contact_time`, `contact_pressure`, `debond_rate`, `temperature`, `relative_humidity`, `film_thickness`, `substrate`, `contamination` | The no-tack acceptance keys (DR-X4-7); failure mode and residue are categorical fields; G′ is never acceptance (D-006) |
+| Dynamic modulus | `storage_modulus`, `loss_modulus`, `loss_tangent`; `frequency`, `temperature`, `deformation_mode`, `strain_amplitude`, `specimen_support` (free film or on substrate), `film_thickness`, `static_precompression` (foams) | E′ and G′ differ; conversion records ν as an assumption (C069; open-cell foam ν is not 0.5); PU spectra under `varnish_*` are forbidden (DR-X1-9) |
@@ §30.5 flagship keys (lines 3456, 3460, 3463)
-| `storage_modulus`, `loss_modulus`, `loss_tangent` | `frequency`, `temperature`, `deformation_mode`, `strain_amplitude`. The coating readout is a Dahlquist-type E′ or G′ near 1 Hz at skin temperature (C074). |
+| `storage_modulus`, `loss_modulus`, `loss_tangent` | `frequency`, `temperature`, `deformation_mode`, `strain_amplitude`, `specimen_support`, `film_thickness`, `static_precompression`. The coating readout is a Dahlquist-type E′ or G′ near 1 Hz at skin temperature (C074). |
-| `effusivity`, `contact_temperature`, `contact_heat_flux` | `contact_time`, `initial_temperatures`, `contact_condition` |
+| `effusivity`, `contact_temperature`, `contact_heat_flux` | `contact_time`, `initial_temperatures`, `contact_condition`, `contact_pressure`, `compressive_strain` |
-| `probe_tack_max_stress`, `probe_tack_work` | `probe_material`, `contact_time`, `contact_pressure`, `debond_rate`, `contamination`. The no-tack acceptance keys (DR-X4-7). |
+| `probe_tack_max_stress`, `probe_tack_work` | `probe_material`, `probe_geometry`, `probe_surface_finish`, `contact_time`, `contact_pressure`, `debond_rate`, `temperature`, `relative_humidity`, `film_thickness`, `substrate`, `contamination`. The no-tack acceptance keys (DR-X4-7). |
```

PROT-TACK-01 in §23.3 and §39.7 lists the same axes and takes the same edit.

### R1-cc_3-11 (low): labels that overclaim or underclaim

**Analysis.**

- **§9.5's fixed text** is printed on *every* DUR2/DUR3 claim (lines 1208–1209). It universalises one constructed
  case: polypropylene-derived Ea, crossover at 83 °C, a 110–140 °C window, 5 replicates and s = 0.1–0.2. INV-DUR-03
  already requires the claim's own power.
- **§15.3 and §39.1.** The two Tg values are FACT (E087). "Its modulus at use is governed by the glass transition" is
  an inference, and the method behind the 57 °C value (DSC or DMA) is not stated.
- **§16.5 and §39.0 label the Dahlquist numbers FACT (C069).** Dahlquist's original criterion is usually given as a
  creep compliance J(1 s) > 10⁻⁶ cm²/dyn, about 10⁻⁵ Pa⁻¹ [U]. Secondary sources quote both 0.1 MPa (G′ at 1 Hz) and
  0.3 MPa. I could not verify which modulus the 0.3 MPa figure refers to. The design does not depend on it, because
  the screen never accepts.
- **§8.2** labels "PUs may show more than one transition" HYPOTHESIS and unsourced, while §39.1 states as FACT that
  the soft-feel film shows two Tg values (E087).

```diff
@@ §9.5 (line 1208)
-**DESIGN, printed on every DUR2/DUR3 claim:** "Detectors only flag; no flag does not establish one mechanism. Above a
-crossover the curvature test has near-chance power (0.05–0.07) while extrapolation errs 1–3 orders of magnitude."
+**DESIGN, printed on every DUR2/DUR3 claim:** "Detectors only flag; no flag does not establish one mechanism. This
+claim's curvature test has power <p> against its registered alternative. In a constructed two-channel case (C141) a
+hot window had near-chance power (0.05–0.07) while extrapolation erred 1–3 orders of magnitude."
@@ §15.3 (line 1840)
-Network theory gives a modulus only on the rubbery plateau. **FACT:** the one characterised soft-feel film has an
-upper Tg of 57 °C (E087), so at 32–37 °C its modulus is governed by the glass transition, and plateau theory does
-not apply to that system (C108, C109). **DESIGN (INV-RUNG-11):** SR1b emits a G_N bracket only when a method-keyed
+Network theory gives a modulus only on the rubbery plateau. **FACT:** the one characterised soft-feel film has Tg
+values of −39 °C and 57 °C (E087; method of each value to be recorded). **HYPOTHESIS:** at 32–37 °C it is a two-phase
+composite, with a rubbery soft phase and a hard phase 20–25 K below its transition, so single-network plateau theory
+does not describe it (C108, C109). **DESIGN (INV-RUNG-11):** SR1b emits a G_N bracket only when a method-keyed
@@ §16.5 (line 1946)
-- **FACT (C069).** The Dahlquist line is a shear criterion: G′ < 0.1 MPa near 1 Hz; Dahlquist's 0.3 MPa is a tensile
-  modulus. The fs-material film law takes Young's modulus with an authored Poisson ratio admitted only for
+- **FACT (C069) for the screen used here; attribution [U].** The screen is G′ < 0.1 MPa near 1 Hz in shear, or E′ <
+  2(1 + ν) × 0.1 MPa. Dahlquist's original criterion was a creep compliance at 1 s, and secondary sources quote 0.1 and
+  0.3 MPa variants [U]. The fs-material film law takes Young's modulus with an authored Poisson ratio admitted only for
@@ §8.2 (line 1032)
-m = 50–200, m being an unverified input (C123): the same order as 5–15 K tolerances. **HYPOTHESIS.** Segmented,
-microphase-separated PUs may show more than one transition (C117, unsourced), so PU systems are outside anchor scope.
+m = 50–200, m being an unverified input (C123): the same order as 5–15 K tolerances. **FACT** (E087, the soft-feel
+film's two Tg values): segmented, microphase-separated PUs can show more than one transition (C117), so PU systems are
+outside anchor scope.
```

The §39.0 row "What is the tack threshold? … **FACT** (PSA screen)" takes the same "[U] attribution" qualifier.

### R1-cc_3-12 (low): Gibson–Ashby φ defined two ways

**Analysis.** In Gibson–Ashby's closed-cell form, φ is the fraction of solid in the cell edges (struts), and the
face-stretching term is weighted by (1 − φ). E.9 (line 7378) has this right. §16.1 (line 1895) says "a face-stretching
term weighted by the solid fraction in faces φ", which swaps φ and 1 − φ. The planted endpoint fixture cannot catch the
swap, because φ² + (1 − φ) = (1 − φ)² + φ: both give 0.75 at φ = 0.5 and 0.84 at φ = 0.8. At ρ*/ρ_s = 0.05 and φ = 0.8
the swap matters: the correct value is 0.64 × 0.0025 + 0.2 × 0.05 = 0.0116, the swapped one 0.04 × 0.0025 + 0.8 × 0.05
= 0.0401, which is 3.5× higher.

```diff
@@ §16.1 (line 1895)
-- **Model [U].** Open cell: E*/E_s ≈ C₁(ρ*/ρ_s)², C₁ ≈ 1. Closed cell adds a face-stretching term weighted by the
-  solid fraction in faces φ. The matrix complex modulus E_s*(ω, T) is carried through by the correspondence
+- **Model [U].** Open cell: E*/E_s ≈ C₁(ρ*/ρ_s)², C₁ ≈ 1. Closed cell: E*/E_s ≈ C₁φ²(ρ*/ρ_s)² + C₁′(1 − φ)(ρ*/ρ_s)
+  (+ gas term), φ the solid fraction in the cell **edges** (App. E.9); a φ ↔ 1 − φ swap is planted defect PD-08b
+  (0.0401 against 0.0116 at ρ*/ρ_s = 0.05, φ = 0.8). The matrix complex modulus E_s*(ω, T) is carried through by the correspondence
```

### R1-cc_3-13 (low): ISO 8067 and ISO 8301 cited as compression-set methods

**Analysis.** The Plastazote pack's observation row lists "ISO 7214:2012, ISO 8067:2008 method B, ISO 8301:1991" for
the whole datasheet (`frankensim/data/matdb/seed-v1/zotefoams-plastazote-ld33-2026/properties.tsv:2`). ISO 8067 is the
tear-strength method for flexible cellular materials and ISO 8301 the heat-flow-meter thermal-resistance method (titles
[U], from general knowledge). Compression set is therefore ISO 7214 only. The §8.3 row is fixed inside R1-cc_3-04's
hunk; the glossary needs the same fix.

```diff
@@ App. A (line 6988)
-| **Compression set**⁺ | Permanent thickness loss after compression at stated strain, dwell and temperature, read after stated recovery. Each method family is its own key (ISO 815-1 vs ISO 7214/8067; DR-X1-11); ASTM D3574 for PU foam (E094 via C086). |
+| **Compression set**⁺ | Permanent thickness loss after compression at stated strain, dwell and temperature, read after stated recovery. Each method family is its own key: ISO 815-1 (rubber), ISO 7214 (PE foam), ISO 1856 / ASTM D3574 Test D (flexible PU foam, original-thickness basis) (DR-X1-11; E094 via C086). |
```

### R1-cc_3-14 (low): the ASTM E1640 convention can be decided now

**Analysis.** ASTM's scope page states that E1640 assigns Tg as the extrapolated onset of the decrease in storage
modulus ([store.astm.org E1640-13](https://store.astm.org/e1640-13.html); its scope range is 0.5 MPa to 100 GPa). The
Henkel row still cannot anchor (its uncertainty is `unstated`), but OPEN-ID-05's default can carry the standard's
convention, with the usual proviso that a TDS may report another.

```diff
@@ OPEN-ID-05 (line 1120)
-| OPEN-ID-05 | The Tg convention ASTM E1640 prescribes [U] | **Default:** DMA family, convention unknown |
+| OPEN-ID-05 | Whether a TDS citing ASTM E1640 followed its convention (E1640 assigns the extrapolated onset of the E′ decrease; store.astm.org scope) | **Default:** `tg_dma_storage_onset` with `source_follows_standard_known [0,0]`; never an anchor while uncertainty is `unstated` |
@@ §30.6 row 2 (line 3495)
-| 2 | Legacy key, `method_family = dma` | `dma_convention_known [0,0]` | No. ASTM E1640's assignment convention was not read here [U]. Promote to `tg_dma_storage_onset` only after the standard or TDS text confirms it. |
+| 2 | Legacy key, `method_family = dma`; target `tg_dma_storage_onset` (E1640's convention) | `source_follows_standard_known [0,0]` | No: uncertainty `unstated`. |
```

### R1-cc_3-15 (low): the W4 timescale gap is stated on two bases

**Analysis.** The W4 row says "≥ 1 s … 7.5–8.2 decades beyond one run (C107)". C107 uses one radian at 1 Hz,
1/(2π) = 0.159 s, against 1–5 ns: log₁₀(0.159/5×10⁻⁹) = 7.50 and log₁₀(0.159/1×10⁻⁹) = 8.20. The plan's own D-001 run
is 0.046–0.46 ns (§17.4), which gives log₁₀(0.159/0.46×10⁻⁹) = 8.54 and log₁₀(0.159/0.046×10⁻⁹) = 9.54. §40.4 repeats
the C107 basis ("beyond a 1–5 ns run"). The conclusion is unchanged.

```diff
@@ §12.2 W table (line 1536)
-| W4 | E′ at 1 Hz directly | ≥ 1 s | — | none | refused | 7.5–8.2 decades beyond one run (C107) |
+| W4 | E′ at 1 Hz directly | ≥ 0.16 s (one radian at 1 Hz) | — | none | refused | 8.5–9.5 decades beyond one D-001 run (0.046–0.46 ns); 7.5–8.2 against C107's 1–5 ns |
```

### R1-cc_3-16 (low): conversion constants and "exact" gel point

**Analysis.** §15.1 gives EW = 56,100/OH#, 4,202/NCO% and EW(water) = 9.01 g/eq. PU-CONV-1 (§31.2, E.20) pins 56,105,
4,201.7 and 9.008. The differences are 0.009%, 0.007% and 0.02%, physically negligible. But G-DATA-15 requires §31.5
and §31.6 to reproduce "bit-identically as exact rationals", and a fresh agent reading §15.1 would produce different
rationals. The CG0-11 wording ("Exact rational gel point") is corrected in R1-cc_3-01's hunk: p_c = 1/√(…) is
irrational in general, and only p_c² is exact.

```diff
@@ §15.1 (line 1808)
-- EW = 56,100 / OH# (g/eq, OH# in mg KOH/g); EW = 4,202 / NCO %; water takes two NCO, EW(water) = 9.01 g/eq.
+- Constants are the pinned set PU-CONV-1 (§31.2): EW = 56 105 / OH# (g/eq, OH# in mg KOH/g); EW = 4 201.7 / NCO %;
+  water takes two NCO, EW(water) = 9.008 g/eq. No other constant set is used anywhere in the compiler.
```

### R1-cc_3-17 (low): the CO₂ assumption, the unbalanced equation and the "PE" ambiguity in §31.6

**Analysis.**

1. At index 90 the NCO is 10% short of active H, so not all water need react. The 4.40 pphp CO₂ figure assumes
   complete water conversion and no water evaporation. Lower bound, if the NCO shortfall falls wholly on water:
   - NCO available: 0.9 × 0.374859 = 0.337373 eq. Polyols and DEOA take 0.175037 eq, leaving 0.162336 eq for water.
   - Water reacted: 0.162336/2 = 0.081168 mol of the 1.8/18.015 = 0.099917 mol present.
   - CO₂ = 0.081168 × 44.009 = 3.57 pphp. Final mass 164.33 − 3.57 = 160.76 against 159.93; capsule fraction
     0.0933 against 0.0938.

   The effect is small, but a value printed as an exact rational should carry its assumption.
2. "H₂O + NCO → urea + CO₂" is unbalanced: one water consumes two NCO groups. CG0-01 would reject it as a reaction.
3. In example A, "ILLUSTRATIVE-PE-DIOL" is a polyester. In example B, "ILLUSTRATIVE-PE-TRIOL-56" is an OH-56 triol, the
   typical flexible-foam *polyether* [U]. Polyol class gates the J-B hydrolysis chain and the J-A family split, so the
   abbreviation should not be ambiguous.

```diff
@@ §31.6 recipe (line 3644)
-  { name = "polyol_a", role = "polyol", grade = "ILLUSTRATIVE-PE-TRIOL-56", oh_number = [54, 58], amount = "70" },
+  { name = "polyol_a", role = "polyol", grade = "ILLUSTRATIVE-ETHER-TRIOL-56", oh_number = [54, 58], amount = "70" },
@@ §31.6 table (line 3668)
-| CO₂ lost (H₂O + NCO → urea + CO₂) | (1.8/18.015) · 44.009 | 4.40 pphp |
+| CO₂ lost (H₂O + 2 NCO → urea + CO₂), assuming complete water conversion (DERIVATION; interval down to 3.57 pphp if the index-90 NCO shortfall falls on water) | (1.8/18.015) · 44.009 | 4.40 pphp, interval [3.57, 4.40] |
```

The §31.5 grade "ILLUSTRATIVE-PE-DIOL" becomes "ILLUSTRATIVE-ESTER-DIOL" in the same way. The `final-after-co2` row
then carries the interval [0.0933, 0.0938].

---

## 4. Checked and sound

All recomputations used R = 8.314462618 J mol⁻¹ K⁻¹ unless the plan fixes another value.

**Durability, Arrhenius and statistics (Part II)**

- **§9.6, NS-08, E.14 Arrhenius (C144).** AF = exp[(Ea/R)(1/T_use − 1/T_test)] with T_test = 363.15 K.
  - 60 °C: Δ(1/T) = 2.4797×10⁻⁴ K⁻¹. At 100 kJ/mol the exponent is 2.9824, AF = 19.734, and 1,000 h becomes 19,734 h
    = 2.253 yr (8,760 h/yr). At 50 kJ/mol: 1.4912, AF 4.442, 0.507 yr.
  - 40 °C: Δ(1/T) = 4.3967×10⁻⁴. At 100 kJ/mol: 5.2881, AF 197.96, 22.60 yr. At 50 kJ/mol: 2.6440, AF 14.07, 1.606 yr.
  - All match the plan's 2.25, 22.6, 0.51 and 1.61 years and ×19.7, ×198.
- **§9.6 zero-failure bounds.** 1 − 0.05^{1/n} = 0.258866, 0.095034, 0.050339 and 0.049508 for n = 10, 30, 58 and 59.
  ln 0.05/ln 0.95 = 58.404. Check: 0.95⁵⁹ = 0.04849 ≤ 0.05 < 0.95⁵⁸ = 0.05105.
- **NS-06 and §12.5: 14 clusters for p₀ = 0.8 at γ = 0.05.** 0.8¹⁴ = 0.04398 ≤ 0.05 < 0.8¹³ = 0.05498. The full
  §10.5 table reproduces (ln γ/ln p₀ rounded up): 14/29/59 at γ = 0.05 and 11/22/45 at γ = 0.10.
- **§10.5 exact-binomial power** (smallest k with P(X ≥ k | n, 0.8) ≤ 0.05; power at p₁ = 0.95):
  - n = 14 needs 14/14, power 0.4877.
  - n = 30 needs ≥ 28, power 0.8122. n = 31–36 give 0.799–0.732.
  - n = 37 needs ≥ 34, power 0.888. Power stays ≥ 0.80 for every 37 ≤ n < 400. No n < 30 reaches 0.80 (the maximum is
    0.698, at n = 22).
  - At p₀ = 0.9, n = 30 needs 30/30, power 0.740 at p₁ = 0.99.
- **E.16.** Clopper–Pearson at k = n: γ^{1/n}, giving 14/14 → 0.807 and 59/59 → 0.950. n_eff = 64/(1 + 4·0.3) = 29.1
  (13 clusters); 108/(1 + 9·0.3) = 29.2 (11 clusters).
- **BET-23.** 1 − 0.05^{0.1} = 0.2589.
- **§9.4 and §39.8 C141 two-channel world, reproduced exactly** (`c3.py`; channels equal at 83 °C, E1 = 130, single
  Arrhenius fitted to ln t at three temperatures, extrapolated to 25 °C; noncentral F(1, 12) at α = 0.05, 5
  replicates, s = 0.1–0.2):

  | Window | Overstatement, E2 = 35 / 50 / 60 kJ/mol | Curvature-test power |
  |---|---|---|
  | 110/125/140 °C | 332.1 / 107.2 / 49.8× | 0.053–0.068 |
  | 80/95/110 °C | 40.5 / 17.9 / 10.6× | 0.122–0.726 |
  | 60/75/90 °C | 3.7 / 3.0 / 2.6× | 0.175–0.931 |

  At E2 = 50 across E1 = 107/130/156: 18.4 / 107.2 / 747.2×. All match the plan.
- **§8.4 (C128, C129).**
  - σ_total ≤ τ/1.6449 gives 3.040, 6.079 and 9.119 K.
  - σ_model ≤ √(3.0397² − 1.31²) = 2.743 K and √(3.0397² − 1.86²) = 2.404 K.
  - P(|e| ≤ 5 | σ = 1.86) = 0.9928; P(|e| ≤ 10 | σ = 8.38) = 0.767.
  - σ_L: √(8.38² − 1.31²) = 8.277 and √(1.86² − 0.99²) = 1.575.
  - σ_model CIs (χ² on σ_obs = 6, σ_ref = 4.37): [1.93, 6.78], [2.60, 5.87] and [3.04, 5.30] K at n = 30, 60 and 120.
  - A uniform 20 K spread has SD 20/√12 = 5.77 K.
  - SR/Sr = 6.40, 6.20, 2.32 and 2.76 match; 1.86/0.99 = 1.88 against the printed 1.87 is rounding of unrounded inputs.
- **§8.2.** One decade of rate moves Tg by about Tg/m: 300/200 = 1.5 K and 450/50 = 9 K.
- **Kept as sound:** the doctrine (MR47 refusal, no claim below the lowest tested temperature, three coating state
  variables, ordered exposure histories, the transition-in-window screen, DUR ladder definitions, Brier only on units
  followed to t_h).

**Network statistics and Tg laws (Part III)**

- **§15.1 formulas.** EW = 56,100/OH# (KOH 56.1 g/mol), EW = 4,202/NCO% (NCO 42.02 g/mol) and EW(water) = 18.015/2 are
  correct. Including water in the index is correct.
- **§15.2.** The Flory–Stockmayer formula is correct once f_w is group-weighted. The Macosko–Miller fixed-point
  equations for single f and g are correct, and so is the trivial root P = 1 below the gel point. Scission as a reverse
  gel point and M_c = ρ/ν_e for strands are correct.
- **DiBenedetto (Pascault–Williams form, λ ∈ (0, 1]), Fox and Gordon–Taylor** (E.4–E.6) are correct.
- **GF-04 inverts exactly.** 1/272.7 = 0.8/T_p + 0.2/T_d and 1/285.7 = 0.9/T_p + 0.1/T_d give T_p = 300.0 K and
  T_d = 200.0 K. Check: 0.8/300 + 0.2/200 gives 272.73 K, and 0.9/300 + 0.1/200 gives 285.71 K.
- **GF-05.** 10⁶/(R·300) = 400.9 mol/m³ and 0.3×10⁶/(R·313.15) = 115.2 mol/m³.
- **C108 (§15.3, §39.1, E.3).** 1150·R·305/M_c = 0.583 MPa (M_c = 5 kg/mol) and 2.916 MPa (M_c = 1). The 0.1 MPa line is
  crossed at ν_e = 39.4 (affine), 78.9 (phantom, f = 4) and 118.3 (phantom, f = 3) mol/m³. The required falls are
  230/39.4 = 5.8× to 1150/39.4 = 29.2× (affine) and 1.9–9.7× (phantom, f = 3).
- **K1 power (§15.4, E.18).**
  - Var τ = 2(2n + 5)/(9n(n − 1)) = 0.08333 at n = 8, so SD 0.2887; SD 0.1622 at n = 20.
  - 1.645 × 0.2887 = 0.475.
  - The exact tail for τ ≥ 0.571 (D ≤ 6 discordant pairs of 28) is 0.0305, from the Mahonian distribution, `c4.py`.
  - 0.30 + 1.6449 × 0.2887 = 0.775.
- **Hansen and χ.** Ra² = 4Δδ_d² + Δδ_p² + Δδ_h² and χ ≈ V_s(Δδ)²/RT + 0.34 (SeedPrior) are standard.
- **Rheometer.** The G′/G″ crossover is not a general gel criterion; reporting it as a convention is correct.

**Cellular solids, conduction and contact (§16, §38, App. E)**

- **Gibson–Ashby endpoints.** 0.5² + 0.5 = 0.75 and 0.8² + 0.2 = 0.84.
- **HS bounds and Maxwell–Eucken.** The formulas are correct, and ME equals the HS lower bound numerically (k₁ = 0.03,
  k₂ = 0.5, φ₂ = 0.3 give 0.060286 for both).
- **Foam radiation.** 16σT³/(3β) at 300 K and β = 2,000 m⁻¹ is about 0.004 W/(m·K), about 10% of a 0.035–0.04 foam.
- **Contact temperatures.**
  - GF-08: (1000·34 + 24000·24)/25000 = 24.40 °C, 49,120/1,630 = 30.13 °C and 35,320/1,055 = 33.48 °C.
  - §38.1 and §16.2 (skin e = 1,500 at 34 °C, foam at 22 °C): e_f = √(0.035·50·1500) = 51.2 and T_c = 33.60 °C. The
    apparent c_p 0.7·1500 + 0.3·2000 + 0.3·2×10⁵/4 gives e_f = 170.7 and T_c = 32.78 °C. e_f = 380 gives 31.57 °C.
  - GF-02b: (34,000 + 72,000)/4,000 = 26.5 °C.
  - E.11 flux: 10·100·1000/(1100√π) = 512.9 W/m² and 1,612.0 W/m².
  - Penetration depths 0.5–0.8 mm at 1 s and 1.6–2.6 mm at 10 s are consistent (√10 ratio) with α = 2.5–6.4×10⁻⁷ m²/s.
- **Latent capacity.** 0.01·50·0.3·200 kJ = 30 kJ/m² is correct; only the time quotient is wrong (R1-cc_3-03). The
  J0-touch budget is 0.3·200 = 60 kJ/kg.
- **E.13.** Crank's short-time uptake (4/L)√(Dt/π) is correct. MSD = 6Dt gives 1 nm² in 1.67 ns, 167 ns and 16.7 µs.
- **J-A physics choices** that are sound: cell gas retired for open-cell foam; supercooling refused without an
  internal variable; capsule damage kept a HYPOTHESIS; "cooling" split into three scores; the foil logic (a metal block
  passes T_c-only; a liquid paraffin slab passes latent-only).

**MD and timescale arithmetic (§17, §21, §1.5)**

- **Throughput.** 4.4/20/44 ns/day ÷ 4 gives 1.1/5/11, and ÷ 24 gives 0.046/0.208/0.458 ns per hour.
- **Run counts.** W1 needs 45/0.46 to 45/0.046 = 98–978 runs; W2 and W3 need 652–6,522; the total needs 1,402–14,022.
  Box-days are 14.7–147. 645/0.208 = 3,100 runs; 20·365/645 = 11.3 candidates per box-year.
- **Shortfalls.** W5: 79,200 s against 308 ns gives 2.57×10¹¹. W6: 6.31×10⁷ s gives 2.05×10¹⁴. 1 s/308 ns =
  3.25×10⁶.
- **KILL-RUNG-02.** 10/4/24 = 0.104 ns.
- **Tg quench.** 3 ns at 100 K/ns over 10k atoms is 1.5–3×10¹⁰ atom-steps. E.19's stepwise case (15 × 4 ns, 10–20k
  atoms, 1–2 fs) is 3×10¹¹ to 1.2×10¹² atom-steps.
- **WLF offsets.** Solving 17.44Δ/(51.6 + Δ) = L gives 78.1 K at L = 10.5 decades and 108.0 K at L = 11.8 (the plan's
  107 is rounding). 10.38 decades gives 75.9 K (plan: 76 K). Inverting WLF for the 7.5–8.2-decade bridge at Tg = 280 K
  gives 440–482 K (plan: 442–484).
- **E.15.** exp(δ/RT) at 300 K is 5.35, 14.2, 88.6 and 4,390 for δ = 1, 1.58, 2.673 and 5 kcal/mol.

**Gym, protocols and fixtures (Part IV, App. E, §48)**

- **GF-01.** 4.5/5.5 = 0.81818. The Prony E′ and E″ expressions (E.8) are correct.
- **GF-03 (from `planning/brenner/analyses/B3_gym.md:617`).** The standard linear solid gives
  CS = E₁/(E∞ + E₁)·(1 − e^{−t_h/τ₁})·e^{−t_r/τ_r}, and I re-derived τ_r = τ₁(E∞ + E₁)/E∞. 0.5 × e^{−0.25} = 0.3894 is
  on the ISO 815-1 basis.
- **GF-09.** Margins are 56/25, 6/25 and 6/25; m(½) = −1/100.
- **WLF re-referencing (CG3-05, §36.1).** C₁′ = C₁C₂/(C₂ + T₀ − T_r) and C₂′ = C₂ + T₀ − T_r are correct; the pole is at
  T_r − C₂.
- **§36.3.** Supercooling as melting onset minus crystallization onset at one scan rate is a valid declared
  convention.
- **CG3-07.** ΔS = R ln 2 for skipped identity merging (Gibbs paradox) is correct.
- **§19.1.** Kamal–Sourour exponents are typically non-integer.

**Formulator worked examples (§31.5, §31.6, E.20)**

- **Example A.** Equivalents 0.139738, 0.058818 and 0.006661 (from 7,840/56,105, 3,300/56,105 and 0.06/9.008).
  EW_NCO = 192.739. B = 1.05·0.205217·192.739 = 41.53 g; without water 40.18 g, true index 101.6. Mix ratio
  120.11/41.53 = 2.89.
- **Example B.** 0.069869, 0.090901, 0.199822 and 0.014267 (DEOA 105.14 g/mol, 3 active H); water share 53.3%. pMDI =
  0.9·0.374859·135.539 = 45.73 pphp, against 21.35 (×2.14) if water is forgotten. Final mass 164.33 − 4.40 = 159.93;
  capsule fraction 0.0938; core fraction [0.0750, 0.0844].
- **E.20.** 0.0998 + 0.3330 eq (water 76.9%) gives 1.05·0.4329·135.5 = 61.6 pphp.
- **Constants.** M(KOH) = 56.105, M(NCO) = 42.017 and M(H₂O)/2 = 9.008 match standard atomic weights.

**Standards checked**

- ISO 815-1 (rubber) and ISO 7214 (PE foam) are named correctly but applied to the wrong material for J-A
  (R1-cc_3-04).
- ISO 1856 scope verified ([ISO 70213](https://www.iso.org/standard/70213.html)).
- ASTM D3574 has a recovery-time Test M
  ([D3574-16](https://cdn.standards.iteh.ai/samples/96183/a17f4b5d3a0d44ec8fdd969c5d07c8d8/ASTM-D3574-16.pdf)).
- ASTM E1640 is the storage-modulus onset ([E1640-13](https://store.astm.org/e1640-13.html)).
- ISO 11357 is the DSC series. IEC 60216-1/-3 and ASTM D7984 (fabric effusivity, MTPS) are plausible, **[U]**.
- E094's D3574 conditions (90%, 70 °C, 22 h; 220 °F, 3 h, 100% RH) are consistent with Tests D and J **[U]**.

**Not verified [U] (beyond those marked above)**

- fs-eproc's consecutive-success counts (27/57/117, 24/53/116): these depend on upstream implementation details I did
  not read. A simple betting multiplier 1 + 0.5(1 − p₀)/p₀ gives 26 at p₀ = 0.8, not 27, so the counts need the code.
- The W7 1.4/6.3/14 ns figure, which is 30× the all-atom rate (a united-atom, no-Coulomb planning assumption).
- The C080 26 °C supercooling. Skin effusivity 1,000 or 1,500. C084's foam numbers. Celina–Gillen–Assink's PP values.
  FAA ILS values: their internal arithmetic is consistent.
- GF-02a's 240 kJ/kg implies a 20 K integration window (200 + 2 × 20), which the plan does not state. X4 already notes
  that the window must be declared.
- The Dahlquist attribution (R1-cc_3-11).
