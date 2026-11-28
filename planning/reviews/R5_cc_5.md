# R5 plan review: cc_5

Reviewer cc_5 (Claude), round R5, prompt `planning/brenner/intake/MO-07-plan-review-R5.md` (focus row cc_5, parts
(a)–(d)).

**What I reviewed.** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 15,054 lines (`wc -l`). It is byte-identical to
`planning/reviews/snapshots/PLAN_R4.md` (`cmp` prints nothing). I also read the R3→R4 diff
(`diff -u snapshots/PLAN_R3.md snapshots/PLAN_R4.md`: 383 hunks), the R4 fix logs and the consolidation notes where a
finding touched them.

**Method.**
- I read the plan as its first implementer would. First Part 0 (1–358), §6.0–§6.9 (933–1281) and §9.1, §9.7–§9.8.
  Then Part IX: §54.0–§54.10 (11017–11280), §56.0–§56.2 (11629–11826), §56.5 (12072–12128) and §56.7 (12256–12350).
  Then the sections the early beads and the delivery rules cite: §37.5, §43.4, §46.1, §45.5, §50.0, §51.0–§51.1, §15.4
  and §38.5.
- For part (c) I grepped the plan for each replaced rule the marching order lists. §4.4 gives the search terms and
  the results.
- For part (d) I drew the seeded sample with the command the order specifies. Three read-only helper agents (same
  model family, one per five entries) traced the entries, and their traces are process provenance, not evidence. I
  re-read the plan text for every PARTIAL verdict and every finding below, and spot-checked the anchor lines of every
  REFLECTED row.
- I ran the three checkers with `python3 -I -B`, so no bytecode was written (§4.1).

**Conventions.**
- A bare line number is a plan line.
- Many diffs below touch long table rows. In those, each `-` line is an exact, contiguous substring of the cited line,
  and the `+` line replaces exactly that substring. A ` ` line is unchanged context.
- Before writing this file I checked every `-` substring against the plan with a stdin-only script: each of the 37
  occurs exactly once.
- **Severity scale** (as R3 and R4 used it, `R3_agy_1.md:14-34`, restated in `R4_cc_4.md:24-29`):
  - **High:** a fresh implementer who follows §56, on the main path or on an allowed branch, is blocked or builds the
    wrong thing.
  - **Medium:** two texts contradict each other but a fail-closed reading exists, or a criterion is wrong and costs
    schedule or evidence.
  - **Low:** wording or register drift.
- **Writes.** This file is the only thing I wrote in any repository. Outside them, the R3→R4 diff went to this
  session's scratchpad (`r3r4.diff`). Nothing was deleted.

---

## 1. Verdict

**STEADY.** I found no Critical and no High finding: 2 Medium and 13 Low. Neither Medium is structural. Each is a
local text fix of a kind the plan already handles elsewhere.

- **R5-cc_5-01 (Medium).** Two value kills still restrict claims on a utility result.
  - KILL-RUNG-01's fallback says "no predictive claim" (2862, 10604). That is the defect class R4 removed from
    KILL-RUNG-03, KILL-WEDGE-02 and §40.3.
  - KILL-WEDGE-12 turns the J-B-04 screen into refusals on an edge-over-baseline miss (7979, 10654).
  - Both read fail-closed, so no epistemic rule is loosened.
- **R5-cc_5-02 (Medium).** S07's honest fixture GF-55 contradicts the gate that owns it.
  - Card C fails the task's own requirement, so `refreezes` has no valid witness under G-GYM-50's rule.
  - As written, G-GYM-50 therefore refuses its own corrected task.

The R4 integration is coherent end to end on the axes the order names:
- the per-axis composition;
- operation grants GR-0…GR-8 with IR-1…IR-4;
- utility comparisons kept outside `grant()`;
- `EndpointValidation` and NL-70;
- selection scope (NL-71, INV-CLM-72);
- the three `ChainRoot` kinds and the sealed `data/inferred/`;
- KILL-WEDGE-05's exemption for a qualified prognosis;
- shelving, the scoped D-003 default, the no-runner `Unavailable` rule and the M0–M6 exit logic.

The Low findings are residue sentences, register drift and two missing planted arms.

**R3X sample (part d): 10 REFLECTED, 5 PARTIAL, 0 MISSING.** Each PARTIAL is one residue sentence, one wrong fixture
witness or one unplanted arm. In every sampled entry the normative rule exists and is correct. All three checkers are
green (§4.1).

Recommendation: apply 01 and 02 before the §56.7 import, because an implementer would follow both texts. The Low
findings can go in the same pass.

---

## 2. Findings

