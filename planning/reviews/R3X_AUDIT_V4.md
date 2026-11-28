# R3X second-pass audit, auditor V4

**Scope.** Review entries S13–S21 and S23. S22 belongs to V1. Also the list "Minor scientific/document defects worth
correcting" and the section "Things reviewed and deliberately NOT criticized as absent".

**Inputs.**
- Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, byte-identical to `snapshots/PLAN_R3.md`. All line numbers
  below refer to it.
- Review: `R3X_deep_review_external.md`, lines 296–450.
- Integrator logs: `R3X_I-A_INTEGRATION.md` (S13), `R3X_I-S2_INTEGRATION.md` (S14–S21, S23) and
  `R3X_I-S1_INTEGRATION.md` (minor defects).
- Known R4 findings: `R4_cc_4.md`. I cite R4-cc_4-02 and extend it; I do not re-report it. `R4_agy_1.md` was also
  checked: its R4-agy_1-05 adds the BD-402 → BD-505 edge, and I do not re-report that.

**Method.**
- Every number was re-derived in python3. Scripts are in `$TMPDIR/V4/`: `dag.py` for bead ancestry and exit
  reachability, and `sweep.sh` for the residue greps.
- Every "Old" block below was checked to occur exactly once in the plan.

**New IDs** come from block 150–159 and PD-230…239. A grep found none of them in use. Only BD-150…159 and
PD-150…157 exist in those ranges, and this audit uses neither range.

## 1. Verdict table

| Entry | Verdict | Where it landed | Acceptance test ID(s) | Findings |
|---|---|---|---|---|
| S13 Geometry and loading as co-design variables | SUBOPTIMAL | §31.1 `MaterialArchitecture` in `CandidateDesign` (5532–5537); §31.3 DESIGN (5589–5599); §26.3 row (4498); BET-41 (593); ADR-043 | G-RUNG-42 (10100), GF-45, KILL-RUNG-41 (10270), BD-308 (11716) | 10 |
| S14 Normal-adhesion and debonding lane | SUBOPTIMAL | §16.9 (3039–3071); §12.2 `debond` slot (2268); §39.5 row 6 with UA-60 (7437); PROT-TACK-60 (4023, 7490) | G-RUNG-62 (3068, 10115), KILL-RUNG-60 (3069, 10275) | 08, 09, 17 |
| S15 Evolvable surface model | RESIDUE | §39.2 DESIGN (7300–7314); ADR-060; INV-DUR-61; PROT-SURF-60 (4040); §30.5 keys (5384); BD-403 (11695) | G-DUR-61 (a)–(e) (1799, 10112), KILL-DUR-61 (1801, 10274) | 07 |
| S16 GC descriptor algebra | SUBOPTIMAL | §14.1 DESIGN (2568–2585); INV-RUNG-09 narrowed and INV-RUNG-60 (2632–2633); BD-401 (11542) | G-RUNG-63 (2634, 10116), G-VV-CG2-06 (9504) | 06, 18 |
| S17 Charge model bound to force-field identity | FULLY REFLECTED (one wording fix) | §17.1 system row (3085) and `ForceFieldRef` (3102–3111); §17.2 charges (3130); INV-RUNG-61 (3214); ADR-061 | G-VV-CG2-60 (9507), PD-169 | 15 |
| S18 Ensemble-sampler verification | RESIDUE | §17.1 thermostat row (3089); §17.3 (3136); §17.6 (3174–3177); §54.9 SR3 crate row (10825) | G-VV-CG2-61 (9508), G-VV-CG3-60 (9529), PD-167, PD-168, BD-402 (11549) | 05 |
| S19 Unbiased 3-D network realization | RESIDUE | §17.1 network builder (3087); INV-RUNG-64 (3215) | G-VV-CG3-61 (9530) | 16, 03 |
| S20 Environment- and free-energy-aware barrier slots | SUBOPTIMAL | §18.1 two barrier types (3281–3292); §12.2 two slots (2266–2267); INV-RUNG-63 (3368); ADR-062; E.15 (12376–12383) | G-RUNG-65 (3370, 10118) | 11, 12, 13 |
| S21 Tight-binding runtime arithmetic | RESIDUE | §18.1 costs (3260–3271); §18 table (3239); BET-14 (3206); §54.9 SRM-QM (10827); INV-RUNG-62 (3367); E.23 (12456) | G-RUNG-64 (3369, 10117) | 04, 14 |
| S23 Comfort mode, identifiability, rare events, failure envelopes | SUBOPTIMAL | §38.10 (7219–7241); §26.6 (4595–4625); §18.5 (3350–3371); §54.9 rare-event row (10831) | G-GYM-60 (7241), G-GYM-61, G-GYM-62, G-RUNG-66 (3371) | 03 |
| ADR-063 (S10–S23 modules) against R4-cc_4-02 | Consistent in direction; R4-cc_4-02 needs the extensions in 01–03 | ADR-063 (12917); §54.9 (10812–10845); §56.7 item 5 (11773–11805) | G-WEDGE-04 row 5 (6882) | 01, 02, 03 |
| Minor: §15.2 gel-point narrative | FULLY REFLECTED | 2680–2687; E.23 (12454) | G-VV-CG0-11, PD-20, PD-64 | — |
| Minor: §36.1 WLF pole notation | FULLY REFLECTED | 6554–6555; E.7 (12283); E.23 (12453) | G-VV-CG3-05 | — |
| Minor: GF-02b unit-invariant tolerance | FULLY REFLECTED | 4065, 6855, 9499 (0.1 K absolute, 1% of the 10 K drive) | G-GYM-01, G-VV-CG2-01 | — |
| Minor: §38.4 "exact" wording | FULLY REFLECTED | 7095 ("the exact solution of the idealized model … not exact for the product") | — | — |
| Minor: water EW 9.008 against 18.015 | FULLY REFLECTED | 2661, 5547–5549, 5698, 12411 (9.0075 g/eq; 9.008 as display rounding only) | PU-CONV-1 | — |
| Not-criticized list (9 items) | INTACT | Core and shell PCM mass (§31); "final-after-co2" basis (5528); capsule damage (2862); finite-strain owner (S09 rows); GF-03 τ_r = τ₁(E∞+E₁)/E∞ (9499); no TTS across first-order transitions (6544); WLF re-reference (6554); GF-11 surface and front fluxes with the Stefan jump (2838–2841); Dahlquist screen not acceptance (3058); HS bounds caveat (12312) | — | — |

**Corrections re-verified independently.**
- **S21.** 0.14 × 1,500 = 210 s and 0.70 × 6,500 = 4,550 s. 4,550 s is 75 min 50 s, which is 950 s over the cap
  (950/3,600 = 26.39%).
  - Gradients that fit at 0.70 s: 5,142 with no reserve, 4,628 with a 10% reserve and 4,114 with a 20% reserve.
  - At 0.14 s all 6,500 gradients take 910 s.
  - Sampling ×10–100 gives 2,100–455,000 s, and 3–5 DFT single points give 270–2,550 s.
  - All of these numbers are correct. One residue remains: R3XA-V4-04.
- **S17.** (0.8333333333 − 0.8333)/0.8333333333 = 4.0×10⁻⁵, which is forty times 10⁻⁶. The total-energy parity
  test therefore fails whenever the 1-4 Coulomb share of the compared quantity exceeds 2.5% (R3XA-V4-15).
- **S18.** √(2/N_f) is 0.0816 at N = 100 (N_f = 300) and 0.0258 at N = 1,000. With the Jacobian dropped, the mean V
  falls from (N+1)k_BT/P = 101 to 1.0. Both checks are correct.
- **S20.** Values of exp(δ/RT) at 300 K:

  | δ (kcal/mol) | 1 | 1.58 | 2.673 | 5 |
  |---|---|---|---|---|
  | exp(δ/RT) | 5.35 | 14.2 | 88.6 | 4,394 |

  - RT·ln(24.47) = 1.894 kcal/mol at 298.15 K, and 0.0820574 × 298.15 = 24.465 L/mol.
  - k_BT/h = 6.25×10¹² s⁻¹ at 300 K.
  - All correct.
- **S12 (with V3).** PROT-DSC-04 is oxidation-induction time in both R2 and R3 (4018, 7450). I-S2's correction is
  right and nothing was lost.
