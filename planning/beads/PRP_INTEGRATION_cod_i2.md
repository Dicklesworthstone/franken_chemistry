# PRP Phase B integration — cod_i2

Source: PRP_PROPOSALS.md at aeec255. Live Appendix K baseline: 1,579 IDs and 219 PD rows. The existing printed Total (1,571) is stale. Live plan graph: 258 beads and 693 dependencies.

## G1 — Gate plants and Appendix K

§20A.2 gives separate substrate, surface and cure values. §28A.1 and §50.2 distinguish catch-all margin, false discovery, and the existing amendment compiler and selector failures. §29.7 preserves an independent branch. §16.6 tests ternary frame invariance with nonzero cross terms. §9.8 GF-53 (c) requires a return to equilibrium. PD-634 through PD-638 had zero hits in the plan and tracker before minting.

### PRP-006 plan change

```diff
- cure profile reach the achieved state |
+ cure profile reach the achieved state, and PD-634 (a provider reporting a uniform profile at the profiled mean) fails the Bi_m = 10 substrate and surface values and the cure profile (beads PRP) |
```

### PRP-008 plan change

```diff
- in worlds whose truth is in the bank, accepted amendments stay within the sealed false-discovery bound;
+ in worlds whose truth is in the bank, accepted amendments stay within the sealed false-discovery bound (PD-635, an always-accept workbench, exceeds it and fails; PD-636, an amendment that restates the catch-all, does not clear the margin; beads PRP);
```

### PRP-016 plan change

```diff
- PD-633 (replay tolerating missing dependency, stale calibration retained, or T-QUARANTINE bytes exported) fails (beads D1)
+ PD-633 (replay tolerating missing dependency, stale calibration retained, a requalification that touches an independent branch, or T-QUARANTINE bytes exported) fails (beads D1; beads PRP)
```

### PRP-016 plan change

```diff
- replay capsule missing dependency, retaining stale calibration or exporting quarantine bytes
+ replay capsule missing dependency, stale calibration, independent-branch requalification or quarantine export
```

### PRP-041 plan change

```diff
- PD-151, PD-417 and PD-418 fail
+ PD-151, PD-417, PD-418 and PD-637 (a ternary frame map that drops the Maxwell–Stefan cross terms; beads PRP) fail
```

### PRP-041 plan change

```diff
- PD-151, PD-152 and PD-418 failing
+ PD-151, PD-152, PD-418 and PD-637 failing
```

### PRP-042 plan change

```diff
- PD-625 unbooked wipe mass on arm (b) fails; beads D1); PD-153 fails both ways
+ PD-625 unbooked wipe mass on arm (b) fails; beads D1; PD-638, a sealed repartition that does not return to its equilibrium partition, fails arm (c); beads PRP); PD-153 fails both ways
```

### PRP-006/008/041/042 plan change

```diff
- | §50.2 (G-GYM-103; FW-44; beads D1) |
- 
- ### MVC
+ | §50.2 (G-GYM-103; FW-44; beads D1) |
+ | PD-634 | uniform-at-the-mean profile provider for G-RUNG-491's M3 arm | §50.2 (G-RUNG-491; FW-19; beads PRP) |
+ | PD-635 | always-accept A05 workbench breaching the false-discovery bound | §50.2 (G-GYM-494; FW-33; beads PRP) |
+ | PD-636 | catch-all restatement credited as beating the catch-all | §50.2 (G-GYM-494; FW-33; beads PRP) |
+ | PD-637 | a ternary frame map dropping the Maxwell–Stefan cross terms | §16.6 (G-RUNG-51; BD-353; beads PRP) |
+ | PD-638 | a sealed no-reaction repartition that does not return to its equilibrium partition | §50.2 (G-DUR-50 arm (c); BD-354; beads PRP) |
+ 
+ ### MVC
```

### G1 recount plan change

```diff
- ### PD — Planted defects (219)
+ ### PD — Planted defects (224)
```

### G1 recount plan change

```diff
- Total: 1,571 IDs
+ Total: 1,584 IDs
```

## G2 — Typed refusal catalogue and cross-references

BD-403 explicitly refuses friction offered as tack and owns the surface endpoint. §16.7 and §23.3 name the two rejected input routes. INV-RUNG-470 separates unequal dynamics from the mandatory-axis test owned by INV-RUNG-63.

### PRP-043 plan change

```diff
- beads R2); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1) |
+ beads R2); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1); `fchem-durability` (-TACK-BY-FRICTION, at the surface-state endpoint boundary, BD-403; beads PRP) |
```

### PRP-047 plan change

```diff
- (OPEN-RUNG-07 default unchanged: no local absolute FH solve)
+ (OPEN-RUNG-07 default unchanged: no local absolute FH solve; a ψ_mix from neither the bridge nor a measured card refuses `FCHEM-PROT-FH-NO-BRIDGE`, beads PRP)
```

### PRP-047 plan change

```diff
- | PROT | `fchem-protocol`; `fchem-thermo-bridge` (-PARTITION-UNMEASURED)
+ | PROT | `fchem-protocol`; `fchem-thermo-bridge` (-PARTITION-UNMEASURED); `fchem-rung-meso` (-FH-NO-BRIDGE for a ψ_mix provider; beads PRP)
```

### PRP-047 plan change

```diff
- | FCHEM-PROT-FH-NO-BRIDGE | Flory–Huggins fit without fchem-thermo-bridge (UA-08) |
+ | FCHEM-PROT-FH-NO-BRIDGE | Flory–Huggins fit, or a ψ_mix provider, without fchem-thermo-bridge (UA-08) |
```

### PRP-047 plan change

```diff
- Non-Fickian traces: the D fit is refused, the trace kept; partition from δ without a declared model
+ Non-Fickian traces: the D fit is refused, the trace kept; partition from δ without a declared model (`FCHEM-PROT-PARTITION-UNMEASURED`; beads PRP)
```

### PRP-051 plan change

```diff
- A rate is reused only at an equal `KineticDynamicsSpec` and INV-RUNG-63's mandatory axes (R6X review, S15). |
+ A rate is reused only at an equal `KineticDynamicsSpec` (a reuse at an unequal spec refuses the same code) and INV-RUNG-63's mandatory axes (R6X review, S15; beads PRP). |
```

### PRP-051 plan change

```diff
- -RATE-DYNAMICS-UNDECLARED (a rate claim without a `KineticDynamicsSpec`, or a rate asked of an equilibrium free-energy method; §18.5, INV-RUNG-470; R6X review, S15) |
+ -RATE-DYNAMICS-UNDECLARED (a rate claim without a `KineticDynamicsSpec`, a rate asked of an equilibrium free-energy method, a biased clock reused without its time-recovery assumption, or a rate reused at an unequal spec; §18.5, INV-RUNG-470; R6X review, S15; beads PRP) |
```

### PRP-051 plan change

```diff
- | FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED | Rate claim without dynamics, or a rate asked of a free-energy method | §18.5 (also §29.6) |
+ | FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED | Rate claim without dynamics, a rate asked of a free-energy method, or a rate reused at an unequal spec | §18.5 (also §29.6) |
```

## G3 — The cap manifest writer and shelving triggers

§53.2 assigns OPEN-OWN-08 to BD-139, and §56.7 item 5 assigns branch writing to the bead selecting the branch. The early-shelving branch requires the cause of shelving to be cleared. The host-admission trigger for a never-entered module stays.

### PRP-031 plan change

```diff
- form, so BD-142 cites BD-123's ADR and BD-193's disposition only; beads R1), composing any worker branch already
-    recorded.
+ form, so BD-142 cites BD-123's ADR and BD-193's disposition only; beads R1), and BD-139 for the OPEN-OWN-08
+    24-month cap (the M5/M6 kills it leaves unopened, §54.10; beads PRP), composing any worker branch already recorded.
```

### PRP-031 plan change

```diff
- excluded from the DUR4 denominator; R2 review; beads R1) |
+ excluded from the DUR4 denominator; R2 review; beads R1); when OPEN-OWN-08 caps the plan at 24 months, the record writes the cap's branch manifest listing each applicable M5/M6 kill (§54.10, §56.7 item 5; beads PRP) |
```

### PRP-039 plan change

```diff
- module re-opens and is measured first. A module never entered because its host row or lane, or its data, never
+ module re-opens and is measured first. An early shelving's re-open trigger is the failed arm recorded green on a
+      later candidate or, where the data were absent, their admission (beads PRP). A module never entered because its
+      host row or lane, or its data, never
```

## G4 — Journey policy logging and random-input tests

§7.2 A10 binds each admission decision to its receipt's policy fingerprint. §56.0 separately names the illustrative log and every invariant's test.

### PRP-040 plan change

```diff
- name their fixture in `"stage"`; beads R1):
+ name their fixture in `"stage"`; `"policy"` is the admission policy fingerprint in force (§7.2 A10), or null for an
+ event that records no admission decision, and a decision-function or design digest goes in `"inputs"`; beads R1;
+ beads PRP):
```

### PRP-045 plan change

```diff
-    invariant the row names has a property or metamorphic test; and an **e2e journey check** passes: an integration
+    invariant the row names has a property or metamorphic test (a property test over random inputs states its
+    generator and case count, logs its seed in `inputs`, and prints the seed of a failing case; beads PRP); and an
+    **e2e journey check** passes: an integration
```

## G5 — Phase cuts and kill records

§8.7 and §51.1 retain both KILL-ID-01 triggers. §51.1 dates KILL-GYM-494 at month 30 and KILL-RUNG-151 no later than the owner's last exit. Several §56.6 rows open before the cap can remove their later arms.

### PRP-053 plan change

```diff
- KILL-ID-01 (re-key not invertible)
+ KILL-ID-01 (re-key not invertible, or an anchor from a method-unstated row; beads PRP)
```

### PRP-032 plan change

```diff
- KILL-RUNG-150, KILL-GYM-150…152) decided
+ KILL-RUNG-150, KILL-GYM-150…152, and KILL-RUNG-151 when OPEN-OWN-08 makes this the last exit; beads PRP) decided
```

### PRP-014 plan change

```diff
- | G-GYM-494 | KILL-GYM-494 (tranche end) |
+ | G-GYM-494 | KILL-GYM-494 (month 30) |
```

### PRP-052 plan change

```diff
- every M5/M6 kill whose forward row does not open (among them
+ every M5/M6 kill not decided on a completed measured arm by the M4 exit, whether its forward row never opened or opened with that arm incomplete (among them
```

### PRP-052 plan change

```diff
- with `OPEN-DUR-80`'s governing default recorded beside them (beads D1) |
+ with `OPEN-DUR-80`'s governing default recorded beside them (beads D1); an arm measured to completion before the M4 exit keeps its measured disposition, never `MEASURED-MISS` without a measured miss (beads PRP) |
```

## G6 — Forward minting, row references and M4 decision ownership

DECOMPOSE_BRIEF.md supplies the one-to-one mapping. Row numbering includes the inserted conditional row 37. §54.9 gives month-24 graduation and shelving decisions for M3-built modules to the M4 assembler. PRP-035 is merged into PRP-015.

### PRP-028 plan change

```diff
- and is listed above its first dependent (§56.0). Nothing below may start before its opening condition. As each row opens, the bead that
+ and is listed above its first dependent (§56.0); the minting maps each forward child (FW-NN.NN) of the rows it mints
+ to its new bead (beads PRP). Nothing below may start before its opening condition. As each row opens, the bead that
```

### PRP-038 plan change

```diff
- (coordinated with §56.6 row 41 for live endpoint confirmation)
+ (coordinated with §56.6 row 42 for live endpoint confirmation)
```

### PRP-038 plan change

```diff
- (exported via row 44's replay capsules when available)
+ (exported via row 45's replay capsules when available)
```

### PRP-015 plan change

```diff
- | G-DUR-61 arm (c); KILL-DUR-61 at the M4 exit |
+ | G-DUR-61 arm (c); KILL-DUR-61 is decided at the M4 exit by row 10's assembler (§54.9; beads PRP) |
```

## G7 — SRP capability and holdout dispositions

§43.6 keeps the control-verb ceiling closed and extends scientific operations through `Describe`. §54.0 rule 7 distinguishes a failed adequacy check from a complete lack of eligible clusters.

### PRP-012 plan change

```diff
- so the opcode set stays closed; whether that kind is added is
+ so the opcode set stays closed; whether that capability operation is added is
```

### PRP-012 plan change

```diff
- | **OPEN-RUNG-40** | One new worker request kind for the 1-D path. Default:
+ | **OPEN-RUNG-40** | One new `Describe`-declared worker capability operation for the 1-D path (§43.6; never a new frame kind). Default:
```

### PRP-012 plan change

```diff
- the journey step and the ratchet count (≤ 12)
+ the journey step and the `Describe` manifest entry (operation id, schema version, units, domain; §43.6), with the control-verb count unchanged (INV-SUB-06)
```

### PRP-026 plan change

```diff
- that analysis uses untouched disjoint clusters or is
- recorded unmeasured. BD-307's check runs on a planted access record first: a state outcome, a product outcome or a derived
+ that analysis uses untouched disjoint clusters or is
+ recorded unmeasured (`UNMEASURED-KILLED`: `Underpowered` when fewer eligible clusters remain than the sealed design
+ needs, `Unavailable` when none remain; §54.0 rule 7; beads PRP). BD-307's check runs on a planted access record
+ first: a state outcome, a product outcome or a derived
```

## G8 — Debond holdout fail-closed registration

§16.9 and §50.2 require sealed tolerances and a preregistered adequacy check. §54.0 rule 7 supplies the unmeasured dispositions. §56.6 places this transfer at M4.

### PRP-033 plan change

```diff
-   sealed synthetic pair, and on measured pairs under sealed tolerances, when none separates, `Unavailable` without eligible measured data, `Underpowered` when the evidence fails the preregistered adequacy check and `CriterionNotMet` for an eligible, adequately powered completed comparison, with conclusion `Inconclusive` unless a registered conclusion rule applies (per §54.0 rule 7; beads D1); held-out
+   sealed synthetic pair, and on measured pairs under sealed tolerances, when none separates, `Unavailable` without eligible measured data, `Underpowered` when the evidence fails the preregistered adequacy check (an unregistered design or adequacy check blocks holdout access and scoring: `Pending` before the M4 exit, `OperationallyBlocked` at it; beads PRP) and `CriterionNotMet` for an eligible, adequately powered completed comparison, with conclusion `Inconclusive` unless a registered conclusion rule applies (per §54.0 rule 7; beads D1); held-out
```

### PRP-033 plan change

```diff
- | **G-RUNG-62** | Debond lane (S14): the Kendall and JKR half-space limits to 10⁻³; over each complete loading–dwell–detachment history, work in equals stored plus dissipated plus surface energy within 10⁻⁶ relative, and the constitutive dissipation rate is ≥ 0 at every step; v → 0 gives w in the declared reversible, fully equilibrated, area-normalized limit; monotonicity in separation rate is asserted only on the reduced model and regime that establish it (a Gent–Schultz fixture with monotone φ), never for a passive bulk in general: on GF-74's passive case the provider reproduces the work and peak force at its three sealed rates within 2% relative, so a provider that imposes monotone work (PD-420), which misses one of the last two by at least 8.2%, fails (R6X review, S03); a sealed synthetic pair with equal G′(1 Hz) and different w, whose reference tack contrast exceeds the fixture tolerance, is reproduced within that tolerance, so a tack-by-modulus provider (contrast 0) fails it (in the elastic flat-punch limit, equal E* with w = 0.04 against 0.08 J·m⁻² gives a Kendall pull-off ratio of √2 = 1.414; R5 review); held-out separation rate, dwell, thickness, counterface and surface state (a measured PROT-SURF-01 or PROT-SURF-60 state, such as one after a PROT-AGE-07 wipe or a rest-only bloom; a card-carried state only inside its `SurfaceTransitionCard`'s box and only after G-DUR-61 arm (c) has passed) predicted within the declared tolerance on PROT-TACK-60 data; measured discrimination: the G′(1 Hz) matching tolerance, the tack-contrast tolerance, the combined-error threshold and the modulus-only bound (the largest tack difference the tack-by-modulus null, fitted on discovery data, gives across the allowed G′ mismatch) are sealed before any PROT-TACK-60 holdout is opened, and on each eligible measured pair (G′(1 Hz) within the matching tolerance, different surface state, the other test axes matched or adjusted as declared) the predicted tack difference agrees with the measured one within the contrast tolerance and has its sign wherever the absolute measured difference exceeds the combined-error threshold; a pair separates only when its absolute measured difference exceeds the modulus-only bound plus the larger of the contrast tolerance and the combined-error threshold, so that any modulus-only prediction misses it by more than the contrast tolerance (R6 review); if no pair separates, the arm is `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check, or `CriterionNotMet` for an eligible, adequately powered completed comparison (§54.0 rule 7; beads D1), never a pass, and the lane claims no measured equal-G′ surface-state discrimination (R3X review, S14, S15; R5 review); a planted tack-by-modulus provider fails the held-out transfer. |
+ | **G-RUNG-62** | Debond lane (S14): the Kendall and JKR half-space limits to 10⁻³; over each complete loading–dwell–detachment history, work in equals stored plus dissipated plus surface energy within 10⁻⁶ relative, and the constitutive dissipation rate is ≥ 0 at every step; v → 0 gives w in the declared reversible, fully equilibrated, area-normalized limit; monotonicity in separation rate is asserted only on the reduced model and regime that establish it (a Gent–Schultz fixture with monotone φ), never for a passive bulk in general: on GF-74's passive case the provider reproduces the work and peak force at its three sealed rates within 2% relative, so a provider that imposes monotone work (PD-420), which misses one of the last two by at least 8.2%, fails (R6X review, S03); a sealed synthetic pair with equal G′(1 Hz) and different w, whose reference tack contrast exceeds the fixture tolerance, is reproduced within that tolerance, so a tack-by-modulus provider (contrast 0) fails it (in the elastic flat-punch limit, equal E* with w = 0.04 against 0.08 J·m⁻² gives a Kendall pull-off ratio of √2 = 1.414; R5 review); held-out separation rate, dwell, thickness, counterface and surface state (a measured PROT-SURF-01 or PROT-SURF-60 state, such as one after a PROT-AGE-07 wipe or a rest-only bloom; a card-carried state only inside its `SurfaceTransitionCard`'s box and only after G-DUR-61 arm (c) has passed) predicted within the declared tolerance on PROT-TACK-60 data; measured discrimination: the G′(1 Hz) matching tolerance, the tack-contrast tolerance, the combined-error threshold and the modulus-only bound (the largest tack difference the tack-by-modulus null, fitted on discovery data, gives across the allowed G′ mismatch) are sealed before any PROT-TACK-60 holdout is opened, and on each eligible measured pair (G′(1 Hz) within the matching tolerance, different surface state, the other test axes matched or adjusted as declared) the predicted tack difference agrees with the measured one within the contrast tolerance and has its sign wherever the absolute measured difference exceeds the combined-error threshold; a pair separates only when its absolute measured difference exceeds the modulus-only bound plus the larger of the contrast tolerance and the combined-error threshold, so that any modulus-only prediction misses it by more than the contrast tolerance (R6 review); if no pair separates, the arm is `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check (an unregistered design or adequacy check blocks holdout access and scoring: `Pending` before the M4 exit, `OperationallyBlocked` at it; beads PRP), or `CriterionNotMet` for an eligible, adequately powered completed comparison (§54.0 rule 7; beads D1), never a pass, and the lane claims no measured equal-G′ surface-state discrimination (R3X review, S14, S15; R5 review); a planted tack-by-modulus provider fails the held-out transfer. |
```

### PRP-033 plan change

```diff
- | G-RUNG-62† | Normal-adhesion and debonding lane (§16.9; R3X review, S14) | `fchem-rung-meso` | M3 kernel; M4 transfer (§56.6) | Kendall and JKR limits; energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history, each history checked on its own (PD-626 geometry-swapped pull-off or omitted-dwell/negative-dissipation mutant fails; beads D1); monotonicity in separation rate only on the reduced model and regime that establish it, with GF-74's passive interior work maximum reproduced and PD-420 (monotone work imposed) failing (R6X review, S03); v → 0 gives w in the declared reversible, area-normalized limit; a sealed synthetic equal-G′ different-w pair whose tack contrast exceeds the fixture tolerance fails the zero-contrast tack-by-modulus mutant; measured equal-G′ discrimination with matching, contrast and combined-error tolerances and the modulus-only bound sealed before the holdout opens (§16.9); when no measured pair separates from the tack-by-modulus null, the disposition is `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check and `CriterionNotMet` for an eligible, adequately powered completed comparison, never a pass, with conclusion `Inconclusive` unless a registered conclusion rule applies (§54.0 rule 7; beads D1) (R5 review; R6 review); held-out rate, dwell, thickness, counterface and surface state; planted tack-by-modulus fails | Fixture suite; PROT-TACK-60 data | Probe tack measured-only (KILL-RUNG-60) |
+ | G-RUNG-62† | Normal-adhesion and debonding lane (§16.9; R3X review, S14) | `fchem-rung-meso` | M3 kernel; M4 transfer (§56.6) | Kendall and JKR limits; energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history, each history checked on its own (PD-626 geometry-swapped pull-off or omitted-dwell/negative-dissipation mutant fails; beads D1); monotonicity in separation rate only on the reduced model and regime that establish it, with GF-74's passive interior work maximum reproduced and PD-420 (monotone work imposed) failing (R6X review, S03); v → 0 gives w in the declared reversible, area-normalized limit; a sealed synthetic equal-G′ different-w pair whose tack contrast exceeds the fixture tolerance fails the zero-contrast tack-by-modulus mutant; measured equal-G′ discrimination with matching, contrast and combined-error tolerances and the modulus-only bound sealed before the holdout opens (§16.9); when no measured pair separates from the tack-by-modulus null, the disposition is `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check (an unregistered design or adequacy check blocks holdout access and scoring: `Pending` before the M4 exit, `OperationallyBlocked` at it; beads PRP) and `CriterionNotMet` for an eligible, adequately powered completed comparison, never a pass, with conclusion `Inconclusive` unless a registered conclusion rule applies (§54.0 rule 7; beads D1) (R5 review; R6 review); held-out rate, dwell, thickness, counterface and surface state; planted tack-by-modulus fails | Fixture suite; PROT-TACK-60 data | Probe tack measured-only (KILL-RUNG-60) |
```

### PRP-033 plan change

```diff
- | M3–M4 | Normal-adhesion and debonding lane (R3X review, S14): `fchem-rung-meso::debond` with the Kendall and JKR limits, energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history and GF-74's passive interior work maximum with PD-420 failing (R6X review, S03), and the sealed synthetic equal-G′ contrast pair (M3), PROT-TACK-60 panel data and held-out transfer (M4), with the measured equal-G′ discrimination, if no measured pair separates from the sealed modulus-only bound, recorded `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check or `CriterionNotMet` for an eligible, adequately powered completed comparison (§16.9; §54.0 rule 7; beads D1; R5 review; R6 review); UA-60 filed | WP-13, WP-33, WP-38 | BD-403 (surface state), or under BD-403's shelved form measured surface states only (this row's shelved-input form); G-WEDGE-02; the M4 transfer only after G-DUR-61 arm (c) has a recorded outcome: passed, or failed or shelved with KILL-DUR-61's fallback in force (§56.7 item 5), in which case the surface-state transfer arm uses measured surface states only (R3X review, S14, S15) | G-RUNG-62; KILL-RUNG-60 at the M4 exit |
+ | M3–M4 | Normal-adhesion and debonding lane (R3X review, S14): `fchem-rung-meso::debond` with the Kendall and JKR limits, energy balance and nonnegative constitutive dissipation over each complete loading–dwell–detachment history and GF-74's passive interior work maximum with PD-420 failing (R6X review, S03), and the sealed synthetic equal-G′ contrast pair (M3), PROT-TACK-60 panel data and held-out transfer (M4), with the measured equal-G′ discrimination, if no measured pair separates from the sealed modulus-only bound, recorded `Unavailable` without eligible data, `Underpowered` when the evidence fails the preregistered adequacy check (an unregistered design or adequacy check blocks holdout access and scoring: `Pending` before the M4 exit, `OperationallyBlocked` at it; beads PRP) or `CriterionNotMet` for an eligible, adequately powered completed comparison (§16.9; §54.0 rule 7; beads D1; R5 review; R6 review); UA-60 filed | WP-13, WP-33, WP-38 | BD-403 (surface state), or under BD-403's shelved form measured surface states only (this row's shelved-input form); G-WEDGE-02; the M4 transfer only after G-DUR-61 arm (c) has a recorded outcome: passed, or failed or shelved with KILL-DUR-61's fallback in force (§56.7 item 5), in which case the surface-state transfer arm uses measured surface states only (R3X review, S14, S15) | G-RUNG-62; KILL-RUNG-60 at the M4 exit |
```

## G9 — Material transfer representation and reaction–diffusion wording

§39.2 requires measured counterface transfer and distinguishes bloom from subsequent removal. A removal that no reservoir books still refuses under INV-DUR-61. §39.3 retains both mechanism-change refusals.

### PRP-001 plan change

```diff
-     pub reservoirs: Vec<Reservoir>,          // bulk, surface layer, wipe, external medium, vapour
+     pub reservoirs: Vec<Reservoir>,          // bulk, surface layer, wipe, counterface, external medium, vapour
```

### PRP-001 plan change

```diff
-     inventory: MobileSpeciesInventory,   // per species, the amount in each reservoir (bulk, surface, wipe, medium,
-                                          //   vapour): moles where a booked reaction or binding touches it (§16.4)
+     inventory: MobileSpeciesInventory,   // per species, the amount in each reservoir (bulk, surface, wipe,
+                                          //   counterface, medium, vapour): moles where a booked reaction or
+                                          //   binding touches it (§16.4; beads PRP)
```

### PRP-001 plan change

```diff
-     WipeTransfer { species: SpeciesId },               // to a wipe reservoir, mass counted there
+     WipeTransfer { species: SpeciesId },               // to a wipe reservoir, mass counted there
+     CounterfaceTransfer { species: SpeciesId },        // to the counterface reservoir, mass counted there (beads PRP)
+     SurfaceMigration { species: SpeciesId },           // bulk to surface layer (bloom at rest); total unchanged
```

### PRP-001 plan change

```diff
- each with its amount per reservoir (bulk, surface layer, wipe, medium, vapour)
+ each with its amount per reservoir (bulk, surface layer, wipe, counterface, medium, vapour)
```

### PRP-013 plan change

```diff
- contract, §39.2's ledger), and its marker forecast is a depth profile read through the marker's protocol, never a bulk (a bulk-rate claim outside the regime boundary refuses `FCHEM-DUR-MECHANISM-CHANGE`; beads D1)
- rate. An `AccelerationMapping` (§9.5) that crosses a regime boundary is an extrapolation across a mechanism change and
- refuses `FCHEM-DUR-MECHANISM-CHANGE`. Acid autocatalysis uses the free acid activity under declared speciation and
+ contract, §39.2's ledger), and its marker forecast is a depth profile read through the marker's protocol, never a bulk
+ rate (a bulk-rate claim outside the regime boundary refuses `FCHEM-DUR-MECHANISM-CHANGE`; beads D1). An
+ `AccelerationMapping` (§9.5) that crosses a regime boundary is an extrapolation across a mechanism change and
+ refuses `FCHEM-DUR-MECHANISM-CHANGE`. Acid autocatalysis uses the free acid activity under declared speciation and
```

## G10 — Shadow Lab's mass-tracking dependency

§35.4 includes J-B's mass-tracking sheets. BD-152 owns the kernel and precedes BD-167. WP-35, the consumer, already draws on WP-18, the provider.

### PRP-023 plan change

```diff
- | BD-167 | Shadow Lab round trip | WP-35 | BD-151, BD-165 |
+ | BD-167 | Shadow Lab round trip | WP-35 | BD-151, BD-152, BD-165 |
```

### PRP-023 plan change

```diff
- M2 outline: 74) and 693 dependency edges.
+ M2 outline: 74) and 694 dependency edges.
```

## Independent accepted plan edits

Checked §13.2 tokenization and §18.1 gate ownership, §46.8 reference choice, §18.5 timing, §37.2 versus the J-A rows, BD-181's re-hash, Rust's reserved `use`, §20.4's held-out split, §51.1's fallbacks, §48.2's conformance and kind rules, and §47.3's rationale rule. PRP-025 remains rejected because §48.2's general conformance rule covers BD-303.

### PRP-010 plan change

```diff
- charge   := ("+" | "-") digits?
+ charge   := ("+" | "-") digits?                  // sign first: sulfate(2-) is SO4-2; SO42- is O42 with charge -1
```

### PRP-011 plan change

```diff
- | G-RUNG-08† | SRM-QM within-family test (§18.4) |
+ | G-RUNG-08† | SRM-QM within-family test (§18.1) |
```

### PRP-011 plan change

```diff
- | G-RUNG-08 | SRM-QM within-family test (§18.4) | §18.4 (also §50.2) |
+ | G-RUNG-08 | SRM-QM within-family test (§18.1) | §18.1 (also §50.2) |
```

### PRP-018 plan change

```diff
- where RULE 1.1 caps a single run—within the declared criterion)
+ where RULE 1.1 caps a single run, the reference kind declared with the criterion before the first attempt—within the declared criterion)
```

### PRP-019 plan change

```diff
- within its declared ratio (sealed per model family before evaluation;
+ within its declared ratio (estimate ÷ measured wall time; sealed per model family before evaluation;
```

### PRP-019 plan change

```diff
- the estimate brackets the wall time (R3X review, S21)
+ the estimate brackets the measured wall time within the same declared ratio (R3X review, S21; beads PRP)
```

### PRP-024 plan change

```diff
- # J-A-02, PCM thermal recharge (BD-170, BD-400; beads D1)
+ # J-A-02, PCM thermal recharge (BD-169, BD-400; beads D1; beads PRP)
```

### PRP-027 plan change

```diff
- The binary's BLAKE3 and the sibling revisions go in
- `upstream.lock`;
+ The binary's BLAKE3 and each sibling's revision and tracked-file hash (§41.5 encoding; beads PRP) go in
+ `upstream.lock`;
```

### PRP-027 plan change

```diff
- `deps_clone_blake3` holds one file pair per `git ls-files` path in that
- order.
+ `deps_clone_blake3` holds one file pair per `git ls-files` path in that
+ order; each sibling clone's hash in `upstream.lock` (§32.5) uses the same records and domain record over that clone's
+ `git ls-files` paths.
```

### PRP-029 plan change

```diff
-     PerClaim{ claim: ClaimDigest, alpha: TestAlpha, use: UseRiskContract } } // one explicitly justified per-use risk
+     PerClaim{ claim: ClaimDigest, alpha: TestAlpha, use_contract: UseRiskContract } }
+ // PerClaim: one explicitly justified per-use risk
```

### PRP-034 plan change

```diff
- (R∅ for this slot)
+ (R∅ for this slot, chosen by a statistic predeclared on the discovery-side temperatures only and sealed before any held-out access; beads PRP)
```

### PRP-044 plan change

```diff
-        chosen by the registered decision policy. `CriterionNotMet` may justify `Stop` while the conclusion stays
-        `Inconclusive`, so the knowledge base keeps the uncertainty and the re-entry options.
+        chosen by the registered decision policy; until a kill has a registered policy, its §51.1 fallback is that
+        policy: a fired kill records the fallback's action (`Stop`, or `Shelve` where the fallback keeps the design
+        with re-entry criteria, §54.9) and a kill that does not fire records `Continue` (beads PRP). `CriterionNotMet`
+        may justify `Stop` while the conclusion stays `Inconclusive`, so the knowledge base keeps the uncertainty
+        and the re-entry options.
```

### PRP-046 plan change

```diff
- (`tests/` plus the `CONTRACT.md` conformance list). Shared drivers,
+ (`tests/` plus the `CONTRACT.md` conformance list: one entry per gate arm or rule, naming its id,
+   its planted defect where it has one, and its test names, written by the bead that runs that arm; beads PRP).
+   Shared drivers,
```

### PRP-048 plan change

```diff
-   | `EmpiricalValidation` | Agreement with measured data | §10.5 and §25 designs | Planted arms of those designs |
- 
-   A stochastic gate registers
+   | `EmpiricalValidation` | Agreement with measured data | §10.5 and §25 designs | Planted arms of those designs |
+ 
+   BD-505 declares each register gate's kind from its pass rule in this table; a gate registered later declares its
+   kind in the PR that registers it, and a gate's own bead reads that declaration and never re-declares it (beads PRP).
+ 
+   A stochastic gate registers
```

### PRP-049 plan change

```diff
-     evidence: Vec<ContentHash>, signed_by: [CuratorId; 2] }
+     evidence: Vec<ContentHash>, rationale: String, signed_by: [CuratorId; 2] }  // §47.3: blank rationale refused
```

### PRP-007 FW-01 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14154 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 1 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: Decomposition table and clause coverage quote cc_f5 M2's copied row-1 cells (core G-RUNG-05 with PD-169, re-run owned by WP-15, census jointly with row 36) and map the new FD-19 and row-36 clauses (items 10-11)
+beads PRP: PRP-007
```

### PRP-007 FW-02 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14155 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 2 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: Decomposition table and clause coverage items 4-5 quote cc_f5 M2's copied row-2 cells (network-cell W2 after row 36's builder) and cod_v2b #33's complete joint G-RUNG-05
+beads PRP: PRP-007
```

### PRP-007 FW-03 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14156 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 3 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 7 children
+beads PRP: PRP-007
```