| ID | Sev. | Section (lines) | Problem | Fix |
|---|---|---|---|---|
| R5-cc_5-01 | Medium | §15.4 (2862); §51.1 KILL-RUNG-01 (10604); §54.10 (11273); §40.5 and §51.1 KILL-WEDGE-12 (7979, 10654); §51.0 (10587) | KILL-RUNG-01's fallback ("rungs stay Prior/Rank tooling, no predictive claim") and KILL-WEDGE-12's ("Drop J-B-04's screen; J-B reports … refusals") restrict claims on a utility result. That contradicts §51.0 (10586–10589), §15.4's own Reading row (2861: "revokes no permission earned under §12.5 item 2") and §40.3 (7952, 7954: "a Rank earned under GR-2 stands") | Reword both as KILL-RUNG-03 (10644) and KILL-WEDGE-02 (10618) were reworded, and list KILL-WEDGE-12 among §51.0's value kills |
| R5-cc_5-02 | Medium | §38.5 GF-55 (7420–7425); G-GYM-50 (4241, 10484); BD-103 | Card C's 15 °C onset fails `recharge` (onset ≥ T_return = 22 °C, 7405), so it cannot witness `refreezes` ("each counter is failed by some requirement-passing card", 10484). Card A's onset is not stated, so its standing as the `melts` witness cannot be decided. The fixture never shows S07's point, that a passing scan-rate onset can coexist with a failing isothermal recharge | Give A an onset. Make C a capsule population whose largest capsules give a passing onset while the 1 µm majority's induction times fail `refreezes` (§16.8) |
| R5-cc_5-03 | Low | §43.4 (8772, 8777–8778); §51.1 KILL-WK-03 (10633) | KILL-WK-03's own definitions name only a G-WK-00 failure or a measured G-WK-01 miss. §46.1 (9283), §37.5 (7135), §54.3 (11142), §54.10 (11272), §56.7 item 5 and BD-082 route the no-runner default through KILL-WK-03 as `UNMEASURED-KILLED`. E036 makes it fire, so the exit works, but the kill row alone does not say so | Name the third branch in both places |
| R5-cc_5-04 | Low | §54.3 M1 acceptance (11141) | G-WK-07 is recorded `MEASURED-MISS` "following a measured G-WK-01 miss". That ties the cost gate's status to admission, the coupling ADR-112 removed (8752, 8758, 8760–8770; BD-082 measures G-WK-07 separately) | G-WK-07 keeps its own measured status |
| R5-cc_5-05 | Low | §37.6 (7172, 7201); GOAL-16 (694) | Universal "not new code", "shows the method is general" and "without new crates" claims survive beside §37.6's two-level contract (AR20; 7203–7226) | Scope them to level 1 and point new science at level 2 |
| R5-cc_5-06 | Low | §12.6 (2481, 2483); §39.4 row 3 (7699) | "measured Prony/WLF" and "measured Prony" call calibrated fits measured (D11). This contradicts §6.0 rule 5 (985–986), the glossary (12467) and §36 (6780) | Say "calibrated … fitted to measured master curves" |
| R5-cc_5-07 | Low | §38.7 (7465); §39.8 example (7811); §39.10 (7849); App. K (14849) | FCHEM-DUR-SERVICE-LIFE's trigger ("any field-time … mapping", "any service-life or field-time statement") also covers the conditioned `ConditionalPrognosis` that §9.1, INV-DUR-01 and G-DUR-80 (e) (1866) exempt | Scope the trigger to qualified or bare statements |
| R5-cc_5-08 | Low | BD-603 (11847); BD-027 (11845); G-SUB-103 (10372) | AR04's "no GitHub Actions" arm (G-SUB-103; §47.6 rule 1, 9620–9621) is planted in no bead. BD-027's Done-when cites the refusal by BD-603's integration command, but BD-603 depends on BD-027, so it cannot be tested when BD-027 closes | Plant the arm in BD-603; restate BD-027's arm as an exit status |
| R5-cc_5-09 | Low | §54.4 (11154, 11155) | The M2 block omits KILL-RUNG-40's month-12 arm (present in §54.0 11026, §54.12 11346, BD-307 12196) and G-CLM-72's M2 arm (10448; BD-459, a BD-180 dependency) | Add both |
| R5-cc_5-10 | Low | BD-003 (11811); §56.1 (11768–11777) | §56.1 says the R4 projection families carry planted failures the check "must refuse (BD-003)". BD-003's Done-when lists only the R2 and R3 planted manifests | Name the R4 planted manifests in BD-003 |
| R5-cc_5-11 | Low | ADR-107 (13485); App. K INV-SUB-12 (13744); §45 table (9101) | "Only replay scope is ordered" is compressed from INV-SUB-12's body (9135–9142). §45.5 (9200–9201), §6.7 (1189), INV-CLM-04 (1244) and BD-047 order numerical semantics (weakest input) and bound provenance (weakest step) | Qualify: replay scope is the only strength order among the determinism classes |
| R5-cc_5-12 | Low (pre-existing since R2) | §6.8 example 3 (1235); INV-RUNG-11 (2866); OPEN-RUNG-03 (2869) | Example 3 grants SR1b's ΔG `AnchoredDelta` once G-CLM-01 passes. INV-RUNG-11 and OPEN-RUNG-03's default cap network outputs at Rank-only under policy v1, a ceiling that only an amendment lifts (§6.0 rule 4) | Example 3 names the policy amendment |
| R5-cc_5-13 | Low | App. K PROT-AGE-07 (14524) | "measured only" contradicts §23.3 (4203) and §39 (7772), which allow virtual runs inside an admitted `SurfaceTransitionCard`'s box from M3 (S15; G-DUR-61 (c)) | Update the index row |
| R5-cc_5-14 | Low | §1.2 (407); §53.3 (10993) | "names the next measurement to take" and "refusals that name their next measurements" predate EP-21. The contract is an evidence-action plan or an irreducible-ambiguity result (§0.4 item 4, §6.0 rule 6, INV-CLM-12) | Reword both |
| R5-cc_5-15 | Low | G-RUNG-04 (3046, 10455) | SR2's rung gate lists CG0-10 (causality) but not CG0-80 (passivity), which EP-09 separated (9852) and BD-145 already runs (12130) | Add CG0-80 to both rows |

---

## 3. Revisions

### R5-cc_5-01 (Medium): value kills that still restrict claims

**Analysis.**

§51.0 (10586–10589) now states the rule R4 adopted: "A kill triggered by a comparison with a null or a cheaper
provider (KILL-RUNG-01, KILL-RUNG-03, KILL-WEDGE-02) reads the `UtilityComparison` … and stops investment in that lane
or family. It never revokes a validity verdict earned under a risk contract". GR-2 (1110) and GR-3 (1111) keep the
utility comparison out of every grant condition, and `UtilityComparison` is "never an input to grant()" (4454).

R4 applied this to KILL-RUNG-03 (10644: "A utility kill: it revokes no grant"), to KILL-WEDGE-02 (10618) and to
§40.3's KILL-RUNG-01 rows (7952, 7954: "a Rank earned under GR-2 stands"). Three KILL-RUNG-01 texts kept the old
consequence:
- the §15.4 "If killed" row (2862), directly under its own Reading row, which says the miss "revokes no permission
  earned under §12.5 item 2" (2861);
- the §51.1 fallback (10604), which §54.0 rule 3 says "ships unchanged";
- §54.10 (11273).

The scope is "SR1b/SR2 on the crosslinked-PU network observables". INV-RUNG-11 already caps SR1b at Rank-only, but
SR2 outputs in that scope can hold a `ContrastGrant` under GR-3 (the §6.7 chain example, 1224–1225). "No predictive
claim" also reads as revoking a GR-2 `RankGrant`.

The scenario: a PU series is found and K1 misses its utility margin at month 9 (`MEASURED-MISS`). The kill-consequence
implementer follows §51.1 and demotes the family's grants. The family rank record passed GR-2, so §51.0 and §40.3
require it to stand.

KILL-WEDGE-12 is the same class:
- its second trigger, "no powered, material predictive edge over the predictive baseline", is a utility comparison;
- its fallback, "Drop J-B-04's screen; J-B reports measurement plans and refusals", turns within-family orderings into
  refusals whether or not they hold a GR-2 `RankGrant`;
- it is missing from §51.0's list of value kills.

**Severity.** This is Medium, not High. Each conflicting reading is fail-closed, so no epistemic protection is lost.
On the default D-003 freeze path no GR-2 record can exist before month 6, so nothing is revoked there. The cost is a
legitimately earned grant suppressed on the data branch.

**Rationale.** These five lines are the last places where a utility kill gates permission, which is exactly the
separation R4 made the centre of its EP-15 work.