- **Gel point.**
  - With r = 1/1.05, a₃ = 0.2866 and f_w = 2.2866: correct p_A,c = 0.6388 (g = 3) and 0.9034 (g = 2).
  - Mass-weighted f gives 0.6832 and 0.9661; number-average f gives 0.6584 and 0.9311. Without water, the value is
    0.6364.
  - Both wrong values lie above the correct one. I-S1's correction is right and the plan carries it at 2683.
- **§26.6 derivation.** Short-time uptake is 2Kc₀√(Dt/π), and the half-time of a two-sided sheet is Dt/L² = 0.049
  (Crank). Both are correct.

## 2. Findings

| ID | Sev. | Entry | Plan line(s) | One-line problem |
|---|---|---|---|---|
| R3XA-V4-01 | Medium | ADR-063 / R4-cc_4-02 | 11803–11805 (§56.7 item 5) | R4-cc_4-02's shelving rule does not say which §54.9 state an early shelving writes, does not cover modules that never entered, and does not exclude verification beads, so an implementer could write `MEASURED-MISS` for an untested science |
| R3XA-V4-02 | Medium | ADR-063 | 10833, 6882, 10149, 10784, 11702, 11764, 12917, 549 | ADR-063 promises "one §54.9 state" per module, but §54.9 lists only SR3/SRM lanes, G-WEDGE-04 row 5 covers only [M] lanes, the M4 kill list omits the five module kills, and no bead records the modules |
| R3XA-V4-03 | Medium | S19, S23 (ADR-063) | 3215, 3371, 7241, 4621, 10119–10122, 10277 | Five ADR-063 modules have no kill (spatial cure, rare-event, comfort, envelope, identifiability), although ADR-063 requires one |
| R3XA-V4-04 | Medium | S21 | 3728 (§21 table) | "sampling ×10–100 never does" is false: ×10 on a 210 s path is 2,100 s, which fits |
| R3XA-V4-05 | Medium | S18 (S17, S19) | 10069 (§50.2 G-RUNG-05†) | The gate register still lists the R2 battery, without CG2-60, CG2-61, CG3-60 or CG3-61 |
| R3XA-V4-06 | Medium | S16 | 9504, 2559, 2634, 10116, 14083, 14155 | Acceptance is still an aggregate test-set statistic, not the source's worked examples reproduced term by term |
| R3XA-V4-07 | Medium | S15 | 7253, 7413, 5376, 7453, 7454, 4039 | Summary tables still call the surface measured-only, "no kinetics evolves" or "no law produces them" |
| R3XA-V4-08 | Medium | S14 (S15) | 3068, 10115, 4023, 11759 | Held-out transfer omits dwell and surface state; the equal-G′ contrast is synthetic only; the debond transfer is not ordered after G-DUR-61 arm (c); the debond row has no shelved-input form |
| R3XA-V4-09 | Medium | S14 | 3047 (§16.9 Inputs) | The Cx-free meso kernel is told to consume "an admitted viscoelastic card", which contradicts "every evaluation of an fs-material law happens in the worker" (2795–2796) |
| R3XA-V4-10 | Medium | S13 | 2231–2236 (§12.2), 11716, 14182 | §31.3 and BD-308 promise tensor-valued, framed slots, but `SlotSemantics` has no tensor arm and no test checks frame co-rotation |
| R3XA-V4-11 | Medium | S20 | 11650 (BD-146), 11762 | G-RUNG-65's "M2 slot registry" arm has no bead owner; only an SRM-QM-entry row (≥ M3) owns it |
| R3XA-V4-12 | Low | S20 | 3368, 2267, 3358 | The mandatory-axis list differs across §18.1 (has acid content), INV-RUNG-63, the §12.2 slot row and §18.5 |
| R3XA-V4-13 | Low | S20 | 12383 (E.15) | E.15 does not say that an electronic ΔE‡ error is not a ΔG‡ error |
| R3XA-V4-14 | Low | S21 | 10117, 3369 | INV-RUNG-62 binds SR3 jobs, but G-RUNG-64 runs only at SRM-QM entry; if KILL-RUNG-05 fires, SR3's preflight is never tested |
| R3XA-V4-15 | Low | S17 | 3085 | "forty times the tolerance" is a per-term figure; parity fails only when the 1-4 Coulomb share exceeds 2.5% |
| R3XA-V4-16 | Low | S19 | 3087 | The builder's verification column still lists "cross-rung consistency check" |
| R3XA-V4-17 | Low | S14 (S10) | 7438–7439 (§39.5) | Rows are ordered 6, 8, 7 |
| R3XA-V4-18 | Low | S16 | 13177 (App K) | INV-RUNG-09 is still indexed as "Full group coverage or refusal" |

---

### R3XA-V4-01 | Medium | ADR-063 / R4-cc_4-02 | §56.7 item 5, 11803–11805

**Consistency check.** ADR-063 and R4-cc_4-02 point the same way. ADR-063 says a module is "shelved … in one §54.9
state; none is dropped and none takes critical-path budget before its gate". R4-cc_4-02 gives the beads a shelved form,
so that shelving one of them does not block G-WEDGE-02.

`dag.py` confirms that every bead R4-cc_4-02 names reaches an exit:

| Bead | Reaches |
|---|---|
| BD-400 | BD-180 |
| BD-403 | BD-180 |
| BD-404 | BD-180 |
| BD-401 | BD-142 and BD-180 (through BD-114) |
| BD-402 | BD-142 and BD-180 (through BD-120) |

**Problem.** R4-cc_4-02 is incomplete in three ways for my lanes.

1. **It says the record is "`MEASURED-MISS`, or `UNMEASURED-KILLED` at the phase cut", but not which one an early
   shelving writes.**
   - BD-400's shelved form fires when "G-RUNG-61's synthetic arms cannot pass by the M2 cut". That is a failed
     known-answer arm, not a measured miss of the science, whose kill (KILL-RUNG-61) is due at month 24.
   - §54.0 rule 7 says the statuses "never relabel one as the other".
   - An implementer could record `MEASURED-MISS`, which reads as Disproven. That would end the module as disproven
     without ever measuring it.
2. **It has no state for a module that was never entered because its host never became eligible.** An example is a
   §18.5 rare-event module after KILL-RUNG-04 or KILL-RUNG-05 fires.
   - §54.9 defines `UNMEASURED-KILLED` as "entered but never measured" and `CAP-QUEUED` as "never entered because the
     portfolio was full". Neither fits.
3. **It does not say that verification beads have no shelved form.** BD-401, BD-402 and BD-308 lie on the same exit
   paths but are not ADR-063 modules.
   - A broad reading would let a GC card ship without its corrections, or a density ship from an unverified sampler.
     Both loosen epistemics.

**Old (11803–11805, verbatim):**
```text
   is deferred or refused `FCHEM-WK-NOT-ADMITTED`, and no batch diagnostic appears among its receipt producers
   (R2 ruling).
6. **Generated registers
```
**New.** This text includes R4-cc_4-02's paragraph unchanged, so apply this hunk in place of R4-cc_4-02's §56.7 hunk.
```text
   is deferred or refused `FCHEM-WK-NOT-ADMITTED`, and no batch diagnostic appears among its receipt producers
   (R2 ruling).
   **Shelving (R4 review; R3X review, S10–S23).** An ADR-063 research module whose bead lies on an exit path (today
   BD-400, BD-403 and BD-404) is shelved through that bead's **shelved form**: it closes on its §54.9 record with
   design, harness, planted defects and kill record kept and its refusal arms passing, and it is its own recorder. A
   record edge into it (a bead citing its gate) is satisfied by that record. A science edge into it is satisfied only
   by the dependent's declared shelved-input form, the module's kill fallback brought forward; a dependent without one
   is gated with it. The polishing round runs each module's single-shelving projection alone and composed with the
   worker and D-003 branches. Writing a shelving record is permitted under any freeze (KILL-WEDGE-06, KILL-VV-01).
   - *The state (§54.0 rule 7).* `MEASURED-MISS` is written only by a measured miss on the criterion the module's
     registered kill names. A module shelved earlier, because a known-answer or synthetic arm that its kill does not
     name fails or because its data are absent at a phase cut, records `UNMEASURED-KILLED` with status
     `OperationallyBlocked` or `Unavailable`; its registered kill keeps its date and is decided there (E036) unless
     the module re-opens and is measured first. A module never entered because its host lane or its data never became
     eligible (the §18.5 rare-event modules under KILL-RUNG-04 or KILL-RUNG-05) records `UNMEASURED-KILLED` with
     status `Unavailable` and the host's admission as its re-open trigger, never `CAP-QUEUED`, which means a full
     portfolio.
   - *Scope.* Only the modules ADR-063 lists have shelved forms. A verification or schema bead it does not list
     (BD-401's descriptor algebra, BD-402's sampler arms, BD-308's architecture schema) has none: it is fixed, or its
     consumer fails closed through the existing refusal (`FCHEM-RUNG-CORRECTION-INCOMPLETE`,
     `FCHEM-RUNG-ENSEMBLE-UNVERIFIED`, `FCHEM-PROT-NO-ADMITTED-RUNG`). A G-RUNG-07 density blocked because no pilot
     sampler passed BD-402 is recorded by BD-120 as KILL-RUNG-04 `UNMEASURED-KILLED` with status
     `OperationallyBlocked`, never as BET-09's measured miss.
   - *Beads minted later.* When a §56.6 row of an ADR-063 module is minted (debond, multiphase, spatial cure,
     rare-event, comfort, envelope, identifiability), its build bead carries a shelved form and each consumer a
     shelved-input form from the start; the debond row states its own (R3XA-V4-08).
6. **Generated registers
```

