# R3X integration log: I-S2 (S10–S12, S14–S21, S23)

Integrator I-S2. Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, edited only with exact-string Edit calls.
ID block 60–69 (ADR-060–069), beads BD-400…449. Verification scripts (read-only, scratchpad):
`checks1.py`–`checks6.py` under the session scratchpad `is2/` directory.

## Dispositions at a glance

| Entry | Disposition | Main plan sections |
|---|---|---|
| S10 physical aging | Adopted as planned capability | §9.3, §9.3.1 (new), §9.8, §20.1, §23.3, §24.2, §30.5, §39.2, §39.5, §39.7 |
| S11 beyond one master curve | Adopted as planned capability | §12.2, §15.3, §20.1, §20.4 (new), §36.1 |
| S12 PCM recharge population | Applied with correction | §9.3, §12.1, §12.2, §16 table, §16.3, §16.8 (new), §18.4, §23.3, §30.5, §38.6, App. E.12 |
| S14 normal adhesion lane | Adopted as planned capability | §12.2, §12.6, §16 table, §16.9 (new), §23.3, §39.5, §39.7 |
| S15 evolvable surface | Applied | §9.3, §9.8, §23.3, §30.5, §39.2, §39.7 |
| S16 GC descriptor algebra | Applied | §14.1, §14.4, §48.5 (CG2-06) |
| S17 force-field identity | Applied | §17.1, §17.2, §17.6, §18.1, §48.5 |
| S18 ensemble verification | Applied | §17.1, §17.3, §17.6, §17.7 table, §48.5, §48.6 |
| S19 network builder | Applied | §17.1, §17.7 table, §48.6 |
| S20 barrier slots | Applied | §12.1, §12.2, §18.1, §18.5 (new), App. E.15 |
| S21 TB runtime | Applied | §17.7 (BET-14 text), §18 table, §18.1, §18.5 table, §21, §54.9 |
| S23 four features | Adopted as planned capability | §12.1, §18.5, §26.6 (new), §30.5, §38.6, §38.10 (new), §54.9 |

Counts: Applied 7 (S15–S21); Applied with correction 1 (S12); Adopted as capability 4 (S10, S11, S14, S23); OPEN 0
(one sub-question of S12 is OPEN-RUNG-60, with a fail-closed default; the entry itself is applied).

## Per entry

### S10 — physical aging as structural state
- **Disposition.** Adopted as planned capability.
- **Verification.** Model forms (TNM, Struik aging shift) are standard and marked [U]; no numerical claim was made
  beyond the plan's own facts (J-B hard phase 20–25 K below its upper Tg at skin temperature, §15.3, C108/C109).
- **Plan changes.** §9.3 new state row; new §9.3.1 (per-family optional `structural` slot, `glass_in_window` flag,
  measured coupling only, rejuvenation and annealing as route segments, erase-and-retest attribution); §9.8 registers;
  §20.1 conditional adapter `fchem-structural-relaxation-<model>`; §23.3 PROT-AGE-60 row and the
  `enthalpy_relaxation_aging` readout on PROT-DSC-01; §24.2 slot comment and the structural-history mandatory axis;
  §30.5 key; §39.2 `CoatingState.structural`, table row and paragraph; §39.5 row 8 (UA-61); §39.7 card row.
- **New IDs.** INV-DUR-60; G-DUR-60; KILL-DUR-60; PROT-AGE-60; UA-61; ADR-064; BD-404 (M2); §56.6 M3 row;
  `FCHEM-DUR-STRUCTURAL-STATE-UNKNOWN`, `FCHEM-DUR-AGING-UNSEPARATED`; key `enthalpy_relaxation_aging`.
- **Cross-references.** I-S1 S09 (compression-set recovery) and S05 (migrant ledger, §39.2) left untouched.

### S11 — upgrade path beyond single-master-curve rheology
- **Disposition.** Adopted as planned capability.
- **Verification (python3, `checks6.py`).** Synthetic film: two passive phases in parallel (hard fraction 0.4), 11-term
  Prony each, Arrhenius shifts 80 and 300 kJ/mol, 0.01–100 Hz. The best single horizontal shift, chosen with the
  held-out 32 °C isotherm known, leaves 0.0511 decades in E′ and 0.0513 in E″ (22 → 32 °C) and 0.040 (32 → 42 °C);
  the thermorheologically simple control (300/300) leaves ≤ 0.0005. A grid fit of the two shift laws and phase
  fraction to the 12, 22, 42, 52 °C isotherms recovers the truth (EaA 80, EaB 300 kJ/mol, φ 0.40) and the held-out
  isotherm exactly (`checks4.py`). An earlier variant of the check (`checks4.py`'s global Arrhenius-shift arm,
  0.35 decades) was discarded as unreliable: its shift search was clipped by the narrow frequency window.
