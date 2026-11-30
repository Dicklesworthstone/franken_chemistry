# D1 proposals · Phase C fixes, second pass · cc_v5

## Scope

Source: the eight findings of `D1_PROPOSALS_RECHECK_cc_v5.md`. Every `br` write ran with `RUST_LOG=error` and
`--lock-timeout 60000`, never `--force`. Descriptions went through `--description-file`, and acceptance lists through
the full-list `--acceptance-criteria` form with the other items kept in order. Each edit was checked against its old
text (exactly one occurrence) and re-read after the write. Prose is wrapped at 118 columns, with code spans kept whole.
Nothing was committed or deleted.

Lane gating, per the brief:
- **Lane 2** (`R6_cod_p3.txt`: BD-104, BD-108, BD-145, BD-149, BD-151, BD-300) was free. Edited.
- **Forward epics** (`R5_cc_p9.txt`): FW-34 is logged in `ROUND_5_cc_p9.md`. No edit was needed (Low 8).
- **Lane 1** (`R6_agy_p3.txt`: BD-055, BD-068): see the lane-1 section below.

## Lane 2 and forward epics: applied

### Medium 2 · BD-145.04 · Own Done-when and failing-run line follow the frozen J-A product envelope

#### BD-145.04 (`fc-bd-145-zjco.4`) · Medium 2

description, old:

```text
- A failing check prints the family, each card's ρ_max, the declared density range (or its absence), and the outcome
  got.
```

description, new:

```text
- A failing check prints the family, each card's ρ_max, the frozen J-A product-envelope digest and range (or their
  absence), the query's declared range (or its absence) separately, and the outcome got.
```

description, old:

```text
The domain check compares every card's `ρ_max` with the declared range. An uncovered query refuses, an all-below
family writes the refusal record, a covered family passes and a missing range refuses. All runs go through rch under
RULE 1.1.
```

description, new:

```text
The domain check compares every card's `ρ_max` with the frozen, digest-bound J-A product envelope. An individual query
outside the card's declared domain (`ρ* > ρ_max`) refuses; an all-below family writes the KILL-RUNG-06 refusal record
with the envelope digest; a covered family passes; a missing query range, or a missing or mismatched envelope,
refuses; a narrow query cannot alter the kill. All runs go through rch under RULE 1.1.
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Medium 2 (own Done-when and failing-run line follow the frozen J-A product envelope)`


Clause survival, Done-when (rewritten):
- "compares every card's `ρ_max` with the declared range": kept, now against "the frozen, digest-bound J-A product
  envelope", which is acceptance item 1's wording.
- "An uncovered query refuses": kept as "An individual query outside the card's declared domain (`ρ* > ρ_max`)
  refuses".
- "an all-below family writes the refusal record": kept, now with "the envelope digest".
- "a covered family passes": kept.
- "a missing range refuses": kept as "a missing query range … refuses". A missing or mismatched envelope is added.
- "All runs go through rch under RULE 1.1": kept.
- Added: "a narrow query cannot alter the kill".

Clause survival, failing-run line: the family, each card's ρ_max, the declared range (named as the query's) or its
absence, and the outcome are all kept. The envelope digest and range are added. The acceptance items were already
current and are unchanged (3 → 3).

### Low 5 (first half) · BD-104.04 · Own Done-when matches acceptance item 1

#### BD-104.04 (`fc-bd-104-sy7.4`) · Low 5

description, old:

```text
The G-GYM-10 M1 fixture fails an always-refuse model on its planted positive and passes an honest model, charges
shared-batch variants and a one-world grid as one cluster each, and refuses statistical promotion of a deterministic
sensitivity receipt; the property passes; tests pass through rch under RULE 1.1.
```

description, new:

```text
The G-GYM-10 M1 fixture fails an always-refuse model on its planted positive and passes an honest model, charges
shared-batch variants and a one-world grid as one cluster each, and refuses statistical promotion of a scoped
sensitivity receipt (a deterministic grid or a battery without a justified sampling law) with
`FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL`, the receipt kind, cause and registered sampling-design repair at the endpoint
and in JSON-lines; the property passes; tests pass through rch under RULE 1.1.
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 5 (own Done-when matches acceptance item 1)`


Clause survival:
- The always-refuse fail, honest pass, shared-batch and one-world cluster charging, property and rch clauses are
  kept word for word.
- "refuses statistical promotion of a deterministic sensitivity receipt" is kept and widened to the scoped receipt
  ("a deterministic grid or a battery without a justified sampling law"), as in step 4 and item 1.
