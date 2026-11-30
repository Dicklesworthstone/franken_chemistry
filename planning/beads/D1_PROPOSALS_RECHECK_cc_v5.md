# D1 proposals · re-check of cod_f2's 16 fixes · cc_v5

## Scope and method

Source: findings 7, 9, 13, 14, 17, 19, 20, 22, 24, 29, 30, 31, 32, 38, 39 and 41 of `D1_PROPOSALS_VERIFY_cod_v2b.md`,
as logged in "Findings applied or adjudicated" of `D1_PROPOSALS_FIX_cod_f2.md`. Plan: `HEAD` (98e7921). `br`: live
`br show <id> --json` for the 20 children the log names.

- The live text of all 20 children equals `HEAD`'s JSONL. The working-tree JSONL diff touches only BD-400.03 and
  FW-09.03/.04.
- The `c412b2c → HEAD` diff of each child equals the log's hunks. FW-33.06 also carries cc_p7's earlier PD-630 edits,
  which are outside this scope.
- Plan: each of the four new codes appears once in its §29.6 area row and once in Appendix K. KILL-PORT-03's response
  names `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`, and no `FCHEM-IO-*-UNSUPPORTED` text remains in the plan. The count went
  from 244 to 248 (+4) and is now 253 after cc_f5's 954–958. Numbers 950–953 do not collide with cc_f5's.
- Rule 7 recomputed (python3). SE 0.178174, z 1.122497, intervals [−0.1492, 0.5492] and [−0.4492, 0.2492], power
  0.801301, firing probabilities 0.001026 and 0.025000. Each rounds to its printed value at the precision BD-610.08
  now uses. The old 10⁻⁴ tolerance would have failed z and both intervals.
- `Pending` and `OperationallyBlocked` are lawful §54.0 rule 7 dispositions (L12940–12946), as used by FW-33.06,
  FW-37.06 and FW-37.08. BD-108.04's owner capabilities match §29.5 (L6320). FW-18.04 and FW-18.05 are G-DUR-50 arms
  (a) and (b).
- No §56 Done-when cell changed, so no container Done-when or acceptance item 1 changed.
- Checkers: `import_beads.py verify` reports VERIFY OK; `check_beads_dag.py` reports ALL OK; `check_plan_ids.py`
  reports dup_in_K=0, cycles=0 and topo_order_violations=0, with the 21 known provenance diagnostics.

## Verdict by finding

| # | Bead(s) | Verdict |
|---|---|---|
| 7 | BD-055.01 | Defect removed: omitted and explicitly unknown `heating_rate` both refuse. Low 4. |
| 9 | BD-060.03 | Holds. The inventory covers both revisions, the seeds are kept, later-registry and whole-registry plants are added, and move and supersession controls are kept. |
| 13 | BD-068.02 | Holds. The effective public API is compared across configurations, unresolved changes fail closed, the plants are added, and the DEBT-nnn exceptions are kept. |
| 14 | BD-068.06 | Defect removed: a mixed output is blocked. Medium 1, Low 3, Low 5. |
| 17 | BD-117.13, BD-117.15 | Holds. The adjudication is sound: BD-129.08 writes a fresh `JourneyReceipt` on every merge (its title and steps 1 and 3), and BD-136 keeps the live rerun. |
| 19 | BD-104.04 | Holds. Code 950 is asserted at the endpoint and in the log. Low 5. |
| 20 | BD-108.04 | Holds. Every §29.4 binding and the expiry are checked before effects; replay, expiry, unknown-principal and owner-grant plants are added. Low 7. |
| 22 | BD-610.08 | Holds. Values are compared at displayed precision, status fields exactly, with a categorical plant. |
| 24 | BD-300.03, BD-300.12 | Holds. Provenance is transitive (cached or upstream), unresolved provenance fails closed, and a worker-free control is kept. Low 6. |
| 29 | BD-149.10 | Holds. The survival table is complete and malformed-input controls are kept. Low 6, Low 7. |
| 30 | BD-145.04, BD-145.13 | Defect removed in steps and acceptance. The follow-up monotonicity control is sound. Medium 2. |
| 31 | BD-151.05 | Holds. Code 952 covers each of the three fields; NO-RAW and ROLE-DESTINATION are kept. Low 7. |
| 32 | BD-159.03 | Holds. Code 953 carries the family, the AN id and the human-resolution repair; the human closure and α_r rearm are kept. |
| 38 | FW-33.06 | Holds. A missing criterion records `Pending` before the cut and `OperationallyBlocked` at it, and the catch-all is kept. |
| 39 | FW-37.06, FW-37.08 | Holds. Tolerance and committor criterion are required before dispatch, and the measured-miss controls are separate. |
| 41 | FW-45.06 | Holds. FW-18.04/.05 receipts are checked as a precondition with no edge, matching the source default and line 77. The BD-354 synthetic entry is kept. |