### PRP-007 FW-04 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14157 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 4 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: Decomposition table and clause coverage quote cc_f5 M2's copied row-4 cells; item 2 maps the ordinal hydrolysis and row-4 refusal clauses, new item 7 the cohort and signature seal
+beads PRP: PRP-007
```

### PRP-007 FW-05 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14158 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 5 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 5 children
+beads PRP: PRP-007
```

### PRP-007 FW-06 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14159 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 6 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 10 children
+beads PRP: PRP-007
```

### PRP-007 FW-07 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14160 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 7 (Phase M3–M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 10 children
+beads PRP: PRP-007
```

### PRP-007 FW-08 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14161 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 8 (Phase M3–M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: Decomposition follows the plan cells cc_f5 copied (cod_v2 M2): table Delivers for .05, .06, .08, clause coverage items 6-8 for the new Work and Closes-on clauses, item 3's quote, and body items' unfunded disposition NoClaim/Unavailable in place of NotApplicable
+beads PRP: PRP-007
```

### PRP-007 FW-09 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14162 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 9 (Phase M3, before acquisition or archive access) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 6 children
+beads PRP: PRP-007
```

### PRP-007 FW-10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14163 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 10 (Phase M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: recheck after cod_f3: Decomposition sources add §52.1–§52.2 and row 49; FW-49.06's M4 bundle cited in FW-10.10 (no edge); body items add G-RUNG-40's M4 interim read and the §54.0 rule 5 M4 no-data inventory (FW-10.10)
+beads PRP: PRP-007
```

### PRP-007 FW-11 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14164 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 11 (Phase M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: Decomposition names FW-10.10 as the writer of the unified M4 exit record (amended §56.6 row 10, D1P-039)
+beads PRP: PRP-007
```

### PRP-007 FW-12 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14165 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 12 (Phase M5 (J-A-05 DUR1 measured at M3; KILL-DUR-02 by M4 exit under 24-month cap)) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: Decomposition table (FW-12.03/.04/.08 Delivers) and coverage items 1 and 6 quoted the pre-M2 cells; now cc_f5 M2's row-12 cells; item 7 adds amended §54.10's rule 7 conclusion and action and the branch-manifest listing
+beads PRP: PRP-007
```

### PRP-007 FW-13 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14166 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 13 (Phase M6) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 7 children
+beads PRP: PRP-007
```

### PRP-007 FW-14 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14167 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 14 (Phase M5–M6, then beyond the plan) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -6 +6,2 @@
 R5 cc_p9: recheck after cod_f3 (H2): coverage item 9 still kept a KILL-DUR-02-fired pair closed ([U]); now it opens on its attempt with the DUR3 mapping and use barred (§9.8 fallback; FW-14.01, FW-14.04); body item names FW-14.04
+beads PRP: PRP-007
```

### PRP-007 FW-15 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14168 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 15 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 6 children
+beads PRP: PRP-007
```

### PRP-007 FW-16 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14169 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 16 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R5 cc_p9: the FW-16.04 table row and coverage items 9-10 quoted the pre-M2 cells ("the cells above are the pre-amendment text"); now cc_f5 M2's row-16 cells
+beads PRP: PRP-007
```

### PRP-007 FW-17 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14170 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 17 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 6 children
+beads PRP: PRP-007
```

### PRP-007 FW-18 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14171 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 18 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R4 cc_p7: Decomposition prose and body items carry PD-625 (FW-18.05, .06) and the sealed measured-card closure tolerance (FW-18.03) from amended §50.2 G-DUR-50 (D1P-053); cells unchanged
+beads PRP: PRP-007
```

### PRP-007 FW-19 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14172 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 19 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R5 cc_p9: clause coverage items 2, 5, 8, 9 quoted the pre-D1P-054 cells that cc_f5 had replaced; now the current cells, and items 14-15 (the 'amended cell' duplicates) folded into them; body items quote the working-tree §54.5 lanes row (cod_f3 L2) and add FW-19.08's kinematics refusal; table Delivers drops '(amended cell)'
+beads PRP: PRP-007
```

### PRP-007 FW-20 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14173 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 20 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 D1P fix cc_f5: cod_v2 M8 (KILL-RUNG-41 deadline record exempt from the opening rule)
+beads PRP: PRP-007
```

### PRP-007 FW-21 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14174 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 21 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R3 cc_p4: Decomposition table lists FW-21.11's added BD-128 edge
+beads PRP: PRP-007
```

### PRP-007 FW-22 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14175 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 22 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 6 children
+beads PRP: PRP-007
```

### PRP-007 FW-23 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14176 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 23 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 5 children
+beads PRP: PRP-007
```

### PRP-007 FW-24 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14177 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 24 (Phase M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: clause coverage and table now read the cells cc_f5's M2 copied in (the "amended cells ... the cells above predate them" bullet folded into the Opens-on and Closes-on items); the transfer-arm item names the M4 interim record FW-10.10 reads directly and the §54.10 cap-state record
+beads PRP: PRP-007
```

### PRP-007 FW-25 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14178 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 25 (Phase M4–M6) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: clause-coverage item 10 no longer says the Closes-on cell predates the amendment (the cell now carries row 25 as amended)
+beads PRP: PRP-007
```

### PRP-007 FW-26 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14179 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 26 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R5 cc_p9: clause coverage's two Opens-on items quoted the pre-D1 cell and called the copied cell pre-amendment (cc_f5 M2); now one item on the current cell, SR3-row check kept as the children's [U] default
+beads PRP: PRP-007
```

### PRP-007 FW-27 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14180 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 27 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: KILL-DUR-60 coverage bullet names FW-10.10 as the M4-exit recorder (§54.9 as amended, D1P-039)
+beads PRP: PRP-007
```

### PRP-007 FW-28 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14181 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 28 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: KILL-RUNG-62 coverage bullet names FW-10.10 as the M4-exit recorder (§54.9 as amended, D1P-039)
+beads PRP: PRP-007
```

### PRP-007 FW-29 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14182 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 29 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: KILL-RUNG-61 coverage bullet names FW-10.10 as the M4-exit recorder (§54.9 as amended, D1P-039)
+beads PRP: PRP-007
```

### PRP-007 FW-30 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14183 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 30 (Phase M3–M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -6 +6,2 @@
 R5 cc_p9: Decomposition rows and clause coverage for FW-30.03 and FW-30.09 still quoted pre-amendment text ('the full-history energy balance'; 'scoped disposition' quoted as if plan text) after the row-30 cells were copied in; now the current Work cell, the two discrimination bullets merged, an over-width line fixed
+beads PRP: PRP-007
```

### PRP-007 FW-31 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14184 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 31 (Phase M4–M5) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: KILL-RUNG-492 coverage bullet adds the cap record's §54.0 rule 7 conclusion and action and its branch-manifest listing (§54.10 as amended)
+beads PRP: PRP-007
```

### PRP-006 FW-19.08 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -52,6 +52,5 @@
   refuses `FCHEM-RUNG-TRANSPORT-KINEMATICS`; with the declared bound (0, error 0) it runs and reproduces the values.
-- Planted defect: a provider that returns a uniform profile at the mean (no solvent-rich substrate side, no dry
+- PD-634 (§50.2, beads PRP): a provider that returns a uniform profile at the mean (no solvent-rich substrate side, no dry
   skin, a flat cure profile) fails the Bi_m = 10 substrate (0.783) and surface (0.114) values and the cure profile
-  (0.933 surface, 0.156 substrate); the honest profiled model passes (CGR-06; §56.0 rule 4) [U: the plan names no
-  planted defect for the M3 arm; default: this fixture, listed as a question].
+  (0.933 surface, 0.156 substrate); the honest profiled model passes (CGR-06; §56.0 rule 4).
 ### Property and metamorphic
@@ -71,3 +70,3 @@
 |---|---|---|
-| GF-76 profiled (M3) | Uniform profile at mean, no substrate side or skin [U] | `UniformTSpatialSpecies` to 10⁻³ |
+| GF-76 profiled (M3) | PD-634: uniform profile at mean, no substrate side or skin | `UniformTSpatialSpecies` to 10⁻³ |
 | Species admission (M2 rerun) | Species reduction on thermal Bi alone (fails by 0.448) | Per-balance admission |
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] GF-76's fixture contract publishes the fixed-domain swelling-strain bound and its error (0, 0, by the fixed-thickness definition); a run with neither the kinematic form nor the bound refuses FCHEM-RUNG-TRANSPORT-KINEMATICS; the known-answer values are unchanged and FW-19.06's moving-domain e2e stays (§20A.5)
+- [ ] Supersedes item 4’s unnumbered fixture: PD-634, a uniform-mean provider without a solvent-rich substrate side, dry skin or cure gradient, fails the Bi_m = 10 substrate and surface values and the cure profile. The honest profiled model passes (§50.2, CGR-06).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: cc_f5's cod_v2b #35 edit reached step 1, a unit test and item 5 but not the failure table, Done when or refs; a FCHEM-RUNG-TRANSPORT-KINEMATICS row, a Done-when clause and §16.4/§20A.5 refs added; two over-width gate-table rows shortened
+beads PRP: PRP-006
```

### PRP-007 FW-32 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14185 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 32 (Phase M3–M5) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: KILL-DUR-493 coverage bullet adds the cap record's §54.0 rule 7 conclusion and action and its branch-manifest listing (§54.10 as amended)
+beads PRP: PRP-007
```

### PRP-008 FW-33.06 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -52,7 +52,5 @@
   its outcome is rejected.
-- Arm liveness [U: PD-630 (§50.2; beads D1) covers only the marginal-fit selector and the non-conserving or
-  dimensionally inconsistent amendment, so the plan still names no planted defect for the margin or false-discovery
-  arms; default: these fixtures, proposed for PD ids]: a planted always-accept workbench on the in-bank worlds exceeds
-  the sealed false-discovery bound and fails the arm, while a workbench that accepts nothing stays within it; a
-  planted amendment that restates the catch-all does not beat it by the sealed margin (both directions live; CGR-06).
+- Arm liveness (§50.2, beads PRP): PD-635, the always-accept workbench on the in-bank worlds, exceeds the sealed
+  false-discovery bound and fails that arm. The accept-nothing control stays within the bound. PD-636, a planted
+  amendment that restates the catch-all, fails to clear the sealed margin (CGR-06).
 ### End-to-end and logging
@@ -82,3 +80,3 @@
 ## Plan references
-§2 (BET-494); §27.4; §28A.1 (A05 workbench); §47.7; §50.2 (G-GYM-494, PD-630; beads D1); §54.0 rule 7; §56.6 row
+§2 (BET-494); §27.4; §28A.1 (A05 workbench); §47.7; §50.2 (G-GYM-494, PD-630, PD-635, PD-636); §54.0 rule 7; §56.6 row
 33. Beads: FW-33.04, FW-33.05, FW-21.11.
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] PD-630's planted non-conserving and dimensionally inconsistent proposals rejected in the synthetic arm with the obligation named; the margin and false-discovery arm-liveness fixtures stay [U], since PD-630 does not cover them (§50.2 G-GYM-494, amended; beads D1)
+- [ ] Supersedes the unnumbered margin and false-discovery fixtures in items 4–5. PD-635 exceeds the sealed false-discovery bound, PD-636 fails to clear the sealed margin, and the unnumbered accept-nothing control stays within the false-discovery bound. PD-630 still covers the selector and invalid amendments (§50.2, CGR-06).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads D1 fixes: cod_f2 finding 38
+beads PRP: PRP-008
```

### PRP-007 FW-33 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14186 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 33 (Phase M4–M5) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R5 cc_p9: clause coverage item 8 adds the 24-month-cap record by FW-10.10 (§54.10 as amended now names KILL-GYM-494)
+beads PRP: PRP-007
```

### PRP-016 FW-44.08 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -10,3 +10,4 @@
 recomputes exactly its dependents; a T-QUARANTINE member exports only its hash; PD-633 (replay tolerating missing
-dependency, stale calibration retained, or T-QUARANTINE bytes exported) fails (beads D1)". Evidence: "Capsule
+dependency, stale calibration retained, a requalification that touches an independent branch, or T-QUARANTINE
+bytes exported) fails (beads D1; beads PRP)". Evidence: "Capsule
 battery". Failure consequence: "Capsules stay unexported".
@@ -27,7 +28,6 @@
 6. Planted defects, both directions live (§56.0 rule 4; CGR-06), none `#[ignore]`d (PD-57; **PD-633**, §50.2
-   G-GYM-103, beads D1 / D1P-063): a replay that silently fetches a missing member from the store (missing dependency
+   G-GYM-103, beads D1 / D1P-063 and PRP-016): a replay that silently fetches a missing member from the store (missing dependency
    tolerated); a requalifier that leaves one dependent qualified on the old calibration (stale calibration retained);
-   an exporter that embeds the quarantined bytes. A requalifier that touches the independent branch is planted beside
-   them for arm (c)'s independent branch [U: no PD id; PD-633 does not name it]. Each must fail its arm; the honest
-   code passes.
+   a requalifier that touches the independent branch in arm (c); and an exporter that embeds the quarantined bytes.
+   Each must fail its arm. The honest code passes.
 7. Record with §54.0 rule 7's three fields under `docs/delivery/` [U: name]. On failure, capsules stay unexported.
--- acceptance before
+++ acceptance after
@@ -3 +3,2 @@
 - [ ] A planted requalifier that touches the independent branch fails arm (c) beside PD-633's three cases (G-GYM-103 'exactly its dependents'; no PD id, PD-633 does not name it); a failing run prints "PD-633 not detected" with the case
+- [ ] Supersedes the unnumbered plant in item 3. PD-633 includes the requalifier that touches the independent branch in arm (c), alongside silent fetch, stale dependent qualification and embedded quarantine bytes. All four forms fail, and a failing run prints the planted case (§29.7, §50.2).
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R4 cc_p7: Purpose quotes G-GYM-103's amended §50.2 criterion verbatim (PD-633, D1P-063); step 6 maps each planted case to PD-633's wording and keeps the independent-branch case outside it, unnumbered; failing run names PD-633; one acceptance item
+beads PRP: PRP-016
```

### PRP-007 FW-34 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14187 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 34 (Phase M4–M5) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p9: clause coverage item 7 adds the 24-month-cap record by FW-10.10 (§54.10 as amended now names KILL-RUNG-495)
+beads PRP: PRP-007
```

### PRP-007 FW-35 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14188 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 35 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: coverage names FW-10.10 for KILL-DUR-61's month-24 entry and adds amended arm (c)'s pre-fit clause and PD-629 (D1P-039, D1P-060); cells left as written
+beads PRP: PRP-007
```

### PRP-007 FW-36 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14189 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 36 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: coverage item 6 names FW-10.10 (D1P-039), item 11 the amended §18.5 ratio rule (D1P-064), new item 12 the amended row 1 and row 2 clauses that name row 36 (D1P-038); cells left as written
+beads PRP: PRP-007
```

### PRP-007 FW-37 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14191 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 38 (Phase M4+) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 11 children
+beads PRP: PRP-007
```

### PRP-007 FW-38 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14192 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 39 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: coverage item 6 still quoted the pre-D1 Opens-on ("The `diffusion_cell` row (BD-152)"); item 11's amended text folded into it and item 12 renumbered 11; table and cells unchanged
+beads PRP: PRP-007
```

### PRP-007 FW-39 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14193 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 40 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 8 children
+beads PRP: PRP-007
```

### PRP-007 FW-40 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14194 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 41 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 7 children
+beads PRP: PRP-007
```

### PRP-007 FW-41 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14195 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 42 (Phase M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 7 children
+beads PRP: PRP-007
```

### PRP-007 FW-42 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14196 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 43 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R3 cc_p4: Decomposition table names the edges lane 6 added
+beads PRP: PRP-007
```

### PRP-007 FW-43 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14197 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 44 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R3 cc_p4: Decomposition table names the edges lane 6 added
+beads PRP: PRP-007
```

### PRP-007 FW-44 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14198 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 45 (Phase M3) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R3 cc_p4: Decomposition table names the edges lane 6 added
+beads PRP: PRP-007
```

### PRP-007 FW-45 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14199 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 46 (Phase M3–M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 11 children
+beads PRP: PRP-007
```

### PRP-007 FW-46 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14200 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 47 (Phase M3–M4) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 13 children
+beads PRP: PRP-007
```

### PRP-007 FW-47 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14196 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 37 (Phase At SRM-QM entry) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 5 children
+beads PRP: PRP-007
```

### PRP-047 BD-152.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -13,3 +13,3 @@
   `SqrtTimeSlope` (Fickian assumption declared); refuses "Non-Fickian traces: the D fit is refused, the trace kept;
-  partition from δ without a declared model".
+  partition from δ without a declared model (`FCHEM-PROT-PARTITION-UNMEASURED`; beads PRP)".
 - Solubility / Hansen: "PROT-HSP-01 swelling in a declared solvent panel; PROT-SOL-01 sol fraction by extraction ·
@@ -46,3 +46,3 @@
 - A `PROT-SORP-02` point still changing mass faster than its declared criterion refuses `FCHEM-PROT-NOT-EQUILIBRATED`.
-- Partition from δ without a declared model is refused.
+- Partition from δ without a declared model refuses `FCHEM-PROT-PARTITION-UNMEASURED` (§23.3, §29.6).
 ### Property and metamorphic
--- acceptance before
+++ acceptance after
@@ -3 +3,2 @@
 - [ ] JSON-lines lines (`bead` = `"BD-152.07"`) per card; close reason specific to BD-152.07
+- [ ] Supersedes the untyped δ-partition refusal. Assert `FCHEM-PROT-PARTITION-UNMEASURED` for a request to derive partition from δ without a declared model. Preserve the non-Fickian trace and the separate equilibration refusal (§23.3, §29.6).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: aligned Done when to include FCHEM-PROT-NOT-EQUILIBRATED (already in Step 3, Unit tests, Failure modes and acceptance item 2; wording only)
+beads PRP: PRP-047
```

### PRP-007 FW-48 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14207 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 48 (Phase After OPEN-OWN-02 admits campaigns) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p9: the Decomposition table names FW-48.05's new edge to BD-608 (capability records); cells unchanged
+beads PRP: PRP-007
```

### PRP-051 FW-37.01 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -18,3 +18,3 @@
 free-energy method, or a biased trajectory's clock reused without its declared time-recovery assumption refuses
-`FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`. A rate is reused only at an equal `KineticDynamicsSpec` and INV-RUNG-63's
+`FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`. A rate is reused only at an equal `KineticDynamicsSpec` (unequal specs refuse the same code) and INV-RUNG-63's
 mandatory axes (R6X review, S15)." A module run "emits one of two things: an `ActivationFreeEnergyClaim` for §18.1's
@@ -42,5 +42,3 @@
 5. Reuse: a stored rate is reused only at an equal `KineticDynamicsSpec` and equal INV-RUNG-63 axes; a different axis
-   refuses `FCHEM-RUNG-BARRIER-STATE-MISMATCH`. A different `KineticDynamicsSpec` also refuses [U: INV-RUNG-470 names
-   no code for a spec mismatch on reuse; default: `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`, since the stored rate has no
-   declared dynamics for the requested spec].
+   refuses `FCHEM-RUNG-BARRIER-STATE-MISMATCH`. A different `KineticDynamicsSpec` refuses `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED` (INV-RUNG-470, §29.6).
 6. Outputs are `Estimated`; no service life or long-horizon property is a valid output type.
@@ -73,3 +71,3 @@
 | Reuse at a different mandatory axis | `FCHEM-RUNG-BARRIER-STATE-MISMATCH` |
-| Reuse at a different `KineticDynamicsSpec` | Refused [U: default `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`] |
+| Reuse at a different `KineticDynamicsSpec` | `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED` (INV-RUNG-470, §29.6) |
 
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Reuse at a different KineticDynamicsSpec refuses ([U] default FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED); unit test passes
+- [ ] Supersedes item 4's unverified code. An unequal KineticDynamicsSpec on rate reuse refuses `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED` in the unit test (INV-RUNG-470, §29.6). Axis mismatch still uses `FCHEM-RUNG-BARRIER-STATE-MISMATCH` (INV-RUNG-63).
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p4: reuse at a different KineticDynamicsSpec now refuses ([U] code default, INV-RUNG-470), with a unit test and failure row; one acceptance item appended
+beads PRP: PRP-051
```

### PRP-007 FW-49 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -2,3 +2,3 @@
 
-Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row at line 14208 ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
+Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, row 49 (Phase Every phase) ("Beyond M2: the work the next bead rounds mint"). It exists now at the owner's request, so the bead set covers the whole plan. It is blocked by the M2 exit (BD-180) and by the beads its opening condition names, and nothing in it may start before that condition holds (§56.6). Plan BD ids for this work are still minted at the exit record that opens it (§56.0, §56.6).
 
--- notes before
+++ notes after
@@ -1 +1,2 @@
 decomposed (round D1f): 6 children
+beads PRP: PRP-007
```

### PRP-040 FW-26.01 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -83,3 +83,3 @@
   `g-clm-90/precedent-cell` [U: name], `crate` null, `git_rev`, `inputs` (the entry's BLAKE3 digest), `outcome`
-  (`Evaluated` or `Unavailable`), `refusal` null, `colour` null, `grants` [], `policy` [U], `budget`, `elapsed_ms`;
+  (`Evaluated` or `Unavailable`), `refusal` null, `colour` null, `grants` [], `policy` = `null` for this event without an admission decision (§56.0), `budget`, `elapsed_ms`;
   plus `system`, `capability`, `proposed_value` and `disposition` (FACT or `[U]`).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: Inputs add row 26's amended Opens-on engine clause (D1P-058) as a first check; SR3-row check kept as [U] fail-closed default
+beads PRP: PRP-040
```

### PRP-040 FW-26.02 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -61,3 +61,3 @@
   `g-clm-90/workflow-freeze` [U: name], `crate` null, `git_rev`, `inputs` (the spec digest and the `w7-reference.toml`
-  digest), `outcome`, `refusal` null, `colour` null, `grants` [], `policy` [U], `budget`, `elapsed_ms`; plus `alkane`,
+  digest), `outcome`, `refusal` null, `colour` null, `grants` [], `policy` = `null` for this event without an admission decision (§56.0), `budget`, `elapsed_ms`; plus `alkane`,
   `states`, `force_field`, `bands`.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: Inputs add row 26's amended Opens-on engine clause (D1P-058) as a first check; SR3-row check kept as [U] fail-closed default
+beads PRP: PRP-040
```

### PRP-040 FW-26.03 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -57,3 +57,3 @@
   `g-clm-90/oracle-run` [U: name], `crate` null, `git_rev`, `inputs` (spec digest, oracle environment digest),
-  `outcome`, `refusal` null, `colour` null (external computed value), `grants` [], `policy` [U], `budget`,
+  `outcome`, `refusal` null, `colour` null (external computed value), `grants` [], `policy` = `null` for this event without an admission decision (§56.0), `budget`,
   `elapsed_ms`; plus `observable`, `state`, `value`, `uncertainty`, `decision`, `provenance_export_digest`.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: Inputs add row 26's amended Opens-on engine clause (D1P-058) as a first check; SR3-row check kept as [U] fail-closed default
+beads PRP: PRP-040
```

### PRP-040 FW-26.05 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -76,3 +76,3 @@
   names `labelling`, `planted-precedent-no`, `planted-unbacked-row`], `crate` null, `git_rev`, `inputs` (FW-26.01
-  entries, both export digests), `outcome`, `refusal` null, `colour` null, `grants` [], `policy` [U], `budget`,
+  entries, both export digests), `outcome`, `refusal` null, `colour` null, `grants` [], `policy` = `null` for this event without an admission decision (§56.0), `budget`,
   `elapsed_ms`; plus `row`, `label`, `precedent_entries`, `fchem_test`, `disposition`.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: Inputs add row 26's amended Opens-on engine clause (D1P-058) as a first check; SR3-row check kept as [U] fail-closed default
+beads PRP: PRP-040
```

### PRP-040 FW-29.03 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -40,3 +40,3 @@
 - One JSON line on filing: `ts`, `run`, `bead` `FW-29.03`, `journey` null, `stage` `ua-62/filed` [U: name], `crate`
-  null, `git_rev`, `inputs` (ask text digest), `outcome`, `refusal` null, `colour` null, `grants` [], `policy` [U],
+  null, `git_rev`, `inputs` (ask text digest), `outcome`, `refusal` null, `colour` null, `grants` [], `policy` = `null` for this event without an admission decision (§56.0),
   `budget`, `elapsed_ms`; plus `ua`, `priority`, `needed_by`, `filing_date`, `fallback`.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p9: failure row's SCALAR-REDUCTION-UNADMITTED is BD-400's refusal, now pointed to FW-29.04's test (this ask child has no code)
+beads PRP: PRP-040
```

### PRP-040 BD-608.03 tracker edit

Handoff: ROUND_8_cc_p11.

```diff
--- description before
+++ description after
@@ -48,3 +48,4 @@
 
-- JSON-lines per path (`bead` `BD-608.03`, `stage` `policy` [U], `crate` `fchem-cli`, `outcome`, `refusal`, `policy`,
+- JSON-lines per path (`bead` `BD-608.03`, `stage` `policy` [U], `crate` `fchem-cli`, `outcome`, `refusal`, `policy`
+  (admission policy fingerprint in force or `null` when the event records no admission decision, §56.0),
   plus the path). A failing case prints the three responses side by side.
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p3: e2e field set
+beads PRP: PRP-040
```

### PRP-014 FW-33.08 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -29,5 +29,4 @@
   `Model-revision workbench (§28A.1, A05; X03)` row; beads D1 / D1P-061), whose recorder is "The M4–M5 bead from
-  §56.6", this family. That row's kill cell reads "KILL-GYM-494 (tranche end)" [U: default: decided at §51.1's
-  "Month 30 (M5 exit)", as §28A.1 also gives it ("Kill: KILL-GYM-494 at the M5 exit"); an A05 tranche that ends
-  earlier without its acceptance-gate record is KILL-PORT-40's case, not this kill's].
+  §56.6", this family. The row dates KILL-GYM-494 at month 30 (§54.9, §51.1 and §28A.1). A tranche ending without its gate
+record still uses KILL-PORT-40 (§51.1)..
 
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Under OPEN-OWN-08's 24-month cap (§54.10 as amended, which names KILL-GYM-494): the cap-state record (KILL-GYM-494 UNMEASURED-KILLED, status Unavailable, its §54.0 rule 7 conclusion and action, OPEN-DUR-80's governing default beside it, BET-494 untested, the §54.9 module row with re-open trigger) is handed to FW-10.10 for the M4 exit record and listed in its branch manifest (§56.7 item 5); the consequence ships unchanged; a cap fixture passes and a planted record missing its conclusion or action fails the validator
+- [ ] Supersedes item 4’s old quotation of §54.9. KILL-GYM-494 is dated month 30 (M5 exit). An earlier tranche end without its gate record remains governed by KILL-PORT-40.
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: amended §54.10 now names KILL-GYM-494; Inputs quote it with FW-10.10 as writer and a [U] for the opened-at-M4 case, new cap step 6, cap fixture and missing-conclusion plant, Done when and refs follow; one acceptance item
+beads PRP: PRP-014
```

### PRP-032 FW-37.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -40,3 +40,4 @@
    rates only; module shelved with its harness.
-4. Under a 24-month cap (or the default above) the kill falls due at the M4 exit: decide it before the M4 exit record
+4. Under a 24-month cap the kill falls due at the M4 exit (§54.6). For the unanswered ruling retain the documented
+   [U] default above. Decide the kill before the M4 exit record
    is written. G-WEDGE-04 row 5 checks the module table at the M4 exit "for every module whose kill is due there"
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Under a 24-month cap, or while no ruling sets 36 months ([U] default; OPEN-OWN-08's own default is "No DUR4 claim within the plan"), KILL-RUNG-151 is decided by the M4 exit with its §54.0 rule 7 conclusion and action, for FW-10.10 to cite; validator rejects a later-dated or incomplete planted record (supersedes item 1's open date for that case)
+- [ ] Under OPEN-OWN-08's 24-month cap, KILL-RUNG-151 appears in §54.6’s M4 kill list because M4 is the last exit. Keep the earlier due date if already decided, and give FW-10.10 the decision and disposition at the cut.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p9: Inputs' "OPEN-OWN-08 default 36 months" replaced by the plan's default (§53.1, no horizon) with an M4-exit [U] date default; new step 4, test, failure row and Done-when sentence carry the cap date, G-WEDGE-04 row 5, FW-10.10 and §54.10's conclusion-and-action form; one acceptance item
+beads PRP: PRP-032
```

