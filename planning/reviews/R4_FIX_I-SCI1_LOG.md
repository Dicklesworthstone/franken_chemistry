# R4 fix integration: I-SCI1 log (science S01–S12)

Scope: every finding in `R3X_AUDIT_V3.md` except R3XA-V3-02, V3-03 and V3-07 (I-PROC). That is 19 findings: 1 High,
9 Medium, 9 Low. Plus one residue item handed over by I-DATA (its log, §4 item 5).

Method:
- Before editing, every V3 "old" block was confirmed to occur exactly once in the live plan (the auditor's
  `check_audit.py`: 54 blocks, 0 non-unique).
- Each region was re-read immediately before its Edit. After all edits, a check script confirmed that each of the 59
  inserted texts occurs exactly once.
- Numbers were recomputed independently with python3. Scratch scripts are in `$TMPDIR/I-SCI1/`: `stefan_ledger.py`
  (quadrature), `stefan_mp.py` (closed-form integrals), `gf41.py` (closed form plus a seeded property test),
  `gf40.py` (two-channel selectivity identity) and `verify_edits.py`.
- Code facts were checked read-only with `git -C frankensim show fc82b4ab2e:…`.
- I removed review-process tags from the proposed texts. "R3X audit V3" and "I-A correction 1" became "(R3X review,
  Sxx)", per the brief's style rule. No plan text carries "R3X audit" or "I-A correction".

## 1. Disposition table

| Finding | Sev. | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R3XA-V3-01 | High | Applied with correction | §23.3 rheometer row (rung and failure cells); §20A.0 hooks sentence; sweep: §23.3 calorimetry row | — | Added the K1/K-local stages and dropped the chatter tag. Sweep: the calorimetry row's "fs-thermochem via the bridge for tabulated species" is limited to gas-phase species, and condensed PU reaction heats are measured (§20A.1). |
| R3XA-V3-04 | Med | Applied with correction | §20A.6 GF-41 | — | The bound is correct. The proposed numbers gave no release rate or hA, so they were not reproducible; both are now stated, with the closed form T_b + 25/37 K. See §2. |
| R3XA-V3-05 | Low | Applied | §20A.2 | — | Bi = 0.625–3.125 recomputed. Also points the adiabatic-core sentence to GF-41 for a hot boundary. |
| R3XA-V3-06 | Low | Applied with correction | §20A.6 GF-40; BD-302 "Done when" | — | Oracle path, tolerance source and identity corrected. See §2. |
| R3XA-V3-08 | Med | Applied with correction | App. E.12; §23.5 G-GYM-01; §48.5 CG2-02; §38.1 FACT; §37.5 G-WEDGE-01 row 2; BD-088; App. K | PD-222 | Numbers confirmed by quadrature and by closed-form integrals. Added the sensible-heat convention, the time the front reaches the plane (1,984 s) and the finite-domain effect (< 1e-5 J·m⁻²). See §2. |
| R3XA-V3-09 | Med | Applied | §38.1 FACT definition | — | — |
| R3XA-V3-10 | Med | Applied | §53.1 OPEN-WEDGE-03† | — | — |
| R3XA-V3-11 | Low | Applied | glossary PCM; §16.6 J-A; §23.3 contact row; §38.1 Fermi; §54.4 M1 (two places); sweep: §37.5 G-WEDGE-01 row 2 and its KILL-WK-03 fallback, the §55 WP row `G-GYM-01 (with GF-11 and GF-54)`, BD-088 worker-arm list, BD-130 KILL-WK-03 form | — | The sweep added GF-54 wherever GF-11's solver arm was listed alone. |
| R3XA-V3-12 | Med | Applied with correction | §15 J-A/J-B note | — | "Never do" is scoped to the cellular law's *equilibrium* E_s. §16.1 carries a dynamic E_s*(ω, T) by correspondence, and an unscoped ban would read as forbidding it. The two lines were rewrapped. |
| R3XA-V3-13 | Med | Applied with correction | §50.2 G-PROT-50† (phase, pass, evidence, fail cells); §23.5 G-PROT-50; §36.4; BD-351 | PD-223 | Finite-strain provider and protocol surrogate split. See §2. |
| R3XA-V3-14 | Med | Applied | §1.5 table; NS-08; §9.3 table; §23.3 CS row; §54.4 M2 claim | — | — |
| R3XA-V3-15 | Low | Applied | BD-187 | — | BD-351 is already an ancestor (through BD-186), so the DAG is unchanged. |
| R3XA-V3-16 | Med | Applied | §36 J-A/J-B note; §1.5 table; §39.4 stages 3 and 6; §20.3 J-B; NS-03; sweep (S09): §20.3 J-A `visco_hyper` recovery limited to `admitted_max_strain` | — | E087 and C066 confirm the film's two Tg events. §20.4 and §36.1 route the data onward. |
| R3XA-V3-17 | Med | Applied with correction | §37.4 J-A-02 row; §37.5 G-WEDGE-02 row 2; §38.3 row (mitigation and fallback cells); §38.4 row | — | G-WEDGE-02 row 2 now carries BD-400's shelved-input form. See §2. |
| R3XA-V3-18 | Low | Applied | §18 SRM table; §18.4 purpose | — | — |
| R3XA-V3-19 | Low | Applied | §36.0 table; §32.9 row 10 | — | — |
| R3XA-V3-20 | Low | Applied with correction | §16.6 G-RUNG-51; §1.5 table; §50.2 G-RUNG-51† row; BD-353 metamorphic test | — | "The review's multicomponent arm" became "S03's multicomponent arm", with the reason for the ternary case stated (the J-B film is at least ternary). The arm is propagated to the gate register and the bead. `DiffusionKind::MaxwellStefan` and `FluxFrame` (mass-fixed) already exist (§12.2), so the arm is expressible. |
| R3XA-V3-21 | Low | Applied | §15.2 scission bullet | — | — |
| R3XA-V3-22 | Low | Applied with correction | App. E.13 | — | The transitions now match §39.2's enum (`ExtractionToMedium` added). They vanish only for a species and face declared non-volatile, unwiped and uncontacted. |
| from I-DATA note 5 | — | Applied | §16.8 "Growth and phase states" | — | Verified against NL-05 and the `data/chemdb/models/` row: a fitted growth time is a `ConstitutiveFit` card. It now reads "a calibrated card fitted from measurements (`data/chemdb/models/`; NL-05)". |