- Added from item 1: the code, receipt kind, cause, sampling-design repair, endpoint and JSON-lines.

Acceptance items are unchanged (3 → 3).

### Low 6 · BD-149 container, BD-300.03, BD-300.12, BD-300 container · Old wording beside the fix

#### BD-149 (`fc-bd-149-jn56`) · Low 6

description, old:

```text
**Body items:** the arms table's rows go to BD-149.09 (G-ID-08, with SD-tag laundering from BD-149.05), BD-149.01
(G-SUB-05) and BD-149.10 (KILL-PORT-03); the failure-mode rows to BD-149.05 (SDF), BD-149.06 (CIF), BD-149.07 (XYZ),
BD-149.08 (OPTIMADE), BD-149.04 (M0 codes) and BD-149.10 (KILL-PORT-03); the two OPEN defaults to BD-149.02 and
BD-149.04 (D-009) and BD-149.10 (`FCHEM-IO-*-UNSUPPORTED`); the epistemic, clean-room and licence rules to BD-149.05,
BD-149.08 and BD-149.09; the determinism rows to BD-149.03; the budget to BD-149.03, BD-149.10 and BD-149.12; the
out-of-scope list (BD-036, BD-182, BD-038, BD-144, BD-558, G-ID-07, QCSchema, live network) is restated in BD-149.03.
```

description, new:

```text
**Body items:** the arms table's rows go to BD-149.09 (G-ID-08, with SD-tag laundering from BD-149.05), BD-149.01
(G-SUB-05) and BD-149.10 (KILL-PORT-03); the failure-mode rows to BD-149.05 (SDF), BD-149.06 (CIF), BD-149.07 (XYZ),
BD-149.08 (OPTIMADE), BD-149.04 (M0 codes) and BD-149.10 (KILL-PORT-03); the two OPEN defaults to BD-149.02 and
BD-149.04 (D-009) and BD-149.10 (`FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`, refusal no. 951); the epistemic, clean-room and
licence rules to BD-149.05, BD-149.08 and BD-149.09; the determinism rows to BD-149.03; the budget to BD-149.03,
BD-149.10 and BD-149.12; the out-of-scope list (BD-036, BD-182, BD-038, BD-144, BD-558, G-ID-07, QCSchema, live
network) is restated in BD-149.03.
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 6 (routing note names FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED)`


Clause survival: every routing in the paragraph is kept. Only the code name changed, and the paragraph was
rewrapped.

#### BD-300.03 (`fc-bd-300-1dys.3`) · Low 6

description, old:

```text
   - Under KILL-WK-03, each worker-evaluated link returns `Refused(FCHEM-WK-NOT-ADMITTED)` and is listed deferred.
   - Under no-runner, each worker-evaluated link is `Unavailable` and deferred.
```

description, new:

```text
   - Under KILL-WK-03, each worker-dependent link (step 3) returns `Refused(FCHEM-WK-NOT-ADMITTED)` and is listed
     deferred.
   - Under no-runner, each worker-dependent link (step 3) is `Unavailable` and deferred.
```

description, old:

```text
  - Under KILL-WK-03, each worker-evaluated link returns `Refused(FCHEM-WK-NOT-ADMITTED)` and is listed deferred.
  - Under no-runner, it is
```

description, new:

```text
  - Under KILL-WK-03, each worker-dependent link (step 3) returns `Refused(FCHEM-WK-NOT-ADMITTED)` and is listed
    deferred.
  - Under no-runner, it is
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 6 (branch forms name the step-3 worker-dependent class)`


Clause survival: each branch form is kept, with its outcome, deferral and listing. Under KILL-WK-03 that is
`Refused(FCHEM-WK-NOT-ADMITTED)` and listed deferred; under no-runner, `Unavailable` and deferred. The class changes
from "worker-evaluated" to "worker-dependent (step 3)", a superset that step 3 defines. The parent quotes on lines 7
and 10 and the failure row on line 73 quote the parent's wording, so they stay.

#### BD-300.12 (`fc-bd-300-1dys.12`) · Low 6

description, old:

```text
# BD-300.12 Record the branch form: deferred worker-evaluated links with owner, date and acquisition, never PASS

```

description, new:

```text
# BD-300.12 Record the branch form: deferred worker-dependent links with owner, date and acquisition, never PASS

```

title, old:

```text
BD-300.12 Record the branch form: deferred worker-evaluated links with owner, date and acquisition, never PASS
```

title, new:

```text
BD-300.12 Record the branch form: deferred worker-dependent links with owner, date and acquisition, never PASS
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 6 (title names worker-dependent links)`