- **Plan changes.** New §20.4 (phase-specific spectra and shift laws, morphology coupling, passivity by construction,
  stage-1 interpolation inside the measured hull, stage-2 extrapolation after validation, routing of two-Tg data);
  §20.1 adapter row; §12.2 slot row; §15.3 sentence (SR1b seeds a phase plateau only); §36.1 sentence (refused data
  are routed to the provider, refusals kept).
- **New IDs.** G-RUNG-60; KILL-RUNG-62; GF-61; `FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL`; §56.6 M3 row (after BD-165).
- **Cross-references.** `FCHEM-PROT-TWO-TG`, `FCHEM-PROT-TTS-INVALID` and INV-RUNG-17 unchanged.

### S12 — PCM recharge as a population of nucleation and growth histories
- **Disposition.** Applied with correction.
- **Correction.** The assignment said "the new induction-time measurements (PROT-DSC-04) feed it". In the live plan
  PROT-DSC-04 is J-B's **oxidation**-induction time (§23.3, §39.7). The crystallization induction-time distribution
  comes from PROT-DSC-02's isothermal hold at T_return (key `crystallization_induction_time`) and PROT-DSC-03's
  N-cycle series. The plan therefore cites those, and adds a dedicated recharge panel, PROT-DSC-60.
- **Verification (python3, `checks2.py`).** Volume nucleation τ ∝ R⁻³ with 60 s at 5 µm gives 7,500 s at 1 µm and
  60,000 s at 0.5 µm. Two equal-latent populations (5, 1 µm): recovered fraction 0.320, 0.440, 0.538, 0.691, 0.983 at
  60 s, 120 s, 600 s, 3,600 s, 7 h; surface law (τ ∝ R⁻²): 0.336, 0.471, 0.665, 0.955, 1.000. A complete-
  crystallization scalar fitted to 0–120 s (τ = 174 s) predicts 0.968 at 600 s; a free-amplitude scalar (a = 0.511,
  τ = 61 s) predicts 0.511 and never recovers. Lognormal sizes (median 3 µm, σ_ln 0.6): volume-weighted uncrystallized
  0.0143 after 600 s and 0.001 after 3,600 s.
- **Plan changes.** New §16.8 (populations, hazard with volume and surface terms, growth, phase states, explicit
  tail, enthalpy closure, quenched versus annealed heterogeneity, scalar reduction admitted per task, GF-60);
  §16 module row (h); §16.3 gap sentence; §12.1 diagram; §12.2 slot rows (`nakamura_rate` as reduction; new
  `pcm_population::hazard`); §9.3 J-A row; §18.4 population output; §23.3 DSC row (PROT-DSC-60); §30.5 key;
  §38.6 card row; App. E.12 population form; §54.9 SRM-PF row.
- **New IDs.** INV-RUNG-65; G-RUNG-61; KILL-RUNG-61; OPEN-RUNG-60; GF-60; PROT-DSC-60; UA-62; BD-400 (M2, above
  BD-169; BD-169 now depends on BD-400); `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`; key `recharge_latent_fraction`;
  §56.6 M3 row.