### PRP-032 FW-10.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -64,3 +64,3 @@
    KILL-RUNG-08; KILL-DUR-02 if OPEN-OWN-08 capped at 24 months; the ADR-063 module kills (KILL-RUNG-60…62,
-   KILL-DUR-60, -61, KILL-RUNG-150, KILL-GYM-150…152, and KILL-RUNG-151 where its date falls at this exit, FW-37.10)
+   KILL-DUR-60, -61, KILL-RUNG-150, KILL-GYM-150…152, and KILL-RUNG-151 when OPEN-OWN-08 makes this the last exit, §54.6; FW-37.10)
    with each module's state in §54.9's module table (§37.5 row 5: "every ADR-063 research module whose kill is due at
--- acceptance before
+++ acceptance after
@@ -7 +7,2 @@
 - [ ] Supersedes item 2's run-on text ("byte-identical The delayed-transfer"): the five planted defects fail and the honest control passes (CGR-06); regeneration is byte-identical; the G-RUNG-40 M4 hand-off control passes with FW-24.13 open; and while the F3 or RISK-07 no-data branch governs (BD-123, BD-124), the record carries the M4 candidate's affected-output inventory (journey receipts, passports, CLI and API artefacts, alerts, gate records and logs), each bound to the branch record with the Estimated ceiling stated; a planted affected output omitting the ceiling fails the M4 exit, Verified exact arithmetic is not flagged, and FW-49.05's M4 review cites this inventory (§54.0 rule 5)
+- [ ] Clarifies item 6: §54.6 explicitly includes KILL-RUNG-151 when OPEN-OWN-08 makes M4 the last exit. Use FW-37.10's available record and keep any earlier measured decision.
--- notes before
+++ notes after
@@ -9 +9,2 @@
 R5 cc_p9: recheck after cod_f3 (M4, H5): step 6's broken code spans repaired; the M4 no-data inventory carries §54.0 rule 5's paragraph verbatim with the BD-123/BD-124 branch records (Inputs), a unit test, a failure row, logging, Done when and one acceptance item (also superseding item 2's run-on); two over-width failure rows shortened; later-epic Inputs cite FW-49.06's M4 bundle (§56.6 row 49, no edge)
+beads PRP: PRP-032
```

### PRP-052 FW-10.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -33,3 +33,3 @@
   (KILL-GYM-494), FW-34 (KILL-RUNG-495) and FW-24 (KILL-RUNG-40's transfer arm), also on the §54.10 list under the cap
-  when their work never opens; FW-35 (KILL-DUR-61); FW-36 (KILL-RUNG-150); FW-37 (KILL-RUNG-151, from FW-37.10 step 4,
+  when not decided on a completed measured arm by M4; FW-35 (KILL-DUR-61); FW-36 (KILL-RUNG-150); FW-37 (KILL-RUNG-151, from FW-37.10 step 4,
   when its date, "month 36 at the latest, or the last exit OPEN-OWN-08 sets" (§51.1), falls at the M4 exit: under a
@@ -46,5 +46,4 @@
   FW-33.09); FW-34.09 step 5 (KILL-RUNG-495, cited by FW-34.10); FW-24.10 step 7 (KILL-RUNG-40's transfer arm when
-  unscored at the capped M4 exit; a scored arm keeps its measured disposition). A row that never opens hands nothing,
-  so this record writes that kill's entry itself from the manifest, in the same form (§54.10: the kill "is recorded at
-  the M4 exit"); a measured outcome a producer hands is kept (R4 Q16's default).
+  unscored at the capped M4 exit; a scored arm keeps its measured disposition). If a row never opened or opened with its arm incomplete, write the cap entry from the manifest when a producer's
+  receipt is missing. A completed measured outcome keeps its disposition (§54.10).
 - Reached through BD-180's ancestry: **BD-123** (the month-3 branch record, D-003; OPEN-OWN-06) and **BD-124** (the
@@ -80,11 +79,12 @@
    a 24-month cap, §54.10: "The plan ends at G-WEDGE-04; no 36-month DUR4 (a shorter fully ascertained H may qualify
-   and is assembled in the M4 exit record, §9.6); M5 and M6 are removed, and every M5/M6 kill whose forward row does
-   not open (among them `KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`, `KILL-GYM-494`, `KILL-RUNG-495` and
+   and is assembled in the M4 exit record, §9.6); M5 and M6 are removed, and every M5/M6 kill not decided on a
+   completed measured arm by the M4 exit, whether its forward row never opened or opened with that arm incomplete
+   (among them `KILL-DUR-02`, `KILL-RUNG-492`, `KILL-DUR-493`, `KILL-GYM-494`, `KILL-RUNG-495` and
    KILL-RUNG-40's transfer arm; the branch manifest, §56.7, lists each applicable one) is recorded at the M4 exit as
    `UNMEASURED-KILLED` with status `Unavailable` and its §54.0 rule 7 conclusion and action, with `OPEN-DUR-80`'s
-   governing default recorded beside them" (beads D1, cc_f5). The record takes the applicable kill list from the
+   governing default recorded beside them (beads D1); an arm measured to completion before the M4 exit keeps its
+   measured disposition, never `MEASURED-MISS` without a measured miss (beads PRP)". The record takes the list from the
    branch manifest, never from the three examples alone; a kill already decided by a measured record keeps that
    record. Each entry cites the producer's cap-state record where one was handed (Inputs: FW-12.03, FW-24.10,
-   FW-31.06, FW-32.10, FW-33.08, FW-34.09), and is written here from the manifest where the producer's row never
-   opened.
+   FW-31.06, FW-32.10, FW-33.08, FW-34.09), and is written here from the manifest where the producer has no completed arm or cap receipt.
 5. May claim at exit, verbatim: "DUR2 exposure-bounded comparisons against controls. MVC-2 coupon results at their
--- acceptance before
+++ acceptance after
@@ -8 +8,2 @@
 - [ ] Clarifies item 6: §54.6 explicitly includes KILL-RUNG-151 when OPEN-OWN-08 makes M4 the last exit. Use FW-37.10's available record and keep any earlier measured decision.
+- [ ] Supersedes items 5–6 on the cap’s reach. At the M4 exit record every manifest-listed M5/M6 kill not decided on a completed measured arm, whether its forward row never opened or opened with that arm incomplete. Use UNMEASURED-KILLED/Unavailable, the §54.0 rule 7 fields and the OPEN-DUR-80 default. Keep completed measured dispositions, including MEASURED-MISS only on a measured miss (§54.10).
--- notes before
+++ notes after
@@ -10 +10,2 @@
 beads PRP: PRP-032
+beads PRP: PRP-052
```

### PRP-052 FW-24.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: step 6's M4 interim record is bound to the M4 exit candidate and read directly by FW-10.10 while this child stays open (D1P-058; FW-10.10's reader); step 7 quotes amended §54.10 verbatim and hands the cap-state record to FW-10.10 (§56.7 item 5); interim, cap, access-log and no-runner property tests (four failure rows had none), log field, failure rows, Done when, evidence and refs; one acceptance item
+beads PRP: PRP-052
```

### PRP-052 FW-31.06 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R5 cc_p9: §54.10 quote refreshed to the amended cap row (KILL-GYM-494, KILL-RUNG-495, KILL-RUNG-40's transfer arm, branch manifest); step 5 and the cap unit test add the branch-manifest listing and a missing-conclusion plant; one acceptance item
+beads PRP: PRP-052
```

### PRP-052 FW-32.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: §54.10 quote refreshed to the amended cap row (KILL-GYM-494, KILL-RUNG-495, KILL-RUNG-40's transfer arm, branch manifest); step 5 and the cap unit test add the branch-manifest listing and a missing-conclusion plant; one acceptance item
+beads PRP: PRP-052
```

### PRP-052 FW-33.08 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -6 +6,2 @@
 beads PRP: PRP-014
+beads PRP: PRP-052
```

### PRP-052 FW-34.09 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p9: amended §54.10 now names KILL-RUNG-495; Inputs quote it with FW-10.10 as writer and a [U] for the opened-at-M4 case, new cap step 5, cap fixture and missing-conclusion plant, Done when and refs follow; one acceptance item
+beads PRP: PRP-052
```

### PRP-015 FW-35.06 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- title before
+++ title after
@@ -1 +1 @@
-FW-35.06 Decide KILL-DUR-61 at the M4 exit and record the surface module's §54.9 state
+FW-35.06 Record the M3 surface-module evidence for the M4 KILL-DUR-61 decision
--- description before
+++ description after
@@ -1,7 +1,5 @@
-# FW-35.06 Decide KILL-DUR-61 at the M4 exit and record the surface module's §54.9 state
+# FW-35.06 Record the M3 surface-module evidence for the M4 KILL-DUR-61 decision
 
 ## Parent and clause delivered
-Parent: **FW-35** Surface-transition cards calibrated on measured series (WP-17, WP-33; M3). Delivers the Closes-on
-item "KILL-DUR-61 at the M4 exit" and the module's row in §54.9's ADR-063 module table, which G-WEDGE-04 row 5
-checks.
+Parent: **FW-35** Surface-transition cards calibrated on measured series (WP-17, WP-33; M3). Delivers the M3 surface module evidence required by §54.9. FW-10.10 decides KILL-DUR-61 at month 24.
 
@@ -24,3 +22,3 @@
 ## Inputs
-- **Opening precondition (check first):** the M4 exit review is in progress (month 24); the arm (c) record exists.
+- **Opening precondition (check first):** the M3 arm (c) record exists.
 - **FW-35.03:** the arm (c) record and disposition. **FW-35.01:** whether measured series exist.
@@ -31,22 +29,12 @@
   is built by BD-403 (M2) and this row's cards (M3), so FW-10.10 (row 10's unified M4 exit record writer) records
-  the entry from this child's decision record and module state.
+  the month-24 entry using this child's M3 evidence.
 
 ## Design and steps
-1. Read arm (c)'s disposition. Decide the kill:
-  - arm (c) `CriterionMet` on measured series: the kill does not fire; the module graduates; portfolio action
-    `Continue`;
-  - arm (c) `CriterionNotMet` on measured series: the kill fires, `MEASURED-MISS`; the fallback ships unchanged;
-  - no measured series, or arm (c) `Unavailable` or `OperationallyBlocked`: the kill fires `UNMEASURED-KILLED` with
-    that status; the fallback ships unchanged.
-2. On firing, apply the fallback written before it could fire (§54.0 rule 3): revoke FW-35.04's binding admission so
-  every virtual PROT-AGE-07 run refuses `FCHEM-PROT-NO-PHYSICS`; the surface slot stays measured-only. The design,
-  cards, harness, planted arms and this record stay in the tree; nothing is deleted or renamed.
-3. Write the module state for its §54.9 row: module, home, gate, kill and date, state with status, conclusion,
-  action, re-open trigger [U: trigger; default: a new measured PROT-SURF-60 series with sealed held-out counts] and
-  the table's recorder cell (BD-403); FW-10.10 enters it in BD-175's table.
-4. Hand the decision record and module state to FW-10.10, which records the month-24 entry in BD-175's table and
-  carries it into the unified M4 exit record that G-WEDGE-04 row 5 checks (§56.6 row 10; D1P-039).
+1. Record arm (c)'s measured disposition and digest, whether any measured series exist, the
+   FW-35.04 binding and the module state, re-open trigger, fallback and month-24 kill date.
+2. Publish the M3 hand-off under `docs/delivery/` and provide its digest to FW-10.10, which decides
+   KILL-DUR-61 at month 24 and enters the decision in BD-175's table.
 
 ## Files
-- The KILL-DUR-61 record and the module row under `docs/delivery/` [U: names].
+The M3 module entries and evidence hand-off under `docs/delivery/` [U: names].
 
@@ -54,13 +42,10 @@
 ### Unit
-- A decision table test: `CriterionMet` → not fired; measured `CriterionNotMet` → `MEASURED-MISS`; no series →
-  `UNMEASURED-KILLED`/`Unavailable`; BD-403 arms not passing → `UNMEASURED-KILLED`/`OperationallyBlocked`;
-  `CAP-QUEUED` is never produced.
-- After firing, a virtual PROT-AGE-07 run refuses `FCHEM-PROT-NO-PHYSICS`.
+Validate the M3 record's required fields and upstream receipt bindings.
 ### Property and metamorphic
-- No input path writes `MEASURED-MISS` without a measured `CriterionNotMet` arm record (E036).
+The hand-off fails validation if the evidence digest is missing or mismatched, or if a module is shelved without a
+re-open trigger (§56.7 item 5). FW-10.10 tests the month-24 decision table, measured-miss guard and fallback.
 ### End-to-end and logging
-- One JSON line for the decision (`ts`, `run`, `bead` `FW-35.06`, `journey` null, `stage` `kill-dur-61/decision` [U],
-  `crate` `fchem-durability`, `git_rev`, `inputs` the arm (c) record digest, `outcome`, `refusal` null, `colour` null,
-  `grants` [], `policy`, `budget`, `elapsed_ms`) plus the state, status, conclusion, action and re-open trigger.
-- A failing run prints the arm disposition and the state the decision table produced.
+Publish the M3 hand-off and validate its digest for the M4 assembler. Write one JSON line per module and step with
+the §56.0 fields (fixture stage and null journey). Log the upstream evidence digests, module state, re-open trigger
+and any absent or pending evidence. A failed validation prints the offending field and rule.
 
@@ -69,15 +54,12 @@
 |---|---|
-| `MEASURED-MISS` written without a measured miss | E036 violated; the record is invalid |
-| Fallback not applied after firing | A virtual PROT-AGE-07 run escapes `FCHEM-PROT-NO-PHYSICS`; G-WEDGE-04 row 5 red |
-| Module deleted or renamed | ADR-015 violated |
+| A required field or digest is missing | The M3 hand-off fails validation |
+| Later M4 evidence is pending | Record it for FW-10.10 with its due date |
 
 ## Done when
-At the M4 exit KILL-DUR-61 is decided from arm (c)'s record in exactly one state with its status, conclusion,
-action and re-open trigger, the fallback is applied if it fired, the module state for its §54.9 row is written and
-handed to FW-10.10, which records the month-24 entry in BD-175's table, and the decision-table tests pass through rch
-under RULE 1.1.
+Publish the surface module entry, arm (c), measured-series status and FW-35.04 binding by digest at M3, with the §54.9 re-open trigger and named tests
+passing through rch under RULE 1.1. FW-10.10 decides the kill at M4, applies its fallback and records that result
+in BD-175's table.
 
 ## Evidence required to close
-- The KILL-DUR-61 record and the module row with digests; the test names and log digest; a close reason specific
-  to this child (CGR-08).
+The M3 entries, evidence and log digests, test names, and a close reason specific to FW-35.06 (CGR-08).
 
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Supersedes item 1's "module §54.9 row written and handed to the M4 exit record": the decision record and module state go to FW-10.10, which records the month-24 entry in BD-175's table (§54.9 recorder rule quoted; D1P-039)
+- [ ] Supersedes the M4 decision clauses in item 1. Publish the surface module entry, arm (c), measured-series status and FW-35.04 binding by digest at M3. FW-10.10 owns the month-24 predicate, §54.0 rule 7 fields, §54.9 entry and fallback.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R4 cc_p7: Inputs quote §54.9's recorder rule and name FW-10.10, not "FW-10"; steps 3-4 and Done when write the module state for FW-10.10 (the stale [U] M4 exit-record bead resolved; D1P-039); one superseding acceptance item
+beads PRP: PRP-015
```

### PRP-015 FW-36.09 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- title before
+++ title after
@@ -1 +1 @@
-FW-36.09 Record `SpatialCure`'s §54.9 module entry and decide KILL-RUNG-150 at the M4 exit
+FW-36.09 Record the M3 SpatialCure evidence for the M4 KILL-RUNG-150 decision
--- description before
+++ description after
@@ -1,2 +1,2 @@
-# FW-36.09 Record `SpatialCure`'s §54.9 module entry and decide KILL-RUNG-150 at the M4 exit
+# FW-36.09 Record the M3 SpatialCure evidence for the M4 KILL-RUNG-150 decision
 
@@ -25,3 +25,3 @@
 - **BD-117**: the per-slot admission machinery (G-RUNG-06), used for `SpatialCure` against the graph-first builder.
-- **BD-175**: the portfolio record carrying the §54.9 module table (BD-175.07 carries the twelve-module table with
+- **BD-175**: the portfolio record carrying the §54.9 module table (BD-175.07 carries the 13-row module table with
   M2-entry states).
@@ -30,27 +30,10 @@
 ## Design and steps
-1. **M3 entry.** Write the module's M3 state into BD-175's table: home `fchem-rung-md`, gates G-VV-CG3-61 and
-   G-RUNG-06, kill KILL-RUNG-150 (month 24), shelved form "graph-first cells only", recorder cell "The M3 SR3 bead"
-   (this family; the month-24 entry is FW-10.10's, step 5), and the re-open trigger [U: default: a new G-RUNG-06
-   attempt on held-out measured network data].
-2. **G-RUNG-06 against the graph-first builder.** When held-out measured w_sol, ν_e or swelling data exist, run the
-   paired G-RUNG-06 test through BD-117's machinery with the graph-first builder as the comparator and record it;
-   this child owns that comparison (beads D1 / D1P-061). Without such data, record their absence.
-3. **At the M4 exit (month 24)** decide KILL-RUNG-150 in the §51 register form with §54.0 rule 7's three fields
-   (test disposition, scientific conclusion, portfolio action):
-   - CG3-61 failed for `SpatialCure`, or G-RUNG-06 failed against graph-first on measured data → `MEASURED-MISS`
-     only for a measured miss of the registered criterion; shelve.
-   - No such data, or `fchem-rung-md` never opened (KILL-RUNG-04) → `UNMEASURED-KILLED`, status `Unavailable`
-     (E036); shelve.
-   - Both pass → `SpatialCure` stays eligible; record `Continue`.
-4. On shelving, flip the module state FW-36.06's shelved form reads: network cells graph-first only, harness and
-   planted builders kept, `FCHEM-RUNG-TOPOLOGY-ALTERED` stays.
-5. Hand the KILL-RUNG-150 decision record and the module state to FW-10.10 (§56.6 row 10's unified M4 exit record).
-   §54.9's recorder rule (beads D1 / D1P-039), verbatim: "where an M2 or M3 bead builds the module, the M4 exit
-   assembler in §56.6 row 10 records its month-24 graduation/shelving entry in BD-175's table, keeping the M3 bead
-   free to close at M3"; FW-10.10 records that entry from these records, and G-WEDGE-04 row 5 checks it. Row 36's
-   Closes-on names no kill, yet step 3 decides KILL-RUNG-150 at the M4 exit, so FW-36.10 stays open through M4 [U:
-   default: it does, waiting being fail-closed; proposal P-E-2].
+1. Write the `SpatialCure` M3 entry in BD-175's table with home, CG3-61 and G-RUNG-06, the month-24 kill,
+   the graph-first shelved form, recorder and re-open trigger.
+2. Run G-RUNG-06 against the graph-first builder with BD-117 on paired held-out measured w_sol, ν_e or swelling
+   data when eligible. Date the absence otherwise. Publish that record and CG3-61's record by digest for FW-10.10.
+3. FW-10.10 decides KILL-RUNG-150 at month 24 and records the disposition and fallback in BD-175's table.
 
 ## Files
-BD-175's portfolio record under `docs/delivery/` [U: name]; the KILL-RUNG-150 record under `docs/delivery/` [U].
+The M3 module entries and evidence hand-off under `docs/delivery/` [U: names].
 
@@ -58,14 +41,10 @@
 ### Unit
-None of its own code; the record's fields are validated by BD-175.01's validator.
+Validate the M3 record's required fields and upstream receipt bindings.
 ### Property and metamorphic
-- The decision table: a planted record writing `MEASURED-MISS` with no measured data fails the validator (§56.7 item
-  5; E036); a planted shelving without the re-open trigger fails.
+The hand-off fails validation if the evidence digest is missing or mismatched, or if a module is shelved without a
+re-open trigger (§56.7 item 5). FW-10.10 tests the month-24 decision table, measured-miss guard and fallback.
 ### End-to-end and logging
-- E2E: write the M3 entry, run (or record the absence of) the G-RUNG-06 comparison, and at the M4 exit write the
-  decision; confirm FW-36.06's fallback follows the state.
-- One JSON-lines object per record write with the §56.0 fields: `ts`, `run`, `bead` = `"FW-36.09"`, `journey` =
-  `null`, `stage` = `"kill-rung-150/<step>"`, `crate` = `"fchem-rung-md"`, `git_rev`, `inputs`, `outcome`,
-  `refusal`, `colour`, `grants`, `policy`, `budget`, `elapsed_ms`; plus `module_state`, `kill_status`,
-  `test_disposition`, `conclusion`, `portfolio_action`, `reopen_trigger`. A failing validation prints the field and
-  the rule it broke.
+Publish the M3 hand-off and validate its digest for the M4 assembler. Write one JSON line per module and step with
+the §56.0 fields (fixture stage and null journey). Log the upstream evidence digests, module state, re-open trigger
+and any absent or pending evidence. A failed validation prints the offending field and rule.
 
@@ -74,16 +53,12 @@
 |---|---|
-| No held-out measured network data by month 24 | KILL-RUNG-150 `UNMEASURED-KILLED`, status `Unavailable` |
-| `fchem-rung-md` never opened | KILL-RUNG-150 `UNMEASURED-KILLED`, status `Unavailable` |
-| `SpatialCure` fails CG3-61 or G-RUNG-06 on measured data | KILL-RUNG-150 fires; shelved form in force |
+| A required field or digest is missing | The M3 hand-off fails validation |
+| Later M4 evidence is pending | Record it for FW-10.10 with its due date |
 
 ## Done when
-`SpatialCure`'s §54.9 entry is in BD-175's table at M3 with gates, kill date, shelved form and re-open trigger; the
-G-RUNG-06 comparison against graph-first is recorded or its data's absence is dated; and at the M4 exit KILL-RUNG-150
-is decided in the §51 form with §54.0 rule 7's status (`UNMEASURED-KILLED` only without data or crate, never
-`MEASURED-MISS`), with the shelved form applied if it fired, and the decision record and module state are handed to
-FW-10.10, which records the month-24 entry in BD-175's table.
+Publish the SpatialCure entry, CG3-61 outcome and paired G-RUNG-06 comparison or dated absence by digest at M3, with the §54.9 re-open trigger and named tests
+passing through rch under RULE 1.1. FW-10.10 decides the kill at M4, applies its fallback and records that result
+in BD-175's table.
 
 ## Evidence required to close
-The module entry, the G-RUNG-06 record or the dated absence, the KILL-RUNG-150 record, the log digest, and a close
-reason specific to FW-36.09 (§56.0 rule 1; CGR-08).
+The M3 entries, evidence and log digests, test names, and a close reason specific to FW-36.09 (CGR-08).
 
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Decision record and module state handed to FW-10.10, which records the month-24 entry in BD-175's table (§54.9 recorder rule quoted; D1P-039); the M3 entry's recorder cell reads "The M3 SR3 bead"
+- [ ] Supersedes the M4 decision clauses in item 1. Publish the SpatialCure entry, CG3-61 outcome and paired G-RUNG-06 comparison or dated absence by digest at M3. FW-10.10 owns the month-24 predicate, §54.0 rule 7 fields, §54.9 entry and fallback.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R4 cc_p7: step 5 claimed "without pinning open through M4" while step 3 decides at the M4 exit and handed to "FW-10"; now it quotes §54.9's recorder rule, hands the decision record and module state to FW-10.10 and flags the M3-close conflict [U; P-E-2]; step 2's stray "(owned here ...)." fragment rejoined; Done when and refs follow; one acceptance item appended
+beads PRP: PRP-015
```

### PRP-015 FW-38.11 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- title before
+++ title after
@@ -1 +1 @@
-FW-38.11 Record the three §54.9 module entries and decide KILL-GYM-150, KILL-GYM-151 and KILL-GYM-152 at the M4 exit
+FW-38.11 Record three M3 module entries for the M4 KILL-GYM-150, -151 and -152 decisions
--- description before
+++ description after
@@ -1,2 +1,2 @@
-# FW-38.11 Record the three §54.9 module entries and decide KILL-GYM-150, KILL-GYM-151 and KILL-GYM-152 at the M4 exit
+# FW-38.11 Record three M3 module entries for the M4 KILL-GYM-150, -151 and -152 decisions
 
@@ -26,5 +26,4 @@
   table); the `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1 / D1P-062; FW-03.01).
-- **FW-38.03**, **FW-38.10** (G-GYM-60), **FW-38.06** (G-GYM-61), **FW-38.08**, **FW-38.09** (G-GYM-62).
-- The §26.5 campaign decision records and the campaign measurement records of J-A and J-B campaigns by month 24 [U:
-  producing beads; default: read from the campaign ledger at the M4 exit; none found = none exist].
+- **FW-38.03**, **FW-38.06**, **FW-38.08**, **FW-38.09**: the M3 gate evidence. FW-38.10 and the campaign
+  records go to FW-10.10 as available at M4.
 - Measured PROT-COMF-60 series [U: source; default: none known; absence dated].
@@ -32,30 +31,11 @@
 ## Design and steps
-1. **M3 entries.** Write each module's M3 state into BD-175's table with home, gate, kill and date (month 24),
-   shelved form, recorder cell "The M3 bead from §56.6" (this family; the month-24 entries are FW-10.10's, step 4)
-   and a re-open trigger [U: default: a new passing gate record plus the missing evidence].
-2. **At the M4 exit (month 24)** decide each kill in the §51 register form with §54.0 rule 7's three fields:
-   - KILL-GYM-150 from FW-38.03, FW-38.10 and the measured-series status;
-   - KILL-GYM-151 from FW-38.06 and whether any recorded J-A or J-B campaign decision cites an envelope cell or a
-     robust-front flag;
-   - KILL-GYM-152 from FW-38.08, FW-38.09 and whether any physical measurement chosen by `study.identify` identified
-     a combination the gap-ladder design left flat.
-   `MEASURED-MISS` only for a measured miss of the registered criterion; a missing series, host, path, decision or
-   measurement records `UNMEASURED-KILLED` with its status (E036). An absent preregistered tolerance uses
-   FW-38.10's dated `OperationallyBlocked` record at the M4 cut, unmeasured. Preserve the applicable M4 fallback;
-   the missing registration is never evidence of a measured miss and invents no new §51.1 trigger. [U: how
-   KILL-GYM-150 is decided when the tolerance is the only gap (series, host and path present); default: G-GYM-60's
-   virtual arm never reached `CriterionMet`, so the mode stays measured-ingest only (§50.2 G-GYM-60), and the kill
-   is decided unmeasured, `UNMEASURED-KILLED` with status `OperationallyBlocked` (§54.6: "decided: measured, or
-   `UNMEASURED-KILLED`"; §56.7 item 5), its consequence applied (the virtual mode shelved with its harness); never
-   `MEASURED-MISS`, and never `Continue` for the virtual mode.]
-3. On a firing kill, set the module state that FW-38.01/.02, FW-38.04/.05 or FW-38.07 read for their shelved forms.
-4. Hand the three kill decision records and module states to FW-10.10 (§56.6 row 10's unified M4 exit record).
-   §54.9's recorder rule (beads D1 / D1P-039), verbatim: "where an M2 or M3 bead builds the module, the M4 exit
-   assembler in §56.6 row 10 records its month-24 graduation/shelving entry in BD-175's table, keeping the M3 bead
-   free to close at M3"; FW-10.10 records the three entries from these records, and G-WEDGE-04 row 5 checks them.
-   Row 38's Closes-on names no kill, yet step 2 decides the three kills at the M4 exit, so FW-38.12 stays open
-   through M4 [U: default: it does, waiting being fail-closed; proposal P-E-2].
+1. Write the comfort, envelope and identifiability M3 entries in BD-175's table with homes, gates, month-24
+   kill dates, shelved forms, recorders and re-open triggers.
+2. Publish their gate evidence digests and any evidence already available for the later kill predicates. Date
+   pending or absent inputs, including FW-38.10's virtual arm and the campaign decision and measurement records.
+3. FW-10.10 reads these M3 receipts and any later evidence at month 24 and owns the three kill decisions,
+   fallbacks and module-table entries.
 
 ## Files
-BD-175's portfolio record and the three kill records under `docs/delivery/` [U: names].
+The M3 module entries and evidence hand-off under `docs/delivery/` [U: names].
 
@@ -63,17 +43,10 @@
 ### Unit
-None of its own code; BD-175.01's validator checks the record fields.
+Validate the M3 record's required fields and upstream receipt bindings.
 ### Property and metamorphic
-- A planted `MEASURED-MISS` without the measured evidence fails the validator (§56.7 item 5; E036).
-- A planted shelving without a re-open trigger fails.
-- Cut-to-recorder test: an unset tolerance in FW-38.10 blocks scoring, arrives as `OperationallyBlocked` and
-  carries the applicable unmeasured fallback through the M4 record (with series, host and path present:
-  KILL-GYM-150 `UNMEASURED-KILLED`, status `OperationallyBlocked`, the virtual mode shelved; step 2's default).
-  Relabelling it as `MEASURED-MISS`, or recording the virtual mode `Continue`, fails. An independently measured miss
-  against a preregistered tolerance retains its measured disposition.
+The hand-off fails validation if the evidence digest is missing or mismatched, or if a module is shelved without a
+re-open trigger (§56.7 item 5). FW-10.10 tests the month-24 decision table, measured-miss guard and fallback.
 ### End-to-end and logging
-- E2E: write the M3 entries, then the M4 decisions, and confirm each shelved form follows its module state.
-- One JSON-lines object per module and step with the §56.0 fields: `ts`, `run`, `bead` = `"FW-38.11"`, `journey` =
-  `null`, `stage` = `"module-record/<kill>"`, `crate` = `"fchem-gym"`, `git_rev`, `inputs`, `outcome`, `refusal`,
-  `colour`, `grants`, `policy`, `budget`, `elapsed_ms`; plus `module_state`, `kill_status`, `test_disposition`,
-  `conclusion`, `portfolio_action`, `reopen_trigger`. A failing validation prints the field and rule broken.
+Publish the M3 hand-off and validate its digest for the M4 assembler. Write one JSON line per module and step with
+the §56.0 fields (fixture stage and null journey). Log the upstream evidence digests, module state, re-open trigger
+and any absent or pending evidence. A failed validation prints the offending field and rule.
 
@@ -82,18 +55,12 @@
 |---|---|
-| No measured PROT-COMF-60 series, or no admitted vapour path, by month 24 | KILL-GYM-150 `UNMEASURED-KILLED` |
-| Tolerance never registered by the M4 cut (series, host, path present) | KILL-GYM-150 `UNMEASURED-KILLED`, `OperationallyBlocked` ([U]) |
-| No campaign decision cites an envelope cell or robust-front flag | KILL-GYM-151 fires (E036) |
-| No `study.identify`-chosen measurement identified a flat combination | KILL-GYM-152 fires (E036) |
+| A required field or digest is missing | The M3 hand-off fails validation |
+| Later M4 evidence is pending | Record it for FW-10.10 with its due date |
 
 ## Done when
-The three modules' M3 entries are in BD-175's table with gates, kill dates, shelved forms and re-open triggers, and at
-the M4 exit KILL-GYM-150, KILL-GYM-151 and KILL-GYM-152 are each decided in the §51 form with §54.0 rule 7's status
-(`UNMEASURED-KILLED` where evidence is missing, never `MEASURED-MISS`; FW-38.10's dated `OperationallyBlocked`
-missing-tolerance record enters KILL-GYM-150 as unmeasured, `UNMEASURED-KILLED` with that status under step 2's
-default), with the shelved forms applied where a kill fired, and the decision records and module states are handed
-to FW-10.10, which records the month-24 entries in BD-175's table.
+Publish the three M3 module entries and gate evidence, plus the state of the pending M4 inputs by digest at M3, with the §54.9 re-open trigger and named tests
+passing through rch under RULE 1.1. FW-10.10 decides the kill at M4, applies its fallback and records that result
+in BD-175's table.
 
 ## Evidence required to close
-The module entries, the three kill records, the log digest, and a close reason specific to FW-38.11 (§56.0 rule 1;
-CGR-08).
+The M3 entries, evidence and log digests, test names, and a close reason specific to FW-38.11 (CGR-08).
 
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] A tolerance never registered by the M4 cut, with series, host and path present: KILL-GYM-150 decided UNMEASURED-KILLED with status OperationallyBlocked and the virtual mode shelved, never MEASURED-MISS or Continue ([U] default; §50.2 G-GYM-60; §54.6; §56.7 item 5); the cut-to-recorder test asserts it
+- [ ] Supersedes the M4 decision clauses in item 1. Publish the three M3 module entries and gate evidence, plus the state of the pending M4 inputs by digest at M3. FW-10.10 owns the month-24 predicate, §54.0 rule 7 fields, §54.9 entry and fallback.
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: step 2's 'Preserve the applicable M4 fallback' left open how KILL-GYM-150 is decided when only the tolerance is missing; [U] default (G-GYM-60's virtual arm never CriterionMet, §50.2; §54.6 'decided: measured, or UNMEASURED-KILLED'; §56.7 item 5): UNMEASURED-KILLED with status OperationallyBlocked, the virtual mode shelved; the cut-to-recorder test, a failure row, Done when and refs follow; one acceptance item
+beads PRP: PRP-015
```

### PRP-038 FW-10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -8,3 +8,3 @@
 ## Work (plan text)
-The ER-V design registration (frame, blocks, success predicate, p₁, power; §10.5) sealed before any outcome access; eligible registered attempts run after acquisition or authorised archive release; K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 41 for live endpoint confirmation), with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle (exported via row 44's replay capsules when available), completed independently of ER-V; assembles the unified M4 exit record from rows 7, 11 and the §54.9 module verdicts (beads D1)
+The ER-V design registration (frame, blocks, success predicate, p₁, power; §10.5) sealed before any outcome access; eligible registered attempts run after acquisition or authorised archive release; K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 42 for live endpoint confirmation), with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle (exported via row 45's replay capsules when available), completed independently of ER-V; assembles the unified M4 exit record from rows 7, 11 and the §54.9 module verdicts (beads D1)
 
@@ -33,3 +33,3 @@
 | FW-10.01 | Register each sealed ER-V design in `fchem-admit` before outcome access and record each attempt's release | "The ER-V design registration (frame, blocks, success predicate, p₁, power; §10.5) sealed before any outcome access"; Opens-on cell | FW-09.06 |
-| FW-10.02 | Build K-PROMO in `fchem-admit` with the per-query claim binding, deny-all until P-FCHEM-ADMIT-1 holds | "K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 41 for live endpoint confirmation), with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050)"; the AN freeze (INV-CLM-16) | BD-050, BD-151, BD-159.03, FW-09.06 |
+| FW-10.02 | Build K-PROMO in `fchem-admit` with the per-query claim binding, deny-all until P-FCHEM-ADMIT-1 holds | "K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 42 for live endpoint confirmation), with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050)"; FW-41; the AN freeze (INV-CLM-16) | BD-050, BD-151, BD-159.03, FW-09.06 |
 | FW-10.03 | Enforce clause A11 in live K-PROMO: refuse FCHEM-CLM-MATURITY below L4 or without quantified discrepancy | Coverage-closure row FCHEM-CLM-MATURITY | FW-10.02, BD-024 |
@@ -38,3 +38,3 @@
 | FW-10.06 | Record G-WEDGE-04 row 4 per regime: ER-V through K-PROMO on a passed attempt, or the no-ER-V fallback | G-WEDGE-04 row 4; "row 4's no-ER-V fallback where needed" | FW-10.03, FW-10.04, FW-10.05 |
-| FW-10.07 | Ship the redistributable third-party verification bundle over fs-package and fs-checker, apart from ER-V | "the verification bundle (exported via row 44's replay capsules when available), completed independently of ER-V"; G-WEDGE-04 row 3 | BD-007, FW-09.06 |
+| FW-10.07 | Ship the redistributable third-party verification bundle over fs-package and fs-checker, apart from ER-V | "the verification bundle (exported via row 45's replay capsules when available), completed independently of ER-V"; FW-44; G-WEDGE-04 row 3 | BD-007, FW-09.06 |
 | FW-10.08 | Score G-WEDGE-04 row 1: blind held-out formulation rankings for both flagships where eligible data exist | G-WEDGE-04 row 1 | BD-166, FW-08.08, FW-09.06 |
@@ -61,4 +61,4 @@
 10. Amended row 10 (D1P-039; the cells above carry it verbatim, copied under cod_v2 M2): "K-PROMO admission after
-   G-CLM-05 (coordinated with §56.6 row 41 for live endpoint confirmation)": FW-10.02 (FW-41 cited, no edge).
-11. "the verification bundle (exported via row 44's replay capsules when available)": FW-10.07 (FW-44.07
+   G-CLM-05 (coordinated with §56.6 row 42 for live endpoint confirmation)": FW-10.02 (FW-41 cited, no edge).
+11. "the verification bundle (exported via row 45's replay capsules when available)": FW-10.07 (FW-44.07
    cross-reference, no edge).
--- notes before
+++ notes after
@@ -6 +6,2 @@
 beads PRP: PRP-007
+beads PRP: PRP-038
```

### PRP-038 FW-10.02 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -4,3 +4,3 @@
 Parent: **FW-10** M4: The ER-V design registration sealed before any outcome access (§56.6 row 10; WP-06, WP-07).
-Delivers "K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 41 for live endpoint confirmation), with the
+Delivers "K-PROMO admission after G-CLM-05 (coordinated with §56.6 row 42 for live endpoint confirmation), with the
 per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050)" (§56.6 row 10 as amended; beads D1).
@@ -44,3 +44,3 @@
 5. Record the result as the pipeline's `EndpointValidation` with its `PredictiveGuarantee` (§6.4, §6.7).
-6. Row 41 coordination (§56.6 row 10): FW-41's live endpoint validation (a frozen pipeline's `EndpointValidation`
+6. Row 42 coordination (§56.6 row 10): FW-41's live endpoint validation (a frozen pipeline's `EndpointValidation`
    under P-FCHEM-ADMIT) and its G-CLM-71 and G-CLM-72 live arms run through this K-PROMO path. FW-41 opens on
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] While BD-159.03's query reports an open AN in the claim's family, K-PROMO refuses FCHEM-CLM-ANOMALY-OPEN naming the family and the AN id, and after the AN's human closure the same request admits; unit-tested (INV-CLM-16; §11.3; §29.6 CLM use row, beads D1)
+- [ ] Supersedes the row number in the endpoint-coordination item: read §56.6 row 42 (FW-41). The existing no-new-verifier and no-edge rules apply.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: the working-tree §29.6 CLM use row mints FCHEM-CLM-ANOMALY-OPEN for INV-CLM-16's promotion freeze (§11.3, §11.4), which K-PROMO did not check; Inputs (BD-159.03, edge added), step 3, a unit test, a failure row, Done when and refs; [U] on the emitting crate, fail-closed; one acceptance item appended
+beads PRP: PRP-038
```

### PRP-038 FW-10.07 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -4,3 +4,3 @@
 Parent: **FW-10** M4: The ER-V design registration sealed before any outcome access (§56.6 row 10; WP-06, WP-07).
-Delivers "the verification bundle (exported via row 44's replay capsules when available), completed independently of
+Delivers "the verification bundle (exported via row 45's replay capsules when available), completed independently of
 ER-V" (§56.6 row 10 as amended; beads D1) and G-WEDGE-04 row 3.
@@ -25,3 +25,3 @@
   "BD-610's dependency query; FD-09 admitted" and may never open, so no edge). §56.6 row 10: "the verification bundle
-  (exported via row 44's replay capsules when available), completed independently of ER-V". When FW-44.07's export
+  (exported via row 45's replay capsules when available), completed independently of ER-V". When FW-44.07's export
   exists, the bundle carries those capsules in that format; until then it is built from the journey receipts'
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] When FW-44.07's capsule export exists the bundle carries those capsules in its format, and until then it is built from the journey receipts' replay handles and never waits for FW-44 (§56.6 row 10: "exported via row 44's replay capsules when available"); without FD-09 admitted no bundle is built and row 3 stays red
+- [ ] Supersedes item 4's row pointer: §56.6 row 45 is the capsule export family FW-44. Package available FW-44.07 capsules without waiting for them, and keep FD-09 admission and the existing fallback.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R7 cod_p6: Make the design and Done when agree with the existing replay-handle fallback in Inputs and acceptance item 4 (§56.6 row 10).
+beads PRP: PRP-038
```

### PRP-015 FW-35 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -17,3 +17,3 @@
 ## Closes on
-G-DUR-61 arm (c); KILL-DUR-61 at the M4 exit
+G-DUR-61 arm (c); KILL-DUR-61 is decided at the M4 exit by row 10's assembler (§54.9; beads PRP)
 
@@ -22,3 +22,3 @@
 the cards (.02), which G-DUR-61 arm (c) scores (.03); the M3 virtual binding (.04) is admitted only on arm (c)'s
-record, and KILL-DUR-61 (.06) is decided from it at the M4 exit. FW-35.03's record is the precondition of FW-30's
+record. FW-35.06 publishes its M3 evidence for FW-10.10, which decides KILL-DUR-61 at the M4 exit. FW-35.03's record is the precondition of FW-30's
 M4 surface-state transfer arm.
@@ -32,3 +32,3 @@
 | FW-35.05 | Record the §16.4 transport-coupled surface provider as a later provider admitted per slot | "coupling of migration to the surface (§16.4) as a later provider" | FW-35.02, BD-353, BD-354 |
-| FW-35.06 | Decide KILL-DUR-61 at the M4 exit and record the surface module's §54.9 state | "KILL-DUR-61 at the M4 exit"; §54.9 module row for G-WEDGE-04 row 5 | FW-35.01, FW-35.03, FW-35.04, BD-175 |
+| FW-35.06 | Record the M3 surface-module evidence for the M4 KILL-DUR-61 decision | §54.9 evidence hand-off for FW-10.10 | FW-35.01, FW-35.03, FW-35.04, BD-175 |
 | FW-35.07 | Close-out: run the Closes-on gates and assemble the exit evidence | the Closes-on cell end to end; the G-DUR-61 gate record | FW-35.01 to FW-35.06 |
@@ -45,4 +45,4 @@
 - Closes on: "G-DUR-61 arm (c)": FW-35.03 (arm record), FW-35.07 (gate record with arms (a)–(e)).
-- Closes on: "KILL-DUR-61 at the M4 exit": FW-35.06 (decision record and module state; FW-10.10 records the
-  month-24 entry in BD-175's table, §54.9 recorder rule, D1P-039), FW-35.07 (cited).
+- FW-35.06 and FW-35.07 publish and cite the M3 evidence. KILL-DUR-61 is decided at the M4 exit by row 10's
+  assembler FW-10.10, which records the month-24 entry in BD-175's table (§54.9).
 - Amended G-DUR-61 arm (c) (§9.8, §50.2; beads D1): "with tolerance declared and held-out counts reserved by digest
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads PRP: PRP-007
+beads PRP: PRP-015
```

### PRP-015 FW-35.07 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -4,3 +4,3 @@
 Parent: **FW-35** Surface-transition cards calibrated on measured series (WP-17, WP-33; M3). Runs the Closes-on cell
-"G-DUR-61 arm (c); KILL-DUR-61 at the M4 exit" and assembles the evidence the epic closes on.
+"G-DUR-61 arm (c); KILL-DUR-61 is decided at the M4 exit by row 10's assembler (§54.9; beads PRP)" and assembles M3 evidence.
 
@@ -13,5 +13,5 @@
 ## Inputs
-- **Opening precondition (check first):** "BD-403; rub and wipe series"; the M4 exit review for the kill.
+- **Opening precondition (check first):** "BD-403; rub and wipe series".
 - **FW-35.01 to FW-35.06:** the series and reservation, the cards, the arm (c) record, the binding, the later-provider
-  record and the KILL-DUR-61 record.
+  record and the KILL-DUR-61 M3 evidence hand-off.
 
@@ -24,5 +24,5 @@
   PROT-SURF-60 and PROT-AGE-07 series (.03); the M3 binding inside a card's box (.04); the later provider recorded
-  (.05); KILL-DUR-61 decided at the M4 exit with its §54.9 row (.06).
+  (.05); M3 evidence for the KILL-DUR-61 decision published with its digest (.06).
 3. Record G-DUR-61's gate record at the closing revision (gate id, arms, test names, revision, outcomes, log digest)
-  with §54.0 rule 7's three fields, and cite KILL-DUR-61's record.
+  with §54.0 rule 7's three fields, and cite the M3 evidence hand-off for KILL-DUR-61.
 4. List the defaults in force (§53.0 rule 4), including every `[U]` default the children used.
@@ -30,3 +30,3 @@
   this record is cited by it]; FW-10.10's unified M4 exit record (G-WEDGE-04 row 5; §54.9 recorder rule, D1P-039)
-  carries the module's month-24 entry from FW-35.06.
+  decides KILL-DUR-61 and carries the month-24 entry using FW-35.06's M3 evidence, if available.
 6. Write the close reason: the closing revision, the test names, the gate and kill records, the log digests.
@@ -59,7 +59,6 @@
 planted arm fails and every honest control passes with none `#[ignore]`d, each Work, Opens-on and Closes-on item is
-matched to its evidence, the G-DUR-61 gate record and the KILL-DUR-61 record are written with their three-field
-status, the defaults in force are listed, and the epic's close reason names the tests, records and log digests.
+matched to its evidence, the G-DUR-61 gate record is written with its three-field status and the M3 KILL-DUR-61 evidence hand-off is cited, the defaults in force are listed, and the epic's close reason names the tests, records and log digests.
 
 ## Evidence required to close
-- The G-DUR-61 gate record; the KILL-DUR-61 record and module row; the summary log with its digest; the defaults
+- The G-DUR-61 gate record; the digest of the M3 evidence for KILL-DUR-61; the summary log with its digest; the defaults
   list; FW-35's close reason (§56.0 rule 1; CGR-08, PD-59).
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Close reason specific to FW-35 (CGR-08)
+- [ ] Supersedes items 1 and 3 on the kill record. Close on the complete M3 arm (c) and sibling evidence and the M3 module hand-off. FW-10.10 decides KILL-DUR-61 at M4. Existing gate reruns, both-way checks and the closing record stay.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: step 5's M4 hand-off names FW-10.10 (§54.9 recorder rule, D1P-039); the M3 exit-record [U] stays
+beads PRP: PRP-015
```

### PRP-015 FW-36 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -36,3 +36,3 @@
 | FW-36.08 | Run G-RUNG-64's SR3 budget-preflight arm on measured per-step costs (INV-RUNG-62) | "the SR3 budget-preflight arm on measured per-step costs (INV-RUNG-62 ...)"; Closes-on "G-RUNG-64's SR3 arm" | FW-01.06 |
-| FW-36.09 | Record `SpatialCure`'s §54.9 module entry and decide KILL-RUNG-150 at the M4 exit | §54.9 Spatial cure row ("The M3 SR3 bead"); KILL-RUNG-150 | FW-36.06, FW-36.07, BD-117, BD-175 |
+| FW-36.09 | Record the M3 SpatialCure evidence for the M4 KILL-RUNG-150 decision | §54.9 Spatial cure row and evidence digest for FW-10.10 | FW-36.06, FW-36.07, BD-117, BD-175 |
 | FW-36.10 | Close-out: run the Closes-on gates and assemble the exit evidence | Closes-on cell | FW-36.01–FW-36.09 |
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads PRP: PRP-007
+beads PRP: PRP-015
```

### PRP-015 FW-36.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -37,7 +37,5 @@
    no SR3 slot, W3 and W1 included (§50.2 G-RUNG-05: "No SR3 slot opens"; §17.6); FW-02.01 reads it under that rule
-   through FW-01.14. The member records are FW-36.02, .03, .04 and .07's and exist when those children close at M3,
-   while this close-out starts only after FW-36.09's M4 decision [U: FW-01.14 cites FW-36's members "when FW-36
-   closes", so row 2's slots wait past the M4 exit; default: as written, waiting being fail-closed; proposal P-J-1].
-5. Record the INV-RUNG-61 binding (FW-36.01) and the `SpatialCure` module state with KILL-RUNG-150's decision
-   (FW-36.09).
+   through FW-01.14. The member records are FW-36.02, .03, .04 and .07's and exist when those children close at M3. FW-36.09's M3 evidence entry closes without the later kill
+   verdict, so FW-01.14 can cite the full applicable membership at the M3 close.
+5. Record the INV-RUNG-61 binding (FW-36.01) and the `SpatialCure` M3 module state and its evidence hand-off (FW-36.09).
 6. List the defaults in force (§53.0 rule 4), including OPEN-OWN-02's (chains not approved).
@@ -45,4 +43,4 @@
    KILL-RUNG-150) is FW-10.10's (§56.6 row 10, unified M4 exit record; beads D1 / D1P-039), which records the
-   month-24 entry from FW-36.09; this close-out cites the gate records and leaves exit-record assembly to those
-   beads.
+   month-24 decision from the available M3 hand-off. This close-out cites M3 gate records without requiring that
+   M4 decision.
 
@@ -79,3 +77,3 @@
 records cited, complete only when every applicable member passes (an incomplete joint record opens no SR3 slot, W3
-and W1 included); the `SpatialCure` module state and KILL-RUNG-150's decision are recorded; pending items are listed
+and W1 included); the `SpatialCure` M3 module state and evidence digest are recorded; pending items are listed
 with owner and date, never `PASS`; all runs through rch under RULE 1.1.
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] With all four FW-36 members green, a missing, Pending or failed FW-01 core member still makes the joint G-RUNG-05 record incomplete, with no PASS and no W3 or W1 opening. A same-revision record with all applicable members from both families passing is complete.
+- [ ] Supersedes item 1’s KILL-RUNG-150 decision dependency. This M3 close-out cites FW-36.09's evidence only. FW-10.10 decides the kill at month 24. Items 4–5 retain the full applicable-member completeness check across FW-01 and FW-36.
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R9 cod_p8: Exercise a joint G-RUNG-05 record with all new members green but a core FW-01 member absent, pending or failed (§17.6, §50.2, §56.6 rows 1 and 36).
+beads PRP: PRP-015
```

### PRP-015 FW-01.14 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -23,3 +23,3 @@
   and four of the 74; row 36 closes on "G-RUNG-05 with the new members", and row 1's 74-gate census closes "jointly
-  with row 36" (beads D1, D1P-038). They are **cited when FW-36 closes**; this epic cannot close before then (no
+  with row 36" (beads D1, D1P-038). They are **cited at FW-36's M3 close**; this epic cannot close before then (no
   edge: forward work depends only on earlier forward work).
@@ -33,3 +33,3 @@
    - the MD parts of CG3-09 (FW-01.11), CG4-02 (FW-01.06), CG5-05 (FW-01.12) and CGX-03 (FW-01.13);
-   - CG2-60, CG2-61, CG3-60 and CG3-61: FW-36's records, cited when FW-36 closes.
+   - CG2-60, CG2-61, CG3-60 and CG3-61: FW-36's records, cited at FW-36's M3 close.
 3. Count the live tier gates: 64 from M2 plus CG1-05; CG2-03, -04, -05, -08 (FW-01.09); CG3-03; CG2-60, -61, CG3-60,
@@ -72,3 +72,3 @@
 - The 74-gate census and the deferred-arm list.
-- FW-36's CG2-60, CG2-61, CG3-60, CG3-61 and G-RUNG-64 SR3 records, cited when FW-36 closes.
+- FW-36's CG2-60, CG2-61, CG3-60, CG3-61 and G-RUNG-64 SR3 records, cited at FW-36's M3 close.
 - The `crates_exercised` receipt or the KILL-WEDGE-10 record.
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Close reason specific to FW-01 cites each sibling's evidence and no gate before its record exists (§56.0 rule 1; CGR-08, PD-59)
+- [ ] Cite the required same-revision FW-36 members at its M3 close. The later KILL-RUNG-150 decision belongs to FW-10.10 and never gates this citation. Keep the full G-RUNG-05 membership and completeness checks.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R4 cc_p7: steps 2-3, Inputs and Done when follow §56.6 row 1's "Core G-RUNG-05; 74 tier gates live jointly with row 36" (D1P-038); the stale c_p/k deferral (now computed, D1P-040) and "logged as a proposal" removed
+beads PRP: PRP-015
```