```diff
@@ 2862 (§15.4 "If killed")
-SR1b stays SeedPrior/Rank tooling; no predictive claim; no further rung investment for that family and observable.
+SR1b/SR2 make no claim of predictive edge over R∅ for that family and observable and get no further rung investment; each output keeps only the grants its own records support (a Rank earned under GR-2 stands; §51.0; R3X review, EP-15).
@@ 10604 (§51.1 KILL-RUNG-01, fallback column)
-Within that scope, middle-out is abandoned as a **predictive** ladder: rungs stay Prior/Rank tooling, no predictive claim, no further rung investment for that family and observable, data-led design with physics-guided interpolation.
+Within that scope, middle-out is abandoned as an **investment** in predictive value: no claim of predictive edge over R∅, no further rung investment for that family and observable, data-led design with physics-guided interpolation. A utility kill: it revokes no grant, and each rung output keeps only what its own GR records support (a Rank earned under GR-2 stands; §51.0; R3X review, EP-15).
@@ 11273 (§54.10, KILL-RUNG-01 row)
-rungs stay Prior/Rank tooling; no further rung investment for that family and observable;
+no claim of predictive edge over R∅ and no further rung investment for that family and observable, while grants earned under their own records stand (§51.0);
@@ 7979 (§40.5 KILL-WEDGE-12)
-| Month 12 | Drop J-B-04's screen. J-B reports measurement plans and refusals. |
+| Month 12 | Stop J-B-04 screen investment; the screen reports "no decision gain over the predictive baseline", and J-B's decision answers are measurement plans and refusals. A utility kill: within-family orderings keep only the grants their own GR-2 records support (§51.0; R3X review, EP-15). |
@@ 10654 (§51.1 KILL-WEDGE-12)
-| Month 12 | Drop J-B-04's screen; J-B reports measurement plans and refusals |
+| Month 12 | Stop J-B-04 screen investment and report "no decision gain over the predictive baseline"; J-B's decision answers are measurement plans and refusals. A utility kill: grants earned under their own risk contracts stand (§51.0; R3X review, EP-15) |
@@ 10587 (§51.0)
-(KILL-RUNG-01, KILL-RUNG-03, KILL-WEDGE-02) reads the
+(KILL-RUNG-01, KILL-RUNG-03, KILL-WEDGE-02, KILL-WEDGE-12) reads the
```

### R5-cc_5-02 (Medium): GF-55's witnesses contradict G-GYM-50

**Analysis.**
- **The task.** TASK-J-A-02-01's requirement is `(>= (obs crystallization_onset_temperature :scan_rate r) T_return)`
  (7405), with T_return = 22 °C in GF-55 (7421).
- **The rule.** G-GYM-50 requires "each counter is failed by some requirement-passing card" (10484; 4241; also
  7418–7419: "each counter-requirement must be failed by a card that passes the requirement").
- **Card C.** It supercools "to a 15 °C onset". It therefore fails the requirement itself, and cannot be the
  requirement-passing card that fails `refreezes`.
- **Card A.** Its crystallization onset is not given, so whether A witnesses `melts` cannot be decided.
- **The result.** A faithful G-GYM-50 refuses the corrected task (`FCHEM-GYM-TASK-UNSATISFIABLE`), so BD-103 cannot
  close on its honest arm without a plan amendment.
- **S07 itself.** The entry asks for "the full h(T) chart and the induction-time distribution, not one onset
  inequality". GF-55 never shows a card that passes the onset inequality and still fails recharge, so the fixture does
  not demonstrate what the correction is for.

A physically consistent card C uses the plan's own capsule-population model:
- the DSC onset marks the first capsules to crystallize, the largest ones;
- volume-limited nucleation gives a mean induction time ∝ R⁻³ (3112), 7,500 s at 1 µm in §16.8's worked case (3136),
  well beyond a 30 min rest;
- the population therefore passes the onset requirement and fails `refreezes`.

**Severity.** Medium: the criterion is wrong and costs schedule. It is not High, because the fix is local and no other
bead depends on GF-55's numbers.

**Rationale.** It makes the S07 gate decidable and makes its fixture exhibit the failure mode S07 names.

```diff
@@ 7420-7425 (§38.5, GF-55)
 satisfy jointly refuses `FCHEM-GYM-TASK-UNSATISFIABLE` before any campaign runs (G-GYM-50). **GF-55** (synthetic cards,
-skin analog 34 °C, declared margin 1 K, T_return 22 °C, rest 30 min): card A melts over 39–41 °C, so its melt fraction
+skin analog 34 °C, declared margin 1 K, T_return 22 °C, rest 30 min): card A melts over 39–41 °C and starts to
+crystallize at 37 °C (it passes `recharge`), so its melt fraction
 at 33 °C is 0 and it fails `melts` (no latent uptake under the skin); card B melts over 27–29 °C and, with
-crystallization onset 24 °C and induction times well inside the rest, passes both clauses; card C melts as B but
-supercools to a 15 °C onset, so it fails `refreezes` at 22 °C. PD-155, the reversed counter, passes A and fails B, and
+crystallization onset 24 °C and induction times well inside the rest, passes both clauses; card C melts as B, and its
+largest capsules give a 24 °C crystallization onset at scan rate r (it passes `recharge`), but its 1 µm majority's
+isothermal induction times at 22 °C (`crystallization_induction_time`; volume-limited nucleation, §16.8) leave the
+crystallized fraction below x_min after the 30 min rest, so it fails `refreezes` alone. PD-155, the reversed counter,
+passes A and fails B, and
 must be caught.
```

### R5-cc_5-03 (Low): KILL-WK-03's definitions omit the no-runner branch

**Analysis.**
- **Where the no-runner default routes.** Under that default (OPEN-SUB-100 and OPEN-SUB-170), G-WK-01 is
  `Unavailable` and "KILL-WK-03 with them as `UNMEASURED-KILLED`" (9283). G-WEDGE-01 then "exits on its KILL-WK-03
  fallbacks" (9284; 7135; 11142; 11272), and BD-082's no-runner form records exactly that.
- **What the kill's own texts say.** §43.4 defines the state as "for as long as KILL-WK-03 holds (a G-WK-00 failure, or
  a measured G-WK-01 miss)" (8777–8778). The kill paragraph says "G-WK-00 or G-WK-01 fails" (8772), and the §51.1
  trigger says G-WK-01's qualification "fails" (10633).
- **Why it still works.** E036 (§51.0: "a kill whose measurement has not run by its date fires") supplies the missing
  branch.
- **Why it matters anyway.** On the plan's default path, G-WEDGE-01 rows 2, 6 and 8 need KILL-WK-03 to have fired.
  The rows an implementer reads first should say so directly.

```diff
@@ 8778 (§43.4)
 exists: before G-WK-01, while no qualified host can run it (§46.1), and for as long as KILL-WK-03 holds (a G-WK-00
-failure, or a measured G-WK-01 miss). While it is unadmitted:
+failure, a measured G-WK-01 miss, or G-WK-01 `Unavailable` at its date because no qualified host can run the worker,
+recorded `UNMEASURED-KILLED`, §46.1). While it is unadmitted:
@@ 8772 (§43.4)
-**KILL-WK-03**: G-WK-00 or G-WK-01 fails;
+**KILL-WK-03**: G-WK-00 or G-WK-01 fails, or no qualified host can run G-WK-01 by its date (`UNMEASURED-KILLED`, status `Unavailable`; §46.1);
@@ 10633 (§51.1 KILL-WK-03 trigger)
-| G-WK-00, or G-WK-01's scientific, numerical, attestation or interface qualification, fails. A cost miss alone is KILL-WK-01 (ADR-112) |
+| G-WK-00, or G-WK-01's scientific, numerical, attestation or interface qualification, fails; or G-WK-01 is `Unavailable` at its date because no qualified host can run the worker (`UNMEASURED-KILLED`, never `MEASURED-MISS`; §46.1). A cost miss alone is KILL-WK-01 (ADR-112) |
```