---

### R3XA-V4-02 | Medium | ADR-063 | §54.9 (10833), G-WEDGE-04 row 5 (6882), §50.4 (10149), §54.6 (10784), BD-175 (11702), §56.6 (11764), ADR-063 (12917), §1.7 (549)

**Problem.** ADR-063 says each S10–S23 module is "designed in full with owner, phase, entry gate and kill … and on
failure shelved … in one §54.9 state". Nothing gives these modules a home or an M4 decision point.

| Where | What is missing |
|---|---|
| §54.9 table (10822–10834) | Lists only SR3, SRM and rare-event lanes. Debond, multiphase, capsule population, surface transitions, structural relaxation, spatial cure, comfort, envelope and identifiability have no row. |
| G-WEDGE-04 row 5 (6882) and §50.4 (10149) | Cover "[M] lanes" only. [M] means the SRM crate lanes (8653, 10219), so the modules are outside the exit check. |
| §54.6 M4 "Kill / freeze at exit" (10784) | Omits KILL-RUNG-60, -61, -62 and KILL-DUR-60, -61, all dated "Month 24 (M4 exit)". |
| Recorder beads | BD-175 records the four SRM lanes and BD-310 records the §28A lanes A01–A10. §56.6 (11764) still names "BD-310 for the lane record" for comfort, envelope and identifiability, but BD-310's done-when lists only A01–A10. |
| §1.7 (549) | Names only the ten §28A lanes as the research program. |

**Old (10833, verbatim):**
```text
| Graduated lanes | M5–M6 | Continue as campaign lanes; graduation upstream via UA-20 (M4+) | The lane's own battery (§48.12 floor) | As admitted | KILL-PORT-01 continuous |
```
**New:**
```text
| Graduated lanes | M5–M6 | Continue as campaign lanes; graduation upstream via UA-20 (M4+) | The lane's own battery (§48.12 floor) | As admitted | KILL-PORT-01 continuous |

**DESIGN (ADR-063 module table; R3X review, S10–S23).** The research modules ADR-063 adds live inside existing crates,
so they are not [M] lanes, but each is settled like one: at its kill's date it is graduated or shelved in exactly one
of the states above, refined by §54.0 rule 7's status and recorded with its re-open trigger (§56.7 item 5 for the
state rules). BD-175's portfolio record carries this table from M2, and G-WEDGE-04 row 5 checks it at the M4 exit.

| Module | Home and phase | Gates | Kill (date) | Shelved form: the fallback in force | Recorder |
|---|---|---|---|---|---|
| Structural relaxation (§9.3.1, §20.1; S10) | `structural` slot in `fchem-durability` (M2, BD-404); `fchem-laws` adapter (M3) | G-DUR-60 | KILL-DUR-60 (month 24) | `structural` slot measured, no response coupling; erase-and-retest and its refusals stay | BD-404; the M3 adapter bead |
| Multiphase viscoelasticity (§20.4; S11) | `fchem-laws` (M3) | G-RUNG-60 | KILL-RUNG-62 (month 24) | Single-temperature cards; `FCHEM-PROT-TWO-TG` | The M3 bead from §56.6 |
| Capsule population (§16.8; S12) | `fchem-rung-meso::pcm_population` (M2, BD-400; measured arm M3) | G-RUNG-61 | KILL-RUNG-61 (month 24) | Recharge measured per hold; `FCHEM-PROT-SUPERCOOL-UNMODELLED`; scalar reductions refused (INV-RUNG-65) | BD-400 |
| Debonding (§16.9; S14) | `fchem-rung-meso::debond` (M3 kernel, M4 transfer) | G-RUNG-62 | KILL-RUNG-60 (month 24) | Probe tack measured only; `FCHEM-PROT-NO-ADHESION-LAW`; UA-60 filed | The M3 bead from §56.6 |
| Surface transitions (§39.2; S15) | `fchem-durability` (M2 arms, BD-403; cards M3) | G-DUR-61 | KILL-DUR-61 (month 24) | Surface slot measured; every virtual PROT-AGE-07 run refuses | BD-403 |
| Spatial cure (§17.1; S19) | `SpatialCure` in `fchem-rung-md` (M3) | G-VV-CG3-61, G-RUNG-06 | KILL-RUNG-150 (month 24) | Graph-first cells only | The M3 SR3 bead |
| Rare-event modules (§18.5; S23) | `fchem-rung-md::rare_event`, `fchem-rung-qm::rare_event` (≥ M4) | G-RUNG-66, G-RUNG-06 | KILL-RUNG-151 (second phase review after host admission; ≤ month 36) | `activation_free_energy` from measured rates only | The bead minted at host admission |
| Comfort mode (§38.10; S23) | `fchem-gym` + `fchem-protocol` (M3; virtual M4) | G-GYM-60 | KILL-GYM-150 (month 24) | Measured ingest only | The M3 bead from §56.6 |
| Failure envelope and robust Pareto (§26.6; S23) | `fchem-gym` + `fchem-arena` (M3) | G-GYM-61 | KILL-GYM-151 (month 24) | Per-candidate verdicts only | The M3 bead from §56.6 |
| Identifiability design (§26.6; S23) | `fchem-gym` + `fchem-arena` (M3) | G-GYM-62 | KILL-GYM-152 (month 24) | Designs from the gap ladder only (§27.4) | The M3 bead from §56.6 |
```

**Old (6882, verbatim):**
```text
| | 5 | Every [M] lane has graduated through its own gate or been shelved with its state recorded (states as defined in §54.9: `MEASURED-MISS`, `UNMEASURED-KILLED` or `CAP-QUEUED`; a shelved lane is never deleted or renamed) | none | ADR-015 |
```
**New:**
```text
| | 5 | Every [M] lane and every ADR-063 research module (§54.9's module table) has graduated through its own gate or been shelved with its state recorded (states as defined in §54.9: `MEASURED-MISS`, `UNMEASURED-KILLED` or `CAP-QUEUED`, refined by §54.0 rule 7's status; a shelved lane or module is never deleted or renamed) | none | ADR-015; ADR-063 |
```

**Old (10149, verbatim):**
```text
every [M] lane graduated or shelved with state;
```
**New:**
```text
every [M] lane and ADR-063 research module graduated or shelved with state;
```

**Old (10784, verbatim):**
```text
KILL-DUR-02 at this exit if OPEN-OWN-08 caps the plan at 24 months.
```
**New:**
```text
KILL-DUR-02 at this exit if OPEN-OWN-08 caps the plan at 24 months. The ADR-063 module kills dated at this exit (KILL-RUNG-60…62, KILL-DUR-60, -61, KILL-RUNG-150, KILL-GYM-150…152) decided: measured, or `UNMEASURED-KILLED` with its §54.0 rule 7 status if no eligible data or host exist (E036); each module's state enters §54.9's module table (R3X review, S10–S23).
```

**Old (11702, verbatim):**
```text
not as active work (G-PORT-101; ADR-114; R3X review, AR19) |
```
**New:**
```text
not as active work (G-PORT-101; ADR-114; R3X review, AR19). The record also carries §54.9's ADR-063 module table: each module's home, phase, gates, kill, shelved form and current state, and a module not yet entered is recorded as a design with its opening condition, never as active work (R3X review, S10–S23) |
```

**Old (11764, verbatim):**
```text
BD-310 for the lane record
```
**New:**
```text
BD-175's §54.9 module table for the module record
```