### PRP-015 FW-38 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -23,3 +23,3 @@
 arms of G-GYM-60); FW-38.04–.06 the failure envelope, robust Pareto map and G-GYM-61; FW-38.07–.09 `study.identify`
-and G-GYM-62's two arms; FW-38.11 the three ADR-063 module records and their kills at the M4 exit; FW-38.12 closes
+and G-GYM-62's two arms; FW-38.11 the three M3 ADR-063 module records for FW-10.10's M4 decisions; FW-38.12 closes
 out. The children inherit BD-180 and BD-152 through the epic; the `diffusion_cell` kernel itself is FW-03.01.
@@ -38,3 +38,3 @@
 | FW-38.10 | Run G-GYM-60's virtual arm at M4 once the fs-porous vapour path is admitted, or record it `Unavailable` | Closes-on "G-GYM-60" (virtual, M4) | FW-38.03, FW-03.03, BD-606 |
-| FW-38.11 | Record the three §54.9 module entries and decide KILL-GYM-150, KILL-GYM-151 and KILL-GYM-152 at the M4 exit | Opens-on "BD-175's §54.9 module table for the module record" | FW-38.03, FW-38.06, FW-38.08, FW-38.09, FW-38.10, BD-175 |
+| FW-38.11 | Record three M3 module entries for the M4 KILL-GYM-150, -151 and -152 decisions | Opens-on "BD-175's §54.9 module table for the module record" and evidence hand-off to FW-10.10 | FW-38.03, FW-38.06, FW-38.08, FW-38.09, BD-175 |
 | FW-38.12 | Close-out: run the Closes-on gates and assemble the exit evidence | Closes-on cell | FW-38.01–FW-38.11 |
--- notes before
+++ notes after
@@ -6 +6,2 @@
 beads PRP: PRP-007
+beads PRP: PRP-015
```

### PRP-015 FW-38.12 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -28,3 +28,3 @@
    virtual arm is an unmeasured disposition, never `PASS` and never a miss (§54.0 rule 7).
-4. Cite FW-38.11's module entries and kill decisions (KILL-GYM-150, -151, -152).
+4. Cite FW-38.11's M3 module entries and hand-off. FW-10.10 owns the three M4 kill decisions.
 5. List the defaults in force (§53.0 rule 4), including OPEN-RUNG-06's (pumping excluded) and OPEN-WEDGE-02's.
@@ -37,4 +37,4 @@
 7. Hand-off: the M3 exit (G-WEDGE-03) is minted at M3, and the M4 exit (G-WEDGE-04 row 5) is FW-10.10's (§56.6 row
-   10, unified M4 exit record; beads D1 / D1P-039), which records the three month-24 module entries from FW-38.11;
-   this close-out cites the gate and kill records and leaves exit-record assembly to those beads.
+   10, unified M4 exit record; beads D1 / D1P-039), which decides the kills and records the month-24 module entries using FW-38.11's M3 evidence and later receipts;
+   this close-out cites its gate records without requiring FW-10.10's decisions.
 
@@ -61,3 +61,3 @@
 | A gate fails at the closing revision | Its shelved form applies through its kill at the M4 exit |
-| Virtual arm `Unavailable` or `OperationallyBlocked` | Recorded unmeasured, never `PASS`; KILL-GYM-150 input (FW-38.11) |
+| Virtual arm `Unavailable` or `OperationallyBlocked` | Recorded unmeasured, never `PASS`; KILL-GYM-150 input (FW-10.10) |
 | A record without the no-data branch binding or Estimated ceiling | Check fails; FW-38 stays open (§54.0 rule 5) |
@@ -67,3 +67,3 @@
 record), G-GYM-61 and G-GYM-62 (a) and (b) are rerun with both directions live and recorded in the §54.0 rule 7 form;
-the module entries and KILL-GYM-150…152 decisions are cited; deferred arms are listed with owner and date, never
+the M3 module entries and their M4 hand-off digests are cited; deferred arms are listed with owner and date, never
 `PASS`; while the F3 or RISK-07 no-data branch governs, every assembled record binds the branch record and states the
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Supersedes item 1's 'virtual arm or dated `Unavailable`': G-GYM-60's virtual arm, its dated Unavailable record, or its Pending-then-dated OperationallyBlocked record (tolerance never registered; FW-38.10), recorded unmeasured and never PASS; while the F3 or RISK-07 no-data branch governs, every assembled record and log binds the branch record and states the Estimated ceiling, with the planted-omission property test (§54.0 rule 5)
+- [ ] Supersedes item 1’s citation of KILL-GYM-150…152 decisions. Cite the M3 entries and hand-off digests for FW-10.10. Keep G-GYM-60’s M4 virtual arm or its dated unmeasured disposition and all three families' gate and no-data checks.
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: step 2, step 3, Done when and a failure row carry FW-38.10's OperationallyBlocked virtual-arm record (missing tolerance), never PASS; new step 6 carries §54.0 rule 5's no-data binding (beads D1) for the assembled records and the comfort, envelope and robust-front outputs it cites, with a property test, failure row, Done when and refs; the opening quote no longer carries '/ D1P-062' inside the cell text; one superseding acceptance item
+beads PRP: PRP-015
```

### PRP-015 FW-10.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -25,2 +25,4 @@
 - **BD-175**: the §54.9 portfolio record and module table.
+- At the M4 cut cite the available FW-35.06, FW-36.09 and FW-38.11 M3 module-entry digests. For the three FW-38
+  kills also read later available FW-38.10 and campaign receipts. These are evidence reads with no completion edge.
 - **BD-311**: the three scorecards, for G-PORT-100 and KILL-PORT-100.
@@ -71,2 +73,19 @@
    when FW-MM closes", never as PASS.
+   For the §54.9 M3 hand-offs, decide at month 24 from the cited evidence, applying §51.1 and §54.0 rule 7:
+   - KILL-DUR-61: measured arm (c) meeting the criterion graduates the module. A measured miss triggers the
+     fallback. No measured series is `Unavailable`, and a blocked arm (c) is `OperationallyBlocked`. Revoke the
+     virtual PROT-AGE-07 binding on firing so it refuses FCHEM-PROT-NO-PHYSICS and the surface slot stays measured-only.
+   - KILL-RUNG-150: read CG3-61 and the paired G-RUNG-06 comparison against graph-first. Without eligible data or
+     SR3 entry, record `Unavailable`. Retain graph-first-only cells, the harness, the planted builders and
+     FCHEM-RUNG-TOPOLOGY-ALTERED if shelved.
+   - KILL-GYM-150: check measured PROT-COMF-60, held-out R_et and R_ct and fs-porous vapour admission. The dated
+     missing-tolerance FW-38.10 receipt is unmeasured `OperationallyBlocked`, never a measured miss. The virtual
+     mode stays shelved and comfort measured-ingest only when its measured or unmeasured fallback governs.
+   - KILL-GYM-151: check G-GYM-61 and a recorded J-A or J-B decision citing an envelope cell or robust-front flag.
+     Its fallback stays per-candidate verdicts only, with the workbench harness preserved.
+   - KILL-GYM-152: check G-GYM-62 and a `study.identify`-chosen measurement identifying a gap-ladder-flat combination.
+     Its fallback keeps designs on the gap ladder and preserves the harness.
+   - Without required evidence at the cut, record `UNMEASURED-KILLED` with its typed disposition, conclusion,
+     action, fallback and re-open trigger. Never record `CAP-QUEUED` for this or `MEASURED-MISS` without a measured
+     miss. Record each result in BD-175's module table and log the evidence digest with the three rule-7 fields.
 3. Data and dates: MVC-2 complete; the qualified ER-V cohort with its C149 cluster counts per regime; the running
@@ -130,2 +149,8 @@
 ### Property and metamorphic
+- Test the five module decisions at the cut, also with their M3 producer unfinished. Missing evidence must yield
+  the typed unmeasured fallback, with its re-open trigger. A planted measured miss without a measured receipt fails.
+  Test surface arm (c) pass, measured miss, absent series and blocked BD-403 arms, plus virtual PROT-AGE-07 refusal
+  on firing. Test the graph-first fallback and rejection of a shelving without a trigger. Replay FW-38.10's
+  unset-tolerance receipt and reject a measured-miss or Continue label on that unmeasured virtual arm. Verify
+  measured misses keep their measured disposition and each of the three gym fallbacks follows its module state.
 - Planted defects (CGR-06), each failing: a row recorded PASS whose producer has not closed; a `PENDING` row counted
--- acceptance before
+++ acceptance after
@@ -9 +9,2 @@
 - [ ] Supersedes items 5–6 on the cap’s reach. At the M4 exit record every manifest-listed M5/M6 kill not decided on a completed measured arm, whether its forward row never opened or opened with that arm incomplete. Use UNMEASURED-KILLED/Unavailable, the §54.0 rule 7 fields and the OPEN-DUR-80 default. Keep completed measured dispositions, including MEASURED-MISS only on a measured miss (§54.10).
+- [ ] FW-10.10 decides KILL-DUR-61, KILL-RUNG-150 and KILL-GYM-150…152 at month 24. Cite available FW-35.06, FW-36.09 and FW-38.11 evidence digests without waiting. Preserve §51.1 predicates, typed dispositions, fallbacks, re-open triggers and the §54.9 entries. A missing receipt or unset comfort tolerance never becomes a measured miss.
--- notes before
+++ notes after
@@ -11 +11,2 @@
 beads PRP: PRP-052
+beads PRP: PRP-015
```

### PRP-018 FW-48.04 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -31,4 +31,3 @@
    reference for small benchmarks, or a checkpoint-free multi-segment reference at matched tolerances where RULE 1.1
-   caps a single run" (§46.8; beads D1 / D1P-064). [U: when the reference kind is declared; default: with the
-   criterion, before the first attempt (step 1).]
+   caps a single run" (§46.8). Declare the reference kind with the criterion before the first attempt (beads PRP).
 4. No free retries: a retried attempt is charged like any other to the lineage and the campaign (§46.8; RULE 1.1
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R4 cc_p7: Purpose quotes the amended §46.8 ResumableStudy row verbatim (reference wording, CHECKPOINT-MISMATCH; D1P-064); step 3 names the reference ([U] when declared); unit test asserts the code; one acceptance item
+beads PRP: PRP-018
```

### PRP-018 FW-48.07 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -39,4 +39,3 @@
    where RULE 1.1 caps a single run" (§46.8; beads D1 / D1P-064); a multiday campaign exceeds the 3600 s cap, so its
-   reference is the multi-segment one. [U: when it is declared; default: before the run, with the criterion, as
-   FW-48.04 step 1 requires.]
+   reference is the multi-segment one. Declare it with the criterion before the first attempt (§46.8; FW-48.04).
 4. Record the arm under `docs/delivery/` [U: name; default `docs/delivery/FW-48/g-sub-102-multiday.md`] with §54.0
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R4 cc_p7: step 3's trailing parenthetical (D1P-064 integration) rewritten as sentences quoting §46.8 verbatim; 'declared before the run', absent from the plan, is now a [U] default
+beads PRP: PRP-018
```

### PRP-019 FW-47.04 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -11,3 +11,3 @@
 planted job whose budget is a per-gradient benchmark times a guessed count fails; on ≥ 3 measured pathways the
-preflight estimate brackets the measured wall time within its declared ratio (sealed per model family before
+preflight estimate brackets the measured wall time within its declared ratio (estimate ÷ measured wall time; sealed per model family before
 evaluation; default conservative factor [0.5×, 3×] unless tightened by ADR; beads D1)." §50.2: owners
@@ -31,5 +31,4 @@
 4. Arm (c): on ≥ 3 measured pathways of the admitted family, each within RULE 1.1, the preflight estimate brackets
-   the measured wall time within the sealed ratio. [U: the ratio's direction; §18.5 does not say which side the
-   factor applies to; default: the fail-closed reading `ratio = estimate_s / measured_wall_s` within the sealed
-   bounds (default `[0.5, 3]`), so a wall time above twice the estimate fails.] Fewer than three eligible pathways:
+   the measured wall time by `ratio = estimate_s / measured_wall_s` within the sealed bounds (default `[0.5, 3]`;
+   §18.5, beads PRP). A wall time above twice the estimate fails. Fewer than three eligible pathways:
    the arm is `Underpowered`, or `Unavailable` when there is none at all (no eligible data or host, §54.0 rule 7),
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] When per-gradient cost changes with phase counts and reserve held fixed, test proportional scaling of the gradient subtotal and addition of the unchanged reserve. The bracket still uses each pathway's measured wall time and own timing receipt.
+- [ ] Supersedes item 6’s unverified ratio direction. §18.5 defines the ratio as estimate divided by measured wall time, within the sealed bounds.
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R6 cod_p5: Correct the preflight scaling test to retain the declared reserve (INV-RUNG-62, FW-47.03).
+beads PRP: PRP-019
```

### PRP-019 FW-36.08 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -39,6 +39,5 @@
    ratio. §18.5's G-RUNG-64 row (amended, beads D1 / D1P-064) gives the gate's ratio rule for measured pathways:
-   "within its declared ratio (sealed per model family before evaluation; default conservative factor [0.5×, 3×]
-   unless tightened by ADR; beads D1)". [U: the SR3 sentence states no ratio of its own; default: the same rule, the
-   ratio sealed per SR3 model family before the runs, [0.5×, 3×] unless an ADR tightens it; a run outside it fails
-   the arm.]
+   "within its declared ratio (estimate ÷ measured wall time; sealed per model family before evaluation; default
+   conservative factor [0.5×, 3×] unless tightened by ADR; beads D1)". The same declared ratio binds the SR3
+   sentence (§18.5, beads PRP). A run outside it fails the arm.
 6. Run through rch under RULE 1.1; write the arm record with the timing receipts under `docs/delivery/` [U: name].
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Bracket ratio sealed per SR3 model family before evaluation, default [0.5×, 3×] unless an ADR tightens it (§18.5 G-RUNG-64, amended; D1P-064; applied to the SR3 sentence as a [U] default); a late-sealed ratio is rejected
+- [ ] Supersedes the [U] qualifier on the declared ratio. For SR3, divide estimate by measured wall time and check the same sealed bounds, default [0.5×, 3×] unless tightened by ADR (§18.5).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: step 5's bracket-ratio [U] now carries amended §18.5's rule (sealed per model family before evaluation, default [0.5×, 3×] unless an ADR tightens it; D1P-064) as its default; unit test and Done when follow; one acceptance item appended
+beads PRP: PRP-019
```

### PRP-033 FW-30.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -23,4 +23,4 @@
 - **FW-30.08:** the held-out transfer record. **FW-30.09:** the discrimination record; its outcome (with no separating
-  pair `Unavailable`, `Underpowered` or `CriterionNotMet`, §16.9, §50.2, §54.0 rule 7; with its design unregistered
-  at access, `Pending` or `OperationallyBlocked` with no score) does not by itself fire the kill, whose trigger is
+  pair `Unavailable`, `Underpowered` or `CriterionNotMet`, §16.9, §50.2, §54.0 rule 7; with its design or adequacy check unregistered,
+  `Pending` before the M4 exit or `OperationallyBlocked` at it, with no score, §16.9 and §50.2) does not by itself fire the kill, whose trigger is
   the transfer; its disposition and reason enter the module state record unchanged. **FW-30.06:** the UA-60 record
--- notes before
+++ notes after
@@ -6 +6,2 @@
 R5 cc_p9: FW-30.09's missing-registration outcome (Pending/OperationallyBlocked) and its carried reason were not in the FW-30.09 input; Inputs and a unit test carry them; one acceptance item
+beads PRP: PRP-033
```

### PRP-033 FW-30.11 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -65,4 +65,4 @@
 evidence, the G-RUNG-62 gate record (deferred arms listed, never `PASS`; FW-30.09's discrimination disposition and
-reason carried, an unregistered design `Pending` or `OperationallyBlocked` with no score, kept apart from the held-out
-transfer record) and the KILL-RUNG-60 record are written with their three-field status, the defaults in force are
+reason carried, an unregistered design or adequacy check `Pending` before M4 or `OperationallyBlocked` at the M4 exit
+with no score (§16.9, §50.2, §56.6), kept apart from the held-out transfer record) and the KILL-RUNG-60 record are written with their three-field status, the defaults in force are
 listed, and the epic's close reason names the tests, records and log digests.
--- notes before
+++ notes after
@@ -6 +6,2 @@
 R5 cc_p9: the missing-registration rule reached step 2 and item 2 only; failure row, summary log fields and Done when now carry it; step 2's stale 'full-history energy balance' now the current cell; one superseding acceptance item for item 2's run-together text
+beads PRP: PRP-033
```

### PRP-034 FW-28.08 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -15,4 +15,4 @@
 comparator is the cheaper null: the best in-family single-temperature card at the nearest measured temperature
-(R∅ for this slot) [U: how "best" is chosen; default the in-family single-temperature card with the lowest held-out
-error on the non-held-out temperatures, chosen before the held-out temperature is opened]. The provider's validity
+(R∅ for this slot, selected by a predeclared statistic on discovery-side temperatures and sealed before held-out
+access, §20.4). The provider's validity
 and its utility are kept apart (§12.5): this arm records the `UtilityComparison` beside the held-out error.
@@ -38,4 +38,3 @@
    with the tolerance fixed and recorded before the seal opens; "beats" means a strictly smaller error than R∅].
-   The R∅ comparator is selected by a statistic predeclared before the seal opens [U: §20.4 names R∅ only as "the
-   best in-family single-temperature cards"; fail-closed default]: the GF-61 error on the discovery-side,
+   The R∅ comparator is selected and sealed before holdout access (§20.4) using a predeclared discovery statistic: the GF-61 error on the discovery-side,
    non-held-out temperatures only. If the selection uses internal validation, its split is named (fit on all but one
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: cc_f5's comparator-selection text reached step 3, a property test and item 5 only and cited a review id; now marked the [U] default it is (§20.4 does not state it), carried to a failure row, log fields, failing print, Done when and evidence; no-runner, no-dataset, out-of-hull and shelved rows gain unit tests; one acceptance item
+beads PRP: PRP-034
```

### PRP-027 BD-004.03 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -50,4 +50,5 @@
    encoding, domain record `fchem-deps-clone-v1`), and record the commit and
-   hash. BD-181 writes the revisions with their reasons to `upstream.lock`, and BD-020 checks the clones against it.
-   Building FrankenSim's xtask in the clone and recording the sibling revisions in `upstream.lock` are BD-181's
+   hash. BD-181 writes each revision, its reason and the tracked-file hash to `upstream.lock` (§32.5, §41.5).
+   BD-020 checks the clones against the recorded revisions.
+   Building FrankenSim's xtask in the clone and recording the sibling revisions and hashes in `upstream.lock` are BD-181's
    (§32.5; OPEN-DATA-10), not this child's.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: step 4's sibling hash names deps_clone_blake3 in §41.5's hash input encoding, replacing the stale '[U] default' (wording)
+beads PRP: PRP-027
```

### PRP-028 BD-180.09 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -27,3 +27,3 @@
    `FW-NN.NN` children that take no BD id). The minting maps each forward child of every row it mints to its new
-   BD bead, recorded in the minted table (`planning/beads/DECOMPOSE_BRIEF.md`, forward work, "BD ids"). No forward
+   BD bead, recorded in the minted table (§56.6; `planning/beads/DECOMPOSE_BRIEF.md`, forward work, "BD ids"). No forward
    child of a minted row is left unmapped or mapped to two beads, and no minted bead duplicates an unmapped forward
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: steps carry acceptance items 1-2's ordering, §56.6 opening conditions, gym downward edge (§44.3) and BD-606 host wiring; new step 3 maps each forward child of a minted row to its new BD bead (DECOMPOSE_BRIEF, BD ids) with a test, failure row, Done when and evidence
+beads PRP: PRP-028
```

### PRP-010 BD-034.01 tracker edit

