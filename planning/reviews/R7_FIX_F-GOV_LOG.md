# R7 fix pass: F-GOV log (governance; Gemini-found)

Integrator F-GOV (Claude). Scope: every `R7-agy_2` finding (01–10) and `R7-cc_9-08`, under brief rules 15–18. An
earlier F-GOV agent hit a usage limit before making any plan edit and wrote no log; this pass started fresh, after
F-SCI-A, F-SCI-B, F-STAT and F-GEM had finished. Every finding was read in full in `R7_agy_2.md` or `R7_cc_9.md` and
checked against the live plan before any edit. All plan edits are exact-string edits made with the Edit tool. No file
was deleted.

Plan after this pass: 17,109 lines, SHA-256 prefix `fd6cabd181c968f8`.

## 1. Dispositions

| Finding | Sev. | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R7-agy_2-01 | High | Applied with correction | §48.12 exactness table (X-Exact); §49.1 `provider_scope`; §49.3 rule 6; §49.2 J0 table (DSC row); §48.10 CGR-01 (PD-52); §56.3 BD-059; App. K PD-52 | none | Confirmed: in PLAN_R6 every X-Exact seed row was `conserved-quantity`, so "plus the CG0 construction-liveness test" was R6 residue once R6X typed atomic weights as `interval-source-fact` and the canonical label as `graph-equivalence`, neither of which has a CG0 gate. The old `null` wording, read fail-closed, refuses the J0-touch and J0-network examples. It also deadlocks an honest uncharged MD row: CG2-03 is demanded, becomes inapplicable, and cannot be deleted (D21, CGR-07; §2.1). The DSC row lacked X-Consist's CG1-02. Correction to the reviewer's fix: see §2.1 |
| R7-agy_2-02 | High | Applied with correction | §48.12 `refusal` row and the `exact-long-chaotic-trajectory` floor row; §49.3 rule 9; CGR-01 (PD-450 fifth arm); BD-059; App. K PD-450 | none | Confirmed: §48.12 allowed only `exact-long-chaotic-trajectory` for `refusal`, while §49.4 requires service-life, tack and compression-set refused rows. Following rule 16, the class is the refused proposition's: the chaotic class only for `FCHEM-GYM-CHAOTIC-TARGET`, `none` otherwise. The floor row's retired alias `FCHEM-REF-304` now follows the canonical name, in §38.7's "≡ B3" form, so App. K's location for FCHEM-REF-304 stays true (rule 15). Correction: §2.2 |
| R7-agy_2-03 | High | Applied with correction | §54.0 rule 7; §56.3 BD-600; §56.4 BD-610; §37.5 | none | Confirmed all four parts: BD-600's flat six-variant enum; rule 7 lacks `Pending` and `NotApplicable`; "the four" stood against five non-measurement variants; §37.5's `status` was untyped. Correction: §2.3 |
| R7-agy_2-04 | Medium | Applied with correction | §50.4 (new header paragraph; G-WEDGE-00, -01, -02 rows); §50.3 G-VV-102; BD-600; App. K PD-456; App. K G-WEDGE-00…02 | none | Every phantom item was checked for an owner before removal: G-SUB-01…03, the G-WK-00 receipt, the method-keyed Tg model (C124, G-ID-02) and the 29 live G-VV gates are in §54.2's acceptance; the PubChem subset is BD-039's; "CG0 residuals < 1e-10" had no source. "touch cooling" (OPEN-OWN-05) and "5-year" (row 4 says N-year) are gone. Correction: §2.4 |
| R7-agy_2-05 | Medium | Applied with correction | §48.13 (new Scope paragraph); §50.5 liveness rot; §52.2 RISK-19; App. K RISK-19 | none | Confirmed: §50.5 said non-G-VV thresholds sit "in an ADR", against §48.13 ("read by every gate", INV-VV-02) and §25.7. The scope gap is real, since CGR-05 admits any change whose OC record holds. RISK-19 named loosening only. Correction: §2.5 |
| R7-agy_2-06 | Medium | (a)(i) applied as one clause; (a)(ii) rejected; (b) applied | §38.5 `EvaluatorQualified`; §48.12 new `domain-enclosure` row; §49.1 `proposition_kind`; App. A Proposition kind | none (a kind value, not an ID) | (b) is real: G-DATA-90 (M1, BD-554) emits realized-composition intervals and GF-82 (G-GYM-50, M1) a certified 60 kJ/m² bound, and none of the ten closed kinds is a certified range bound over a box, so rule 6 would refuse both rows (fail-closed but blocking). (a)(ii) rejected: §2.6 |
| R7-agy_2-07 | Medium | Applied | §50.2 G-GYM-45 On fail; §54.12 Month 30 and Month 36; §56.6 M4–M6 row | none | BET-550's own falsifier, fallback (KILL-PORT-40) and honesty-defect rule (§2, §51.2) now appear in On fail. The intra-M5 order (after G-GYM-44) is stated as an order dated by §54.16's schedule; no slip rule was invented |
| R7-agy_2-08 | Medium | Applied (wording only, rule 18) | §56.0 id-block paragraph; §54.16 item 3; §56.6 next-id rule | none | BD-675 is named in both lists, and the BD-611…BD-674 gap is stated. The §56.6 rule is now "the next id above the highest id in the §56 tables when it is minted", which cannot collide. The bead counts (257 in §56.0 and §56.7 item 1) are left for C-R7 (§4) |
| R7-agy_2-09 | Medium | Applied with correction | §37.0 "What counts as green"; §37.1 typed-outcomes rule; §37.3 `JourneyReceipt` comment | none | Confirmed: §37.0 and §37.1 defined green only by `journey.toml`'s allowed set, so an INV-WEDGE-03 withdrawal could read as red. Green is now the receipt's `integrity`, with the event-derived outcome allowed; `IntegrityStatus` is `Pass` or `Fail { reasons }`. Rejected part: mapping stage outcomes onto §54.0 rule 7 (§2.7) |
| R7-agy_2-10 | Low | Applied in part | §36 table header; §47.5 new row; App. K INV-CLM-08 | none | §36's column holds roles and one claim form ("Ordinal"), so it is now headed "Role or claim form". §47.5 gains the `journey --check-schema` and INV-WEDGE-01 lint row. INV-CLM-08's K row now carries R01's clause. The OPEN-VV-10 K row is rejected: it matches its §53.1 title, and R01's extension to unmatched kinds is a design default, not part of the open question |
| R7-cc_9-08 | Low | Applied (with -07) | §50.2 G-GYM-45 phase column; §56.6 M4–M6 row (Work and Closes on) | none | The phase column is the register of record (§54.0 rule 2), so the longitudinal arm's M5 synthetic and M6 physical phases go there |

## 2. Corrections to the proposed fixes, with evidence

The script in Appendix A computes every outcome below; its output is in Appendix B.