**Old (12917, verbatim):**
```text
none is dropped and none takes critical-path budget before its gate | R3X review, S10–S23; ADR-015, ADR-041 |
```
**New.** This includes R4-cc_4-02's ADR-063 clause.
```text
none is dropped and none takes critical-path budget before its gate; a module bead on an exit path carries a shelved form and each consuming bead a shelved-input form (§56.7 item 5; R4 review); every module has a row in §54.9's module table with its kill, and its shelving state follows §54.0 rule 7 (`MEASURED-MISS` only from a measured miss on its kill's criterion) | R3X review, S10–S23; ADR-015, ADR-041 |
```

**Old (549, verbatim):**
```text
in §28A (A01–A10), each with owner crates, phase, entry gate, acceptance gate and kill (GOAL-40…49, BET-40…49);
```
**New:**
```text
in §28A (A01–A10), each with owner crates, phase, entry gate, acceptance gate and kill (GOAL-40…49, BET-40…49);
the research modules of ADR-063 (S10–S23), each with home, phase, gates, kill and shelved form in §54.9's table;
```

---

### R3XA-V4-03 | Medium | S19, S23 (ADR-063) | 3215, 3371, 7241, 4621, 10119–10122, 10277, 13581–13582, 10182–10186, 9335, 13514

**Problem.** ADR-063 requires every module to have a kill. Five modules have only a gate whose "On fail" column names
a fallback (10119–10122), with no `KILL-*` row, no date and therefore no E036 consequence:

- `SpatialCure` (S19);
- the rare-event modules (G-RUNG-66: "Module stays designed with its harness");
- comfort mode (G-GYM-60);
- the failure envelope (G-GYM-61);
- identifiability design (G-GYM-62).

As a result, a module that is never measured is never settled, and G-WEDGE-04 row 5 cannot check it. Severity is
Medium rather than High because every gate already names its fail-closed fallback.

**Old (10277, the end of the KILL-RUNG-62 row in §51.1, verbatim):**
```text
| Two-Tg films stay at single-temperature cards and `FCHEM-PROT-TWO-TG`; the provider stays as tooling with its gates |
```
**New:**
```text
| Two-Tg films stay at single-temperature cards and `FCHEM-PROT-TWO-TG`; the provider stays as tooling with its gates |
| KILL-RUNG-150† | — | At the M4 exit `SpatialCure` fails G-VV-CG3-61 on known small networks, or fails G-RUNG-06 against the graph-first builder on held-out measured w_sol, ν_e or swelling data, or no such data exist (E036; R3X review, S19) | G-VV-CG3-61; G-RUNG-06 record | Month 24 (M4 exit) | Network cells are graph-first only; `SpatialCure` is shelved with its harness and planted builders (ADR-063); `FCHEM-RUNG-TOPOLOGY-ALTERED` stays |
| KILL-RUNG-151† | — | A rare-event module fails G-RUNG-66, or its first G-RUNG-06 on `activation_free_energy` or a W3 hopping-rate slot misses measured in-family rates, or its host lane (SR3 or SRM-QM) is never admitted (E036; R3X review, S23) | G-RUNG-66; G-RUNG-06 record | The second phase review after the host lane's admission; month 36 at the latest, or the last exit OPEN-OWN-08 sets | `activation_free_energy` stays filled by measured rates only; the module is shelved with its harness (ADR-063); a never-entered module records `UNMEASURED-KILLED` with status `Unavailable` (§56.7 item 5) |
| KILL-GYM-150† | — | At the M4 exit no measured PROT-COMF-60 series exists, or virtual R_et and R_ct miss held-out measured foams beyond the declared tolerance, or the fs-porous vapour path is not admitted (E036; R3X review, S23) | G-GYM-60; PROT-COMF-60 record | Month 24 (M4 exit) | Comfort observables stay measured-ingest only and TASK-J-A-60-01 is scored on measured values; the trade-off report against `J0-touch` stays; the virtual mode is shelved with its harness (ADR-063) |
| KILL-GYM-151† | — | By the M4 exit G-GYM-61 has not passed on its planted worlds, or no recorded J-A or J-B campaign decision cites an envelope cell or a robust-front flag (E036; R3X review, S23) | G-GYM-61; the §26.5 campaign decision records | Month 24 (M4 exit) | Per-candidate verdicts only; no envelope or robust-front report; `study.envelope` is shelved with its harness (ADR-063) |
| KILL-GYM-152† | — | By the M4 exit G-GYM-62 has not passed on its planted worlds, or no physical measurement chosen by `study.identify` has identified a parameter combination that the gap-ladder design left flat (E036; R3X review, S23) | G-GYM-62; the campaign measurement records | Month 24 (M4 exit) | Experimental designs come from the gap ladder only (§27.4); `study.identify` is shelved with its harness (ADR-063) |
```

**Local registers.**

**Old (3215, the end of the INV-RUNG-64 row, verbatim):**
```text
is never offered as evidence that a cell realizes a model (`FCHEM-RUNG-TOPOLOGY-ALTERED`; R3X review, S19). |
```
**New:**
```text
is never offered as evidence that a cell realizes a model (`FCHEM-RUNG-TOPOLOGY-ALTERED`; R3X review, S19). |
| **KILL-RUNG-150** | At the M4 exit `SpatialCure` fails G-VV-CG3-61 or G-RUNG-06 against the graph-first builder on held-out measured network data, or none exist (E036): cells are graph-first only and `SpatialCure` is shelved with its harness (ADR-063; R3X review, S19). |
```

**Old (3371, the end of the G-RUNG-66 row, verbatim):**
```text
planted non-overlapping umbrella windows refuse instead of reweighting. |
```
**New:**
```text
planted non-overlapping umbrella windows refuse instead of reweighting. |
| **KILL-RUNG-151** | A rare-event module fails G-RUNG-66 or its first G-RUNG-06 against measured in-family rates, or its host lane is never admitted, by the second phase review after host admission (month 36 at the latest; E036): `activation_free_energy` stays measured-rate only and the module is shelved with its harness (ADR-063; R3X review, S23). |
```

**Old (7241, the end of the G-GYM-60 row, verbatim):**
```text
virtual runs after the fs-porous vapour path is admitted (M4). |
```
**New:**
```text
virtual runs after the fs-porous vapour path is admitted (M4). |
| **KILL-GYM-150** | At the M4 exit no measured PROT-COMF-60 series exists, virtual R_et and R_ct miss held-out measured foams, or the fs-porous vapour path is not admitted (E036): the mode stays measured-ingest only and is shelved with its harness (ADR-063; R3X review, S23). |
```

**Old (4621, the end of the G-GYM-62 row, verbatim):**
```text
a planted report that offers post-fit covariance intervals along a flat profile direction fails. M3. |
```
**New:**
```text
a planted report that offers post-fit covariance intervals along a flat profile direction fails. M3. |
| **KILL-GYM-151** | By the M4 exit G-GYM-61 has not passed, or no campaign decision cites an envelope cell or a robust-front flag (E036): per-candidate verdicts only (ADR-063; R3X review, S23). |
| **KILL-GYM-152** | By the M4 exit G-GYM-62 has not passed, or no measurement chosen by `study.identify` has identified a combination the gap-ladder design left flat (E036): designs from the gap ladder only (§27.4; ADR-063; R3X review, S23). |
```

**§50.2 "On fail" cells.** There are four edits, each verbatim and unique.

| Gate | Old | New |
|---|---|---|
| G-RUNG-66 | `\| Fixture suite \| Module stays designed with its harness (ADR-063) \|` | `\| Fixture suite \| Module stays designed with its harness (ADR-063); KILL-RUNG-151 \|` |
| G-GYM-60 | `\| Fixture suite \| Mode stays measured-ingest only \|` | `\| Fixture suite \| Mode stays measured-ingest only (KILL-GYM-150) \|` |
| G-GYM-61 | `\| Fixture suite \| Envelope reports withheld; per-candidate verdicts only \|` | `\| Fixture suite \| Envelope reports withheld; per-candidate verdicts only (KILL-GYM-151) \|` |
| G-GYM-62 | `\| Fixture suite \| Designs chosen by the gap ladder only (§27.4) \|` | `\| Fixture suite \| Designs chosen by the gap ladder only (§27.4; KILL-GYM-152) \|` |

**Counts.**