## Findings

### Medium 1 · BD-068.06 (finding 14) · The INV-WEDGE-05 mixed-output block has no typed refusal

**Exact text.** BD-068.06 step 2 says "Block an attempted output that still cites a gate as formulation evidence even
when an eligible measured pair exists." The unit test says "A mixed output with a gate citation and a valid measured
pair is blocked." Acceptance item 1 says "every attempted journey output citing a gate result as formulation evidence
is blocked, including a mixed output also citing a valid measured pair".

No code is named. The failure-mode table has one row only: "| Proxy-only formulation claim |
`FCHEM-CLM-PROXY-TRANSFER`; KILL-WEDGE-14 |". The §29.6 predicate of that code (L9279, L17009) is "A formulation
claim citing only proxy gates, or a family declared validated …", which does not cover a mixed chain. §6.0 and §29.6
require every refusal to be typed. The child also reads the §56 BD-068 Done-when clause "while the same claim with one
formulation-level measured pair passes" as "the pair as its only evidence citation", and the plan was not edited to
match.

**Fix.** Name the refusal in the plan and `br` together. Either widen `FCHEM-CLM-PROXY-TRANSFER`'s §29.6 and L9279
predicate to "a formulation claim citing any gate result as formulation evidence" (beads D1), or register a scoped
code in the D1 block. Then:
- add a failure-mode row for the mixed output;
- assert the code in the mixed-output unit test and its JSON-lines event;
- keep KILL-WEDGE-14 off the mixed case.

In the same edit, clarify the honest arm in §56 BD-068 to "the same claim citing only one formulation-level measured
pair passes". Carry it verbatim to the BD-068 container's Done-when section and acceptance item 1.

### Medium 2 · BD-145.04 (finding 30) · The child's own Done-when keeps the superseded request-range rule

**Exact text.** BD-145.04 "## Done when" says: "The domain check compares every card's `ρ_max` with the declared
range. An uncovered query refuses, an all-below family writes the refusal record, a covered family passes and a
missing range refuses." The logging bullet says: "A failing check prints the family, each card's ρ_max, the declared
density range (or its absence), and the outcome".

Acceptance item 1 now reads "compares each card's ρ_max with the independently frozen, digest-bound J-A product
envelope … a locally passing narrow query cannot alter the kill". With step 2 rewritten, "the declared range" can only
mean the request-declared range that the High removed. The Done-when also omits the envelope, its digest and the
scope-separation arm.

**Fix.** Rewrite the child's Done-when as follows. Every card's `ρ_max` is compared with the frozen, digest-bound J-A
product envelope. An individual query outside its domain refuses. An all-below family writes KILL-RUNG-06 with the
envelope digest, and a covered family passes. A missing range, or a missing or mismatched envelope, refuses. A
narrow query cannot alter the kill. The failing-run line should print the envelope digest and the query range
separately.

### Low 3 · BD-068.06 (finding 14) · KILL-WEDGE-14 now fires on every journey, beyond its §51.1 trigger

**Exact text.** Acceptance item 1 says "fchem-claim refuses FCHEM-CLM-PROXY-TRANSFER on every journey for a
formulation-level claim whose evidence chain cites only proxy gates (…) and fires KILL-WEDGE-14". Step 3 says "On
refusal, fire KILL-WEDGE-14". The §51.1 trigger (L12492) is "A J-A or J-B formulation-level claim whose evidence chain
cites only proxy gates". The log claims it "preserved KILL-WEDGE-14's existing trigger".