### 2.1 R7-agy_2-01: what a `null` scope requires

agy_2's fix lets a `null`-scope row meet only "the kind's unconditional floor". That would break an existing test.
The MD density seed row's ensemble gates (CG1-05, CG2-61, CG3-60) are conditioned on the row being an MD sampler. Under
a literal "unconditional only" floor they wait for the receipt, so PD-450's fourth arm (the MD row without CG2-61 and
CG3-60) would pass at M0. The R7 rule instead requires every gate whose condition the row's own kind, class,
exactness, rung and key fix. Only a gate conditioned on a fact that the provider's receipt alone states waits:
- CG2-03 on Ewald or PME electrostatics;
- CGO-02 on an external-code counterpart;
- the balance and order gates of the provider's equations and method.

Results (Appendix B, part 1):

| Row | R7 rule | Old fail-closed reading |
|---|---|---|
| J0-touch contact | pass | refused: no CG0-02, CG0-03 |
| J0-network plateau | pass | refused: no CG0-80, CG3-05, CG3-08, CGO-02 |
| J0-touch DSC as printed | refused: no CG1-02 | refused: no CG1-02 |
| J0-touch DSC with CG1-02 | pass | pass |
| Gel point | pass | pass |
| Honest TraPPE-UA MD row | pass | refused: no CG2-03, CGO-02 |
| PD-450 arm 4 | refused (no CG2-61, CG3-60) | refused |

The old reading deadlocks: the honest MD row must carry CG2-03, and once the receipt shows no electrostatics, CG2-03
is inapplicable ("inapplicable evidence leaves the row `ungated`", rule 2) and undeletable (rule 1, CGR-07). That row
never goes green. Under the R7 rule CG2-03 never joins for that provider; a PME receipt makes it mandatory.

I also did not take agy_2's tie of `null` to `implementation_status: unimplemented`. A row can be implemented before
its provider's first receipt. The condition that matters is whether the method card and run receipt exist, and the
fail-closed guard is that a `null` row is never `green`. That guard is tested as a new PD-52 arm, which extends an
existing PD rather than minting one.

For a recorded gate that a later provider change makes inapplicable, the row is superseded (rule 1). The gate id is
never deleted.

### 2.2 R7-agy_2-02: the refusal arm needs no new seed row

agy_2's BD-059 text has "the 13 seed rows plus the J-B-02 refusal row" passing. §49.0 and §49.4 hold no J-B-02
registry row at M0: there are 13 seed rows plus J0-network's plateau row. Adding one would change counts that recur
plan-wide. PD-450's fifth arm is therefore a planted fixture row: a service-life refusal row typed
`exact-long-chaotic-trajectory`, which is refused, and its twin typed `none`, which passes. The seed count is
unchanged.

The class is decided from the refusal's §29.6 code, which the row's certificate carries. That makes the rule
mechanical:
- `FCHEM-GYM-CHAOTIC-TARGET` takes exactly `exact-long-chaotic-trajectory`;
- every other code takes exactly `none`.

A chaotic-target row typed `none` is also refused, because §49.1 allows `none` only where the map matches no class
(Appendix B, part 2).

The new `none` refusal floor is the gate that fires the row's code on its planted input with its honest control
(G-DUR-01 for tack; G-GYM-03's refusal battery), plus G-CLM-06 for the plan and CG5-01. agy_2 also listed `G-CLM-06`
as a "refusal gate", which I kept in its actual role: the gate that checks the plan.

### 2.3 R7-agy_2-03: cite the list once instead of copying it

agy_2's fix re-enumerates all nine dispositions in BD-600 and again in BD-610. Duplicating the list is what produced
this defect, so instead:
- BD-600 types "§54.0 rule 7's three fields" as the one status vocabulary;
- BD-610 cites "rule 7's closed list";
- §37.5 names the record;
- §50.4's new header sentence says each exit's status is that record (brief rule 17).

Rule 7 maps `CriterionMet` and `Pending` to §50.0's pass and `PENDING`, so G-VV-100's "no `PENDING` coerces to `PASS`"
stays true as written and was not edited. "The four" are now named (`Underpowered`, `Unavailable`,
`AwaitingAcquisition`, `OperationallyBlocked`), and `Pending`, `NotApplicable` and `Superseded` are excluded from
`UNMEASURED-KILLED`.

### 2.4 R7-agy_2-04: §50.4 rows and PD-456

Each §50.4 summary was rebuilt row by row from §37.5's text and checked by script: G-WEDGE-00 and -01 cite rows 1–9
and G-WEDGE-02 cites rows 1–8, matching §37.5 exactly, and none contains the five banned items (Appendix B, part 3).
Two sub-clauses agy_2's text dropped were restored ("exactly one from BD-029 on"; "each non-parse a typed `FCHEM-IO-*`
refusal").

For PD-456, agy_2 proposed "drifts across all seven wedge exits". I added one concrete fixture of the class the two
existing fixtures miss: a summary that drops an obligation (G-WEDGE-02 without §37.5 row 7, KILL-RUNG-01's dated
disposition). The plan text itself contained exactly this defect before this pass. G-VV-102's criterion now names
drops explicitly.

### 2.5 R7-agy_2-05: scope only, no new mechanism

The §48.13 Scope paragraph states precedence and is enforced by mechanisms that already exist:
- a sealed design's registered threshold is fixed by its seal (pre-analysis hash, sealed before outcome access, §12.5
  and §15.4), and a running monitor's α share and restart policy are registered before first resolution
  (INV-CLM-81), so a requalified region applies only to a new sealed design or a fresh monitor segment;