**Old (10182, verbatim):**
```text
| Rungs and portfolio | KILL-RUNG-01…08, -40, -41, -60…62; KILL-PORT-01…03, -40, -100 | 18 |
```
**New:**
```text
| Rungs and portfolio | KILL-RUNG-01…08, -40, -41, -60…62, -150, -151; KILL-PORT-01…03, -40, -100 | 20 |
```
In the same row's Dates cell, insert "the second phase review after a host lane's admission (≤ month 36);" after
"month 24;".

**Old (10185, verbatim):**
```text
| Gym | KILL-GYM-01…07, -40 | 8 |
```
**New:**
```text
| Gym | KILL-GYM-01…07, -40, -150…152 | 11 |
```

There are three more count edits:
- `| **Total** | | **67** | |` becomes `| **Total** | | **72** | |`.
- At 9335, `` | `KILL-*` | 67 | `` becomes `` | `KILL-*` | 72 | ``.
- At 13514, `### KILL — Kill criteria (67)` becomes `### KILL — Kill criteria (72)`.

**App K.**

**Old (13581, verbatim):**
```text
| KILL-RUNG-62 | Multiphase provider does not beat single-temperature cards by the M4 exit | §20.4 (also §51.1) |
```
**New:**
```text
| KILL-RUNG-62 | Multiphase provider does not beat single-temperature cards by the M4 exit | §20.4 (also §51.1) |
| KILL-RUNG-150 | `SpatialCure` fails its builder gate or the graph-first comparison by the M4 exit | §17.7 (also §51.1) |
| KILL-RUNG-151 | A rare-event module fails G-RUNG-66 or its first per-slot admission, or its host is never admitted | §18.5 (also §51.1) |
```

**Old (13582, verbatim):**
```text
| KILL-GYM-40 | No coupled decision at the M4 exit | §51.1 (also §54.15) |
```
**New:**
```text
| KILL-GYM-40 | No coupled decision at the M4 exit | §51.1 (also §54.15) |
| KILL-GYM-150 | Comfort mode unmeasured, or virtual R_et misses held-out foams, by the M4 exit | §38.10 (also §51.1) |
| KILL-GYM-151 | Failure envelope unpassed or unused in any campaign decision by the M4 exit | §26.6 (also §51.1) |
| KILL-GYM-152 | Identifiability design unpassed or never chose an identifying measurement by the M4 exit | §26.6 (also §51.1) |
```

---

### R3XA-V4-04 | Medium | S21 | 3728 (§21 cost table, SRM-QM TB row)

**Problem.** The S21 correction landed in §18.1, but the §21 summary row now makes a new false claim, "sampling
×10–100 never does". In fact:
- ×10 on a 210 s pathway (1,500 gradients at 0.14 s) is 2,100 s, which is below the 3,240 s budget left after the
  10% reserve.
- ×10 fits any pathway below 324 s, which is about 2,300 gradients at 0.14 s.
- ×100 never fits: it would need a pathway under 32.4 s, while the band starts at 210 s.

The row also gives only the 0.70 s limit and omits that the whole band fits at 0.14 s. §18.1 itself says this:
"(×10–100: 2,100–455,000 s) binds".

**Old (3728, verbatim):**
```text
the upper band (4,550 s) does not, and sampling ×10–100 never does (INV-RUNG-62; R3X review, S21)
```
**New:**
```text
the upper band (4,550 s) does not; at 0.14 s all 6,500 fit (910 s); ×10 sampling fits only a pathway below 324 s (about 2,300 gradients at 0.14 s) and ×100 never does (INV-RUNG-62; R3X review, S21)
```

---

### R3XA-V4-05 | Medium | S18 (with S17, S19) | 10069 (§50.2 G-RUNG-05†)

**Problem.** §17.6 (3174–3177), §54.9 (10825) and §17.7 (3216, "all join G-RUNG-05") give the new battery. The
register row that implementers read still has the R2 battery, which has no force-field identity case, no
ensemble-sampler case and no builder case. Someone implementing from §50.2 would admit an SR3 slot on NVE drift
alone. That is the exact defect S18 names.

**Old (10069, verbatim):**
```text
| The §17.6 battery: G-VV-CG1-05, CG2-03…05, CG3-03 and the MD parts of CG3-09, CG4-02, CG5-05, CGX-03 |
```
**New:**
```text
| The §17.6 battery: G-VV-CG1-05, CG2-03…05, CG3-03; the force-field identity case CG2-60 (PD-169), the ensemble-sampler cases CG2-61 and CG3-60 (PD-167, PD-168) and, for any network cell, the builder case CG3-61 (R3X review, S17–S19); the MD parts of CG3-09, CG4-02, CG5-05, CGX-03; OpenMM fixture parity below 1e-6 relative at one `ForceFieldRef.variant_id` |
```

---

### R3XA-V4-06 | Medium | S16 | 9504 (CG2-06), 2559, 2634, 10116, 14155, 14083

**Problem.** S16's acceptance is to "reproduce source examples using all required terms, not merely a fitted
test-set aggregate statistic".
- CG2-06 asks a card to reproduce "its source's test-set statistics … never a fitted aggregate". That rules out
  refitting but still accepts an aggregate: a card whose missing term is offset by compensating errors can match the
  source MAE.
- §14's verification row (2559) still lists only the statistics.
- The descriptor trace (§14.1) makes a term-by-term comparison cheap. No gate uses it.

**Old (9504, verbatim):**
```text
Each method card reproduces its source's test-set statistics on the source's own set with every term the source prescribes (base groups, overlapping corrections, connectivity), never a fitted aggregate; groups outside the set are refused (G-RUNG-63; R3X review, S16)
```
**New:**
```text
Each method card reproduces its source's worked examples term by term (the descriptor trace's matched base groups, corrections and connectivity terms, with their counts, equal the source's listing, and each value agrees within the source's printed rounding) and its source's test-set statistics on the source's own set with every term the source prescribes, never a fitted aggregate; groups outside the set are refused. Planted: PD-230, a card that matches the source's test-set statistics while one worked example's term list differs (G-RUNG-63; R3X review, S16)
```

**Old (2559, verbatim):**
```text
| Verification | Each card reproduces its source's published test-set statistics on the source's own set | L2 only | G-VV-CG2-06 |
```
**New:**
```text
| Verification | Each card reproduces its source's worked examples term by term and its published test-set statistics on the source's own set, with every term the source prescribes (R3X review, S16) | L2 only | G-VV-CG2-06 |
```

**Old (2634, verbatim):**
```text
each card reproduces its source's test-set statistics with all prescribed terms (G-VV-CG2-06). |
```
**New:**
```text
each card reproduces its source's worked examples term by term, through its descriptor trace, and its test-set statistics with all prescribed terms; PD-230 (aggregate matched, one worked example's terms differ) fails (G-VV-CG2-06). |
```

**Old (10116, verbatim):**
```text
source statistics with all prescribed terms | Test |
```
**New:**
```text
source worked examples term by term and source statistics with all prescribed terms; PD-230 fails | Test |
```

**Old (14155, verbatim):**
```text
| PD-169 | the 1-4 electrostatic scale typed as 0.8333 for Sage's 0.8333333333 | §48.5 (also §17.1) |
```
**New:**
```text
| PD-169 | the 1-4 electrostatic scale typed as 0.8333 for Sage's 0.8333333333 | §48.5 (also §17.1) |
| PD-230 | a GC card matching its source's test-set statistics while a worked example's term list differs | §48.5 (also §14.4) |
```

App K heading (14083): `### PD — Planted defects (108)` becomes `### PD — Planted defects (110)`. The count includes
PD-231 from R3XA-V4-10.

BD-401 (11542) needs no change. Its "e2e: the wedge-1A coupon screen prints the descriptor trace" already supplies the
trace that the term-by-term test compares.

---

### R3XA-V4-07 | Medium | S15 | 7253, 7413, 5376, 7453, 7454, 4039

**Problem.** §39.2, ADR-060, PROT-AGE-07 (4032) and the §39.2 table (7376) all make the surface slot evolvable
through admitted `SurfaceTransitionCard`s inside their boxes. Six summary and table cells still state the R1 model:
- the §39.0 decision table: "a measured-only surface slot that no kinetics evolves";
- the §39.4 chain: "Surface: measured only.";
- the §30.5 key row: "Measured only; no law produces them";
- two §39.6 mechanism rows: "Measured only";
- the PROT-SURF-01 fill column.

BD-146 (11650) shows the intended reconciliation: the surface slot is outside the row-6 count of three, and BD-403
evolves it.