- **Cross-references.** I-S1 owns S07 (TASK-J-A-02-01's melting inequality, §38.5): not edited; §16.8 states that
  the task consumes the population result. I-A's §20A.4 already names `pcm_population::as_made_intact_fraction`
  (§16.8), which now exists.

### S14 — normal-adhesion and debonding research lane
- **Disposition.** Adopted as planned capability (lane).
- **Verification.** Known limits cited [U] (Kendall flat punch F = √(8πa³E*w); JKR pull-off 1.5πRw); the Gent–Schultz
  form G = w(1 + φ(a_T v)) is [U]. No product number asserted.
- **Plan changes.** New §16.9 (inputs including §16.7's swelling stress, model, limits, permission, gates); §16
  module row (i); §12.2 slot row; §12.6 sentence; §23.3 probe-tack row and PROT-TACK-60 row; §39.5 row 6 (UA-60
  replaces "none filed"); §39.7 card row; §30.5 key.
- **New IDs.** G-RUNG-62; KILL-RUNG-60; PROT-TACK-60; UA-60; key `probe_tack_curve`; §56.6 M3–M4 row.
- **Cross-references.** Acceptance unchanged (D-006, INV-GYM-17, `FCHEM-PROT-NO-ADHESION-LAW`,
  `FCHEM-GYM-TACK-BY-MODULUS`); endpoint admission via I-EP1's EP-02, EP-03 and S22; OPEN-WEDGE-05 for perception.
  I-S1's §16.7 already points to this lane; I-A's §20A.2 cites §16.9 for post-gel shrinkage stress.

### S15 — evolvable surface model
- **Disposition.** Applied (the "not a fourth modelled variable, no kinetics" rule replaced by a typed transition
  interface with an empirical first provider).
- **Verification.** No numbers; mass-closure and footprint rules are definitional.
- **Plan changes.** §9.3 J-B surface row; §39.2 paragraph, `CoatingState.surface` comment, `SurfaceTransitionCard`
  struct, table row; §23.3 PROT-AGE-07 row (virtual runs inside an admitted card's box), PROT-SURF-01 row
  (evaluation area), new PROT-SURF-60 row; §30.5 keys; §39.7 card row; §9.8 registers.
- **New IDs.** INV-DUR-61; G-DUR-61; KILL-DUR-61; PROT-SURF-60; ADR-060; BD-403 (M2, after BD-354);
  `FCHEM-DUR-SURFACE-MASS-UNCLOSED`, `FCHEM-GYM-TACK-BY-FRICTION`; keys `additive_surface_coverage`,
  `surface_liquid_mass`, `wipe_extract_mass`; §56.6 M3 row.
- **Cross-references.** G-WEDGE-02 row 6 count stays three (stated in §39.2 and BD-403); I-S1 S05 migrant ledger.

### S16 — group-contribution descriptor algebra
- **Disposition.** Applied.
- **Verification.** 2- and 3-methylpentane share first-order groups (3 CH₃, 2 CH₂, 1 CH); normal boiling points about
  333.4 and 336.4 K are quoted [U] (not re-fetched).
- **Plan changes.** §14.1 (base-partition coverage; typed descriptor algebra; completeness audit; trace; isomer test);
  §14.4 table (INV-RUNG-09 reworded to base partition, INV-RUNG-60, G-RUNG-63) and failure modes; §48.5 CG2-06
  criterion (all prescribed terms, never a fitted aggregate).
- **New IDs.** INV-RUNG-60; G-RUNG-63; BD-401 (M1, above BD-114; BD-114 now depends on BD-401);
  `FCHEM-RUNG-CORRECTION-INCOMPLETE`.

### S17 — charge model and exact conventions in force-field identity
- **Disposition.** Applied.
- **Verification.** Fetched `openff-2.2.1.offxml` (openforcefields repository): vdW `scale14="0.5"`, Lorentz–Berthelot,
  cutoff 9 Å, switch 1 Å; Electrostatics `scale14="0.8333333333"`, Ewald3D-ConductingBoundary; `ToolkitAM1BCC` and
  `LibraryCharges` handlers. Relative difference 0.8333 against 0.8333333333 is 4.0×10⁻⁵ (python3), so one 1-4 pair's
  Coulomb energy moves by 4.0×10⁻⁵ relative; total-energy parity at 10⁻⁶ fails once the 1-4 electrostatic term exceeds
  2.5% of the compared energy.
- **Plan changes.** §17.1 system row (source decimal strings, Sage values), `ForceFieldRef` struct with `variant_id`;
  §17.2 charges row; §17.6 battery and same-variant parity; §18.1 purpose (2); §48.5 CG2-60.
- **New IDs.** INV-RUNG-61; G-VV-CG2-60; PD-169; ADR-061; `FCHEM-RUNG-FF-VARIANT-UNADMITTED`; §56.6 M3 row.
- **Cross-references.** OPEN-RUNG-02 and KILL-RUNG-07 unchanged.

### S18 — verify ensemble distributions, not only NVE drift
- **Disposition.** Applied.
- **Verification (python3, `checks2.py`).** Instantaneous-T relative SD √(2/N_f): 0.082 (N = 100), 0.0258 (1,000),
  0.0082 (10,000). Ideal-gas MC NPT (N = 100, P = k_BT = 1): with the N·ln(V′/V) Jacobian mean V 100.8 and variance
  100.1 (theory 101, 101); without it mean V 0.999 (= k_BT/P). χ² variance test, α = 0.01 one-sided, power 0.9:
  variance ratio 0.5 needs n_eff 60, 0.8 needs 537, 0.9 needs 2,372, 1.1 needs 2,842, 1.2 needs 772. An exact
  velocity rescale has zero kinetic-energy variance.
- **Plan changes.** §17.1 thermostat row (two separate verification classes; `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`);
  §17.3 W7 pilot (NPT density needs sampler arms); §17.6 battery; §17.7 table pointer; §48.5 CG2-61; §48.6 CG3-60;
  §54.9 SR3 crate row.
- **New IDs.** G-VV-CG2-61; G-VV-CG3-60; PD-167; PD-168; BD-402 (M1, above BD-120; BD-120 now depends on BD-402);
  `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`.
- **Cross-references.** I-EP2 EP-20 (stochastic tests apart from fixture liveness) cited in BD-402.

### S19 — avoid bias when realizing network graphs in 3-D
- **Disposition.** Applied.
- **Verification.** Cycle rank ξ = ν − μ (ν strands, μ junctions, as in §15.2) is a graph invariant; no numbers.
- **Plan changes.** §17.1 network-builder row (graph-first default; `SpatialCure` as a separate provider; interval
  agreement is not evidence); §17.7 table (INV-RUNG-64); §48.6 CG3-61.
- **New IDs.** INV-RUNG-64; G-VV-CG3-61; `FCHEM-RUNG-TOPOLOGY-ALTERED`; §56.6 M3 row.

### S20 — environmental, free-energy-aware barrier slots
- **Disposition.** Applied.
- **Verification (python3, `checks1.py`).** RT(300 K) = 0.5962 kcal/mol: δ = 1, 1.58, 2.673, 5 kcal/mol give 5.35×,
  14.2×, 88.6×, 4,390× (E.15 confirmed); 10.4 kcal/mol gives 3.8×10⁷. k_BT/h(300 K) = 6.25×10¹² s⁻¹. Standard state
  1 atm → 1 M at 298.15 K: RT ln 24.47 = 1.894 kcal/mol (1.910 at 300 K), a factor 24.5.
- **Plan changes.** §12.2 slot table (`relative_barrier` replaced by `reference_fragment_barrier`, state-insensitive,
  plus new state-sensitive `activation_free_energy`); §12.1 diagram; §18.1 two-type design; §18 lane table; §18.5
  table (INV-RUNG-63, G-RUNG-65); App. E.15 (meaning of δ, Eyring, standard state).
- **New IDs.** INV-RUNG-63; G-RUNG-65; ADR-062; `FCHEM-RUNG-BARRIER-STATE-MISMATCH`; §56.6 row at SRM-QM entry.
- **Cross-references.** Ordinal ceiling kept; richer providers only through G-RUNG-06 (I-EP1 S22).

### S21 — tight-binding runtime arithmetic
- **Disposition.** Applied (the review's numbers all recompute).
- **Verification (python3, `checks1.py`).** 0.14 s × 1,500 = 210 s; 0.70 s × 6,500 = 4,550 s = 75 min 50 s, 950 s
  (26.4%) over 3,600 s. At 0.70 s per gradient, 5,142 gradients fit with no reserve, 4,628 with 10% and 4,114 with 20%;
  at 0.14 s all 6,500 fit (910 s). Sampling ×10–100: 2,100–455,000 s. DFT 3–5 single points 270–2,550 s (fits).
- **Plan changes.** §18.1 costs; §18 lane table; §17.7 BET-14 sentence; §21 cost row; §54.9 SRM-QM row; §18.5 table.
- **New IDs.** INV-RUNG-62; G-RUNG-64.

### S23 — four cross-project features
- **Disposition.** Adopted as planned capability (all four).
- **Verification.** Short-time one-sided uptake 2Kc₀√(Dt/π) depends only on K√D; plateau Kc₀L fixes K; half-time
  ∝ L² (diffusion-limited, Dt/L² ≈ 0.049 for a sheet exposed on both faces [U: Crank]) against ∝ L (surface-limited).
- **Plan changes.** (1) New §38.10 comfort mode, §30.5 keys, §38.6 PROT-COMF-60 row, TASK-J-A-60-01. (2) and (4) New
  §26.6 (`study.envelope`, robust Pareto map, `study.identify`). (3) New §18.5 rare-event modules in `fchem-rung-md`
  and `fchem-rung-qm`, §12.1 diagram line, §54.9 lane row.
- **New IDs.** G-GYM-60, G-GYM-61, G-GYM-62; G-RUNG-66; PROT-COMF-60; TASK-J-A-60-01; §56.6 rows (M3; M4+).
- **Cross-references.** I-A's §28A lanes A01 (coupled graph), A02 (impossibility witnesses), A05 (mechanism
  equivalence) and A08 (economics) are referenced, not duplicated; I-EP2's EP-16 and EP-22 for the experiment-design
  state; A06 and `FCHEM-CLM-PERCEPTION-UNQUALIFIED` (I-A) for perception.

## Cross-cutting

- **ADR-063** strengthens ADR-015 (ADR-015's App. J row amended to cite it): every research module added here is a
  designed, gated lane, shelved with its record, never dropped. The SR3 G-RUNG-05 battery gains CG2-60, CG2-61, CG3-60
  and CG3-61 (§17.6, §54.9).
- **Refusal codes** added in §29.6's complete register as three new area rows (DUR, GYM, RUNG; R3X S10–S20) and in
  App. K: 11 codes.
- **Beads.** BD-400 (above BD-169), BD-401 (above BD-114), BD-402 (above BD-120), BD-403 and BD-404 (after BD-354).
  Dependency edits: BD-114 += BD-401; BD-120 += BD-402; BD-169 += BD-400. Beyond-M2 work is nine §56.6 rows.

## Consolidation notes

1. PD-60…PD-66 existed before R3X. Per the lead's correction, this block's planted defects use PD-160…169: PD-167
   (exact velocity rescale), PD-168 (MC volume move without the Jacobian), PD-169 (0.8333 for 0.8333333333). They
   were first minted as PD-67…69 and renumbered; no PD-6x reference of this block remains (grep). Every other family
   in the 60–69 block was checked free before minting (G-RUNG, G-DUR, G-GYM, G-VV-CG2/CG3, INV, KILL, OPEN-RUNG, UA,
   GF, PROT, ADR-06x, TASK-J-A-60).
2. The assignment's "PROT-DSC-04 induction-time measurements" refers to the wrong card: PROT-DSC-04 is oxidation-
   induction time. Crystallization induction data are PROT-DSC-02 (hold) and PROT-DSC-03, plus the new PROT-DSC-60.
3. §16.7 belongs to I-S1 (swelling); this block added §16.8 (capsule population) and §16.9 (debond). Several
   integrators' text already points to those numbers (I-A §20A.2, §20A.4; I-S1 §16.7).
4. BD-146's text still says the M2 schema's `surface` slot is "measured-only … not a modelled variable"; BD-403
   evolves it afterwards. The G-WEDGE-02 row-6 count stays three; the consolidation pass may want one sentence in
   BD-146 pointing to BD-403.
5. TASK-J-A-05-01 already existed (latent retention); the comfort task is TASK-J-A-60-01.
6. The §18 register table now starts under §18.5's heading and holds §18's older rows (INV-RUNG-16 … OPEN-RUNG-13)
   after the new ones; the pass may split it.
7. G-VV rows were added in §48.5/§48.6 only (CG2-60, CG2-61, CG3-60, CG3-61); §50.3's "67 G-VV gates" and every App.
   K header count, §50.0/§51.0/§53.0 summary and §56.1 graph count need regeneration.
8. §12.2's slot `fchem-durability::<channel>::relative_barrier` was renamed `reference_fragment_barrier`; no other
   occurrence of the old name remains, but downstream bead text minted later should use the new names.
9. OPEN-RUNG-60 is an evidence question (no owner ruling), so it has no §53.2 row.
10. The GF-61 fixture's claim is about machinery (the fitted model class contains the truth); the plan text says so.