#### BD-300 (`fc-bd-300-1dys`) · Low 6

description, old:

```text
| BD-300.12 | Record the branch form: deferred worker-evaluated links
```

description, new:

```text
| BD-300.12 | Record the branch form: deferred worker-dependent links
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 6 (children table follows BD-300.12's retitle)`


The BD-300 container's children table repeats BD-300.12's title, so its row follows the retitle. These are titles
only, and no clause changed.

### Low 7 · BD-149.10, BD-108.04, BD-151.05 · Rewrap to 118 columns

#### BD-149.10 (`fc-bd-149-jn56.10`) · Low 7

description, old:

```text
corner cases freezes non-flagship extensions behind `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED` (§29.6, §51.1). The
refusal names the CIF 2.0 or CTfile V3000 format and the unsupported feature and requests a supported representation
or a scoped extension authorization. Existing specific format codes apply only when their registered causes hold. Budget, verbatim: "LOC: 6–12k non-test lines TARGET (`registries/loc_budget.toml`,
ceiling 1.15×; §44.2 row 4) AND strictly `≤ 25 %` of L1 non-test LOC (`KILL-PORT-03`)."
```

description, new:

```text
corner cases freezes non-flagship extensions behind `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED` (§29.6, §51.1). The refusal
names the CIF 2.0 or CTfile V3000 format and the unsupported feature and requests a supported representation or a
scoped extension authorization. Existing specific format codes apply only when their registered causes hold. Budget,
verbatim: "LOC: 6–12k non-test lines TARGET (`registries/loc_budget.toml`, ceiling 1.15×; §44.2 row 4) AND strictly
`≤ 25 %` of L1 non-test LOC (`KILL-PORT-03`)."
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 7 (rewrapped to 118 columns, words unchanged)`


#### BD-108.04 (`fc-bd-108-lhk.4`) · Low 7

description, old:

```text
- For random sessions and verbs, a verb succeeds only with a valid exact binding for its required capability and an active expiry. Seeds
  logged.
```

description, new:

```text
- For random sessions and verbs, a verb succeeds only with a valid exact binding for its required capability and an
  active expiry. Seeds logged.
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 7 (rewrapped to 118 columns, words unchanged)`


#### BD-151.05 (`fc-bd-151-s309.5`) · Low 7

description, old:

```text
- At `ingest.observation`, a missing raw-payload hash refuses `FCHEM-CLM-NO-RAW`. Plant each of missing seal-bound
  `SpecimenRef`, missing `ProtocolId` and missing calibration reference separately; assert `FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE`,
  the exact field, the field-supply repair and zero persisted records, including the refusal code in the log.
```

description, new:

```text
- At `ingest.observation`, a missing raw-payload hash refuses `FCHEM-CLM-NO-RAW`. Plant each of missing seal-bound
  `SpecimenRef`, missing `ProtocolId` and missing calibration reference separately; assert
  `FCHEM-DATA-LAB-PROVENANCE-INCOMPLETE`, the exact field, the field-supply repair and zero persisted records,
  including the refusal code in the log.
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 7 (rewrapped to 118 columns, words unchanged)`


Clause survival: each old and new hunk has the same whitespace-split token sequence (checked in python3), and no
code span crosses a line.

### Low 8 · FW-34.07 · No edit: already applied by R5 cc_p9

FW-34 is logged in `ROUND_5_cc_p9.md` (line 101, "FW-34.07: cc_f5's #37 edit fixed step 1 and item 4 but step 2's
comparator [U] still ended "unset = miss"; now the missing-prerequisite rule"). Live FW-34.07 (`fc-fw-34-fgik.7`,
updated 2026-11-30T01:24:36Z) now has:
- step 2: "an unset one blocks scoring as in step 1 (`Pending` before the cut, `OperationallyBlocked` at it, never
  `CriterionNotMet`)";
- a unit test and the failure row "Effect, power or comparator unregistered | No outcome access or scoring;
  `Pending`, then `OperationallyBlocked`";
- acceptance item 5.

That is the stated fix, so nothing was written.

## Lane 1: applied

**Gating.** agy_p3 logged 42 lane-1 families and then stopped; BD-055 and BD-068 never appeared in
`ROUND_6_agy_p3.md`. Its quota ran out, and `ROUND_6_cc_p10.md` records the handover: "Gemini (agy_p3) polished 42 of
them before its quota ran out … cc_p10 does the other 64". cc_p10 orders "BD-055 and BD-068 last, after
`D1_PROPOSALS_FIX2_cc_v5.md` ends with its PASS line".