**Old (7253, verbatim):**
```text
plus a measured-only surface slot that no kinetics evolves (R1 review) | **FACT** (requirement) for the three; **DESIGN** for the surface slot and the per-transition ledger |
```
**New:**
```text
plus a surface slot outside that count, measured or carried by an admitted `SurfaceTransitionCard` inside its box (R1 review; R3X review, S15; ADR-060) | **FACT** (requirement) for the three; **DESIGN** for the surface slot, its transition cards and the per-transition ledger |
```

**Old (7413, verbatim):**
```text
Surface: measured only.
```
**New:**
```text
Surface: measured, or an admitted `SurfaceTransitionCard` inside its box (§39.2; G-DUR-61; R3X review, S15).
```

**Old (5376, verbatim):**
```text
Measured only; no law produces them. Consumer: J-B mechanism discrimination via PROT-SURF-01 |
```
**New:**
```text
Measured; no mechanistic law produces them, and an admitted `SurfaceTransitionCard` may carry them inside its box (§39.2; G-DUR-61; R3X review, S15). Consumer: J-B mechanism discrimination via PROT-SURF-01 |
```

**Old (7453, verbatim):**
```text
probe tack at matched roughness | Measured only |
```
**New:**
```text
probe tack at matched roughness | Measured, or an admitted `SurfaceTransitionCard` inside its box (G-DUR-61; R3X review, S15) |
```

**Old (7454, verbatim):**
```text
(PROT-SURF-01, PROT-AGE-07); extract of the wipe | Measured only |
```
**New:**
```text
(PROT-SURF-01, PROT-AGE-07); extract of the wipe | Measured, or an admitted `SurfaceTransitionCard` inside its box, with bloom and removal as separate transitions (G-DUR-61; R3X review, S15) |
```

**Old (4039, verbatim):**
```text
| Measured only; fills the `surface` slot of `CoatingState` (§39.2) |
```
**New:**
```text
| Measured; fills the `surface` slot of `CoatingState` (§39.2), which an admitted `SurfaceTransitionCard` may carry inside its box (G-DUR-61; R3X review, S15) |
```

---

### R3XA-V4-08 | Medium | S14 (with S15) | 3068, 10115, 4023, 11759

**Problem.** There are four gaps.

1. **Missing transfer axes.** S14's revision asks for "predictive transfer across thickness, speed, dwell and surface
   chemistry". G-RUNG-62 holds out rate, thickness and counterface. Dwell is on the PROT-TACK-60 panel but is not
   held out, and surface state is neither held out nor recorded on the tack specimen.
2. **The equal-modulus contrast is synthetic only.** S14's acceptance asks that equal-bulk-modulus *specimens* with
   different surfaces produce different tack. The gate contrasts two synthetic inputs with different w; there is no
   measured pair.
3. **No ordering.** S15's acceptance, "predict held-out wipe/rub counts … before attempting tack transfer", is
   written into G-DUR-61 arm (c). The debond row's opening condition (11759) does not order the M4 transfer after it.
4. **No shelved-input form.** The debond row consumes BD-403's surface state but has no shelved-input form (R4-cc_4-02
   pattern; R3XA-V4-01).

**Old (3068, the G-RUNG-62 row of §16.9, verbatim):**
```text
held-out separation rate, thickness and counterface predicted within the declared tolerance on PROT-TACK-60 data; a planted tack-by-modulus provider fails the held-out transfer.
```
**New:**
```text
held-out separation rate, dwell, thickness, counterface and surface state (a PROT-AGE-07 wipe or a rest-only bloom inside a `SurfaceTransitionCard`'s box) predicted within the declared tolerance on PROT-TACK-60 data; on a measured PROT-TACK-60 pair with equal G′(1 Hz) and different surface state, the measured tack differs and the prediction orders the pair as measured; a planted tack-by-modulus provider fails the held-out transfer.
```

**Old (10115, verbatim):**
```text
equal-G′ different-w contrast; held-out rate, thickness and counterface; planted tack-by-modulus fails
```
**New:**
```text
equal-G′ different-w contrast, synthetic and on a measured pair; held-out rate, dwell, thickness, counterface and surface state; planted tack-by-modulus fails
```

**Old (4023, verbatim):**
```text
debond mode from imaging (interfacial, cohesive, cavitation, fibrillation); axes as PROT-TACK-01 |
```
**New:**
```text
debond mode from imaging (interfacial, cohesive, cavitation, fibrillation); axes as PROT-TACK-01, with the specimen's PROT-SURF-01 or PROT-SURF-60 surface state recorded on the same specimen and at least one equal-G′(1 Hz) pair of different surface state (R3X review, S14) |
```

**Old (11759, verbatim):**
```text
| BD-403 (surface state); G-WEDGE-02 | G-RUNG-62; KILL-RUNG-60 at the M4 exit |
```
**New:**
```text
| BD-403 (surface state), or under BD-403's shelved form the measured surface state only, with the surface-state transfer arm measured only; G-WEDGE-02; the M4 transfer only after G-DUR-61 arm (c) has passed or KILL-DUR-61 has fired (R3X review, S14, S15) | G-RUNG-62; KILL-RUNG-60 at the M4 exit |
```

---

### R3XA-V4-09 | Medium | S14 | 3047 (§16.9 Inputs)

**Problem.** The rules and the debond inputs conflict:
- `fchem-rung-meso` "holds pure, Cx-free kernels. Every evaluation of an fs-material law happens in the worker"
  (2795–2796; also 2177).
- The debond kernel's input is "an admitted viscoelastic card at its `StateCheckpoint`". To get G(v, T) and the
  dwell-time creep compliance, the kernel would have to evaluate a Prony and WLF law itself.

An implementer following §16.9 would either break the worker rule or reimplement fs-material inside the meso crate.

**Old (3047, verbatim):**
```text
- **Inputs.** The bulk response (an admitted viscoelastic card at its `StateCheckpoint`), the surface state (§39.2:
```
**New:**
```text
- **Inputs.** The bulk response as worker-evaluated samples of an admitted viscoelastic card at its `StateCheckpoint`
  (relaxation modulus and creep compliance over the dwell and debond time window, and a_T at the test temperature;
  the kernel never evaluates an fs-material law itself, §16; DR-X3-07; R3X review, S14), the surface state (§39.2:
```

---

### R3XA-V4-10 | Medium | S13 | 2231–2236 (§12.2), 2253, 11716 (BD-308), 14182

**Problem.** §31.1 (5536), §31.3 (5596), ADR-043 and BD-308's title promise "tensor-valued k and elasticity" slots
with a frame. The type that carries slot semantics, `SlotSemantics`, has only the arms Mechanical, Diffusion, Source
and Scalar, and `AxisFrame` appears only once (5536).
- BD-308's "`SlotSemantics` gains an orientation frame" is the only normative statement, and it has no test.
- This is a type-level protection implemented as prose.
- Without it, an oriented layer's k_xx can fill an isotropic k slot under equal units. That is exactly what INV-RUNG-50
  forbids.

**Old (2234–2236, verbatim):**
```text
    Source(SourceSpec),                       // S04: a species-resolved inventory, never a scalar total
    Scalar,                                   // no further semantics: a temperature, a mass fraction, a rate …
}
```
**New:**
```text
    Source(SourceSpec),                       // S04: a species-resolved inventory, never a scalar total
    Tensor(TensorSpec),                       // S13: an oriented layer's k or stiffness; frame mandatory
    Scalar,                                   // no further semantics: a temperature, a mass fraction, a rate …
}
pub struct TensorSpec { pub order: TensorOrder,             // Second (k_ij) | Fourth (C_ijkl, Voigt 6×6)
                        pub frame: AxisFrame,               // the Layer.orientation frame (§31.1); never implicit
                        pub symmetry: MaterialSymmetry,     // Isotropic | TransverselyIsotropic { axis } | Orthotropic
                        pub component: Box<SlotSemantics> } // per-component semantics: Scalar for k, Mechanical for C
```

**Old (2253, verbatim):**
```text
`FCHEM-RUNG-SLOT-SEMANTICS` (INV-RUNG-50; G-RUNG-53).
```
**New:**
```text
`FCHEM-RUNG-SLOT-SEMANTICS` (INV-RUNG-50; G-RUNG-53). A `Tensor` slot is filled only by a provider of equal order,
frame and symmetry, or through a registered rotation `ConversionLaw` (§12.3); a scalar offered for a tensor slot, one
component offered as an isotropic scalar, or a tensor without a frame refuses the same way (R3X review, S13).
```

