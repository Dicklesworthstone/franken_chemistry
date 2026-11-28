# R3X integration log: I-EP2 (EP-05 to EP-10, EP-15 to EP-23)

Integrator I-EP2. Source: `R3X_deep_review_external.md`. Brief: `DEEP_REVIEW_INTEGRATION_BRIEF.md`.

All plan edits were made with the Edit tool as targeted exact-string replacements. Every statistical figure below was
computed with python3 (numpy and scipy). The scripts are in the session scratchpad,
`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/395f2f7d-bc20-42e3-902f-30854d7a1c3c/scratchpad/iep2/`
(v1 to v12). Simulated rates are Monte Carlo estimates from 2,000 to 20,000 replicates, with the seeds fixed in each
script.

ID block: 80–89 (INV, G, OPEN, CG), ADR-080…089 and BD-500…549. Planted defects use PD-180…189, following the
lead's correction; no PD-18x existed before.

## Dispositions

| Entry | Disposition |
|---|---|
| EP-05 | Applied |
| EP-06 | Applied with correction |
| EP-07 | Adopted as capability |
| EP-08 | Applied |
| EP-09 | Applied with correction |
| EP-10 | Applied |
| EP-15 | Applied |
| EP-16 | Adopted as capability |
| EP-17 | Applied |
| EP-18 | Adopted as capability |
| EP-19 | Applied |
| EP-20 | Applied |
| EP-21 | Applied |
| EP-22 | Adopted as capability |
| EP-23 | Applied |

Totals: Applied 9, Applied with correction 2, Adopted as capability 4, OPEN 0. Three decisions inside adopted
capabilities stay open with fail-closed defaults: OPEN-CLM-80, OPEN-DUR-80 and OPEN-GYM-80.

---

### EP-05: typed error-control targets (FWER, FDR, FDX, per-claim)

- **Disposition.** Applied.
- **Verification.**
  - Code. In fs-eproc, `e_benjamini_hochberg` is documented as FDR control (`lib.rs:478-483`), and `fcr_flag`
    applies it to coverage claims (`hardening.rs:296-304`). `CoverageClaim::new(name, alpha)` uses `alpha` as the
    betting null mean (`hardening.rs:256-263`), so one `f64` carries both a miscoverage level and a test level.
  - Computed. Ten e-values of 25 at α = 0.05: e-BH (thresholds 200/k) rejects all ten. Bonferroni on e-values
    (e ≥ 200) rejects none, and Holm on p = 1/e = 0.04 (first threshold 0.005) rejects none.
  - Simulated. On the planted e-BH configuration, FWER is 0.1189 while FDR is 0.0205. An FDR list therefore cannot
    stand in for an FWER endpoint.
- **Sections.** §6.5 (ER-V statistic typed; FWER is the default); §6.9 OPEN-CLM-02 retyped; §10.5 typed-targets
  DESIGN with `ErrorControlTarget { Fwer, Fdr, Fdx, PerClaim }` and the newtypes `TestAlpha`,
  `CoverageMiscoverage`, `FailureLimit` and `FdrTarget`; §10.6 INV-CLM-80 and G-CLM-80; §7.6 family table;
  §29.6; §49.1 `claim_form`; §49.3 rule 14; §50.2; §53.1 OPEN-CLM-02†; App. E E.17.
- **New IDs.** INV-CLM-80; G-CLM-80 (M2, BD-500); PD-182; `FCHEM-CLM-ERROR-TARGET-MISMATCH`; BD-500;
  ADR-080 (shared).
- **Cross-references.** OPEN-CLM-02 already existed and was amended in place, keeping its ID. Admission thresholds
  remain I-EP1's (§6.0, the GR table); this entry only types them.

### EP-06: monitor semantics and restarts

- **Disposition.** Applied with correction.
  - The review's claim that a stored monitor fails its guarantee is right only for scheduled fresh starts that
    recycle the full α. A single e-process keeps Ville's bound.
  - A confidence sequence is compared with the tolerance ε, not with 1/α. Only the betting e-process uses the 1/α
    threshold.
  - The plan now tests "conditional miss rate ≤ ε" with ε and α as separate types. Restarts follow a registered
    spending sequence α_r = α/[r(r+1)].