Each side was waiting on the other. No polisher touches these two families until this log's PASS line, which is
what the gating rule exists to ensure. So they were edited here, after confirming that `fc-bd-055-74o.1`,
`fc-bd-068-lyv.6` and `fc-bd-068-lyv` were unchanged since the pre-edit snapshot. Their updated_at values were
2026-11-30T00:32:24Z, 00:34:20Z and 2026-11-29T21:06:47Z.

### Medium 1 · Plan, BD-068 container, BD-068.06 · The gate-citation block gets a typed refusal

The scoped-code branch of the fix was taken. `FCHEM-CLM-PROXY-TRANSFER`'s predicate (only proxy gates) and its
KILL-WEDGE-14 link stay unchanged, so its other users (BD-100's G-GYM-15 audit, G-GYM-44 and PD-395) keep their
meaning. Number 959 is the next free number in the D1 block (950–999; `D1_PROPOSALS_BRIEF.md`). A grep before the
edit found no `959`, `FCHEM-REF-959` or `GATE-AS-EVIDENCE` in the plan or in `br`.

Plan, §29.6 count line, old:

```text
register 173: 253 canonical codes, with 6 named aliases and 32 numeric ones.
```

New:

```text
register 174: 254 canonical codes, with 6 named aliases and 32 numeric ones.
```

Plan, §29.6 CLM-use row, "Defined in" cell, old:

```text
| §6.7, §6.9, §7.6, §10.3, §10.5, §11.3, §11.4 | FCHEM-CLM-PERMISSION-EXCEEDED
```

New:

```text
| §6.7, §6.9, §7.6, §10.3, §10.5, §11.3, §11.4, §37.2 | FCHEM-CLM-PERMISSION-EXCEEDED
```

Plan, §29.6 CLM-use row, end of the codes cell, old:

```text
require its human resolution; INV-CLM-16, §11.4; beads D1, refusal no. 953) |
```

New:

```text
require its human resolution; INV-CLM-16, §11.4; beads D1, refusal no. 953) · -GATE-AS-EVIDENCE (a journey output citing a gate result as evidence for a formulation claim, even beside an eligible formulation-level measured pair; cite only the measured formulation evidence and keep the gate result in gate/provenance records; INV-WEDGE-05, §37.2; beads D1, refusal no. 959) |
```

Plan, Appendix K, old:

```text
| FCHEM-CLM-PROXY-TRANSFER | A formulation claim citing only proxy gates, or a family declared validated by another family's evidence or a pooled model (RISK-06; KILL-WEDGE-14; A09) | §29.6 (also §28A.1, §39.10, §54.14) |
```

New:

```text
| FCHEM-CLM-PROXY-TRANSFER | A formulation claim citing only proxy gates, or a family declared validated by another family's evidence or a pooled model (RISK-06; KILL-WEDGE-14; A09) | §29.6 (also §28A.1, §39.10, §54.14) |
| FCHEM-CLM-GATE-AS-EVIDENCE | Journey output cites a gate result as formulation evidence (D1 refusal no. 959) | §29.6 (also §37.2; BD-068) |
```

Plan, §56.3 BD-068 Done-when cell (the changed clause; the rest of the cell is byte-identical), old:

```text
fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim with one formulation-level measured pair passes; from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts (R2 review); a red journey blocks the merge.
```

New:

```text
fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim citing only one formulation-level measured pair passes (beads D1); from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts (R2 review); a red journey blocks the merge.
```

The count line, the CLM-use row and Appendix K are in step: the code appears once in each. The new code is not
added to §39.10, because INV-WEDGE-05 covers every journey, not only J-B. `check_plan_ids.py` reports defined 1877 →
1878.

#### BD-068 (`fc-bd-068-lyv`) · Medium 1

description, old:

```text
5. "a planted formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and
   fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim with one formulation-level measured pair passes":
   BD-068.06.
```

description, new:

```text
5. "a planted formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and
   fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim citing only one formulation-level measured pair passes
   (beads D1)": BD-068.06.
```

description, old:

```text
## Done when (plan text, verbatim)
`check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), and a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`) is frozen too, as is one whose only call is a no-op public operation that emits a span and feeds no journey quantity or recorded typed refusal (ADR-118, §44.4; R3X review, AR23); receipts carry both sets; the census fires KILL-PORT-02 on a planted early crate; a planted formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim with one formulation-level measured pair passes; from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts (R2 review); a red journey blocks the merge. Outcome ratchet (INV-WEDGE-03; R6X review, R02): `J0-touch`'s exact `w_pcm` stage evaluates `Verified` under K-VER (BD-067); a registered revocation of that K-VER receipt (a signed, versioned record naming the superseded ingredient card) makes the stage refuse `FCHEM-CLM-NO-ADMISSION` naming the event and the latent-budget stage, whose load-bearing input it was, refuse with it, as the event's dependency closure derives; integrity passes and coverage falls by exactly those two stages; planted (PD-453): a runner that still emits the former `Verified` grant after the event fails integrity, a runner that refuses with the context digest unchanged fails as a regression, and a free-text "evidence changed" label offered as the event leaves the ratchet in force and the journey red
```