**Old (11716, verbatim):**
```text
`SlotSemantics` gains an orientation frame for tensor-valued k and elasticity;
```
**New:**
```text
`SlotSemantics::Tensor(TensorSpec)` (order, `AxisFrame`, symmetry, component semantics; §12.2) for tensor-valued k and elasticity; metamorphic: co-rotating a layer's frame and its tensor leaves every through-thickness observable unchanged, while PD-231 (the frame rotated without the tensor) fails; a scalar offered for a tensor slot and k_xx offered as isotropic k both refuse `FCHEM-RUNG-SLOT-SEMANTICS`;
```

**Old (14182, verbatim):**
```text
| PD-156 | the plateau G_N, or a melt's plateau, written to e_inf | §12.7 (G-RUNG-53) |
```
**New:**
```text
| PD-156 | the plateau G_N, or a melt's plateau, written to e_inf | §12.7 (G-RUNG-53) |
| PD-231 | an oriented layer's frame rotated without its k or stiffness tensor | §31.3 (BD-308; also §12.2) |
```

The rest of S13 is reflected:
- the equal-inventory comparison under one contact and load boundary, with thermal and mechanical trade-offs
  (G-RUNG-42);
- interface resistance as its own slot, measured apart;
- deformation setting the contact area, thickness, density and k (4498);
- the early-time known answer GF-45.

---

### R3XA-V4-11 | Medium | S20 | 11650 (BD-146), 11762

**Problem.** The G-RUNG-65 register row (10118) has the phase "M2 slot registry; SRM-QM arm at lane entry".
- The M2 arms need no QM: the descriptor offered to a state-sensitive slot, reuse across a changed catalyst,
  protonation or water activity, mixed standard states, and the missing prefactor.
- They protect the measured-rate `activation_free_energy` slot that `fchem-durability` fills from M2.
- No bead owns them. The only owner is the §56.6 row "At SRM-QM entry", which opens on "G-RUNG-08 passed". If BET-11
  fails, that row never opens, so the slot split is never tested.

`dag.py` shows that BD-146 has BD-350, the slot-semantics bead, as an ancestor, so BD-146 can own the M2 arms.

**Old (11650, verbatim):**
```text
e2e: J-B-02's `FCHEM-DUR-SERVICE-LIFE` [402] now issued from this contract |
```
**New:**
```text
the `reference_fragment_barrier` and `activation_free_energy` slot specs registered as two types (§12.2; ADR-062) with G-RUNG-65's M2 arms: a `ReferenceFragmentBarrierDescriptor` offered to `activation_free_energy`, and a stored activation free energy reused after a catalyst, protonation or water-activity change, both refuse `FCHEM-RUNG-BARRIER-STATE-MISMATCH`; a planted 1 atm against 1 M bimolecular comparison (1.894 kcal·mol⁻¹ at 298.15 K) fails; a rate ratio without a prefactor statement refuses (R3X review, S20); e2e: J-B-02's `FCHEM-DUR-SERVICE-LIFE` [402] now issued from this contract |
```

**Old (11762, verbatim):**
```text
`reference_fragment_barrier` and `activation_free_energy` slot specs (ADR-062), G-RUNG-65; the G-RUNG-64 preflight arms
```
**New:**
```text
G-RUNG-65's SRM-QM arm on computed descriptors (the slot specs and the M2 arms are BD-146's; ADR-062); the G-RUNG-64 preflight arms
```

---

### R3XA-V4-12 | Low | S20 | 3368 (INV-RUNG-63), 2267 (§12.2 slot row), 3358 (§18.5)

**Problem.** The list of mandatory axes for the `activation_free_energy` slot appears in four places with four
different contents:

| Place | Axes listed |
|---|---|
| §18.1 (3286–3288) | Includes acid content |
| INV-RUNG-63 (3368) | Omits acid content |
| §12.2 slot row (2267) | Protonation, catalyst, water activity, temperature (no charge, solvation, standard state or mechanism) |
| §18.5 (3358) | Water activity, protonation, catalyst, temperature |

An implementer keying the slot from §12.2 would let a changed solvation convention or standard state reuse a value.
S20 lists both as binding.

**Old (3368, verbatim):**
```text
(charge and protonation, catalyst identity and loading, water activity, solvation convention, standard state, temperature, mechanism)
```
**New:**
```text
(charge and protonation, catalyst identity and loading, water activity, acid content, solvation convention, standard state, temperature, mechanism)
```

**Old (2267, verbatim):**
```text
| yes (protonation, catalyst, water activity, temperature) |
```
**New:**
```text
| yes (every mandatory axis of INV-RUNG-63: charge and protonation, catalyst identity and loading, water activity, acid content, solvation convention, standard state, temperature, mechanism) |
```

**Old (3358, verbatim):**
```text
exposed state (water activity, protonation, catalyst, temperature)
```
**New:**
```text
exposed state (every mandatory axis of INV-RUNG-63)
```

---

### R3XA-V4-13 | Low | S20 | 12383 (App. E.15)

**Problem.** S20 says that "electronic potential-energy differences are also not automatically activation free
energies", and its acceptance asks the exp(δ/RT) calculation to "state whether delta is activation free-energy error
and what is held fixed".
- E.15 now defines δ as a ΔG‡ error, which is right, and lists what is held fixed.
- It does not say that the tight-binding number SRM-QM produces is a ΔE‡ until zero-point, thermal and entropy terms
  are added. C106's ceiling is quoted from exactly that number.

**Old (12383, verbatim):**
```text
(§18.1); this formula bounds error within one of them, never the gap between them.
```
**New:**
```text
(§18.1); this formula bounds error within one of them, never the gap between them. An electronic barrier ΔE‡ (a
tight-binding or DFT number before zero-point, thermal and entropy terms) is not ΔG‡: its error is a δ here only after
those terms are computed under one declared convention for every compared path, and each report states which quantity
δ is and what was held fixed (R3X review, S20).
```

---

### R3XA-V4-14 | Low | S21 | 10117 (§50.2 G-RUNG-64†), 3369

**Problem.** INV-RUNG-62 binds "every SR3, SRM-QM and rare-event job". But G-RUNG-64 is staged only "at SRM-QM lane
entry", which opens after G-RUNG-08, and its known answers are all tight-binding pathways. If KILL-RUNG-05 fires, the
SR3 crate (M3) runs without a tested preflight.

**Old (10117, verbatim):**
```text
| At SRM-QM lane entry (§56.6), on M1's `estimate_cost` (INV-RUNG-06) |
```
**New:**
```text
| SR3 arm with the SR3 crate (M3, beside G-RUNG-05); SRM-QM arm at lane entry (§56.6); both on M1's `estimate_cost` (INV-RUNG-06) |
```

**Old (3369, verbatim):**
```text
on ≥ 3 measured pathways the preflight estimate brackets the measured wall time within its declared ratio. |
```
**New:**
```text
on ≥ 3 measured pathways the preflight estimate brackets the measured wall time within its declared ratio. SR3 arm (with the SR3 crate): a planted job whose step count times the measured per-step cost of that system exceeds the cap is refused or routed to a campaign envelope before start, and on ≥ 3 measured SR3 runs the estimate brackets the wall time. |
```

---

### R3XA-V4-15 | Low | S17 | 3085