### R5-cc_5-04 (Low): G-WK-07 inherits admission's miss

**Analysis.** Under ADR-112, G-WK-07 is "reported as a performance status beside admission, never as admission"
(8758), and BD-082 measures it separately (11950). The M1 acceptance row still records G-WK-07 as `MEASURED-MISS`
whenever G-WK-01 missed, even when the measured cost met T-B1-2. This is the coupling AR16 removed, left as residue
from before R4.

```diff
@@ 11141 (§54.3 Acceptance)
-lists G-WK-01 and -07 as recorded (`UNMEASURED-KILLED` after a G-WK-00 failure, `MEASURED-MISS` following a measured G-WK-01 miss, `Unavailable` under the no-runner form);
+lists G-WK-01 and -07 as recorded (`UNMEASURED-KILLED` after a G-WK-00 failure; after a measured G-WK-01 miss, G-WK-01 `MEASURED-MISS` and G-WK-07 its own measured performance status, never a miss inherited from admission (ADR-112); `Unavailable` under the no-runner form);
```

### R5-cc_5-05 (Low): AR20 residue in §37.6 and GOAL-16

**Analysis.** §37.6's own contract (7203–7226; ADR-115) says the sketch "does not prove universal zero-code
extension": new science takes a qualified level-2 path. Three lines still make the universal claim:
- the section's opening DESIGN sentence (7172);
- the sealant paragraph, which ends "shows the method is general" (7201);
- GOAL-16, "any further flagship without new crates" (694).

A level-2 generic extension may add a generic crate. That is legitimate as long as the crate is never flagship-named
(INV-SUB-05).

```diff
@@ 7172 (§37.6)
-**DESIGN.** A new flagship is a new directory, not new code: neither the protocol-kernel count nor the crate list
+**DESIGN.** A new flagship inside the admitted vocabulary (level 1 below) is a new directory, not new code: neither the protocol-kernel count nor the crate list
@@ 7201 (§37.6)
-like J-B: screens and refusals with a measurement plan. That outcome is acceptable and shows the method is general.
+like J-B: screens and refusals with a measurement plan. That shows composition within the admitted vocabulary; the
+cure-kinetics need becomes an `FCHEM-GYM-EXTENSION-GAP` contract for the level-2 path below.
@@ 694 (GOAL-16)
-| GOAL-16 | Flagships as data: J-A and J-B journeys; any further flagship without new crates. | §37–§40 |
+| GOAL-16 | Flagships as data: J-A and J-B journeys; any further flagship as data within the admitted vocabulary, or after a qualified generic extension (§37.6), never through a flagship crate. | §37–§40 |
```

### R5-cc_5-06 (Low): D11 residue, "measured Prony"

**Analysis.** §6.0 rule 5 says "A fitted law remains a calibrated model" (985–986). The glossary says a Prony/WLF card
"is a calibrated card … never a measured card" (12467), and §36's table labels Prony "Calibrated model" (6780).
§12.6 still says the virtual DMA and compression-set instruments use "measured Prony/WLF" (2481) and "measured Prony"
(2483), and §39.4's row 3 says "measured master curve (GeneralizedMaxwell + WLF)" (7699).

An implementer wiring the virtual instruments from §12.6 would type the card as measured. NL-05 would then refuse it,
so the error fails closed.

```diff
@@ 2481 (§12.6)
-(SeedPrior), measured h(T) and the SR2 PCM fraction; DMA and master curves use measured Prony/WLF, SR1b's
+(SeedPrior), measured h(T) and the SR2 PCM fraction; DMA and master curves use calibrated Prony/WLF cards fitted to measured master curves (`data/chemdb/models/`, §36.8), SR1b's
@@ 2483 (§12.6)
-SR2 k_eff, e and PCM inputs; compression set uses SR2 cellular plus measured Prony inside its admitted strain domain
+SR2 k_eff, e and PCM inputs; compression set uses SR2 cellular plus a calibrated Prony card inside its admitted strain domain
@@ 7699 (§39.4 row 3)
-measured master curve (GeneralizedMaxwell + WLF) in band where TTS holds
+a calibrated GeneralizedMaxwell + WLF card fitted to a measured master curve, in band where TTS holds
```

### R5-cc_5-07 (Low): the service-life refusal trigger covers the exempt prognosis

**Analysis.** The plan exempts a conditioned prognosis in four places:
- §9.1 lets an extrapolation be "stated as a separately typed `ConditionalPrognosis`";
- INV-DUR-01 allows "lifetime" wording "as the explicitly conditional, unqualified wording of a `ConditionalPrognosis`"
  (1855);
- G-DUR-80 (e) requires that such a prognosis "fires neither KILL-WEDGE-05 nor `FCHEM-DUR-BELOW-TESTED-T`", while the
  bare "lasts N years" form is refused (1866);
- KILL-WEDGE-05 states the same exemption (10621).

The refusal catalogue still triggers `FCHEM-DUR-SERVICE-LIFE` on "Any field-time or 'lasts N years' mapping" (7465,
14849) and on "Any service-life or field-time statement" (7849). The §39.8 example says "no claim maps … model time to
field time" (7811). A prognosis on a use-condition stress path (1842) is literally such a mapping. G-DUR-80 (e)
would catch a literal implementation, so this is Low.

```diff
@@ 7465 (§38.7)
-| Any field-time or "lasts N years" mapping (MR47, E007) |
+| Any qualified field-time or bare "lasts N years" mapping (MR47, E007); a sealed `ConditionalPrognosis` rendered with its conditions is not refused (§9.7; G-DUR-80 (e)) |
@@ 7849 (§39.10)
-| Any service-life or field-time statement (MR47; KILL-WEDGE-05) |
+| Any qualified service-life or field-time statement, or a bare one (MR47; KILL-WEDGE-05); a sealed `ConditionalPrognosis` with its conditions is not refused (§9.7) |
@@ 7811 (§39.8 example)
-→ Refused  FCHEM-DUR-SERVICE-LIFE   MR47 (E007): no claim maps chamber or model time to field time.
+→ Refused  FCHEM-DUR-SERVICE-LIFE   MR47 (E007): no qualified claim maps chamber or model time to field time.
@@ 14849 (App. K)
-| Any field-time or "lasts N years" mapping (MR47); alias FCHEM-REF-402 |
+| Any qualified field-time or bare "lasts N years" mapping (MR47); a conditioned ConditionalPrognosis is exempt; alias FCHEM-REF-402 |
```

### R5-cc_5-08 (Low): AR04's "no Actions" arm is unplanted, and BD-027 cites its dependent