Handoff: ROUND_6_agy_p3.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p5: unit test reads charge as the §13.2 grammar writes it (sign first): SO4-2 is sulfate(2-); SO42- and [Cu(NH3)4]2+ assert their grammar-literal parses
+beads PRP: PRP-010
```

### PRP-049 BD-550.01 tracker edit

Handoff: ROUND_6_cc_p10.

```diff
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 cc_p10: Purpose carries live §47.3's restored recorded-attribution clause (superseding acceptance item); round-trip property names a seeded generator (one item); Inputs name BD-052.01-.04
+beads PRP: PRP-049
```

### PRP-050 FW-01.09 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- title before
+++ title after
@@ -1 +1 @@
-FW-01.09 Run the G-RUNG-05 arm CG2-08: cross-code MD against RadonPy PI1070
+FW-01.09 Run the M3 tier gate CG2-08: cross-code MD against RadonPy PI1070
--- description before
+++ description after
@@ -1,2 +1,2 @@
-# FW-01.09 Run the G-RUNG-05 arm CG2-08: cross-code MD against RadonPy PI1070
+# FW-01.09 Run the M3 tier gate CG2-08: cross-code MD against RadonPy PI1070
 
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: c_p and k are compared, not deferred, since §17.1 now computes them (D1P-040); the stale deferral and proposal text removed; Inputs and Done when carry §17.1's sampler-record rule as FW-01.08 does; one superseding acceptance item appended
+beads PRP: PRP-050
```

### PRP-015 FW-38.11 tracker dependency

FW-38.10 is the later virtual arm. Its edge stays on the FW-38 close-out and the live evidence is cited by the M4 assembler.

```diff
- [('fc-bd-175-zoev', 'blocks'), ('fc-fw-38-qjgm', 'parent-child'), ('fc-fw-38-qjgm.10', 'blocks'), ('fc-fw-38-qjgm.3', 'blocks'), ('fc-fw-38-qjgm.6', 'blocks'), ('fc-fw-38-qjgm.8', 'blocks'), ('fc-fw-38-qjgm.9', 'blocks')]
+ [('fc-bd-175-zoev', 'blocks'), ('fc-fw-38-qjgm', 'parent-child'), ('fc-fw-38-qjgm.3', 'blocks'), ('fc-fw-38-qjgm.6', 'blocks'), ('fc-fw-38-qjgm.8', 'blocks'), ('fc-fw-38-qjgm.9', 'blocks')]
```

### PRP-033 FW-30.09 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -20,6 +20,4 @@
 row add the conclusion: `Inconclusive` unless a registered conclusion rule applies. The thresholds are sealed before
-any PROT-TACK-60 holdout is opened and the adequacy check is preregistered (§16.9, §50.2), but the plan names no
-outcome for a design still unregistered at access, so this child blocks access and scoring then ([U] default,
-fail-closed: `Pending` before the cut and `OperationallyBlocked` at it, the cut being the M4 exit, KILL-RUNG-60's
-date).
+any PROT-TACK-60 holdout is opened. An unregistered design or adequacy check blocks access and scoring
+(§16.9, §50.2, §56.6): `Pending` before the M4 exit and `OperationallyBlocked` at it.
 
--- notes before
+++ notes after
@@ -6 +6,2 @@
 R5 cc_p9: parent clause and Purpose still quoted the pre-amendment Indeterminate cell and §16.9 row (both now amended) and called it residue; now the current text; the missing-registration Pending/OperationallyBlocked rule marked the [U] default it is (the cut = M4 exit); Done when folded into one paragraph; late-seal unit test, log fields and failing print added; one acceptance item
+beads PRP: PRP-033
```

### PRP-012 FW-19.01 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -13,3 +13,3 @@
 `FCHEM-RUNG-PROCESS-SPATIAL`"; its resolution is "An ADR naming the consumer (J-A slab or coupon rise), the journey
-step and the ratchet count (≤ 12)"; it "blocks the M3 1-D row" (§53.1). §46.1: "science jobs beyond construction
+step and the `Describe` manifest entry (operation id, schema version, units, domain), with the control-verb count unchanged"; it "blocks the M3 1-D row" (§53.1). §46.1: "science jobs beyond construction
 bounds, including the worker, refuse `FCHEM-SUB-HOST-UNQUALIFIED` without an eligible science runner (KILL-SUB-03)",
@@ -28,3 +28,4 @@
 1. Record OPEN-RUNG-40's ADR: its consumer (J-A slab or coupon rise, or the J-B film), its journey step and the
-   ratchet count it names (≤ 12; §53.1). Per §20A.5, §43.6, OPEN-RUNG-40 and §56.6 row 19 (beads D1, D1P-054), the
+   `Describe` manifest entry it names (operation id, schema version, units, domain), and verify that the control-verb
+   count is unchanged (§53.1, §43.6; INV-SUB-06). Per §20A.5, §43.6, OPEN-RUNG-40 and §56.6 row 19 (beads D1, D1P-054), the
    1-D path lowers strictly as one new `Describe`-declared worker capability operation under §43.6's seven control
@@ -80,3 +81,3 @@
 ## Done when
-The ADR's consumer, journey step, capability operation (never a new frame kind) and ratchet count, the worker's
+The ADR's consumer, journey step, capability manifest entry (never a new frame kind) and evidence that the control-verb count is unchanged, the worker's
 admission, the runner's qualification, the M2 records and the untouched-cluster count are recorded; the row is
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Supersedes item 2's run-on text ("is not accepted Distinguish"): without the ADR the row is not opened and OPEN-RUNG-40's default stands; with the ADR and no admitted worker on a BD-606-qualified runner the row opens for capability declarations and non-runner self-checks, every live worker measurement Unavailable, never a worker pass; scheduling on an unqualified host refuses FCHEM-SUB-HOST-UNQUALIFIED (§46.1) and continuum evaluation on a qualified runner with the worker unadmitted refuses FCHEM-WK-NOT-ADMITTED (§43.4), each planted case asserted; an ADR naming no consumer or journey step, a count above 12, or a new FCHEMWK frame kind is not accepted
+- [ ] Supersedes the old OPEN-RUNG-40 ADR ratchet-count wording. Record the consumer, journey step and Describe manifest entry (operation id, schema version, units, domain). The control-verb count remains unchanged (§20A.5, §20A.7, §53.1).
--- notes before
+++ notes after
@@ -7 +7,2 @@
 R5 cc_p9: recheck after cod_f3 (M1): the two over-width failure rows shortened with their codes in code spans; step 5 and Done when now carry the split refusals (unqualified host FCHEM-SUB-HOST-UNQUALIFIED, §46.1; unadmitted worker FCHEM-WK-NOT-ADMITTED, §43.4); stale 'the epic quotes the earlier cell' and a review tag removed; property paragraph reflowed; one acceptance item superseding item 2's run-on
+beads PRP: PRP-012
```

### PRP-012 FW-19.11 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -27,3 +27,3 @@
 4. Record the rows fed: G-RUNG-491's §50.2 row ("`UniformTSpatialSpecies` arm M3"), G-RUNG-41's and G-RUNG-40's,
-   OPEN-RUNG-40's resolution, the ratchet count, and the record FW-22 and FW-34 cite when FW-19 closes.
+   OPEN-RUNG-40's resolution and `Describe` manifest entry with unchanged control-verb count, and the record FW-22 and FW-34 cite when FW-19 closes.
 5. Assemble the evidence and write the close reason.
@@ -56,3 +56,3 @@
 listed `Unavailable` with owner and trigger; G-RUNG-40's spatial rescoring is cited as sealed, unmeasured or
-`Unavailable`; the §50.2 rows, OPEN-RUNG-40's resolution, the ratchet count and the cited record are recorded.
+`Unavailable`; the §50.2 rows, OPEN-RUNG-40's resolution and `Describe` manifest entry, the unchanged control-verb count and the cited record are recorded.
 
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Close reason specific to FW-19 cites each sibling's evidence and no gate before its record exists (§56.0 rule 1; CGR-08, PD-59)
+- [ ] Supersedes the ratchet-count wording: the close-out records OPEN-RUNG-40’s Describe manifest entry, its operation id, schema version, units and domain, and proof that the control-verb count did not change.
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p4: E2E now says what a failing check prints (sibling, arm, expected and actual, missing item)
+beads PRP: PRP-012
```

### PRP-031 FW-10.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -23,3 +23,4 @@
   before SRM-MLIP; row 5's ADR-063 modules whose kill is due at this exit are this record's (step 2; §37.5 row 5).
-- **BD-139**: the month-6 owner rulings, including OPEN-OWN-08 (24 or 36 months).
+- **BD-139**: the month-6 OPEN-OWN-08 ruling and, when it sets 24 months, the branch manifest from BD-139.05.
+  Cite its digest and read its applicable M5/M6 kill list (§54.10, §56.7 item 5).
 - **BD-175**: the §54.9 portfolio record and module table.
--- acceptance before
+++ acceptance after
@@ -10 +10,2 @@
 - [ ] FW-10.10 decides KILL-DUR-61, KILL-RUNG-150 and KILL-GYM-150…152 at month 24. Cite available FW-35.06, FW-36.09 and FW-38.11 evidence digests without waiting. Preserve §51.1 predicates, typed dispositions, fallbacks, re-open triggers and the §54.9 entries. A missing receipt or unset comfort tolerance never becomes a measured miss.
+- [ ] Under the 24-month cap cite BD-139.05’s manifest digest and reconcile each listed kill with the evidence available at M4. BD-143 remains the D-003 freeze manifest.
--- notes before
+++ notes after
@@ -12 +12,2 @@
 beads PRP: PRP-015
+beads PRP: PRP-031
```

### cc_p7 Q#15 FW-26.01 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -38,10 +38,6 @@
 ## Inputs
-- **Opening precondition (check first):** BD-553 closed (portable evidence bundle v1 and `xtask bundle-check`), and
-  the SR3 row open (BD-120 closed with G-RUNG-07 passed, BET-09). Both bind through the epic's containment; this
-  child needs only BD-553's bundle format, so it may be drafted once BD-553 is closed but records nothing as final
-  before the row opens. If BD-120 closed in its no-runner or KILL-RUNG-04 `UNMEASURED-KILLED` form, the SR3 row is
-  not open and the epic stays gated (ADR-015), never closed as dropped.
-  The amended Opens-on (§56.6 row 26, D1P-058) also needs an engine, checked first as well: "`fchem-rung-md` (§56.6
-  row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads
-  D1)". [U: the amended cell no longer says "the SR3 row open"; default: that check stays, fail-closed.]
+- **Opening precondition (check first):** BD-553 closed and either the row 1 `fchem-rung-md` engine is open
+  (G-RUNG-07/BET-09 passed), or the probe engine is live and its samplers passed BD-402 (BD-120, OPEN-RUNG-17).
+  If neither engine qualifies, the row stays gated. The gas-phase leg is `Unavailable` when it exceeds RULE 1.1.
+  Bundle drafting may start after BD-553 closes, with no final record before the row opens.
 - **BD-553**: `planning/evidence-bundle/v1/` and `xtask bundle-check`; each entry holds a locator, command,
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] JSON-lines log digest; close reason specific to this child (CGR-08)
+- [ ] Supersedes any unconditional SR3 opening requirement. BD-553 must close, with either row 1 open (G-RUNG-07/BET-09 passed) or the live BD-402-passing probe engine available. The gas leg is Unavailable if it exceeds RULE 1.1 (§56.6 row 26, D1P-058).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads PRP: PRP-040
+beads PRP: cc_p7 Q#15
```

### cc_p7 Q#15 FW-26.02 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -17,7 +17,5 @@
 ## Inputs
-- **Opening precondition (check first):** BD-553 closed and the SR3 row open (BD-120 closed with G-RUNG-07 passed,
-  BET-09); otherwise this child stays open and the epic stays gated (ADR-015).
-  The amended Opens-on (§56.6 row 26, D1P-058) also needs an engine, checked first as well: "`fchem-rung-md` (§56.6
-  row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads
-  D1)". [U: the amended cell no longer says "the SR3 row open"; default: that check stays, fail-closed.]
+- **Opening precondition (check first):** BD-553 closed and either the row 1 `fchem-rung-md` engine is open
+  (G-RUNG-07/BET-09 passed), or the probe engine is live and its samplers passed BD-402 (BD-120, OPEN-RUNG-17).
+  If neither engine qualifies, the row stays gated. The gas-phase leg is `Unavailable` when it exceeds RULE 1.1.
 - **FW-26.01**: each system's licence and the OpenFF Evaluator workflow-schema check, which constrain which external
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Close reason specific to this child (CGR-08)
+- [ ] Supersedes any unconditional SR3 opening requirement. BD-553 must close, with either row 1 open (G-RUNG-07/BET-09 passed) or the live BD-402-passing probe engine available. The gas leg is Unavailable if it exceeds RULE 1.1 (§56.6 row 26, D1P-058).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads PRP: PRP-040
+beads PRP: cc_p7 Q#15
```

### cc_p7 Q#15 FW-26.03 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -17,7 +17,5 @@
 ## Inputs
-- **Opening precondition (check first):** BD-553 closed and the SR3 row open (BD-120 closed with G-RUNG-07 passed,
-  BET-09); otherwise this child stays open.
-  The amended Opens-on (§56.6 row 26, D1P-058) also needs an engine, checked first as well: "`fchem-rung-md` (§56.6
-  row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads
-  D1)". [U: the amended cell no longer says "the SR3 row open"; default: that check stays, fail-closed.]
+- **Opening precondition (check first):** BD-553 closed and either the row 1 `fchem-rung-md` engine is open
+  (G-RUNG-07/BET-09 passed), or the probe engine is live and its samplers passed BD-402 (BD-120, OPEN-RUNG-17).
+  If neither engine qualifies, the row stays gated. The gas-phase leg is `Unavailable` when it exceeds RULE 1.1.
 - **FW-26.02**: the frozen workflow spec and its digest.
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Close reason specific to this child (CGR-08)
+- [ ] Supersedes any unconditional SR3 opening requirement. BD-553 must close, with either row 1 open (G-RUNG-07/BET-09 passed) or the live BD-402-passing probe engine available. The gas leg is Unavailable if it exceeds RULE 1.1 (§56.6 row 26, D1P-058).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads PRP: PRP-040
+beads PRP: cc_p7 Q#15
```

### cc_p7 Q#15 FW-26.04 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -16,6 +16,5 @@
 ## Inputs
-- **Opening precondition (check first):** BD-553 closed and the SR3 row open (BD-120 closed with G-RUNG-07 passed,
-  BET-09). If BD-120 closed in its no-runner form or with KILL-RUNG-04 `UNMEASURED-KILLED`, the row is not open and
-  this child stays open (ADR-015). The amended Opens-on (§56.6 row 26, D1P-058) also needs the engine below. [U: the
-  amended cell no longer says "the SR3 row open"; default: that check stays, fail-closed.]
+- **Opening precondition (check first):** BD-553 closed and either the row 1 `fchem-rung-md` engine is open
+  (G-RUNG-07/BET-09 passed), or the probe engine is live and its samplers passed BD-402 (BD-120, OPEN-RUNG-17).
+  If neither engine qualifies, the row stays gated. The gas-phase leg is `Unavailable` when it exceeds RULE 1.1.
 - **FW-26.02**: the frozen workflow spec and its digest.
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] The engine used is recorded as `fchem-rung-md` (FW-01) or the live BD-402-passing probe engine (BD-120), per §56.6 row 26's amended Opens-on (D1P-058); neither leaves this child open; a gas-phase leg exceeding RULE 1.1 is `Unavailable` with its reason
+- [ ] Supersedes any unconditional SR3 opening requirement. BD-553 must close, with either row 1 open (G-RUNG-07/BET-09 passed) or the live BD-402-passing probe engine available. The gas leg is Unavailable if it exceeds RULE 1.1 (§56.6 row 26, D1P-058).
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R4 cc_p7: engine bullet and step 2 (D1 integration text) had an unclosed bracket and parenthesis; rewritten once, quoting row 26's amended Opens-on (D1P-058); SR3-row check kept as [U] fail-closed default; one acceptance item
+beads PRP: cc_p7 Q#15
```

### cc_p7 Q#15 FW-26.05 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -25,7 +25,5 @@
 ## Inputs
-- **Opening precondition (check first):** BD-553 closed and the SR3 row open (BD-120 closed with G-RUNG-07 passed,
-  BET-09).
-  The amended Opens-on (§56.6 row 26, D1P-058) also needs an engine, checked first as well: "`fchem-rung-md` (§56.6
-  row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads
-  D1)". [U: the amended cell no longer says "the SR3 row open"; default: that check stays, fail-closed.]
+- **Opening precondition (check first):** BD-553 closed and either the row 1 `fchem-rung-md` engine is open
+  (G-RUNG-07/BET-09 passed), or the probe engine is live and its samplers passed BD-402 (BD-120, OPEN-RUNG-17).
+  If neither engine qualifies, the row stays gated. The gas-phase leg is `Unavailable` when it exceeds RULE 1.1.
 - **FW-26.01**: the precedent cell checks and proposed values.
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Close reason specific to this child (CGR-08)
+- [ ] Supersedes any unconditional SR3 opening requirement. BD-553 must close, with either row 1 open (G-RUNG-07/BET-09 passed) or the live BD-402-passing probe engine available. The gas leg is Unavailable if it exceeds RULE 1.1 (§56.6 row 26, D1P-058).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads PRP: PRP-040
+beads PRP: cc_p7 Q#15
```

### cc_p7 Q#15 FW-26.06 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -14,7 +14,5 @@
 ## Inputs
-- **Opening precondition (check first):** BD-553 closed and the SR3 row open (BD-120 closed with G-RUNG-07 passed,
-  BET-09).
-  The amended Opens-on (§56.6 row 26, D1P-058) also needs an engine, checked first as well: "`fchem-rung-md` (§56.6
-  row 1) or the live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1; beads
-  D1)". [U: the amended cell no longer says "the SR3 row open"; default: that check stays, fail-closed.]
+- **Opening precondition (check first):** BD-553 closed and either the row 1 `fchem-rung-md` engine is open
+  (G-RUNG-07/BET-09 passed), or the probe engine is live and its samplers passed BD-402 (BD-120, OPEN-RUNG-17).
+  If neither engine qualifies, the row stays gated. The gas-phase leg is `Unavailable` when it exceeds RULE 1.1.
 - **FW-26.01 to FW-26.05**: precedent checks, the frozen spec, both runs, the comparison report and the arm records.
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Close reason specific to FW-26 (CGR-08)
+- [ ] Supersedes any unconditional SR3 opening requirement. BD-553 must close, with either row 1 open (G-RUNG-07/BET-09 passed) or the live BD-402-passing probe engine available. The gas leg is Unavailable if it exceeds RULE 1.1 (§56.6 row 26, D1P-058).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: Inputs add row 26's amended Opens-on engine clause (D1P-058) as a first check; SR3-row check kept as [U] fail-closed default
+beads PRP: cc_p7 Q#15
```

### cc_p7 Q#15 FW-26 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -44,5 +44,4 @@
   `Unavailable` if it exceeds RULE 1.1; beads D1)" (D1P-058): the epic's BD-120 edge; FW-26.04 (its engine, its
-  BD-120 receipt and samplers, and the gas-phase leg's `Unavailable` form), checked first in every child. The pre-D1
-  cell's "the SR3 row open (BD-120)" (BD-120 closed with G-RUNG-07 passed) stays in every child's Inputs as a [U]
-  fail-closed default (round 4 Question 15).
+  BD-120 receipt and samplers, and the gas-phase leg's `Unavailable` form), checked first in every child. Row 1 requires G-RUNG-07/BET-09 passed. The probe branch requires the live
+  BD-402-passing engine, with no additional G-RUNG-07 pass requirement.
 - Closes on: "G-CLM-90": FW-26.05 (arms and report), FW-26.06 (record).
--- acceptance before
+++ acceptance after
@@ -0,0 +1 @@
+- [ ] Opening is BD-553 plus either the open row 1 engine or the live BD-402-passing probe engine (§56.6 row 26).
--- notes before
+++ notes after
@@ -5 +5,2 @@
 beads PRP: PRP-007
+beads PRP: cc_p7 Q#15
```

### cc_p9 Q#6 FW-25.05 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -24,2 +24,5 @@
 ## Design and steps
+The unregistered-input cut for this workbench arm is the decision date of its gate (the §51.1 kill date or
+its registered tranche end). Under a 24-month cap, use §54.10 for incomplete arms.
+
 1. Freeze the design in M4 (OPEN-OWN-41's "Yes" branch): one population, one protocol, the preregistered effect and
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] G-CLM-40's first-session success alone leaves FCHEM-CLM-PERCEPTION-UNQUALIFIED in force when transfer misses. Reusing a participant or specimen fails the transfer design; the honest two-session rehearsal checks the predicate without awarding a claim.
+- [ ] Supersedes the implicit M4 date in the unregistered-criterion item. Record Pending before this arm’s gate decision date (§51.1 kill date or tranche end), OperationallyBlocked at that date if it remains unregistered, and retain the §54.10 cap rule.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 cod_p5: Exercise the transfer session as an independent prerequisite for perception qualification (G-CLM-40, INV-CLM-40).
+beads PRP: cc_p9 Q#6
```

### cc_p9 Q#6 FW-25.07 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -24,2 +24,5 @@
 ## Design and steps
+The unregistered-input cut for this false-transfer arm is the decision date of its gate (the §51.1 kill date or
+its registered tranche end). Under a 24-month cap, use §54.10 for incomplete arms.
+
 1. Freeze the pre-analysis plan (utility statistic, false-transfer bound, effect) before any held-out family's
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] An unset preregistered value (effect, power or bound) blocks outcome access and scoring: Pending before the cut, OperationallyBlocked at it, never CriterionNotMet; a measured failure against the registered value records CriterionNotMet; both cases tested separately (§54.0 rule 7)
+- [ ] Supersedes the implicit M4 date in the unregistered-criterion item. Record Pending before this arm’s gate decision date (§51.1 kill date or tranche end), OperationallyBlocked at that date if it remains unregistered, and retain the §54.10 cap rule.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: the unset false-transfer bound state (step 1, unit test, acceptance item 4) now also in the failure table and Done when (§54.0 rule 7); the [U] default cites §54.0 rule 7
+beads PRP: cc_p9 Q#6
```

### cc_p9 Q#6 FW-25.11 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -27,2 +27,5 @@
 ## Design and steps
+The unregistered-input cut for this scored lane arm is the decision date of its gate (the §51.1 kill date or
+its registered tranche end). Under a 24-month cap, use §54.10 for incomplete arms.
+
 1. Freeze the pre-analysis plan before the first outcome release: cumulative regret and cumulative cost, the declared
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] An unset preregistered value (effect, power or bound) blocks outcome access and scoring: Pending before the cut, OperationallyBlocked at it, never CriterionNotMet; a measured failure against the registered value records CriterionNotMet; both cases tested separately (§54.0 rule 7)
+- [ ] Supersedes the implicit M4 date in the unregistered-criterion item. Record Pending before this arm’s gate decision date (§51.1 kill date or tranche end), OperationallyBlocked at that date if it remains unregistered, and retain the §54.10 cap rule.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: the unset effect state (step 1, unit test, acceptance item 4) now also in the failure table and Done when (§54.0 rule 7); the [U] default cites §54.0 rule 7
+beads PRP: cc_p9 Q#6
```

### cc_p1 Q#3 BD-130.04 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -41,4 +41,3 @@
    depth is comparable to cell size (C111, C112), is flagged `out-of-domain`; without a measured transient near 1 s
-   it is refused below the validated contact time. The plan names no refusal code for this [U]; default: the point
-   carries the `out-of-domain` flag and is not scored.
+   it refuses `FCHEM-PROT-SCALE-SEPARATION` (§38.7, §29.6). The point is `out-of-domain` and unscored.
 6. The claim is ER-E0: `J0-touch` scores the contact transient and latent capacity as separate ER-E0 claims, so a
@@ -60,3 +59,3 @@
   single-number effusivity fails the check (§38.4).
-- Near-1 s domain: an early time below the validated contact time is flagged `out-of-domain` and gets no score,
+- Near-1 s domain: an early time below the validated contact time refuses `FCHEM-PROT-SCALE-SEPARATION`, is flagged `out-of-domain` and gets no score,
   while the declared early times above it are scored.
@@ -82,3 +81,3 @@
 | An `unstated` input (real-anchor) | `NoClaim` |
-| An early time below the validated contact time (near 1 s; C111, C112) | Flagged `out-of-domain`; not scored (no code in the plan [U]) |
+| An early time below the validated contact time (near 1 s; C111, C112) | `FCHEM-PROT-SCALE-SEPARATION`; flagged `out-of-domain` and unscored |
 
--- acceptance before
+++ acceptance after
@@ -7 +7,2 @@
 - [ ] Refusal pass-through test passes: with stage 5 Refused(FCHEM-WK-NOT-ADMITTED) (pre-G-WK-01, and the KILL-WK-03 form including no-runner), this stage reports no score or margin, carries the refusal, and the journey stays green
+- [ ] Supersedes the untyped near-1 s refusal. Test `FCHEM-PROT-SCALE-SEPARATION` below the validated contact time (§38.7, §29.6), with the point marked out-of-domain and unscored.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p6: gains a refusal pass-through test on BD-130.02 pre-G-WK-01 and KILL-WK-03 fixtures (its FCHEM-WK-NOT-ADMITTED failure row was untested)
+beads PRP: cc_p1 Q#3
```

### PRP-027 BD-181.05 tracker edit

Handoff: ROUND_6_agy_p3.

```diff
--- description before
+++ description after
@@ -10,3 +10,3 @@
 `upstream.lock` (§32.5) holds the FrankenSim rev, per consumed pack `(pack_id, compiled content hash)`, and now the
-xtask binary's BLAKE3 and each sibling revision with its reason. `fchem-pack` itself is BD-052's; this child writes
+xtask binary's BLAKE3 and each sibling's revision, reason and §41.5 tracked-file hash. `fchem-pack` itself is BD-052's; this child writes
 only the entries the smoke test owns.
@@ -18,4 +18,4 @@
 ## Design and steps
-1. Write (or create) `upstream.lock` with the FrankenSim rev, the xtask binary's BLAKE3 and each sibling revision with
-   its reason. The file's location and format are not fixed by the plan [U; default the repository root beside
+1. Write (or create) `upstream.lock` with the FrankenSim rev, the xtask binary's BLAKE3 and each sibling's revision,
+   reason and tracked-file hash (§32.5, §41.5). The file's location and format are not fixed by the plan [U; default the repository root beside
    `franken-stack.lock`, TOML].
@@ -33,3 +33,3 @@
 ### End-to-end and logging
-- Lock check: BLAKE3 equals the built binary; revisions equal BD-181.01's record.
+- Lock check: BLAKE3 equals the built binary; the revision and §41.5 tracked-file hash of each sibling equal BD-181.01's record.
 - Logging: one JSON line (`bead` `BD-181.05`, `journey` null, `stage` `xtask-smoke/upstream-lock`, `outcome`). A
@@ -48,3 +48,3 @@
 ## Done when
-`upstream.lock` carries the FrankenSim rev, the binary BLAKE3 and every sibling revision with its reason; the lock
+`upstream.lock` carries the FrankenSim rev, the binary BLAKE3 and every sibling's revision, reason and tracked-file hash; the lock
 check passes.
@@ -52,3 +52,3 @@
 ## Evidence required to close
-- `upstream.lock` with the binary BLAKE3 and sibling revisions and reasons.
+- `upstream.lock` with the binary BLAKE3 and sibling revisions, reasons and tracked-file hashes.
 - A close reason specific to this child (CGR-08).
--- acceptance before
+++ acceptance after
@@ -3 +3,2 @@
 - [ ] Close reason specific to this child (CGR-08)
+- [ ] The lock contains each sibling's revision, reason and tracked-file hash. Recompute the hash using §41.5's file pairs and domain over that sibling's tracked files and verify it against BD-181.01’s record (§32.5).
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p2: e2e section lists the full §56.0 field set
+beads PRP: PRP-027
```

### PRP-027 BD-181.07 tracker edit

Handoff: ROUND_6_agy_p3.

```diff
--- description before
+++ description after
@@ -51,3 +51,3 @@
 ## Evidence required to close
-The JSON-lines build log; `upstream.lock` with the binary BLAKE3 and sibling revisions and reasons; the
+The JSON-lines build log; `upstream.lock` with the binary BLAKE3 and sibling revisions, reasons and §41.5 tracked-file hashes; the
 external-manifest compile output; both planted controls failing and the honest runs passing; the OPEN-DATA-10 ADR or
--- acceptance before
+++ acceptance after
@@ -3 +3,2 @@
 - [ ] BD-181's close reason names the build log, upstream.lock and the OPEN-DATA-10 record (§56.0 rule 1; CGR-08)
+- [ ] At close-out rehash each sibling using §41.5 and verify the hash and revision from upstream.lock (§32.5); preserve the original control and compile records.
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p2: e2e section lists the full §56.0 field set
+beads PRP: PRP-027
```

### PRP-029 BD-500.02 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -29,5 +29,4 @@
    `Fdx { family: FamilyId, gamma: Prob, alpha: TestAlpha }` ("P(false fraction > γ) ≤ α") and
-   `PerClaim{ claim: ClaimDigest, alpha: TestAlpha, use: UseRiskContract }` ("one explicitly justified per-use
-   risk"). [U: §10.5 names the `PerClaim` field `use`, a Rust keyword; default: the field is `use_contract`, as
-   acceptance item 1 has it.]
+   `PerClaim{ claim: ClaimDigest, alpha: TestAlpha, use_contract: UseRiskContract }` (one explicitly justified
+   per-use risk, §10.5).
 2. Bind the fingerprint into every `AdmissionPolicy` and family registration.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: step 1 states §10.5's four variants ([U] on the PerClaim field named 'use', a Rust keyword); step 4 adds the CG5-01 Determinism-class rows for serialization, fingerprint and guard to fchem-claim/CONTRACT.md (parent budget line and evidence item), with a check-contracts read-back test; BD-022 input
+beads PRP: PRP-029
```

### PRP-048 BD-500.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -22,5 +22,4 @@
 ## Design and steps
-1. Register `GateId::GClm80` with four `LivenessPair`s, one per row below, and its `GateKind`: INV-VV-80, "every
-   gate in the register declares its `GateKind`" (§48.2). [U: kind; default `DeterministicInvariant`, because §10.5's
-   count column for G-CLM-80 reads "No count: a type check plus the planted pair".]
+1. Read `GateId::GClm80`'s `GateKind` from BD-505 (§48.2). Register its four `LivenessPair`s and keep §10.5's
+   type check plus planted-pair oracle, with no stochastic count.
 2. Run each pair; record the G-CLM-80 gate record.
@@ -67,3 +66,3 @@
 Every planted arm fails and every honest arm passes, both directions live via rch, with the G-CLM-80 gate record;
-the gate declares its `GateKind`, and both owning crates' `CONTRACT.md` conformance lists name G-CLM-80, accepted
+the gate reads its `GateKind` from BD-505, and both owning crates' `CONTRACT.md` conformance lists name G-CLM-80, accepted
 by `check-contracts`.
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] GateId::GClm80 declares its GateKind (INV-VV-80; [U] default DeterministicInvariant) and reads it back; G-CLM-80 is listed with PD-182 and its four pair-test names in the fchem-vv and fchem-claim CONTRACT.md conformance lists (§48.2; §50.2 owners), accepted by check-contracts with a read-back test of each entry; both diffs cited in the evidence
+- [ ] Supersedes any instruction to declare this existing register gate’s kind in this bead. Read it from BD-505’s declaration and verify it in the register (§48.2, INV-VV-80). Retain the arm oracles and conformance checks.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p8: declares G-CLM-80's GateKind (INV-VV-80, §48.2; [U] DeterministicInvariant per §10.5's count column) and adds the G-CLM-80 entry (PD-182, test names) to the fchem-vv and fchem-claim CONTRACT.md conformance lists (§48.2, §50.2 owners), with check-contracts read-back tests; BD-505 and BD-022 inputs; crate:fchem-claim label
+beads PRP: PRP-048
```

### PRP-048 BD-309.08 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -29,4 +29,5 @@
    logged-history assay count (BD-309.07, `FCHEM-GYM-PANEL-INCOMPLETE`). §48.2: "Gates live in the crate under test
-   (`tests/` plus the `CONTRACT.md` conformance list)". [U: the entry's form; default one line per arm under a
-   G-GYM-40 design-freeze entry; the scored arms (r) and (p) are not listed here, since they run at M3 and M4.]
+   (`tests/` plus the `CONTRACT.md` conformance list)". The entry is per arm under §48.2. Read the register's
+   existing `GateKind` from BD-505. Any gate registered later for the M3 (r) or M4 (p) scored arms declares its kind
+   in the registering PR. Keep those scored-arm entries with their running beads.
 
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] Supersedes the previous item's arm list, which paired two arms with the wrong children: the G-GYM-40 design-freeze entry lists shared-cluster digest adoption (BD-309.03), calibration/holdout overlap (BD-309.04), budget/policy parity (BD-309.06) and logged-history assay count (BD-309.07); the rest of that item stands
+- [ ] Read the existing register GateKind from BD-505. If a scored-arm gate is registered after BD-505, its registering PR declares the kind per §48.2.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: replaced bare 'None.' under Property and metamorphic with 'None, because ...' (DECOMPOSE_BRIEF; wording only)
+beads PRP: PRP-048
```

### PRP-044 BD-155.03 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -43,4 +43,5 @@
    `NotApplicable` or `Superseded` (§54.0 rule 7). The portfolio action is "exactly one of `Continue`, `Stop`,
