# Plan Review R7 — `agy_1` (Audit of K-SCI1 & K-SCI2 + Fresh Scientific Review)

**Reviewer:** `agy_1` (Gemini)  
**Date:** 2026-11-28  
**Plan reviewed:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (16,904 lines, v0.8, HEAD `daa9f03`, verified byte-identical to `planning/reviews/snapshots/PLAN_R6X.md` via `cmp`).  
**Baseline checkers (read-only runs at HEAD `daa9f03`):**
- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `defined=1816`, `undefined=21` (all known provenance aliases), `dup_in_K=0`, `beads=258`, `edges=673`, `cycles=0`, `topo_order_violations=0`.
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `ALL OK`.
- `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` → `items=80`, `missing=0`.

---

## 1. Verdict & Steady-State Call

**Steady-state call:** **`NOT STEADY`**

**Finding counts:** **5 High**, **6 Medium**, **3 Low** (14 total; **0** new IDs minted).

**Structural reason for `NOT STEADY`:** R6X landed the core physics of almost all 23 scientific items across Parts II–IV, §48, and Appendix E with strong mathematical discipline, and all 10 architecture-preservation commitments remain intact. However, **five High defects directly break implementation or gate verification before `br` bead import (§56.7)**:

1. **Direct M2 bead contradiction (`R7-agy_1-01`, S11/S09/S10):** Implementation bead `BD-304` (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:13883`) still instructs the implementer to admit J-B film cure and solvent loss using only the thermal Biot check (`Bi and L²/α`), directly building the outlawed P0/P1 thermal-Bi-only defect that `INV-RUNG-491`, `G-RUNG-491`, and `BD-302` forbid, and omitting S09's kinematic-form / swelling-strain bound.
2. **Wrong condensed-phase pressure term and sign/unit error in the derived first law (`R7-agy_1-02`, S12):** `§20A.2:4179` states `+ V·dp/dt` as the general open-system first law; exact thermodynamics gives $(\partial H/\partial p)_{T,n} = V(1 - \alpha_T T)$, canceling $V\,dp/dt$ down to **`+ α_T·T·V·dp/dt`** (which reduces to `V·dp/dt` only for an ideal gas and vanishes for an incompressible condensed phase; on a PU mix at $\Delta p = 10\text{ MPa}$ it errs by **5.56×**, and violates the second law for an incompressible fluid). Directly below (`§20A.2:4190`), `GF-77(a)` writes `m·c_v·dT/dt = −ṁ·R·T`, which has both a sign error under standard $\dot{m} = dm/dt < 0$ (predicting heating to `395.85 K` instead of cooling to `227.357 K`) and a mass/molar unit mismatch (`m` [kg] with molar `R`).
3. **Underspecified incremental modulus definition and 5-decimal rounding trap in `GF-70` (`R7-agy_1-03`, S02):** `G-RUNG-53` (`:2733`) asserts `G₁₂ = G₃₁ = 0.08128 MPa`, `G₁₃ = 0.74520 MPa`, and 30°-rotated `G₁₃ = 0.57922 MPa` to `1e-6 relative` without naming which incremental tangent tensor defines them (undrained simple-shear spatial-gradient Ogden modulus $\mathcal{A}_{0,ijij}$ vs pure-shear/Jaumann `0.413239 MPa` vs Truesdell `0.745198 MPa` isotropic, which differ by 25–80%!), and its 5-decimal literals have rounding errors up to `8.41e-6` (**8.4× over the `1e-6` tolerance**).
4. **Plan-wide gas constant $R$ contradiction breaking two gates (`R7-agy_1-04`, Fresh Review):** Appendix E (`:14476`) pins `R = 8.314 J·mol⁻¹·K⁻¹`, whereas every R6X fixture (`GF-70`, `GF-50`, `GF-77(d)`, `CG0-05`, `CG0-06(c)`) was computed with CODATA 2018 exact SI `R = 8.31446261815324 J·mol⁻¹·K⁻¹` (`5.56e-5` offset). Following Appendix E breaks `G-RUNG-53` (`1e-6`) by **55.6×** and `G-RUNG-41` / `GF-77(d)` (`10⁻³ K`) by **4.8–6.6×**.
5. **Unimplementable acceptance fixture `GF-73` (`R7-agy_1-05`, S15):** `G-RUNG-66` (`:3893`) mandates exact targets (`MFPT 36.4835/D`, biased `10.5601`, `3.455×`, `⟨e^{βV_b}⟩ = 3.4933`, `36.889` within `5%`) while omitting the starting point (`x₀ = −1`), the bias potential formula (`3kT·(1 − ((x + 1)/0.3)²)²` on `|x + 1| < 0.3`), and the averaging basin (`[-2.5, 0]`); other valid compact 3 kT well-filling bumps differ by `7.3%–50%` and fail the gate.

Because each High defect is localized with an exact fix specified below, one targeted R7 integration pass will bring the scientific partitions to steady state for `br` import.

---

## 2. Audit Verdict Table (All 23 Owned Items: K-SCI1 + K-SCI2)

| Item | Partition | Verdict | Where it landed (§ and IDs) | Acceptance test ID(s) | Finding IDs |
|---|---|---|---|---|---|
| **S01** | K-SCI1 | `FULLY REFLECTED` | §16.7 (`INV-RUNG-51`, `G-RUNG-50`), §16 (g), §50.2 (`G-RUNG-50†`), §56.5 (`BD-352`), App. E.21, App. F (`UA-50`), App. J (`ADR-054`), App. K | `G-RUNG-50`, `GF-50`, `PD-410` | `R7-agy_1-04` (global $R$), `R7-agy_1-14` (Low) |
| **S02** | K-SCI1 | `GAP` | §12.2 (`MechanicalMeasure.prestate`), §12.3 (3 rows), §12.7 (`G-RUNG-53`), §15.2, §50.2 (`G-RUNG-53†`), §56.4 (`BD-350`), App. E.21, App. K | `G-RUNG-53`, `GF-70`, `PD-411` | `R7-agy_1-03` (High), `R7-agy_1-04` (High) |
| **S03** | K-SCI2 | `FULLY REFLECTED` | §16.9 (`GF-74`, `G-RUNG-62`), §50.2 (`G-RUNG-62†`), §56.6 (`:13937`), App. K | `G-RUNG-62`, `GF-74`, `PD-420` | — |
| **S04** | K-SCI2 | `RESIDUE` | §16.8 (`INV-RUNG-490`, `GF-75`), §16.9 (`G-RUNG-61`), NS-40, §12.1–12.2, §20.1, §20A.2, §20A.4, §29.6, §30.5, §38.3–38.4, §38.7, §56.5 (`BD-303`, `BD-305`, `BD-400`), App. K | `G-RUNG-61`, `GF-75`, `PD-421` | `R7-agy_1-06` (Medium) |
| **S05** | K-SCI2 | `FULLY REFLECTED` | §16.8 (Nucleation & hazard DERIVATION), §16.9 (`G-RUNG-61`), §50.2 (`G-RUNG-61†`), §56.5 (`BD-400`), App. E.12, App. K | `G-RUNG-61`, `PD-422` | — |
| **S06** | K-SCI1 | `SUBOPTIMAL` | §48.3 (`CG0-05`, `CG0-06 (a),(b)`, `CG0-09`), §48.2, §48.12, §48.13, §19.1, §19.3, §56.5 (`BD-144`), App. K | `G-VV-CG0-05`, `G-VV-CG0-06`, `G-VV-CG0-09`, `PD-412`, `PD-413` | `R7-agy_1-10` (Medium), `R7-agy_1-04` (High) |
| **S07** | K-SCI1 | `FULLY REFLECTED` | §48.3 (`CG0-06 (c)`), §19.3, §56.5 (`BD-144`), App. K | `G-VV-CG0-06`, `PD-414` | `R7-agy_1-04` (High, display precision on `ξ_eq`) |
| **S08** | K-SCI1 | `FULLY REFLECTED` | §17.1, §17.7 (`INV-RUNG-64`), §48.6 (`CG3-61`), §29.6 (`-TOPOLOGY-ALTERED`), App. K | `G-VV-CG3-61`, `PD-415`, `PD-416` | — |
| **S09** | K-SCI1 | `RESIDUE` | §16.4 (Kinematics), §16.6 (`G-RUNG-51`, `G-RUNG-52`), §20A.5, §29.6 (`-TRANSPORT-KINEMATICS`), §50.2 (`G-RUNG-51†`), §56.5 (`BD-353`), §56.6 (`:13923`), App. E.13, App. E.22, App. F (`UA-50`), App. K | `G-RUNG-51`, `PD-417` | `R7-agy_1-01` (High, `BD-304` omits S09 check) |
| **S10** | K-SCI2 | `RESIDUE` | §39.2 (`CoatingState.water: WaterView`, `Reaction`), §9.8 (`INV-DUR-50`, `G-DUR-50 (d)`, `INV-DUR-61`), §12.3, §16.4, §16.6 (`G-RUNG-52`), §20A.4, §50.2 (`G-DUR-50†`, `G-RUNG-52†`), §56.5 (`BD-353`, `BD-354`), App. E.13, App. J (`ADR-051`), App. K | `G-DUR-50`, `G-RUNG-52`, `PD-423` | `R7-agy_1-11` (Medium), `R7-agy_1-01` (High, `BD-304`) |
| **S11** | K-SCI2 | `RESIDUE` | §20A.1 (`UniformTSpatialSpecies`), §20A.2 (`GF-76`, table), §20A.4–20A.5, §20A.7 (`INV-RUNG-491`, `G-RUNG-491`), §21, §50.2 (`G-RUNG-491†`), §56.5 (`BD-302`), §56.6 (`:13926`), App. A, App. K | `G-RUNG-491`, `GF-76` | `R7-agy_1-01` (High) |
| **S12** | K-SCI2 | `WRONG` | §20A.2 (derived first law, `GF-77`, Energy row), §20A.6 (`G-RUNG-41`), §20A.7, §50.2 (`G-RUNG-41†`), §56.5 (`BD-302`), App. A, App. K | `G-RUNG-41`, `GF-77`, `PD-424`, `PD-425` | `R7-agy_1-02` (High), `R7-agy_1-04` (High), `R7-agy_1-11` (Medium) |
| **S13** | K-SCI1 | `GAP` | §12.3, §16.4, §16.6 (`G-RUNG-51`, `GF-72`), §18.4, §29.6 (`-SPINODAL-UNREGULARIZED`), §50.2 (`G-RUNG-51†`), §56.5 (`BD-353`), App. E.22, App. K | `G-RUNG-51`, `GF-51`, `GF-72`, `PD-418` | `R7-agy_1-07` (Medium) |
| **S14** | K-SCI2 | `RESIDUE` | §20.1, §20.4 (`G-RUNG-60`), §48.3 (`CG0-80 (iii)`), §50.2 (`G-RUNG-60†`), §56.6 (`:13935`), App. K | `G-RUNG-60`, `G-VV-CG0-80`, `PD-426` | `R7-agy_1-12` (Low) |
| **S15** | K-SCI1 | `GAP` | §18.5 (`INV-RUNG-470`, `G-RUNG-66`, `GF-73`), §29.6 (`-RATE-DYNAMICS-UNDECLARED`), §50.2 (`G-RUNG-66†`), §54.9, §56.6 (`:13945`), App. K | `G-RUNG-66`, `GF-73`, `PD-419` | `R7-agy_1-05` (High), `R7-agy_1-13` (Low) |
| **S16** | K-SCI1 | `FULLY REFLECTED` | §48.9 (`CGX-03`), §28.3, §17.1 (`MdSystem.convention`), §56.4 (`BD-105`), App. K (`PD-46`) | `G-VV-CGX-03`, `PD-46` | `R7-agy_1-14` (Low) |
| **S17** | K-SCI2 | `FULLY REFLECTED` | §16 (h), §16.8 (Thermal coupling & recalescence DERIVATION), §16.9 (`G-RUNG-61`, `KILL-RUNG-61`), §50.2, §51.1, §56.5 (`BD-400`), §56.6 (`:13936`), App. E.12, App. F (`UA-62`), App. K | `G-RUNG-61`, `PD-427` | — |
| **S18** | K-SCI2 | `GAP` | §39.3 (DESIGN & DERIVATION), §9.8 (`G-DUR-493`, `KILL-DUR-493`), §2 (`BET-493`), §50.2, §51.1–51.2, §54.9, §56.6 (`:13939`), App. K | `G-DUR-493`, `PD-428` | `R7-agy_1-08` (Medium) |
| **S19** | K-SCI2 | `GAP` | §16.9 (Wet contact, `G-RUNG-492`, `KILL-RUNG-492`), §23.3 & §39.7 (`PROT-TACK-60` wet panel), §2 (`BET-491`), §50.2, §51.1–51.2, §54.9, §56.6 (`:13938`), App. K | `G-RUNG-492`, `PD-429` | `R7-agy_1-08` (Medium) |
| **S20** | K-SCI2 | `FULLY REFLECTED` | §16.8 (Growth/phase states, Identifiability, DERIVATION), §16.9 (`G-RUNG-61`, `KILL-RUNG-61`), §23.3 & §38.6 (`PROT-DSC-60`), §50.2, §56.5 (`BD-400`), §56.6 (`:13936`), App. K | `G-RUNG-61` | — |
| **X01** | K-SCI1 | `RESIDUE` | §28A.1 (A01 row & model compiler), §2 (`BET-42`), §37.6 (`fchem.cap.sens.*`), §50.2 (`G-GYM-43†`), §54.5, §54.12, §56.6 (`:13928`, `:13931`, `:13951`) | `G-GYM-43 (c)`, `G-GYM-43 (b)`, `PD-410` | `R7-agy_1-09` (Medium) |
| **X03** | K-SCI2 | `GAP` | §28A.1 (A05 row & workbench), §2 (`BET-494`), §50.2 (`G-GYM-494†`), §51.1–51.2 (`KILL-GYM-494`), §56.6 (`:13940`), App. K | `G-GYM-494` | `R7-agy_1-08` (Medium) |
| **X04** | K-SCI2 | `GAP` | §20A.5 (field transfer & control), §20A.7 (`G-RUNG-495`, `KILL-RUNG-495`), §28A.1 (A03 row), §2 (`BET-495`), §50.2, §51.1–51.2, §56.6 (`:13941`), App. K | `G-RUNG-495` | `R7-agy_1-08` (Medium) |

---

## 3. Findings Table

| ID | Severity | Job | Item / Section | Problem | Fix |
|---|---|---|---|---|---|
| `R7-agy_1-01` | **High** | audit | S11 (also S09, S10); §56.5 `BD-304`, §39.4, §26.5, §29.6, §56.6 | M2 bead `BD-304` still specifies a thermal-`Bi`-only lumped-film check (`Bi and L²/α`) for solvent loss and cure, omits S09's kinematic-form / swelling-strain bound and S10's water view; matching residue in §39.4 1b, §26.5, §29.6 `-PROCESS-SPATIAL`, and §56.6 L13926 `Closes on`. | Update `BD-304`, §39.4 1b, §26.5, §29.6, and §56.6 L13926 to enforce per-balance admission (`INV-RUNG-491`, `G-RUNG-491`), S09 kinematic bounds (`FCHEM-RUNG-TRANSPORT-KINEMATICS`), and S10 single-inventory water view. |
| `R7-agy_1-02` | **High** | audit | S12; §20A.2 (L4179, L4190) | General open-system energy equation (L4179) writes ideal-gas-only `+ V·dp/dt` instead of exact `+ α_T·T·V·dp/dt` (5.56× error on pressurized PU mix; violates 2nd law for incompressible fluid); `GF-77(a)` (L4190) writes `m·c_v·dT/dt = −ṁ·R·T` (wrong sign for $\dot{m}=dm/dt<0$, giving heating to `395.85 K`, plus mass/molar unit clash). | Replace `+ V·dp/dt` with `+ α_T·T·V·dp/dt` (noting ideal-gas $\alpha_T T = 1$ and incompressible $\alpha_T = 0$ limits), and rewrite L4190 in molar outflow form `n·c_v·dT/dt = −ṅ_out·R·T = (dn/dt)·R·T` with $\dot{n}_{\text{out}} = -dn/dt > 0$. |
| `R7-agy_1-03` | **High** | audit | S02; §12.7 `G-RUNG-53`, App. E.21 | `GF-70` omits which incremental shear tangent/protocol defines `G₁₂ = G₃₁ = 0.08128`, `G₁₃ = 0.74520`, and 30°-rotated `0.57922 MPa` (Ogden $\mathcal{A}_{0,ijij}$ vs pure-shear/Jaumann `0.413239` vs Truesdell `0.745198` isotropic), and compares against 5-decimal rounded literals whose rounding error (`8.41e-6`) exceeds the `1e-6` tolerance by 8.4×. | Declare the exact protocol (undrained isochoric simple-shear spatial-gradient modulus $\mathcal{A}_{0,ijij} = \partial\sigma_{ij}/\partial(\partial u_i/\partial x_j)$), state exact closed forms ($G_0/J$, $G_0 J$, $\cos^2 30^\circ G_{13} + \sin^2 30^\circ G_{31}$), and compare to `1e-6` against unrounded analytic values. |
| `R7-agy_1-04` | **High** | review | App. E (L14476), §12.7, §20A.2, §48.3 | App. E preamble pins `R = 8.314 J·mol⁻¹·K⁻¹`, while every R6X fixture uses CODATA 2018 exact SI `R = 8.314462618 J·mol⁻¹·K⁻¹` (`5.56e-5` offset), breaking `G-RUNG-53` by 55.6× and `G-RUNG-41` (`GF-77(d)`) by 4.8–6.6×. | Pin App. E L14476 to exact SI / CODATA 2018 `R = 8.314462618 J·mol⁻¹·K⁻¹` (from `fsci-constants`). |
| `R7-agy_1-05` | **High** | audit | S15; §18.5 `G-RUNG-66` (GF-73) | `GF-73` mandates exact targets (`36.4835/D`, `10.5601`, `3.455×`, `3.4933`, `36.889` within `5%`) without stating `x₀ = −1`, the bias formula `V_b(x) = 3kT·(1 − ((x + 1)/0.3)²)²` on `|x + 1| < 0.3`, or the basin `[-2.5, 0]`; alternative compact 3 kT bumps fail by 7.3–50%. | State `x₀ = −1`, the exact quartic bump `V_b(x)`, and averaging basin `[-2.5, 0]` in `G-RUNG-66` (L3893). |
| `R7-agy_1-06` | **Medium** | audit | S04; §9.8 (`J-A.` bullet, L2036) | Surviving P0 S04 contradiction: `"capsule damage stays a hypothesis until DSC before and after mechanical versus thermal cycling decides it (H005)"`, violating `INV-RUNG-490`. | Update L2036 so capsule damage requires an admitted orthogonal integrity observation (SEM/micro-CT, shell-selective labelling, extraction/leakage) jointly with DSC. |
| `R7-agy_1-07` | **Medium** | audit | S13; §50.2 `G-RUNG-51†`, §56.6, §16.6, App. E.22 | `GF-72` (square-gradient spinodal arm) has no phase tag in `G-RUNG-51†` and zero owning rows in §56.5 or §56.6; PD-418 Nyquist rates (`2,021 / 8,085 / 32,341`) omit that they are Fourier-spectral (`|D|(πN)²`; 2nd-order FD gives `4|D|N² = 819 / 3,277 / 13,107`). | Phase `GF-72` at SRM-PF / square-gradient entry in `G-RUNG-51†` and §56.6 (`:13914`); qualify spectral vs 2nd-order FD rates in `G-RUNG-51` and App. E.22. |
| `R7-agy_1-08` | **Medium** | audit | S18, S19, X03, X04; §54.7 (M5), §54.12 (Month 30), §56.6 (L13940) | Four new M5/Month-30 kills and gates (`G/KILL-RUNG-492`, `G/KILL-DUR-493`, `G/KILL-GYM-494`, `G/KILL-RUNG-495`) are omitted from §54.7 (M5) and §54.12 (Month 30 calendar); X03 row in §56.6 omits `WP-21, WP-41`. | Add all four M5 gates/kills to §54.7 (L12818, L12821) and §54.12 Month 30 (L12974), and add `WP-21, WP-41` to §56.6 L13940. |
| `R7-agy_1-09` | **Medium** | audit | X01 (Rule 14 / E19); §50.2 `G-GYM-102†`, §56.6 (L13951) | `G-GYM-102†` (L12042) still names only `"the A03/SRP sensitivity scope"`, contradicting §37.6 and §56.6 where A01's X01 compiler is first consumer; §56.6 L13951 omits `WP-41`. | Update `G-GYM-102†` (L12042) to list A01/X01 first then A03/SRP, and add `WP-41` to §56.6 L13951. |
| `R7-agy_1-10` | **Medium** | audit/review | S06; §48.3 `CG0-05` arm (ii) (L11319) | `CG0-05` (ii) reuses `ν` (defined in (i) as stoichiometric coefficient $\nu_{ij}$) for cycle vector $w \in \ker N$, takes $\ln(k_f/k_r)$ of a dimensional ratio, and sums $\sum w_j \ln(k_f/k_r) + \sum w_j \Delta_r G^\circ_j/RT$ where matching non-zero cycle affinities could cancel if $\Delta_r G^\circ_j$ is not species-derived. | Use explicit cycle vector `w ∈ ker N`, dimensionless `(k_{f,j}/k_{r,j})/Πᵢ(c°ᵢ)^{νᵢⱼ}`, and test Wegscheider `|Σⱼ wⱼ ln(...)| ≤ 1e-10` and Hess closure `|Σⱼ wⱼ Δ_rG°ⱼ/RT| ≤ 1e-10` separately. |
| `R7-agy_1-11` | **Medium** | review/audit | S10, S12; §16.4 (L3233), §39.2 (L8845), §20A.6 (L4394), §50.2 `G-RUNG-41†` (L12055) | `MobileSpecies.mass: Interval` (kg) and `MigrantState.inventory` ("mass") clash with S10's molar stoichiometric ledger `nᵢ` [mol] and exact `i128` element closure for polydisperse bins; `G-RUNG-41` says `"generated = retained + escaped ... for every species"`, which fails for consumed reactants and initial solvent. | Separate exact-formula molar `amount` for reactive species from `mass: Interval` for non-reactive polydisperse bins in §16.4 and §39.2; update `G-RUNG-41` to `initial + generated − consumed = retained + escaped`. |
| `R7-agy_1-12` | **Low** | audit | S14; §48.3 `CG0-80` (L11325) | `CG0-80` still opens with `"Two results, recorded separately (R5 review)."` before defining three results `(i)`, `(ii)`, and `(iii)`. | Change to `"Three results, recorded separately (R5 review; (iii) added for R6X review, S14)."` |
| `R7-agy_1-13` | **Low** | audit | S15; §29.6 RUNG row (L6291) | `§29.6` RUNG `Owning crates` lists `-gc, -network, -meso, -md, -mlip` and omits `-qm`, even though `INV-RUNG-470` and `G-RUNG-66` assign `-RATE-DYNAMICS-UNDECLARED` to both `fchem-rung-md` and `fchem-rung-qm`. | Add `, -qm` to `Owning crates` in §29.6 L6291. |
| `R7-agy_1-14` | **Low** | review | S01, S16; §16.7 `G-RUNG-50` (L3361), §48.9 `CGX-03` (L11431) | `G-RUNG-50` relative FD tolerance on 200 random states lacks Frobenius/scale normalization when `s_ij = 0` or `μ ≈ 0`, and writes lowercase `Π·v₁/RT` alongside molar `V₁`; `CGX-03` PD-46(i) quotes `28.7σ` without stating `N_indep` (`≈ 2,400`). | Specify Frobenius norm for `s` and `max(|μ|, RT)` scale for `μ`, fix `Π·V₁/RT` case in `G-RUNG-50`, and record `N_indep` in `CGX-03` PD-46(i). |

---

## 4. Detailed Findings & Exact Diff Replacements

### `R7-agy_1-01` — High (Audit: S11, S09, S10) — Surviving thermal-Bi-only reduction rule in M2 bead `BD-304` and film-cure summaries

**Rationale.**
Item S11 (`INV-RUNG-491`, `G-RUNG-491`, `§20A.2:4147-4170`, `BD-302:13881`) establishes that a small thermal Biot number (`Bi_T = hL/k` and `L²/α`) admits only a uniform temperature `T(t)`, never lumped solvent loss or lumped concentration-dependent cure (`Bi_m = k_m L / D` and `L²/D` govern species; Damköhler governs reaction). Yet `BD-304` (`§56.5:13883`)—the actual M2 bead to be imported to `br` for J-B film cure—still specifies:
> `Lumped-film domain check (Bi and L²/α against the cure time; a planted thick film refuses FCHEM-RUNG-PROCESS-SPATIAL)`

An agent executing `BD-304` after `br` import will implement the exact defect S11 outlawed, admitting lumped residual solvent at `Bi_m = 10` (0.1000 reported vs 0.5476 true, missing by 0.448) whenever thermal `Bi_T` is small. `BD-304` also omits S09's kinematic-form / swelling-strain-bound check for a thinning drying film (`§20A.2:4210`, `§20A.5:4269-4271`, `FCHEM-RUNG-TRANSPORT-KINEMATICS`) and S10's single-inventory water view (`CoatingState.water`, `§20A.4:4257`). Matching residue survives in four other places:
- `§39.4` stage 1b (`:8948`): calls SRP's film stage `"lumped-film balances"` and lists only `FCHEM-RUNG-PROCESS-RATE-FORM` in Refusal, omitting `FCHEM-RUNG-PROCESS-SPATIAL` / `INV-RUNG-491` and `FCHEM-RUNG-TRANSPORT-KINEMATICS`.
- `§26.5` (`:5512`): says J-B's wet thickness, flash time and substrate temperature run `"through SRP's lumped-film domain"`.
- `§29.6` (`:6291`): still defines `-PROCESS-SPATIAL` as `"(a route outside the lumped-film and adiabatic-core domains while only 0-D is admitted; §20A.2, OPEN-RUNG-40)"`, omitting per-balance species/reaction admission (`INV-RUNG-491`).
- `§56.6` (`:13926`): M3 1-D row names `G-RUNG-491`'s M3 arm in `Work` but omits `G-RUNG-491` from `Closes on`.

**Hunk 1 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:13883` (`§56.5`, `BD-304`):**

Current text:
```markdown
| BD-304 | J-B film cure: solvent loss, dry thickness, residual reservoirs | WP-40 | BD-302, BD-190 | Lumped-film domain check (Bi and L²/α against the cure time; a planted thick film refuses `FCHEM-RUNG-PROCESS-SPATIAL`); evaporation on bridge activities; dry thickness and residual solvent, sol and NCO emitted to `film_migration::source_inventory` and `::thickness`, and `initial_water` to the coating state; metamorphic: doubling the wet thickness at fixed solids doubles the dry thickness inside the lumped domain; unit tests; e2e: the J-B film-cure stage ahead of J-B-03, logged |
```

Replacement:
```markdown
| BD-304 | J-B film cure: solvent loss, dry thickness, residual reservoirs | WP-40 | BD-302, BD-190 | Per-balance reduction check (INV-RUNG-491, G-RUNG-491): thermal `Bi_T` and `L²/α` admit uniform T(t) only, species `Bi_m = k_m·L/D` (at lowest D over the drying range) and `L²/D` govern lumped solvent loss, and Damköhler governs lumped concentration-dependent cure, with any output outside its own criterion refusing `FCHEM-RUNG-PROCESS-SPATIAL` naming the failed criterion (a planted thermally thin film at `Bi_m = 10` keeps uniform T(t) and refuses lumped residual solvent/conversion, and a planted thick film refuses thermal lumping too); declared kinematic form or fixed-domain swelling-strain bound for film thinning (`FCHEM-RUNG-TRANSPORT-KINEMATICS`, §16.4); evaporation on bridge activities; dry thickness and residual solvent, sol and NCO emitted to `film_migration::source_inventory` and `::thickness`, and `initial_water` to the coating's one water inventory viewed by `CoatingState.water` (§39.2); metamorphic: doubling the wet thickness at fixed solids doubles the dry thickness inside the admitted lumped-species domain; unit tests; e2e: the J-B film-cure stage ahead of J-B-03, logged |
```

**Hunk 2 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:8948` (`§39.4`, stage 1b):**

Current text:
```markdown
| 1b | Film formation and cure (R3X review, S01) | §31.5's route through SRP's lumped-film balances: solvent loss on bridge activities, cure extents, vitrification against Tg(p), dry thickness, residual solvent, sol and unreacted NCO (§20A) | `fchem-process` | M2, on a measured cure trajectory (OPEN-OWN-40 default) | Computed · Prior · SeedPrior until the slot's own §12.5 admission (G-RUNG-06; R5 review) · ER-E0; the conversion slot competes with the declared p of §15.1 | `FCHEM-RUNG-PROCESS-RATE-FORM` outside the trajectory box |
```

Replacement:
```markdown
| 1b | Film formation and cure (R3X review, S01) | §31.5's route through SRP's per-balance film reductions (INV-RUNG-491: 0-D temperature on `Bi_T` and `L²/α`, lumped solvent and conversion only inside `Bi_m`, `L²/D` and Damköhler bounds, else `UniformTSpatialSpecies` at M3 on a declared kinematic form): solvent loss on bridge activities, cure extents, vitrification against Tg(p), dry thickness, residual solvent, sol and unreacted NCO (§20A) | `fchem-process` | M2 (0-D per-balance reductions on a measured cure trajectory, OPEN-OWN-40 default); M3 (`UniformTSpatialSpecies`) | Computed · Prior · SeedPrior until the slot's own §12.5 admission (G-RUNG-06; R5 review) · ER-E0; the conversion slot competes with the declared p of §15.1 | `FCHEM-RUNG-PROCESS-RATE-FORM` outside the trajectory box; `FCHEM-RUNG-PROCESS-SPATIAL` outside each balance's reduction bound; `FCHEM-RUNG-TRANSPORT-KINEMATICS` without thinning kinematics or bound |
```

**Hunk 3 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:5510-5512` (`§26.5`):**

Current text:
```markdown
polyol backbone class (ester, ether, carbonate as separate families; OPEN-OWN-10 default), index, crosslinker
functionality, catalyst, cure schedule, and from M2 wet film thickness, flash time and substrate temperature through
SRP's lumped-film domain (R3X review, S01, S13, A03); plateau modulus and Tg are predicted Rank outputs, never edited.
```

Replacement:
```markdown
polyol backbone class (ester, ether, carbonate as separate families; OPEN-OWN-10 default), index, crosslinker
functionality, catalyst, cure schedule, and from M2 wet film thickness, flash time and substrate temperature through
SRP's per-balance film reductions (INV-RUNG-491; lumped only inside each balance's criterion, else
`UniformTSpatialSpecies` from M3; R3X review, S01, S13, A03); plateau modulus and Tg are predicted Rank outputs, never
edited.
```

**Hunk 4 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:6291` (`§29.6`, `-PROCESS-SPATIAL` clause; note `R7-agy_1-13` edits the same line's `Owning crates` column):**

Current text:
```markdown
-PROCESS-SPATIAL (a route outside the lumped-film and adiabatic-core domains while only 0-D is admitted; §20A.2, OPEN-RUNG-40)
```

Replacement:
```markdown
-PROCESS-SPATIAL (a thermal, species or reaction reduction outside its own balance criterion—Bi_T and L²/α, Bi_m and L²/D, or Damköhler—while only 0-D is admitted; §20A.2, INV-RUNG-491, OPEN-RUNG-40)
```

**Hunk 5 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:13926` (`§56.6`, M3 1-D row):**

Current text:
```markdown
| M3 | SRP's 1-D through-thickness path: one worker request kind over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the lumped-domain refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11) | WP-40, WP-26 | OPEN-RUNG-40 adds the kind (ADR naming consumer and journey step), and an admitted worker is available on a BD-606-qualified runner (§46.1) | G-RUNG-40 rescored on the spatial routes; G-RUNG-41; runner-dependent measurements are `Unavailable` until the host qualifies |
```

Replacement:
```markdown
| M3 | SRP's 1-D through-thickness path: one worker request kind over fs-thermal scalar diffusion with a `fchem-laws` reaction-source adapter, the per-balance reduction refusals narrowed accordingly, MMS rows for the coupled source declared as data (R3X review, S01); `UniformTSpatialSpecies` (0-D temperature with species and conversion profiles on a declared kinematic form) and G-RUNG-491's M3 arm (R6X review, S11) | WP-40, WP-26 | OPEN-RUNG-40 adds the kind (ADR naming consumer and journey step), and an admitted worker is available on a BD-606-qualified runner (§46.1) | G-RUNG-40 rescored on the spatial routes; G-RUNG-41; G-RUNG-491 (M3 `UniformTSpatialSpecies` arm); runner-dependent measurements are `Unavailable` until the host qualifies |
```

---

### `R7-agy_1-02` — High (Audit: S12) — Wrong condensed-phase pressure term (`+ V·dp/dt`) and vented-vessel sign/unit error in §20A.2

**Rationale.**
Two mathematical errors appear in the new S12 text of `§20A.2`:

1. **Ideal-gas-only `+ V·dp/dt` stated as the general open-system first law (`§20A.2:4179`).**
   For a well-mixed open control volume (neglecting KE/PE), the first law in enthalpy form is
   $$\frac{dH}{dt} = \dot{Q} + V\frac{dp}{dt} + \dot{W}_{\text{mix}} - \sum_i \dot{n}_{\text{out},i}\,\bar{h}_{i,\text{out}}.$$
   Expanding the state function $H(T, p, \{n_i\})$ using the exact Maxwell identity $(\partial H/\partial p)_{T,n} = V - T(\partial V/\partial T)_{p,n} = V(1 - \alpha_T T)$ and $dn_i/dt = V\sum_r \nu_{ir}r_r - \dot{n}_{\text{out},i}$ gives
   $$\frac{dH}{dt} = C_p\frac{dT}{dt} + V(1 - \alpha_T T)\frac{dp}{dt} + V\sum_r \Delta_r H_r\,r_r - \sum_i \dot{n}_{\text{out},i}\,\bar{h}_i.$$
   Equating the two expressions cancels $V\,dp/dt$ down to **`+ α_T·T·V·dp/dt`**:
   $$C_p\frac{dT}{dt} = -V\sum_r \Delta_r H_r\,r_r + \dot{Q} + \alpha_T T V\frac{dp}{dt} + \dot{W}_{\text{mix}} - \sum_i \dot{n}_{\text{out},i}(\bar{h}_{i,\text{out}} - \bar{h}_i).$$
   Line 4179 writes `+ V·dp/dt`, which holds **only** for an ideal gas ($\alpha_T T = 1$). For an incompressible condensed phase ($\alpha_T = 0$), the pressure term is **zero**; for a typical liquid polyurethane mix ($\rho = 1100\text{ kg/m}^3$, $c_p = 1800\text{ J/(kg·K)}$, $\alpha_T = 6\times 10^{-4}\text{ K}^{-1}$, $T = 300\text{ K}$) pressurized by $\Delta p = 10\text{ MPa}$ (e.g., impingement mixing or closed mould), independent Python verification gives `+5.051 K` from line 4179 vs `+0.909 K` from exact thermodynamics (**5.56× error**), and `+5.051 K` vs `0.000 K` for an incompressible liquid (violating the second law for adiabatic reversible compression).

2. **Sign error and mass/molar unit clash in `GF-77(a)` (`§20A.2:4190`).**
   Line 4190 writes `m·c_v·dT/dt = −ṁ·R·T` for a rigid adiabatic vessel venting to half its mass. Under the standard calculus convention $\dot{m} = dm/dt < 0$ (mass in the vessel decreasing), $-\dot{m}RT > 0$ integrates to $T/T_0 = (m_0/m)^{\gamma-1} = 395.85\text{ K}$ (**heating**, opposite of the cooling result `227.357 K`). Furthermore, `m` [kg] is paired with the universal molar gas constant `R` [J·mol⁻¹·K⁻¹] used in molar form four lines below (`L4198–4199`), whereas `L4179` already defines positive molar outflow $\dot{n}_{\text{out},i} = -dn_i/dt > 0$. Writing `n·c_v·dT/dt = −ṅ_out·R·T = (dn/dt)·R·T` (with molar amount $n$, positive outflow $\dot{n}_{\text{out}} = -dn/dt > 0$, and molar $c_v = \frac{5}{2}R$) fixes both the sign and the units and integrates cleanly to $T/T_0 = (n/n_0)^{\gamma-1} = 227.357\text{ K}$.

**Hunk — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:4177-4195` (`§20A.2`):**

Current text:
```markdown
fixed pressure, H = U + pV already contains the expansion work, so p dV is never added again; at fixed volume the
potential is U, with Δ_rU and C_v. For a well-mixed volume the outflow enthalpy cancels the variable-mass part of
dH/dt, leaving C dT/dt = −V·Σ_r Δ_rH_r·r_r + Q̇ + V·dp/dt + Ẇ_mix − Σᵢ ṅ_out,i·(h̄_i,out − h̄ᵢ), with C = Σᵢ nᵢ·c̄_p,i
at the current composition; a species that leaves in another phase (evaporating solvent or blowing agent, exsolving
CO₂) carries its phase-change enthalpy through the last term. Each term the reduced form drops (escaped-gas or
solvent enthalpy beyond the latent sink, composition-dependent sensible energy, mixing work, expansion work, the heat
of CO₂ solution) is listed with a bound on its integrated temperature effect over the route. A dropped term whose
bound exceeds the declared significance threshold refuses `FCHEM-RUNG-PROCESS-LEDGER` (INV-RUNG-41); one below it is
reported with its bound. Trajectories are invariant under element-consistent shifts of the species enthalpy
references (G-RUNG-41's open-system arms). "Adiabatic" excludes boundary heat only; it implies neither a closed mass
nor zero work.

**DERIVATION (GF-77, open-system first law; R6X review, S12; computed, python3).** Ideal gas, γ = 1.4, T₀ = 300 K.
(a) An adiabatic rigid vessel vented to half its mass, outflow at the vessel's state: m·c_v·dT/dt = −ṁ·R·T, so
T/T₀ = (m/m₀)^(γ−1) and T = 227.357 K; a reduced form with no flux term keeps 300 K (72.6 K off), and one that keeps
the variable-mass term without its outflow gives 600.0 K, or 648.1 K after a 1 kJ/mol shift of the enthalpy
reference, so it also fails the invariance arm. (b) A closed adiabatic reversible expansion V₀ → 2V₀ gives 227.357 K
in the internal-energy and the enthalpy (V dp) forms alike; adding p dV to the enthalpy form gives 172.305 K.
```

Replacement:
```markdown
fixed pressure, H = U + pV already contains the expansion work, so p dV is never added again; at fixed volume the
potential is U, with Δ_rU and C_v. For a well-mixed volume, expanding dH/dt with (∂H/∂p)_{T,n} = V(1 − α_T·T) cancels
the variable-mass term and reduces V·dp/dt to α_T·T·V·dp/dt, leaving
C dT/dt = −V·Σ_r Δ_rH_r·r_r + Q̇ + α_T·T·V·dp/dt + Ẇ_mix − Σᵢ ṅ_out,i·(h̄_i,out − h̄ᵢ), with C = Σᵢ nᵢ·c̄_p,i at the
current composition and α_T = V⁻¹(∂V/∂T)_{p,n} the isobaric thermal expansivity (α_T·T = 1 for an ideal gas, restoring
V·dp/dt; α_T = 0 for an incompressible condensed phase, where the pressure term vanishes); a species that leaves in
another phase (evaporating solvent or blowing agent, exsolving CO₂) carries its phase-change enthalpy through the last
term. Each term the reduced form drops (escaped-gas or solvent enthalpy beyond the latent sink, composition-dependent
sensible energy, mixing work, compression/expansion work, the heat of CO₂ solution) is listed with a bound on its
integrated temperature effect over the route. A dropped term whose bound exceeds the declared significance threshold
refuses `FCHEM-RUNG-PROCESS-LEDGER` (INV-RUNG-41); one below it is reported with its bound. Trajectories are invariant
under element-consistent shifts of the species enthalpy references (G-RUNG-41's open-system arms). "Adiabatic"
excludes boundary heat only; it implies neither a closed mass nor zero work.

**DERIVATION (GF-77, open-system first law; R6X review, S12; computed, python3).** Ideal gas, γ = 1.4, T₀ = 300 K
(c_v = 2.5R, c_p = 3.5R, α_T·T = 1). (a) An adiabatic rigid vessel vented to half its amount at positive molar outflow
rate ṅ_out = −dn/dt > 0, outflow at the vessel's state: n·c_v·dT/dt = −ṅ_out·R·T = (dn/dt)·R·T, so
T/T₀ = (n/n₀)^(γ−1) and T = 227.357 K; a reduced form with no flux term keeps 300 K (72.6 K off), and one that keeps
the variable-mass term without its outflow gives 600.0 K, or 648.1 K after a 1 kJ/mol shift of the enthalpy
reference, so it also fails the invariance arm. (b) A closed adiabatic reversible expansion V₀ → 2V₀ gives 227.357 K
in the internal-energy and the enthalpy (α_T·T·V·dp = V·dp for an ideal gas) forms alike; adding p dV to the enthalpy
form gives 172.305 K.
```

---

### `R7-agy_1-03` — High (Audit: S02) — Underspecified incremental shear modulus protocol and 5-decimal rounding trap in `GF-70` (`G-RUNG-53`)

**Rationale.**
`§12.3:2655` normatively requires `"a scalar modulus only through a declared incremental protocol: mode, symmetry, prestrain, prestress and the incremental constraint (GF-70)"`. Yet `G-RUNG-53` (`§12.7:2733`) asserts `G₁₂ = G₃₁ = 0.08128 MPa`, `G₁₃ = 0.74520 MPa`, and 30°-rotated `G₁₃ = 0.57922 MPa` without stating *which* incremental protocol or tangent tensor defines them. Independent Python computation on GF-50's constrained neo-Hookean film ($\nu_e = 100\text{ mol/m}^3$, $J = 3.027930$, $G_0 = \nu_e RT = 0.246108\text{ MPa}$, $\sigma_{11}=\sigma_{22}=-\Pi=-0.663919\text{ MPa}$, $\sigma_{33}=0$) shows four standard continuum definitions give radically different answers:

| Incremental protocol / tangent definition (undrained, fixed $C$, isochoric) | $G_{13}$ (MPa) | $G_{31}$ (MPa) | $G_{13}$ at $30^\circ$ about $e_2$ (MPa) | Matches `GF-70`? |
|---|---|---|---|---|
| **Simple-shear spatial-gradient modulus** $\mathcal{A}_{0,ijij} = \partial\sigma_{ij}/\partial(\partial u_i/\partial x_j)$ (displacement along $e_i$ varying along $e_j$, Ogden's first elasticity tensor / acoustic shear-wave modulus) | `0.745198` ($G_0 J$) | `0.081279` ($G_0/J$) | `0.579218` ($\cos^2 30^\circ G_{13} + \sin^2 30^\circ G_{31}$) | **Yes** |
| **Pure-shear** (symmetric infinitesimal strain $2\varepsilon_{13}=\gamma$) Cauchy modulus | `0.413239` | `0.413239` | `0.413239` (symmetric & invariant) | No (−44.5%) |
| **Jaumann-rate** incremental shear modulus | `0.413239` | `0.413239` | `0.413239` | No (−44.5%) |
| **Truesdell** spatial elasticity tensor $c_{1313}$ (push-forward of $2\,\partial S/\partial C$) | `0.745198` | `0.745198` | `0.745198` (isotropic!) | No (wrong $G_{31}$, wrong at $30^\circ$) |

Without declaring the undrained isochoric simple-shear spatial-gradient modulus $\mathcal{A}_{0,ijij}$, an implementer of `BD-350` implementing Truesdell, Jaumann, or pure-shear tangents will fail `G-RUNG-53` despite implementing a textbook tangent.

Second, `G-RUNG-53` prints 5-decimal display values (`0.08128`, `0.74520`, `0.57922`) next to `"(each modulus to 1e-6 relative)"` without saying the tolerance is evaluated against the unrounded analytic expressions. Independent computation with CODATA $R$ shows the rounding errors of those printed literals are:
- `|0.08127932 − 0.08128| / 0.08128 = 8.41e-6` (**8.4× over `1e-6`**),
- `|0.74519812 − 0.74520| / 0.74520 = 2.52e-6` (**2.5× over `1e-6`**),
- `|0.57921842 − 0.57922| / 0.57922 = 2.73e-6` (**2.7× over `1e-6`**).

An exact implementation tested against the printed literals fails `G-RUNG-53`.

**Hunk 1 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:2733` (`§12.7`, `G-RUNG-53`):**

Current text:
```markdown
| **G-RUNG-53** | Slot-semantics check (`fchem-claim`; `xtask` registry lint plus runtime): GF-56 passes (incompressible elastic E = 3G; a compressible card gives E = 9KG/(3K + G) for its declared K; a melt with an entanglement plateau and zero equilibrium modulus keeps `e_inf = 0`; a reference-to-current density or energy-density conversion preserves energy and mass). That arm cannot establish a mechanical conversion, so GF-70 tests the stress and tangent rows (R6X review, S02): a Gaussian network swollen isotropically to J = 8 has incremental current-configuration shear modulus 0.5G₀ (G₀J^{−1/3}); GF-50's laterally constrained film (ν_e = 100 mol/m³, J = 3.02793, G₀ = ν_eRT = 0.24611 MPa) has incremental shear moduli G₁₂ = G₃₁ = 0.08128 MPa and G₁₃ = 0.74520 MPa, whose difference equals the prestress difference σ₃₃ − σ₁₁ = 0.66392 MPa; the same state rotated 30° about e₂ gives G₁₃ = 0.57922 MPa in the slot frame, never the unrotated 0.74520 (each modulus to 1e-6 relative); and P:Ḟ = J·σ:D to 1e-12 relative on random states. PD-156 (SR1b's G_N bracket written to `GeneralizedMaxwell::e_inf` without conversion, or a melt's plateau written as a nonzero `e_inf`), PD-151 (an MSD self-D written to the Fick slot at finite loading with no Γ) and PD-411 (a modulus or stress rescaled by J as a density: 0.125G₀ at J = 8, G₀/J = 0.08128 MPa for every shear of the constrained film, and a power mismatch of 16% on the computed random state, while it passes the energy-and-mass arm) all fail. M1 (BD-350). |
```

Replacement:
```markdown
| **G-RUNG-53** | Slot-semantics check (`fchem-claim`; `xtask` registry lint plus runtime): GF-56 passes (incompressible elastic E = 3G; a compressible card gives E = 9KG/(3K + G) for its declared K; a melt with an entanglement plateau and zero equilibrium modulus keeps `e_inf = 0`; a reference-to-current density or energy-density conversion preserves energy and mass). That arm cannot establish a mechanical conversion, so GF-70 tests the stress and tangent rows (R6X review, S02) under the declared undrained (fixed C, isochoric) simple-shear spatial-gradient protocol 𝒜₀,ᵢⱼᵢⱼ = ∂σᵢⱼ/∂(∂uᵢ/∂xⱼ) (displacement along eᵢ varying along eⱼ, Ogden's first elasticity tensor; pure-shear, Jaumann and Truesdell tangents are distinct protocols): a Gaussian network swollen isotropically to J = 8 has incremental current-configuration shear modulus G₀J^{−1/3} = 0.5G₀; GF-50's laterally constrained film (ν_e = 100 mol/m³, T = 296 K, J = 3.027930, G₀ = ν_eRT = 0.246108 MPa with CODATA R) has incremental simple-shear moduli G₁₂ = G₃₁ = G₀/J = 0.081279 MPa and G₁₃ = G₀J = 0.745198 MPa, whose difference equals the prestress difference σ₃₃ − σ₁₁ = Π = 0.663919 MPa; the same state rotated 30° about e₂ gives slot-frame G₁₃ = cos²(30°)·G₁₃(0) + sin²(30°)·G₃₁(0) = 0.579218 MPa, never the unrotated 0.745198 (each modulus checked to 1e-6 relative against its unrounded analytic reference); and P:Ḟ = J·σ:D to 1e-12 relative on random states. PD-156 (SR1b's G_N bracket written to `GeneralizedMaxwell::e_inf` without conversion, or a melt's plateau written as a nonzero `e_inf`), PD-151 (an MSD self-D written to the Fick slot at finite loading with no Γ) and PD-411 (a modulus or stress rescaled by J as a density: 0.125G₀ at J = 8, G₀/J = 0.081279 MPa for every shear of the constrained film, and a power mismatch of 16% on the computed random state, while it passes the energy-and-mass arm) all fail. M1 (BD-350). |
```

**Hunk 2 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:14698-14701` (`App. E.21`):**

Current text:
```markdown
by Π·V₁/RT = 0.00382 / 0.01508 (free) and 0.02698 / 0.06953 (constrained) (computed, python3). *Tangent (R6X review,
S02):* for this network swollen isotropically to F₀ = J^{1/3}I, an infinitesimal current-configuration shear has
modulus G₀J^{−1/3} (0.5G₀ at J = 8), not G₀/J (0.125G₀); in the constrained film the incremental shear moduli are
anisotropic and differ by the prestress (GF-70; §12.3).
```

Replacement:
```markdown
by Π·V₁/RT = 0.00382 / 0.01508 (free) and 0.02698 / 0.06953 (constrained) (computed, python3). *Tangent (R6X review,
S02):* for this network swollen isotropically to F₀ = J^{1/3}I, an infinitesimal undrained current-configuration shear
has modulus G₀J^{−1/3} (0.5G₀ at J = 8), not G₀/J (0.125G₀); in the constrained film the undrained simple-shear
spatial-gradient moduli 𝒜₀,ᵢⱼᵢⱼ = ∂σᵢⱼ/∂(∂uᵢ/∂xⱼ) are anisotropic (G₁₂ = G₃₁ = G₀/J, G₁₃ = G₀J) and differ by the
prestress G₁₃ − G₃₁ = σ₃₃ − σ₁₁ = Π (GF-70; §12.3, §12.7).
```

---

### `R7-agy_1-04` — High (Fresh Review: App. E, §12.7, §20A.2, §48.3) — Plan-wide gas constant $R$ contradiction (`8.314` vs CODATA `8.314462618`) breaking `G-RUNG-53` and `G-RUNG-41`

**Rationale.**
Appendix E (`:14476`) is the only place in the entire plan that states a numerical value for the universal gas constant $R$: `R = 8.314 J·mol⁻¹·K⁻¹.` (confirmed by grep: 1 hit in 16,904 lines). Every tight-tolerance R6X numeric fixture in the plan, however, was computed with CODATA 2018 exact SI $R = N_A k_B = 8.31446261815324\text{ J·mol}^{-1}\text{·K}^{-1}$ (the constant supplied by `fsci-constants`, `§1.4:503`). Independent Python recomputation shows the relative offset $(8.314462618 - 8.314)/8.314 = 5.564\times 10^{-5}$ breaks two executable gates directly if an implementer follows Appendix E:

| Fixture & gate | Tolerance | With App. E `R = 8.314` | With CODATA `R = 8.314462618` | Plan text | Status under `8.314` |
|---|---|---|---|---|---|
| `GF-70` (`G-RUNG-53`, `:2733`) | `1e-6` rel | `G₁₂ = 0.081275`, `G₁₃ = 0.745157` | `G₁₂ = 0.081279`, `G₁₃ = 0.745198` | `0.08128`, `0.74520` | **FAILS by 55.6×** |
| `GF-77(d)` (`G-RUNG-41`, `:4397`) | `1e-3 K` | `T_p = 385.9136`, `T_V = 480.2790 K` | `T_p = 385.9088`, `T_V = 480.2724 K` | `385.909`, `480.272 K` | **FAILS by 4.8–6.6×** |
| `CG0-05` (`:11319`) `p°/RT` | display | `40.3418 mol/m³` | `40.3395 mol/m³` | `40.3395 mol/m³` | Mismatch in 5th digit |
| `CG0-06(c)` (`:11320`) `ξ_eq` | display | `17.97252 mol` | `17.97213 mol` | `17.97213 mol` | Mismatch in 5th digit |
| `GF-50` (`E.21:14692,14696`) `|s₁|`, `Π` | display | `2.0102 / 3.7541 MPa`, `0.66388 / 1.71108` | `2.0103 / 3.7544 MPa`, `0.66392 / 1.71118` | `2.0103 / 3.7544`, `0.66392 / 1.71118` | Mismatch in 5th digit |

Even `GF-05` (`E.3:14501`, `400.9 mol·m⁻³`) and `S18` (`§39.3:8932`, `φ = 2.308 / 3.033`) are consistent with CODATA $R$ (`400.908` rounds to `400.9`, `2.3083 / 3.0327` round to `2.308 / 3.033`), so updating Appendix E to exact SI CODATA 2018 $R$ breaks zero pre-existing fixtures and resolves every contradiction at once.

**Hunk — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:14474-14477` (`App. E` preamble):**

Current text:
```markdown
Each entry gives the relation, its variables and units, its validity domain and its source. Textbook relations not
re-derived from a local file are marked [U] with the canonical reference; worked numbers were recomputed for this
appendix. R = 8.314 J·mol⁻¹·K⁻¹.
```

Replacement:
```markdown
Each entry gives the relation, its variables and units, its validity domain and its source. Textbook relations not
re-derived from a local file are marked [U] with the canonical reference; worked numbers were recomputed for this
appendix. R = 8.314462618 J·mol⁻¹·K⁻¹ (exact SI CODATA 2018 value N_A·k_B = 8.31446261815324 J·mol⁻¹·K⁻¹, matching
`fsci-constants`; every worked fixture and gate tolerance in the plan uses this value).
```

---

### `R7-agy_1-05` — High (Audit: S15) — `GF-73` biased-clock acceptance fixture (`G-RUNG-66`) is unimplementable as written

**Rationale.**
`G-RUNG-66` (`§18.5:3893`) sets exact numerical pass criteria for `GF-73`:
> `GF-73, overdamped Langevin on U = 5kT·(x² − 1)², reflecting at x = −2.5 and absorbing at +1, has MFPT 36.4835/D ... with a 3 kT well-filling bias of compact support away from the barrier, the biased MFPT is 10.5601, so a reused biased clock overstates the rate 3.455×, while time recovered by ⟨e^{βV_b}⟩ = 3.4933 gives 36.889, within 1.1% and inside the fixture's declared 5%`

Three load-bearing parameters exist only in `planning/reviews/R6X_K-SCI1_LOG.md:90` and are completely absent from the plan:
1. The starting position `x₀ = −1` (starting from local basin equilibrium on `[-2.5, 0]` gives `MFPT = 36.3599/D`, not `36.4835/D`).
2. The bias potential formula `V_b(x) = 3kT·(1 − ((x + 1)/0.3)²)²` for `|x + 1| < 0.3` and `0` elsewhere.
3. The reactant basin `[-2.5, 0]` over which the canonical boost factor $\langle e^{\beta V_b}\rangle_b = Z_{\text{unbiased}}([-2.5, 0]) / Z_{\text{biased}}([-2.5, 0]) = 3.4933$ is evaluated.

Independent Python quadrature proves that other equally valid compact 3 kT well-filling biases away from the barrier (`x = 0`) produce completely different numbers that miss `10.5601` / `3.455×` by far more than the `5%` tolerance:
- Quartic bump width `0.3` (K-SCI1's unpublished formula): biased MFPT `10.5601` (`3.455×`), `⟨e^{βV_b}⟩ = 3.4933`, recovered `36.8893`.
- Cosine-squared bump `3kT·cos²(π(x+1)/0.6)` on `|x+1| < 0.3`: biased MFPT `11.3356` (`3.218×`, **7.3% off `10.5601`**).
- Quartic bump width `0.5`: biased MFPT `5.3253` (`6.851×`, **49.6% off**), `⟨e^{βV_b}⟩ = 7.0769`, recovered `37.6865`.
- Truncated Gaussian `3kT·exp(-(x+1)²/(2·0.2²))` on `|x+1| < 0.6`: biased MFPT `5.9653` (`6.116×`, **43.5% off**), `⟨e^{βV_b}⟩ = 6.3102`.

An implementer reading only the plan cannot reproduce `GF-73`.

**Hunk — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:3893` (`§18.5`, `G-RUNG-66`):**

Current text:
```markdown
| **G-RUNG-66** | Rare-event module entry (S23; R6X review, S15). Known answers are method-specific. A free-energy method (umbrella with WHAM or MBAR, metadynamics as a free-energy estimator) matches the exact free-energy barrier on a 1-D double well and the Müller–Brown surface within the declared tolerance and is never asked for a rate. A rate method matches, for its exact declared dynamics, an independently solved backward-Kolmogorov or mean-first-passage reference, not Kramers' formula: GF-73, overdamped Langevin on U = 5kT·(x² − 1)², reflecting at x = −2.5 and absorbing at +1, has MFPT 36.4835/D (Kramers is 11% off at this barrier), and two systems with the same U and D = 1 and 10 have identical barriers and rates in the ratio 10.000000. Low and high friction run where the module supports inertia, and alternate declared basin definitions run too. A biased trajectory's clock is recovered under its declared assumption: with a 3 kT well-filling bias of compact support away from the barrier, the biased MFPT is 10.5601, so a reused biased clock overstates the rate 3.455×, while time recovered by ⟨e^{βV_b}⟩ = 3.4933 gives 36.889, within 1.1% and inside the fixture's declared 5% (computed, python3). PD-419 (a rate from the free-energy surface alone, or a biased clock reused as physical time) fails. A committor test on the declared reaction coordinate passes, and a planted orthogonal reaction coordinate fails it; planted non-overlapping umbrella windows refuse instead of reweighting. The existing overlap and reaction-coordinate tests stay. |
```

Replacement:
```markdown
| **G-RUNG-66** | Rare-event module entry (S23; R6X review, S15). Known answers are method-specific. A free-energy method (umbrella with WHAM or MBAR, metadynamics as a free-energy estimator) matches the exact free-energy barrier on a 1-D double well and the Müller–Brown surface within the declared tolerance and is never asked for a rate. A rate method matches, for its exact declared dynamics, an independently solved backward-Kolmogorov or mean-first-passage reference, not Kramers' formula: GF-73, overdamped Langevin on U = 5kT·(x² − 1)² started at x₀ = −1, reflecting at x = −2.5 and absorbing at +1, has MFPT 36.4835/D (Kramers is 11% off at this barrier), and two systems with the same U and D = 1 and 10 have identical barriers and rates in the ratio 10.000000. Low and high friction run where the module supports inertia, and alternate declared basin definitions run too. A biased trajectory's clock is recovered under its declared assumption: with the compact well-filling bias V_b(x) = 3kT·(1 − ((x + 1)/0.3)²)² for \|x + 1\| < 0.3 (0 elsewhere, away from the barrier at x = 0), the biased MFPT from x₀ = −1 is 10.5601/D, so a reused biased clock overstates the rate 3.455×, while hyperdynamics boost recovery using the biased-ensemble basin average ⟨e^{βV_b}⟩_b = 3.4933 over [-2.5, 0] gives 36.889/D, within 1.1% and inside the fixture's declared 5% (computed, python3). PD-419 (a rate from the free-energy surface alone, or a biased clock reused as physical time) fails. A committor test on the declared reaction coordinate passes, and a planted orthogonal reaction coordinate fails it; planted non-overlapping umbrella windows refuse instead of reweighting. The existing overlap and reaction-coordinate tests stay. |
```

---

### `R7-agy_1-06` — Medium (Audit: S04) — Surviving P0 S04 contradiction in `§9.8` (`J-A.` bullet)

**Rationale.**
P0 item S04 (`INV-RUNG-490`, `§16.8:3373-3382`, `§38.3`, `§38.4`, `§38.7:8657`) establishes that DSC measures only `recoverable_latent_fraction` and can never by itself decide capsule shell damage or integrity (`GF-75`); an admitted orthogonal integrity observation (SEM or micro-CT, shell-selective labelling, extraction or leakage) is required jointly with DSC. However, `§9.8:2035-2036` still states that DSC alone decides capsule damage (`"capsule damage stays a hypothesis until DSC before and after mechanical versus thermal cycling decides it (H005)"`).

**Hunk — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:2035-2036` (`§9.8`):**

Current text:
```markdown
- **J-A.** PCM retention and compression set are DUR1/DUR2 under named cycle protocols on a fixed mass basis; capsule
  damage stays a hypothesis until DSC before and after mechanical versus thermal cycling decides it (H005).
```

Replacement:
```markdown
- **J-A.** PCM retention and compression set are DUR1/DUR2 under named cycle protocols on a fixed mass basis; capsule
  damage stays a hypothesis until an admitted orthogonal integrity observation (SEM or micro-CT, shell-selective
  labelling, extraction or leakage), paired with DSC for recoverable latent heat, before and after mechanical versus
  thermal cycling decides it (H005; INV-RUNG-490).
```

---

### `R7-agy_1-07` — Medium (Audit: S13) — Unphased/unowned `GF-72` spinodal arm in `G-RUNG-51†` and `§56.6`, plus spectral-vs-FD ambiguity on PD-418

**Rationale.**
`GF-72` (the square-gradient Cahn–Hilliard spinodal arm of `G-RUNG-51`) is defined in `§16.6:3301`, `§50.2:12047`, `App. E.22:14713-14716`, and `App. K:16409`, yet has **zero references in `§56.5` (`BD-353`) or `§56.6`**. At M2 (`BD-353`), `fchem-rung-meso` has no square-gradient solver and only refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED`, while `§18.4:3857` routes spinodal transients to the SRM-PF phase-field provider (M4, `§54.9:12851`). Because `G-RUNG-51†:12047` states `Phase: M2 (BD-353); moving-domain arm M3` without phasing `GF-72`, and no `§56.6` row closes on `G-RUNG-51 (GF-72)`, the arm has no owner in the bead schedule.

Additionally, `§16.6:3301` and `App. E.22:14715-14716` quote PD-418's Nyquist growth rates `2,021`, `8,085`, and `32,341` (`|D| = 0.05` at `N = 64, 128, 256`). Independent computation verifies these are **Fourier spectral** rates $|D|(\pi N)^2/L^2$, whereas standard 2nd-order finite differences give $4|D|N^2/L^2 = 819.2, 3,276.8, 13,107.2$ (same $O(N^2)$ divergence, factor $(\pi/2)^2$ smaller). Stating `(Fourier spectral; 4|D|N²/L² = 819, 3,277 and 13,107 in 2nd-order finite differences)` removes discretization ambiguity.

**Hunk 1 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:12047` (`§50.2`, `G-RUNG-51†`):**

Current text:
```markdown
| G-RUNG-51† | Diffusion-kind contract (§16.6; R3X review, S03) | `fchem-rung-meso`, `fchem-claim` | M2 (BD-353); moving-domain arm M3 | GF-51: dilute limit, Darken / Maxwell–Stefan with Γ, the spinodal value reported as a diagnostic and evolved only through an admitted square-gradient provider (GF-72's mesh-independent fastest mode; R6X review, S13), frame invariance of the mass history (binary, and ternary with Maxwell–Stefan cross terms), the declared kinematic form with the fixed-domain bound at M2 and the moving-domain arm at M3 (R6X review, S09); PD-151, PD-417 and PD-418 fail; W3 admission scored on the uptake observable | Fixture suite | No self-D reaches a Fick slot (`FCHEM-RUNG-DIFFUSION-KIND`); no unregularized transient inside a spinodal (`FCHEM-RUNG-SPINODAL-UNREGULARIZED`); no deforming-domain run without its kinematics (`FCHEM-RUNG-TRANSPORT-KINEMATICS`) |
```

Replacement:
```markdown
| G-RUNG-51† | Diffusion-kind contract (§16.6; R3X review, S03) | `fchem-rung-meso`, `fchem-claim`; `fchem-rung-phasefield` (GF-72 arm) | M2 refusal and GF-51 arms (BD-353); moving-domain arm M3; square-gradient GF-72 arm at SRM-PF / square-gradient provider entry (§18.4, §56.6) | GF-51: dilute limit, Darken / Maxwell–Stefan with Γ, the spinodal value reported as a diagnostic and evolved only through an admitted square-gradient provider (GF-72's mesh-independent fastest mode; R6X review, S13), frame invariance of the mass history (binary, and ternary with Maxwell–Stefan cross terms), the declared kinematic form with the fixed-domain bound at M2 and the moving-domain arm at M3 (R6X review, S09); PD-151, PD-417 and PD-418 fail; W3 admission scored on the uptake observable | Fixture suite | No self-D reaches a Fick slot (`FCHEM-RUNG-DIFFUSION-KIND`); no unregularized transient inside a spinodal (`FCHEM-RUNG-SPINODAL-UNREGULARIZED`); no deforming-domain run without its kinematics (`FCHEM-RUNG-TRANSPORT-KINEMATICS`) |
```

**Hunk 2 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:13914` (`§56.6`, SRM lanes row):**

Current text:
```markdown
| M3–M4 | SRM lanes, each after G-RUNG-11 and its own entry gate (G-RUNG-08 for QM, G-RUNG-12 for MLIP) | WP-16 | BD-175 | G-WEDGE-04 row 5: every lane graduated or shelved in a §54.9 state |
```

Replacement:
```markdown
| M3–M4 | SRM lanes, each after G-RUNG-11 and its own entry gate (G-RUNG-08 for QM, G-RUNG-12 for MLIP; SRM-PF includes G-RUNG-51's GF-72 square-gradient spinodal arm, §18.4) | WP-16 | BD-175 | G-WEDGE-04 row 5: every lane graduated or shelved in a §54.9 state; G-RUNG-51 GF-72 arm if SRM-PF enters |
```

**Hunk 3 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:3301` (`§16.6`, `G-RUNG-51` snippet) and `14715-14716` (`App. E.22`):**

Current text (`:3301` snippet):
```markdown
since the unregularized negative-D Fick equation (PD-418) puts its fastest mode at the grid Nyquist with growth rates 2,021, 8,085 and 32,341 D*₁/L² at N = 64, 128 and 256, so it never converges, even where a short coarse run looks plausible.
```

Replacement (`:3301` snippet):
```markdown
since the unregularized negative-D Fick equation (PD-418) puts its fastest mode at the grid Nyquist with Fourier-spectral growth rates |D|(πN)²/L² = 2,021, 8,085 and 32,341 D*₁/L² at N = 64, 128 and 256 (4|D|N²/L² = 819, 3,277 and 13,107 in 2nd-order finite differences), so it never converges, even where a short coarse run looks plausible.
```

Current text (`:14715-14716`):
```markdown
fastest discrete mode is k = 4 at N = 64, 128 and 256, while the unregularized −D equation (|D| = 0.05) peaks at the
Nyquist mode with rates 2,021, 8,085 and 32,341.
```

Replacement (`:14715-14716`):
```markdown
fastest discrete mode is k = 4 at N = 64, 128 and 256, while the unregularized −D equation (|D| = 0.05) peaks at the
Nyquist mode with Fourier-spectral rates 2,021, 8,085 and 32,341 (819, 3,277 and 13,107 in 2nd-order finite
differences).
```

---

### `R7-agy_1-08` — Medium (Audit: S18, S19, X03, X04) — Four new M5/Month-30 kills and gates missing from `§54.7` (M5) and `§54.12` (Month 30); missing WPs in X03's `§56.6` row

**Rationale.**
Items S18, S19, X03, and X04 added four M5 / Month-30 gates and kills (`G-RUNG-492`/`KILL-RUNG-492`, `G-DUR-493`/`KILL-DUR-493`, `G-GYM-494`/`KILL-GYM-494`, `G-RUNG-495`/`KILL-RUNG-495`) to `§50.2`, `§51.1`, `§51.2`, and `§56.6`, and S18/S19 to `§54.9`'s module table. However, **all four are completely absent from `§54.7` (M5 exit, `:12818`, `:12821`) and `§54.12` (Month 30 master calendar, `:12974`)**. Because `§56.6:13894` states that later bead rounds are minted from `§56.6` and `§54.5–§54.9`, omitting them from `§54.7` and `§54.12` drops them from the M5 exit checklist.

Additionally, `§56.6:13940` (X03 A05 model-revision workbench) lists `WPs: WP-19, WP-20`, omitting `WP-21` (`fchem-ir`, named as an owner in `G-GYM-494†:12088`) and `WP-41` (A01 compiler / A05 lane package).

**Hunk 1 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:12818-12821` (`§54.7`, M5):**

Current text:
```markdown
| **Kill / freeze at exit** | KILL-DUR-02 (no feasible design reaches detector power ≥ 0.8: no DUR3 `AccelerationMapping`, DUR2 only). KILL-WEDGE-05 continuous. At the exit: KILL-PORT-100 (§54.0 rule 6) |
| **Data, rulings** | Running series from MVC-2 (OPEN-OWN-06). OPEN-OWN-08 must have set 36 months |
| **May claim at exit** | J-A: DUR2/DUR3 checkpoint forecasts for latent retention under declared cycle programs, as sealed and scored forecast records. J-B: the same for probe tack under declared exposures. Until OPEN-WEDGE-09 is fixed, their scores grant no DUR rung above DUR1; DUR2 exposure-bounded comparisons stand on their own §9.2 evidence (R6X review, R06). Never a service life |
| **Process, architecture and lanes** | A05 blinded physical challenges (G-GYM-42); A06 perception study if authorized (G-CLM-40; OPEN-OWN-41); A09 transfer (G-GYM-44); A10 physical challenges (G-GYM-45) and its longitudinal arm's synthetic episode sequence (BET-550; physical at M6; R6X review, X07); G-RUNG-40's transfer arm across thickness, mould, mixing and scale |
```

Replacement:
```markdown
| **Kill / freeze at exit** | KILL-DUR-02 (no feasible design reaches detector power ≥ 0.8: no DUR3 `AccelerationMapping`, DUR2 only). KILL-WEDGE-05 continuous. At the exit: KILL-PORT-100 (§54.0 rule 6), KILL-RUNG-492 (wet-contact branch), KILL-DUR-493 (reaction–diffusion regimes), KILL-GYM-494 (A05 model-revision workbench) and KILL-RUNG-495 (field transfer and observation-informed control) |
| **Data, rulings** | Running series from MVC-2 (OPEN-OWN-06). OPEN-OWN-08 must have set 36 months |
| **May claim at exit** | J-A: DUR2/DUR3 checkpoint forecasts for latent retention under declared cycle programs, as sealed and scored forecast records. J-B: the same for probe tack under declared exposures. Until OPEN-WEDGE-09 is fixed, their scores grant no DUR rung above DUR1; DUR2 exposure-bounded comparisons stand on their own §9.2 evidence (R6X review, R06). Never a service life |
| **Process, architecture and lanes** | A05 blinded physical challenges (G-GYM-42) and model-revision workbench (G-GYM-494; R6X review, X03); A06 perception study if authorized (G-CLM-40; OPEN-OWN-41); A09 transfer (G-GYM-44); A10 physical challenges (G-GYM-45) and its longitudinal arm's synthetic episode sequence (BET-550; physical at M6; R6X review, X07); G-RUNG-40's transfer arm and A03 field transfer and observation-informed control (G-RUNG-495; X04); wet-contact debond branch (G-RUNG-492; S19) and reaction–diffusion durability regimes (G-DUR-493; S18) |
```

**Hunk 2 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:12974` (`§54.12`, Month 30):**

Current text:
```markdown
| Month 30 | G-WEDGE-05; KILL-DUR-02 at the latest; G-GYM-42 (physical); G-GYM-44; G-GYM-45 (physical; through M6); G-CLM-40 if OPEN-OWN-41 authorized the study; G-RUNG-40's transfer arm (KILL-RUNG-40) | M5 epic |
```

Replacement:
```markdown
| Month 30 | G-WEDGE-05; KILL-DUR-02 at the latest; G-GYM-42 (physical); G-GYM-494 (KILL-GYM-494); G-GYM-44; G-GYM-45 (physical; through M6); G-CLM-40 if OPEN-OWN-41 authorized the study; G-RUNG-40's transfer arm (KILL-RUNG-40); G-RUNG-495 (KILL-RUNG-495); G-RUNG-492 (KILL-RUNG-492); G-DUR-493 (KILL-DUR-493) | M5 epic |
```

**Hunk 3 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:13940` (`§56.6`, X03 row):**

Current text:
```markdown
| M4–M5 | A05's model-revision workbench (§28A.1; R6X review, X03): the amendment grammar, compiler-checked proposals, pre-chosen discriminating interventions and prospective tests on newly held-out challenges | WP-19, WP-20 | G-GYM-42's synthetic record; G-GYM-43 arm (c) | G-GYM-494; KILL-GYM-494 at the M5 exit |
```

Replacement:
```markdown
| M4–M5 | A05's model-revision workbench (§28A.1; R6X review, X03): the amendment grammar, compiler-checked proposals, pre-chosen discriminating interventions and prospective tests on newly held-out challenges | WP-19, WP-20, WP-21, WP-41 | G-GYM-42's synthetic record; G-GYM-43 arm (c) | G-GYM-494; KILL-GYM-494 at the M5 exit |
```

---

### `R7-agy_1-09` — Medium (Audit: X01 / Reconciliation Rule 14) — Residue in `G-GYM-102†` and missing `WP-41` in `§56.6` sensitivity row

**Rationale.**
Consolidation updated `§37.6:8370` and `§56.6:13951` per reconciliation rule 14 (`R6X_CONSOLIDATION_LOG.md:58-61`) so that A01's model compiler (`X01`, compiled constrained-swelling tangent and adjoint operators) is the first M3 scientific consumer of `fchem.cap.sens.*`, before A03/SRP. However, `G-GYM-102†` (`§50.2:12042`) was missed and still names only `"the A03/SRP sensitivity scope"`, and `§56.6:13951` lists `WP-26, WP-40`, omitting `WP-41` (A01's work package).

**Hunk 1 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:12042` (`§50.2`, `G-GYM-102†`):**

Current text:
```markdown
| G-GYM-102† | Two-level extension contract (§37.6; ADR-115; R3X review, AR20) | `fchem-gym`, `fchem-protocol`, worker adapter | Level 1 at M2 (BD-184); level 2 and sensitivity at M3 (§56.6) | The data-only and generic-extension journey controls pass; the A03/SRP sensitivity scope passes its analytic, duality, replay and fixed-budget decision arms (§37.6) | Journey and scoped operator receipts | The affected extension or sensitivity scope stays a gap |
```

Replacement:
```markdown
| G-GYM-102† | Two-level extension contract (§37.6; ADR-115; R3X review, AR20) | `fchem-gym`, `fchem-protocol`, worker adapter | Level 1 at M2 (BD-184); level 2 and sensitivity at M3 (§56.6) | The data-only and generic-extension journey controls pass; the sensitivity scopes (A01's X01 compiled constrained-swelling operators first, then A03/SRP) pass their analytic, duality, replay and fixed-budget decision arms (§37.6) | Journey and scoped operator receipts | The affected extension or sensitivity scope stays a gap |
```

**Hunk 2 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:13951` (`§56.6`, sensitivity row):**

Current text:
```markdown
| M3 | Typed sensitivity extension: A01's compiled constrained-swelling operators (X01) as first consumer, then A03/SRP's smooth reduced-process → thermal/contact operator (§37.6; R6X review, E19) | WP-26, WP-40 | Qualified primals, smooth domain and FCHEMWK capability entry | G-GYM-102 sensitivity arm; retain primal and derivative-free paths on withheld qualification |
```

Replacement:
```markdown
| M3 | Typed sensitivity extension: A01's compiled constrained-swelling operators (X01) as first consumer, then A03/SRP's smooth reduced-process → thermal/contact operator (§37.6; R6X review, E19) | WP-26, WP-40, WP-41 | Qualified primals, smooth domain and FCHEMWK capability entry | G-GYM-102 sensitivity arm; retain primal and derivative-free paths on withheld qualification |
```

---

### `R7-agy_1-10` — Medium (Audit/Review: S06) — Symbol collision, dimensional log argument, and Hess-law cancellation ambiguity in `CG0-05` arm (ii)

**Rationale.**
In `CG0-05` (`§48.3:11319`), arm (i) defines `νᵢⱼ = βᵢⱼ − αᵢⱼ` as the species stoichiometric matrix $N$, and arm (ii) immediately writes:
> `For every cycle of an exact integer basis of ker N, |Σν ln(k_f/k_r) + Σν ΔG°/RT| ≤ 1e-10; the c° factors cancel on a cycle`

Three technical blemishes coincide here:
1. **Symbol collision:** `ν` is reused within the same cell for a cycle vector $w \in \ker N$ (`N·w = 0`).
2. **Dimensional log argument:** When a reaction $j$ has $\Delta\nu_j = \sum_i \nu_{ij} \ne 0$, $k_{f,j}/k_{r,j}$ carries concentration units; dividing by $\prod_i (c_i^\circ)^{\nu_{ij}}$ makes each log argument strictly dimensionless while canceling around any cycle because $\sum_j \nu_{ij} w_j = 0$.
3. **Hess-law cancellation ambiguity:** When $\Delta_r G_j^\circ = \sum_i \nu_{ij}\mu_i^\circ$ comes from species standard potentials, $\sum_j w_j \Delta_r G_j^\circ \equiv 0$ identically on $\ker N$, so the Wegscheider cycle affinity of the rate constants is simply $|\sum_j w_j \ln((k_{f,j}/k_{r,j})/\prod_i (c_i^\circ)^{\nu_{ij}})| \le 10^{-10}$. Conversely, if per-reaction $\Delta_r G_j^\circ$ values were ever supplied independently, combining both sums in one absolute value would allow matching non-zero cycle affinities in $k_f/k_r$ and $\Delta_r G^\circ$ to cancel instead of failing Hess's law. Checking both cycle sums separately removes the ambiguity.

**Hunk — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:11319` (`§48.3`, `CG0-05` arm (ii) snippet):**

Current text:
```markdown
(ii) For every cycle of an exact integer basis of ker N, \|Σν ln(k_f/k_r) + Σν ΔG°/RT\| ≤ 1e-10; the c° factors cancel on a cycle, and (ii) is necessary but not sufficient, since a single A ⇌ B has no nontrivial cycle.
```

Replacement:
```markdown
(ii) For every cycle vector w of an exact integer basis of ker N (N·w = 0), \|Σⱼ wⱼ·ln((k_f,j/k_r,j)/Πᵢ(c°ᵢ)^νᵢⱼ)\| ≤ 1e-10 (Wegscheider; the c° factors cancel identically on ker N since Σⱼ νᵢⱼ·wⱼ = 0, while keeping every log argument dimensionless) and \|Σⱼ wⱼ·Δ_rG°ⱼ/(RT)\| ≤ 1e-10 (Hess closure, identically 0 for species-derived Δ_rG°); (ii) is necessary but not sufficient, since a single A ⇌ B has no nontrivial cycle.
```

---

### `R7-agy_1-11` — Medium (Review/Audit: S10, S12) — Mass-vs-molar unit clash in `MobileSpecies` / `MigrantState` and imprecise `G-RUNG-41` balance wording

**Rationale.**
1. **`MobileSpecies.mass: Interval` (kg) vs S10's molar stoichiometric ledger (`mol` + `i128` element closure).** `§16.4:3233` declares `pub mass: Interval` (`kg`, per `§16.4:3248`), and `§39.2:8845` comments `inventory: MobileSpeciesInventory // per species, mass in each reservoir`, yet S10 (`§39.2:8870`, `G-DUR-50 (d):2014`) requires molar stoichiometric balance $n_i(t) - n_i(0) = \sum_r \nu_{ir}\xi_r(t) + \text{net transfer}_i(t)$ to `1e-12 relative` and exact `i128` element closure (`verify_conservation`). A polydisperse soluble-fragment bin (`SpeciesOrBin`) whose molar mass is an interval cannot convert a mass in `kg` to an exact molar amount `nᵢ` or satisfy `i128` element balance. Implementers of `BD-353` and `BD-354` need an explicit rule: every species entering a `Reaction` or `Binding` stoichiometry carries molar `amount` (`mol`) with an exact molecular formula or functional-group equivalent basis (closing element and stoichiometric balances exactly), while non-reactive polydisperse bins carry `mass: Interval` (`kg`, conserved across physical reservoirs without entering `Reaction`).
2. **`G-RUNG-41` (`§20A.6:4394`, `§50.2:12055`) over-narrows the per-species balance.** Both places write `"generated = retained + escaped closes within 1e-9 relative for every species"`. That equation holds only for initially absent reaction products (e.g., CO₂), never for consumed reactants (NCO, OH, H₂O) or initial solvent (`initial + generated − consumed = retained + escaped` holds for every species, matching S10's stoichiometric balance).

**Hunk 1 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:3230-3239` (`§16.4`, `MobileSpecies`):**

Current text:
```rust
pub struct MobileSpecies {
    pub id: SpeciesOrBin,
    pub origin: Origin,                      // unreacted polyol, soluble fragment, plasticizer, slip additive, external
    pub mass: Interval,                      // amount per reservoir; closes §39.2's stoichiometric balance
                                             //   (conserved only where no booked reaction touches it; R6X S10)
    pub d: DiffusionProviderRef,             // typed DiffusionSpec (§12.2)
    pub mu: ChemicalPotentialProviderRef,    // from the admitted free energy (§16.7), or a Rank screen
    pub volatility: Option<VapourPressureRef>,
    pub boundary: Vec<FaceBehaviour>,        // per face: sealed, evaporating, wiped, liquid contact
}
```

Replacement:
```rust
pub struct MobileSpecies {
    pub id: SpeciesOrBin,                    // reactive entries carry exact formula/group basis; bins are non-reactive
    pub origin: Origin,                      // unreacted polyol, soluble fragment, plasticizer, slip additive, external
    pub amount_or_mass: SpeciesInventoryQty, // molar amount [mol] for reactive species (closes §39.2's stoichiometric
                                             //   and i128 element ledger; R6X review, S10); mass Interval [kg] for
                                             //   non-reactive polydisperse bins (conserved across physical reservoirs)
    pub d: DiffusionProviderRef,             // typed DiffusionSpec (§12.2)
    pub mu: ChemicalPotentialProviderRef,    // from the admitted free energy (§16.7), or a Rank screen
    pub volatility: Option<VapourPressureRef>,
    pub boundary: Vec<FaceBehaviour>,        // per face: sealed, evaporating, wiped, liquid contact
}
```

**Hunk 2 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:8844-8848` (`§39.2`, `MigrantState`):**

Current text:
```rust
struct MigrantState {
    inventory: MobileSpeciesInventory,   // per species, mass in each reservoir: bulk, surface, wipe, medium, vapour
    ledger: Vec<MigrantTransition>,      // every mass move, with its own rate law and reversibility
    residue: Vec<PersistentChange>,      // what outlives the species' departure: extracted sol, bound adduct, damage
}
```

Replacement:
```rust
struct MigrantState {
    inventory: MobileSpeciesInventory,   // per species across bulk, surface, wipe, medium, vapour: molar amount for
                                         //   reactive species, mass interval for non-reactive bins (§16.4; S10)
    ledger: Vec<MigrantTransition>,      // every transfer, binding or reaction, with its rate law and reversibility
    residue: Vec<PersistentChange>,      // what outlives the species' departure: extracted sol, bound adduct, damage
}
```

**Hunk 3 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:4393-4395` (`§20A.6`) and `:12055` (`§50.2`, `G-RUNG-41†`):**

Current text (`:4393-4395`):
```markdown
**DESIGN (G-RUNG-41, CG0 class).** Conservation across CO₂ loss, solvent removal and shrinkage: the element ledger
closes exactly (`verify_conservation`, i128); generated = retained + escaped closes within 1e-9 relative for every
species; the energy ledger closes against the integrated source terms within the integrator's declared tolerance.
```

Replacement (`:4393-4395`):
```markdown
**DESIGN (G-RUNG-41, CG0 class).** Conservation across CO₂ loss, solvent removal and shrinkage: the element ledger
closes exactly (`verify_conservation`, i128); the stoichiometric balance initial + generated − consumed = retained +
escaped closes within 1e-9 relative for every species (reducing to generated = retained + escaped for initially absent
products such as CO₂); the energy ledger closes against the integrated source terms within the integrator's declared
tolerance.
```

Current text (`:12055` snippet):
```markdown
| G-RUNG-41† | Process ledger closure (§20A.6; CG0 class) | `fchem-process` | M2 (BD-302, BD-303) | Element ledger exact; per-species generated = retained + escaped within 1e-9 relative; energy closure within the integrator's declared tolerance;
```

Replacement (`:12055` snippet):
```markdown
| G-RUNG-41† | Process ledger closure (§20A.6; CG0 class) | `fchem-process` | M2 (BD-302, BD-303) | Element ledger exact; per-species initial + generated − consumed = retained + escaped within 1e-9 relative; energy closure within the integrator's declared tolerance;
```

---

### `R7-agy_1-12` — Low (Audit: S14) — Stale count `"Two results, recorded separately"` in `CG0-80`

**Rationale.**
When K-SCI2 added arm `(iii) Evolving state` to `CG0-80` (`§48.3:11325`), the opening clause `"Two results, recorded separately (R5 review)."` was left unchanged even though the cell immediately defines three separately recorded results `(i)`, `(ii)`, and `(iii)`.

**Hunk — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:11325` (`§48.3`, `CG0-80` snippet):**

Current text:
```markdown
| CG0-80 | Viscoelastic passivity and thermodynamic admissibility (R3X review, EP-09) | `fchem-rung-meso`; worker; arena detector `passivity-violation` | Two results, recorded separately (R5 review). (i) Loss sign:
```

Replacement:
```markdown
| CG0-80 | Viscoelastic passivity and thermodynamic admissibility (R3X review, EP-09) | `fchem-rung-meso`; worker; arena detector `passivity-violation` | Three results, recorded separately (R5 review; (iii) added for R6X review, S14). (i) Loss sign:
```

---

### `R7-agy_1-13` — Low (Audit: S15) — Missing `fchem-rung-qm` in `§29.6` RUNG row `Owning crates`

**Rationale.**
`§29.6:6291` places `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED` in the `RUNG` row, but its `Owning crates` column lists `fchem-rung-gc`, `-network`, `-meso`, `-md`, `-mlip` and omits `-qm`, whereas `§18.5`, `INV-RUNG-470`, `G-RUNG-66†:12075`, and `§56.6:13945` assign rare-event modules to both `fchem-rung-md` and `fchem-rung-qm`.

**Hunk — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:6291` (`§29.6`, `RUNG` Owning crates snippet):**

Current text:
```markdown
| RUNG | `fchem-rung-gc`, `-network`, `-meso`, `-md`, `-mlip`; `fchem-process` (the three -PROCESS-* codes);
```

Replacement:
```markdown
| RUNG | `fchem-rung-gc`, `-network`, `-meso`, `-md`, `-qm`, `-mlip`; `fchem-process` (the three -PROCESS-* codes);
```

---

### `R7-agy_1-14` — Low (Fresh Review: S01, S16) — Near-zero normalization and unit-case typo in `G-RUNG-50`; missing `N_indep` in `CGX-03` PD-46(i)

**Rationale.**
1. In `G-RUNG-50` (`§16.7:3361`), `"μ and s equal central finite-difference derivatives ... to 1e-8 relative at 200 random off-equilibrium states"` leaves component-wise relative error undefined if a test samples a diagonal $F$ ($s_{12}=0$) or a state near the equilibrium manifold where $\mu \approx 0$ (where absolute error is $\sim 10^{-12}RT$ yet $|\mu-\mu_{\text{fd}}|/|\mu|$ diverges). Specifying Frobenius norm for `s` and `max(|μ|, RT)` scale for `μ` eliminates zero-division flakes, and changing lowercase `Π·v₁/RT` to `Π·V₁/RT` matches `V₁ = 10⁻⁴ m³/mol` in the same sentence.
2. In `CGX-03` (`§48.9:11431`), PD-46(i) states `"mean kinetic energy 1.048 of canonical, 28.7σ off at N_f = 300"` without stating the sample count; since $\sqrt{2/300} = 0.081650$, $z = 0.048 / (\sqrt{2/300}/\sqrt{N_{\text{indep}}}) = 28.7$ corresponds to $N_{\text{indep}} \approx 2,383$ independent samples. Recording the sample count makes the z-score reproducible.

**Hunk 1 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:3361` (`§16.7`, `G-RUNG-50` snippets):**

Current text (snippet A):
```markdown
with F, C and Π independent, μ and s equal central finite-difference derivatives of the augmented ℒ (§16.7; Richardson-extrapolated, relative step 1e-3) to 1e-8 relative at 200 random off-equilibrium states,
```

Replacement (snippet A):
```markdown
with F, C and Π independent, μ (scaled by max(|μ|, RT)) and s (in Frobenius norm) equal central finite-difference derivatives of the augmented ℒ (§16.7; Richardson-extrapolated, relative step 1e-3) to 1e-8 relative at 200 random off-equilibrium states,
```

Current text (snippet B):
```markdown
and misses the bath at the roots by Π·v₁/RT = 0.00382 and 0.01508 (free) and 0.02698 and 0.06953 (constrained)
```

Replacement (snippet B):
```markdown
and misses the bath at the roots by Π·V₁/RT = 0.00382 and 0.01508 (free) and 0.02698 and 0.06953 (constrained)
```

**Hunk 2 — `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md:11431` (`§48.9`, `CGX-03` PD-46(i) snippet):**

Current text:
```markdown
(i) a biased energy-pumping thermostat targeting 1.05 T (stationary mean kinetic energy 1.048 of canonical, 28.7σ off at N_f = 300) fails,
```

Replacement:
```markdown
(i) a biased energy-pumping thermostat targeting 1.05 T (stationary mean kinetic energy 1.048 of canonical, 28.7σ off at N_f = 300 over N_indep ≈ 2,400 independent samples) fails,
```

---

## 5. Residue-Sweep Appendix

All 24 regex patterns were swept across the full 16,904-line plan (`python3 -I` against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, covering Part 0, Part I, Parts II–IX, §50–§56, and Appendices A–K). Every hit was inspected with its enclosing section header:

| Scope | Regex Pattern | Hits | Disposition |
|---|---|---:|---|
| S01 | `∂[Wψ]/∂C\|d[Wψ]/dC\|substitut.*J\|vC\s*=\s*J` | 7 | Clean; all 7 hits are corrected S01 text (`§16.7`, `App. E.21`, `App. J`) or explicit warnings against substituting $vC = J - 1$. |
| S02 | `rescale.*by J\|rescaled by J\|divide.*by J\|moduli.*volume\|modulus.*volume\|reference \(dry\)` | 9 | Clean of density-rescaling residue (only densities/energy densities divide by $J$; `PD-411` explicitly fails modulus rescaling); GF-70 protocol & literal-rounding gap filed as `R7-agy_1-03`. |
| S03 | `monoton.*rate\|monoton.*separat\|monoton.*work\|peak stress.*monoton\|v\s*→\s*0.*gives w` | 10 | Clean; every debond hit scopes monotonicity to reduced models (`Gent–Schultz`) and keeps `GF-74` nonmonotone control (`§16.9`, `§50.2`, `§56.6`). |
| S04 | `capsule_state\|capsule integrity\|capsule damage\|intact[- ]shell\|intact fraction\|excised[- ]foam DSC\|Δh_measured\|as[- ]made intact` | 44 | **1 residue hit:** `§9.8:2036` (`"capsule damage stays a hypothesis until DSC ... decides it"`) → filed as `R7-agy_1-06`. Remaining 43 hits (NS-40, §16.8, §20A, §30.5, §38.3–38.4, §38.7, BD-303/305/400, App. K) clean. |
| S05 | `scaling.*hazard\|time by 1/c\|1/c\|metamorphic.*hazard\|hazard.*metamorphic` | 5 | Clean; old `t/c` wording gone except where named as `PD-422` defect (`§16.8`, `§16.9`, `BD-400`). |
| S06 | `Wegscheider\|k_f/k_r\|K\(ΔG\|detailed balance\|r_f\s*[−-]\s*r_r\|Gibbs-derived` | 18 | Clean of old tautological sign test and unqualified `K_a`; symbol collision & Hess/unit ambiguity in `CG0-05` arm (ii) (`:11319`) filed as `R7-agy_1-10`. |
| S07 | `1e-12.*\|G\||G_\(?n\+1\|monotone.*free energy\|Helmholtz\|energy zero\|reference shift` | 5 | Clean; `1e-12·|G|` appears only as `PD-414` defect narrative (`§48.3:11320`, `App. K`). |
| S08 | `cycle rank\|ξ\s*=\s*ν\|E\s*[−-]\s*V\|b₁\|winding\|topology-preserving\|topology preserved` | 92 | Clean; plateau uses of `ν_e − μ_e` are physically correct phantom-network shear moduli, while graph topology everywhere uses `b₁ = E − V + C` and separates adjacency-only from embedding-preserving (`§17.1`, `§17.7`, `CG3-61`). |
| S09 | `fixed[- ]domain\|fixed[- ]mesh\|moving[- ]domain\|∂\(ρw\)/∂t\|∂c/∂t\|swelling[- ]strain\|kinematic` | 31 | **1 omission:** `BD-304:13883` omits S09 film-thinning kinematic form / swelling-strain bound → bundled in `R7-agy_1-01`. Remaining 30 hits (`§16.4`, `§16.6`, `§20A.5`, `BD-353`, `§56.6`, `App. E.13/E.22`) clean. |
| S10 | `every species.*conserved\|conserved.*every species\|per-species mass\|sums? to.*initial\|initial inventory\|CoatingState\.water\|water mass fraction\|generated\s*=\s*retained` | 10 | **2 defects:** `G-RUNG-41` (`§20A.6:4394`, `§50.2:12055`) `"generated = retained + escaped ... for every species"` and `MobileSpecies.mass` / `MigrantState` mass-vs-mol clash (`§16.4:3233`, `§39.2:8845`) → filed as `R7-agy_1-11`; `BD-304` `initial_water` wording updated in `R7-agy_1-01`. |
| S11 | `lumped[- ]film\|0-D film\|Bi and L²/α\|lumped solvent\|thermal Bi\|Bi_m\|UniformTSpatialSpecies` | 29 | **5 residue hits:** `BD-304:13883` (thermal-Bi-only domain check, High), `§39.4:8948` (stage 1b), `§26.5:5512` (J-B knobs), `§29.6:6291` (`-PROCESS-SPATIAL`), and `§56.6:13926` (`Closes on` missing `G-RUNG-491`) → filed as `R7-agy_1-01`. Remaining 24 hits clean. |
| S12 | `C\s*dT/dt\|m·?c_p\|m·?c_v\|p\s*dV\|open[- ]system\|first law\|enthalpy reference` | 17 | **2 mathematical errors:** `§20A.2:4179` (`+ V·dp/dt` instead of `+ α_T·T·V·dp/dt`) and `§20A.2:4190` (`m·c_v·dT/dt = −ṁ·R·T` wrong sign & units) → filed as `R7-agy_1-02`. Remaining 15 hits clean. |
| S13 | `negative[- ]D\|backward Fick\|uphill\|spinodal\|Γ\s*[≤<]\s*0\|clip.*D` | 33 | Clean of clipping/negative-D residue; unphased/unowned `GF-72` and spectral-vs-FD Nyquist rate ambiguity filed as `R7-agy_1-07`. |
| S14 | `card[- ]swap\|Two results, recorded separately\|CG0-80\|evolving[- ]state\|state-change energy\|dual[- ]network` | 31 | **1 residue hit:** `CG0-80:11325` `"Two results, recorded separately"` before three arms `(i)–(iii)` → filed as `R7-agy_1-12`. Remaining 30 hits clean. |
| S15 | `double well\|Müller\|Kramers\|rare[- ]event rate\|KineticDynamicsSpec\|RateClaim\|hopping rate` | 20 | Clean of Kramers-as-rate-oracle residue; unimplementable `GF-73` (`:3893`) filed as `R7-agy_1-05` and missing `-qm` owner (`:6291`) filed as `R7-agy_1-13`. |
| S16 | `injects? energy\|end-to-end\|net[- ]charged\|CGX-03\|PD-46` | 40 | Clean; old `"injects energy"` and end-to-end box rules removed (`§28.3`, `§48.9`, `BD-105`); missing `N_indep` in `PD-46(i)` filed as `R7-agy_1-14`. |
| S17 | `independent.*nucleation\|recalescence\|driving temperature\|ΔT_ad\|local thermal equilibrium` | 13 | Clean across `§16`, `§16.8–16.9`, `BD-400`, `§56.6`, `App. E.12`. |
| S18 | `Thiele\|effectiveness factor\|diffusion[- ]limited\|total acid\|autocatalysis\|G-DUR-493\|KILL-DUR-493` | 21 | Clean in defining sections; missing from `§54.7` (M5) and `§54.12` (Month 30) → filed as `R7-agy_1-08`. |
| S19 | `wet[- ]contact\|wet panel\|Stefan\|liquid[- ]bridge\|G-RUNG-492\|KILL-RUNG-492` | 42 | Clean in defining sections; missing from `§54.7` (M5) and `§54.12` (Month 30) → filed as `R7-agy_1-08`. |
| S20 | `DSC resolves\|rotator phase\|nucleation[- ]limited\|growth[- ]limited\|J_v.*J_s` | 13 | Clean across `§16.8–16.9`, `§23.3`, `§38.6`, `BD-400`, `§56.6`. |
| X01 | `model compiler\|model declaration\|first.*consumer\|G-GYM-102\|fchem\.cap\.sens\|separately wired` | 34 | **2 residue hits:** `G-GYM-102†:12042` still names only `A03/SRP` sensitivity scope, and `§56.6:13951` omits `WP-41` → filed as `R7-agy_1-09`. Remaining 32 hits clean. |
| X03 | `model[- ]revision\|workbench\|G-GYM-494\|KILL-GYM-494` | 33 | Missing from `§54.7` (M5) and `§54.12` (Month 30), and `§56.6:13940` omits `WP-21, WP-41` → filed as `R7-agy_1-08`. |
| X04 | `field[- ]based\|observation[- ]informed\|G-RUNG-495\|KILL-RUNG-495` | 14 | Missing from `§54.7` (M5) and `§54.12` (Month 30) → filed as `R7-agy_1-08`. |
| Global $R$ | `R\s*=\s*8\.314\|8\.3144\|8\.314\b` | 1 | **1 contradiction:** `App. E:14476` pins `8.314` while R6X fixtures use CODATA `8.314462618` → filed as `R7-agy_1-04`. |

---

## 6. Checked and Sound

All items below were independently checked against the live plan and recomputed in `python3 -I` (NumPy / SciPy) without reusing integrator scripts:

1. **All numerical fixtures & decidability statements independently recomputed (CODATA 2018 $R = 8.31446261815324$):**
   - **S01 (`GF-50`, `PD-410`, `§16.7`, `App. E.21`):** Free roots `J = 6.442265 / 3.746813`, constrained `J = 3.027930 / 2.194021`, `|s₁| = 2.010300 / 3.754358 MPa`, `Π = 0.094063 / 0.371080 MPa` (free) and `0.663919 / 1.711177 MPa` (constrained), bath misses `ΠV₁/RT = 0.003822 / 0.015078 / 0.026977 / 0.069529`, Richardson FD error `≤ 1.35e-10` (200 random states; Frobenius `≤ 2.37e-11`, `μ` scale-norm `≤ 1.46e-12`), 9-point Simpson constrained virtual work `≤ 3.68e-9` vs `PD-410 ≥ 2.49e-2`, dry limit `ln a = −5 → J = 1.001012`, `χ = 0.9` uncrosslinked FH `1.621272`.
   - **S02 (`GF-70`, `§12.3`, `§12.7`, `App. E.21`):** Isotropic swollen shear `G₀J^{−1/3} = 0.5G₀` vs `G₀/J = 0.125G₀` at `J = 8`; Ogden simple-shear spatial-gradient moduli `G₁₂ = G₃₁ = 0.081279 MPa`, `G₁₃ = 0.745198 MPa`, `G₁₃ − G₃₁ = σ₃₃ − σ₁₁ = 0.663919 MPa`, 30°-rotated `0.579218 MPa`; power `P:Ḟ = J·σ:D` exact to machine precision (`1e-16`). K-SCI1's `Applied with correction` preserving the density/energy-density row and adding constrained-film prestress + rotation is mathematically sound (subject to `R7-agy_1-03` and `R7-agy_1-04`).
   - **S03 (`GF-74`, `PD-420`, `§16.9`):** Integrated with SciPy DOP853 (`rtol=1e-13, atol=1e-15`): `W = 1.739533, 2.866357, 2.398524`, `F_peak = 1.398937, 1.952992, 1.998801`, `D = 0.185170, 0.183098, 0.064150` at `v = 0.01, 0.3, 10`; energy closure `≤ 7.2e-16` (confirming K-SCI2's `Applied with correction` from `10⁻¹⁴` to `10⁻¹²` for RK4 is sound and conservative); analytic limits `1.000` (`v → 0`) and `7/3 = 2.333333` (`v → ∞`); monotone miss `≥ 0.233916` (`8.16%` of peak, `8.89%` min-max relative).
   - **S04 (`GF-75`, `PD-421`, `§16.8`, `INV-RUNG-490`):** All three capsule worlds produce identical DSC ratio `0.60` while spanning intact-shell fractions `1.0` and `0.0`; `IdentifiedSet [0, 1]` and orthogonal observation contract are sound everywhere except the single `§9.8:2036` residue (`R7-agy_1-06`).
   - **S05 (`PD-422`, `§16.8`):** `F_{2λ}(60) = F_λ(120) = 0.864665` vs `F_λ(30) = 0.393469`, medians `41.589 → 20.794 s`, varying history `S_2(60) = S(60)² = 0.223130` vs `S(120) = 0.135335`, finite 30 s linear growth `X_{2λ}(60) = 0.767456` vs `X_λ(120) = 0.824410`.
   - **S06 (`CG0-05`, `CG0-06(a),(b)`, `CG0-09`, `PD-412`, `PD-413`):** `A ⇌ 2B` at `c° = 1000 mol/m³` residual `ln 1000 = 6.907755`, `p°/RT = 40.3395 mol/m³` (CODATA), shifted cycle residuals `±0.405465` with zero cycle affinity, single reaction `ln 2 = 0.693147`, tautology check `(r_f − r_r)ln(r_f/r_r) ≥ 0` verified over `10^5` random pairs.
   - **S07 (`CG0-06(c)`, `PD-414`):** Extensive tolerance `1e-9 + 1e-12·RT·50 = 1.2495e-7 J`, gauge-invariant; fixed-V (`ξ_eq = 17.972129`: `ΔA = −4.289935 J`, `ΔG = +218.4707 J`) and fixed-p (`ξ_eq = 22.360680`: `ΔG = −5.186675 J`, `ΔA = +271.9691 J`) verified exact.
   - **S08 (`CG3-61`, `PD-415`, `PD-416`):** `b₁ = E − V + C` (`0, 1, 2, 3, 1`), periodic net image-shift vectors `(0,0,0)` vs `(1,0,0)`, Hopf-link Gauss linking integral `−1.0000` vs unlinked `0.0000`.
   - **S09 (`G-RUNG-51`, `PD-417`, `App. E.13/E.22`):** Fixed-mesh dilution loss `1 − 1/J = 33.33%` (`J=1.5`) and `50.0%` (`J=2`), reference flux `H = JF⁻¹j` (`J^{2/3}j = 4j` isotropic at `J=8`, `H=j` laterally constrained), advected Gaussian no-advection relative $L^2$ error `1.4128`.
   - **S10 (`G-DUR-50(d)`, `PD-423`):** Ester hydrolysis `1.0 → 0.8`, water `0.5 → 0.3`, acid/alcohol `0 → 0.2 mmol`; element closure exact; `PD-423` misses `0.4 mmol H` and `0.2 mmol O`.
   - **S11 (`GF-76`, `G-RUNG-491`, `§20A.2`):** 200-root eigenseries and FD (`N=400`) verified: mean residual `0.1008, 0.1077, 0.1794, 0.5476` and substrate/mean `1.002, 1.016, 1.135, 1.430` at `Bi_m = 0.01, 0.1, 1, 10`; `Bi_m = 10` substrate `0.783`, surface `0.114`; solvent-retarded cure (`k₀ e^{−5c}`) gives surface `0.933`, substrate `0.156`, mean `0.388`, lumped `0.942`, and `71.1%` below `0.5` (also verifying X04).
   - **S12 (`GF-77(b)-(e)`, `PD-424`, `PD-425`):** Reversible expansion `227.3575 K` (`+p dV` defect `172.3048 K`); 1% evaporation `−4.0201 K` (`0.01%`: `−0.0400 K`); gas reaction `T_p = 385.9088 K`, `T_V = 480.2724 K`, `Δ_rH/C_v` defect `420.2724 K` (`60.000 K` off); single-species shift `+1 kJ/mol` on B gives `351.545 K` (CODATA $R$).
   - **S13 (`GF-72`, `GF-51`, `PD-418`, `App. E.22`):** Cahn–Hilliard `q* = 22.3607`, `λ* = 0.2810`, `ω* = 250`, discrete fastest mode `k = 4` across `N = 64, 128, 256`; DCT no-flux mass conservation verified to `~1e-16`; elastic-network correction to `Γ` at `φ₁ = 0.1, χ = 0.3, ν_eV₁ = 0.04` verified (`0.84857` vs `0.84600`, `App. E.22:14718`).
   - **S14 (`CG0-80 (iii)`, `G-RUNG-60`, `PD-426`):** Modulated spring `0.5` unbooked, wetting under load `−0.25` booked, strain-formed second network (`ε=0.2, G₁=G₂=1`) equilibrium residual strain `0.1000` and stored energy `0.0100`; K-SCI2's `Applied with correction` adding `CG0-80 (iii)` is sound.
   - **S15 (`GF-73`, `PD-419`):** Backward-Kolmogorov MFPT `36.4835/D` from `x₀ = −1` (`10.000000×` ratio at `D = 1, 10`), Kramers rate `0.03033` vs `1/MFPT = 0.02741` (`1.107×`, 11% off); hyperdynamics boost verified once exact quartic bump and basin are restored (`R7-agy_1-05`).
   - **S16 (`CGX-03`, `PD-46`):** Ewald unit charge in unit cubic cell with `-π/(2Vα²)` gives `α`-invariant `−1.418649` (`−2.837297/2`), vs `−1.320474, −1.375016, −1.394105` at `α = 4, 6, 8` without background; Bussi CSVR `√(2/300) = 0.081650`.
   - **S17 (`§16.8`, `PD-427`):** Mean-field recalescence `X(60 s) = 0.6321, 0.5713, 0.3199` at `ΔT_ad = 0, 0.5, 5 K` (`1.976×` ratio); micron core times `2.5×10⁻⁴ s`, `2.6×10⁻⁴ s`, `0.026 s`.
   - **S18 (`§39.3`, `G-DUR-493`, `PD-428`):** `φ = 0.500, 1.728, 2.308, 3.033`, `η = 0.924, 0.543, 0.425, 0.328`, `1/cosh φ = 0.887, 0.344, 0.197, 0.096`; homogeneous 70–80 °C fit `E_app = 64.0 kJ/mol` overstates 23 °C `1.95×`; thickness halving at 80 °C raises `η` from `0.328` to `0.599`; `η = 0.9` boundary `φ = 0.5838`; 10 mM total vs 2 mM free acid = `5×`. K-SCI2's `Applied with correction` making the boundary decidable is sound.
   - **S19 (`§16.9`, `G-RUNG-492`, `PD-429`):** Stefan pull-off `F = 3πηR⁴ḣ/(2h³)` verified from Reynolds lubrication equation; radius doubling `×16` vs Kendall `2^{3/2} = 2.828` and JKR `×2`; rate doubling `×2` vs `×1`.
   - **S20 (`§16.8`, `G-RUNG-61`):** Nucleation-limited vs growth-limited identical bulk curves `0.153518` (10 s) and `0.632121` (60 s), `15.35%` vs `0%` fully crystallized capsules at 10 s; 5 & 1 µm volume–area column-scaled determinant `0.032` (rank 2, unidentified with 3rd size-dependent nucleant column).
   - **X03 (`§28A.1`, `G-GYM-494`):** Deficit `0.3(1 − e^{-3}) = 0.285064`; post-rest `τ` sorption `0.285064·e^{-1} = 0.104869` vs `0.285064` for scission/residue.
   - **Fresh review of other R6X scientific/math additions in Parts II–IV and §48:** `§9.7` Fréchet crossing bounds `[max_k p_k, min(1, Σ_k p_k)]` (`0.10 / 0.19 / 0.20` at `p = 0.1, 0.1`, `ED-12`), `§48.12` four-dimension obligation selection (`R01`), and `§48.13` tolerance-ratchet binomial OC (`K ≤ 11` false fire `0.005208`, `K ≤ 5` false fire `0.384038`, `R04`) are mathematically sound.
2. **"Important architecture to preserve" items 1–10 (`R6X_deep_review_external.md:70-79`):** All 10 commitments remain intact across Part 0 (`§0.4`, `§0.7`), Part I (`§1.3–1.7`), Parts II–IV, and §48. None was weakened by K-SCI1 or K-SCI2.
3. **Reconciliation rules 1–17 (`R6X_CONSOLIDATION_LOG.md:168-186`):** All single-owner rules hold in the plan except the single missed summary copy of Rule 14 (`G-GYM-102†:12042`, `R7-agy_1-09`) and the `BD-304` Rule 3 residue (`R7-agy_1-01`).

PASS R7 DONE planning/reviews/R7_agy_1.md