description, new:

```text
## Done when (plan text, verbatim)
`check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), and a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`) is frozen too, as is one whose only call is a no-op public operation that emits a span and feeds no journey quantity or recorded typed refusal (ADR-118, §44.4; R3X review, AR23); receipts carry both sets; the census fires KILL-PORT-02 on a planted early crate; a planted formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim citing only one formulation-level measured pair passes (beads D1); from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts (R2 review); a red journey blocks the merge. Outcome ratchet (INV-WEDGE-03; R6X review, R02): `J0-touch`'s exact `w_pcm` stage evaluates `Verified` under K-VER (BD-067); a registered revocation of that K-VER receipt (a signed, versioned record naming the superseded ingredient card) makes the stage refuse `FCHEM-CLM-NO-ADMISSION` naming the event and the latent-budget stage, whose load-bearing input it was, refuse with it, as the event's dependency closure derives; integrity passes and coverage falls by exactly those two stages; planted (PD-453): a runner that still emits the former `Verified` grant after the event fails integrity, a runner that refuses with the context digest unchanged fails as a regression, and a free-text "evidence changed" label offered as the event leaves the ratchet in force and the journey red
```

acceptance_criteria, old:

```text
- [ ] `check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), and a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`) is frozen too, as is one whose only call is a no-op public operation that emits a span and feeds no journey quantity or recorded typed refusal (ADR-118, §44.4; R3X review, AR23); receipts carry both sets; the census fires KILL-PORT-02 on a planted early crate; a planted formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim with one formulation-level measured pair passes; from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts (R2 review); a red journey blocks the merge. Outcome ratchet (INV-WEDGE-03; R6X review, R02): `J0-touch`'s exact `w_pcm` stage evaluates `Verified` under K-VER (BD-067); a registered revocation of that K-VER receipt (a signed, versioned record naming the superseded ingredient card) makes the stage refuse `FCHEM-CLM-NO-ADMISSION` naming the event and the latent-budget stage, whose load-bearing input it was, refuse with it, as the event's dependency closure derives; integrity passes and coverage falls by exactly those two stages; planted (PD-453): a runner that still emits the former `Verified` grant after the event fails integrity, a runner that refuses with the context digest unchanged fails as a regression, and a free-text "evidence changed" label offered as the event leaves the ratchet in force and the journey red
```

acceptance_criteria, new:

```text
- [ ] `check-journey-coverage` freezes a planted crate absent 14 days (G-SUB-06; KILL-WEDGE-10), and a planted crate that is linked but never called (present in `crates_linked`, absent from `crates_exercised`) is frozen too, as is one whose only call is a no-op public operation that emits a span and feeds no journey quantity or recorded typed refusal (ADR-118, §44.4; R3X review, AR23); receipts carry both sets; the census fires KILL-PORT-02 on a planted early crate; a planted formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and fires KILL-WEDGE-14 (INV-WEDGE-05), while the same claim citing only one formulation-level measured pair passes (beads D1); from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts (R2 review); a red journey blocks the merge. Outcome ratchet (INV-WEDGE-03; R6X review, R02): `J0-touch`'s exact `w_pcm` stage evaluates `Verified` under K-VER (BD-067); a registered revocation of that K-VER receipt (a signed, versioned record naming the superseded ingredient card) makes the stage refuse `FCHEM-CLM-NO-ADMISSION` naming the event and the latent-budget stage, whose load-bearing input it was, refuse with it, as the event's dependency closure derives; integrity passes and coverage falls by exactly those two stages; planted (PD-453): a runner that still emits the former `Verified` grant after the event fails integrity, a runner that refuses with the context digest unchanged fails as a regression, and a free-text "evidence changed" label offered as the event leaves the ratchet in force and the journey red
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Medium 1 (§56 BD-068 honest arm: the claim citing only one formulation-level measured pair passes; Done-when and acceptance item 1 verbatim)`