- **Verification.**
  - All-miss stream at ε = 0.2, α = 0.05: the mixture lower bound first exceeds 0.2 at n = 3 (0.25, against 0.137
    at n = 2), and the betting process crosses 1/α at n = 9. An all-covered stream gives no alarm.
  - Boundary stream: false-alarm rate 0.022. A stream with miss probability 0.35 demotes in 100% of runs, with a
    median of 61 observations.
  - Restarts that recycle α give a false-alarm rate of 0.415 over 50 starts and 0.545 over 200. With spending, none
    of the runs gave a false alarm.
  - Twenty families at α each give a family-wise false-alarm rate of up to 0.64.
- **Sections.** §6.5 stored-monitor row; §10.3 monitor-semantics DESIGN and registration/restart DESIGN; §11.3
  lifecycle note and coverage/drift row; §11.4 G-CLM-07 rewritten, INV-CLM-81, OPEN-CLM-80; §7.6 family table;
  §29.6; §50.2 G-CLM-07†; §53.1 OPEN-CLM-80†; BD-159 (dependencies BD-500 and BD-505).
- **New IDs.** INV-CLM-81; OPEN-CLM-80 (default: ε equals the nominal rate, α_r = α/[r(r+1)], betting variant;
  deadline M2, BD-159); `FCHEM-CLM-MONITOR-UNREGISTERED`.
- **Cross-references.** G-CLM-07's false-alarm arm is judged under EP-20's operating-characteristic (OC) envelope.

### EP-07: allocation, blocking and the experimental-unit hierarchy

- **Disposition.** Adopted as capability.
- **Verification** (20,000 replicates).
  - Run-order drift of 1.0 SD with a true effect of 0: the confounded design gives a false-positive rate of 0.456;
    randomized complete blocks give 0.050.
  - Two temperatures × 3 chambers × 10 coupons, ICC 0.2: counting coupons as units gives 0.252; analysing chamber
    means (df = 4) gives 0.048. The design effect is 2.80, so the 60 coupons carry n_eff ≈ 21.4.
  - At an effect of 1.0 SD, power planned for 60 independent coupons is 0.926. The correct chamber-level power is
    0.355 (simulated 0.357).
- **Sections.** §25.7: the `AllocationPlan`, `ExperimentalUnitHierarchy` and `ProtocolDeviation` structs, the
  computed numbers, INV-GYM-80, G-GYM-80 and OPEN-GYM-80; §29.6; §50.2 G-GYM-80; §53.1 OPEN-GYM-80†; BD-501;
  BD-164 (now depends on BD-501).
- **New IDs.** INV-GYM-80; G-GYM-80 (M2, BD-501); PD-183 (arm a: run order confounded; arm b: coupons as units);
  OPEN-GYM-80 (default: seeded PRNG with the hash committed in the seal; deadline M2 exit);
  `FCHEM-GYM-NO-ALLOCATION-PLAN`; `FCHEM-GYM-PSEUDOREPLICATION`; BD-501; ADR-081 (shared).
- **Owner crate.** `fchem-gym`; no new crate.

### EP-08: second law versus convergence (CG0-06)

- **Disposition.** Applied. The old condition (b), σ(t_end)/σ(0) ≤ 1e-9, tested convergence by t_end, not the
  second law. An honest slow network fails it.
- **Verification.**
  - A ⇌ B with k = 1e-6 s⁻¹, run for 1 h: σ(t_end)/σ(0) = 0.9855, and the residual moves only from 0.100 to
    0.0993.
  - The old rule would need 5.18e6 s (60 days). Every per-step check (σ ≥ 0, G non-increasing) passes.
  - An equilibrium start gives 0/0 under the old ratio.
  - New condition (b): σ_ss/(R·Σ(r_f + r_r)) ≤ 1e-12 at steady state. PD-01 at unit rates gives 9.0e-3, against
    4.3e-32 for the honest network.