**Problem.** "shifts every 1-4 Coulomb term by 4.0×10⁻⁵ relative, forty times the 10⁻⁶ OpenMM-parity tolerance" is
true per term. The parity tolerance, however, applies to total energies and forces, so the retyping fails parity
only when the 1-4 Coulomb share of the compared quantity exceeds 1e-6/4.0e-5 = 2.5%. S17 stated this condition ("in
a system dominated by a 1–4 electrostatic interaction"). CG2-60 isolates the term, so the test is unaffected.

**Old (3085, verbatim):**
```text
Retyping 0.8333 shifts every 1-4 Coulomb term by 4.0×10⁻⁵ relative, forty times the 10⁻⁶ OpenMM-parity tolerance (PD-169; R3X review, S17)
```
**New:**
```text
Retyping 0.8333 shifts every 1-4 Coulomb term by 4.0×10⁻⁵ relative, forty times the 10⁻⁶ OpenMM-parity tolerance, so any compared energy or force whose 1-4 Coulomb share exceeds 2.5% fails parity; CG2-60's four-atom chain isolates the term (PD-169; R3X review, S17)
```

---

### R3XA-V4-16 | Low | S19 | 3087 (§17.1 network builder, Verification column)

**Problem.** The Design cell now says that checking w_sol and ν_e against the kMC CI "is not evidence of agreement".
The Verification cell still lists the R2 "cross-rung consistency check", which is that same check.

**Old (3087, verbatim):**
```text
Build cost is charged (C101 excludes it) | G-VV-CG3-61; cross-rung consistency check |
```
**New:**
```text
Build cost is charged (C101 excludes it) | G-VV-CG3-61; w_sol and ν_e against the kMC interval reported as a diagnostic only, never as realization evidence (INV-RUNG-64) |
```

---

### R3XA-V4-17 | Low | S14 (with S10) | 7438–7439 (§39.5)

**Problem.** The rows of the upstream-gaps table run 5, 6, 8, 7. Row 8 (S10) was inserted above row 7.

**Old (7438–7439, verbatim):**
```text
| 8 | No structural-relaxation (fictive-temperature or aging-time) shift on the viscoelastic laws | fs-material | UA-61 (R3X review, S10) | `fchem-laws` conditional adapter behind G-DUR-60 (§20.1); otherwise the `structural` slot is recorded with no response coupling |
| 7 | No soft-touch PU or polyol pack; no PU aging or humidity series | Data | UA-12 (measured DMA, DSC families) | DR-X2-04 search; OPEN-OWN-06 |
```
**New:**
```text
| 7 | No soft-touch PU or polyol pack; no PU aging or humidity series | Data | UA-12 (measured DMA, DSC families) | DR-X2-04 search; OPEN-OWN-06 |
| 8 | No structural-relaxation (fictive-temperature or aging-time) shift on the viscoelastic laws | fs-material | UA-61 (R3X review, S10) | `fchem-laws` conditional adapter behind G-DUR-60 (§20.1); otherwise the `structural` slot is recorded with no response coupling |
```

---

### R3XA-V4-18 | Low | S16 | 13177 (App K)

**Problem.** INV-RUNG-09 was narrowed in §14.4 (2632) to "Full base-partition coverage or refusal, where the method
defines a base partition". The App K index still uses the R2 description, which is the universal-partition rule that
S16 removed.

**Old (13177, verbatim):**
```text
| INV-RUNG-09 | Full group coverage or refusal | §14.4 |
```
**New:**
```text
| INV-RUNG-09 | Full base-partition coverage or refusal, where the method defines a base partition | §14.4 |
```

## 3. Residue-sweep appendix

- Sweeps ran over the whole plan (14,476 lines) with `grep -n -i -E` (`$TMPDIR/V4/sweep.sh`). Patterns marked "cs"
  were run case-sensitively in python.
- "Clean" means every hit is consistent with the R3 rule.

| # | Old concept | Pattern | Hits | Disposition |
|---|---|---|---|---|
| 1 | TB runtime numbers | `4,550\|4550\|210–4,550\|75 min` | 9 (3206, 3239, 3261, 3263, 3369, 3728, 10117, 10827, 12456) | 8 consistent with "straddles the cap" and INV-RUNG-62; 3728 → R3XA-V4-04 |
| 2 | "TB fits one run" | `fits one (RULE 1.1 )?run\|fits a one-hour\|fits the cap\|×10–100` | 18 | TB hits 3206, 3239, 3264, 3269 and 10827 are clean; 3728 → 04. The other 12 are W7 and J-A "fits one run" statements, which are correct (D-001) |
| 3 | NVE drift as the only sampler check | `\bNVE\b` (cs); `energy drift\|drift bound`; `G-RUNG-05\b` | 2 (3089, 3136); 2 (3089, 3137); 17 | NVE hits all say NVE is integrator-only. G-RUNG-05 battery lists agree in §17.6, §54.9 (10825) and §56.6 (11732, 11761); 10069 → 05 |
| 4 | Heavy-atom-only GC | `heavy atom`; `exactly one (base )?group`; `group coverage` | 2; 1; 2 | 2564 is qualified ("where the method defines a base partition"); 8978 is a performance table (unrelated); 2639 is a failure mode (fine); 13177 → 18 |
| 5 | Charges not bound to FF identity | `QEq`; `0\.8333\|5/6` | 2 (3130, 10430); 5 (3085, 9507, 12457, 12458, 14155) | QEq appears only as a `ForceFieldRef`-bound SeedPrior variant (3130) and as the offline OPEN-RUNG-02 test. The decimal hits are all correct; 3085 wording → 15 |
| 6 | State-insensitive barrier slot | `relative_barrier`; `state-insensitive\|not state-sensitive\|non-state-sensitive`; `reference_fragment_barrier`; `activation_free_energy`; `\bstate-sensitive\b` (cs) | 0; 2 (3284, 12916); 5; 7; 18 | `relative_barrier` is gone. "State-insensitive" appears only for the reference-fragment descriptor. Axis lists differ → 12; E.15 → 13; M2 owner → 11 |
| 7 | 3-D network without bias check | `kMC (CI\|confidence interval\|interval)`; `cross-rung consistency`; `distance criterion`; `SpatialCure` | 3 (3087, 3215, 9473); 1 (3087); 1 (3087); 3 | All in negating context except the 3087 Verification cell → 16. `SpatialCure` has no kill → 03 |
| 8 | Static, measured-only surface | `not a modelled variable\|not a fourth\|measured-only surface\|no kinetics evolves`; `Surface: measured only`; `measured only\|Measured only\|measured-only` | 2 (7253, 11650); 1 (7413); 35 | 11650 is reconciled with BD-403. The surface-relevant hits 4039, 5376, 7253, 7413, 7453 and 7454 → 07. 1800, 1801, 4032, 7376 and 10112 are qualified by "card" or "fallback" and are clean. The other 24 concern tack, DSC, aging and other lanes and are consistent |
| 9 | Tack from modulus with no adhesion lane | `none filed`; `tack.by.modulus`; `NO-ADHESION-LAW` | 0; 9; 6 | "none filed" is gone (§39.5 row 6 names UA-60). Tack-by-modulus appears only as a refusal or null. NO-ADHESION-LAW hits are consistent with §16.9. Remaining S14 gaps → 08, 09 |
| 10 | Fixed geometry, unloaded coupon, uniform PCM distribution | `unloaded`; `fixed (geometry\|coupon)`; `PCM-rich`; `graded`; `SlotSemantics`; `AxisFrame`; `tensor` | 6; 0; 3; 39; 10; 1; 5 | `unloaded` means a PCM-free foam (NULL-0, foil, Fermi), or appears in 4498's and 7095's loaded-state rules: clean. PCM-rich (2843, 5593, 5598) now points to the architecture action. `graded` is either architecture-consistent or another sense. Tensor typing is missing → 10 |
| 11 | Barrier slots without environment or free-energy awareness | as #6, plus `exposed state` | — | → 12, 13 |
| 12 | ADR-063 shelving | `ADR-063`; `UNMEASURED-KILLED`; `OperationallyBlocked`; `shelved form\|shelved-input`; `\[M\] lane` | 9; 59; 2 (10684, 11562); 0; 18 | "Shelved form" is not yet in the plan (R4-cc_4-02 pending). [M] lanes are the SRM crate lanes only. Module kills are missing at 10119–10122 → 01, 02, 03 |
| 13 | Gel-point "opposite sides" | `cannot catch\|other side\|opposite sides\|straddl` | 9 | 2686 says "not because they straddle it" (correct). The others concern TB, HS bounds and unrelated topics: clean |
| 14 | Water EW 9.008 | `9\.008\|18\.016\|18\.015` | 7 | Every 9.008 is labelled display rounding: clean |
| 15 | GF-02b relative °C tolerance | `GF-02b` | 11 | 4065, 6855 and 9499 carry "0.1 K absolute": clean |
| 16 | WLF pole with unprimed C₂ | `T0 − C2\|T0 - C2\|C₂′\|C2′` | 6 | 6555, 12283 and 12453 give T₀ − C₂′ = T_r − C₂: clean |
| 17 | §38.4 "exact" | `semi-infinite formula` | 1 (7095) | Qualified as the exact solution of the idealized model: clean |
| 18 | PROT-DSC-04 identity | `PROT-DSC-04` | 9 | All OIT or antioxidant depletion: clean; I-S2's correction is right |
| 19 | ID block use | `KILL-[A-Z]+-15\d\|PD-23\d\|G-[A-Z]+-15\d\|INV-[A-Z]+-15\d` | 0 | IDs used here are free: KILL-RUNG-150, -151, KILL-GYM-150…152, PD-230, PD-231 |