**Analysis.** G-SUB-103 lists "no path dispatches or relies on GitHub Actions" (10372), and §47.6 rule 1 says "A
qualification record that cites an Actions run is refused" (9620–9621). Neither BD-603 nor BD-027 plants it: BD-027
says only that "no GitHub Actions workflow exists" (11845).

BD-027's other arm needs "BD-603's integration command" to refuse the candidate. BD-603 depends on BD-027 (11847), so
that arm cannot run when BD-027 closes, and §56.7 item 3 calls such a bead a planning error.

```diff
@@ 11847 (BD-603)
-planted: a failed qualification, a stale receipt and a concurrent base change (the swap refuses and the command retries) in a scratch repository;
+planted: a failed qualification, a stale receipt, a concurrent base change (the swap refuses and the command retries), a receipt citing a GitHub Actions run id and a candidate tree carrying `.github/workflows/` (both refused) in a scratch repository;
@@ 11845 (BD-027)
-a deliberately failing check leaves the candidate without a passing qualification receipt, which BD-603's integration command then refuses (the earlier pre-push arm could not fire on a local fast-forward; R3X review, AR04);
+a deliberately failing check makes `cargo xtask ci` exit non-zero and logs which check failed; its refusal by `xtask integrate` is BD-603's planted arm (the earlier pre-push arm could not fire on a local fast-forward; R3X review, AR04);
```

### R5-cc_5-09 (Low): the §54.4 M2 block omits two items

**Analysis.** Two items owned elsewhere are missing from §54.4:
- **KILL-RUNG-40's month-12 per-observable arm.** It is in §54.0's M2 row (11026), §54.12's month-12 row (11346) and
  BD-307 (12196), but not in §54.4's kill list, nor anywhere in §54.4.
- **G-CLM-72's M2 fixture arm.** It is in §50 (10448) and owned by BD-459 (12150), on which BD-180 depends, but not
  in §54.4's acceptance list.

This is the drift ADR-117's render is meant to catch. It is listed here because §54.0 rule 5's phase review reads
these rows.

```diff
@@ 11155 (§54.4 Kill / freeze at exit)
-Month 12: KILL-RUNG-02 (K2), KILL-WEDGE-06 (research WIP > 3 lanes while G-WEDGE-02 is red), KILL-WEDGE-08, KILL-WEDGE-12 (BET-08), KILL-GYM-06, -07, KILL-DUR-01.
+Month 12: KILL-RUNG-02 (K2), KILL-WEDGE-06 (research WIP > 3 lanes while G-WEDGE-02 is red), KILL-WEDGE-08, KILL-WEDGE-12 (BET-08), KILL-GYM-06, -07, KILL-DUR-01, KILL-RUNG-40 per observable (BD-307).
@@ 11154 (§54.4 Acceptance)
-Claims: G-CLM-03 (NL-70 arm, BD-459), -04 (K-OBS arm), -07.
+Claims: G-CLM-03 (NL-70 arm, BD-459), -04 (K-OBS arm), -07, -72 (M2 fixture arm, BD-459).
```

### R5-cc_5-10 (Low): BD-003 does not name the R4 projection controls

**Analysis.** §56.1 says the R4 projection families come "each with planted failures it must refuse (BD-003)"
(11768–11777). They are the scoped D-003 manifest and each ADR-063 shelving.

`check_beads_dag.py` already runs these negative controls (§4.1). BD-003's Done-when, the bead that commits the import
script and its projection check, still names only the R2 and R3 planted manifests (11811). Without them, a bead
closed on its Done-when could ship a projection check that lacks the R4 controls.

```diff
@@ 11811 (BD-003)
-as must one whose recorder is not an ancestor, in the projected graph, of a bead whose edges or form its branch changes (R3 review);
+as must one whose recorder is not an ancestor, in the projected graph, of a bead whose edges or form its branch changes (R3 review), and, for the R4 projection families (§56.1), a scoped D-003 manifest whose listed closure differs from the computed one or that omits the released edge BD-180 → BD-155, and an ADR-063 shelving whose science dependent lacks its shelved-input form or whose record edge is read as a science edge (R4 review);
```

### R5-cc_5-11 (Low): "only replay scope is ordered" is overcompressed

**Analysis.** INV-SUB-12's body (9135–9142) means that among the six determinism class names only the four replay
scopes form a strength order, and that numerical semantics "compose by §45.5's rules". §45.5 orders numerical
semantics ("Weakest input wins", 9200) and bound provenance ("no stronger than its weakest step", 9201), as do §6.7
(1189), INV-CLM-04 (1244) and BD-047.

ADR-107 (13485) and the App. K row (13744) say flatly "only replay scope is ordered". §45's table (9101) says "only
replay scope takes the weakest owner". A reader of the ADR register or the index alone would refuse an ordering that
BD-604 must implement.

```diff
@@ 13485 (ADR-107)
-only replay scope is ordered, and no single class composes weakest-wins across all five properties.
+among the six class names only replay scope is a strength order, numerical semantics and bound provenance compose by their own weakest-input and weakest-step rules, and no single class composes weakest-wins across all five properties.
@@ 13744 (App. K)
-| INV-SUB-12 | Only replay scope is ordered (`cross-isa` > `same-isa` > `one-host` > `none`); the six classes are adapter-boundary names |
+| INV-SUB-12 | Among the determinism classes only replay scope is ordered (`cross-isa` > `same-isa` > `one-host` > `none`); numerical semantics and bound provenance compose by their own §45.5 rules; the six classes are adapter-boundary names |
@@ 9101 (§45 table)
-Each §45.5 property composes by its own rule; only replay scope takes the weakest owner (INV-SUB-12; ADR-107)
+Each §45.5 property composes by its own rule: replay scope takes the weakest owner, numerical semantics the weakest input and bound provenance the weakest step (INV-SUB-12; ADR-107)
```

### R5-cc_5-12 (Low, pre-existing): §6.8 example 3 versus INV-RUNG-11

**Analysis.** The two texts disagree:
- Example 3 (1235) shows SR1b's ΔG = Δν_e·RT contrast reaching `AnchoredDelta` "only after G-CLM-01 passes for the
  edit class".
- INV-RUNG-11 (2866) makes network outputs "Rank-only (`PriorUse` plus at most one family `RankGrant`)", and
  OPEN-RUNG-03's default (2869) is "Rank-only (no contrast or threshold grant)".

Under §6.0 rule 4 that ceiling is policy v1 and lifts only by a policy amendment with an independent admission route.
An implementer of `grant()` (BD-450) and of `fchem-rung-network` gets two answers. The permission cell has been unchanged since
PLAN_R2 (`snapshots/PLAN_R2.md:874`); later rounds changed only the row's band column. I raise it because §6.0 rule 4 now makes the amendment route explicit.