Totals:
- Applied: 11 (V3-05, 09, 10, 11, 14, 15, 16, 18, 19, 21, and I-DATA note 5).
- Applied with correction: 9 (V3-01, 04, 06, 08, 12, 13, 17, 20, 22).
- Rejected: 0. Merged: 0.

New IDs:
- PD-222 and PD-223, as proposed by V3-08 and V3-13. A grep confirmed both were unused.
- None from my extra block (210–219; PD-280–284).
- No new gate, kill, OPEN, refusal code, ADR or bead. The refusal codes the fixes use already exist in §29.6:
  `FCHEM-RUNG-PROCESS-RATE-FORM`, `FCHEM-PROT-STRAIN-DOMAIN`, `FCHEM-PROT-TWO-TG`,
  `FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL` and `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`.

Registers for the new IDs:
- **PD-222.** Defined in G-GYM-01 (§23.5) and G-VV-CG2-02 (§48.5); cited in App. E.12, §38.1, G-WEDGE-01 row 2 and
  BD-088.
- **PD-223.** Defined in G-PROT-50† (§50.2); cited in §23.5 G-PROT-50, §36.4 and BD-351.
- **App. K rows (confirmed on the lead's relay).** Both rows were first added after PD-157. They were then moved, by
  Edit, into PD order directly after I-PROC's PD-220 and PD-221 and before PD-250. A grep confirms each occurs exactly
  once:
  - `| PD-222 | rear-boundary heat booked as sensible storage, or ledger 4 dropped, on GF-54's 10 mm accounting-plane
    arm | §23.5 (G-GYM-01; also §48.5 G-VV-CG2-02, App. E.12) |`
  - `| PD-223 | a high-strain compression-set surrogate served at a compression level it was not validated on | §50.2
    (G-PROT-50 high-strain arm; also §23.5, §36.4) |`

## 2. Corrections to proposed fixes, with evidence

1. **V3-04, GF-41: recomputation and reproducibility.**
   - **Closed form.** For first-order release dX/dt = k(1 − X) and β = hA/(m·c_p):
     θ(t) = T − T_b = (T₀ − T_b)e^{−βt} + ΔT_ad·k/(β − k)·(e^{−kt} − e^{−βt}).
   - **The auditor's case.** k = 1/120 s⁻¹, β = 1/60 s⁻¹, T₀ = 296.15 K, T_b = 323.15 K and ΔT_ad = 10 K give
     θ = 10e^{−t/120} − 37e^{−t/60}. The maximum is at e^{−t/120} = 5/37 (t = 240.18 s), where θ = 25/37 K.
     T_peak = 323.8257 K. A numerical solve (`solve_ivp`, rtol 1e-11) agrees.
   - **Against the bounds.** The peak is above the old bound, 306.15 K, and below the corrected bound, 333.15 K.
   - **Why the parameters must be stated.** The peak depends on k: for k = 1/30 to 1/600 s⁻¹ it is 323.150–323.904 K.
     The violation of the old bound holds for every k, but the quoted 323.826 K is reproducible only with k and β
     given. The plan text now states both.
   - **Property test.** 400 seeded random routes: 1–3 boundaries with time-switched temperatures, autocatalytic
     Arrhenius release and T-dependent c_p. The old bound was violated 106 times and the corrected bound 0 times
     (smallest margin 0.50 K).
   - **Derivation checked.** Take t* as the last time with T ≤ T_ref. On (t*, t] every boundary term is a loss, so
     ∫m·c_p dT ≤ ∫q_rxn ≤ Q_max, and T − T_ref ≤ Q_max/(m·c_p,min). The plan states this, and adds that a hotter
     boundary is a *source* while T < T_b.
2. **V3-06, GF-40.** Three corrections:
   - **(a) Oracle path.** "Match `BilinearBatchNetwork`" would make `fchem-process` tests call FrankenSim code. §16 says
     "every evaluation of an fs-material law happens in the worker", and the AR01 defaults may leave no host running the
     worker (I-RT). The arm therefore compares against a committed, hash-pinned trace captured through the worker, and is
     never a dependency of `fchem-process`.
   - **(b) Tolerance.** The audit's "within the sum of the two declared budgets" is replaced by the fixture's declared
     tolerance. `contracts/part-02.md:5516-5517` at `fc82b4ab2e` says "Reported error estimates are not certified
     global bounds".
   - **(c) Identity.** For `a A + b B`, the law is dξ/dt = (k/V)(n_A0 − aξ)(n_B0 − bξ) (`contracts/part-04.md`
     "Finite-batch reaction with reagent depletion"). That gives d ln B_i/dt = −b_i·k_i·c_A, so the identity is
     B₁/B₁₀ = (B₂/B₂₀)^(b₁k₁/(b₂k₂)). The audit's k₁/k₂ holds only for unit coefficients on B.
   - **Numerical check (`gf40.py`, DOP853).** The general form holds to ≤ 1e-11 relative in all three cases, including
     a ≠ 1. With b₁ = 2, the k₁/k₂-only form is wrong by 100%.
   - The FACT clauses (1..=32 models, a shared consumed reagent, fixed V/T, RK4 step doubling, not stiff, no product
     feeding a reactant) were each confirmed at lines 5502–5525.
3. **V3-08, ledger-4 arm.**
   - **Recomputation.** The numbers were recomputed twice: by quadrature (scipy `quad`) and by closed-form integrals
     (antiderivative of erfc; ∫τ^{−½}e^{−a/τ}dτ). At 8 K and 300 s:
     - surface 21,798.024312;
     - liquid 2,913.582865;
     - solid, front to plane 3,054.153814;
     - latent 11,664.809840;
     - through the plane 4,165.477793.

     The closed-form residual is 9.1e-13. The plane passes 19.109% of the surface heat.
   - **Other cases.** At 4 K the plane passes 11.34%; at 0 K it passes 0.
   - **Roots.** λ = 0.220016272743, 0.189133632133 and 0.164309394447. Brent and bisection agree to 3e-17.
   - **Front-flux check.** The front receives 612.493679 and conducts 275.759624, with a jump residual of 6e-14.
   - **Additions to the plan text.**
     - Sensible heat is counted from T_i. The liquid figure 2,913.583 includes warming the melted layer from T_i to
       T_m (2,332.98 J·m⁻²). Without that convention, a reader recomputing from T_m gets 580.621.
     - The front reaches 10 mm only at t = 1,984 s, so the plane stays in the solid over the arm.
     - A ≥ 100 mm domain changes the ledgers by under 1e-5 J·m⁻²: the heat through 100 mm by 300 s is 4.47e-6.
4. **V3-12.** The cellular law carries E_s*(ω, T) through the correspondence principle (§16.1). "The temporary part and
   a finite-frequency plateau never do" is true for the equilibrium E_s fed from the SR1b bracket. Left unscoped, it
   would seem to forbid a measured dynamic E_s*, so it is scoped to "the cellular law's equilibrium solid modulus".
5. **V3-13.**
   - The proposal required "≥ 2 compression levels held out from its fit" of *both* finite-strain providers and
     protocol surrogates.
   - S09's scope qualification (`R3X_deep_review_external.md` §S09) says a surrogate for "a fixed high-strain protocol"
     takes its authority from protocol-specific validation. §36.4 admits it "on hold-out data at the same strain". A
     fixed-strain surrogate cannot be held out on levels it does not model, so the proposed rule was unsatisfiable for
     it.
   - The rule is now split:
     - a finite-strain provider needs ≥ 2 held-out levels, and its `admitted_max_strain` is the highest level so
       validated;
     - a surrogate is admitted only at its own protocol strain, dwell, recovery time and environment, on held-out
       specimens there, and serves no other level.
   - The mechanism-declaration refusal names `FCHEM-PROT-STRAIN-DOMAIN`. PD-223 is phrased "is refused".
6. **V3-17 (reconciliation rule 6).**
   - The proposed G-WEDGE-02 row 2 required "the capsule population reproduces GF-60". That would make BD-400 a blocker
     of G-WEDGE-02, against R4-cc_4-02's rule that shelving never blocks BD-180 or G-WEDGE-02.
   - The row now cites BD-400's shelved-input form: its §54.9 record and KILL-RUNG-61's fallback (§56.7 item 5). This
     matches BD-169 as I-DEL edited it.
   - §38.3's fallback cell ("refused until the variant exists") now reads "until the population or an admitted
     reduction exists".
7. **V3-20 and V3-22.** Wording only: the provenance tag in V3-20, and the transition names in V3-22 (see §1).

Other recomputations, all confirmed:
- Binomial(200, 0.05): P(X ≤ 18) = 0.9942 (V3-03, for I-PROC).
- 0.5⁴ = 0.0625 and 0.5⁵ = 0.03125.
- Film: L²/α = 0.036 s and Bi = 0.003–0.015.
- Foam core: L²/α = 1.5625 h.
- Coupon: Bi = 0.625 and 3.125.

## 3. Counts affected (for the consolidation pass)

- App. K header "### PD — Planted defects (108)": +2 (PD-222, PD-223).
- §48 row in the Part map ("108 planted defects across the plan (App. K)"): +2.
- App. K total ID rows: +2.
- No gate, kill, OPEN, GF, refusal-code, ADR, bead or edge count changes. The G-GYM-01 GF list in §54.4 gains GF-54,
  but that is a list, not a count. G-PROT-50 gains an arm, not a gate.
- §56 line and crate counts: unchanged. My bead edits change text only (BD-088, BD-130, BD-187, BD-302, BD-351,
  BD-353), with no dependency changes.
- `check_beads_dag.py`: cycle-free, 257/257, no unknown or not-earlier dependency.
  - It still fails the negative controls "WK0/WK1 without BD-180 → BD-400 not orphaned". BD-400 gained dependents from
    I-DEL's and I-PROC's edits, as I-DATA's note 7 also records. That is not from my edits.

## 4. Cross-integrator notes

1. **I-DEL, §54.5 M2 artifacts.** "J-A-04 (physical part scored on MVC-1 data with PROT-CS-03; BD-187)" has no strain
   qualifier (S09; Low). BD-187 now carries it. Suggested: "… at strains inside each provider's `admitted_max_strain`
   (INV-PROT-50)".
2. **I-DEL, §56.7 item 5.** G-WEDGE-02 row 2 now cites "§56.7 item 5" for BD-400's shelved form. Keep that paragraph
   (or update the cite) if it moves.
3. **I-PROC, BD-302.** I inserted one phrase into its "Done when": "its two-channel shared-NCO arm (selectivity
   identity and the committed `BilinearBatchNetwork` trace)", after "GF-40 against the closed-form bilinear second
   order". The corrected GF-41 bound needs no BD-302 text change; its seeded random-route property test now holds.
   Please preserve the inserted phrase if agy_1-04's wiring edits touch this row.
4. **I-PROC, V3-02 and V3-03 proposed text.** It carries "R3X audit V3" provenance ("(R3X review, S01, A03; R3X audit
   V3)", "(… α = 0.05; R3X audit V3)", "(R3X audit V3)"). Under the brief's style rule these should be "(R3X review,
   S01)". When this log was written the plan held no "R3X audit" text. The V3-03 null bound P(X ≤ 18 | 200, 0.05) =
   0.9942 recomputes correctly. G-RUNG-140's PROT-TOUCH-02 "Q(t) with its four ledgers" is consistent with V3-08's
   ledger-4 arm.
5. **I-SUB or owner of BD-132 (J-B-03, M1).** "PROT-DMA-01 … from a measured master curve" is acceptable, because
   `FCHEM-PROT-TTS-INVALID` refuses two-Tg data upstream (NS-03, §36.1). A consolidation pass may add "or, for a
   two-Tg film, a single-temperature card (§20.4)" for symmetry with V3-16. Optional; no edit made.
6. **I-RT.** GF-40's new two-channel arm is designed to need no worker at test time: the identity runs in
   `fchem-process`, and the network comparison uses a committed trace. It does not add to the "`Unavailable` without a
   worker" set.