- **Sections.** §48.3 CG0-06 (b) replaced, with honest arms for the slow A ⇌ B and the equilibrium start; §48.5
  new CG2-80 (equilibrium-convergence benchmark, reusing PD-26†); §48.14; §48.16; BD-144.
- **New IDs.** G-VV-CG2-80.

### EP-09: causality versus passivity (CG0-10)

- **Disposition.** Applied with correction.
  - The review's point stands: high G′ with low G″ is not noncausal, so the old planted defect was an honest
    material.
  - Correction 1: causality (Kramers–Kronig, KK) and passivity (G″ ≥ 0) are separate checks. A negative-weight
    Prony spectrum is causal but active, so it fails passivity only.
  - Correction 2: the sign convention is fixed as e^{+iωt}, with
    G′(ω) − G′(∞) = (2/π)·PV∫ x G″(x)/(ω² − x²) dx.
  - Correction 3: the time-advanced residuals were recomputed. The first values came from an unreliable oscillatory
    integral over an infinite range, and one draft had a sign error, caught because the honest Maxwell residual
    came out nonzero.
- **Verification.**
  - Honest controls (elastic solid, Maxwell, low-loss plateau) give residuals ≤ 1e-14.
  - PD-180 (negative-weight Prony spectrum): KK holds, and the minimum G″ is −0.107, near 13 rad/s.
  - PD-19, retargeted to a response advanced by t₀ = 0.5τ: KK residuals +0.194, +0.110 and −0.243 at ω = 0.3, 0.7
    and 1.5. The integrals are truncated at X = 5000, and the same truncation drives the honest Maxwell residual to
    0.
  - Band-limited honest data give a residual of about −0.06. They are reported as `kk-unsupported`, never as a
    violation.
- **Sections.** §48.3 CG0-10 rewritten, with new CG0-80; §28.3 KK/passivity detector row; §48.14 ("passive
  phases" line); §48.16; App. K PD-19 row (retargeted); BD-101; BD-145.
- **New IDs.** G-VV-CG0-80; PD-180.

### EP-10: DSC conservation on a finite window (CG3-10)

- **Disposition.** Applied.
- **Verification.** A 240 J/g Gaussian pulse through a first-order lag (τ = 30 s):
  - Full support integrates to 240.000000.
  - Window [0, 150] s gives 192.080 (20.0% lost); [0, 200] s gives 230.949 (3.8% lost).
  - A gain of 1.02 gives 244.8, which is a budget term, not a conservation failure.
  - The tangent-onset shift β·τ is 1.0 K at 2 K/min and 5.0 K at 10 K/min.
- **Sections.** §48.6 CG3-10 rewritten; §29.6; BD-089.
- **New IDs.** PD-181; `FCHEM-PROT-TAIL-UNBOUNDED`.

### EP-15: validity contract versus utility over nulls (G-RUNG-06, GR-2)

- **Disposition.** Applied. Validity comes from the use's risk contract. A `UtilityComparison` against the cheaper
  nulls is mandatory and recorded, but it is not an admission condition.
- **Verification.**
  - n = 37 passes at ≥ 34 successes, with power 0.888 at a true rate of 0.95.
  - A provider at 0.70 beats a 0.30 null in 0.951 of runs, but passes the validity contract in only 0.0011–0.0014
    of them. Beating a weak null is not validity.
- **Sections.** §6.4 GR-2 row; §12.5 heading, item 2 (validity) and new item 2b (utility); §12.7 G-RUNG-06
  fixture arms; §25.5 `UtilityComparison` struct with DESIGN; §50.2 G-RUNG-06†; BD-117.
- **New IDs.** PD-184; ADR-082 (shared).
- **Cross-references.** I-EP1 left G-RUNG-06's "above `SeedPrior`" wording to this entry (their consolidation
  note 3), and it is now replaced.
- **Left unchanged on purpose.** G-CLM-01's ordinal arm (§50.2, "≥ 0.10 above the frozen data-only arm") already
  carries an absolute risk contract (sign accuracy ≥ 0.75). Its data-only margin is the discard permission's
  decision requirement, and it is owned with the GR-3 grant (I-EP1).