Verbatim check (python3): the BD-068 container's `## Done when (plan text, verbatim)` section equals the plan's
§56.3 BD-068 Done-when cell, and acceptance item 1 equals `- [ ] ` plus that cell. Both checks are True.

Clause survival, Done-when and acceptance item 1 (rewritten): one clause was reworded. "the same claim with one
formulation-level measured pair passes" became "the same claim citing only one formulation-level measured pair
passes (beads D1)". This is the reading INV-WEDGE-05 requires, and BD-068.06 already tested it. Every other clause
is byte-identical: the freeze, linked-never-called, no-op-span, both sets, KILL-PORT-02, the proxy-only refusal with
KILL-WEDGE-14, the G-GYM-15 hand-off, the red-journey block and the whole outcome ratchet with PD-453. Decomposition
item 5 quotes the same clause and follows it. The acceptance items stay at 3 → 3, with items 2 and 3 unchanged.

#### BD-068.06 (`fc-bd-068-lyv.6`) · Medium 1, Low 3, Low 5

description, old:

```text
Parent: **BD-068** Journeys on every merge; the 14-day freeze; the crate census (WP-31, M0). Delivers "a planted
formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and fires
KILL-WEDGE-14 (INV-WEDGE-05), while the same claim with one formulation-level measured pair passes", the hand-off of
"from M1 the G-GYM-15 passport audit (BD-100) runs the same pair", the proxy guard, the in-scope proxy item with its
[U], the proxy design, the NL-07 rule, the out-of-scope G-GYM-15 item, the KILL-WEDGE-14 row and failure row, and
parent acceptance item 5.
```

description, new:

```text
Parent: **BD-068** Journeys on every merge; the 14-day freeze; the crate census (WP-31, M0). Delivers "a planted
formulation-level claim whose evidence cites only proxy gates returns `FCHEM-CLM-PROXY-TRANSFER` and fires
KILL-WEDGE-14 (INV-WEDGE-05), while the same claim citing only one formulation-level measured pair passes (beads D1)",
the hand-off of "from M1 the G-GYM-15 passport audit (BD-100) runs the same pair", the proxy guard, the in-scope proxy
item with its [U], the proxy design, the NL-07 rule, the out-of-scope G-GYM-15 item, the KILL-WEDGE-14 row and failure
row, and parent acceptance item 5.
```

description, old:

```text
2. In `fchem-claim`, on every journey enforce INV-WEDGE-05 before publishing a formulation claim. The proxy-only
   claim refuses `FCHEM-CLM-PROXY-TRANSFER`. Block an attempted output that still cites a gate as formulation
   evidence even when an eligible measured pair exists. The honest control cites only the independently eligible
   formulation-level measured pair.
```

description, new:

```text
2. In `fchem-claim`, on every journey enforce INV-WEDGE-05 before publishing a formulation claim. The proxy-only claim
   refuses `FCHEM-CLM-PROXY-TRANSFER`. An attempted output that still cites a gate as formulation evidence, even when
   an eligible measured pair exists, refuses `FCHEM-CLM-GATE-AS-EVIDENCE` (§29.6), naming the gate citation, and fires
   no KILL-WEDGE-14 event. The honest control cites only the independently eligible formulation-level measured pair.
```

description, old:

```text
3. On refusal, fire KILL-WEDGE-14 [U: how it fires at M0; default a KILL-WEDGE-14 event in the JSON-lines log and
   the kill register, with the row withdrawn].
```

description, new:

```text
3. On a proxy-only refusal for a J-A or J-B formulation-level claim (the §51.1 trigger), fire KILL-WEDGE-14 [U: how it
   fires at M0; default a KILL-WEDGE-14 event in the JSON-lines log and the kill register, with the row withdrawn]. A
   proxy-only refusal on any other journey and a `FCHEM-CLM-GATE-AS-EVIDENCE` refusal fire no kill event.
```

description, old:

```text
| KILL-WEDGE-14 / INV-WEDGE-05 | Proxy-only claim refuses; mixed output still citing a gate is blocked |
```

description, new:

```text
| KILL-WEDGE-14 / INV-WEDGE-05 | Proxy-only claim refuses (KILL-WEDGE-14 for a J-A or J-B claim); mixed output still citing a gate refuses `FCHEM-CLM-GATE-AS-EVIDENCE` |
```

description, old:

```text
- The proxy-only claim refuses with the code and a KILL-WEDGE-14 event, including a later unlabelled proxy. A mixed
  output with a gate citation and a valid measured pair is blocked. The measured-pair-only output passes.
```

description, new:

```text
- A J-A or J-B proxy-only claim refuses with the code and a KILL-WEDGE-14 event, including a later unlabelled proxy; a
  non-flagship proxy-only control refuses with the code and no kill event. A mixed output with a gate citation and a
  valid measured pair refuses `FCHEM-CLM-GATE-AS-EVIDENCE` with no kill event, the code asserted in the result and its
  JSON-lines event. The measured-pair-only output passes.
```

description, old:

```text
| Proxy-only formulation claim | `FCHEM-CLM-PROXY-TRANSFER`; KILL-WEDGE-14 |
```

description, new:

```text
| Proxy-only formulation claim | `FCHEM-CLM-PROXY-TRANSFER`; KILL-WEDGE-14 for a J-A or J-B claim (§51.1) |
| Formulation output citing a gate result beside an eligible measured pair | `FCHEM-CLM-GATE-AS-EVIDENCE`; no KILL-WEDGE-14 |
```

description, old:

```text
The planted claim refuses and fires KILL-WEDGE-14 and the honest claim passes; unit tests pass through rch.
```

description, new:

```text
The planted J-A or J-B proxy-only claim refuses and fires KILL-WEDGE-14, a mixed output citing a gate refuses
`FCHEM-CLM-GATE-AS-EVIDENCE` with no kill event, and the honest claim citing only the measured pair passes; unit tests
pass through rch.
```

description, old:

```text
§37.2 (INV-WEDGE-05); §39.10; §40.5 (KILL-WEDGE-14); §50.2 (G-GYM-15). Beads: BD-047, BD-100.
```

description, new:

```text
§29.6 (`FCHEM-CLM-GATE-AS-EVIDENCE`); §37.2 (INV-WEDGE-05); §39.10; §40.5 (KILL-WEDGE-14); §50.2 (G-GYM-15); §51.1.
Beads: BD-047, BD-100.
```

acceptance_criteria, old:

```text
- [ ] fchem-claim refuses FCHEM-CLM-PROXY-TRANSFER on every journey for a formulation-level claim whose evidence chain cites only proxy gates (homopolymer Tg, pure PCM, synthetic oracles and later or unlabelled proxies) and fires KILL-WEDGE-14 (INV-WEDGE-05; §39.10); the same claim with one independently eligible formulation-level measured pair as its only evidence citation passes; every attempted journey output citing a gate result as formulation evidence is blocked, including a mixed output also citing a valid measured pair; gate results are retained only as gate/provenance metadata; the refusal is a claim-integrity defect that withdraws the row, and from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts; the refusal is in scope here (default for the parent's [U]); unit tests pass through rch
```

acceptance_criteria, new:

```text
- [ ] fchem-claim refuses FCHEM-CLM-PROXY-TRANSFER on every journey for a formulation-level claim whose evidence chain cites only proxy gates (homopolymer Tg, pure PCM, synthetic oracles and later or unlabelled proxies), and fires KILL-WEDGE-14 only for a J-A or J-B claim (§51.1; INV-WEDGE-05; §39.10), a non-flagship proxy-only control refusing with no kill event; the same claim with one independently eligible formulation-level measured pair as its only evidence citation passes; every attempted journey output citing a gate result as formulation evidence refuses FCHEM-CLM-GATE-AS-EVIDENCE (§29.6) with no kill event, including a mixed output also citing a valid measured pair, the code asserted in the result and its JSON-lines event; gate results are retained only as gate/provenance metadata; the refusal is a claim-integrity defect that withdraws the row, and from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts; the refusal is in scope here (default for the parent's [U]); unit tests pass through rch
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Medium 1, Low 3, Low 5 (gate citation refuses FCHEM-CLM-GATE-AS-EVIDENCE; KILL-WEDGE-14 scoped to J-A/J-B per §51.1; own Done-when follows)`


Clause survival, BD-068.06 acceptance item 1 (rewritten):
- "refuses FCHEM-CLM-PROXY-TRANSFER on every journey for a formulation-level claim whose evidence chain cites only
  proxy gates (… later or unlabelled proxies)": kept.
- "fires KILL-WEDGE-14": kept for a J-A or J-B claim, the §51.1 trigger (Low 3). A non-flagship proxy-only control
  is added, which refuses with no kill event. This restores the registered kill scope. The refusal itself is not
  narrowed.
- "(INV-WEDGE-05; §39.10)": kept, with §51.1 added.
- "the same claim with one independently eligible formulation-level measured pair as its only evidence citation
  passes": kept.
- "every attempted journey output citing a gate result as formulation evidence is blocked, including a mixed
  output": kept. It is now typed as `FCHEM-CLM-GATE-AS-EVIDENCE` (§29.6) with no kill event, and the code is asserted
  in the result and in JSON-lines.