```diff
@@ 1235 (§6.8 example 3, permission cell)
-| ER-E1 if scored / `AnchoredDelta` only after G-CLM-01 passes for the edit class |
+| ER-E1 if scored / under policy v1 `PriorUse` plus the family `RankGrant` (INV-RUNG-11); `AnchoredDelta` only after G-CLM-01 passes for the edit class and a policy amendment lifts INV-RUNG-11's Rank-only ceiling for it (§6.0 rule 4) |
```

### R5-cc_5-13 (Low): S15 index residue

```diff
@@ 14524 (App. K PROT-AGE-07)
-| Cleaner wipe or rub program (cleaner, load, stroke, counterface, cycles); measured only |
+| Cleaner wipe or rub program (cleaner, load, stroke, counterface, cycles); measured, or virtual only inside an admitted `SurfaceTransitionCard`'s box (M3; G-DUR-61 arm (c)) |
```

### R5-cc_5-14 (Low): EP-21 residue in the refusal wording

**Analysis.** §0.4 item 4, §6.0 rule 6 and INV-CLM-12 (1445) make the refusal `fix` an `EvidenceActionPlan` or a
`NoKnownIdentifyingAction` result. Two summary sentences still promise "the next measurement".

```diff
@@ 407 (§1.2)
-gets a refusal whose `fix` names the next measurement to take (an `EvidenceActionPlan`, INV-CLM-12).
+gets a refusal whose `fix` is an `EvidenceActionPlan` naming the measurement or experiment set that would decide it, or a `NoKnownIdentifyingAction` result (INV-CLM-12).
@@ 10993 (§53.3)
-refusals that name their next measurements,
+refusals that carry evidence-action plans or irreducible-ambiguity results,
```

### R5-cc_5-15 (Low): G-RUNG-04 omits the passivity check

**Analysis.** EP-09 split causality (CG0-10) from passivity (CG0-80; 9852). BD-145, the `fchem-rung-meso` bead that
owns G-RUNG-04, already runs CG0-80 (12130), but the gate's own rows list only CG0-10.

```diff
@@ 3046 (§16 G-RUNG-04)
-CG0-10 viscoelastic causality; CG3-05 TTS identities. |
+CG0-10 viscoelastic causality; CG0-80 passivity (G″ ≥ 0; Prony Eᵢ ≥ 0); CG3-05 TTS identities. |
@@ 10455 (§50.2 G-RUNG-04)
-G-VV-CG3-08; CG0-10; CG3-05 |
+G-VV-CG3-08; CG0-10; CG0-80; CG3-05 |
```

---

## 4. Checked and sound

### 4.1 Tool runs (`python3 -I -B`, from the repository root, nothing written)

- `check_plan_ids.py`: `defined=1708 referenced=1632 undefined=21 dup_in_K=0`.
  - All 21 undefined IDs are provenance references, not plan IDs. I read each in context: AN-001 (112, the
    format-example cell); BET-1, BET-2, BET-7 ("meta BET-n"); G-FC-4 ("B5 G-FC-4"); GF-1 ("B3 GF-1…7"); NL-1, NL-4,
    NL-8 ("mining"/"template" analogues); OPEN-GYM-1 ("B3 OPEN-GYM-1"); OPEN-OWN-LAB and OPEN-OWN-RIDER (aliases,
    123–124); UA-1…UA-9 (Appendix F's source rows).
  - Bead graph: `beads=257 edges=667 unknown_deps=[]`, `cycles=0`, `sinks_not_named_elsewhere=0`,
    `topo_order_violations=0`.
- `check_beads_dag.py`: `R4 projections: 37 of 37 OK`.
  - All eight R4 negative controls are refused: D3s without BD-180 → BD-155; BD-400 shelved with BD-169 or BD-303
    lacking a shelved-input form; S400 (alone and with each worker branch) with record edges read as science edges;
    BD-403 and BD-404 shelved with BD-172 lacking its form.
  - The scoped manifest's computed closure equals its listed one (`['BD-155', 'BD-171']`).
  - The checker prints `ALL OK`.
- `r3x_coverage.py`: `entries=99`, all seven owner logs present, `no disposition in owner log (0)`, `no R3X citation in
  plan (0)`.
- §50.0's gate counts reconcile by hand (18 + 10 + 29 + 13 + 16 + 30 + 8 + 4 + 35 + 1 + 78 + 7 + 3 = 252; 174 outside
  G-VV).
  - A stdin script found 178 gate rows in §50 and 74 CG rows in §48, family counts matching §50.0.
  - Every gate ID cited in Part IX resolves to one of those rows. The only unresolved strings were my regex truncating
    `G-VV-CGn-nn` and the `G-WEDGE-0n` placeholder at 11561.

### 4.2 (a) The epistemic chain, end to end

- **§6.0 rules 1–6 (965–993)** each name an enforcing rule, and none contradicts another. Rule 2's endpoint grant and
  rule 1's compositional default meet in §6.7's Permission row (1186), where GR-8 replaces the default "for the
  composite's own validated endpoint only".
- **GR-0…GR-8 and IR-1…IR-4 (1106–1128)** give one operation per rule. GR-2 and GR-3 keep the utility comparison
  outside validity, as does G-CLM-01 (10416: "a validity pass that misses the margin keeps its grants").
  - GR-4 binds K-PROMO to the query's selection policy. GR-7 binds K-VER to the convention predicate (D12).
  - The worked numbers hold: IR-2's separation is 2·1.96·Φ⁻¹(0.9875)/1.96 → 2.29 K, and the 0.445 reversal at
    0.1 K follows from Φ(−0.1/(√2·0.51)).
  - `FCHEM-CLM-NO-IMPLICATION` closes the set.
- **Per-axis "weakest input wins".** The §6.0 Propagation row (943), the §6.7 table (1181–1190), INV-CLM-04 (1244),
  BD-047, App. A ComposedEvidence (12407) and ADR-071 agree that the ordered axes are numerical kind, colour and ER
  rung, and that the §45.5 properties compose per rule. The only drift is the ADR-107 and index compression
  (R5-cc_5-11).
  - Colour and authority are kept apart: the Colour row is upstream `compose`, and the Authority row says "admission
    is never inherited".
  - So an `EndpointValidation` changes the endpoint's rung and permission (1188, 1186) without touching any
    component's colour.
- **EndpointValidation (1192–1204; NL-70 1371; G-CLM-72; BD-459).** The receipt binds the pipeline digest into the
  claim digest. Reuse for a component, another endpoint, another version or a wider population refuses, and GR-0
  survives. G-CLM-03's NL-70 arm is deferred from M0 under §54.0 rule 2 with owner BD-459 (1255).