### EP-16: campaign state and sequential design

- **Disposition.** Adopted as capability.
- **Verification.**
  - Two-step world (decision loss 100, assay costs 2 and 20): the myopic greedy policy has expected cost 45.00, and
    the exact lookahead (dynamic programming) has 22.00.
  - A shared chamber setup costs 14 when batched and 24 when run separately.
  - A destructive assay makes the reversed order infeasible.
- **Sections.** §26.5: `CampaignState` struct, policy ordering, the computed example and INV-GYM-81; §22 table rows
  (RL; evidence-purchase loop); §22.1 reason (2); §27.4 G-GYM-81; §50.2; §56.6 new M3 row (physical sequential
  design); BD-503.
- **New IDs.** INV-GYM-81; G-GYM-81 (M2, BD-503); BD-503; ADR-081 (shared).
- **Cross-references.** I-EP1 §6.0 rule 6 (campaign stopping) rests on this entry. I-A's A01 coupled graph cites
  it.

### EP-17: decision-focused VOI (G-GYM-08)

- **Disposition.** Applied.
- **Verification.** A candidate dominated on a resolved hard constraint has zero decision value for its unresolved
  soft cells, so any further spend on it is pure cost. This follows by construction from the EP-16 model.
- **Sections.**
  - §27.4: decision-VOI DESIGN, and G-GYM-08 with three arms: (a) the characterization benchmark; (b) decision
    campaigns scored on regret, violations, opportunity loss, time to the first feasible design and cost; (c) the
    PD-186 gaming policies.
  - §26.4 KILL-GYM-05 clarification; §50.2 G-GYM-08; App. K G-GYM-08 meaning; BD-162.
- **New IDs.** PD-186.
- **Cross-references.** I-A's A08 decision economics.

### EP-18: decision authority versus expression (ConditionalPrognosis)

- **Disposition.** Adopted as capability.
  - Lifetime extrapolation stays forbidden as a qualified claim or decision. It is now expressible as a sealed,
    Estimated `ConditionalPrognosis`, with no DUR rung and no grant above `PriorUse`.
  - A roadmap route to decision-grade prediction is designed, with OPEN-DUR-80 as its default.
- **Verification.** In the C141 two-channel world (E₁ = 130 kJ/mol, E₂ = 35–60 kJ/mol, hot window 110–140 °C), a
  single Arrhenius fit overstates life at 25 °C by 50× to 332×, with an apparent Ea of 124–126 kJ/mol. The
  prognosis range across the registered alternatives spans 1.7–2.5 decades, so the hot window cannot identify it.
- **Sections.** §9 header and DUR4 row; §9.1 decision-authority wording and the ConditionalPrognosis DESIGN; §9.7
  struct; §9.8 INV-DUR-01, -02 and -05 amended, plus INV-DUR-80, G-DUR-80 and OPEN-DUR-80; §7.6 family table;
  §29.6; §49.1 `dur_rung`; §49.3 rule 15; §50.2; §51.0; §53.1 OPEN-DUR-80†; §56.6 new M5–M6 row; BD-504; BD-172.
- **New IDs.** INV-DUR-80; G-DUR-80 (M2, BD-504); OPEN-DUR-80 (default: no route, and lifetime requests refuse;
  reviewed at the G-WEDGE-05 exit); `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`; BD-504; ADR-082 (shared).
- **Cross-references.** I-EP1 cites `ConditionalPrognosis` in §39.8 as decision-free.

### EP-19: DUR4 counts computed from the design