-   `Shelve` or `Reopen` with its stated conditions, chosen by the registered decision policy" (§54.0 rule 7), so the
-   record type holds all four even where K1 uses two.
+   `Shelve` or `Reopen` with its stated conditions" (§54.0 rule 7). Use the registered policy, or KILL-RUNG-01’s
+   §51.1 fallback where none is registered. The four-variant type stays, with `Stop` when K1 fires and `Continue`
+   otherwise.
 3. Attach the scope (tested family and observables), the SR3 envelope statement, the next discriminating action, the
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added seeded generator, seed in inputs, case count [U] and failing-seed print to EvidenceOfNoMaterialBenefit property; acceptance item appended
+beads PRP: PRP-044
```

### PRP-044 BD-166.05 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -30,4 +30,4 @@
    Portfolio action: "exactly one of `Continue`, `Stop`, `Shelve` or `Reopen` with its stated conditions, chosen by
-   the registered decision policy" [U: the plan registers no decision policy for KILL-DUR-01; default: the record
-   names the policy that chose the action and is refused with the field empty].
+   the registered decision policy" (§54.0 rule 7). When none is registered, use KILL-DUR-01’s §51.1 fallback when
+   the kill fires and `Continue` when it does not. Name the governing policy and refuse an empty action field.
 4. §51.0: "A completed audit with zero eligible opportunities is recorded apart from missing evidence and from a
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: KILL-DUR-01 record carries §54.0 rule 7's scope and three fields (PASS CriterionMet, MEASURED-MISS CriterionNotMet, UNMEASURED-KILLED an unmeasured disposition; conclusion Inconclusive default; action [U] policy), §51.0 zero-eligible case [U] default, record check with planted records
+beads PRP: PRP-044
```

### PRP-015 FW-38.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -32,4 +32,4 @@
    tolerance records the missing prerequisite as unmeasured (`Pending` before the cut, `OperationallyBlocked` at
-   it), never a miss, so `MEASURED-MISS` stays FW-38.11's measured miss of the registered criterion; the M4 fallback
-   applies on that unmeasured trigger as FW-38.11 records it (FW-38.11 step 2's [U] default).]
+   it), never a miss, so `MEASURED-MISS` still requires a measured miss of the registered criterion. FW-10.10 reads the dated
+   unmeasured receipt at M4 and applies the applicable §54.6 fallback.]
 3. Run virtual R_et and R_ct for the held-out measured foams through fs-porous (vapour) and fs-thermal (heat), with
@@ -69,3 +69,3 @@
 | Preregistered tolerance missing | No holdout access or scoring; Pending before the cut, dated OperationallyBlocked at it |
-| Virtual misses held-out foams beyond tolerance | KILL-GYM-150 input (FW-38.11) |
+| Virtual misses held-out foams beyond tolerance | KILL-GYM-150 input (FW-10.10) |
 
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R5 cc_p9: the missing-tolerance fix reached step 2, the failure table and Done when but not step 1, the tests or E2E; step 1 records Unavailable on missing eligible data (as Done when says), step 2 blocks holdout access as well as scoring, unit tests assert the no-host case and the Pending/OperationallyBlocked states with the data unopened, E2E covers both unmeasured paths with tolerance_registered and test_disposition logged; one acceptance item
+beads PRP: PRP-015
```

## Clause preservation and dependency checks (§3.3)

The live plan graph in `docs/delivery/beads_graph.json` shows BD-139 is an ancestor of BD-175, BD-152 is an ancestor of BD-167, and BD-167 and BD-156 are both ancestors of BD-180. The forward tracker shows FW-10.10 directly blocked by BD-139 and BD-175. FW-10.10's later evidence references in PRP-015 are citations, with no completion dependency.

### PRP-023 — BD-167

| Old clause or dependency | Location after integration |
|---|---|
| BD-151 and BD-165 are required | Both retained. BD-152 is added as the direct provider of mass-tracking. |
| G-DATA-10: every artefact `SHADOW`; verifier refuses ER-V | Same Done-when clause. |
| G-DATA-11 fixture mode: seal and score ends on BD-104's fixture-local `PredictionSeal` records | Same clause. The fixture remains local and the live rerun remains downstream. |
| BD-180 reruns on BD-156's live seal chain | Same clause. Both producers are upstream of BD-180. |
| Synthetic origin preserved; ingest and virtual extraction byte-for-byte identical on shared traces | Same clause. BD-152 enables the existing mass-tracking case. |
| Production measured ingest refuses the same synthetic payload | Same clause. |
| J-B Shadow Lab synthetic round-trip JSON-lines includes `SHADOW`, identical ingest/extraction and production refusal | Same clause. |

### PRP-031 — BD-139

| Old clause | Location after integration |
|---|---|
| Every listed OPEN item closes by ADR or records the governing default | Same clause; all eight items retained. |
| A 36-month decision states H and units-on-test deadline month 36 − H | Same 36-month branch. |
| Record whether an ascertained cohort is on test or can enter by the deadline | Same §9.6 cohort check. |
| Full 36-month H needs launch-time enrolment; unreachable H is recorded at month 6 | Same timing and failure record. |
| Planted late roster refuses FCHEM-DUR-OUT-OF-HORIZON and is excluded from the denominator | Same refusal and denominator test. |
| Added 24-month branch manifest with each applicable M5/M6 kill | BD-139.05 owns the manifest and planted missing-kill test. BD-175 and FW-10.10 already read from provider BD-139. |

### PRP-041 — BD-353

| Old clause | Location after integration |
|---|---|
| Build MobileSpeciesInventory from BD-116's species shares and declared additives or migrants; DiffusionSpec on every D | Same clauses. BD-116 is a direct ancestor. |
| Registered self → Fick conversions, with dilute discrepancy, Darken and Maxwell–Stefan, and admitted Γ | Same clauses. |
| Neither clip Γ ≤ 0 nor evolve it without an admitted square-gradient provider; typed spinodal refusal | Same guard and refusal. |
| Every run declares kinematic form; fixed-domain bound and error reported, or refuse beyond it | Same guard and refusal. |
| GF-51 values and GF-52 ratio | Same known-answer values. |
| Per-species closure to 1e-12 on random inventories without reaction; otherwise §39.2 stoichiometric balance | Same property and conditional rule. |
| Binary and ternary species histories invariant under frame change; identical-bin split leaves accumulation unchanged | Same metamorphic tests. |
| G-RUNG-51 M2 arms and G-RUNG-52 with PD-151, PD-152, PD-418 failing | All three remain. PD-637 is added. |
| FCHEM-RUNG-DIFFUSION-KIND and FCHEM-RUNG-SOURCE-UNRESOLVED | Both retained. |
| J-B-05 migration JSON-lines logs per-species accumulation and extremal range | Same journey evidence. |

### PRP-015 — Forward child clause moves

| Old Done-when obligation | Destination |
|---|---|
| FW-35.06’s arm (c), source data and module state | FW-35.06 M3 publication by digest, cited by FW-35.07. |
| KILL-DUR-61 decision table, no-miss-without-measurement test, virtual refusal after firing and §54.9 row | FW-10.10 month-24 decision and tests, using the M3 hand-off if available. |
| FW-36.09's SpatialCure entry and measured comparison or dated absence | Same M3 producer. FW-36.10 retains all G-RUNG-05 and G-RUNG-64 completeness and arm tests. |
| KILL-RUNG-150 decision, graph-first fallback and shelving evidence checks | FW-10.10, with §51.1 criteria, re-open trigger and typed unmeasured status. |
| FW-38.11's three M3 entries and gate records | FW-38.11 produces the digests and notes any later evidence pending. |
| KILL-GYM-150…152 decisions and fallbacks, including late virtual-arm receipt and unset-tolerance test | FW-10.10 reads FW-38.10 and the campaign evidence where available. The M4 missing-tolerance case remains OperationallyBlocked and unmeasured. |
| FW-38.12’s virtual gate arm or recorded unmeasured disposition, remaining gates, no-data and liveness checks | Retained at FW-38.12. The M4 decisions themselves are no longer close-out inputs. |

## Findings and already aligned scope

- PRP-015 can move FW-38.11's module entries to M3. Its broader implication that the FW-38 family can also close at M3 is unsupported. §56.6 row 39 closes on G-GYM-60, and §50.2 and §38.10 place the qualifying virtual arm at M4. Preserve FW-38.12's blocker and the arm or dated unmeasured disposition.
- PRP-001's accepted additions authorize six reservoir buckets in §16.4 and §39.2. INV-DUR-50 and BD-354's §56 row still enumerate the earlier five without saying the list is exhaustive. Their existing clauses stand, and the affected ledger children name the counterface explicitly.
- PRP-011's plan corrections stand. FW-07's remaining §18.4 citation is to the PF square-gradient arm, and the live FW-07 and BD-175 children do not miscite the QM gate.
- PRP-025 remains rejected. §48.2 gives the general conformance rule, while BD-303.02–.04 contain the relevant gate-arm entries. PRP-046 corrects who reads those entries back.
- PRP-045 already holds in the logging and test defaults described by the source register. Its accepted edit is plan-only.
- PRP-048 leaves the assignment of one kind to a mixed-arm gate with the declaration owner. The plan supplies no extra tie-breaker, and this integration adds none.
- PRP-007's importer follow-up and the unrelated wording residue in register §3.5 stay with their owners.

## Overlap read-back — cap manifest, scope and formatting

Reconciles the §56.7 writer's list with the §54.10 cap scope, which includes an opened row with an incomplete arm. The §56.0 example shows a fingerprint for its admitted event.

### PRP-031/052 plan change

```diff
- 24-month cap (the M5/M6 kills it leaves unopened, §54.10; beads PRP), composing any worker branch already recorded. **No-runner (R5 review).** Under the OPEN-SUB-100 and OPEN-SUB-170 defaults,
+ 24-month cap (the applicable M5/M6 kills under §54.10; beads PRP), composing any worker branch already recorded.
+    **No-runner (R5 review).** Under the OPEN-SUB-100 and OPEN-SUB-170 defaults,
```

### PRP-039 plan change

```diff
- host row or lane, or its data, never
-      became eligible (`SpatialCure` if `fchem-rung-md` never opens; the §18.5 rare-event modules if KILL-RUNG-04 or
+ host row or lane, or its data, never became eligible (`SpatialCure` if `fchem-rung-md` never opens; the §18.5
+      rare-event modules if KILL-RUNG-04 or
```

### PRP-040 plan change

```diff
- plan, probe or gate checks set `"journey": null` and name their fixture in `"stage"`; `"policy"` is the admission policy fingerprint in force (§7.2 A10), or null for an
- event that records no admission decision, and a decision-function or design digest goes in `"inputs"`; beads R1;
- beads PRP):
+ plan, probe or gate checks set `"journey": null` and name their fixture in `"stage"`; `"policy"` is the admission
+ policy fingerprint in force (§7.2 A10), or null for an event that records no admission decision, and a
+ decision-function or design digest goes in `"inputs"`; beads R1; beads PRP):
```

### PRP-040 plan change

```diff
- "basis":"GR-7"}],"policy":"v1",
+ "basis":"GR-7"}],"policy":"b3:89af…",
```

### PRP-045 plan change

```diff
-    **e2e journey check** passes: an integration
-    test drives the public API on the inputs of the journey stage the crate serves (read from `data/journeys/<id>/`, or
+    **e2e journey check** passes: an integration test drives the public API on the inputs of the journey stage the
+    crate serves (read from `data/journeys/<id>/`, or
```

### PRP-046 plan change

```diff
-   Shared drivers,
-   planted fixtures, convention vectors, the asymptotic-range fitter and the closed-system σ auditor live in `fchem-vv`
+   Shared drivers, planted fixtures, convention vectors, the asymptotic-range fitter and the closed-system σ auditor
+   live in `fchem-vv`
```

### PRP-048 BD-159.08 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -18,7 +18,4 @@
 ## Design and steps
-1. Register each arm below as a `LivenessPair` (BD-058's harness, in the ancestry), and G-CLM-07's `GateKind`:
-   INV-VV-80, "every gate in the register declares its `GateKind`" (§48.2). [U: kind; default
-   `StochasticOperatingCharacteristic` with BD-159.07's registered envelope, because the boundary arm is judged "under
-   an OC envelope over independent seeds (§48.2)" (§11.4 G-CLM-07 (a)) and §48.2 says "Seeded fixtures stay as
-   code-path checks; the envelope is the gate".]
+1. Register each arm as a `LivenessPair` using BD-058. Read G-CLM-07's `GateKind` from BD-505's declaration
+   (§48.2). Keep BD-159.07's registered OC envelope and the seeded code-path tests.
 2. Run both directions; record the gate with the CGR-80 receipt and the tolerance entries.
@@ -68,3 +65,3 @@
 Every planted arm fails and every honest arm passes, both directions live via rch, with the G-CLM-07 record and the
-tolerance entries; the gate declares its `GateKind`, and `fchem-vv/CONTRACT.md`'s conformance list names G-CLM-07,
+tolerance entries; the gate reads its `GateKind` from BD-505, and `fchem-vv/CONTRACT.md`'s conformance list names G-CLM-07,
 accepted by `check-contracts`.
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] G-CLM-07 declares its GateKind (INV-VV-80; [U] default StochasticOperatingCharacteristic with BD-159.07's envelope) and reads it back; fchem-vv/CONTRACT.md's conformance list names G-CLM-07 with PD-185b, PD-431, PD-433, PD-481, PD-497 and the five arm test names (§48.2), accepted by check-contracts with a read-back test of that entry and of BD-159.02's, .04's and .06's Determinism-class rows; the CONTRACT.md diff is cited in the evidence
+- [ ] Supersedes any instruction to declare this existing register gate’s kind in this bead. Read it from BD-505’s declaration and verify it in the register (§48.2, INV-VV-80). Retain the arm oracles and conformance checks.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: declares G-CLM-07's GateKind (INV-VV-80; [U] StochasticOperatingCharacteristic per §48.2 and §11.4 (a)) and adds the G-CLM-07 conformance entry (PD-185b, PD-431, PD-433, PD-481, PD-497, arm test names) to fchem-vv/CONTRACT.md (§48.2), with a check-contracts read-back test of it and of the .02/.04/.06 Determinism rows; BD-505 and BD-022 inputs
+beads PRP: PRP-048
```

### PRP-048 BD-503.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -35,5 +35,4 @@
 ## Design and steps
-1. Add `GateId::GGym81`; register each arm as a `LivenessPair`, and the gate's `GateKind`: INV-VV-80, "every gate in
-   the register declares its `GateKind`" (§48.2). [U: kind; default `DeterministicInvariant`, because every arm is an
-   exact value or an exact cost on "Frozen planted worlds" (§50.2) with no stochastic count.]
+1. Read `GateId::GGym81`'s `GateKind` from BD-505 (§48.2). Register each `LivenessPair` using the frozen-world
+   exact-value and exact-cost checks in §50.2.
 2. Run both directions on the frozen worlds; record the gate citing ADR-081.
@@ -77,3 +76,3 @@
 All four arms and planted policies run both ways via rch, and the G-GYM-81 record cites ADR-081; the gate declares
-its `GateKind`, and `fchem-gym/CONTRACT.md`'s conformance list names G-GYM-81 and INV-GYM-81, accepted by
+its `GateKind` from BD-505, and `fchem-gym/CONTRACT.md`'s conformance list names G-GYM-81 and INV-GYM-81, accepted by
 `check-contracts`.
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] fchem-gym/CONTRACT.md's conformance list names G-GYM-81 (four planted policies, test names) and INV-GYM-81 (BD-503.02's validator test, the planted verdict-matrix-only policy), the parent's evidence item, accepted by check-contracts with a read-back test of those entries, BD-503.01's Determinism-class row and BD-503.04's cap; GateId::GGym81 declares its GateKind (INV-VV-80; [U] default DeterministicInvariant); the CONTRACT.md diff is cited in the evidence
+- [ ] Supersedes any instruction to declare this existing register gate’s kind in this bead. Read it from BD-505’s declaration and verify it in the register (§48.2, INV-VV-80). Retain the arm oracles and conformance checks.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p8: adds the G-GYM-81 and INV-GYM-81 entries to fchem-gym/CONTRACT.md's conformance list (parent evidence item; §48.2), with a check-contracts read-back test of them, .01's Determinism row and .04's cap; declares G-GYM-81's GateKind (INV-VV-80; [U] DeterministicInvariant, frozen planted worlds); BD-505, BD-022 inputs
+beads PRP: PRP-048
```

### PRP-046 BD-161.04 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -29,3 +29,4 @@
    refusal in its conformance list (§48.2: gates live in the crate under test, "`tests/` plus the `CONTRACT.md`
-   conformance list") [U: entry wording; default the gate and rule ids with their test names].
+   conformance list"). Under §48.2 write one entry per gate arm or rule with its id, planted defect if present and
+   test names. Read the entries back in this bead's test.
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added seeded generator, seed in inputs, case count [U] and failing-seed print to CGX-07 wire-reply property; added BD-022/§44.5/§48.2 references; acceptance item appended
+beads PRP: PRP-046
```

## Resolved and pending register rechecks

| Row | Live text rechecked |
|---|---|
| PRP-002 | §36.5 places the sorption-and-diffusion workflow at M3 row 3. BD-144 retains its M2 bridge refusal. |
| PRP-003 | §56.0 rule 3 assigns first-consumer L1 registration. BD-147.01 owns the two refs and seal trait, ahead of BD-504 reuse. |
| PRP-004 | BD-148.03 registers cellular `SlotSpec` IDs for BD-303 reuse and has no BD-303 wait. §56.0 and the topological table agree. |
| PRP-005 / cc_p4 Q#7 | §50.2 and App. K have PD-622 for G-RUNG-50; FW-16.06 names the planted coupled-transport failure. |
| PRP-009 | §30.8 and §47.3 agree on attributed `equivmap` records. BD-552.02 tests author, reviewer, rationale and the no-authentication boundary. |
| PRP-017 | FW-10.10 cites the M4 bundle when FW-49.06 assembles it; no wait for FW-49's last exit. |
| PRP-020 | FW-38 Opens-on names the `diffusion_cell` kernel and BD-175's module table. |
| PRP-021 | Tracker-wide scan found zero titles containing “when BD-084 closes”. The §50.0 ledger ingestion owner is BD-142. |
| PRP-022 / §3.5 | Current BD-141.01 title, count oracle and superseding item agree with live §29.6: 80 + 174 = 254 canonical codes, 6 named aliases and 32 numeric aliases. Refusal 959 appears once in the CLM-use register and is asserted by the child. Its individual R8 line has landed. |
| PRP-036 / cc_p8 Q#28 | §40.2 and §54.10 agree on either trigger and the [F]/[M] freeze. BD-310.02 carries that scope. |
| PRP-037 / §3.5 | Current BD-100.07 unit, evidence and superseding checklist name FCHEM-CLM-GATE-AS-EVIDENCE for the mixed citation, with no KILL-WEDGE-14. Its individual R8 line has landed. |
| cc_p1 Q#4 | BD-154.02's container row names BD-154.01 and .06. |
| cc_p1 Q#7 | BD-460.04's container row names BD-460.02 and .03. |
| cc_p1 Q#13 | BD-159's container banner reads 11 children. The separate prose residue belongs to a polishing round (§3.5). |
| cc_p1 Q#17 | BD-457's container calls out all six planted/honest pairs. |
| cc_p1 Q#31, arm (b) | §50.2, App. K and BD-354.06 retain PD-625. PRP-042 covers the separate arm (c). |
| cc_p8 Q#3 | BD-157.06 item 1 limits [850] to cases (1)–(4) and names case (5) and (6) codes separately. |
| cc_p4 Q#1 | §56.6 row 14 does not require G-WEDGE-05. FW-14.01 blocks on FW-12.04 only. |
| cc_p4 Q#4 | The cited R4 correction landed. A live scan now finds other over-width prose in FW children; general rewrapping is outside the accepted PRP work. |
| cc_p4 Q#9 | FW-20.06 item 1 names all four §54.0 unmeasured dispositions. |
| cc_p4 Q#10 | FW-34.07 retains the transfer comparator and Pending/OperationallyBlocked for unset criteria. |
| cc_p7 Q#4 | FW-08.08 separates the MVC-2 NoClaim/Unavailable outcome from per-arm NotApplicable. |
| cc_p7 Q#9 / cc_p9 note | FW-14.01 opens an eligible pair after an attempt, including a measured holdout miss, and bars its mapping and decision-grade use. |
| cc_p7 Q#11 | FW-20's opening rule exempts FW-20.06 and the minimal unopened records. |
| cc_p7 Q#17 | FW-30.09's title says scoped disposition; it does not hard-code Underpowered. |

### PRP-048 BD-160.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -24,6 +24,4 @@
 ## Design and steps
-1. Add `GateId::GGym07`; register each arm as a `LivenessPair`, and the gate's `GateKind`: INV-VV-80, "every gate in
-   the register declares its `GateKind`" (§48.2). [U: kind; default `StochasticOperatingCharacteristic`, because the
-   regression arm is judged by an exact binomial count over independent campaigns (`≤ 123` of `2,000`; §27.2), the
-   pass rule §48.2 gives that kind; the seeded structural checks stay CGR-06 code-path checks.]
+1. Register each arm as a `LivenessPair`. Read `GateId::GGym07`'s `GateKind` from BD-505 (§48.2).
+   Keep the exact binomial regression count (≤ 123 of 2,000 independent campaigns) and seeded structural checks.
 2. Run both directions; record the gate with BET-22's status and links to the argument and receipt.
@@ -73,4 +71,4 @@
 ## Done when