- **Selection policy (1130–1143; INV-CLM-72; NL-71; G-CLM-71; G-CLM-05's M4 arm; BD-451).** This is coherent across
  §6.4, the ER-V demotion row (1158) and OPEN-CLM-70's default. The island arithmetic is cod_1's to recompute; I did
  not.
- **Data roots.** `ChainRoot`'s three kinds (6900, 6932), INV-DATA-160/161 (6258–6259), NL-05 (1368), A8 (1324), §32.4
  (6065, 6068), ADR-094 and §0.5's Stockroom bullet (231–234) agree. Literature and reference roots cap at ER-E1. A
  latent inference on an authenticated chain lives only in `data/inferred/` and never anchors (INV-DATA-161). The
  only residue is §12.6's wording (R5-cc_5-06).
- **KILL-WEDGE-05's exemption for a qualified prognosis (10621)** agrees with §0.4 item 10 (184–187), §4.3 anti-goal
  6 (729–731), §9.1, INV-DUR-01, -02 and -80, and G-DUR-80 (e), which tests both directions. The only gap is the
  refusal-catalogue trigger (R5-cc_5-07).
- **§51.0's value-kill rule** is applied correctly in KILL-RUNG-03 (10644), KILL-WEDGE-02 (10618), KILL-GYM-03 (10627),
  §40.3 (7935, 7952, 7954) and G-RUNG-06. The exceptions are R5-cc_5-01's five lines.

### 4.3 (b) Delivery semantics

- **Shelving (§56.7 item 5, 12292–12326; §54.0 rule 7, 11092–11093; G-WEDGE-02 row 2, 7146; G-WEDGE-04 row 5, 7163;
  §54.6's kill row, 11184).** These agree:
  - record edges are satisfied by the shelving record, so BD-180 is never blocked;
  - science edges need a shelved-input form;
  - an early shelving writes `UNMEASURED-KILLED` with `OperationallyBlocked` or `Unavailable`, never
    `MEASURED-MISS`;
  - shelving is permitted under any freeze, so a red G-WEDGE-02 cannot deadlock.

  The checker implements and refuses each of the planted cases (§4.1).
- **The scoped D-003 default.** §56.5 (12074–12086), BD-123 (12030), BD-143 (12128), BD-610 (12029), §37.5's freeze
  row (7153), §54.4 (11157), §54.10 (11270), §40.3 (7949), ADR-016.12 (9006), NS-01 and NS-02 (758–759) all say the
  same thing:
  - the seed is BD-153, the closure BD-155 and BD-171, with four released edges and none added;
  - the widest manifest is used only for an unresolved seed;
  - PCM crystallization and coating transport stay live (G-VV-101; BD-610's planted arm).

  BD-610 (M1) precedes BD-123 (month 3), and BD-600 is an M0 bead, so the branch record is not blocked by its query.
- **The no-runner `Unavailable` rule.** §0.4 item 9, §46.1 (9274–9286), §37.5 row 1 (7135), §43.4 (8768–8770, 8777),
  §54.3 (11141–11143), §54.10 (11272), §56.7 item 5 and the no-runner forms of BD-081 (11949), BD-082 (11950) and
  BD-183 (11947) agree:
  - the worker-dependent and full-size process arms are `Unavailable` and deferred;
  - KILL-WK-03 is `UNMEASURED-KILLED`, never `MEASURED-MISS`;
  - G-WEDGE-01 exits on its fallbacks with the branch recorded;
  - after a G-WK-00 PASS, the no-runner form writes the miss projection.

  The kill row's own wording lags (R5-cc_5-03).
- **M0–M6 exits.** §54.0 rule 1 (fallbacks only as named in §37.5) and rule 3 (E036) apply everywhere. Rule 6's
  tooling versus product exit is wired to G-PORT-100 and KILL-PORT-100 (10548, 10610) at every product exit from M2,
  and rule 7's scoped statuses refine, never relabel, the kill states.
  - For the M2 exit I checked every G-WEDGE-02 row's fallback under the default combination (scoped freeze plus no
    runner): row 1 unscored, row 2 KILL-WK-03 refusal, row 3 tooling, rows 4–6 on their own data or battery, row 7
    the month-6 record, row 8 the freeze form. No row blocks.
  - Under §54.0 rule 6 that default exit is recorded as a tooling exit.

### 4.4 (c) Residue sweep for the replaced rules

| Replaced rule (marching order) | Searched for | Result |
|---|---|---|
| "weakest input wins" as one global rule | `weakest` (34 hits read) | Per-axis everywhere. Only the ADR-107 and App. K compression remains (R5-cc_5-11) |
| Utility comparison as a grant condition, or a utility kill gating grants | `beat … R∅`, `does not beat`, `UtilityComparison`, `utility kill`, every value-kill row | KILL-RUNG-01 (2862, 10604, 11273) and KILL-WEDGE-12 (7979, 10654) (R5-cc_5-01). GR-2, GR-3, G-RUNG-06, G-CLM-01, KILL-RUNG-03, KILL-WEDGE-02 and KILL-GYM-03 are clean |
| One deciding measurement per refusal | `deciding measurement`, `would decide`, `next measurement`, `names the measurement` | 407 and 10993 (R5-cc_5-14). 2842 (the plateau premise's Tg) is a case where one measurement does decide |
| Two provenance roots; inferences in chemdb | `ChainRoot`, `data/inferred`, `measured Prony`, `measured card` | §12.6 and §39.4 wording (R5-cc_5-06). `measured master curve` elsewhere names the observation, correctly |
| Shelving as `MEASURED-MISS`, or shelving blocking M2 | `shelv`, `UNMEASURED-KILLED`, `CAP-QUEUED` | Clean (§4.3) |
| Unscoped D-003 freeze | `D-003` (59 hits read) | Clean. Every freeze statement is scoped by BD-123/BD-610 or marked as the widest upper bound |
| No-runner as a worker miss | `qualified host`, `qualified runner`, `no eligible host`, `worker miss` | Kill-row wording only (R5-cc_5-03). G-WK-07's status coupling (R5-cc_5-04) |
| Replay comparing execution cost; one determinism class per crate | `replay` with cost, wall, timing or RSS; `Determinism class` | Clean. 4056, 8741, BD-110 (12000) and §44 row rule 2(c) agree, and the glossary row (12417) is updated |
| Single onset inequality for recharge (S07) | `melting onset above`, `skin-analog` | Only as rejected text (7405, 13454, 14738). The fixture defect is R5-cc_5-02 |
| Zero-code extensibility (AR20) | `new code`, `without new crates`, `zero-code` | 7172, 7201, 694 (R5-cc_5-05) |
| Integration novelty as a premise | `BET-180`, `novelty` | Clean. §1.2 (409–416), §0.4 item 17, BET-180 (639), G-GYM-45 (10494), G-CLM-90 (10451) and §51.2 (10682–10683) make it a falsifiable bet with a physical arm |

### 4.5 (d) R3X sample

The command `python3 -c "import random; random.seed(5); print(sorted(random.sample(range(99),15)))"` gives
`[3, 6, 14, 20, 31, 32, 45, 47, 59, 60, 67, 79, 83, 88, 94]`. Mapped to the 99 `### <ID>` headings of
`R3X_deep_review_external.md`, in order, those positions are the entries below.

| Pos. | Entry | Normative rule | Executable acceptance test | Residue | Verdict |
|---|---|---|---|---|---|
| 3 | S04 sol fraction → species-resolved source | §16.4 `MobileSpeciesInventory` (2980–3005); units in App. E.13 (12898–12902); separate sol and extractables keys (5576–5577) | G-RUNG-52 (3051; 10480); GF-52; PD-152; BD-353 (12171) | None. `source_sol_fraction` survives only as "(was …)" (2360) | REFLECTED. Nit: no PD plants a mass-fraction flux that drops ρ |
| 6 | S07 recharge inequality reversed | §38.5 operating window (7405), positive controls (7416–7419), ADR-055 | G-GYM-50 (4241; 10484); GF-55; PD-155; BD-103 (11987) | None. The old counter appears only as rejected text | **PARTIAL**: GF-55's witnesses contradict G-GYM-50 (R5-cc_5-02) |
| 14 | S15 evolvable surface model | §39.2 `SurfaceTransitionCard` interface (7589–7637; ADR-060); INV-DUR-61 (1873) | G-DUR-61 arms (a)–(e) (1875; 10500); KILL-DUR-61; BD-403 (12176); M3 row (12243) | App. K row only (R5-cc_5-13) | REFLECTED (index nit) |
| 20 | S21 tight-binding arithmetic | §18.1 (3370–3383); INV-RUNG-62 (3482). I recomputed 4,550 − 3,600 = 950 s (26.4 %), 3,600/0.70 = 5,142, 3,240/0.70 = 4,628, 0.14 × 6,500 = 910 s, 3,240/10 = 324 s ≈ 2,314 gradients at 0.14 s | G-RUNG-64 (3484; 10505); §56.6 (12245) | None. Nit: 3314 calls the derived band "measured" | REFLECTED |
| 31 | EP-09 a truly noncausal control | CG0-10 subtracted KK under a fixed convention, with `kk-unsupported` (9851); CG0-80 passivity (9852) | PD-19, PD-180, PD-130; BD-145 (12130), BD-101, BD-178 | None. "High G′, low G″" appears only as rejected text | REFLECTED. Nit: G-RUNG-04 omits CG0-80 (R5-cc_5-15) |
| 32 | EP-10 DSC metamorphic domain | CG3-10 (9907): full-support integral, window plus lost-tail bound, gain in the budget, model-specific onset trends | G-VV-CG3-10; PD-181 (`FCHEM-PROT-TAIL-UNBOUNDED`); BD-089 (11962) | None | REFLECTED |
| 45 | EP-23 foil is a role | 5070–5080; INV-GYM-82 (5096); §24.1 (4272–4274) | G-GYM-83 (a)–(d) (5097; 10437); PD-189; BD-103's property test | None states a material ban. "Loophole (a foil satisfies the task)" (5063) stays consistent because a foil fails the documented function by construction | REFLECTED |
| 47 | EP-25 declared ambiguity sets | §11.3 `AmbiguitySet` and `AssumedAmbiguity`, monotone lower bound, "robust to declared set S" (2189–2201); stopping in §26.5 (4754–4757) | G-CLM-74 (2215; 10450); PD-178; BD-460 (12145) | None | REFLECTED. Nit: the unscoped-"robust" arm has no PD id |
| 59 | D10 small inconsistencies | Alkanes C14–C25 = 12 (6518, 7384); EW_water 9.0075 (5771–5776); recipe arithmetic confirmed and constants unified (5929–5932); E.23 statistics kept (12988–12990) | BD-125 curation; G-DATA-15 bit-identical reproduction (5942; 10390) | None | REFLECTED |
| 60 | D11 transformation roles | §6.0 rule 5 (981–988); §32.7 item 4; §36.8 six roles and three roots (6887–6941); NL-05; INV-DATA-94, -160, -161 | G-DATA-97 (6945; 10399); amended G-DATA-02; BD-557 (12037) | §12.6 (2481, 2483) and §39.4 (7699) | **PARTIAL**: residue (R5-cc_5-06) |
| 67 | AR04 local merge enforcement; DSR as the direct CI path | §47.6 (9594–9647): no Actions; the `xtask dsr-qualify` receipt; `xtask integrate` with `update-ref` compare-and-swap; hooks are conveniences only; ADR-103; OPEN-SUB-103 [U] for DSR hosting | G-SUB-103 (10372); BD-603 (11847) | None. Pre-push appears only as the rejected mechanism | **PARTIAL**: the "no Actions" arm is unplanted and BD-027 cites its dependent (R5-cc_5-08) |
| 79 | AR16 scientific admission versus performance | G-WK-01 (8752), G-WK-07 (8758), KILL-WK-01 amended (8760–8770), ADR-112 | BD-082's transport-delay test (11950); G-WK-100 (10376) | §54.3's G-WK-07 status coupling (11141) | **PARTIAL**: residue (R5-cc_5-04) |
| 83 | AR20 two-level extension contract | §37.6 (7203–7226); ADR-115 | G-GYM-102 (10474); BD-184's level-1 refusal arm (12186); the level-2 arm in §56.6 (12251) | 7172, 7201, GOAL-16 (694) | **PARTIAL**: residue (R5-cc_5-05) |
| 88 | AR25 numerical proof versus empirical testing | §45.5 rule 5 (9213–9215); FACT on `fs_math::det` versus fs-ivl (9217–9225); §44.5 (9081–9083) | G-VV-103 (10527); BD-604 (11913) | None. "Proven" at 565, 7135 and 10534 is the tooling label | REFLECTED. Nit: BD-604's adversarial list omits "discontinuities" (9224) |
| 94 | A06 a qualified human-perception lane | NONGOAL-07 (717); §28A.1 A06 row (5189) keeps three distinct quantities; INV-CLM-40 (5200); BET-46; OPEN-OWN-41 defaults to no study | G-CLM-40 (10496); G-GYM-60's refusal arm (7526; 10508) | None. No lane draws critical-path budget before G-WEDGE-02, and A06 is last in the lane order (5172–5178) and absent from the wedge rows | REFLECTED |

The helper agents' traces are process provenance. I re-read the plan text behind every PARTIAL, every residue line
above and the gate and rule anchors of the REFLECTED rows. The recomputations credited in the table, those for S21
and IR-2, are my own. The helper agents also reported recomputing EP-09's KK residuals, EP-10's window integrals
(240; 192.080; 230.949; 244.8) and D10's recipe figures; I did not rerun those, and they are cod_1's remit.

### 4.6 Not verified

- **[U]** Whether DSR's `dsr quality --tool` hosts the `xtask dsr-qualify` adapter as §47.6 assumes. The plan marks
  this as OPEN-SUB-103 itself.
- **[U]** The build and confinement wiring (the `xtask worker-attest` closure, `check-stack-lock`, FD-19) against the
  pinned upstream code. That is agy_1's remit; I read only the plan's own bead text.
- **[U]** The R4 statistical figures (GF-41, GF-54, the confidence-sequence restarts, G-CLM-71's 0.73 and "< 1 %",
  DUR4 sizing). They are cod_1's remit and I did not recompute them.

PASS R5 DONE planning/reviews/R5_cc_5.md