- "gate results are retained only as gate/provenance metadata": kept.
- "the refusal is a claim-integrity defect that withdraws the row": kept.
- "from M1 the G-GYM-15 passport audit (BD-100) runs the same pair over journey receipts": kept.
- "the refusal is in scope here (default for the parent's [U])": kept.
- "unit tests pass through rch": kept.

Items 2 and 3 are unchanged (3 → 3).

Clause survival, BD-068.06's own Done-when (Low 5, second half):
- "The planted claim refuses and fires KILL-WEDGE-14": kept, as the J-A or J-B proxy-only claim.
- "the honest claim passes": kept, as the claim citing only the measured pair.
- "unit tests pass through rch": kept.
- Added from item 1: the mixed-output `FCHEM-CLM-GATE-AS-EVIDENCE` refusal with no kill event.

The other BD-068.06 hunks bring the following into line with item 1: step 2 (typed refusal), step 3 (kill scope),
the arms table, the unit test, the failure table (a new mixed-output row), the parent quote and the plan
references.

### Low 4 · BD-055.01 · Mandatory-axis property: both directions, explicit unknown scoped to `heating_rate`

#### BD-055.01 (`fc-bd-055-74o.1`) · Low 4

description, old:

```text
- For random axis subsets of otherwise eligible queries, the mandatory-axis check succeeds only with every
  mandatory axis supplied as a known value. An explicitly unknown mandatory axis has the missing-axis disposition.
```

description, new:

```text
- For random axis subsets of otherwise eligible queries, the mandatory-axis check succeeds exactly when every
  mandatory axis is present (a value, or carried as `*_known`) and `heating_rate` is a known value. An explicitly
  unknown `heating_rate` takes the missing-axis disposition.
```

notes, appended: `beads D1 fixes: cc_v5 FIX2 Low 4 (mandatory-axis property restored to exactly-when, explicit unknown scoped to heating_rate per OPEN-ID-01)`


The fix wording "present" is spelled out as "present (a value, or carried as `*_known`)". This keeps the pre-cod_f2
meaning for the other mandatory axes.

Clause survival, property:
- "For random axis subsets of otherwise eligible queries": kept.
- The mandatory-axis check's success condition is kept and goes back from "only with" to "exactly when", so the
  positive direction returns.
- "every mandatory axis … known value": scoped to `heating_rate` (OPEN-ID-01, L1715 and L12726). For the other
  mandatory axes, "present or carried as `*_known`" is restored.
- "An explicitly unknown mandatory axis has the missing-axis disposition": kept for `heating_rate`.

No acceptance item names the property, so the items stay at 5 → 5.

**Proposal (for the next D-round register, not applied).** Should an explicitly unknown value (`*_known [0,0]`) of
a mandatory axis other than `heating_rate` refuse `FCHEM-ID-MISSING-AXIS` in a query? §8.7 and OPEN-ID-01 state the
refusal only for `heating_rate`. §29.6 says "a query missing a declared axis" without defining whether
`*_known [0,0]` counts as missing. Until §8.7 rules, the bead follows the plan text as written: only `heating_rate`
refuses.

## Totals

All eight findings are dispositioned:
- applied: Medium 1, Medium 2, Low 3, Low 4, Low 5, Low 6 and Low 7;
- verified as already applied: Low 8 (by R5 cc_p9).

Twelve `br` issues were written: lane 2, BD-145.04, BD-104.04, BD-149, BD-149.10, BD-300, BD-300.03, BD-300.12,
BD-108.04 and BD-151.05; lane 1, BD-068, BD-068.06 and BD-055.01. Each was re-read after its write, and every
acceptance list kept its item count. There are five plan hunks, all under Medium 1, and one new canonical code,
`FCHEM-CLM-GATE-AS-EVIDENCE` (D1 refusal no. 959).

No clause, test, arm or refusal was lost, and no rule was loosened. KILL-WEDGE-14's firing is back to its registered
J-A or J-B trigger, while the refusal stays on every journey. One proposal (Low 4, other mandatory axes) is left for
the next register.

## Checker outputs

```text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

```text
$ RUST_LOG=error python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
```

The other two checkers also pass:
- `check_beads_dag.py` ends "ALL OK";
- `check_plan_ids.py` reports the following, with the same 21 known provenance diagnostics:

```text
defined=1878 referenced=1806 undefined=21 dup_in_K=0
beads=258 edges=693 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
```

PASS D1P FIX2 cc_v5 DONE