-Every arm runs both ways via rch and the G-GYM-07 record exists with BET-22's status and its links; the gate declares
-its `GateKind`, and `fchem-gym/CONTRACT.md`'s conformance list names G-GYM-07, accepted by `check-contracts`.
+Every arm runs both ways via rch and the G-GYM-07 record exists with BET-22's status and its links; the gate verifies
+BD-505's declared `GateKind`, and `fchem-gym/CONTRACT.md`'s conformance list names G-GYM-07, accepted by `check-contracts`.
 
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] The structural arms include the deterministic-grid guard (planted statistical promotion of a deterministic grid's SensitivityReceiptOnly refuses FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL; honest: the receipt stays scoped), as the parent's evidence names it; G-GYM-07 declares its GateKind (INV-VV-80; [U] default StochasticOperatingCharacteristic) and fchem-gym/CONTRACT.md's conformance list names G-GYM-07 with each arm's planted violation and test name (§48.2), accepted by check-contracts with read-back tests; the diff is cited in the evidence
+- [ ] Supersedes the original kind declaration. Read G-GYM-07's GateKind from BD-505 (§48.2, INV-VV-80) and verify it at read-back. Retain the gate's exact binomial regression, structural and conformance checks.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: D1-FIX2 parity widening G-GYM-07 sensitivity guard arm to cover both deterministic sealed grids and batteries without a justified sampling law (§27.2, §29.6; wording only)
+beads PRP: PRP-048
```

### PRP-046 BD-161.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -24,3 +24,3 @@
    `fchem-gym`", which no other sibling carries (BD-161.02 owns the `fchem-fsim-worker` replay scope, BD-161.04 the
-   `fchem-fsim-client` entry).
+   `fchem-fsim-client` entry). Each arm's §48.2 entry names its gate id, plant and test names. The bead’s read-back test checks those entries.
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added G-VV-CG1-06 and G-VV-CGX-05 GateKind read-back per live §48.2 (reads BD-505's declaration, never re-declares it) and BD-505/BD-022 Inputs/Plan refs; acceptance item appended
+beads PRP: PRP-046
```

### PRP-015 consistency FW-10.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -36,5 +36,5 @@
   (KILL-GYM-494), FW-34 (KILL-RUNG-495) and FW-24 (KILL-RUNG-40's transfer arm), also on the §54.10 list under the cap
-  when not decided on a completed measured arm by M4; FW-35 (KILL-DUR-61); FW-36 (KILL-RUNG-150); FW-37 (KILL-RUNG-151, from FW-37.10 step 4,
+  when not decided on a completed measured arm by M4; FW-37 (KILL-RUNG-151, from FW-37.10 step 4,
   when its date, "month 36 at the latest, or the last exit OPEN-OWN-08 sets" (§51.1), falls at the M4 exit: under a
-  24-month cap, or while no ruling sets 36 months [U, FW-37.10's fail-closed default]); FW-38 (KILL-GYM-150…152);
+  24-month cap, or while no ruling sets 36 months [U, FW-37.10's fail-closed default]);
   FW-44 (the replay capsules row 3 exports); FW-45 (KILL-GYM-530, -531); FW-46 (KILL-GYM-532, -533, G-GYM-533); FW-49,
--- notes before
+++ notes after
@@ -13 +13,2 @@
 beads PRP: PRP-031
+beads PRP: PRP-015 consistency
```

### PRP-015 consistency FW-35.07 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -31,3 +31,3 @@
   decides KILL-DUR-61 and carries the month-24 entry using FW-35.06's M3 evidence, if available.
-6. Write the close reason: the closing revision, the test names, the gate and kill records, the log digests.
+6. Write the close reason with the closing revision, test names, G-DUR-61 record, M3 hand-off and log digests.
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 beads PRP: PRP-015
+beads PRP: PRP-015 consistency
```

### PRP-048 BD-163.04 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -5,3 +5,3 @@
 pair picked in ≥ 90 % of 100 seeded cases" and "or the gap ladder only", the scoring and fallback scope items, Design
-§1 steps 3 and 4, the two-directional liveness rule, the `GateKind` declaration and the G-GYM-05 record.
+§1 steps 3 and 4, the two-directional liveness rule, the `GateKind` read-back and the G-GYM-05 record.
 
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: aligned G-GYM-05 GateKind step with live §48.2 (reads BD-505's declaration), added fchem-gym/CONTRACT.md conformance entry + check-contracts read-back + diff in evidence, and fixed Done when 'policy' -> 'selector'; clarifying acceptance item appended
+beads PRP: PRP-048
```

### PRP-023 BD-167 tracker dependency

Handoff: ROUND_6_agy_p4.

```diff
- BD-167 blocks list: [('fc-bd-151-s309', 'blocks'), ('fc-bd-165-gulq', 'blocks'), ('fc-wp-35-yxjz', 'parent-child')]
+ BD-167 blocks list: [('fc-bd-151-s309', 'blocks'), ('fc-bd-152-ukt7', 'blocks'), ('fc-bd-165-gulq', 'blocks'), ('fc-wp-35-yxjz', 'parent-child')]
```

### PRP-023 BD-167 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -6 +6,2 @@
 container: earlier body archived at planning/beads/archive/BD-167.md
+beads PRP: PRP-023
```

### PRP-023 BD-167.02 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -17,7 +17,4 @@
 - The existing kernels (`thermal_scan`, `oscillatory_sweep`, `contact_transient`, `load_unload`, and `mass_tracking`
-  from BD-152 where present). The four M1 kernels come from BD-087, an ancestor. `mass_tracking` is BD-152's (§56.5
-  BD-152 row "Kernels `isothermal_hold` and `mass_tracking`"; §23.2, first phase M2), and BD-152 is neither an
-  ancestor nor a descendant of BD-167, so no edge can order it first [U: a missing plan edge, proposed]. Default: the
-  mass-tracking trace family and every case built on it (BD-167.04's parity case, BD-167.06's J-B mass-tracking leg)
-  are "cited when BD-152 closes" in the close-out (BD-167.09); until then they are reported not run, never passed.
+  from BD-152). The four M1 kernels come from ancestor BD-087. BD-152 is a direct blocker of the parent (§56.5)
+  and supplies `mass_tracking` for this trace family, BD-167.04's parity case and BD-167.06's J-B round trip.
 
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] R5: the mass-tracking trace family needs BD-152's `mass_tracking` kernel (§56.5 BD-152 row; §23.2), outside this bead's ancestry; it and every case built on it are cited when BD-152 closes, reported not run (never passed) until then ([U] default; plan edge proposed)
+- [ ] Supersedes the R5 conditional hold. BD-152 supplies mass_tracking through the parent’s dependency. Generate the mass-tracking traces and check origin and hashes alongside the other four trace families.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: Inputs: mass_tracking is BD-152's kernel (§56.5, §23.2), outside the ancestry; mass-tracking family and its cases cited when BD-152 closes [U default, edge proposed]
+beads PRP: PRP-023
```

### PRP-023 BD-167.04 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -20,4 +20,4 @@
 - The existing `fchem-protocol` extraction functions (BD-087, BD-088, BD-128).
-- The mass-tracking traces need BD-152's `mass_tracking` kernel, outside this bead's ancestry (see BD-167.02's
-  Inputs): that parity case is "cited when BD-152 closes" in BD-167.09 and reported not run until then [U default].
+- BD-152's `mass_tracking` kernel is a parent prerequisite (§56.5). Check the J-B trace bytes against virtual
+  extraction alongside the other supported parity cases.
 
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] R5: the mass-tracking parity case needs BD-152's `mass_tracking` kernel, outside this bead's ancestry; it is cited when BD-152 closes and reported not run (never passed) until then ([U] default; plan edge proposed)
+- [ ] Supersedes the R5 conditional hold. With the parent’s BD-152 dependency, run mass-tracking through both ingest and virtual extraction and assert byte-for-byte parity with synthetic origin preserved.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p8: Done when states the mass-tracking parity case waits on BD-152 (outside the ancestry), cited when BD-152 closes [U default]
+beads PRP: PRP-023
```

### PRP-023 BD-167.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -29,4 +29,3 @@
 1. Run the pipeline end to end for one J-A and one J-B flow. The J-B flow's mass-tracking leg needs BD-152's
-   `mass_tracking` kernel, outside this bead's ancestry: it is "cited when BD-152 closes" in BD-167.09 and reported
-   not run until then [U default; see BD-167.02's Inputs]; the DMA leg runs here.
+   `mass_tracking` kernel, supplied by the parent's BD-152 dependency (§56.5). Run it with the DMA leg.
 2. Honest arm: every artefact tagged, every fit in `ledger/computed`, the verifier refusing ER-V.
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] G-DATA-10 reads back BD-505's declared GateKind (INV-VV-80, §48.2; never re-declared here) in a unit test, and Done when reflects fchem-gym/CONTRACT.md check-contracts and the BD-152 mass-tracking deferral
+- [ ] Supersedes the R5 mass-tracking hold. Run the J-B mass_tracking and DMA legs in this fixture-mode round trip with BD-152’s kernel. Preserve the conformance entry and the existing G-DATA-10 conditions.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added G-DATA-10 GateKind read-back per live §48.2 (reads BD-505's declaration), Done-when sync for check-contracts and BD-152 mass-tracking deferral, and BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-023
```

### PRP-023 BD-167.09 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -38,4 +38,3 @@
 4. Mark the mass-tracking cases (BD-167.02's trace family, BD-167.04's parity case, BD-167.06's J-B mass-tracking
-   leg) "cited when BD-152 closes": they need BD-152's `mass_tracking` kernel, and BD-152 is outside this bead's
-   ancestry [U: a missing plan edge, proposed], so the parent cannot close until they run and pass.
+   leg) using BD-152's `mass_tracking`, inherited from the parent. The parent closes only after they run and pass.
 5. Cite the two conformance entries: `fchem-gym/CONTRACT.md` (G-DATA-10, BD-167.06) and
@@ -74,3 +73,3 @@
   The entries come from BD-167.06 (`fchem-gym`) and BD-167.07 (`fchem-protocol`).
-- The mass-tracking cases' results, cited when BD-152 closes (design step 4).
+- The mass-tracking case results using the ancestor BD-152 kernel (design step 4).
 - Bead-specific close reason naming the `G-DATA-10` and `G-DATA-11` receipts, test names, and commit hash (§56.0 rule
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] R5: the mass-tracking cases (BD-167.02, .04, .06) are cited when BD-152 closes, so the parent cannot close before they run and pass; the `CONTRACT.md` entries are cited from BD-167.06 (`fchem-gym`, G-DATA-10) and BD-167.07 (`fchem-protocol`, G-DATA-11)
+- [ ] Supersedes the R5 conditional citation. Require the three mass-tracking outputs from BD-167.02, .04 and .06 using ancestor BD-152. Preserve the real-seal rerun at BD-180 and the conformance citations.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: mass-tracking cases cited when BD-152 closes (outside the ancestry; edge proposed); conformance entries cited from .06 and .07
+beads PRP: PRP-023
```

### PRP-046 BD-165.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -24,3 +24,4 @@
    `## Conformance tests`: the `fchem-packs` part of the parent's evidence item "`CONTRACT.md` conformance entries
-   updated in `fchem-protocol`, `fchem-packs`, and `fchem-rung-meso`", which no other sibling carries.
+   updated in `fchem-protocol`, `fchem-packs`, and `fchem-rung-meso`", which no other sibling carries. Write the §48.2 entry for the generated-card G-DATA-13 arm with its gate id, removed-axis
+   planted fixtures and test names. The local read-back test checks the entries.
 
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: added by-name FCHEM-DATA-AXES-MISSING (PD-549) unit assertion, G-DATA-13 GateKind read-back per live §48.2 (reads BD-505's declaration), Done-when/Evidence sync for check-contracts, and BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-046
```

### PRP-046 BD-165.08 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -34,3 +34,4 @@
    "`CONTRACT.md` conformance entries updated in `fchem-protocol`, `fchem-packs`, and `fchem-rung-meso`", which no
-   other sibling carries.
+   other sibling carries. For each crate, the WLF arm entry lists the gate id, PD-07 and its test names. Check the entries with
+   this bead’s read-back test (§48.2).
 
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: aligned WLF property with live §56.0 rule 3 (seeded PRNG generator, seed in inputs, case count [U], failing-seed print), added G-VV-CG3-05 GateKind read-back per live §48.2 (reads BD-505's declaration), Done-when/Evidence sync, and BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-046
```

### PRP-046 BD-457.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -47,2 +47,5 @@
 
+Add the G-DATA-71 conformance entries to `fchem-vv/CONTRACT.md` (§48.2) with each arm's gate id, plant and test
+names. The local read-back test checks the entries and the two existing CG5-01 determinism rows.
+
 ## Tests
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added G-DATA-71 GateKind read-back per live §48.2 (reads BD-505's declaration), ## Conformance tests arm test names, check-contracts output in evidence and BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-046
```

### PRP-048 BD-168.09 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -58,3 +58,3 @@
 ## Done when
-All 200 match, all admin verbs refuse, and both planted arms fail, with a `fchem-ledger` record; the gate declares its
+All 200 match, all admin verbs refuse, and both planted arms fail, with a `fchem-ledger` record; the gate reads back BD-505's declared
 `GateKind`, and `adapters/mcp/CONTRACT.md` lists G-GYM-14's arms, accepted by `check-contracts`.
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] G-GYM-14 declares its GateKind at its first registration (INV-VV-80; [U] default DeterministicInvariant) and reads it back; adapters/mcp/CONTRACT.md's conformance list carries G-GYM-14's entry with the MCP-drift and admin-allowance arms and their test names (§48.2), accepted by check-contracts with a read-back unit test
+- [ ] Supersedes the gate's first-registration kind default. Read G-GYM-14’s GateKind from BD-505 (§48.2, INV-VV-80) and verify its register entry. Keep the two-way parity and admin-privilege tests and the conformance entry.
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: aligned step 3 GateKind note with live §48.2 (reads BD-505's declaration, never re-declares it) and added adapters/mcp/CONTRACT.md diff/check-contracts to Evidence (wording only)
+beads PRP: PRP-048
```

### PRP-052 FW-31.07 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: hand-off names FW-10.10 and the 24-month-cap record (§54.10, D1P-007)
+beads PRP: PRP-052
```

### PRP-052 FW-32.11 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: hand-off adds FW-10.10's M4 exit record for the 24-month-cap kill record (§54.10, D1P-007)
+beads PRP: PRP-052
```

### PRP-052 FW-33.09 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R5 cc_p9: hand-off adds FW-10.10's M4 exit record for the 24-month-cap kill record (§54.10); one acceptance item
+beads PRP: PRP-052
```

### PRP-052 FW-34.10 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p9: hand-off adds FW-10.10's M4 exit record for the 24-month-cap kill record (§54.10); one acceptance item
+beads PRP: PRP-052
```

### PRP-048 FW-23.04 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -23,2 +23,5 @@
 ## Design and steps
+Read the existing G-GYM-40 `GateKind` from BD-505's declaration (§48.2). If the scored arm registers a new
+separate gate, its kind is declared in that registering PR. Preserve the arm's preregistered scoring rule.
+
 1. Apply the sealed decision function at arm (r)'s allocated per-test level from the joint plan (§25.7); never
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R5 cc_p9: failure row 'reported as a design improvement' had no test in this child; property test added (§50.2 G-GYM-40, BET-49); one acceptance item
+beads PRP: PRP-048
```

### PRP-048 FW-24.03 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -50,2 +50,5 @@
 ## Design and steps
+Read the existing G-GYM-40 `GateKind` from BD-505's declaration (§48.2). If the scored arm registers a new
+separate gate, its kind is declared in that registering PR. Preserve the arm's preregistered scoring rule.
+
 1. Replay BD-309's frozen design and assert the paired inputs and budgets match (data, compute, experiment budget),
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p7: Inputs' [U] data source replaced by amended row 24's Opens-on quote (MVC-1 or MVC-2 measured cards, else Unavailable; D1P-058); FW-08 kit route stays [U]
+beads PRP: PRP-048
```

### PRP-030 BD-175.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- title before
+++ title after
@@ -1 +1 @@
-BD-175.07 Carry §54.9's ADR-063 twelve-module table with M2-entry states
+BD-175.07 Carry §54.9's ADR-063 module table (13 rows) with M2-entry states
--- description before
+++ description after
@@ -1,2 +1,2 @@
-# BD-175.07 Carry §54.9's ADR-063 twelve-module table with M2-entry states
+# BD-175.07 Carry §54.9's ADR-063 module table (13 rows) with M2-entry states
 
@@ -26,3 +26,3 @@
 **Thirteen rows.** §54.9's table now has thirteen rows: the twelve R3X modules (S10–S23) and the A05 model-revision
-workbench row that D1P-061 added (beads D1). This child's title predates that row; the record carries all thirteen.
+workbench row that D1P-061 added (beads D1). The record carries all thirteen.
 
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: aligned row 13 kill date with live §54.9 (KILL-GYM-494 (month 30)), updated OPEN-OWN-08 quote to live §54.10 (beads PRP, preserving completed measured arms) and resolved [U] manifest owner to BD-139's cap branch manifest (§56.7 item 5, §56.4 BD-139); superseding acceptance item appended
+beads PRP: PRP-030
```

### PRP-030 BD-175 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -9,3 +9,3 @@
 OPEN-PORT-01; KILL-PORT-01) governing the four SRM campaign lanes (`SRM-QM`, `SRM-CG`, `SRM-MLIP`, `SRM-PF`) and the
-twelve ADR-063 research modules inside existing crates (§54.9).
+thirteen ADR-063 research modules inside existing crates (§54.9).
 
@@ -17,3 +17,3 @@
 entry-gate-blocked or unfunded lane is recorded `design (unfunded/gated)` with re-entry criteria; none is ever closed
-as dropped (ADR-015), and none is reported as active work. It also carries §54.9's complete twelve-row ADR-063 module
+as dropped (ADR-015), and none is reported as active work. It also carries §54.9's complete 13-row ADR-063 module
 table (home, phase, gates, kill, shelved form, current state; unentered modules reported as designs with opening
@@ -28,3 +28,3 @@
 ## Evidence required to close
-- Committed SRM portfolio record (all 4 lanes + 12-row ADR-063 module table) with its BLAKE3 digest under
+- Committed SRM portfolio record (all 4 lanes + 13-row ADR-063 module table) with its BLAKE3 digest under
   `docs/delivery/`.
@@ -38,3 +38,3 @@
 Ten children: the record schema and its validator (.01); one lane record per SRM lane (.02 SRM-QM, .03 SRM-CG, .04
-SRM-PF, .05 SRM-MLIP); the cap, entry order, displacement and lane-form section (.06); the ADR-063 twelve-module table
+SRM-PF, .05 SRM-MLIP); the cap, entry order, displacement and lane-form section (.06); the ADR-063 13-row module table
 with M2-entry states (.07); two gate children, the schedule check (G-RUNG-11, KILL-PORT-01; .08) and the record arms
@@ -54,3 +54,3 @@
 | BD-175.06 | Record the cap, entry order, displacement and each unentered lane's form | "≤ 2 active lanes (OPEN-RUNG-13 default)"; `CAP-QUEUED` vs `design (unfunded/gated)`; never dropped; tranches for every major avenue; NONGOAL-06 | BD-175.02, BD-175.03, BD-175.04, BD-175.05 |
-| BD-175.07 | Carry §54.9's ADR-063 twelve-module table with M2-entry states | "The record also carries §54.9's ADR-063 module table …"; `scheduled`/`gated` for BD-400, BD-403, BD-404; unentered modules as designs | BD-175.01 |
+| BD-175.07 | Carry §54.9's ADR-063 module table (13 rows) with M2-entry states | "The record also carries §54.9's ADR-063 module table …"; `scheduled`/`gated` for BD-400, BD-403, BD-404; unentered modules as designs | BD-175.01 |
 | BD-175.08 | Gate: no SRM lane crate before G-RUNG-11 at ≥ month 12 (`xtask check-schedule`) | "no lane crate before G-RUNG-11 at ≥ month 12"; the G-RUNG-11 / KILL-PORT-01 arm | BD-175.01 |
@@ -86,7 +86,3 @@
 
-**Corrections (R5).** Since D1P-061, §54.9's ADR-063 module table has 13 rows: the A05 model-revision workbench
-(G-GYM-494, KILL-GYM-494) was added. Read 13 rows wherever this container says "twelve ADR-063 research modules" or
-"twelve-row ADR-063 module table" (Purpose), "12-row ADR-063 module table" (Evidence required to close) or "the
-ADR-063 twelve-module table" (above), and in BD-175.07's title. BD-175.07, BD-175.09 and BD-175.10 carry all 13
-rows (§54.9). The plan's Done-when gives no count and is unchanged.
+D1P-061 added the A05 model-revision workbench. The table has 13 rows (§54.9).
 
--- notes before
+++ notes after
@@ -8 +8,2 @@
 R5 cc_p8: Corrections paragraph at the end of Decomposition: §54.9's ADR-063 table has 13 rows since D1P-061 (container Purpose, Evidence and BD-175.07's title say twelve)
+beads PRP: PRP-030
```

### PRP-044 BD-174.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -35,5 +35,4 @@
      conclusion is `Inconclusive`, rule 7's default, wherever the cases above name none; the portfolio action is
-     chosen by the registered decision policy, which the plan does not state for these rows [U]; fail-closed
-     default: `Stop` on all-atom MD whenever KILL-RUNG-02 fires (its fallback freezes all-atom MD) and `Continue`
-     when it does not.
+     chosen by the registered decision policy. With none registered, use §54.0 rule 7 and the §51.1 fallback:
+     `Stop` on all-atom MD whenever KILL-RUNG-02 fires and `Continue` when it does not.
 2. When fired, record the fallback verbatim and the UA-crate clause.
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p1: COVERAGE_CLOSURE W5 and §21.1 rows confirmed and the §21.1 shortfalls now carried in the record itself (step 3, unit test); every outcome gets all three rule-7 fields (conclusion default Inconclusive; action [U] Stop/Continue); full §56.0 field set; +1 acceptance item
+beads PRP: PRP-044
```

### PRP-044 BD-176.08 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -13,3 +13,4 @@
 trigger is `CriterionNotMet`), the scientific conclusion (`Inconclusive` by default) and the portfolio action chosen
-by the registered decision policy.
+by the registered decision policy. With none registered, use §51.1: `Stop` the standalone foil audit on firing
+and retain the in-campaign check on winning candidates. Record `Continue` if the kill does not fire (§54.0 rule 7).
 
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] E2E: every JSON-lines line carries all 15 §56.0 fields (ts, run, bead = this child's ref, journey, stage, crate = fchem-gym, git_rev, inputs, outcome, refusal, colour, grants, policy, budget, elapsed_ms); a line missing one fails the schema check
+- [ ] With no separately registered policy, the fired KILL-GYM-07 records Stop for the standalone audit and retains the in-campaign winning-candidate check. Otherwise record Continue (§51.1, §54.0 rule 7).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: §54.0 rule 7's three fields named (CriterionNotMet, Inconclusive default, policy-chosen action)
+beads PRP: PRP-044
```

### PRP-031 BD-175.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -39,3 +39,3 @@
 writes the cap's branch manifest listing each applicable M5/M6 kill): the note takes the applicable list from BD-139's
-cap branch manifest, never from a fixed set of names. The M4 exit record (§56.6 row 10, FW-10.10) writes those
+cap branch manifest (written by BD-139.05), never from a fixed set of names. The M4 exit record (§56.6 row 10, FW-10.10) writes those
 `UNMEASURED-KILLED` entries (preserving any arm measured to completion before the M4 exit); this child writes none,
--- notes before
+++ notes after
@@ -5 +5,2 @@
 beads PRP: PRP-030
+beads PRP: PRP-031
```

### PRP-014 BD-175.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -6 +6,2 @@
 beads PRP: PRP-031
+beads PRP: PRP-014
```

### PRP-001 BD-403.02 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: aligned Design steps 3 & 5, Unit tests and Failure modes with live §39.2 (beads PRP: six reservoirs incl. counterface, SurfaceMigration and CounterfaceTransfer); superseding acceptance item appended
+beads PRP: PRP-001
```

### PRP-043 BD-403.03 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: updated Purpose to cite live §29.6's resolved fchem-durability (-TACK-BY-FRICTION, BD-403) clause (beads PRP; wording only)
+beads PRP: PRP-043
```

### PRP-039 BD-403.10 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: aligned re-open trigger in step 2 with live §56.7 item 5 (beads PRP; wording only)
+beads PRP: PRP-039
```

### PRP-039 BD-404.10 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: superseded stale R4 item 4 to match live §47.3 and R5's own body; added D1P-039 §54.9 M4 exit assembler rule and live §56.7 item 5 re-open trigger; superseding acceptance item appended
+beads PRP: PRP-039
```

### PRP-041 BD-353.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -31,4 +31,3 @@
   frame, to the tolerance read from `fchem-gate-tolerances.toml` (INV-VV-02).
-- Planted defect for the frame arm (the plan names none: [U]; default, a ternary frame map that drops the
-  Maxwell–Stefan cross terms) must fail the per-species history comparison, so the arm is live both ways (CGR-06).
+- PD-637 for the frame arm (a ternary frame map that drops the Maxwell–Stefan cross terms, §50.2) must fail the per-species history comparison, so the arm is live both ways (CGR-06).
 ### End-to-end and logging
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Property: binary total mass and ternary per-species mass conserved in every frame (§16.6); a planted cross-term-dropping frame map ([U]) fails the comparison (CGR-06); e2e lines carry every §56.0 field
+- [ ] Supersedes the unnumbered frame plant. PD-637 drops the ternary Maxwell–Stefan cross terms and fails the per-species history comparison while the honest frame maps conserve each species and agree (§16.6, §50.2, CGR-06).
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p1: mass-conservation property per §16.6; [U] planted frame defect so the arm is live both ways; e2e fields
+beads PRP: PRP-041
```

### PRP-041 BD-353.09 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -74,3 +74,3 @@
 | G-RUNG-51 fixed-domain bound (M2) | A planted deforming-domain query beyond the declared bound, which must refuse `FCHEM-RUNG-TRANSPORT-KINEMATICS` | Inside the bound the run reports its error bound (BD-353.07) |
-| G-RUNG-51 frames (S03) | [U] (the plan names none): BD-353.06's cross-term-dropping frame map | Binary total mass and ternary per-species mass conserved; equal histories across frames (BD-353.06) |
+| G-RUNG-51 frames (S03) | PD-637: BD-353.06's cross-term-dropping frame map (§50.2) | Binary total mass and ternary per-species mass conserved; equal histories across frames (BD-353.06) |
 | G-RUNG-51 W3 admission | An admission scored on the MSD slope alone | Admission scored on the uptake observable (BD-353.04) |
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] G-RUNG-51 and G-RUNG-52 each read back BD-505's declared GateKind (INV-VV-80, §48.2; never re-declaring them) in a unit test, and G-RUNG-52 per-species mass closure covers all six live §16.4/§39.2 reservoirs including counterface
+- [ ] Supersedes the unnumbered frame plant. G-RUNG-51’s ternary cross-term-dropping frame map (BD-353.06, PD-637) fails, and the honest equal-history and species-balance checks pass (§16.6, §50.2).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added G-RUNG-51/G-RUNG-52 GateKind read-back per live §48.2 (reads BD-505's declaration), included counterface in G-RUNG-52 closure row and added BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-041
```

### PRP-047 BD-352.01 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -55,4 +55,3 @@
 - A mixing-only provider offered for crosslinked uptake refuses `FCHEM-RUNG-SWELLING-NO-NETWORK`.
-- A `ψ_mix` not from the bridge or a measured card is refused (OPEN-RUNG-07: no local absolute FH solve; code [U],
-  default a typed provider-admission error).
+- A `ψ_mix` not from the bridge or a measured card is refused (`FCHEM-PROT-FH-NO-BRIDGE`, §16.7 and §29.6, OPEN-RUNG-07).
 - The potential's output colour never exceeds its terms' ceilings (SeedPrior at stage 1).
@@ -74,3 +73,3 @@
 | Mixing-only FH provider offered for crosslinked network swelling (`PD-150`) | `FCHEM-RUNG-SWELLING-NO-NETWORK`; repair: supply SR1b `ν_e` and `ψ_network` in `CoupledSwellingPotential` |
-| `ψ_mix` from neither the bridge nor a measured card (a local FH solve) | Refused (OPEN-RUNG-07); code [U] |
+| `ψ_mix` from neither the bridge nor a measured card (a local FH solve) | `FCHEM-PROT-FH-NO-BRIDGE` (§16.7, §29.6; OPEN-RUNG-07) |
 
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Additivity property runs from a seeded PRNG generator (default 256 states [U]), logging the seed in inputs and printing the seed on failure (§56.0 rule 3)
+- [ ] Supersedes the unnumbered provider refusal: a ψ_mix from neither fchem-thermo-bridge nor a measured card refuses `FCHEM-PROT-FH-NO-BRIDGE` (§16.7, §29.6, OPEN-RUNG-07).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: aligned additivity property and E2E inputs/failure print with live §56.0 rule 3 and dropped drifted line numbers; acceptance item appended
+beads PRP: PRP-047
```

### PRP-042 BD-354.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -19,4 +19,3 @@
    `FCHEM-DUR-TRANSITION-UNDECLARED` (the mutation PD-625 names, "unbooked wipe mass on G-DUR-50 arm (b)", §50.2; App.
-   K registers PD-625 to FW-18's measured arm (b), and here it runs on the computed GF-53 fixture); for (c), [U] (the
-   plan names none), default a repartition that does not return to its equilibrium partition after the temperature
+   K registers PD-625 to FW-18's measured arm (b), and here it runs on the computed GF-53 fixture); for (c), PD-638 (§50.2), a repartition that does not return to its equilibrium partition after the temperature
    step and back.
@@ -45,3 +44,3 @@
 | GF-53 (b) | Unbooked wipe removal, PD-625's mutation (refuses `FCHEM-DUR-TRANSITION-UNDECLARED`) | Removed mass in the wipe reservoir |
-| GF-53 (c) | [U]: a repartition that does not return to its equilibrium partition | Sealed, no reaction: total migrant mass conserved; partition restored after a temperature step and back |
+| GF-53 (c) | PD-638: a repartition that does not return to its equilibrium partition | Sealed, no reaction: total migrant mass conserved; partition restored after a temperature step and back |
 
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Arms (b) and (c) are live both ways: (b)'s planted unbooked wipe removal refuses `FCHEM-DUR-TRANSITION-UNDECLARED`; (c)'s planted non-returning repartition ([U]) fails; e2e lines carry every §56.0 field
+- [ ] Supersedes arm (c)'s unnumbered plant in item 4. PD-638 fails the return-to-equilibrium check on the sealed no-reaction arm. The honest arm returns and conserves total mass. The PD-625 wipe arm remains (§50.2).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R5 cc_p8: arm (b) planted defect named as PD-625's mutation (§50.2; App. K registers PD-625 to FW-18's measured arm) (wording)
+beads PRP: PRP-042
```

### PRP-041 BD-353 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -75,3 +75,3 @@
 ## Done when (plan text, verbatim)
-`MobileSpeciesInventory` built from SR1b's species shares (BD-116) and declared additives or external migrants; a `DiffusionSpec` on every D; the registered self → Fick conversions (dilute closure with its own discrepancy; Darken and Maxwell–Stefan with Γ from an admitted free energy, Γ ≤ 0 never clipped and never evolved without an admitted square-gradient provider, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; R6X review, S13); the declared kinematic form on every run, the fixed-domain approximation inside its declared swelling-strain bound with its error bound reported, and a deforming-domain query beyond it refused `FCHEM-RUNG-TRANSPORT-KINEMATICS` (R6X review, S09); unit tests on GF-51 (0.7614, 0.6156, −0.0500) and GF-52 (ratio 0.55); property test: with no booked reaction, per-species mass closes across reservoirs to 1e-12 for random inventories (reactions close §39.2's stoichiometric balance instead; R6X review, S10); metamorphic: a frame change leaves the mass history invariant (binary, and G-RUNG-51's ternary case per species), and splitting one species into two identical bins leaves accumulation unchanged; G-RUNG-51 (its M2 arms) and G-RUNG-52 with PD-151, PD-152 and PD-418 failing; `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-SOURCE-UNRESOLVED`; e2e: the J-B-05 migration stage logs per-species accumulation and the extremal range in JSON-lines
+`MobileSpeciesInventory` built from SR1b's species shares (BD-116) and declared additives or external migrants; a `DiffusionSpec` on every D; the registered self → Fick conversions (dilute closure with its own discrepancy; Darken and Maxwell–Stefan with Γ from an admitted free energy, Γ ≤ 0 never clipped and never evolved without an admitted square-gradient provider, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; R6X review, S13); the declared kinematic form on every run, the fixed-domain approximation inside its declared swelling-strain bound with its error bound reported, and a deforming-domain query beyond it refused `FCHEM-RUNG-TRANSPORT-KINEMATICS` (R6X review, S09); unit tests on GF-51 (0.7614, 0.6156, −0.0500) and GF-52 (ratio 0.55); property test: with no booked reaction, per-species mass closes across reservoirs to 1e-12 for random inventories (reactions close §39.2's stoichiometric balance instead; R6X review, S10); metamorphic: a frame change leaves the mass history invariant (binary, and G-RUNG-51's ternary case per species), and splitting one species into two identical bins leaves accumulation unchanged; G-RUNG-51 (its M2 arms) and G-RUNG-52 with PD-151, PD-152, PD-418 and PD-637 failing; `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-SOURCE-UNRESOLVED`; e2e: the J-B-05 migration stage logs per-species accumulation and the extremal range in JSON-lines
 
--- acceptance before
+++ acceptance after
@@ -1,3 +1,4 @@
-- [ ] `MobileSpeciesInventory` built from SR1b's species shares (BD-116) and declared additives or external migrants; a `DiffusionSpec` on every D; the registered self → Fick conversions (dilute closure with its own discrepancy; Darken and Maxwell–Stefan with Γ from an admitted free energy, Γ ≤ 0 never clipped and never evolved without an admitted square-gradient provider, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; R6X review, S13); the declared kinematic form on every run, the fixed-domain approximation inside its declared swelling-strain bound with its error bound reported, and a deforming-domain query beyond it refused `FCHEM-RUNG-TRANSPORT-KINEMATICS` (R6X review, S09); unit tests on GF-51 (0.7614, 0.6156, −0.0500) and GF-52 (ratio 0.55); property test: with no booked reaction, per-species mass closes across reservoirs to 1e-12 for random inventories (reactions close §39.2's stoichiometric balance instead; R6X review, S10); metamorphic: a frame change leaves the mass history invariant (binary, and G-RUNG-51's ternary case per species), and splitting one species into two identical bins leaves accumulation unchanged; G-RUNG-51 (its M2 arms) and G-RUNG-52 with PD-151, PD-152 and PD-418 failing; `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-SOURCE-UNRESOLVED`; e2e: the J-B-05 migration stage logs per-species accumulation and the extremal range in JSON-lines
+- [ ] `MobileSpeciesInventory` built from SR1b's species shares (BD-116) and declared additives or external migrants; a `DiffusionSpec` on every D; the registered self → Fick conversions (dilute closure with its own discrepancy; Darken and Maxwell–Stefan with Γ from an admitted free energy, Γ ≤ 0 never clipped and never evolved without an admitted square-gradient provider, `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; R6X review, S13); the declared kinematic form on every run, the fixed-domain approximation inside its declared swelling-strain bound with its error bound reported, and a deforming-domain query beyond it refused `FCHEM-RUNG-TRANSPORT-KINEMATICS` (R6X review, S09); unit tests on GF-51 (0.7614, 0.6156, −0.0500) and GF-52 (ratio 0.55); property test: with no booked reaction, per-species mass closes across reservoirs to 1e-12 for random inventories (reactions close §39.2's stoichiometric balance instead; R6X review, S10); metamorphic: a frame change leaves the mass history invariant (binary, and G-RUNG-51's ternary case per species), and splitting one species into two identical bins leaves accumulation unchanged; G-RUNG-51 (its M2 arms) and G-RUNG-52 with PD-151, PD-152, PD-418 and PD-637 failing; `FCHEM-RUNG-DIFFUSION-KIND`, `FCHEM-RUNG-SOURCE-UNRESOLVED`; e2e: the J-B-05 migration stage logs per-species accumulation and the extremal range in JSON-lines
 - [ ] Every child (BD-353.01–BD-353.11) is closed with its cited evidence.
 - [ ] The close-out child BD-353.11's evidence bundle is cited in this bead's close reason.
+- [ ] G-RUNG-51’s ternary frame PD-637 fails alongside the existing PD-151, PD-152 and PD-418 checks (§16.6, §50.2).
--- notes before
+++ notes after
@@ -5 +5,2 @@
 container: earlier body archived at planning/beads/archive/BD-353.md
+beads PRP: PRP-041
```

### PRP-001 BD-354.02 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- title before
+++ title after
@@ -1 +1 @@
-BD-354.02 Implement the eight `MigrantTransition` kinds with declared rate and reverse laws
+BD-354.02 Implement the ten `MigrantTransition` kinds with declared rate and reverse laws
--- description before
+++ description after
@@ -1,2 +1,2 @@
-# BD-354.02 Implement the eight `MigrantTransition` kinds with declared rate and reverse laws
+# BD-354.02 Implement the ten `MigrantTransition` kinds with declared rate and reverse laws
 
@@ -8,4 +8,3 @@
 ## Purpose and background
-All ten `MigrantTransition` kinds (live §39.2; `beads PRP` added `CounterfaceTransfer` and `SurfaceMigration`; this
-child's title predates that addition):
+All ten `MigrantTransition` kinds (§39.2; beads PRP added `CounterfaceTransfer` and `SurfaceMigration`):
 1. `Sorption { species, face }` (reversible: desorbs back to same reservoir)
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: updated MigrantTransition enum from 8 to all 10 live §39.2 variants (adding CounterfaceTransfer and SurfaceMigration per beads PRP); superseding acceptance item appended
+beads PRP: PRP-001
```

### PRP-001 BD-354.08 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -32,3 +32,3 @@
   `journey: "J-B-05"`, `stage`, `crate`, `git_rev`, `inputs`, `outcome`, `refusal`, `colour`, `grants`, `policy`,
-  `budget`, `elapsed_ms`), with the transition, per-reservoir amounts, the water view, element closure and the
+  `budget`, `elapsed_ms`), with the transition, per-reservoir amounts including `counterface`, the water view, element closure and the
   residue in the payload; `crates_exercised` names `fchem-durability`.
--- acceptance before
+++ acceptance after
@@ -3 +3,2 @@
 - [ ] Supersedes item 1's "(§37.2 lists no J-B-05 directory)" clause: live §37.2 names data/journeys/j-b-05/ (owned downstream by BD-172); the fixture stays bead-owned in that directory's schema until BD-172 reruns the segment (§56.0 rule 3)
+- [ ] The §56.0 receipt's per-reservoir amounts include counterface, together with the existing ledger, water, closure and residue fields (§39.2).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: fixed stale pre-D1 §37.2 J-B-05 claim against live §37.2 (data/journeys/j-b-05/, BD-172); superseding acceptance item appended
+beads PRP: PRP-001
```

### PRP-039 BD-400.11 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -21,4 +21,4 @@
    rule 7's status, with the blocked decision it serves and its re-open trigger per live §56.7 item 5 ("the failed
-   arm recorded green on a later candidate or, where the data were absent, their admission"; here, G-RUNG-61's
-   failed M2 arm green or PROT-DSC-60 data admitted). BD-175's portfolio record carries the
+   arm recorded green on a later candidate or, where the data were absent, their admission"). The trigger for this
+   M2 synthetic shelving is G-RUNG-61's failed synthetic arms recorded green on a later candidate. BD-175's portfolio record carries the
    §54.9 module table from M2, and G-WEDGE-04 row 5 checks it at the M4 exit. The month-24 graduation or shelving
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Copies of the §54.9 record with author, reviewer or rationale removed are each refused at validation (§47.3) and logged Refused; the honest record validates
+- [ ] For early shelving because the G-RUNG-61 M2 synthetic arms failed, re-open after those arms are recorded green on a later candidate (§56.7 item 5). Data admission applies where absent data caused the shelving.
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R6 agy_p4: narrowed Parent clause to §54.9 portfolio row (CONTRACT.md owned by .04/.09) and aligned re-open trigger with live §56.7 item 5 (wording only)
+beads PRP: PRP-039
```

### PRP-001 BD-354.01 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: updated Inputs to six live §16.4/§39.2 reservoirs (incl. counterface), aligned WaterView property with live §56.0 rule 3 and dropped drifted line numbers; acceptance item appended
+beads PRP: PRP-001
```

### PRP-001 BD-354.03 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: aligned reservoirs (6 incl. counterface) and transfer kinds (incl. CounterfaceTransfer, SurfaceMigration) with live §39.2 and added stoichiometric Binding to the Mass-bin refusal unit test and Failure modes (§16.4); clarifying acceptance item appended
+beads PRP: PRP-001
```

### PRP-024 BD-169.01 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: updated Files to cite live §37.2 (BD-169, BD-400; beads PRP), dropping the resolved BD-170 slip note (wording only)
+beads PRP: PRP-024
```

### PRP-024 BD-400.12 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added Shelved-form FCHEM-PROT-SUPERCOOL-UNMODELLED and FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED refusals to Design, E2E and Failure modes (matching Acceptance item 2) and updated Files to cite live §37.2 (BD-169, BD-400; beads PRP)
+beads PRP: PRP-024
```

### PRP-044 BD-171.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: aligned PASS Continue action with live §54.0 rule 7 (beads PRP) and added BD-011 to Plan refs (wording only)
+beads PRP: PRP-044
```

### PRP-015 row reference FW-38.11 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -3,3 +3,3 @@
 ## Parent and clause delivered
-Parent: **FW-38** M3: Comfort mode, failure envelopes and identifiability design (§56.6 row 38; WP-18, WP-20, WP-32,
+Parent: **FW-38** M3: Comfort mode, failure envelopes and identifiability design (§56.6 row 39; WP-18, WP-20, WP-32,
 WP-41; M3). Delivers the Opens-on item "BD-175's §54.9 module table for the module record": §54.9 names "The M3 bead
@@ -68,3 +68,3 @@
 §26.5; §26.6; §27.4; §38.10; §50.2 (G-GYM-60); §51.1 (KILL-GYM-150…152); §54.0 rule 7; §54.6; §54.9 module
-table; §56.7 item 5; ADR-063; E036; §56.6 rows 3, 10 and 38. Beads: BD-175, FW-38.03, FW-38.06, FW-38.08, FW-38.09,
+table; §56.7 item 5; ADR-063; E036; §56.6 rows 3, 10 and 39. Beads: BD-175, FW-38.03, FW-38.06, FW-38.08, FW-38.09,
 FW-38.10; consumer FW-10.10.
--- notes before
+++ notes after
@@ -6 +6,2 @@
 beads PRP: PRP-015
+beads PRP: PRP-015 row reference
```

### PRP-015 row reference FW-38.12 tracker edit

Handoff: unassigned to a concurrent polisher.

```diff
--- description before
+++ description after
@@ -3,3 +3,3 @@
 ## Parent and clause delivered
-Parent: **FW-38** M3: Comfort mode, failure envelopes and identifiability design (§56.6 row 38; WP-18, WP-20, WP-32,
+Parent: **FW-38** M3: Comfort mode, failure envelopes and identifiability design (§56.6 row 39; WP-18, WP-20, WP-32,
 WP-41; M3). Delivers the Closes-on cell: "G-GYM-60, G-GYM-61, G-GYM-62".
@@ -77,2 +77,2 @@
 §26.6; §38.10; §50.2 (G-GYM-60, G-GYM-61, G-GYM-62); §52.1 (F3); §52.2 (RISK-07); §54.0 rules 2, 5 and 7; §54.9;
-§56.0 rules 1 and 4; §56.6 row 38. Beads: FW-38.01–FW-38.11; FW-49.05 (the M3 exit's no-data inventory).
+§56.0 rules 1 and 4; §56.6 row 39. Beads: FW-38.01–FW-38.11; FW-49.05 (the M3 exit's no-data inventory).
--- notes before
+++ notes after
@@ -6 +6,2 @@
 beads PRP: PRP-015
+beads PRP: PRP-015 row reference
```

### PRP-026 BD-307.08 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -33,2 +33,4 @@
 KILL-RUNG-40 `UNMEASURED-KILLED` at month 12; under it this child writes the per-observable `Unavailable` records.
+After seal-order exclusion, use `Unavailable` when no eligible clusters remain and `Underpowered` when some remain
+below the sealed design's requirement (§20A.6).
 Per-slot admission and any SRP grant (G-RUNG-06, BD-117, and §12.5) are out of scope.
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: completed live §54.0 rule 7 three-field mapping on pass and UNMEASURED-KILLED (beads PRP) and aligned grant-invariance property with live §56.0 rule 3; acceptance item appended
+beads PRP: PRP-026
```

### cc_p8 Q#17 BD-308.01 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -48,4 +48,8 @@
 
+Add §45.5 per-operation rows to `crates/fchem-formulation/CONTRACT.md` (`## Determinism class`) for CandidateDesign.architecture and the layer, interface and geometry record operations.
+Declare each operation's applicable numerical and replay properties (BD-604, CG5-01).
+
 ## Tests
 ### Unit
+- Read back every added operation's §45.5 row. A missing row or missing required property fails.
 - Every public item of the new records (§56.0 rule 3): construction, content hash, round trip.
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Round-trip property uses a seeded PRNG generator with concrete default 512 architectures [U] and prints the failing seed (§56.0 rule 3)
+- [ ] List each newly public operation for CandidateDesign.architecture and the layer, interface and geometry record operations in fchem-formulation/CONTRACT.md under Determinism class. The read-back test checks its §45.5 numerical and replay properties (BD-604, CG5-01).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R6 agy_p4: added concrete [U] default case count and failing-case seed print per live §56.0 rule 3; acceptance item appended
+beads PRP: cc_p8 Q#17
```

### cc_p8 Q#17 BD-308.02 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -37,4 +37,8 @@
 
+Add §45.5 per-operation rows to `crates/fchem-claim/CONTRACT.md` (`## Determinism class`) for the public operations for SlotSemantics::Tensor and TensorSpec.
+Declare each operation's applicable numerical and replay properties (BD-604, CG5-01).
+
 ## Tests
 ### Unit
+- Read back every added operation's §45.5 row. A missing row or missing required property fails.
 - Every public item of `TensorSpec` (§56.0 rule 3): construction, content hash, round trip; a nested Tensor component
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] TensorSpec round-trip property uses a seeded PRNG generator with concrete default 512 specs [U] and prints the failing seed (§56.0 rule 3)
+- [ ] List each newly public operation for the public operations for SlotSemantics::Tensor and TensorSpec in fchem-claim/CONTRACT.md under Determinism class. The read-back test checks its §45.5 numerical and replay properties (BD-604, CG5-01).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added concrete [U] default case count and failing-case seed print per live §56.0 rule 3; acceptance item appended
+beads PRP: cc_p8 Q#17
```

### cc_p8 Q#17 BD-308.03 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -30,4 +30,8 @@
 
+Add §45.5 per-operation rows to `crates/fchem-claim/CONTRACT.md` (`## Determinism class`) for any new public tensor-fill operations.
+Declare each operation's applicable numerical and replay properties (BD-604, CG5-01).
+
 ## Tests
 ### Unit
+- Read back every added operation's §45.5 row. A missing row or missing required property fails.
 - Tensor admission: equal order, symmetry, component semantics and frame admits; an exact rotation into the slot frame
--- acceptance before
+++ acceptance after
@@ -6 +6,2 @@
 - [ ] Exact-rotation property uses a seeded PRNG generator with concrete default 512 cases [U] and prints the failing seed (§56.0 rule 3)
+- [ ] List each newly public operation for any new public tensor-fill operations in fchem-claim/CONTRACT.md under Determinism class. The read-back test checks its §45.5 numerical and replay properties (BD-604, CG5-01).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added concrete [U] default case count and failing-case seed print per live §56.0 rule 3; acceptance item appended
+beads PRP: cc_p8 Q#17
```

### cc_p8 Q#17 BD-308.05 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -43,4 +43,8 @@
 
+Add §45.5 per-operation rows to `crates/fchem-formulation/CONTRACT.md` (`## Determinism class`) for the public architecture optimizer-action operations.
+Declare each operation's applicable numerical and replay properties (BD-604, CG5-01).
+
 ## Tests
 ### Unit
+- Read back every added operation's §45.5 row. A missing row or missing required property fails.
 - An architecture action with no consuming law refuses `FCHEM-PROT-NO-ADMITTED-RUNG`, and the refusal names the gap.
--- acceptance before
+++ acceptance after
@@ -5 +5,2 @@
 - [ ] Architecture-action property uses a seeded PRNG generator with concrete default 512 actions [U] and prints the failing seed (§56.0 rule 3)
+- [ ] List each newly public operation for the public architecture optimizer-action operations in fchem-formulation/CONTRACT.md under Determinism class. The read-back test checks its §45.5 numerical and replay properties (BD-604, CG5-01).
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: added concrete [U] default case count and failing-case seed print per live §56.0 rule 3; acceptance item appended
+beads PRP: cc_p8 Q#17
```

### PRP-046 BD-302.08 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -58,3 +58,3 @@
 - `GateKind` and conformance read-back (`INV-VV-80`, §48.2): `G-RUNG-41` reads back `BD-505`'s declared `GateKind`
-  (never re-declared here), and `check-contracts` reads G-RUNG-41's entry back and finds every arm above with its
+  (never re-declared here), and this bead's read-back test reads G-RUNG-41's entry back and finds every arm above with its
   planted defect and an existing test name; an entry naming a missing test, or an arm without its planted defect,
--- acceptance before
+++ acceptance after
@@ -8 +8,2 @@
 - [ ] G-RUNG-41 reads back BD-505's declared GateKind (INV-VV-80, §48.2; never re-declares it), live §48.2 fixes the conformance entry fields (only formatting syntax [U]), and the ledger property uses a seeded PRNG generator with concrete default 1,000 routes [U] logging the seed in inputs and printing it on failure (§56.0 rule 3)
+- [ ] Supersedes the conformance-content check attributed to check-contracts. This bead’s read-back test fails on a missing arm entry or test name or an omitted required planted defect (§48.2). check-contracts still checks the headings.
--- notes before
+++ notes after
@@ -5 +5,2 @@
 R6 agy_p4: added G-RUNG-41 GateKind read-back from BD-505, narrowed conformance [U] per live §48.2, aligned ledger property with live §56.0 rule 3 and added BD-302.05/BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-046
```

### PRP-046 BD-302.10 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -46,3 +46,3 @@
 - `GateKind` and conformance read-back (`INV-VV-80`, §48.2): `G-RUNG-491` reads back `BD-505`'s declared `GateKind`
-  (never re-declared here), and `check-contracts` reads G-RUNG-491's entry back and finds each M2 arm with its
+  (never re-declared here), and this bead's read-back test reads G-RUNG-491's entry back and finds each M2 arm with its
   planted defect and an existing test name; an entry naming a missing test, or an arm without its planted defect,
--- acceptance before
+++ acceptance after
@@ -7 +7,2 @@
 - [ ] G-RUNG-491 reads back BD-505's declared GateKind (INV-VV-80, §48.2; never re-declares it), live §48.2 fixes the conformance entry fields (only formatting syntax [U]), and PD-634 (§50.2) is recorded as belonging to M3's UniformTSpatialSpecies arm
+- [ ] Supersedes the conformance-content check attributed to check-contracts. This bead’s read-back test fails on a missing arm entry or test name or an omitted required planted defect (§48.2). check-contracts still checks the headings.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: added G-RUNG-491 GateKind read-back from BD-505, narrowed conformance [U] per live §48.2, noted PD-634 as M3-only and added BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-046
```

### PRP-046 BD-303.02 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -45,3 +45,3 @@
   lower density with explicit gas-source accounting; predicting `< 62 kg/m³` without one fails (`PD-142`).
-- Conformance read-back: `check-contracts` reads G-RUNG-41's entry back and finds GF-42 with PD-142 and an existing
+- Conformance read-back: this bead's read-back test reads G-RUNG-41's entry back and finds GF-42 with PD-142 and an existing
   test name; an entry naming a missing test, or GF-42 without PD-142, fails.
--- acceptance before
+++ acceptance after
@@ -7 +7,2 @@
 - [ ] Design step 4 and Evidence include the CG5-01 ## Determinism class rows in crates/fchem-process/CONTRACT.md (matching item 3), live §48.2 fixes the conformance entry fields (only syntax [U]), and the retained-gas property uses a seeded PRNG generator (default 1,000 states [U]) logging the seed in inputs and printing it on failure (§56.0 rule 3)
+- [ ] Supersedes the conformance-content check attributed to check-contracts. This bead’s read-back test fails on a missing arm entry or test name or an omitted required planted defect (§48.2). check-contracts still checks the headings.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: wired missing CG5-01 determinism-row step/Evidence diff, narrowed conformance [U] per live §48.2 and aligned retained-gas property with live §56.0 rule 3; acceptance item appended
+beads PRP: PRP-046
```

### PRP-046 BD-303.03 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -35,3 +35,3 @@
 - `GateKind` and conformance read-back (`INV-VV-80`, §48.2): `G-RUNG-41` reads back `BD-505`'s declared `GateKind`
-  (never re-declared here), and `check-contracts` reads G-RUNG-41's entry back and finds the CO₂ arm with PD-140 and
+  (never re-declared here), and this bead's read-back test reads G-RUNG-41's entry back and finds the CO₂ arm with PD-140 and
   an existing test name; an entry naming a missing test, or the arm without PD-140, fails.
--- acceptance before
+++ acceptance after
@@ -7 +7,2 @@
 - [ ] G-RUNG-41 reads back BD-505's declared GateKind (INV-VV-80, §48.2; never re-declares it), and live §48.2 fixes the conformance entry fields (only formatting syntax [U])
+- [ ] Supersedes the conformance-content check attributed to check-contracts. This bead’s read-back test fails on a missing arm entry or test name or an omitted required planted defect (§48.2). check-contracts still checks the headings.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: added G-RUNG-41 GateKind read-back from BD-505, narrowed conformance [U] per live §48.2 and added BD-505/BD-022 refs; acceptance item appended
+beads PRP: PRP-046
```

### PRP-046 BD-303.04 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- description before
+++ description after
@@ -45,5 +45,3 @@
    (§48.2: "Gates live in the crate under test (`tests/` plus the `CONTRACT.md` conformance list)"; BD-302.08 writes
-   G-RUNG-41's entry, whose §50.2 row requires "GF-40…44 pass"). GF-44 has no planted defect of its own; entry form
-   Live §48.2 fixes the fields (gate id and test names; no planted defect); only formatting syntax is [U] (default:
-   one line per arm, read back by `check-contracts`).
+   G-RUNG-41's entry, whose §50.2 row requires "GF-40…44 pass"). GF-44 has no planted defect; its §48.2 entry names the gate id and the tests. This bead's test reads it back.
 5. Add the moment-evolution operations' `## Determinism class` rows and chosen quadrature scheme to
@@ -60,3 +58,3 @@
   lumped moments run on the free-rise core.
-- Conformance read-back: `check-contracts` reads G-RUNG-41's entry back and finds GF-44 with its three existing
+- Conformance read-back: this bead's read-back test reads G-RUNG-41's entry back and finds GF-44 with its three existing
   property-test names; an entry naming a missing test fails.
--- acceptance before
+++ acceptance after
@@ -7 +7,2 @@
 - [ ] Design step 5 and Evidence include the CG5-01 ## Determinism class rows and quadrature scheme in crates/fchem-process/CONTRACT.md (matching item 3), live §48.2 fixes the conformance entry fields (only syntax [U]), and GF-44 uses a seeded PRNG generator with concrete default 1,000 routes [U] logged in inputs (§56.0 rule 3)
+- [ ] Supersedes the conformance-content check attributed to check-contracts. This bead’s read-back test fails on a missing arm entry or test name or an omitted required planted defect (§48.2). check-contracts still checks the headings.
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: wired missing CG5-01 determinism-row step/Evidence diff, narrowed conformance [U] per live §48.2 and aligned GF-44 property with live §56.0 rule 3; acceptance item appended
+beads PRP: PRP-046
```

### PRP-044 BD-177.06 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -3 +3,2 @@
 R6 agy_p4: aligned KILL-GYM-06 three-field mapping with live §54.0 rule 7 fallback-as-policy (beads PRP) and aligned monotonicity property with live §56.0 rule 3; acceptance item appended
+beads PRP: PRP-044
```

### PRP-026 BD-307.07 tracker edit

Handoff: ROUND_6_agy_p4.

```diff
--- notes before
+++ notes after
@@ -4 +4,2 @@
 R6 agy_p4: removed [U] on Underpowered per live §20A.6 (beads PRP), dropped drifted GOAL-40 line numbers, added G-RUNG-40 GateKind read-back & CONTRACT.md conformance entries + check-contracts diff, and aligned relabelling property with live §56.0 rule 3; clarifying acceptance item appended
+beads PRP: PRP-026
```

## Register disposition checkpoint

| Entry | Result |
|---|---|
| PRP-001 | Plan and current tracker landed. agy_p4 had already supplied several child implementations. |
| PRP-002 | Resolved recheck confirmed. |
| PRP-003 | Resolved recheck confirmed. |
| PRP-004 | Resolved recheck confirmed. |
| PRP-005 | Resolved recheck confirmed. |
| PRP-006 | Applied to plan and affected tracker text. |
| PRP-007 | All 49 forward epics now cite row ordinal and Phase. |
| PRP-008 | Applied to plan and affected tracker text. |
| PRP-009 | Resolved recheck confirmed. |
| PRP-010 | Applied to plan and affected tracker text. |
| PRP-011 | Plan corrected. Live FW-07 and BD-175 carry no wrong QM reference. |
| PRP-012 | Applied to plan and affected tracker text. |
| PRP-013 | Plan only. Both regime refusals retained. |
| PRP-014 | Applied to plan and affected tracker text. |
| PRP-015 | Plan and tracker landed. FW-38 family retained its required M4 virtual arm. PRP-035 merged here. |
| PRP-016 | Applied to plan and affected tracker text. |
| PRP-017 | Resolved recheck confirmed. |
| PRP-018 | Applied to plan and affected tracker text. |
| PRP-019 | Applied to plan and affected tracker text. |
| PRP-020 | Resolved recheck confirmed. |
| PRP-021 | Resolved recheck confirmed. |
| PRP-022 | Confirmed in live tracker. R8 final PASS checkpoint remains unavailable. |
| PRP-023 | Plan and tracker agree on the 694th edge. All four affected children use the ancestor. |
| PRP-024 | Applied to plan and affected tracker text. |
| PRP-025 | Rejected. General §48.2 rule still governs. |
| PRP-026 | Applied to plan and affected tracker text. |
| PRP-027 | Applied to plan and affected tracker text. |
| PRP-028 | Applied to plan and affected tracker text. |
| PRP-029 | Applied to plan and affected tracker text. |
| PRP-030 | Applied in tracker. |
| PRP-031 | Plan and consumers landed. BD-139 and BD-139.05 are waiting for the R8 family line. |
| PRP-032 | Applied to plan and affected tracker text. |
| PRP-033 | Applied to plan and affected tracker text. |
| PRP-034 | Applied to plan and affected tracker text. |
| PRP-035 | Merged into PRP-015. |
| PRP-036 | Resolved recheck confirmed. |
| PRP-037 | Confirmed in live tracker. R8 final PASS checkpoint remains unavailable. |
| PRP-038 | Applied to plan and affected tracker text. |
| PRP-039 | Applied to plan and affected tracker text. |
| PRP-040 | Applied to plan and affected tracker text. |
| PRP-041 | Applied to plan and affected tracker text. |
| PRP-042 | Applied to plan and affected tracker text. |
| PRP-043 | Applied to plan and affected tracker text. |
| PRP-044 | Applied to plan and affected tracker text. |
| PRP-045 | Plan only. Tracker defaults already agree. |
| PRP-046 | Applied to plan and affected tracker text. |
| PRP-047 | Applied to plan and affected tracker text. |
| PRP-048 | Applied to plan and affected tracker text. |
| PRP-049 | Applied to plan and affected tracker text. |
| PRP-050 | Applied in tracker. |
| PRP-051 | Applied to plan and affected tracker text. |
| PRP-052 | Applied to plan and affected tracker text. |
| PRP-053 | Plan landed. BD-075.05 waits for a lane-1 family line. |

The `br` fixes from §3.4 now hold for cc_p1 Q#3, cc_p5 Q#3's plan half, cc_p7 Q#15, cc_p8 Q#17, cc_p8 Q#20 and cc_p9 Q#6. The two incomplete tracker fixes are itemized below. PRP-022 and PRP-037 were checked a second time with live `br show`. Both accepted forms remain in place; cc_p11's complete-log PASS line has yet to land.

## Verification checkpoint

```text
import_beads.py verify (exit 0)
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 694 edges; br: 3052 issues, 694 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md

import_beads.py lint --decomposed (exit 1)
lint: 258 beads; 257 pass; 0 still skeletons; 1 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
 - BD-139: Done-when text not present verbatim; acceptance item 1 is not the Done-when verbatim

check_beads_dag.py (exit 0)
beads 258 edges 694 badcols []
kahn visited 258 of 258 (cycle-free)
beads not reaching their own phase exit: []
beads not reaching BD-180: []
chain BD-016 7
chain BD-075 27
chain BD-142 42
chain BD-180 52
Projections: 75 of 75 OK
§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']
ALL OK

check_plan_ids.py (exit 0)
defined=1883 referenced=1812 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3145]
  UNDEF BET-2              x1   lines [10376]
  UNDEF BET-7              x1   lines [12521]
  UNDEF G-FC-4             x2   lines [8436, 8438]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4774]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7689, 12668, 12826]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12668, 12833]
  UNDEF UA-1               x3   lines [15122, 15136, 15143]
  UNDEF UA-2               x3   lines [15123, 15126, 15134]
  UNDEF UA-3               x3   lines [15127, 15132, 15141]
  UNDEF UA-4               x2   lines [15130, 15134]
  UNDEF UA-5               x1   lines [15142]
  UNDEF UA-6               x1   lines [15131]
  UNDEF UA-7               x1   lines [15133]
  UNDEF UA-8               x1   lines [15135]
  UNDEF UA-9               x1   lines [15138]
beads=258 edges=694 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []

r3x_coverage.py (exit 0)
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []

br dep cycles (exit 0)
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

Appendix K has 1,584 IDs, including 224 planted defects, with zero duplicate ID rows. The 21 undefined-reference diagnostics are identical to the baseline inventory. `git diff --check` passed.

The required verify command regenerates `docs/delivery/beads_graph.json`. The generated diff includes independently logged sibling edits from concurrent polish and the two integration edge changes.

```diff
diff --git a/docs/delivery/beads_graph.json b/docs/delivery/beads_graph.json
index ee45b99..a9a59a8 100644
--- a/docs/delivery/beads_graph.json
+++ b/docs/delivery/beads_graph.json
@@ -1,8 +1,8 @@
 {
  "plan_beads": 258,
- "plan_edges": 693,
+ "plan_edges": 694,
  "br_issues": 3052,
- "br_blocks_edges": 693,
+ "br_blocks_edges": 694,
  "beads": [
   {
    "bd": "BD-001",
@@ -2333,6 +2333,7 @@
    "wp": "WP-35",
    "depends_on": [
     "BD-151",
+    "BD-152",
     "BD-165"
    ]
   },
@@ -13679,7 +13680,8 @@
    "ref": "BD-154.05",
    "br": "fc-bd-154-wqel.5",
    "depends_on": [
-    "BD-154.04"
+    "BD-154.04",
+    "BD-154.06"
    ]
   },
   {
@@ -15045,6 +15047,8 @@
    "br": "fc-bd-172-ecl2.6",
    "depends_on": [
     "BD-172.03",
+    "BD-172.04",
+    "BD-172.05",
     "BD-506"
    ]
   },
@@ -15501,7 +15505,8 @@
    "ref": "BD-177.07",
    "br": "fc-bd-177-metf.7",
    "depends_on": [
-    "BD-177.02"
+    "BD-177.02",
+    "BD-177.03"
    ]
   },
   {
@@ -16357,7 +16362,8 @@
    "br": "fc-bd-187-ca5r.6",
    "depends_on": [
     "BD-187.03",
-    "BD-187.04"
+    "BD-187.04",
+    "BD-187.05"
    ]
   },
   {
@@ -19285,7 +19291,8 @@
    "br": "fc-bd-458-bmgs.5",
    "depends_on": [
     "BD-061.04",
-    "BD-458.01"
+    "BD-458.01",
+    "BD-458.04"
    ]
   },
   {
@@ -25267,8 +25274,7 @@
     "FW-38.03",
     "FW-38.06",
     "FW-38.08",
-    "FW-38.09",
-    "FW-38.10"
+    "FW-38.09"
    ]
   },
   {
```

## Waiting on handoffs

All available family lines were reconciled. The two Claude panes are paused at usage limits and the authorized handoff lines for the following families have yet to land. The user was asked whether to transfer the affected families.

| Lane and missing line | Remaining tracker work |
|---|---|
| cc_p10 or agy_p3, BD-075 | PRP-053 / cc_p5 Q#3: append BD-075.05's two-arm KILL-ID-01 criterion. |
| cc_p11, BD-139 | PRP-031: synchronize BD-139's Done-when and acceptance item 1, and add BD-139.05's writer, missing-kill test and acceptance. This is the only current lint failure. |
| cc_p11, BD-147 | cc_p3 Q#2: replace BD-147.11's old false-positive worked counts in the body and append its superseding detection and false-positive criteria. |

Phase B remains open. The terminal PASS receipt is pending.

## Lead-released tracker handoff

The lead released BD-075, BD-139 and BD-147 to cod_i2 while the Claude polishers are stopped. The R8 pending-fix checkpoint uses live tracker evidence under the same ruling.

### PRP-053 BD-075.05 tracker edit

Handoff: Lead ruling releasing BD-075, BD-139 and BD-147 to cod_i2.

```diff
--- description before
+++ description after
@@ -24,3 +24,4 @@
    - KILL-SUB-01 at each pin.
-   - KILL-ID-01 (fires if the re-key is not invertible; §54.2 "re-key not invertible").
+   - KILL-ID-01 fires if the re-key is not invertible or creates an anchor from a method-unstated row
+     (§8.7, §51.1, §54.2; BD-055, G-ID-02 zero-anchors arm).
    - KILL-CLM-01, KILL-WEDGE-04, KILL-WEDGE-05 and KILL-DATA-05, continuous from commit 1.
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Supersedes item 1's 'KILL-ID-01 (re-key invertible)': KILL-ID-01 fires if the re-key is not invertible (§54.2), and KILL-SUB-03 is recorded per host class from its first process-half disposition (M1; BD-183 for macos-dev, BD-606 for candidate runners; §46.3)
+- [ ] Supersedes item 4's shortened trigger. KILL-ID-01 fires if a re-key is not invertible or creates an anchor from a method-unstated row. Assert both predicates, including G-ID-02’s zero-anchors arm from BD-055 (§8.7, §51.1, §54.2).
--- notes before
+++ notes after
@@ -2 +2,2 @@
 R4 cc_p5: KILL-ID-01 stated as the plan has it (fires if the re-key is not invertible); KILL-SUB-03 per host class from its first process-half disposition (BD-183 macos-dev, BD-606 candidate runners)
+beads PRP: PRP-053
```

### PRP-031 BD-139 tracker edit

Handoff: Lead ruling releasing BD-075, BD-139 and BD-147 to cod_i2.

```diff
--- description before
+++ description after
@@ -36,3 +36,3 @@
 | BD-139.04 | Arm: a roster entry on test after month 36 − H is refused and excluded; an on-time entry is counted | Gate table row "DUR4 enrollment deadline"; acceptance items 8 and 10 (arms) | BD-139.03 |
-| BD-139.05 | Record OPEN-OWN-08, and at 36 months state H, the month 36 − H deadline and the cohort status | OPEN-OWN-08 and its 36-month clauses; acceptance items 4 and 7 | BD-139.04 |
+| BD-139.05 | Record OPEN-OWN-08, and at 36 months state H, the month 36 − H deadline and the cohort status | OPEN-OWN-08, its 36-month clauses and §56.7 cap manifest; acceptance items 4 and 7 | BD-139.04 |
 | BD-139.06 | Record OPEN-OWN-10: the owner's ADR, or that its default governs past month 6 | OPEN-OWN-10; acceptance item 5 | BD-001 |
@@ -75,3 +75,3 @@
 ## Done when (plan text, verbatim)
-OPEN-OWN-04, -05, -08, -10, -11, -12, -13 (b) and -14 each closed by ADR or recorded as governed by its default; if OPEN-OWN-08 sets 36 months, the ruling states the horizon H and the record states the DUR4 enrollment deadline (units on test by month 36 − H, §53.2), whether a §9.6-ascertained cohort is already on test or can enter by then, and that a full 36-month horizon needed launch-time enrollment, so an unreachable H is recorded at month 6, not discovered at month 36; a planted roster entering after month 36 − H is refused (`FCHEM-DUR-OUT-OF-HORIZON`, excluded from the DUR4 denominator; R2 review; beads R1)
+OPEN-OWN-04, -05, -08, -10, -11, -12, -13 (b) and -14 each closed by ADR or recorded as governed by its default; if OPEN-OWN-08 sets 36 months, the ruling states the horizon H and the record states the DUR4 enrollment deadline (units on test by month 36 − H, §53.2), whether a §9.6-ascertained cohort is already on test or can enter by then, and that a full 36-month horizon needed launch-time enrollment, so an unreachable H is recorded at month 6, not discovered at month 36; a planted roster entering after month 36 − H is refused (`FCHEM-DUR-OUT-OF-HORIZON`, excluded from the DUR4 denominator; R2 review; beads R1); when OPEN-OWN-08 caps the plan at 24 months, the record writes the cap's branch manifest listing each applicable M5/M6 kill (§54.10, §56.7 item 5; beads PRP)
 
--- acceptance before
+++ acceptance after
@@ -1,3 +1,4 @@
-- [ ] OPEN-OWN-04, -05, -08, -10, -11, -12, -13 (b) and -14 each closed by ADR or recorded as governed by its default; if OPEN-OWN-08 sets 36 months, the ruling states the horizon H and the record states the DUR4 enrollment deadline (units on test by month 36 − H, §53.2), whether a §9.6-ascertained cohort is already on test or can enter by then, and that a full 36-month horizon needed launch-time enrollment, so an unreachable H is recorded at month 6, not discovered at month 36; a planted roster entering after month 36 − H is refused (`FCHEM-DUR-OUT-OF-HORIZON`, excluded from the DUR4 denominator; R2 review; beads R1)
+- [ ] OPEN-OWN-04, -05, -08, -10, -11, -12, -13 (b) and -14 each closed by ADR or recorded as governed by its default; if OPEN-OWN-08 sets 36 months, the ruling states the horizon H and the record states the DUR4 enrollment deadline (units on test by month 36 − H, §53.2), whether a §9.6-ascertained cohort is already on test or can enter by then, and that a full 36-month horizon needed launch-time enrollment, so an unreachable H is recorded at month 6, not discovered at month 36; a planted roster entering after month 36 − H is refused (`FCHEM-DUR-OUT-OF-HORIZON`, excluded from the DUR4 denominator; R2 review; beads R1); when OPEN-OWN-08 caps the plan at 24 months, the record writes the cap's branch manifest listing each applicable M5/M6 kill (§54.10, §56.7 item 5; beads PRP)
 - [ ] Every child (BD-139.01–BD-139.13) is closed with its cited evidence.
 - [ ] The close-out child BD-139.13's evidence bundle is cited in this bead's close reason.
+- [ ] When OPEN-OWN-08 sets the 24-month cap, cite BD-139.05’s branch manifest and verify that it lists every applicable §54.10 M5/M6 kill. A planted manifest missing an applicable kill fails (§56.7 item 5).
--- notes before
+++ notes after
@@ -6 +6,2 @@
 container: earlier body archived at planning/beads/archive/BD-139.md
+beads PRP: PRP-031
```

### PRP-031 BD-139.05 tracker edit

Handoff: Lead ruling releasing BD-075, BD-139 and BD-147 to cod_i2.

```diff
--- description before
+++ description after
@@ -50,2 +50,5 @@
 
+6. Under the 24-month cap, write the §56.7 item 5 branch manifest with each M5/M6 kill applicable under §54.10.
+   Bind it to the OPEN-OWN-08 record. FW-10.10 reads that list at M4 and preserves completed measured outcomes.
+
 ## Files
@@ -56,3 +59,4 @@
 ### Unit
-None, because an owner ruling holds no code. The enrollment check is BD-139.03's.
+The owner ruling holds no code. The enrollment check is BD-139.03's. Validate a complete 24-month branch
+manifest and reject a planted manifest missing an applicable M5/M6 kill.
 ### Property and metamorphic
@@ -73,3 +77,4 @@
 month 6 with an escalation. If the owner sets 36, the record states H, the month 36 − H deadline, the cohort status
-and the launch-enrollment note, records any unreachable H now, and cites the late-roster arm rerun with that H.
+and the launch-enrollment note, records any unreachable H now, and cites the late-roster arm rerun with that H. If the owner sets 24 months, publish the branch manifest with
+every applicable M5/M6 kill (§54.10, §56.7 item 5).
 
@@ -77,3 +82,4 @@
 The ADR or default-governs record. If set to 36: H, the month 36 − H deadline, the cohort status and the planted
-late-roster refusal. A close reason specific to BD-139.05 (§56.0 rule 1; CGR-08).
+late-roster refusal. If set to 24: the manifest and ruling digests and the missing-kill validation result.
+A close reason specific to BD-139.05 (§56.0 rule 1; CGR-08).
 
--- acceptance before
+++ acceptance after
@@ -3 +3,2 @@
 - [ ] Close reason specific to BD-139.05 (§56.0 rule 1; CGR-08)
+- [ ] Under a 24-month OPEN-OWN-08 ruling, publish the branch manifest with every applicable M5/M6 kill and the ruling digest. The planted missing-kill manifest fails. Preserve the 36-month and default-governs paths (§54.10, §56.7).
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p3: e2e None line now says what a failing check prints
+beads PRP: PRP-031
```

### cc_p3 Q#2 BD-147.11 tracker edit

Handoff: Lead ruling releasing BD-075, BD-139 and BD-147 to cod_i2.

```diff
--- description before
+++ description after
@@ -32,5 +32,4 @@
   count for (b), the honest pass count for (c)); its seed count; and its evaluation rule. Each seed draws one dataset
-  directly from the world, so no integrator runs and no step bound applies. [U: the plan names no G-DUR-02 seed count;
-  default: CGR-80's worked counts (§48.2), 500 honest seeds accepting ≤ 11 failures at a 0.01 false-failure rate and
-  200 seeds accepting ≥ 170 detections at power 0.90, frozen in the registration.]
+  directly from the world, so no integrator runs and no step bound applies. Register arm (b)'s ≥ 170 detections in 200 seeds at 0.90 power and arm (c)'s ≤ 38 false positives in 500 seeds
+  at the ≤ 0.05 target (§37.5, §48.2 CGR-80, FW-05.01). Report arm (a)'s exact binomial interval.
 
--- acceptance before
+++ acceptance after
@@ -4 +4,2 @@
 - [ ] Each sampled arm (a)–(c) registers its start world, estimator, seed count and evaluation rule before any run (§9.8; CGR-80); no step bound applies, since each seed draws one dataset directly
+- [ ] Supersedes the previous seed-count default. G-DUR-02 (b) accepts at ≥ 170 detections out of 200 at 0.90 power. The one-channel (c) arm accepts at ≤ 38 false positives out of 500 at the 0.05 false-positive target. Arm (a) reports its exact binomial interval (§37.5, §48.2; FW-05.01).
--- notes before
+++ notes after
@@ -1 +1,2 @@
 R3 cc_p3: frozen-sampling registration (start world, estimator, seed count, evaluation rule); failing-run line; e2e field set, failing-run line, 1 paragraph rewrapped
+beads PRP: cc_p3 Q#2
```

## Final R8 pending-fix checkpoint under the lead ruling

```text
PRP-022 | BD-141.01 title, body, count oracle and acceptance hold 254 canonical codes (80 + 174), 6 named aliases and 32 numeric aliases. The check includes refusal no. 959, FCHEM-CLM-GATE-AS-EVIDENCE.
PRP-037 | BD-100.07 body and superseding criterion require the mixed gate-and-measured-pair plant to refuse FCHEM-CLM-GATE-AS-EVIDENCE, identify the gate citation, record the code in the JSON-lines refusal field and emit no KILL-WEDGE-14 event.
Live read-back passed for all four lead-released edits.
```

Both entries were present at live read-back. No tracker edits were needed for PRP-022 or PRP-037.

## Final verification

```text
import_beads.py verify (exit 0)
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 694 edges; br: 3052 issues, 694 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md

import_beads.py lint --decomposed (exit 0)
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)

check_beads_dag.py (exit 0)
beads 258 edges 694 badcols []
kahn visited 258 of 258 (cycle-free)
beads not reaching their own phase exit: []
beads not reaching BD-180: []
chain BD-016 7
chain BD-075 27
chain BD-142 42
chain BD-180 52
Projections: 75 of 75 OK
§55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']
ALL OK

check_plan_ids.py (exit 0)
defined=1883 referenced=1812 undefined=21 dup_in_K=0
  UNDEF AN-001             x1   lines [112]
  UNDEF BET-1              x2   lines [126, 3145]
  UNDEF BET-2              x1   lines [10376]
  UNDEF BET-7              x1   lines [12521]
  UNDEF G-FC-4             x2   lines [8436, 8438]
  UNDEF GF-1               x1   lines [107]
  UNDEF NL-1               x1   lines [90]
  UNDEF NL-4               x1   lines [1238]
  UNDEF NL-8               x1   lines [2078]
  UNDEF OPEN-GYM-1         x1   lines [4774]
  UNDEF OPEN-OWN-LAB       x4   lines [123, 7689, 12668, 12826]
  UNDEF OPEN-OWN-RIDER     x3   lines [124, 12668, 12833]
  UNDEF UA-1               x3   lines [15122, 15136, 15143]
  UNDEF UA-2               x3   lines [15123, 15126, 15134]
  UNDEF UA-3               x3   lines [15127, 15132, 15141]
  UNDEF UA-4               x2   lines [15130, 15134]
  UNDEF UA-5               x1   lines [15142]
  UNDEF UA-6               x1   lines [15131]
  UNDEF UA-7               x1   lines [15133]
  UNDEF UA-8               x1   lines [15135]
  UNDEF UA-9               x1   lines [15138]
beads=258 edges=694 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
```

All 258 plan beads pass lint. The hierarchy check reports 2,704 children and zero problems. The ID check reports the same 21 undefined-reference diagnostics as baseline and zero Appendix K duplicates. `git diff --check` passed.

PASS PRP INTEGRATION cod_i2 DONE