- **Disposition.** Applied.
- **Verification** (exact binomial with Clopper–Pearson bounds, α = 0.05). Enrolled count needed for 0, 1, 2 and 3
  failures:

  | q_max | 0 failures | 1 failure | 2 failures | 3 failures |
  |---|---|---|---|---|
  | 0.10 | 29 | 46 | 61 | 76 |
  | 0.05 | 59 | 93 | 124 | 153 |
  | 0.01 | 299 | 473 | 628 | 773 |

  - Planned power at q_max = 0.05: when the true rate is 0.01, n = 59 with zero failures passes with probability
    0.553, and n = 124 accepting ≤ 2 failures passes with 0.872.
  - When the true rate is 0.02: n = 234 accepting ≤ 6 failures gives 0.809, against 0.304 for 59/59.
  - Reusing 59/59 at q_max = 0.01 gives a bound of 0.0495, so it refuses.
- **Sections.** §9.6: horizon DESIGN (H at most the fully ascertained horizon; a shorter-H DUR4 is allowed under a
  24-month cap), plus the computed-count DESIGN with its table, power designs and reuse refusal; §9.8 G-DUR-04
  parameterized; §10.5 G-DUR-04 row; §50.2 G-DUR-04†; §53.1 OPEN-OWN-08 consequence; §56.6 M6 row; BD-147.
- **New IDs.** None.
- **Remaining "≥ 59" mentions.** §0.4, §1.6, §4.2, §5, §34.6, §37.5, §38.7, §39.10, §40, §50.4, §53.2, §54.0,
  §54.8, App. B.3 and App. K still say "≥ 59". §9.6 now states that "≥ 59" elsewhere names the worked design at
  q_max = α = 0.05, so these were left as they are.

### EP-20: gate kinds and operating-characteristic envelopes

- **Disposition.** Applied.
- **Verification.**
  - Honest AR(1) series (φ = 0.9), batch-means SE ratio between 2e4 and 1e4 steps: mean 0.720, SD 0.123. Fixed
    checks at ±5%, ±10% and ±20% of 1/√2 fail 76%, 55% and 23% of honest runs.
  - Mean ln(ratio²) is −0.686 against ln 0.5 = −0.693 (SD 0.34), so the honest test is distributional.
  - The chance that every honest run passes, at a 0.01 false-failure rate, is 0.366 over 100 runs and 4.3e-5 over
    1,000.
  - Envelope: over 500 honest seeds, accept ≤ 11 failures (P = 0.0052 at exactly 0.01; a gate at 3× that rate
    still passes with 0.181). Over 200 planted seeds, accept ≥ 170 detections (P = 0.0095 at power 0.90; power 0.8
    passes with 0.043).
  - A trapped double-well sampler gives left-basin fractions of 1.000 with [1, 1] intervals in every seed started
    in one basin. Dispersed starts expose it.
- **Sections.** §48.2: gate-kind doctrine table, INV-VV-80 and the `GateKind` enum; §48.6 CG3-09 distributional
  test; §48.8 CG5-05 rewritten (PD-185); §48.10 new CGR-80 (M1); §48.14 staging columns; §49.3 rule 7;
  G-DUR-02, G-GYM-03, G-GYM-15 and G-CLM-07 OC clauses; §56.6 M3 MD row; BD-505; BD-101, BD-147, BD-153, BD-159
  and BD-501 now cite and depend on BD-505.
- **New IDs.** INV-VV-80; G-VV-CGR-80 (M1, BD-505); PD-185 (arm b: an every-draw stochastic gate); BD-505;
  ADR-080 (shared).
- **Cross-references.** I-S2's CG2-61 and CG3-60 (S18) are stochastic gates under this doctrine; BD-402 cites
  EP-20. BD-505's e2e check runs I-S2's CG2-61 harmonic-sampler envelope.

### EP-21: evidence-action plans in place of a single deciding measurement

- **Disposition.** Applied.
- **Verification.**
  - k₁k₂ nonidentifiability: (2, 0.5), (1, 1) and (4, 0.25) all give y(1) = 0.367879. No readout of k₁k₂ separates
    them, so the plan returns `NoKnownIdentifyingAction` naming an intervention that varies k₁ alone.
  - Three-hypothesis case: no single assay separates all three, so the plan has two assays and a contingency.