**Fix.** Keep the refusal on every journey, as INV-WEDGE-05 and the §29.6 predicate are not limited to the flagships.
Fire KILL-WEDGE-14 only for a J-A or J-B claim. Add a non-flagship proxy-only control that refuses with no kill event.

### Low 4 · BD-055.01 (finding 7) · The property lost its positive direction and widened beyond OPEN-ID-01

**Exact text.** The old property was "For random axis subsets, a query succeeds exactly when every mandatory axis is
present or carried as `*_known`." The new one is "For random axis subsets of otherwise eligible queries, the
mandatory-axis check succeeds only with every mandatory axis supplied as a known value. An explicitly unknown
mandatory axis has the missing-axis disposition."

"Only with" drops the direction that a fully supplied subset succeeds. The text also extends the explicit-unknown
refusal from `heating_rate` (OPEN-ID-01, L1715 and L12726) to every mandatory axis, which no plan text states.

**Fix.** "For random axis subsets of otherwise eligible queries, the mandatory-axis check succeeds exactly when every
mandatory axis is present and `heating_rate` is a known value. An explicitly unknown `heating_rate` takes the
missing-axis disposition." Extending this to other axes needs §8.7 text first, so raise it as a proposal.

### Low 5 · BD-104.04 and BD-068.06 (findings 19, 14) · The children's own Done-when lags acceptance item 1

**Exact text.** BD-104.04's Done-when says "refuses statistical promotion of a deterministic sensitivity receipt", but
its step 4 and acceptance item 1 cover any scoped sensitivity receipt: a deterministic grid, or a battery with no
justified sampling law, refused with `FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL`. BD-068.06's Done-when, "The planted
claim refuses and fires KILL-WEDGE-14 and the honest claim passes", omits the mixed-output block.

**Fix.** Update both Done-when sections to match acceptance item 1, as was done for BD-149.10.

### Low 6 · BD-149 and BD-300 (findings 29, 24) · Old wording remains beside the fix

**Exact text.** The BD-149 container (`fc-bd-149-jn56`) routing note says "the two OPEN defaults to BD-149.02 and
BD-149.04 (D-009) and BD-149.10 (`FCHEM-IO-*-UNSUPPORTED`)". In BD-300.03, the step-2 branch bullets keep "each
worker-evaluated link returns `Refused(FCHEM-WK-NOT-ADMITTED)` …" (lines 39–40 and 54). BD-300.12's title keeps
"deferred worker-evaluated links". Both now sit beside step 3's "worker-dependent" class.

**Fix.** In BD-149, write "BD-149.10 (`FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED`, refusal no. 951)". In BD-300.03's branch
bullets and BD-300.12's title, write "each worker-dependent link (step 3)".

### Low 7 · BD-149.10, BD-108.04, BD-151.05 · New prose lines exceed the 118-column wrap

**Exact text.** BD-149.10 has a 196-column line ("or a scoped extension authorization. Existing specific format codes
apply only when their registered causes hold. Budget, verbatim: …"). BD-108.04 has a 136-column line ("- For random
sessions and verbs, a verb succeeds only with a valid exact binding …"). BD-151.05 has a 130-column line
("`SpecimenRef`, missing `ProtocolId` and missing calibration reference separately; assert …").

**Fix.** Rewrap each line to 118 columns or fewer, leaving the words unchanged.

### Low 8 · FW-34.07 (outside the 16; the same class as findings 38–40) · An unset registration is still scored as a miss

**Exact text.** FW-34.07 step 2's [U] ends "with its statistic, effect and power in the sealed analysis; unset =
miss."

**Fix.** For whoever owns FW-34: treat an unset comparator registration as a missing prerequisite, as FW-33.06 now
does. Record `Pending` before the cut and an unmeasured `OperationallyBlocked` at the cut, never `CriterionNotMet`.

## Totals

0 High, 2 Medium and 6 Low. One Low (8) is outside the 16. Fourteen of the 16 fixes have no Medium; the defects
named by all 16 are gone, but findings 14 and 30 each need one more Medium edit. No clause, test, arm or refusal from
the old text was lost, except the positive direction of BD-055.01's property (Low 4). No rule was loosened.

PASS D1P RECHECK cc_v5 DONE
