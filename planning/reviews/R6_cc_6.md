# R6 plan review: cc_6

Reviewer cc_6 (Claude), round R6. The prompt is `planning/brenner/intake/MO-07-plan-review-R6.md`, focus row cc_6,
parts (a)–(d).

**What I reviewed.**
- `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: 15,206 lines (`wc -l`), byte-identical to
  `planning/reviews/snapshots/PLAN_R5.md` (`cmp` prints nothing).
- The R4→R5 diff (`diff -u snapshots/PLAN_R4.md snapshots/PLAN_R5.md`: 1,961 lines, 138 hunks).
- `R5_CONSOLIDATION_LOG.md` as it stands on disk: its corrections C1–C6, items X1–X9, the §7 residue sweep and the
  §8 checker outputs.
- `R5_FIX_J-STAT1_LOG.md`, `R5_FIX_INTEGRATION_BRIEF.md` and `R5_cc_5.md`, where a finding touched them.
- I did not read the other R6 reviews, so this review is independent of them.

**Method.**
- **Reading order.** I read the plan as its first implementer would:
  - Part 0 (25–358) and Part I (361–933);
  - §6.4–§6.9 (1106–1287) and §9.7–§9.8 (1836–1905);
  - Part IX: §54.0–§54.4 (11143–11290), §54.15–§54.16 (11523–11660), §56.0–§56.7 (11757–12497);
  - then the sections the early beads and the R5 changes cite: §12.5, §20.3–§20.4, §20A.6–§20A.7, §21.4, §29.6,
    §37.5–§37.6, §38.5, §38.7, §39.3, §39.10, §43.4, §45.1, §45.5–§45.6, §46.1, §48.2, §50, §51.0–§51.1 and
    Appendix K.
- **Part (c).** I re-ran the R5 consolidation sweep's patterns with my own regexes, and added patterns for each
  rule R5 replaced (§4.4).
- **Part (d).** I drew the seeded sample with the order's command. Read-only helper agents traced part of the sample.
  Their traces are process provenance, not evidence. I re-read the plan text behind every verdict and every finding
  below, and I overrode one helper verdict (S01 at 2901; §4.6).
- **Checkers.** I ran all three with `python3 -I -B`, so no bytecode was written. I ran `check_beads_dag.py` on six
  planted mutations and on the fix proposed in R6-cc_6-01 (§4.1–§4.2).

**Conventions.**
- A bare number is a plan line.
- Many diffs below touch long table rows. In those diffs:
  - each `-` line is an exact, contiguous substring of the cited line, and the `+` line replaces exactly that
    substring;
  - a multi-line `-` block is a run of whole lines.
- Before finishing this file, I checked every `-` text against the plan with a read-only script
  (`verify_diffs.py`). Each of the 20 occurs exactly once, at the line cited.
- **Severity** follows the order's definitions:
  - **High:** an implementer who follows the plan builds the wrong thing, meets a contradiction the text cannot
    resolve, or produces a claim the epistemic contract forbids.
  - **Medium:** a real defect with a local fix that the plan's own rules already determine.
  - **Low:** wording, residue or an index row.
- **Writes.** This file is the only thing I wrote in any repository. My scratch files went to this session's
  scratchpad, outside every repository: the diff, the mutated plans and their outputs, and three read-only scripts.
  Nothing was deleted.

---

## 1. Verdict

**STEADY.** I found no Critical or High finding: 3 Medium and 5 Low. None is structural. Each fix is a local text
or edge change of a kind the plan already makes elsewhere, and none loosens an epistemic rule.

- **R6-cc_6-01 (Medium). BD-451 registers its R5 envelope gate without depending on BD-505.**
  - R5 gave BD-451 (G-CLM-71's M1 arm, PD-121) a `StochasticOperatingCharacteristic` gate (12157).
  - The gate kinds and the OC-envelope driver that judges such a gate are built in BD-505 (12123). BD-505 is not an
    ancestor of BD-451.
  - §50.0 check rule 7 requires a current CGR-80 envelope receipt for this gate kind (10366–10367).
  - The only other beads with such gates, BD-159 and BD-402, already have BD-505 as an ancestor.
  - Adding the edge passes every DAG check and leaves the M1 and M2 critical chains unchanged (the checker's
    `chain BD-142 41` and `chain BD-180 51`).
- **R6-cc_6-02 (Medium). One request, two refusal codes.** R5's §9.7 rule and its trigger cells refuse a prognosis
  "offered as a qualified claim" with `FCHEM-DUR-SERVICE-LIFE`, and say that emitting one fires KILL-WEDGE-05. The
  sites are 1876–1877, the §38.7 row 7553 and the §39.10 row 7937. G-DUR-80 (a), BD-504 and Appendix K route the
  same qualification request to `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` (1894, 10584, 12279, 14999).
  - A test written to one text fails the other.
  - Either reading is fail-closed, so this is not High.
- **R6-cc_6-03 (Medium). A09's gate cannot be built as written.**
  - G-GYM-44 bounds a "false-transfer rate" that no text defines, and it has no planted defect (10615, 640, 5268).
  - Its refusal code means something else in Appendix K (14972).
  - Its "polyol families" example contradicts J-B's OPEN-OWN-10 default, which pools nothing across polyol families
    (7772–7773).
- **R6-cc_6-04 … -08 (Low).**
  - **-04:** G-RUNG-60's home row keeps EP-09's mislabel "passivity and causality (CG0-10)" (3689).
  - **-05:** S11 residue: through-Tg behaviour "comes only from a measured master curve" (3634–3635, 7543).
  - **-06:** AR10 residue in three places (5405, 9816, 3998). §45.1's cross-scope pairing rule (9249–9250) also has
    no positive test.
  - **-07:** The §54.15 scientific-capability scorecard still lists G-RUNG-40, now a `UtilityComparison`, among
    "Slot admissions" (11583).
  - **-08:** §54.2–§54.4's acceptance lists omit 44 register gates whose §50 phase cell names that milestone. Among
    them are G-GYM-50 (S07's gate), G-DUR-80 and G-PORT-102. The plan never says these lists are not the register.

**Part (a), the R5 epistemic change.** It is coherent end to end apart from R6-cc_6-02 and the scorecard label in
R6-cc_6-07:
- utility kills revoke no grant;
- GR-8 and `EndpointValidation` come only from an endpoint-risk record;
- the joint seal binds G-RUNG-40, G-RUNG-140 and G-GYM-40 arm (r);
- only a conforming `ConditionalPrognosis` is exempt from KILL-WEDGE-05 and `FCHEM-DUR-SERVICE-LIFE` (§4.3).

**Part (b), no-runner delivery.** It reads consistently in §37.5, §43.4, §46.1, §50, §51, §54.3, §56.7 and the
twelve affected beads. Every no-runner form cites only beads that are its ancestors (§4.4).

**Part (c), residue.** Every rule R5 replaced greps clean except the five Low sites above (§4.5).

**Part (d), the R3X sample.**
- All five of R5's PARTIAL entries (S07, D11, AR04, AR16, AR20) are now REFLECTED.
- The fresh seed-6 sample of 15 has 10 REFLECTED, 5 PARTIAL (S01, S11, EP-18, AR10, A09) and 0 MISSING. Each
  PARTIAL rests on one of the findings above.
- D11 falls at sample position 60, so it is traced in both tables (§4.6).

**Checkers.**
- `check_plan_ids.py`, `check_beads_dag.py` and `r3x_coverage.py` all exit 0 on the plan.
- `check_beads_dag.py` exits 1 on each of the six planted mutations: a forward dependency, a no-runner list drop, a
  cut exit edge, a removed bead marker, a removed recorder phrase, and a no-runner bead without its recorder ancestor.

---

## 2. Findings

| ID | Severity | Section | Problem | Fix |
|---|---|---|---|---|
| R6-cc_6-01 | Medium | §56.4 BD-451 (12157); BD-505; §50.0 check rule 7 (10366–10367); §56.1 (11813) | BD-451's R5 arm registers PD-121's selected-confirmation envelope as a `StochasticOperatingCharacteristic` gate (§48.2). `GateKind` and the OC-envelope driver that judges it are BD-505's, and BD-505 is not an ancestor of BD-451 (`ancestors()` in `plan_beads_parse.py`). Check rule 7 needs a current CGR-80 envelope receipt for that kind, so BD-451 cannot close on its own evidence (§56.0 rules 1 and 4). BD-159 and BD-402, the other beads with such gates, already descend from BD-505 | Add the edge BD-451 → BD-505 (row order holds: BD-505's row is 12123, above BD-451's at 12157; no cycle). Name the driver in the Done-when and update the §56.1 edge count to 668. A checker run on the patched plan passes (§4.2) |
| R6-cc_6-02 | Medium | §9.7 (1875–1877); §38.7 (7553); §39.10 (7937); INV-DUR-80 (1893); G-DUR-80 (a) (1894, 10584); BD-504 (12279); App. K (14999) | §9.7 and the two trigger cells refuse a prognosis "offered as a qualified claim" with `FCHEM-DUR-SERVICE-LIFE` and fire KILL-WEDGE-05 on emission. G-DUR-80 (a) and BD-504 refuse the same qualification request with `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`. App. K 14999 also gives NOT-QUALIFIED "a bare lifetime", which §9.7 and G-DUR-80 (e) give to SERVICE-LIFE | Let the object and the request decide. A conforming prognosis requested as a qualified claim, grant, DUR rung or decision → NOT-QUALIFIED, refused before emission, no kill (G-DUR-80 (a)). A bare time or a non-conforming prognosis → SERVICE-LIFE, and KILL-WEDGE-05 if emitted. Edit §9.7, both trigger cells, App. K 14999 and INV-DUR-80's enforcement cell to match |
| R6-cc_6-03 | Medium | §28A.1 A09 (5268); BET-48 (640); G-GYM-44 (10615); App. K FCHEM-CLM-PROXY-TRANSFER (14972); §39.3 OPEN-OWN-10 default (7772–7773) | (1) G-GYM-44's pass predicate bounds a "false-transfer rate" that no text defines. (2) The gate has no planted defect, against Part 0 rule 14 (194) and §54.0 rule 2 (11162–11163). (3) A09's refusal `FCHEM-CLM-PROXY-TRANSFER` means "a formulation claim citing only proxy gates" in App. K. (4) A09 pools "polyol families", which J-B's default forbids: "nothing is pooled across them: not cards, not calibrations, not scores" | Define the rate through §12.5: the share of sealed held-out families in which the pooled model would issue a permission that the family's own risk contract fails. Plant a pooled model that declares a neighbour validated. Widen the App. K meaning. Scope the polyol example to an owner ruling on OPEN-OWN-10 |
| R6-cc_6-04 | Low | §20.4 G-RUNG-60 home row (3689) | "passivity and causality (CG0-10) hold" mislabels CG0-10, which is causality (Kramers–Kronig). Passivity is CG0-80 (EP-09, R5-cc_5-15). §20.4's own text gets this right (3675–3676: "CG0-10 for causality, CG0-80 for passivity") | "causality (CG0-10) and passivity (CG0-80) hold" |
| R6-cc_6-05 | Low | §20.3 (3634–3635); §38.7 THROUGH-TG fix column (7543) | S11 residue. "Through-Tg DMA behaviour comes only from a measured master curve" predates §20.4. From M3, the multiphase provider answers inside its admitted hull, never across an unbracketed Tg band (3677–3682). For J-B's two-Tg film a single master curve across Tg is exactly what `FCHEM-PROT-TWO-TG` refuses | Add the §20.4 route at both sites |
| R6-cc_6-06 | Low | §29.6 [503] fix column (5405); Part VII index (9816); §21.4 (3997–3998); G-GYM-101 (10595) | AR10 residue. (1) [503]'s fix "C1 pairing" contradicts §45.1: "Pairing across two different replay scopes is not refused on that ground alone; it needs the coupling design of §45.6" (9249–9250). (2) The Part VII index row's "-12 weakest-owner class" restates the replaced total order; INV-SUB-12 now says only replay scope is ordered (13896). (3) "C0 exact rational or interval" calls an interval exact; §45.1 calls it "a certified enclosure of nonzero width, not an exact value" (9219). (4) No test accepts a cross-scope pair under a coupling contract, so the §45.1 rule has only its refusal direction | Fix the three texts. Add a positive and an uncontrolled-class arm to G-GYM-101 |
| R6-cc_6-07 | Low | §54.15 scientific-capability scorecard (11583) | "Slot admissions (G-RUNG-06, -40)" calls G-RUNG-40 an admission. Since R5 it is the SRP `UtilityComparison`, and grants come only from §12.5 admission (10607; §54.4 11285: "G-RUNG-40 is its `UtilityComparison`") | "Slot admissions (G-RUNG-06), each with its `UtilityComparison` printed beside it (G-RUNG-40 for SRP slots; §12.5 item 2b)" |
| R6-cc_6-08 | Low | §54.0 rule 2 (11168–11169); §54.2–§54.4 acceptance lists | 44 register gates whose §50 phase cell names M0 (10), M1 (17) or M2 (17) are absent from that milestone's acceptance list (list in §3). R5 fixed two such omissions (R5-cc_5-09), but the pattern is general. The plan never says the lists are not the register. The phase evaluator generates arms from the register (G-VV-100) and every owning bead reaches its exit, so no gate goes unenforced | One sentence in §54.0 rule 2: the acceptance lists are not the register, and every §50 gate whose phase cell names a milestone is required at its exit |

---

## 3. Revisions

### R6-cc_6-01 (Medium): BD-451's envelope gate without BD-505

**Analysis.**
- **What BD-451 registers.** R5 (J-STAT1) rewrote PD-121's winner's-curse arm. The selected confirmation must reach
  ≥ 34/37 "in at most 5 of 400 sealed frames, an exact-count envelope registered as a
  `StochasticOperatingCharacteristic` gate (§48.2), which the as-if-unselected mutant fails" (12157). G-CLM-71's
  register row says the same (10569).
- **What the gate kind needs.**
  - BD-505 builds "`GateKind` on every register gate (INV-VV-80) and the OC-envelope driver in `fchem-vv`" (12123;
    G-VV-CGR-80, 10100).
  - §50.0's check rule 7 requires "a current CGR-80 envelope receipt" for a battery gate of this kind
    (10366–10367).
- **The missing edge.**
  - BD-451's only dependency is BD-450. BD-505 is not among its ancestors (`ancestors(deps, 'BD-451')`).
  - BD-505's row (12123) is above BD-451's (12157) in the table, at parser positions 121 and 145, and BD-505 does
    not descend from BD-451. The edge therefore keeps row order and adds no cycle.
- **The pattern elsewhere.** The other two beads that register this gate kind, BD-159 and BD-402, both have BD-505
  as an ancestor (my scan over every bead whose Done-when names `StochasticOperatingCharacteristic`, "OC envelope"
  or "operating-characteristic envelope").
- **The fix passes the checker.** `mG_451_dep_505.md` in the scratchpad carries only this edge. On it,
  `check_beads_dag.py` exits 0 with `ALL OK`: 668 edges, `chain BD-142 41` and `chain BD-180 51`, unchanged from the
  plan (§4.2).

**Rationale.**
- Under §56.0 rule 1, "no close reason cites a gate before that gate's record exists". Under rule 4, a gate bead
  closes only on a recorded measurement of every arm.
- As written, BD-451 can be picked up in parallel with BD-505 and cannot finish. §54.3 counts PD-121 in G-CLM-71's
  M1 arm toward the M1 exit (11265), so the arm is on the M1 path.

```diff
@@ 12157 (BD-451, dependency cell)
-| BD-451 | Predictive guarantees and selection scope at the grant layer (`fchem-claim`; §6.4; R3X review, EP-01) | WP-05 | BD-450 |
+| BD-451 | Predictive guarantees and selection scope at the grant layer (`fchem-claim`; §6.4; R3X review, EP-01) | WP-05 | BD-450, BD-505 |
@@ 12157 (BD-451, Done-when)
-an exact-count envelope registered as a `StochasticOperatingCharacteristic` gate (§48.2), which the as-if-unselected mutant fails
+an exact-count envelope registered as a `StochasticOperatingCharacteristic` gate (§48.2) and judged by BD-505's OC-envelope driver, which the as-if-unselected mutant fails
@@ 11813 (§56.1 FACT)
-and 667 dependency edges.
+and 668 dependency edges.
```

The integrator should also record the added edge where §56.1 lists edges added by review rounds. The R6 row of
Part 0's history table belongs to the consolidator.

### R6-cc_6-02 (Medium): one qualification request, two refusal codes

**Analysis.**
- **The R5 rule (§9.7).** R5 (X1, C4) wrote: "Only a conforming prognosis is exempt from KILL-WEDGE-05 and
  `FCHEM-DUR-SERVICE-LIFE`: every other field-time or service-life statement (bare, "lasts N years"; offered as a
  qualified claim; or a prognosis whose model set misses its bank) is refused with `FCHEM-DUR-SERVICE-LIFE`, and
  emitting one fires KILL-WEDGE-05" (1874–1877). The §38.7 and §39.10 trigger cells repeat "bare, offered as a
  qualified claim, or a prognosis whose model set misses its sealed bank" (7553, 7937).
- **The gate and bead.** They send the same request elsewhere.
  - G-DUR-80 (a): C141's prognosis "is marked `Nonidentifiable`, while a qualification request on it refuses
    `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED`" (1894; 10584 says the same). Arm (e) shows this prognosis is conforming.
  - BD-504 tests G-DUR-80 (12279).
  - INV-DUR-80's enforcement cell names only NOT-QUALIFIED (1893).
  - App. K defines NOT-QUALIFIED as "A ConditionalPrognosis offered for a decision, a DUR rung or a bare lifetime"
    (14999).
- **Two overlaps.**
  1. A conforming prognosis offered as a qualified claim is SERVICE-LIFE by §9.7, 7553 and 7937, and NOT-QUALIFIED
     by G-DUR-80 (a), BD-504 and App. K.
  2. A bare lifetime is NOT-QUALIFIED by App. K 14999, and SERVICE-LIFE by §9.7 and G-DUR-80 (e) ("printed as a
     bare 'lasts N years' is refused (`FCHEM-DUR-SERVICE-LIFE`, …)"). This one predates R5.
- **The kill side agrees with the gate.** KILL-WEDGE-05 fires on emission "as a qualified claim, grant, DUR rung or
  service-duty decision", and "a conforming, unqualified `ConditionalPrognosis` (§9.7) does not trigger it" (10744).
  A refused request emits nothing, so the kill is not at stake for a refusal. The conflict is the code.
- **History.** The consolidation's sweep row (R5_CONSOLIDATION_LOG.md §7) checked that no trigger site refuses a
  conforming prognosis per se. It did not look at the qualification route. No log rejected this point.

**Rationale.**
- The refusal dispatcher and its tests need one code per (object, request) pair. As written, BD-504's G-DUR-80 (a)
  arm expects NOT-QUALIFIED, while a claim-lint test written from §38.7 or §39.10 expects SERVICE-LIFE for the same
  call.
- The plan's own texts determine the split:
  - the object decides SERVICE-LIFE: a bare time, or a non-conforming prognosis;
  - the request decides NOT-QUALIFIED: any use of a conforming prognosis as authority.
- Both readings refuse, so no forbidden claim is possible, and the defect is Medium.

```diff
@@ 1876–1877 (§9.7)
-or service-life statement (bare, "lasts N years"; offered as a qualified claim; or a prognosis whose model set misses
-its bank) is refused with `FCHEM-DUR-SERVICE-LIFE`, and emitting one fires KILL-WEDGE-05. A genuinely
+or service-life statement (bare, "lasts N years", or a prognosis whose model set misses its bank) is refused with
+`FCHEM-DUR-SERVICE-LIFE`, and emitting one fires KILL-WEDGE-05. A request to use a conforming prognosis as a
+qualified claim, grant, DUR rung or service-duty decision refuses `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` before anything
+is emitted, so it fires no kill (G-DUR-80 (a); INV-DUR-80); a non-conforming prognosis refuses
+`FCHEM-DUR-SERVICE-LIFE` first, whatever the request. A genuinely
@@ 7553 (§38.7, trigger cell)
-bare, offered as a qualified claim, or a prognosis whose model set misses its sealed bank (§9.7; G-DUR-80 (e))
+bare, or a prognosis whose model set misses its sealed bank (§9.7; G-DUR-80 (e)); a conforming prognosis offered as a qualified claim refuses `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` instead (G-DUR-80 (a))
@@ 7937 (§39.10, trigger cell)
-bare, offered as a qualified claim, or a prognosis whose model set misses its sealed bank (§9.7) (MR47; KILL-WEDGE-05)
+bare, or a prognosis whose model set misses its sealed bank (§9.7) (MR47; KILL-WEDGE-05); a conforming prognosis offered as a qualified claim refuses `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` instead (G-DUR-80 (a))
@@ 1893 (INV-DUR-80, enforcement cell)
-| Type; renderer lint; bank resolution from the registry in the passport, rule 14 and the renderer; `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` |
+| Type; renderer lint; bank resolution from the registry in the passport, rule 14 and the renderer; `FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED` for a qualification request, `FCHEM-DUR-SERVICE-LIFE` for a bare time or a non-conforming prognosis |
@@ 14999 (App. K)
-| FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED | A ConditionalPrognosis offered for a decision, a DUR rung or a bare lifetime |
+| FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED | A conforming ConditionalPrognosis offered as a qualified claim, a grant, a decision or a DUR rung (a bare lifetime or a non-conforming prognosis is FCHEM-DUR-SERVICE-LIFE) |
```

§29.6's [402] row ("'years' outside a conforming `ConditionalPrognosis` (§9.7)", 5402) and §39.4 row 10 (7794)
already match this split and need no edit.

### R6-cc_6-03 (Medium): A09's gate cannot be built as written

**Analysis.**
- **(1) No definition.** "False-transfer rate" occurs only in BET-48 (640), GOAL-48 (707, 13695), the A09 lane row
  (5268) and G-GYM-44 (10615). No text defines it: not the unit (family, pair or claim), not the event, and not the
  population it is a rate over.
- **(2) No planted defect.**
  - G-GYM-44's register row has no PD or GF (10615).
  - §54.0 rule 2 says a gate "passes only with a recorded measurement and two-directional liveness: its planted
    defect fails and its honest control passes" (11162–11163).
- **(3) Wrong code meaning.**
  - A09 refuses a neighbouring family "declared validated by pooling" with `FCHEM-CLM-PROXY-TRANSFER` (5268).
  - App. K and §39.10 define that code as "A formulation claim citing only proxy gates (RISK-06; KILL-WEDGE-14)"
    (14972, 7944).
  - RISK-42 and §54.14 use it in that proxy-gate sense (10885, 11515).
- **(4) Pooling conflict.**
  - A09's example systems include "polyol families" (5268).
  - J-B's OPEN-OWN-10 default: "Ester, ether and polycarbonate polyols are three separate families, and nothing is
    pooled across them: not cards, not calibrations, not scores" (7772–7773). A hierarchical pooled discrepancy
    across polyol families is a pooled calibration.
  - Under the fail-closed default, that pooling is forbidden until an owner rules otherwise.
- **History.** This is not a re-raise. `R3X_I-A_INTEGRATION.md:188` and `R3X_AUDIT_V7.md:30` record A09 as
  reflected without these points, and no log rejects them.

**Rationale.**
- §12.5 already says what transfer must not do: "Family and regime are named; outside them the grant does not
  exist" (item 3). Validity is earned by "the use's registered absolute or ranking risk contract … on identical
  eligible specimens" (item 2).
- So a false transfer is a held-out family in which the pooled model would issue a permission that the family's own
  sealed risk contract fails. That defines the rate over sealed held-out families and gives the gate its planted
  defect.
- The defect is Medium because G-GYM-44 is an M5 gate whose predicate an implementer would otherwise invent, and
  its example contradicts an in-force default.
- The PD id is left for the integrator to mint as the next free id (PD ids in use reach PD-316).

```diff
@@ 10615 (G-GYM-44†, predicate cell)
-Held-out decision utility per experiment above the no-transfer baseline; false-transfer rate within its frozen bound
+Held-out decision utility per experiment above the no-transfer baseline; false-transfer rate within its frozen bound, where the rate is the share of sealed held-out families in which the pooled model would issue a permission that the family's own §12.5 risk contract, scored on its local data, fails; a planted pooled model that declares a neighbouring family validated from pooled data alone (a new PD) refuses `FCHEM-CLM-PROXY-TRANSFER`
@@ 5268 (§28A.1 A09)
-(capsule shells, polyol families, substrates)
+(capsule shells, substrates; polyol families only once OPEN-OWN-10 rules cross-family pooling admissible, §39.3)
@@ 14972 (App. K)
-| FCHEM-CLM-PROXY-TRANSFER | A formulation claim citing only proxy gates (RISK-06; KILL-WEDGE-14) |
+| FCHEM-CLM-PROXY-TRANSFER | A formulation claim citing only proxy gates, or a family declared validated by another family's evidence or a pooled model (RISK-06; KILL-WEDGE-14; A09) |
```

### R6-cc_6-04 (Low): G-RUNG-60's home row mislabels CG0-10

**Analysis.** EP-09 split causality (CG0-10, Kramers–Kronig) from passivity (CG0-80). R5 fixed the §54.4 count and
PD-130 (R5-cc_5-15; C5). §20.4's own text states the split: "passive and causal at every (ω, T, RH, composition,
state) by construction … (CG0-10 for causality, CG0-80 for passivity)" (3675–3676). Its gate row still reads
"passivity and causality (CG0-10) hold at every state on a frozen grid" (3689). The register row (10623) names no
battery IDs and needs no edit.

```diff
@@ 3689 (§20.4, G-RUNG-60)
-passivity and causality (CG0-10) hold at every state on a frozen grid
+causality (CG0-10) and passivity (CG0-80) hold at every state on a frozen grid
```

### R6-cc_6-05 (Low): S11 residue, "comes only from a measured master curve"

**Analysis.**
- §20.3 says: "Through-Tg DMA behaviour comes only from a measured master curve evaluated by `TemperatureShift`
  inside its calibrated interval, which itself refuses outside it" (3634–3635).
- §20.4 keeps the single-curve refusals but adds that "They mark where a single master curve ends, not where the
  plan's viscoelastic capability ends" (3658–3659). From M3, its provider interpolates measured isotherms inside
  their hull and never extrapolates "across a Tg band that no measured isotherm brackets" (3677–3682).
- The §38.7 fix column for `FCHEM-PROT-THROUGH-TG` names only "Measured master curve across Tg" (7543).
- For J-B's two-Tg film a single master curve across Tg is exactly what `FCHEM-PROT-TWO-TG` refuses. Both sites
  therefore name a route that cannot exist for the case that motivated S11.

```diff
@@ 3635 (§20.3)
-which itself refuses outside it. This matters for J-B
+which itself refuses outside it, or, from M3, from the multiphase provider inside its admitted hull, never across a Tg band that no measured isotherm brackets (§20.4; G-RUNG-60). This matters for J-B
@@ 7543 (§38.7)
-| DMA temperature sweep through Tg (no plateau; UA-22) | Measured master curve across Tg |
+| DMA temperature sweep through Tg (no plateau; UA-22) | Measured master curve across Tg, or from M3 the multiphase provider inside its admitted hull (§20.4) |
```

### R6-cc_6-06 (Low): AR10 residue in three texts and a one-directional rule

**Analysis.**
- **The AR10 rules.** AR10 replaced the total order of determinism classes with independent §45.5 properties.
  INV-SUB-12 now reads "Among the determinism classes only replay scope is ordered … numerical semantics and bound
  provenance compose by their own §45.5 rules" (13896). §45.1 adds two rules:
  - "Pairing under an uncontrolled class stays FCHEM-REF-503 (B3). Pairing across two different replay scopes is
    not refused on that ground alone; it needs the coupling design of §45.6" (9249–9250);
  - intervals "replay bit-identically too, but they are certified enclosures of nonzero width, not exact values"
    (9219).
- **Three texts predate them.**
  - §29.6's [503] fix column offers "C1 pairing" (5405), which is a replay-scope remedy. The rule now requires a
    controlled class and a coupling contract.
  - The Part VII ID index lists "-12 weakest-owner class" (9816).
  - §21.4 defines "**C0** exact rational or interval (`Exact`)" (3997–3998).
- **The missing positive arm.** G-GYM-101 tests only the refusal direction: "an uncoupled paired contrast refuses
  `FCHEM-GYM-COUPLING-UNDECLARED`" (10595). Nothing accepts a cross-scope pair under a coupling contract or refuses
  an uncontrolled arm with [503]. An implementation that refuses every cross-scope pair (the replaced rule) passes
  the gate.

```diff
@@ 5405 (§29.6, [503] fix column)
-one study type, a pre-analysis, C1 pairing |
+one study type, a pre-analysis, a declared coupling contract over controlled classes (§45.1, §45.6) |
@@ 9816 (Part VII ID index)
--12 weakest-owner class
+-12 only replay scope ordered, other properties by their own §45.5 rules
@@ 3998 (§21.4)
-rational or interval (`Exact`);
+rational, or an outward-rounded interval, which replays exactly but is a certified enclosure, not an exact value (`Exact`; §45.1);
@@ 10595 (G-GYM-101†)
-an uncoupled paired contrast refuses `FCHEM-GYM-COUPLING-UNDECLARED` | Unit, property and metamorphic receipts
+an uncoupled paired contrast refuses `FCHEM-GYM-COUPLING-UNDECLARED`, a `same-isa` arm paired with a `cross-isa` arm under one declared coupling contract is accepted, and a pair with an uncontrolled arm refuses FCHEM-REF-503 (§45.1) | Unit, property and metamorphic receipts
```

### R6-cc_6-07 (Low): the scorecard still lists G-RUNG-40 as an admission

**Analysis.**
- R5 made G-RUNG-40 the SRP `UtilityComparison`: "this is the `UtilityComparison`, and slot grants come only from
  §12.5 admission (G-RUNG-06; R5 review)" (10607). §54.4 says the same: "G-RUNG-40 is its `UtilityComparison`"
  (11285).
- The consolidation fixed "SeedPrior until G-RUNG-40" at ten sites (C3). The §54.15 scorecard source cell still
  reads "Slot admissions (G-RUNG-06, -40)" (11583).
- My grep for G-RUNG-40 as an admission, pass or grant condition finds only this line. OPEN-RUNG-10 (11019) is the
  conjunctive default the consolidator kept, and I do not re-raise it.

```diff
@@ 11583 (§54.15, scientific-capability sources)
-| Slot admissions (G-RUNG-06, -40), endpoint validations (G-RUNG-140),
+| Slot admissions (G-RUNG-06), each with its `UtilityComparison` printed beside it (G-RUNG-40 for SRP slots; §12.5 item 2b), endpoint validations (G-RUNG-140's endpoint-risk record),
```

### R6-cc_6-08 (Low): the acceptance lists are not the register, and the plan does not say so

**Analysis.**
- **What is missing.** I compared every §50 G-SUB/WK/DATA/ID/CLM/RUNG/DUR/GYM/PROT/PORT row whose phase cell first
  names M0, M1 or M2 with that milestone's §54 block. The script, `accept_cov.py` in the scratchpad, expands
  shorthand such as "G-SUB-01, -02". I removed by hand three hits the script missed as shorthand: G-DUR-03 inside
  "G-DUR-01…04", and G-GYM-12 and G-GYM-14. That leaves 44 gates absent:
  - **M0 (§54.2):** G-SUB-101, -102, -103, -105; G-DATA-93, -94; G-ID-90, -92; G-CLM-70; G-PORT-102.
  - **M1 (§54.3):** G-SUB-104; G-DATA-90, -91, -92, -97, -98, -99; G-ID-70; G-CLM-73, -100; G-GYM-50, -83, -100,
    -101; G-RUNG-53; G-PROT-50; G-PORT-101.
  - **M2 (§54.4):** G-DATA-70, -71, -96; G-ID-91; G-CLM-74, -80; G-DUR-50, -80; G-GYM-70, -80, -81, -82, -102;
    G-RUNG-50, -51, -52, -65.
- **Why nothing goes unenforced.** §54.0 rule 2 has the phase evaluator generate each gate's arms from the register
  (11168–11169), and `check_beads_dag.py` reports no bead that misses its phase exit. Enforcement is intact.
- **Why it still matters.** An implementer reading §54.3 as the M1 exit checklist would not see G-GYM-50, S07's
  gate. R5 treated two such omissions as defects and added them (R5-cc_5-09). Adding 44 IDs would only restart that
  chase; one sentence states the rule.

```diff
@@ 11169 (§54.0 rule 2)
-capabilities and host coverage the phase claims.
+capabilities and host coverage the phase claims. A milestone block's acceptance list (§54.2–§54.9) names its wedge rows and principal gates and is not the register: every §50 gate whose phase cell names the milestone is required at its exit with the arms the evaluator generates, whether or not the block lists it.
```

---

## 4. Checked and sound

### 4.1 Checker runs on the plan

All three checkers ran through one scratchpad script, `run_checks.py`, using `subprocess.run` with literal
argument lists.

| Command | Exit | Result |
|---|---|---|
| `python3 -I -B planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `defined=1708 referenced=1632 undefined=21 dup_in_K=0`; `beads=257 edges=667 unknown_deps=[]`; `cycles=0`; `sinks_not_named_elsewhere=0`; `topo_order_violations=0`. The 21 UNDEFs are the known set the R5 consolidation recorded (provenance citations, pattern examples, the OPEN-OWN-06 and -13 sub-rulings; `R5_CONSOLIDATION_LOG.md` §8) |
| `python3 -I -B planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` | 0 | `ALL OK`: 257 beads, 667 edges, Kahn 257/257, sinks `['BD-180']`, no bead missing its phase exit or BD-180; chains BD-016 7, BD-075 27, BD-142 41, BD-180 51; every branch projection (normal, WK0, WK1, NR, NRh+WK0, D3, D3s and the S400/S403/S404/Sall shelvings, with their combinations) passes; all negative controls refused |
| `python3 -I -B planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` | 0 | `entries=99`; no owner log missing; no entry without a disposition; no entry without a plan citation |

### 4.2 `check_beads_dag.py` on planted failures, and on the R6-cc_6-01 fix

Each mutated copy lives in the scratchpad and differs from the plan by one asserted-unique substring edit.

| Mutation | What it plants | Exit | First failure lines |
|---|---|---|---|
| mA_forward_dep | BD-016 depends on BD-180 (a forward edge) | 1 | `unknown or not-earlier deps [('BD-016', 'BD-180', 'not-earlier')]`; `FAIL structure` |
| mB_nr_list_drop | BD-110 removed from §56.7's no-runner list while its bead keeps the form | 1 | `FAIL no-runner manifest/form mismatch: listed-only=[], bead-only=['BD-110']` |
| mC_cut_180_309 | BD-180's edge to BD-309 removed | 1 | `beads not reaching their own phase exit: ['BD-309']`; `FAIL phase exits`; `FAIL orphans`; every branch projection fails (78 FAIL lines) |
| mD_081_marker | BD-081's `**No-runner form**` marker removed | 1 | `FAIL no-runner manifest/form mismatch: listed-only=['BD-081'], bead-only=[]` |
| mE_183_recorder_phrase | BD-183's "writes the no-runner host-availability record" phrase removed | 1 | `FAIL no-runner recorder mismatch: manifest=['BD-183'], declared=[]` |
| mF_081_no_183 | BD-081 without BD-183 as an ancestor | 1 | `FAIL branch NR`, `FAIL branch NRh+WK0` and every other NR projection (31 FAIL lines) |
| mG_451_dep_505 (the R6-cc_6-01 fix) | BD-451 gains BD-505 | 0 | `ALL OK`; 668 edges; chains BD-142 41 and BD-180 51, as in the plan |

The checker fails closed on the classes it claims to catch: structure, exits, the no-runner list, form markers,
recorder phrases and recorder ancestry. It does not check that a bead depends on the bead that builds a gate kind its
Done-when registers (R6-cc_6-01). That is a reading check, not a graph fact the parser can see.

### 4.3 Part (a): the R5 epistemic change, end to end

| Rule | Where it is stated | Where it is tested | Verdict |
|---|---|---|---|
| A utility kill revokes no grant | §51.0 (10685ff.). KILL-RUNG-01 (10727): "A utility kill: it revokes no grant". KILL-RUNG-03 (10767). KILL-RUNG-40 (10780): "a grant earned under its own risk contract stands". KILL-WEDGE-02 (10741) and KILL-WEDGE-12 (10777) as value kills. §20A.6 KILL-RUNG-40 paragraph (3905); §14.4 GC contrast (2767) | §54.15 validity cell (11584): "a utility gain or miss here never grants or revokes a permission". My grep for revoke/withdraw/demote near grant, `EndpointValidation` or admission finds 4 lines (2767, 3921, 10727, 10767), each stating that no grant is revoked | Sound |
| `UtilityComparison` decides investment, never validity | §12.5 item 2b: "drives portfolio allocation … never the validity verdict itself". G-RUNG-40 (10607); G-RUNG-140 record (2) (10608) "neither creates nor suppresses an `EndpointValidation`" | G-CLM-01 arms; G-RUNG-140 synthetic arm: swapped endpoints fail the risk predicate, and an endpoint receipt requested after a failed predicate refuses (10608) | Sound, except the scorecard label (R6-cc_6-07) |
| GR-8 and `EndpointValidation` only from an endpoint-risk record | GR-8 (1121); NL-70 (1377); NL-07 compositional default (1376); G-RUNG-140 record (1): GR-2, GR-3 or K-PROMO (10608) | G-CLM-03 NL-70 arm (BD-459, §54.4); BD-307 records "`EndpointValidation` per passing endpoint-risk predicate; KILL-RUNG-40 per endpoint on a utility miss" (12380) | Sound. My grep for a utility win creating an `EndpointValidation` finds 0 lines |
| The joint seal | §20A.6 (3815–3912): one seal for G-RUNG-40, G-RUNG-140 and G-GYM-40 arm (r) where they share clusters, before any shared state or product outcome opens. §54.15 G-GYM-40 paragraph repeats it | BD-306 seals the designs at month 9 (12337); BD-307 checks the seals before opening outcomes (12342); BD-309 adopts BD-306's design or names untouched disjoint clusters (12344); G-RUNG-140's phase cell "in one frozen analysis with G-GYM-40 arm (r)" (10608) | Sound |
| Conforming `ConditionalPrognosis` | §9.7 DESIGN (1867–1878): the bank is resolved from the registry in the passport, rule 14 and the renderer, never from the payload; a change makes a new row. INV-DUR-80 (1893); KILL-WEDGE-05 (10744) | G-DUR-80 (c)–(e) (1894); BD-504's mutation test: dropping the channel from both `model_set` and the caller list refuses in all three paths, while a one-channel bank passes (12279) | Sound, except the code overlap (R6-cc_6-02) |
| FCHEM-DUR-SERVICE-LIFE's scope | §9.7; §29.6 [402] (5402); §38.7 (7553); §39.4 row 10 (7794); §39.10 (7937); App. K (15001) | G-DUR-80 (e); BD-172: "100 % of planted 'N-year' queries refuse [402] as qualified claims … where a research prognosis is requested it comes only as BD-504's conforming `ConditionalPrognosis`" | All five trigger sites exempt only a conforming prognosis. The qualification route is R6-cc_6-02 |

Not re-raised: OPEN-RUNG-10 (11019), where SRP replaces the declared conversion interval "only after G-RUNG-40 and
G-RUNG-06". The consolidator kept it as conjunctive and stricter (`R5_CONSOLIDATION_LOG.md` §7). I agree: it is a
choice of default source, not a grant from a utility win.

### 4.4 Part (b): no-runner delivery semantics

- **§37.5 (7194–7225).** G-WEDGE-01 exits on its KILL-WK-03 fallbacks, and a continuum request refuses
  `FCHEM-WK-NOT-ADMITTED`.
- **§43.4 (8838–8890).**
  - KILL-WK-03 is fail-closed with three branches.
  - T-B1-2 is G-WK-07's service-level objective, not an admission condition (8843).
  - "G-WK-07 remains an independent performance measurement when its timing can run (ADR-112)" (8886).
- **§46.1 (9368–9393).** BD-183's host-availability record; G-WK-01 and G-WK-07 `Unavailable`; KILL-WK-03
  `UNMEASURED-KILLED` at its due date.
- **§50 and §51.** The G-WK-01 register row (10469) keeps KILL-WK-03 fail-closed. The KILL-WK-01 amendment (10724)
  makes a cost miss a performance-status change, never an admission failure. KILL-WK-03 (10756) names all three
  branches.
- **§54.3 (11265–11266).**
  - After a G-WK-00 failure both gates are `UNMEASURED-KILLED`.
  - After a measured G-WK-01 miss, admission is `MEASURED-MISS` and G-WK-07 keeps "its independently measured
    performance status or its own unmeasured reason (ADR-112)".
  - Under no-runner both unrun gates are `Unavailable`.
  - The twelve affected beads are listed.
- **§56.7 item 5 (12423–12430).**
  - BD-183 records host availability.
  - The record changes the forms of the same twelve beads (BD-183, BD-606, BD-081, BD-082, BD-088, BD-097, BD-110,
    BD-130, BD-132, BD-136, BD-186, BD-607) and no dependency edge.
  - If G-WK-00 passed, BD-082 records the M2 projection.
  - If G-WK-00 failed, the record is composed with BD-016's worker-unbuilt projection.
  - The §54.3 list and the §56.7 list are identical.
- **Beads.**
  - BD-082 (12089) has both forms:
    - "No-runner form (G-WK-00 passed; BD-183's host-availability record)";
    - "On a measured miss, G-WK-07 retains its own measured performance status when timed, or records the reason it
      was unmeasured".
  - BD-088, BD-097, BD-110, BD-130, BD-132, BD-136, BD-186, BD-606 and BD-607 each carry a `**No-runner form**`
    citing BD-183's record.
  - A scan of each no-runner form for "BD-nnn's" citations finds none that cites a non-ancestor. BD-606 does not
    descend from BD-081, and its form cites only BD-183.
- **Self-recorded host-conditional closes.** BD-120 and BD-189 record their own host-conditional closes and need no
  recorder edge. Sound.

### 4.5 Part (c): residue sweep over the rules R5 replaced

These are my regexes, run with `sweep6.py` in the scratchpad (stdin-free, read-only). The counts are lines in the
current plan.

| Replaced rule | Pattern | Hits | Disposition |
|---|---|---|---|
| SRP grant tied to the utility gate | `SeedPrior until G-RUNG-40` | 0 | Clean |
| Utility kill as loss of authority | `rungs? stay (Prior\|tooling)\|Prior/Rank tooling\|Rank-only (after\|until)` | 0 | Clean |
| G-RUNG-40 as an admission | `[Ss]lot admissions \(G-RUNG-06, -40\)` | 1 (11583) | **R6-cc_6-07** |
| A win creating an `EndpointValidation` | `(CRPS\|UtilityComparison\|beats?\|wins?)…(creates?\|grants?\|earns?\|yields?) …EndpointValidation` | 0 | Clean |
| A kill revoking a grant | `(revok\|withdraw\|demot)…(grant\|EndpointValidation\|admission)` | 4 (2767, 3921, 10727, 10767) | All four state that the kill revokes no grant |
| G-WK-07's status tied to G-WK-01 | `G-WK-07…(after\|once\|until\|when) (a )?(measured )?G-WK-01` | 0 | Clean (AR16) |
| Old prognosis exemption wording | `(sealed\|conditioned),? \`?ConditionalPrognosis` | 0 | Clean |
| SERVICE-LIFE beside `ConditionalPrognosis` | `FCHEM-DUR-SERVICE-LIFE[^\|]{0,120}ConditionalPrognosis` | 1 (7794) | "for any field time outside a conforming `ConditionalPrognosis`". Correct. The qualification route is R6-cc_6-02 |
| Fitted cards called measured (D11) | `measured (foam )?(Prony\|WLF\|film)\b` | 0 | Clean |
| Transition cards called measured (S15 under D11) | `[Mm]easured (surface-)?transition` | 0 | Clean. `calibrated on measured` has 10 hits (1697, 1903, 1905, 7719, 10622, 10785, 12277, 12389, 13607, 14227) |
| "Names the next measurement" | `(names?\|naming) the next measurement` | 0 | Clean |
| Zero-code extensibility (AR20) | `not new code` / `(without\|zero\|no) new crates` | 1 / 4 | 7251, scoped to level 1. 899, 7058, 11277 and 12332, all level-1 sites |
| PD-130 passing CG0-80 | `PD-130[^\|]*-80` | 3 (9971, 9972, 11278) | CG0-10 fails it. CG0-80 (i) passes, (ii) records `no-prony-representation`, no -80 pass. §54.4 matches. Correct |
| Reversed recharge counter (S07) | `melting onset above` | 3 (7487, 13606, 14890) | Rejected text only |
| CG0-10 as passivity (EP-09) | `passivity and causality \(CG0-10\)` | 1 (3689) | **R6-cc_6-04** |
| Single master curve as the only route (S11) | `comes only from a measured master curve` | 1 (3634) | **R6-cc_6-05** |
| Replay class as the pairing rule (AR10) | `C1 pairing` | 1 (5405) | **R6-cc_6-06** |
| Total order of classes (AR10) | `weakest-owner class` | 1 (9816) | **R6-cc_6-06** |
| Intervals as exact (AR10) | `exact\s+rational or interval` | 1 (2654) | 2654 is a numerical-semantics row for equivalent ratios ("exact rational or interval … inputs exact or with stated intervals"), so it is correct. The §21.4 site (3997–3998) splits across a line break and is R6-cc_6-06 |

I recomputed GF-55's numbers (python3):
- 0.5 + 0.5·(1 − e^(−1,800/7,500)) = 0.606686;
- 1 − e^(−1,800/60) = 1.000000.

### 4.6 Part (d): the R3X sample

**Re-trace of R5's five PARTIAL entries.**

| Entry | Normative rule | Executable test | Residue | R5 verdict → R6 verdict |
|---|---|---|---|---|
| S07 recharge as an operating window | §38.5 TASK-J-A-02-01 (7487): `melts` at T_interface_max − dT_margin from the full h(T) chart, and `refreezes` at T_return within t_rest from the induction-time distribution; positive-control DESIGN (7500–7513); ADR-055 | G-GYM-50 (4312, 10606). GF-55 (7505–7513; App. K 14775), all checked against "each counter is failed by a requirement-passing card": card A starts to crystallize at 37 °C ≥ 22 °C, so it passes `recharge`, and its melt fraction at 34 − 1 = 33 °C is 0, so it fails `melts` alone; card B passes all three; card C's 5 µm capsules give a 24 °C onset, so it passes `recharge`, and 0.607 < 0.9 fails `refreezes` alone, S07's case of a passing scan-rate onset with a failing isothermal recharge. PD-155 passes A (39 > 34 °C) and fails B (7512–7513). BD-103 (12126) tests the three verdicts, PD-155 and an unsatisfiable planted task (`FCHEM-GYM-TASK-UNSATISFIABLE`) | Rejected text only (7487, 13606, 14890) | PARTIAL → **REFLECTED**. R5-cc_5-02 closed |
| D11 transformation roles | §6.0 rule 5; §36.8 six roles and three roots; glossary "Measured card" (12615): "a card fitted from such observations is a calibrated card (`ConstitutiveFit`) … never a measured card" | G-DATA-97 (7024, 10521); BD-557 (12176) | `measured (foam )?(Prony\|WLF\|film)` 0; `[Mm]easured (surface-)?transition` 0. The remaining "measured card" hits (17) name observation cards or the R∅ definition (e.g. 7429 "Calibrated from a measured card in band"; 165 and 12647 "measured cards, and calibrated cards fitted only from them") | PARTIAL → **REFLECTED**. R5-cc_5-06 and X3 closed |
| AR04 DSR as the direct CI path | §47.6 (no Actions; the `xtask dsr-qualify` receipt; `update-ref` compare-and-swap); ADR-103 (13633) | G-SUB-103 (10494). BD-603 (11986) plants, in scratch repositories, a failed qualification, a stale receipt, a concurrent base change, and the two eligible candidates refused for a receipt citing a GitHub Actions run ID and for a tracked `.github/workflows/`. BD-027 (11984): "a deliberately failing check makes `cargo xtask ci` exit non-zero and identify the failed check in its log" | Pre-push only as the rejected mechanism (9708–9713) | PARTIAL → **REFLECTED**. R5-cc_5-08 closed |
| AR16 admission versus performance | G-WK-01 (8843); G-WK-07 service level (8849); KILL-WK-01 amended (10724); ADR-112 (13642) | BD-082 (12089): G-WK-01 is scientific, numerical and interface qualification only, and G-WK-07 is measured separately as a service level; G-WK-100 | §54.3 (11265) now reads "G-WK-07's independently measured performance status or its own unmeasured reason (ADR-112)". The coupling sweep has 0 hits | PARTIAL → **REFLECTED**. R5-cc_5-04 closed |
| AR20 two-level extension contract | §37.6 (7251–7254): "(level 1 below) is a new directory, not new code … genuinely new science takes the level-2 qualified generic extension path"; ADR-115 (13645); GOAL-16 (697), scoped | G-GYM-102 (10596); BD-184 (12332): zero new crates and zero Rust outside `data/`, and a missing observable returns `FCHEM-PROT-NO-ADMITTED-RUNG`; level-2 arm in §56.6 | 7058, 899, 11277 and 12332 are level-1 only | PARTIAL → **REFLECTED**. R5-cc_5-05 closed |

**Fresh sample.** `python3 -c "import random; random.seed(6); print(sorted(random.sample(range(99),15)))"`
prints `[0, 4, 10, 18, 33, 40, 47, 60, 62, 73, 75, 84, 94, 97, 98]`. In the `^### ` entry order of
`R3X_deep_review_external.md` (99 entries, the same extraction `r3x_coverage.py` uses), these positions are S01,
S05, S11, S19, EP-11, EP-18, EP-25, D11, D13, AR10, AR12, AR21, A06, A09 and A10.

| Pos. | Entry | Normative rule | Executable test | Residue | Verdict |
|---|---|---|---|---|---|
| 0 | S01 process-to-structure as a program | §20A (3815–3925); ADR-040 (13597); BET-40 (632) | G-RUNG-40 (10607; PD-220, PD-221); G-RUNG-140 (10608); G-RUNG-41; GF-40, GF-41 (3899–3900); BD-301…BD-307 (12336–12342) | "SeedPrior until G-RUNG-40" 0 hits. 2901 "no cure-kinetics" matches OPEN-OWN-40 default (c), so I overrode the helper's PARTIAL there. One line, 11583, still calls G-RUNG-40 an admission | **PARTIAL** (R6-cc_6-07) |
| 4 | S05 migrant reversibility per transition | INV-DUR-50 (1898); §9 state table (1696); §39.2; ADR-051 (13602) | G-DUR-50 (1899, 10604) with GF-53 arms (a)–(c) and PD-153 failing both directions; BD-354 (12321) | None. Volatility appears only as the rejected definition (1696) | **REFLECTED** |
| 10 | S11 beyond one master curve | §20.4 (3655–3691); KILL-RUNG-62 | G-RUNG-60 (3689, 10623) with GF-61 (14779): planted single-curve and negative-weight providers fail, out-of-hull refuses | 3634–3635 and 7543 (R6-cc_6-05); 3689's CG0-10 label (R6-cc_6-04) | **PARTIAL** |
| 18 | S19 unbiased 3-D realization of network graphs | §17.1, §17.6 and §17.7 (3226, 3315, 3352–3356) | G-RUNG-05 (3352, 10578; PD-167, PD-168, PD-169); CG2-60 (10007; PD-169) | None found | **REFLECTED** |
| 33 | EP-11 scoped reference uncertainty | §8.7 INV-ID-05 (1624); ADR-073 (13615) | G-ID-04 (1628, 10529; PD-175); BD-453 (12172) | None found | **REFLECTED** |
| 40 | EP-18 life-prediction restrictions on authority, not expression | §9.7 (1836–1878); INV-DUR-80 (1893); KILL-WEDGE-05 (10744); ADR-082 (13619) | G-DUR-80 (1894, 10584); BD-504 (12279); BD-172 | Exemption residue swept clean (§4.5), but the qualification route has two codes | **PARTIAL** (R6-cc_6-02) |
| 47 | EP-25 robust discrepancy without fabricated probabilities | §11.3–§11.4 (2217, 2243); ADR-074 (13616) | G-CLM-74 (2243, 10572; PD-178); BD-460 (12291) | None. G-CLM-74 is absent from §54.4's list (R6-cc_6-08, an index matter) | **REFLECTED** |
| 60 | D11 transformation roles | As in the re-trace table above | As above | As above | **REFLECTED** |
| 62 | D13 inter-source spread is not stated uncertainty | §8.4 (1575); §34 and §34.3 (6563, 6597); ADR-099 (13629) | G-DATA-09 (6625, 10506); G-DATA-98 (6702, 10522); BD-559 (12173) | None found | **REFLECTED** |
| 73 | AR10 independent numerical and replay properties | §45.5; §45.1 (9214–9250); INV-SUB-12 (13896); ADR-107 (13637) | BD-604 (12052; per-operation `## Determinism class` tables); G-GYM-101 (refusal direction only) | 5405, 9816, 3997–3998; no positive cross-scope arm | **PARTIAL** (R6-cc_6-06) |
| 75 | AR12 dependency-graph receipt in production qualification | §41.7 (8348, 8385, 8422) and §43.1 (8699); ADR-109 (13639) | G-WK-101 (10499; PD-251); BD-079 (12084) | None found | **REFLECTED** |
| 84 | AR21 capacity-aware schedule | §54.16 (11590ff.); §54.0 rule 8; ADR-116 (13646) | G-PORT-102 (10672); BD-601 (12072), which reaches BD-075 | None. G-PORT-102 is absent from §54.2's list (R6-cc_6-08) | **REFLECTED** |
| 94 | A06 perception as a qualified lane | §28A.1 A06 (5265); ADR-042 (13599) | G-CLM-40 (10618), only if OPEN-OWN-41 authorizes the study (11324, 11475) | None found | **REFLECTED** |
| 97 | A09 transferable learning | §28A.1 A09 (5268); BET-48 (640); GOAL-48 (707) | G-GYM-44 (10615): no PD, and the rate is undefined | Code meaning (14972); polyol pooling against 7772–7773 | **PARTIAL** (R6-cc_6-03) |
| 98 | A10 discovery benchmark | §28A.1 A10; BET-180 (587–588); §54.15 value scorecard | G-GYM-45 (10616; PD-266); BD-310 (12345) | None found | **REFLECTED** |

**Tally.**
- Re-trace: 5 of 5 REFLECTED.
- Fresh sample: 10 REFLECTED, 5 PARTIAL, 0 MISSING.
- All five PARTIALs rest on the findings above; three are Low and two are Medium (EP-18, A09).
- The sample's "absence of residue" criterion is stricter than the findings' severities: one stale line makes an
  entry PARTIAL.

### 4.7 Other checks with no finding

- **Row-order rule.** BD-505 precedes BD-451 in the table, so the R6-cc_6-01 edge needs no row move.
- **§54.4's M2 kill list.** KILL-RUNG-40 is present (R5-cc_5-09 fixed); G-CLM-72 is listed (M2; R5 review).
- **§54.4's count of 64 live G-VV gates.** CG0-80 is counted, and PD-130 gets no -80 pass (11278).
- **DUR4 counts.** Every "59" DUR4 site is the frozen design's computed count, with 59 as the worked zero-failure
  case. These include Part 0 185, 570, 714 and 888; §9.6 1654, 1684 and 1786–1824; and G-DUR-04 1892 and 10586.
  None treats 59 as a fixed floor.
- **G-CLM-71 and BD-451.** The PD-121 statements agree: the frame law, P[≥ 34/37] = 0.9999967 for the random
  holdout, 0.0041004 per frame for the picks, and the envelope 5 of 400 at 0.99335 (1263, 10569, 12157). I did not
  recompute these. That is cod_1's remit [U].

### 4.8 Unverifiable or outside this row [U]

- DSR hosting of `xtask dsr-qualify` (OPEN-SUB-103) and the rch ISA matrix (§45.4). These are external tool facts.
- Pinned-code wiring: whether the cited frankensim and fs-* versions provide each API named. This is agy_1's remit.
- Statistical recomputation beyond GF-55. The PD-121 probabilities, G-DUR-04's acceptance counts and BD-505's
  envelope probabilities are cod_1's remit. I checked only that the texts agree with each other.

PASS R6 DONE planning/reviews/R6_cc_6.md