- **Sections.** §7.6 `EvidenceActionPlan` DESIGN and enum; §7.7 INV-CLM-12 and G-CLM-06 rewritten, plus the "False
  cure" failure mode; §11 KU row; §11.2 intro and column "Evidence-action plan (head)"; §29.4 passport text; §50.2
  G-CLM-06†; App. K meanings of INV-CLM-12 and G-CLM-06; BD-502; BD-100; BD-136.
- **New IDs.** PD-187; BD-502 (M1); ADR-081 (shared).
- **Cross-references.** I-EP1 left INV-CLM-12 and the §7.6 `fix` text to this entry (their consolidation note 3).
  I-EP1's tipping point feeds the plan's beliefs. I-A's A02 and A05 cite this entry.

### EP-22: observability through forward measurement operators

- **Disposition.** Adopted as capability.
- **Verification.**
  - An ester-band marker (Δ 0.5, SD 2.0) has a Bayes error of 0.450 at n = 1 and 0.401 at n = 4. It needs
    n ≈ 174 for a 0.05 error.
  - The orthogonal sol-fraction assay has a Bayes error of 0.00135.
  - ATR samples 2–4% of the film thickness, so it cannot identify a bulk state. [U] for the exact depth on real
    films.
- **Sections.** §27.4: observability DESIGN, the `ObservabilityReport` struct, G-GYM-82 and PD-188; §9.5 marker
  independence sentence; §26.5 mechanism-discrimination paragraph; §29.6; §50.2; BD-506; BD-163.
- **New IDs.** G-GYM-82 (M2, BD-506); PD-188; `FCHEM-GYM-UNOBSERVABLE`; BD-506; ADR-081 (shared).
- **Cross-references.** I-A's A05 partial identification cites this entry.

### EP-23: foil as an assignment role

- **Disposition.** Applied.
- **Verification.** No numbers are involved. The logic: a ban keyed to material identity would reject a legitimate
  compliant composite, while a role keyed to the assignment does not. The planted case and the honest control are
  both in G-GYM-83.
- **Sections.** §28.1 role DESIGN, INV-GYM-82 and G-GYM-83 (amending INV-GYM-15); §24.1 Foil bullet; §29.6 first
  table FOIL row; App. K row for `FCHEM-GYM-FOIL-AS-CANDIDATE` amended; §50.2 G-GYM-83 and G-GYM-15†; BD-103.
- **New IDs.** INV-GYM-82; G-GYM-83 (M1, BD-103); PD-189; ADR-082 (shared).
- **Cross-references.** I-A's A04 cites this entry.

---

## New IDs (all entries)

- **ADR.** ADR-080, ADR-081, ADR-082, in App. J after ADR-074.
- **INV.** INV-CLM-80, INV-CLM-81, INV-DUR-80, INV-GYM-80, INV-GYM-81, INV-GYM-82, INV-VV-80.
- **G.** G-CLM-80, G-DUR-80, G-GYM-80, G-GYM-81, G-GYM-82, G-GYM-83, G-VV-CG0-80, G-VV-CG2-80, G-VV-CGR-80.
- **OPEN.** OPEN-CLM-80, OPEN-DUR-80, OPEN-GYM-80; OPEN-CLM-02 amended.
- **PD.** PD-180 to PD-189 (PD-183 and PD-185 have lettered arms); PD-19 retargeted.
- **FCHEM.** `-CLM-ERROR-TARGET-MISMATCH`, `-CLM-MONITOR-UNREGISTERED`, `-DUR-PROGNOSIS-NOT-QUALIFIED`,
  `-GYM-NO-ALLOCATION-PLAN`, `-GYM-PSEUDOREPLICATION`, `-GYM-UNOBSERVABLE`, `-PROT-TAIL-UNBOUNDED`. Each has a
  §29.6 row and an App. K row.