- a task threshold is a `TaskSpec` atom, edited only by minting a new `TaskId` (§25.1, `FCHEM-GYM-TASK-MUTATED`,
  PD-454's third arm).

No test was added. §50.5 now says every gate's acceptance region sits in the ratchet (INV-VV-02) under CGR-05. agy_2's
"with an ADR where a non-G-VV policy changes prospectively" was dropped because nothing in §48.13 supports it.

### 2.6 R7-agy_2-06: why (a)(ii) is rejected, and (a)(i) as one clause

(a)(ii) would report a task whose requirement and counter clauses have an empty intersection over observable space as
`EvaluatorQualified` plus `InfeasibilityCertified` (`FCHEM-GYM-TASK-UNSATISFIABLE`). A reversed or mis-declared clause
of PD-155's kind can produce exactly that empty intersection. The task would then be certified impossible, a claim
about the research problem, instead of being caught as an evaluator defect. That is the confusion R03 exists to
prevent (§38.5: "Controls test the task's evaluator; they never decide whether the research problem is already
solved"). A task whose own clauses contradict is a specification defect, and `FCHEM-GYM-EVALUATOR-UNQUALIFIED`
(fail-closed, no campaign) is the correct outcome. The current text is right and was kept.

(a)(i): instead of a new `SyntheticEvaluatorFixture` type, one clause says that a synthetic control card is a record
of observable values, not a candidate. It may therefore lie outside the design box and never witnesses feasibility
(PD-454's second arm). G-GYM-50 requires qualification only for a campaign's task, so GF-82's certified 80 kJ/m² task
needs no evaluator card. No GF-82 text changed.

(b): `domain-enclosure` takes `none`. Its floor is built only from existing gates: G-VV-103 (bound provenance, M0);
G-DATA-90 where composition enters (M1); G-GYM-50 for a task-status bound (M1) or G-GYM-41 for an A02 certificate
(M3); and CG5-01. No planted arm was added. Rule 6's existing certificate-match clause refuses a box-enclosure
certificate on a `constitutive-evaluation` row and vice versa. A dedicated PD-450 arm is noted for the polishing rounds
(§5).

### 2.7 R7-agy_2-09: stage outcomes are not rule-7 dispositions

agy_2 proposed mapping an invalidated stage to `Superseded`, `Unavailable` or `AwaitingAcquisition`. Journey stage
outcomes (`Evaluated`, `Refused`, `Indeterminate`) are claim outputs. §54.0 rule 7's dispositions are for gate, kill
and branch results. A wedge row such as G-WEDGE-00 row 7 reads the receipt's `integrity`, and §10.3 already maps an
invalidated `CalibrationAssessment` for the assessment layer. Mapping stage outcomes into rule 7 would create the
layer confusion ED-21 removed. `IntegrityStatus` is defined through §37.0's green test instead. Failure covers an
outcome neither allowed nor event-derived, a stale former grant after an event, a stub, a failed known answer, and a
cancelled run.

## 3. Decidability statements

Each test I added or changed. Outcomes marked † are computed by Appendix A (output in Appendix B).

1. **§49.3 rule 6, `null` scope; PD-52's new arm (CGR-01, BD-059).**
   - (i) Defect: the MD density row with `provider_scope: null` and `gate: "green"`. Outcome: refused,
     "null scope never green". †
   - (ii) Honest: the same row `ungated`, whose battery holds the provider-independent floor (CG1-05, CG2-61, CG3-60,
     CG2-04, CG2-05, CG3-03, CG3-09, CG4-02, CG5-05, CGX-03) and no CG2-03. Outcome: passes. The four printed J0
     batteries also pass, the DSC row once CG1-02 is added. †
   - (iii) Rule: refuse iff (scope = null ∧ gate = green), or battery ⊉ F_indep(row) while null, or
     battery ⊉ F(row, scope) once resolved. F_indep holds every gate the row's kind, class, exactness, rung and key
     fix. A resolved no-electrostatics MD row passes without CG2-03; a resolved PME row without CG2-03 is refused. †
   - Regression check: PD-450's fourth arm (no CG2-61, CG3-60) stays refused under a `null` scope. †
2. **§48.12 X-Exact obligation.**
   - (i) Defect: the X-Exact `algebraic-identity` composition-closure row without CG0-04 is refused, because its kind
     names a CG0 certificate. Under the pre-R7 text, the honest atomic-weight row (CGO-03, CG3-04, CG5-01) was also
     refused for lacking a CG0 gate: the defect fired on correct input.
   - (ii) Honest: the atomic-weight row passes on CGO-03, and the canonical-label row passes on CG3-01 and CG3-02.
   - (iii) Rule: an X-Exact battery must hold its kind's named exact-certificate gate. A CG0 gate is required only
     where the kind's floor names one.
3. **§49.2 DSC row battery (+CG1-02).**
   - (i) Defect: the printed battery is refused for lacking CG1-02 under X-Consist. †
   - (ii) Honest: with CG1-02, the battery passes. †
   - (iii) Rule: X-Consist ⇒ CG1-02 ∈ battery.
4. **PD-450 fifth arm and §49.3 rule 9 (CGR-01, BD-059).**
   - (i) Defect: a refusal fixture row carrying `FCHEM-DUR-SERVICE-LIFE` and typed `exact-long-chaotic-trajectory` is
     refused. †
   - (ii) Honest: its twin typed `none` passes. The chaotic-target row passes with its class, and is refused typed
     `none`. †
   - (iii) Rule: claim_class = `exact-long-chaotic-trajectory` iff code = `FCHEM-GYM-CHAOTIC-TARGET`; otherwise it must
     be `none`.
5. **G-VV-100 as BD-600 now states it** ("no `Pending` or `NotApplicable` arm coerces to `CriterionMet`").
   - (i) Defect: a phase evaluator that records a desk-checked arm as `CriterionMet`. The manifest has one required
     arm with no execution receipt, yet the exit is reported passed. Refused.
   - (ii) Honest: the arm stays `Pending`, and the exit reports one outstanding obligation.
   - (iii) Rule: an exit passes iff every required arm is `CriterionMet` with a receipt. A `NotApplicable` arm is not
     required and never fills a required one.
6. **PD-456's third drift (G-VV-102, BD-600).**
   - (i) Defect: a §50.4 G-WEDGE-02 summary whose obligation set is §37.5 rows {1–6, 8}. The plan compiler computes
     {1–6, 8} ≠ {1–8}. Rejected, naming row 7.
   - (ii) Honest: the summary regenerated from §37.5 has the equal set {1–8} and passes. The live plan's three
     rebuilt rows give equality: {1–9}, {1–9} and {1–8}. †
   - (iii) Rule: set equality between the rendered obligations and the defining record's rows.
7. **§37.0 journey green (exercised by BD-068's existing fixture; no new test).**
   - (i) Defect: a runner that marks J0-touch red after the registered K-VER revocation, because the derived
     `FCHEM-CLM-NO-ADMISSION` refusals are not in `journey.toml`'s allowed set. That blocks a correct withdrawal (the
     §37.7 failure mode).
   - (ii) Honest: integrity passes, the journey is green, and evaluation coverage falls by exactly the two stages.
   - (iii) Rule: red ⇔ `integrity = Fail`.
8. **Not tests (no statement needed):**
   - §48.13's Scope paragraph is enforced by the existing seals (§2.5);
   - the §38.5 clause is already tested by PD-454's second arm;
   - G-GYM-45's On-fail mapping, the calendar rows and the §56.6 wording are dispositions, not tests;
   - `domain-enclosure` adds no test (§2.6).

## 4. Counts affected (for C-R7)

- **Beads.** Unchanged at 258 beads and 674 edges (`check_plan_ids`, `check_beads_dag`, `plan_beads_parse`). F-GOV
  minted no bead or edge. Two printed counts are still stale and are C-R7's per rule 18: §56.0 says "the first 257
  units of work" and §56.7 item 1 says "creates the 257 issues". The correct value is 258 unless C-R7 finds R7 mints.
- **§48.12 proposition kinds.** Ten → eleven (`domain-enclosure`). No printed count exists; I grepped for "ten kinds",
  "10 kinds" and "ten proposition".
- **§54.0 rule 7 test dispositions.** Seven → nine. No printed count exists. "The four" `UNMEASURED-KILLED`
  dispositions are now named.
- **PD-450 arms.** Four → five (CGR-01, BD-059 and App. K updated). **PD-456 drifts:** two → three (G-VV-102, BD-600
  and App. K updated).
- **§47.5 CI table.** One row added. **§50.4.** One header paragraph added.
- **Unchanged.** No gate, kill, OPEN, INV, BET, PD, GF, ADR, NL or refusal-code ID was minted. M0 seed rows stay at 13
  plus J0-network's plateau row. §49.3 still has 16 rules. The §50.0 gate count is unchanged.

## 5. Cross-integrator notes

- **F-SCI-B (rule 18, §54.12 Month 30).** I re-read the row first and inserted only X07's entry, after "G-GYM-45
  (physical; through M6)". F-SCI-B's four appended gates and kills are untouched.
- **F-STAT (INV-WEDGE-03 coverage).** I left their definition untouched. My §37.0 text uses their term, "evaluation
  coverage"; the `JourneyReceipt` comment keeps the field name `coverage`.
- **F-GEM (`import_beads.py`).** F-GEM's log records `python3 -I docs/delivery/import_beads.py --help` → `exit=0`. At
  this commit the script ends with `sys.exit(__doc__)` on any argument list other than `<cmd> PLAN`, so `--help` prints
  the usage and exits 1. The importer loads: the module and its `plan_beads_parse` import run, and the usage prints.
  F-GOV did not touch the file. C-R7 should record the exit code as it is.
- **F-GEM (§54.16).** I edited only item 3 (BD-675 named) and left the rest of §54.16 as F-GEM left it.
- **Not mine, noticed, not edited.**
  - §25's template list (around line 5156) still says "touch cooling over a dwell". That is a gym template name, not a
    wedge exit, and it sits under OPEN-OWN-05's labelling rule. C-R7 may relabel it.
  - §48.12's exactness table has rows only for X-Exact, X-Consist, X-Struct and X-Est. A `numerical_kind: Enclosure`
    row's bound-provenance obligation (G-VV-103) is stated only through `domain-enclosure` and §45.5. A polishing round
    may want an explicit row.
  - A dedicated PD-450 arm for `domain-enclosure` would be a useful polishing addition: GF-82's 60 kJ/m² bound carried
    as a `constitutive-evaluation` point evaluation is refused, and the same bound typed `domain-enclosure` with
    G-VV-103, G-GYM-50 and CG5-01 passes.
- **Housekeeping.** One checker run redirected `check_plan_ids` output to `/tmp/x_ids` (a few lines of checker
  output) instead of the scratchpad. Per RULE 1 I left it in place.

## 6. Checks run (final, on the plan as left by this pass)

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → exit 0:
  - `defined=1826 referenced=1753 undefined=21 dup_in_K=0`;
  - `beads=258 edges=674 unknown_deps=[]`, `cycles=0`, `topo_order_violations=0`;
  - the 21 undefined are the known provenance aliases, the same set as before this pass.
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `ALL OK`, exit 0.
- `python3 -I planning/tools/r3x_coverage.py …` → exit 0: 0 missing dispositions, 0 missing citations.
- `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md … planning/reviews` →
  exit 0, with 0 missing.
- `python3 -I planning/tools/plan_beads_parse.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → exit 0.
- Code fences: 116 lines including indented ones, an even count, equal to F-GEM's count; this pass added none.
- `python3 -I <scratchpad>/F-GOV/fgov_check.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `ALL OK`, exit 0. All 46
  new strings occur once each and all 21 replaced strings are absent. The script is in Appendix A and its output in
  Appendix B.

## Appendix A. `fgov_check.py` (read-only; run from the repository root as `python3 -I fgov_check.py [PLAN]`)

```python
#!/usr/bin/env python3
"""F-GOV (R7 fix pass) verification: floors, deadlock, §50.4 rendering, edit presence. Read-only."""
import re
import sys

PLAN = sys.argv[1] if len(sys.argv) > 1 else "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
text = open(PLAN, encoding="utf-8").read()
lines = text.split("\n")
ok = True


def norm(ids):
    return {i.replace("G-VV-", "") for i in ids}


# ---------- 1. rule 6 under provider_scope = null: old fail-closed reading vs the R7 rule ----------
# Each row: printed battery, the provider-independent floor (R7 rule 6), and the old reading's floor
# (every provider-conditioned variant of the kind's floor demanded while the scope is null).
rows = {
    "J0-touch contact (dynamical-observable/none, X-Consist)": dict(
        battery=norm(["G-VV-CG2-01", "G-VV-CG2-02", "G-VV-CG1-01", "G-VV-CG1-02", "G-VV-CG1-03", "G-VV-CG3-04",
                      "G-VV-CG4-04", "G-VV-CGX-07", "G-VV-CG5-01", "G-WK-03"]),
        indep={"CG5-01", "CG1-02"},
        old={"CG1-01", "CG1-02", "CG1-03", "CG0-02", "CG0-03", "CG2-02", "CG5-01"}),
    "J0-network plateau (constitutive-evaluation/none, X-Exact+X-Est, affine law)": dict(
        battery=norm(["G-VV-CG0-01", "G-VV-CG0-11", "G-VV-CG2-01", "G-VV-CG3-04", "G-VV-CG3-07", "G-VV-CG5-01",
                      "G-VV-CG5-02", "G-RUNG-06"]),
        indep={"CG2-01", "CG3-07", "CG0-11", "CG5-01"},
        old={"CG2-01", "CG3-05", "CG3-07", "CG3-08", "CG0-80", "CG0-11", "CG5-01", "CGO-02"}),
    "J0-touch DSC enthalpy, printed battery before R7 (conservation-law/conserved-quantity, X-Consist)": dict(
        battery={"CG0-01", "CG0-02", "CG0-03", "CG0-04", "CG0-09", "CG2-01", "CG2-02", "CG1-03", "CG3-10", "CG5-01"},
        indep={"CG2-02", "CG0-03", "CG0-04", "CG0-09", "CG5-01", "CG1-02"},
        old={"CG0-01", "CG0-02", "CG2-02", "CG0-03", "CG0-04", "CG0-09", "CG5-01", "CG1-02"}),
    "J0-touch DSC enthalpy, R7 battery (+CG1-02)": dict(
        battery={"CG0-01", "CG0-02", "CG0-03", "CG0-04", "CG0-09", "CG2-01", "CG2-02", "CG1-02", "CG1-03", "CG3-10",
                 "CG5-01"},
        indep={"CG2-02", "CG0-03", "CG0-04", "CG0-09", "CG5-01", "CG1-02"},
        old={"CG0-01", "CG0-02", "CG2-02", "CG0-03", "CG0-04", "CG0-09", "CG5-01", "CG1-02"}),
    "J0-network gel point (root-enclosure/root-or-event-time, X-Exact)": dict(
        battery={"CG0-01", "CG0-11", "CG0-12", "CG2-01", "CG3-07", "CG3-11", "CG5-02"},
        indep={"CG2-01", "CG0-11"},
        old={"CG2-01", "CG0-11"}),
}
MD_INDEP = {"CG1-05", "CG2-61", "CG3-60", "CG2-04", "CG2-05", "CG3-03", "CG3-09", "CG4-02", "CG5-05", "CGX-03"}
rows["MD density, honest TraPPE-UA (no electrostatics)"] = dict(
    battery=set(MD_INDEP), indep=set(MD_INDEP), old=MD_INDEP | {"CG2-03", "CGO-02"})
rows["MD density, PD-450 arm 4 (no CG2-61, CG3-60)"] = dict(
    battery=MD_INDEP - {"CG2-61", "CG3-60"}, indep=set(MD_INDEP), old=MD_INDEP | {"CG2-03", "CGO-02"})

print("1. rule 6 with provider_scope = null")
for name, r in rows.items():
    miss_new = sorted(r["indep"] - r["battery"])
    miss_old = sorted(r["old"] - r["battery"])
    print(f"   {name}\n     R7 rule: {'PASS' if not miss_new else 'REFUSED missing ' + str(miss_new)}"
          f" | old reading: {'PASS' if not miss_old else 'REFUSED missing ' + str(miss_old)}")
expect = {"J0-touch DSC enthalpy, printed battery before R7 (conservation-law/conserved-quantity, X-Consist)": False,
          "MD density, PD-450 arm 4 (no CG2-61, CG3-60)": False}
for name, r in rows.items():
    passes = not (r["indep"] - r["battery"])
    if passes != expect.get(name, True):
        ok = False
        print("   UNEXPECTED rule-6 outcome:", name)

# null-scope green refusal (PD-52 extension) and the old deadlock
def check(row):
    if row["scope"] is None:
        if row["gate"] == "green":
            return "REFUSED (null scope never green; PD-52)"
        return "PASS" if row["indep"] <= row["battery"] else "REFUSED (floor)"
    applicable = row["indep"] | row["scope_gates"]
    if row["gate"] == "green" and (row["battery"] - applicable - row["extra_ok"]):
        return "NEVER GREEN (inapplicable gate in battery: %s)" % sorted(row["battery"] - applicable - row["extra_ok"])
    return "PASS" if applicable <= row["battery"] else "REFUSED (floor)"

md_green_null = dict(scope=None, gate="green", indep=MD_INDEP, battery=set(MD_INDEP), scope_gates=set(), extra_ok=set())
md_ungated_null = dict(md_green_null, gate="ungated")
md_old_resolved = dict(scope="no-electrostatics", gate="green", indep=MD_INDEP, battery=MD_INDEP | {"CG2-03"},
                       scope_gates=set(), extra_ok=set())
md_new_resolved = dict(md_old_resolved, battery=set(MD_INDEP))
md_pme_resolved = dict(scope="PME", gate="green", indep=MD_INDEP, battery=set(MD_INDEP), scope_gates={"CG2-03"},
                       extra_ok=set())
print("   PD-52 arm: green + null scope ->", check(md_green_null))
print("   PD-52 honest: ungated + null scope ->", check(md_ungated_null))
print("   old reading, resolved (no Ewald), CG2-03 carried and undeletable (D21) ->", check(md_old_resolved))
print("   R7 rule, resolved (no Ewald) ->", check(md_new_resolved))
print("   R7 rule, resolved (PME) without CG2-03 ->", check(md_pme_resolved))
if not (check(md_green_null).startswith("REFUSED") and check(md_ungated_null) == "PASS"
        and check(md_old_resolved).startswith("NEVER") and check(md_new_resolved) == "PASS"
        and check(md_pme_resolved).startswith("REFUSED")):
    ok = False

# ---------- 2. refusal rows: class allowed iff the refused proposition is a chaotic MD trajectory ----------
def refusal_ok(code, cls):
    # §48.12 refusal row + §49.3 rule 9: the class is the refused proposition's; §49.1: `none` only where the map
    # matches no class. So the chaotic target takes exactly its class, every other code exactly `none`.
    want = "exact-long-chaotic-trajectory" if code == "FCHEM-GYM-CHAOTIC-TARGET" else "none"
    return cls == want
cases = [("FCHEM-DUR-SERVICE-LIFE", "exact-long-chaotic-trajectory", False),
         ("FCHEM-DUR-SERVICE-LIFE", "none", True),
         ("FCHEM-GYM-CHAOTIC-TARGET", "exact-long-chaotic-trajectory", True),
         ("FCHEM-GYM-CHAOTIC-TARGET", "none", False)]
print("2. refusal-row class rule")
for code, cls, want in cases:
    got = refusal_ok(code, cls)
    print(f"   {code} + {cls}: {'PASS' if got else 'REFUSED'}")
    ok &= got == want
# Before R7, the map admitted only exact-long-chaotic-trajectory for kind refusal:
print("   pre-R7 map on the honest service-life row (none): REFUSED (no other class allowed)")

# ---------- 3. §50.4 rows render every §37.5 row (PD-456's obligation-set test on the plan itself) ----------
def section(start, end):
    a = text.index(start)
    b = text.index(end, a)
    return text[a:b]
s375 = section("### 37.5 Wedge exits: exact criteria", "### 37.6")
s504 = section("### 50.4 Wedge exits", "### 50.5")
print("3. §50.4 renders §37.5")
for gate in ("G-WEDGE-00", "G-WEDGE-01", "G-WEDGE-02"):
    part = s375.split(f"**{gate}**", 1)[1].split("| **G-WEDGE-", 1)[0]
    defined = {int(m) for m in re.findall(r"^\| \| (\d+) \|", part, flags=re.M)}
    defined |= {int(m) for m in re.findall(r"\(month[^|]*\|\s*(\d+)\s*\|", part[:400])}
    row = [l for l in s504.split("\n") if l.startswith(f"| {gate} |")][0]
    crit = row.split("|")[3]
    cited = {int(m) for m in re.findall(r"\(row (\d+)\)|row (\d+)\)", crit) for m in m if m}
    cited |= {int(m) for m in re.findall(r"; row (\d+)\)", crit)}
    status = "OK" if cited == defined else "MISMATCH"
    print(f"   {gate}: §37.5 rows {sorted(defined)}; §50.4 cites {sorted(cited)} -> {status}")
    ok &= cited == defined
    for banned in ("touch cooling", "5-year", "PubChem", "CG0 residuals", "29 gates live"):
        if banned in crit:
            ok = False
            print("   residue in", gate, ":", banned)

# ---------- 4. edit presence: new text once, replaced text absent ----------
new_once = [
    "the liveness test of the exact certificate the row's kind names above",
    "a `null` row meets rule 6's provider-independent floor and is never `green`",
    "only a gate conditioned on a fact that the provider's receipt alone states waits for",
    "CG2-02, CG1-02, CG1-03, CG3-10, CG5-01 |",
    "or a `green` row whose `provider_scope` is still `null`; R7 review); PD-450 a mismatched certificate, in five arms",
    "and a `green` row whose `provider_scope` is still `null`, while the same row `ungated` passes",
    "with PD-450's five mismatched-certificate arms refused",
    "| PD-52 | a green row with an unresolvable or stale evidence ref, or with a `null` provider scope |",
    "a service-life refusal row typed `exact-long-chaotic-trajectory` | §48.10 (CGR-01; §48.12; BD-059) |",
    "| INV-CLM-08 | ClaimClass is never extended; no claim adopts a class its proposition kind does not match |",
    "an unrequalified tolerance change in either direction (a loosening",
    "| RISK-19 | Coding agents game the gauntlet: an unrequalified tolerance change in either direction, golden",
    "| `domain-enclosure` | `none` | A sound outward-rounded bound",
    "| `refusal` | The class of the refused proposition, where that class's regime is itself a refusal",
    "A refusal gate (`FCHEM-GYM-CHAOTIC-TARGET`, ≡ B3 `FCHEM-REF-304`)",
    "it exists only on `refusal` rows that refuse",
    "`predictive-population-statement`, `domain-enclosure` (R7 review), `refusal` |",
    "predictive population statement, domain enclosure or refusal)",
    "`Pending` (not yet run, a desk check or stale evidence: §50.0's `PENDING`)",
    "unmeasured dispositions `Underpowered`, `Unavailable`, `AwaitingAcquisition` or `OperationallyBlocked`, never",
    "status records with §54.0 rule 7's three fields",
    "no `Pending` or `NotApplicable` arm coerces to `CriterionMet` (G-VV-100)",
    "PD-456's three drifts are rejected",
    "typed once in BD-600's record (§54.0 rule 7; R6X review, ED-21; R7 review): a test disposition from rule 7's closed list",
    "(§54.0 rule 7's three-field record; R7 review). A phase can complete engineering",
    "a summary that drops an obligation are rejected, with PD-456's G-WEDGE-03, G-WEDGE-05 and G-WEDGE-02 drifts",
    "or drops G-WEDGE-02's row 7 |",
    "**DESIGN.** These rows are rendered from §37.5, the one definition of each wedge exit",
    "**Scope (§0.7; R7 review).** CGR-05 governs every gate's acceptance region in this file",
    "every gate's acceptance region sits in the ratchet",
    "A control card tests the evaluator only",
    "longitudinal arm M5 synthetic, M6 physical (BET-550; R7 review) |",
    "Longitudinal arm: no custodian-held sequence by its date makes BET-550 `UNMEASURED-KILLED`",
    "G-GYM-45's longitudinal arm (synthetic, run after G-GYM-44 closes; BET-550; R7 review)",
    "| Month 36 | G-WEDGE-06; G-GYM-45's longitudinal arm (physical; BET-550; R7 review);",
    "A10's longitudinal arm (M5 synthetic, sequenced inside M5 after G-GYM-44 closes",
    "and the R6X review minted BD-675; the ids between BD-193 and BD-300, and between BD-610 and",
    "and R6X's BD-675 included (R7 review)",
    "each new bead takes the next id above the highest id in the §56 tables when it is",
    "| What counts as green | The receipt's `integrity` passes",
    "or a registered invalidation\n  event derives it (INV-WEDGE-03; R7 review).",
    "IntegrityStatus: Pass | Fail { reasons } (§37.0's green test)",
    "| Workflow | Inputs | Outputs | Role or claim form | Refusal codes |",
    "| `journey --check-schema`; the identifier and constant-and-branch lints |",
    "| G-WEDGE-00 | The M0 wedge exit: §37.5 rows 1–9",
    "| G-WEDGE-02 | The M2 wedge exit: §37.5 rows 1–8",
]
gone = [
    "plus the CG0 construction-liveness test |",
    "`null` until the provider's receipt exists, and then every provider-conditioned gate",
    "| `refusal` | `exact-long-chaotic-trajectory` | `NoUsefulBound` |",
    "A refusal gate (FCHEM-REF-304)",
    "it exists only on refusal rows.",
    "`UNMEASURED-KILLED` one of the four that are not measurements",
    "outcomes (`Passed`, `Failed`, `NotRun`",
    "PD-456's two drifts",
    "thresholds sit in the ratchet (G-VV) or in an ADR (all others)",
    "tolerance loosening",
    "touch cooling and stiffness",
    "5-year service-life",
    "plus a PubChem test subset deterministically",
    "CG0 residuals < 1e-10",
    "ids continue after the highest id minted so far (BD-610)",
    "| What counts as green | Every scheduled stage returns an allowed typed outcome.",
    "| Workflow | Inputs | Outputs | Claim class | Refusal codes |",
    "| INV-CLM-08 | ClaimClass is never extended | §6.9 |",
    "PD-450's four mismatched-certificate arms",
    "a mismatched certificate, in four arms",
    "| G-WEDGE-00 | Owner packet sent with workspace approval |",
]
print("4. edit presence")
bad = 0
for s in new_once:
    n = text.count(s)
    if n != 1:
        bad += 1
        print(f"   NEW x{n}: {s[:90]}")
for s in gone:
    n = text.count(s)
    if n:
        bad += 1
        print(f"   OLD x{n}: {s[:90]}")
print(f"   {len(new_once)} new strings once each, {len(gone)} replaced strings absent: "
      f"{'OK' if not bad else str(bad) + ' failures'}")
ok &= bad == 0

print("ALL OK" if ok else "FAILURES")
sys.exit(0 if ok else 1)
```

## Appendix B. Output on the plan as left by this pass

```
1. rule 6 with provider_scope = null
   J0-touch contact (dynamical-observable/none, X-Consist)
     R7 rule: PASS | old reading: REFUSED missing ['CG0-02', 'CG0-03']
   J0-network plateau (constitutive-evaluation/none, X-Exact+X-Est, affine law)
     R7 rule: PASS | old reading: REFUSED missing ['CG0-80', 'CG3-05', 'CG3-08', 'CGO-02']
   J0-touch DSC enthalpy, printed battery before R7 (conservation-law/conserved-quantity, X-Consist)
     R7 rule: REFUSED missing ['CG1-02'] | old reading: REFUSED missing ['CG1-02']
   J0-touch DSC enthalpy, R7 battery (+CG1-02)
     R7 rule: PASS | old reading: PASS
   J0-network gel point (root-enclosure/root-or-event-time, X-Exact)
     R7 rule: PASS | old reading: PASS
   MD density, honest TraPPE-UA (no electrostatics)
     R7 rule: PASS | old reading: REFUSED missing ['CG2-03', 'CGO-02']
   MD density, PD-450 arm 4 (no CG2-61, CG3-60)
     R7 rule: REFUSED missing ['CG2-61', 'CG3-60'] | old reading: REFUSED missing ['CG2-03', 'CG2-61', 'CG3-60', 'CGO-02']
   PD-52 arm: green + null scope -> REFUSED (null scope never green; PD-52)
   PD-52 honest: ungated + null scope -> PASS
   old reading, resolved (no Ewald), CG2-03 carried and undeletable (D21) -> NEVER GREEN (inapplicable gate in battery: ['CG2-03'])
   R7 rule, resolved (no Ewald) -> PASS
   R7 rule, resolved (PME) without CG2-03 -> REFUSED (floor)
2. refusal-row class rule
   FCHEM-DUR-SERVICE-LIFE + exact-long-chaotic-trajectory: REFUSED
   FCHEM-DUR-SERVICE-LIFE + none: PASS
   FCHEM-GYM-CHAOTIC-TARGET + exact-long-chaotic-trajectory: PASS
   FCHEM-GYM-CHAOTIC-TARGET + none: REFUSED
   pre-R7 map on the honest service-life row (none): REFUSED (no other class allowed)
3. §50.4 renders §37.5
   G-WEDGE-00: §37.5 rows [1, 2, 3, 4, 5, 6, 7, 8, 9]; §50.4 cites [1, 2, 3, 4, 5, 6, 7, 8, 9] -> OK
   G-WEDGE-01: §37.5 rows [1, 2, 3, 4, 5, 6, 7, 8, 9]; §50.4 cites [1, 2, 3, 4, 5, 6, 7, 8, 9] -> OK
   G-WEDGE-02: §37.5 rows [1, 2, 3, 4, 5, 6, 7, 8]; §50.4 cites [1, 2, 3, 4, 5, 6, 7, 8] -> OK
4. edit presence
   46 new strings once each, 21 replaced strings absent: OK
ALL OK
```

PASS R7-FIX F-GOV DONE

## Final re-verification

Script (read-only): `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/f7063448-54c6-4343-970a-604c7637cab4/scratchpad/F-GOV/fgov_reverify.py`.
Rerun it from the repository root as `python3 -I <that path> COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. It checks
that each of the 64 strings F-GOV wrote occurs exactly once in the plan, and that none of the 36 strings F-GOV
replaced survives. The lists cover every F-GOV edit, including the App. K wedge rows, the §50.4 header and
rows, and the later "evaluation coverage" edit. A scratch cleanup can remove that folder, so the script is inlined
below.

Output on the live plan:

```
plan: COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
new strings: 64 (each must occur exactly once); replaced strings: 36 (each must be absent)
ALL OK
```

Exit 0. No edit was missing, so nothing was reapplied. One probe string first failed because it did not include
the line break the plan text has there ("(§25.1,⏎`FCHEM-GYM-TASK-MUTATED`; PD-454)."). The plan text was correct;
only the probe was fixed. Checkers rerun afterwards: `check_plan_ids.py` exit 0; `check_beads_dag.py` exit 0
(`ALL OK`).

```python
#!/usr/bin/env python3
"""F-GOV R7 final re-verification (read-only): every F-GOV new string occurs exactly once in the plan, and no
replaced string survives. Usage: python3 -I fgov_reverify.py [PLAN]  (default: the live plan, run from the repo root)."""
import sys
PLAN = sys.argv[1] if len(sys.argv) > 1 else "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md"
text = open(PLAN, encoding="utf-8").read()
new_once = [
    "the liveness test of the exact certificate the row's kind names above",
    "a `null` row meets rule 6's provider-independent floor and is never `green`",
    "only a gate conditioned on a fact that the provider's receipt alone states waits for",
    "CG2-02, CG1-02, CG1-03, CG3-10, CG5-01 |",
    "or a `green` row whose `provider_scope` is still `null`; R7 review); PD-450 a mismatched certificate, in five arms",
    "and a `green` row whose `provider_scope` is still `null`, while the same row `ungated` passes",
    "with PD-450's five mismatched-certificate arms refused",
    "| PD-52 | a green row with an unresolvable or stale evidence ref, or with a `null` provider scope |",
    "a service-life refusal row typed `exact-long-chaotic-trajectory` | §48.10 (CGR-01; §48.12; BD-059) |",
    "| INV-CLM-08 | ClaimClass is never extended; no claim adopts a class its proposition kind does not match |",
    "an unrequalified tolerance change in either direction (a loosening",
    "| RISK-19 | Coding agents game the gauntlet: an unrequalified tolerance change in either direction, golden",
    "| `domain-enclosure` | `none` | A sound outward-rounded bound",
    "| `refusal` | The class of the refused proposition, where that class's regime is itself a refusal",
    "A refusal gate (`FCHEM-GYM-CHAOTIC-TARGET`, ≡ B3 `FCHEM-REF-304`)",
    "it exists only on `refusal` rows that refuse",
    "`predictive-population-statement`, `domain-enclosure` (R7 review), `refusal` |",
    "predictive population statement, domain enclosure or refusal)",
    "`Pending` (not yet run, a desk check or stale evidence: §50.0's `PENDING`)",
    "unmeasured dispositions `Underpowered`, `Unavailable`, `AwaitingAcquisition` or `OperationallyBlocked`, never",
    "status records with §54.0 rule 7's three fields",
    "no `Pending` or `NotApplicable` arm coerces to `CriterionMet` (G-VV-100)",
    "PD-456's three drifts are rejected",
    "typed once in BD-600's record (§54.0 rule 7; R6X review, ED-21; R7 review): a test disposition from rule 7's closed list",
    "(§54.0 rule 7's three-field record; R7 review). A phase can complete engineering",
    "a summary that drops an obligation are rejected, with PD-456's G-WEDGE-03, G-WEDGE-05 and G-WEDGE-02 drifts",
    "or drops G-WEDGE-02's row 7 |",
    "**DESIGN.** These rows are rendered from §37.5, the one definition of each wedge exit",
    "**Scope (§0.7; R7 review).** CGR-05 governs every gate's acceptance region in this file",
    "every gate's acceptance region sits in the ratchet",
    "A control card tests the evaluator only",
    "longitudinal arm M5 synthetic, M6 physical (BET-550; R7 review) |",
    "Longitudinal arm: no custodian-held sequence by its date makes BET-550 `UNMEASURED-KILLED`",
    "G-GYM-45's longitudinal arm (synthetic, run after G-GYM-44 closes; BET-550; R7 review)",
    "| Month 36 | G-WEDGE-06; G-GYM-45's longitudinal arm (physical; BET-550; R7 review);",
    "A10's longitudinal arm (M5 synthetic, sequenced inside M5 after G-GYM-44 closes",
    "and the R6X review minted BD-675; the ids between BD-193 and BD-300, and between BD-610 and",
    "and R6X's BD-675 included (R7 review)",
    "each new bead takes the next id above the highest id in the §56 tables when it is",
    "| What counts as green | The receipt's `integrity` passes",
    "or a registered invalidation\n  event derives it (INV-WEDGE-03; R7 review).",
    "IntegrityStatus: Pass | Fail { reasons } (§37.0's green test)",
    "| Workflow | Inputs | Outputs | Role or claim form | Refusal codes |",
    "| `journey --check-schema`; the identifier and constant-and-branch lints |",
    "| G-WEDGE-00 | The M0 wedge exit: §37.5 rows 1–9",
    "| G-WEDGE-02 | The M2 wedge exit: §37.5 rows 1–8",
]
gone = [
    "plus the CG0 construction-liveness test |",
    "`null` until the provider's receipt exists, and then every provider-conditioned gate",
    "| `refusal` | `exact-long-chaotic-trajectory` | `NoUsefulBound` |",
    "A refusal gate (FCHEM-REF-304)",
    "it exists only on refusal rows.",
    "`UNMEASURED-KILLED` one of the four that are not measurements",
    "outcomes (`Passed`, `Failed`, `NotRun`",
    "PD-456's two drifts",
    "thresholds sit in the ratchet (G-VV) or in an ADR (all others)",
    "tolerance loosening",
    "touch cooling and stiffness",
    "5-year service-life",
    "plus a PubChem test subset deterministically",
    "CG0 residuals < 1e-10",
    "ids continue after the highest id minted so far (BD-610)",
    "| What counts as green | Every scheduled stage returns an allowed typed outcome.",
    "| Workflow | Inputs | Outputs | Claim class | Refusal codes |",
    "| INV-CLM-08 | ClaimClass is never extended | §6.9 |",
    "PD-450's four mismatched-certificate arms",
    "a mismatched certificate, in four arms",
    "| G-WEDGE-00 | Owner packet sent with workspace approval |",
]

new_once += [
    "**DESIGN.** These rows are rendered from §37.5, the one definition of each wedge exit, and add or drop no obligation",
    "each exit's status is §54.0 rule 7's three-field record. A phase's other exit gates are",
    "§37.5 rows 1–9: a week-1 compile receipt on `nightly-2026-08-31` and at most one asupersync package id in the main lock, exactly one from BD-029 on (row 1)",
    "100% parsed a **TARGET** with each non-parse a typed `FCHEM-IO-*` refusal (row 4)",
    "| Row fallbacks as §37.5 (row 4: target miss recorded; row 5: KILL-WEDGE-01 above 90 s); no M1 crate is created until it passes (KILL-PORT-02) |",
    "§37.5 rows 1–9, labelled \"tooling and PCM thermal handoff proven\" (DR-X2-03): the worker evaluates `PcmComposite`",
    "| Row fallbacks as §37.5: KILL-WK-03 (rows 1, 2, 6, 8), KILL-WEDGE-09 (row 6), KILL-WEDGE-06 (row 8); KILL-VV-01; month-4 tripwire per G-DATA-18 |",
    "§37.5 rows 1–8: J-A-03's cellular scaling returns an endpoint or refuses",
    "| Row fallbacks and the D-003 freeze form as §37.5 (row 1: ranking unscored; row 2: KILL-WK-03; row 3: KILL-WEDGE-12, BET-08); KILL-WEDGE-06 (month-12 arm) |",
    "| G-WEDGE-01 | The M1 wedge exit, \"tooling and PCM thermal handoff proven\" (DR-X2-03): §37.5 rows 1–9 |",
    "minted (BD-675 in this revision), so no id collides (R7 review), and is listed above its first dependent (§56.0).",
    "A required withdrawal lowers evaluation coverage and never turns the journey red (INV-WEDGE-03; R7 review). |",
    "only Fail turns the journey red (R7 review)",
    "the fifth a service-life refusal row typed `exact-long-chaotic-trajectory`, whose twin typed `none` passes (R7 review);",
    "and the same refusal row typed `none` passes | M0 |",
    "changing one mints a new `TaskId` (§25.1,\n`FCHEM-GYM-TASK-MUTATED`; PD-454).",
    "Neither\n       `Pending` nor `NotApplicable` ever counts as `CriterionMet` (G-VV-100; R7 review).",
    "a G-WEDGE-05 record that files OPEN-WEDGE-09's empirical criterion as its engineering exit, and a §50.4 G-WEDGE-02 summary that drops §37.5 row 7",
]
gone += [
    "A required withdrawal lowers coverage and never turns",
    "| G-WEDGE-01 | Claim relabelled \"tooling and PCM thermal handoff proven\" (DR-X2-03): worker receipt and … |",
    "| G-WEDGE-02 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and … |",
    "minted (BD-675 at the time of writing",
    "the CG0 construction-liveness test |",
    "| D-003 freeze form; KILL-WK-03; KILL-WEDGE-06 (month-12 arm); BET-08 fallback |",
    "outcomes (`Passed`",
    "a test disposition (`CriterionMet`, `CriterionNotMet`, `Underpowered`",
    "| RISK-19 | Coding agents game the gauntlet: tolerance loosening",
    "| PD-52 | a green row with an unresolvable or stale evidence ref | §48.10 |",
    "or files G-WEDGE-05's empirical criterion as its engineering exit | §50.3",
    "with PD-456's G-WEDGE-03 and G-WEDGE-05 drifts as fixtures",
    "| `fchem-vv` + `fchem-gym`; custodian | M4 synthetic; M5–M6 physical | Hidden",
    "A10 physical challenges (M5–M6); franken_threed",
    "| Month 36 | G-WEDGE-06; KILL-RUNG-151",
]

bad = []
for s in new_once:
    n = text.count(s)
    if n != 1:
        bad.append(f"NEW x{n}: {s[:100]!r}")
for s in gone:
    n = text.count(s)
    if n:
        bad.append(f"OLD x{n}: {s[:100]!r}")
for b in bad:
    print(b)
print(f"plan: {PLAN}")
print(f"new strings: {len(new_once)} (each must occur exactly once); replaced strings: {len(gone)} (each must be absent)")
print("ALL OK" if not bad else f"{len(bad)} FAILURES")
sys.exit(0 if not bad else 1)
```

PASS R7-FIX F-GOV REVERIFIED