- **BD.** The new beads, with their dependencies and first dependents:

  | Bead | Phase | Depends on | First dependents |
  |---|---|---|---|
  | BD-502 | M1 | BD-098, BD-047 | BD-100, BD-136, BD-503, BD-506 |
  | BD-505 | M1 | BD-058, BD-059 | BD-101, BD-136, BD-147, BD-153, BD-159, BD-501 |
  | BD-504 | M2 | BD-147 | BD-172 |
  | BD-501 | M2 | BD-154, BD-143, BD-505 | BD-164 |
  | BD-500 | M2 | BD-143, BD-050, BD-058 | BD-159 |
  | BD-503 | M2 | BD-143, BD-098, BD-502 | BD-162, BD-506 |
  | BD-506 | M2 | BD-147, BD-502, BD-503 | BD-163 |

  Every bead sits above its first dependent. A script check confirmed that every dependency exists and lies above
  its dependent, and that no bead is an orphan.
- **§56.6 rows.** The decision-grade lifetime route (M5–M6, then beyond the plan; OPEN-DUR-80) and physical
  sequential design (M3). The M6 DUR4 row and the M3 MD row were amended.

## Consolidation notes

1. **G-VV count.** This entry adds three gates: CG0-80 (M2, with CG0-10), CG2-80 (M2) and CGR-80 (M1). The
   §48.14 staging tables, the §50.3 count, BD-136's "17 gates … (46 live)", BD-178's "15 gates … (61 live)", the
   M3 row's "67 G-VV gates live" and the §56.1 counts all need recounting. I did not touch any of them.
2. **App. K group totals.** +3 ADR, +7 INV, +9 G (6 non-VV, 3 G-VV), +3 OPEN, +10 PD and +7 FCHEM. Headers and
   the total were not edited.
3. **§50, §51 and §53 summary lines.** The new §50.2 rows are G-CLM-80, G-DUR-80 and G-GYM-80 to G-GYM-83. The new
   §53.1 rows are OPEN-CLM-80†, OPEN-DUR-80† and OPEN-GYM-80†. Their counts need recounting.
4. **New bead edges for §56.1 and §55.1 "Draws on".**
   - BD-100 → BD-502.
   - BD-101 → BD-505.
   - BD-136 → BD-502 and BD-505.
   - BD-147 → BD-505.
   - BD-153 → BD-505.
   - BD-159 → BD-500 and BD-505.
   - BD-162 → BD-503.
   - BD-163 → BD-506.
   - BD-164 → BD-501.
   - BD-172 → BD-504.
   - Plus the new beads' own edges in the table above.
5. **M2 activation.** BD-178 activates G-VV gates only. The non-VV M2 gates this entry adds (G-CLM-80, G-GYM-80 to
   G-GYM-82 and G-DUR-80) are proven in their owning beads. Decide whether BD-178 or BD-180 should also cite those
   beads.
6. **G-CLM-06 at M1.** G-CLM-06 now depends on BD-502's plans and closed-form forward operators. The full
   `ObservabilityReport` (BD-506) arrives at M2, so the M1 form uses fixture operators. This is stated in BD-502.
7. **PD-19 retargeted.** PD-19 is now a time-advanced response; the old "high G′, low G″" was an honest material.
   If any other text still describes PD-19 the old way, update it.
8. **"≥ 59" and "deciding measurement".** The remaining mentions are listed under EP-19. "Deciding measurement" is
   still used in §1.2, §29.6 (the §38.7 row), §39.11 and §53.3, in its narrow sense of the next measurement to
   take. Under INV-CLM-12 it should read as the head of an `EvidenceActionPlan`. The wording was left unchanged.
9. **ADR-080 to ADR-082.** These sit in App. J after ADR-074; I-EP1's note 6 predates them. Their topics:
   - ADR-080: typed error-control targets and gate kinds.
   - ADR-081: stateful campaigns, allocation and observability.
   - ADR-082: decision authority versus expression.
10. **INV-GYM-80, -81 and -82** are defined inline (in §25.7, §26.5 and §28.1), not as table rows. App. K has
    one row for each; INV-GYM-82 is the foil-role invariant (EP-23). The observability requirement (EP-22) is a
    gate, G-GYM-82, and has no INV.
11. **G-CLM-01.** The data-only margin was deliberately left in place (see EP-15). Confirm with I-EP1's GR-3
    grant.
