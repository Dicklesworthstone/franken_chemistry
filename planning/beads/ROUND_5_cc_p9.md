# Round 5 (polishing the granular set): cc_p9

Partition: `planning/beads/partitions/R5_cc_p9.txt`, the 49 forward-epic families FW-01 to FW-49, decomposed in round
D1f, polished in round 3 by cc_p4 (`ROUND_3_cc_p4.md`) and in round 4 by cc_p7 (`ROUND_4_cc_p7.md`). Brief:
`DECOMPOSE_BRIEF.md`, "Forward epics (FW-NN)" and "Polishing the granular set", read for R5. The families have no
archive, so each is checked against its §56.6 row and the plan sections that define the items it names, starting from
its round-4 line.

Order. cc_f5 is applying `D1_PROPOSALS_VERIFY_cod_v2.md` and the "Handed to cc_f5" section of
`D1_PROPOSALS_FIX_cod_f2.md`. Those two files name 37 families (FW-01 to FW-08, FW-10 to FW-30, FW-36, FW-38, FW-41,
FW-42, FW-44, FW-47, FW-48, FW-49); they wait until `D1_PROPOSALS_FIX_cc_f5.md` ends with its PASS line. The other 12
(FW-09, FW-31 to FW-35, FW-37, FW-39, FW-40, FW-43, FW-45, FW-46) go first.

Baseline. Round 4's final state is commit `3f46a99`; at the start of this round no forward issue differed from it.
The working-tree plan holds cc_f5's in-progress fixes (193 diff lines against `HEAD` at 20:12), among them the §54.10
OPEN-OWN-08 cap row, which now names `KILL-GYM-494`, `KILL-RUNG-495` and KILL-RUNG-40's transfer arm, defers the list
to the branch manifest (§56.7), and adds the kills' §54.0 rule 7 conclusion and action.

Marks. A changed family's line says **substantive** when a change alters what an implementer builds, tests, logs or
must evidence (a clause, test, planted check, refusal code, threshold, edge, acceptance condition or input), and
**wording only** when every change leaves that unchanged (a fragment repaired, a quote refreshed with the same rule, a
cite or pointer corrected, a reflow).

Two subagents at a time reviewed the families in lanes; lines are appended as each family finishes, so lanes
interleave.

## Families

- FW-09 (6 children), substantive: FW-09.03: the planted 10-coupon property test only said "is refused"; it now names
  `FCHEM-CLM-INSUFFICIENT-CLUSTERS` (A9), the failure table's code, one acceptance item; FW-09.04: the failure table's
  Insufficient Evidence row (§10.5: "where the frame or the dependence model cannot justify it") had no test; a
  property test and a failing-run field added, one acceptance item; others unchanged: no plan hunk since `HEAD`
  touches row 9, §7.2, §10.4–§10.5, §27.3, §34.3, §34.6 or OPEN-CLM-02/-05/-70; G-CLM-05 worked counts and powers
  recomputed (28/30 at p₁ = 0.95 gives 0.812; zero-failure floor 17); §54.0 rule 7 fields in .05 match
- FW-31 (7 children), substantive: FW-31.06: Inputs quoted §54.10's cap row with "..." for the kills after
  KILL-DUR-493 and without "the branch manifest, §56.7, lists each applicable one"; now the amended row verbatim, step
  5 hands the record to FW-10.10 with KILL-RUNG-492 listed in its branch manifest (§56.7 item 5), the cap unit test
  checks the listing and plants a record missing its rule 7 conclusion or action, one acceptance item; FW-31.01,
  .04, .05: failure-table rows with no test (FCHEM-WK-NOT-ADMITTED; FCHEM-PROT-NO-ADHESION-LAW; the no-runner and
  no-panel `Unavailable` arm) gain unit tests, one acceptance item each; epic: KILL-RUNG-492 coverage bullet adds the
  rule 7 conclusion and action and the manifest listing; others unchanged: .02, .03, .07 against §16.9, §50.2
  G-RUNG-492 and PD-427/-429 (no plan hunk); the G-RUNG-62 hunks (each-history energy balance, three-way measured
  disposition) touch no FW-31 text, whose entry check reads only the synthetic-arms record
- FW-37 (11 children), substantive: FW-37.10: Inputs gave OPEN-OWN-08 a "default 36 months", but its plan default
  (§53.1) is "No DUR4 claim within the plan" with no horizon and M5 needs "OPEN-OWN-08 must have set 36 months"
  (§54.7); KILL-RUNG-151's date ("month 36 at the latest, or the last exit OPEN-OWN-08 sets") is now the M4 exit under
  the cap or while no ruling sets 36 months ([U] default, fail-closed), with new step 4 (G-WEDGE-04 row 5 checks it,
  FW-10.10 cites it, the working-tree §54.10 cap form "`UNMEASURED-KILLED` with status `Unavailable` and its §54.0
  rule 7 conclusion and action"), a validator test, failure row, Done-when sentence and acceptance item; FW-37.11:
  step 5's "OPEN-OWN-08 (36 months)" default and step 6's exit record aligned, one acceptance item; others unchanged:
  §18.5, INV-RUNG-470, G-RUNG-66 (GF-73 arithmetic rechecked: 36.4835/10.5601 = 3.455, 37.088/36.4835 = 1.017,
  38.4/36.4835 = 1.052, 0.99/√40000 = 0.5%), KILL-RUNG-151 and §54.9's row have no hunk; epic cells equal §56.6 row 38
  (cc_f5 M2's FW-37 mention is the row mapping only)
- FW-39 (8 children): unchanged: no hunk of the working-tree plan touches row 40 (FW-39's), §6.4 routes (a)-(c),
  §6.9 G-CLM-71 (PD-170, PD-121, ED-20), §50.2's row, OPEN-CLM-70 (§6.9 and §53.1 defaults, month-18 deadline) or
  ADR-072; the §29.6 CLM use row's new `-ANOMALY-OPEN` (§11.4) is not a selection refusal and FW-39.02 cites the row
  only generally; numbers rechecked (E[max Z] 1.8675 at M = 20 and 3.8516 at M = 10,000; 0.99³⁷ = 0.69; three-point
  law SD 1); epic cells equal §56.6 row 40; round 4's confirmed defaults and FW-39.07 planted registers stand
- FW-40 (7 children): unchanged: the working-tree §29.6 CLM use row adds `-ANOMALY-OPEN` (promotion with an open AN,
  INV-CLM-16) and §11.4 to its sections, but its `-AMBIGUITY-UNDECLARED` gloss that FW-40.04 quotes is unchanged and
  no FW-40 child promotes a claim; the G-GYM-511 hunk (grid-restricted witness value) is not cited by FW-40; §11.3
  (four families, `AssumedAmbiguity`, the e = 3 case), §11.4 G-CLM-74 with PD-178, §50.2's row, §7.6 and §27.4 have no
  hunk; epic cells equal §56.6 row 41; round 4's confirmed defaults and FW-40.07's pending list stand
- FW-32 (11 children), substantive: FW-32.10: the §54.10 quote's "..." and missing branch-manifest clause, as
  FW-31.06 (amended row verbatim; step 5 hands the record to FW-10.10 with KILL-DUR-493 in its branch manifest, §56.7
  item 5; cap unit test checks the listing and plants a record missing its rule 7 conclusion or action), one
  acceptance item; failure-table rows with no test gain unit tests, one acceptance item each: FW-32.02
  (`FCHEM-DUR-BELOW-TESTED-T` regression), FW-32.03 (bulk-rate refusal now names `FCHEM-DUR-MECHANISM-CHANGE`;
  `FCHEM-DUR-SERVICE-LIFE`; `FCHEM-WK-NOT-ADMITTED`), FW-32.04 and .05 (their `[U]` default codes
  `FCHEM-DUR-KINETICS-OWNER`, `FCHEM-DUR-MECHANISM-UNRANKED`), FW-32.08 (`FCHEM-DUR-NO-DARK-CONTROL`), FW-32.09
  (no-runner and no-series `Unavailable`); epic: KILL-DUR-493 coverage bullet as FW-31's; others unchanged: .01,
  .06, .07, .11 against §39.3, §9.8 and §50.2 G-DUR-493, PD-428, PD-628 (no plan hunk; fixture values φ 2.308/3.033,
  η 0.924/0.425/0.328, 1/cosh φ 0.887/0.197/0.096 and half-thickness η 0.599 recomputed); P-R4-3 stays open
- FW-43 (9 children): unchanged: no working-tree hunk touches row 44 (FW-43's), §37.6 (sensitivity extension and the
  G-GYM-102 paragraph), §50.2 G-GYM-102 (PD-632, `FCHEM-GYM-EXTENSION-GAP`), §28A.1, §43.5 or §43.6; the §29.6 GYM
  row's new `-SENSITIVITY-NOT-STATISTICAL` (§27.2) governs promotion from a sealed grid's "scoped sensitivity
  receipt", not the `fchem.cap.sens.*` operators; fixture arithmetic rechecked (JVP 2·1 + 3·2 = 8, ⟨4, 8⟩ = ⟨(8, 12),
  (1, 2)⟩ = 32); FW-43.03's [U] codes are canonical (`FCHEM-WK-VERSION-MISMATCH`, `FCHEM-WK-SEAL-MISMATCH`) and
  FW-43-P2, FW-43-P1 and FW-43.06's unequal-budget PD stay open as round 4 left them
- FW-45 (11 children): unchanged: no working-tree hunk edits §24.3 item 4, §8.4, §23.1, §26.5, §50.2 G-GYM-530 or
  -531 (the 12307 hunk shows both rows as unchanged context beside the G-GYM-511 edit, which FW-45 does not cite),
  KILL-GYM-530/-531 or §51.2; round 4's D1P-064 edits (FW-45.02 `FCHEM-ID-COMPOSITION-UNCLOSED`, FW-45.08
  `FCHEM-GYM-STUDY-MIXED`) and FW-45.11's FW-10.10 hand-off landed whole; cod_f2 finding 41's FW-45.06 measured
  precondition is consistent across Inputs, unit test, failure row and acceptance; G-GYM-531 numbers rechecked (EVSI
  50 − cost 4 = +46.0000, 49.9968 − 6 = +43.9968, 0 − 5 = −5.0, no-drift 0.10 − 4 = −3.90); FW-45-P3 stands
- FW-33 (9 children), substantive: FW-33.08: amended §54.10 now names `KILL-GYM-494`, and no FW-33 child carried
  the 24-month cap; Inputs quote the row verbatim with FW-10.10 as the M4 writer (the producer cc_f5's FW-10.10 edit
  names) and a [U] for the opened-at-M4 case (R4 Question 16's default), a cap step 6 (rule 7 conclusion and action,
  OPEN-DUR-80 beside, BET-494 untested, branch-manifest listing, consequence unchanged), a cap fixture with a
  missing-conclusion plant, Done when and refs, one acceptance item; FW-33.09: hand-off to FW-10.10 under the cap, one
  acceptance item; FW-33.01: step 3's kill date notes the cap; epic: clause coverage item 8 adds the cap record;
  others unchanged: .02-.07 against §28A.1, §50.2 G-GYM-494 (PD-630) and §51.1 KILL-GYM-494 (no plan hunk; triple
  values 0.2851 and 0.1049 recomputed); cod_f2's FW-33.06 #38 text (missing criterion
  `Pending`/`OperationallyBlocked`) reads whole; P-R4-4 and P-R4-6 stay open
- FW-46 (13 children): unchanged: round 4's §47.3 alignments (FW-46.01, .03, .05) still equal the working-tree §47.3
  (L11176-L11181, no hunk) and its PD-631 G-GYM-102 entry quote stands; no hunk edits §29.7, §37.6, §50.2 G-GYM-532 or
  -533, the entry gates' rows, KILL-GYM-510/-532/-533 or §51.2; G-GYM-532's fixture arithmetic holds (2 × 10.0 =
  20.0 per decision against 4.0 shared and 30.0 full rerun; two of three decisions withdrawn); FW-46.13's FW-10.10
  hand-off landed whole; the §54.10 cap row governs M5/M6 kills, not these M4 kills; cc_f5 M2's FW-46 mention is the
  row mapping only (epic cells equal §56.6 row 47); Question 21's FW-46.03 default and cc_f3's FW-46-P1 to P3 stand
- FW-34 (10 children), substantive: FW-34.09: amended §54.10 now names `KILL-RUNG-495`, and no FW-34 child carried
  the cap; Inputs quote it with FW-10.10 as the M4 writer and the opened-at-M4 [U], a cap step 5 (rule 7 conclusion
  and action, OPEN-DUR-80, BET-495 untested, branch-manifest listing, consequence unchanged), a cap fixture with a
  missing-conclusion plant, Done when and refs, one acceptance item; FW-34.01: a G-RUNG-40 transfer arm the cap
  records `UNMEASURED-KILLED` (§54.10 names "KILL-RUNG-40's transfer arm") is not scored, so nothing opens, and the
  kill date follows, one acceptance item; FW-34.10: cap hand-off, one acceptance item; FW-34.07: cc_f5's #37 edit
  fixed step 1 and item 4 but step 2's comparator [U] still ended "unset = miss"; now the missing-prerequisite rule,
  with a unit test, a failure row and an out-of-envelope `FCHEM-RUNG-OUT-OF-DOMAIN` unit test, one acceptance item;
  FW-34.03: cc_f5's #37 rule and the out-of-regime refusal had no test; unit tests and a failure row, one acceptance
  item; epic: clause coverage item 7 adds the cap record; others unchanged: .02, .04-.06, .08 against §20A.5, §20A.7
  G-RUNG-495, §51 KILL-GYM-05 (≥ 10%) and NONGOAL-08 (no plan hunk); GF-76 (0.933, 0.156, mean 0.388; misses 0.232,
  0.545) re-checked
- FW-35 (7 children), substantive: FW-35.02: the failure table's shelved-input `FCHEM-PROT-NO-PHYSICS` row had no
  test; a unit test added, one acceptance item; others unchanged: no plan hunk touches §9.8 G-DUR-61 or KILL-DUR-61,
  §23.1, §23.3 PROT-SURF-60/PROT-AGE-07/PROT-SURF-01, §36.8, §39.2 or §54.9's surface row, and the G-RUNG-62 hunks
  (three-way measured disposition) touch no FW-35 text; KILL-DUR-61 is an M4 kill, so the amended §54.10 cap row does
  not apply; cc_f5's FW-35 lines are FW-10.10's input list and need no FW-35 edit; .03's pre-fit order check and
  PD-629 arms, .06's recorder-rule quote match; P-R4-5 stays open
- FW-01 (14 children), substantive: FW-01.08: failure row FCHEM-RUNG-ENSEMBLE-UNVERIFIED had no test; a sampler-record
  guard property test (no CG2-61 and CG3-60 record: never PASS, any result refused; §17.1, §56.0 rule 4), one
  acceptance item; FW-01.13: check (vii) on PD-51 now asserts FCHEM-PROT-RATE-EXTRAPOLATION (failure row had no test;
  §48.9), one acceptance item; epic: the Decomposition table and coverage quoted the pre-M2 cells; they now quote
  cc_f5 M2's row-1 cells (core G-RUNG-05 with PD-169, re-run owned by WP-15, census jointly with row 36), new items
  10-11 map the FD-19 and row-36 clauses; others unchanged: M2's cells agree with FW-01.01 (WP-15), FW-01.02 (FD-19,
  PD-169), FW-01.10 (PD-169) and FW-01.14 (core battery, census jointly with row 36), and FW-01.14's joint record
  (cannot close before FW-36) meets cod_v2b #33; no plan hunk touches §17, §44.2-§44.3, §48.4-§48.14 or §50.2
  G-RUNG-05
- FW-02 (7 children), substantive: FW-02.01: cc_f5's cod_v2b #33 edit (step 1, the completeness test, acceptance items
  1-2) left Inputs, the failure table and Done when ("cites a passing G-RUNG-05 ... the three checks pass") on the old
  contract; they now carry the complete joint G-RUNG-05 (a core-only or otherwise incomplete receipt opens no slot;
  §17.6, §50.2) and four checks, and the envelope-honesty test names FCHEM-SUB-CAMPAIGN-UNAPPROVED (row had no test),
  one acceptance item; FW-02.03, FW-02.05: failure rows with no test (SEAL-AFTER-ACQUISITION, DESIGN-INELIGIBLE,
  CAMPAIGN-UNAPPROVED; W1's seal-after, cross-code and polar rows) gain a refusals property test, one acceptance item
  each; epic: table and coverage items 4-5 quote M2's row-2 cells; others unchanged: .02, .04, .06, .07 agree with #33
  (they read FW-02.01's record; .06 and .07 carry the builder clause); no plan hunk touches §12, §17.2-§17.7, §37.5
  row 1, §46.8 or KILL-RUNG-07; R4 Question 2's density default stands
- FW-03 (7 children), substantive: FW-03.05: FCHEM-IO-SMARTS-UNSUPPORTED (failure row, acceptance item 2) had no test;
  unit test added; FW-03.06: FCHEM-IO-BIGSMILES-DESC had no test, unit test and one acceptance item, and step 4 quotes
  amended §51.1 KILL-PORT-03's consequence (FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED, beads D1); others unchanged: .01-.04,
  .07 against §23.1-§23.3, §30.5 (PROT-PERM-01's eight axes counted), §50.1 G-ID-07 and §50.2 G-PROT-02 (no hunk); the
  §29.6 PROT and IO row hunks leave FCHEM-PROT-CELLGAS and FW-03's IO codes unchanged; epic cells equal §56.6 row 3;
  R4 Question 5's CG3-01 default stands
- FW-04 (5 children), substantive: FW-04.01: the form check asserts each absent journey's typed refusal (CHEMICAL-SET,
  MECHANISM-UNRANKED; the failure rows had no test), one acceptance item; FW-04.03: FCHEM-WK-NOT-ADMITTED unit test,
  one item; FW-04.04: PD-188 FCHEM-GYM-UNOBSERVABLE and FCHEM-DUR-SERVICE-LIFE unit tests, one item; FW-04.05: step
  2's row-5 ordinal hydrolysis listing gains a ceiling-check plant (a claim citing no measured rate), one item; epic:
  table, coverage item 2 and new item 7 quote cc_f5 M2's row-4 cells (ordinal hydrolysis, row-4 refusal code, cohort
  and signature seal); others unchanged: every M2 clause was already carried by .01, .02, .04, .05 (R4's D1P-043
  work); FW-04.02 against §38.2-§38.3 and BD-506; no plan hunk touches §6.8, §37.4-§37.5, §38, §39.6, §40.1-§40.2 or
  the DUR codes; R4 Question 3's seal default stands
- FW-05 (5 children), substantive: FW-05.02: failure row INV-DUR-03 had no test; unit test (§9.8: "`detector_power` is
  required"), one acceptance item; others unchanged: §48.2's worked count matches FW-05.01 and .04 verbatim and
  recomputes (0.0095, 0.0058, 0.0046, 0.372, 0.039); G-DUR-02 arms (a)-(d) (§9.8) match; no plan hunk touches
  §9.4-§9.8, §37.5 row 2, §48.2 or §50.4; epic cells equal §56.6 row 5; R4 Question 1's 500-seed default stands
- FW-06 (10 children), substantive: FW-06.07: cc_f5's cod_v2b #34 default (receipt bound to the complete G-GYM-09
  obligation) landed whole in step 5, the freshness test and item 5, but the failure table, log `inputs`, failing-run
  print, Done when and evidence did not carry it; now a stale-receipt row (not current until the arm reruns), the
  obligation digest logged and evidenced, Done when requiring it; FW-06.08: its counting rule still counted any live
  receipt, against its sibling's new default; a stale live receipt no longer counts (Inputs, step 1, counting test,
  failing print, Done when), one acceptance item; others unchanged: .01-.06, .09, .10 against §25.7-§25.8, §50.2
  G-CLM-01, §51.1 KILL-GYM-01/-03, KILL-CLM-02, KILL-WEDGE-07 and §27.3 G-GYM-09 (no plan hunk; the §29.6 CLM and GYM
  row edits add codes no FW-06 child uses); 1 − 0.95² = 0.0975 and 19/20's bound 0.784 rechecked; R4 Q6 stands
- FW-07 (10 children): unchanged: no br change since `3f46a99` and no cc_f5 edit (its log names FW-07 only as
  FW-10.10's row-7 input); no working-tree hunk touches §18–§18.4, §50.2 G-RUNG-06/-08/-11/-12/-51, §51.1
  KILL-RUNG-05, KILL-PORT-01 or KILL-WEDGE-07, §54.9 or §37.5 row 5; the §16.8 PROT-DSC-60 panel hunk is not quoted by
  FW-07.07 (G-RUNG-61 and PROT-DSC-02 only), and the §29.6 PROT row's new -PARTITION-UNMEASURED leaves FW-07.04's
  -NO-ADMITTED-RUNG default unchanged; numbers rechecked (3600/0.70 = 5,142 and 3240/0.70 = 4,628 gradients; GF-72
  q* = 22.361, λ* = 0.2810, rate 250, k = 4 beats k = 3; PD-418 rates 2,021 and 819 at N = 64); R4 Q6 stands
- FW-08 (8 children), substantive: FW-08.08: cc_f5 rewrote items 1, 2, 5, 6 in place (cod_v2 M3) but the body had no
  test for item 5 (per-arm `NotApplicable` distinct from the overall `Unavailable`; nonzero spend fails) or item 6
  (funded seal and its "expiry"), and Done when lacked zero spend; property tests for both, the seal-date check
  (expiry read as the month-24 date [U]), failing-run fields and Done when added, one acceptance item; epic: cc_f5's
  copied cells (cod_v2 M2) added three clauses the Decomposition did not map; table Delivers for .05, .06, .08,
  coverage items 6-8, item 3's quote, and body items' `NotApplicable` now `NoClaim`/`Unavailable`; others unchanged:
  .01-.07 against §34.3 (0.8¹⁰ = 0.107374), §34.5, §35.1-§35.5, §54.6 and §54.10's OPEN-OWN-06 row (no plan hunk);
  FW-08.06 reads FW-06.07's "current" receipt, so the new freshness default reaches it by reference; R4 Q4 stands
- FW-10 (11 children), substantive: FW-10.10: cc_f5's H2 edits (step 4's amended §54.10 quote, the cap test, item 5
  rewritten in place) landed whole, but Inputs named the cap kills by epic only; now each producer child (FW-12.03
  step 4; FW-24.10 step 7 with FW-24.13's interim hand-off; FW-31.06, FW-32.10, FW-33.08/.09, FW-34.09/.10, whose
  cap-state records the branch manifest lists, §56.7 item 5), and a never-opened row's entry is written here from the
  manifest; FW-37.10 (KILL-RUNG-151) added, checked against the plan: §51.1's date "month 36 at the latest, or the
  last exit OPEN-OWN-08 sets" falls at the M4 exit under the cap (or while no ruling sets 36 months, [U];
  OPEN-OWN-08's default is "No DUR4 claim within the plan", §53.1, and M5 needs 36 months, §54.7), and §37.5 row 5 and
  §54.9 check the module table there; step 2, the cap test's planted entries, failing print, Done when and refs carry
  both; step 1 splits row 5 with FW-07.10, which owns only the SRM lanes; one acceptance item; FW-10.02: the
  working-tree §29.6 CLM use row mints `FCHEM-CLM-ANOMALY-OPEN` for INV-CLM-16's promotion freeze (§11.3), which
  K-PROMO never checked: Inputs and edge BD-159.03 (its open-AN query), step 3 ([U] emitting crate, fail-closed), a
  unit test, a failure row, Done when, one acceptance item; FW-10.11: later-epic list (wording); epic: item 10 still
  called the copied cells "pre-amendment" (cc_f5 M2); items 3, 6, 10, 12, table Delivers and Depends on, and the
  later-epic list follow the cells; others unchanged: .01, .03-.09 against §7.2, §10.5, §37.5 rows 1-4 and §54.6 (no
  plan hunk; 28/30 tail 0.044179 and power 0.812 at p₁ = 0.95 recomputed); P-R4-5 and P-R4-8 stay proposals
- FW-11 (8 children), substantive: FW-11.02: step 3's FCHEM-GYM-PRESEAL-INGEST had no test or failure row; a
  pre-seal-ingest property test and the row added, one acceptance item; FW-11.03: the failure row "G′ at use refused
  for a film" had no test; a censoring property test (planted FCHEM-PROT-THROUGH-TG handled under FW-11.01's frozen
  rule, never dropped silently), one acceptance item; others unchanged: no plan hunk touches row 11, §2 BET-10,
  §15.3-§15.4, §23.4, §37.4, §39.1, §39.7, §39.9, §51.1 KILL-WEDGE-13/KILL-RUNG-08, §54.6 or §54.12 (quotes re-read);
  both are M4 kills, so the amended §54.10 cap row does not apply; Kendall numbers recomputed (null SD 0.2887 at n =
  8, exact P(S ≥ 16) = 0.0305); epic cells equal §56.6 row 11; R4 Question 7's no-edge default stands
- FW-12 (8 children), substantive: FW-12.03: Inputs quoted the pre-amendment cap record; now amended §54.10's row
  verbatim, and step 4, Done when and a cap failure row add its §54.0 rule 7 conclusion and action with KILL-DUR-02
  listed in FW-10.10's branch manifest (§56.7 item 5; [U] default: `Inconclusive`, action `Stop` for DUR3, §9.8
  fallback unchanged), a cap unit test plants a record missing its conclusion or action, and the TRANSITION-IN-WINDOW
  and UNPOWERED-DETECTOR rows gain a unit test, two acceptance items; FW-12.08: step 1's cap disposition carries
  KILL-DUR-02's rule 7 conclusion and action and cites the manifest's other applicable kills from FW-10.10, never
  PASS, one item; failure rows with no test gain one, one item each: FW-12.02 and FW-12.04 (FCHEM-DUR-SERVICE-LIFE),
  FW-12.05 (FCHEM-CLM-MONITOR-UNREGISTERED), FW-12.06 (FCHEM-DUR-PROGNOSIS-NOT-QUALIFIED); epic: cc_f5 M2's cells
  equal §56.6 row 12, but the table (FW-12.03/.04/.08 Delivers) and coverage items 1 and 6 ("the cells above are the
  pre-amendment text") still quoted the old cells, now refreshed, and item 7 adds the amended cap form; others
  unchanged: FW-12.01 and .07 against §53.1-§53.2, §37.5 rows 1-2 and §54.7 (no hunk); §10.2 closed forms recomputed
  (0.9-quantile 3.60, Brier 0.2401 and 0.0001); R4 Question 8's measured-attempt default stands
- FW-13 (7 children), substantive: failure-row codes no test named gain a test, one acceptance item each: FW-13.01 (a
  58-against-59 roster refuses FCHEM-DUR-INSUFFICIENT-UNITS; the late-unit planted defect asserts
  FCHEM-DUR-OUT-OF-HORIZON), FW-13.02 (survival beyond the observed horizon refuses FCHEM-DUR-OUT-OF-HORIZON),
  FW-13.03 (step 4's FCHEM-DUR-INSUFFICIENT-UNITS), FW-13.04 ("lasts 3 years" asserts FCHEM-DUR-SERVICE-LIFE); others
  unchanged: .05-.07 against §37.5 G-WEDGE-06 rows 1-2, §54.8 and §38.8 stage 11 (no hunk); amended §54.10's shorter-H
  clause, which .01, .04 and .06 quote, is unchanged by the cap-row edit (its kill list governs M5/M6 kills, none of
  them FW-13's); §9.6 numbers recomputed (1 − 0.05^(1/n) at n = 10, 30, 58, 59, 12; exact 1/59 0.0779, 1/93 0.049994,
  2/124 0.049900, 3/153 0.049895; P[X ≤ 1] = 0.1991; n ≥ 29 and 299); epic cells equal §56.6 row 13
- FW-14 (10 children), substantive: FW-14.04: Inputs required an admitted DUR3 mapping for every open pair, but
  amended row 14 (cc_f5 H3, FW-14.01) opens a pair on an attempt; such a pair is recorded incomplete (DUR2 with the
  reason) and never counted as DUR3 evidence, with a property test, one acceptance item; FW-14.10: step 4 and Done
  when named only the G-WEDGE-05 exit; under the cap the default is the M4-exit record (§54.10), one item; FW-14.03:
  the A3 FCHEM-CLM-NO-ACQUISITION-COMMITMENT row gains a test, one item; FW-14.09 (wording): Inputs and step 2 still
  read FW-14.01 as recording OPEN-DUR-80 "at the G-WEDGE-05 review" (H3 moved it to "at opening"), and step 3, like
  FW-14.01's Inputs (wording), listed the pre-amendment three kills, now the branch manifest's applicable kills
  (amended §54.10, §56.7); epic: cc_f5's H3 Decomposition edit left a broken line, reflowed; others unchanged: cc_f5's
  H3 edits checked whole (epic cells equal §56.6 row 14; FW-14.01's only edge is FW-12.04, which reaches FW-12.01 and
  .03; title, table row and coverage items 8-9 agree; items 1 and 4 were rewritten in place by cc_f5, not superseded);
  .02, .05-.08 against §9.1, §9.7-§9.8 (G-DUR-80, INV-DUR-80, OPEN-DUR-80), §6.0 rule 4 and §53.1 (no hunk); R4
  Question 9's KILL-DUR-02-fired default stands in FW-14.01 (cod_v3 H2 asks to drop it: Question E-1)
- FW-15 (6 children): unchanged: no working-tree hunk touches row 15, §7.2 A1/A3/A8/A13, §10.1-§10.3, §26.5,
  §27.3-§27.4 (G-GYM-08, G-GYM-81, GF-10, KILL-GYM-02) or §34.3; the §29.6 GYM row's new -SENSITIVITY-NOT-STATISTICAL
  (§27.2) and the CLM use row's -ANOMALY-OPEN govern no FW-15 path; every failure-row code has a test; the n = 2
  Clopper-Pearson interval [0.15811, 1] recomputed; epic cells equal §56.6 row 15; R4's D1P-050 checks (one
  FCHEM-GYM-VOI-GATED default on every physical VOI path, tolerances registered before scoring, per-action release)
  stand, the plan still naming no code for an early physical VOI number
- FW-16 (7 children), wording only: epic: cc_f5 M2's cells equal §56.6 row 16, but the FW-16.04 table row and coverage
  items 9-10 still quoted the old cells ("the cells above are the pre-amendment text"); refreshed; others unchanged:
  children already quote the amended Opens-on (.01) and Closes-on (.04, .07) and §50.2 G-RUNG-50's PD-622 and 1e-12
  rules (.06); no hunk touches §16.4, §16.6-§16.7, §50.2 G-RUNG-50/-51, OPEN-RUNG-50 or UA-50; G-RUNG-51 numbers
  recomputed (no-advection relative L² √(2(1 − e^−6.25)) = 1.41; PD-417 loss 1 − 1/J = 33.3% and 50%; J^(2/3) = 4 at J
  = 8); every failure-row code has a test
- FW-17 (6 children), substantive: FW-17.02: step 1 built "one worker request kind" for the UA-51 evaluation, against
  §43.6 ("Supported scientific operations are declared in versioned, typed capability manifests returned by
  `Describe` ... never a new frame kind"; INV-SUB-06); now one `Describe`-declared capability operation under
  `EvaluateBatch`, Files, Done when and refs follow, a unit test and two failure rows (an operation absent from the
  manifest refuses before evaluation, INV-WK-04, code [U] default `FCHEM-WK-UNSUPPORTED-ASSAY`; a planted 8th frame
  kind fails BD-025's check), one acceptance item; FW-17.01: the "neither route opens" row
  (`FCHEM-PROT-STRAIN-DOMAIN`) had no test, property check added, one item; FW-17.05: step 3's mechanism refusal
  (§50.2 G-PROT-50) and the no-runner row had no test, unit and property tests (the worker-free surrogate stays
  eligible, §56.6 host-dependent rule), one failure row, one item; others unchanged: .03, .04, .06 against §23.5 and
  §50.2 G-PROT-50, §36.4 and row 17 (no plan hunk; round 4's PD-624 edits landed whole, mutant form still [U], Q12);
  epic cells equal row 17; cc_f5 only logged L4 as already applied
- FW-18 (6 children), substantive: FW-18.04: failure row `FCHEM-DUR-TRANSITION-UNDECLARED` had no test in the child;
  a unit test (the drying loss booked with no `Evaporation` transition; §50.2 G-DUR-50's refusal column), one
  acceptance item, and a 122-character gate-table row shortened; others unchanged: .01-.03, .05, .06 against §9.8 and
  §50.2 G-DUR-50 (sealed combined-uncertainty closure, PD-625, PD-153, PD-423), §39.2, §39.7 and row 18, none of which
  has a plan hunk; round 4's D1P-053 edits landed whole (combination rule still [U], Q12); epic cells equal row 18;
  no cc_f5 or cod_f3 edit
- FW-19 (11 children), substantive: FW-19.02: step 4 gave an unknown capability operation
  `FCHEM-WK-FRAME-MALFORMED` (the unknown-request-kind code); now a stable `FCHEM-WK-*` code (INV-WK-04; [U] default
  `FCHEM-WK-UNSUPPORTED-ASSAY`, "Assay outside the worker law set") in step 4, the unit test and failure row; the
  no-runner row split into unqualified host (`FCHEM-SUB-HOST-UNQUALIFIED`, §46.1) and unadmitted worker
  (`FCHEM-WK-NOT-ADMITTED`, §43.4) with planted cases, as cod_v3 M1 asks of FW-19.01; one acceptance item; FW-19.06:
  cc_f5's FW-19.08 text (cod_v2b #35) defers a real film's thinning to this child's e2e, which did not say so; the
  e2e now declares the film's own form or bound, and the "deformation outside the declared bound" row gains a unit
  test (§16.4, App. K), one item; FW-19.08: the same cc_f5 edit reached step 1, a test and item 5 but not the failure
  table, Done when or refs, now carried; two gate-table rows shortened; epic: coverage items 2, 5, 8, 9 still quoted
  the pre-D1P-054 cells cc_f5 replaced, now the current cells with items 14-15 folded in; body items quote §54.5's
  working-tree lanes row (cod_f3 L2; P-R4-2 partly adopted, §20A.5 "whether that kind", §20A.7 and §53.1 unchanged);
  others unchanged: cc_f5's H4 edits to FW-19.01/.02 landed whole (FW-19.01's failure row is cod_v3 M1, left to
  cod_f3); .03-.05, .07, .09-.11 against §20A.2-§20A.7, §43.6, §48.4 and row 19 (no plan hunk); P-L3-1 stands
- FW-20 (7 children), substantive: FW-20.04: failure row `FCHEM-PROT-NO-ADMITTED-RUNG` (an architecture action no
  admitted law consumes, BD-308.05; §26.5) had no test; unit test, one acceptance item; FW-20.02 (wording only): the
  out-of-axes unit test names the failure row's `FCHEM-PROT-OUT-OF-BOX`; others unchanged: cc_f5's M8 edits (epic
  prose, FW-20.06's exemption, unopened-row property test, items 1 and 4 rewritten in place) landed whole and agree
  with §51.0 ("A deadline kill whose required decision has no eligible measurement at its registered date fires its
  named fallback as `UNMEASURED-KILLED`"), §51.1 KILL-RUNG-41 and §54.0 rule 7; the predecessor chain (.02-.05
  acceptance lists and FW-20.06's edge to .05) is cod_v3 M5, left to cod_f3; .01, .03, .05-.07 against §26.3, §31.3
  GF-45, §50.2 G-RUNG-42 (PD-623, the effect/power/units seal) and row 20 (no plan hunk; cells equal row 20);
  KILL-RUNG-41 is an M3 kill outside §54.10's cap
- FW-22 (6 children), substantive: FW-22.04: KILL-RUNG-40's endpoint record carried a disposition and re-open
  trigger only; step 4, a property test, a failure row, Done when and refs now carry §54.0 rule 7's three fields
  (disposition, `Inconclusive` by default, portfolio action quoting §51.1's "investment in that SRP observable or
  product endpoint stops"), one acceptance item; FW-22.02: the no-runner row (`FCHEM-WK-NOT-ADMITTED`) had no test,
  property test (§56.6 host-dependent rule), one item; FW-22.03: step 5's out-of-scope and out-of-axes
  `FCHEM-CLM-ENDPOINT-SCOPE` was tested only for PD-172, property test, one item; others unchanged: .01, .05, .06
  against §20A.6, §50.2 G-RUNG-140, §51.1 KILL-RUNG-40 and row 22 (no plan hunk; the §29.6 CLM and GYM use rows'
  new codes leave `-ENDPOINT-SCOPE` and `-BASELINE-INPUT-LEAK` unchanged); FW-22 owns KILL-RUNG-40's endpoint arm,
  not its M5 transfer arm (row 24, FW-24), and quotes no §54.10 cap row; epic cells equal row 22
- FW-26 (6 children), wording only: epic: cc_f5 M2's cells equal §56.6 row 26, but clause coverage still quoted the
  pre-D1 "the SR3 row open (BD-120)" and called the copied Opens-on cell pre-amendment; now one item on the current
  cell (FW-26.04's engine and gas-phase `Unavailable`), the SR3-row check kept as the children's [U] default (R4 Q15);
  others unchanged: no plan hunk touches row 26, App. I.4 or §50.2 G-CLM-90 (both quotes match); children already
  carry the amended Opens-on; no failure row names a code
- FW-23 (5 children), substantive: FW-23.05: KILL-GYM-40 (r)'s record named the outcome only; step 2, a property
  test, Done when and refs carry §54.0 rule 7's disposition, conclusion (`Inconclusive` by default) and portfolio
  action, one acceptance item; FW-23.01, .02, .03, .04: a failure row each had no test (no eligible family gives
  `UNMEASURED-KILLED`, §51.1; a contaminated cluster excluded, step 3's [U]; `FCHEM-WK-NOT-ADMITTED` under no-runner,
  §56.6; arm (r) reported as a design improvement rejected, §50.2 G-GYM-40), a property test and one item each;
  others unchanged: round 4's joint-seal digest edit (.04) landed whole; §20A.6, §50.2 G-GYM-40 arm (r), §51.1
  KILL-GYM-40, §54.15 and row 23 have no plan hunk; epic cells equal row 23; KILL-GYM-40 (r) is an M3 kill outside
  §54.10's cap
- FW-27 (9 children), substantive: FW-27.01, .03, .05: failure rows `FCHEM-DUR-STRUCTURAL-STATE-UNKNOWN` (and in .01
  `-AGING-UNSEPARATED`) had no test; unit tests (a slot-dependent readout or card transfer with the slot `Unknown`,
  an attribution with the erasure or marker arm withheld; §9.3.1, INV-DUR-60, §29.6), one acceptance item each;
  FW-27.07, .08: the `FCHEM-WK-NOT-ADMITTED` no-runner row had no test; unit tests (live arm `Unavailable`,
  KILL-WK-03; in .08 the card-only prediction still scored), .07's acceptance item 4 now has its test, .08 one
  acceptance item; others unchanged: no plan hunk touches row 27, §9.3.1, §9.8 G-DUR-60/KILL-DUR-60, §23.3
  PROT-AGE-60, §54.5's module sentence, §54.6 or §54.9's structural-relaxation row (all quotes match); epic cells
  equal row 27; FW-27.09's hand-off to FW-10.10 matches FW-10.10's kill list (KILL-DUR-60)
- FW-41 (7 children), substantive: FW-41.02, .03: the working-tree §29.6 CLM use row mints `FCHEM-CLM-ANOMALY-OPEN`
  ("an open AN freezes promotion in its family", INV-CLM-16, §11.3-§11.4), which FW-10.02 step 3 now checks in
  K-PROMO; both live promotions carry it (.02: BD-159.03 input, step 6, unit test, failure row, Done when, refs; .03:
  step 6, unit test, failure row, refs), one acceptance item each; .02 and FW-41.05: the "GR-0 typed refusal" rows and
  the out-of-domain test/arm name `FCHEM-RUNG-OUT-OF-DOMAIN` (INV-RUNG-03, BD-459.02's GR-0 code); FW-41.04: failure
  row `FCHEM-CLM-PERMISSION-EXCEEDED` had no test; unit test, one acceptance item; others unchanged: .01, .06, .07
  against §56.6 row 42, §6.9 G-CLM-71/-72, §7.2 K-PROMO, OPEN-CLM-01, KILL-CLM-02 and OPEN-CLM-70 (no hunk); epic
  cells equal row 42; FW-41.07's hand-off matches FW-10.10 ("coordinates K-PROMO with FW-41")
- FW-42 (6 children), substantive: FW-42.02: the failure row's [U] default (a rejected package stays a gap,
  `FCHEM-GYM-EXTENSION-GAP`) had no test; unit test, one acceptance item; FW-42.04: failure rows
  `FCHEM-GYM-EXTENSION-GAP` (new kernel without an INV-SUB-06 ADR), `FCHEM-PROT-NO-ADMITTED-RUNG` and
  `FCHEM-WK-NOT-ADMITTED` had no test; three unit tests (§37.6, INV-SUB-06, KILL-WK-03), one acceptance item; others
  unchanged: no plan hunk touches row 43, §37.6, §43.6 or §50.2 G-GYM-102 (FW-42.05's quote matches the PD-631/-632
  text); FW-42.01, .03, .05, .06 test every coded row; epic cells equal row 43; R4's FW-42-P2 default stands
- FW-44 (9 children), substantive: FW-44.03: the unresolvable-input row (default `FCHEM-GYM-REPLAY-INCOMPLETE`) had no
  test; unit test, one acceptance item; FW-44.04: the no-runner row `FCHEM-WK-NOT-ADMITTED` had no test; unit test
  (replay `Unavailable`, KILL-WK-03; main-workspace part still replays), one acceptance item; others unchanged: no
  plan hunk touches row 45, §29.7, §50.2 G-GYM-103 (FW-44.08's quote matches; P-R4-7 stays a proposal), OPEN-SUB-03 or
  §33.7; the working-tree §29.6 GYM row keeps the `-REPLAY-INCOMPLETE` gloss FW-44.04 quotes; FW-44.06's §47.3 quote
  matches; epic cells equal row 45
- FW-47 (5 children), substantive: FW-47.03: the unit tests said only "refuses" and "rejected as malformed"; they now
  assert `FCHEM-RUNG-BUDGET` before start (failure rows 1-2; INV-RUNG-62), one acceptance item; FW-47.04: arm (c) with
  no eligible pathway at all was `Underpowered`, which §54.0 rule 7 keeps apart from `Unavailable` (no eligible data
  or host); step 4, a disposition property test, failure row and Done when split them, one superseding acceptance
  item; FW-47.05: step 2's unrun-arm list follows; others unchanged: no plan hunk touches row 37, §18.1, §18.5
  G-RUNG-64/-65, INV-RUNG-62/-63, §50.2's rows or §54.9's SRM-QM row (quotes match; P-R4-10 not adopted, R4 Q22's
  ratio default stands); §18.1 numbers recomputed (0.70 x 6,500 = 4,550 s, 950 s over = 26.4%; 3,600/0.70 = 5,142;
  3,240/0.70 = 4,628; 0.14 x 6,500 = 910 s; 3,240/10 = 324 s, about 2,314 gradients at 0.14 s; RT ln 24.47 = 1.894
  kcal/mol)
- FW-49 (6 children), substantive: FW-49.05: §54.0 rule 5, which its Purpose quotes verbatim, gained the no-data
  paragraph in the live plan (cod_f3 H5: "Each affected phase exit inventories its own candidate's outputs in that
  branch ... Omission of the ceiling on an affected output fails that exit"); the quote is completed, step 1 carries
  the inventory (M4's is FW-10.10's and is cited; M3, M5, M6 [U], default here), with a unit test (planted affected
  output without the ceiling fails, Verified arithmetic exempt), failure row, Done when and refs; step 3's §54.10 cap
  quote matches the amended row verbatim and now names FW-10.10 as the writer of those records and of KILL-RUNG-151's
  M4-exit entry (listed here, never written twice), one acceptance item; FW-49.02: failure row
  `FCHEM-SUB-HOST-UNQUALIFIED` had no test; §37.3 envelope property test, one acceptance item; others unchanged: .01,
  .03, .04, .06 against §41.6 rules 1-6 (the §41.5 hash-input-encoding hunk belongs to BD-004/BD-020/BD-605, not the
  bump procedure), §43 G-WK-02, KILL-WK-02, §0.2 item 7 and §29.6 (no count quoted); FW-10.10 still cites no FW-49
  record (P-R4-8, Question)
- FW-28 (10 children), substantive: FW-28.08: the R∅ comparator-selection text added after round 4 (step 3, a property
  test, item 5) cited a review finding as its source and reached no failure row, log field, Done when or evidence; it
  is now the [U] default it is (§20.4 names R∅ only as "the best in-family single-temperature cards"), with a
  contaminated-selection failure row, `comparator` and `comparator_selection_digest` log fields, a failing print, Done
  when and evidence; its no-runner, no-dataset, out-of-hull and shelved-input rows gain unit tests, one acceptance
  item; FW-28.10: KILL-RUNG-62's decision record named state and status only; step 3, the summary log and Done when
  now carry §54.0 rule 7's conclusion and action and the re-open trigger, one item; failure rows with no test gain
  unit tests: FW-28.01 (no dataset: dated absence record), FW-28.03 (complex, not two-Tg, set
  `FCHEM-PROT-TTS-INVALID`, routed), FW-28.04 (`FCHEM-WK-NOT-ADMITTED`, shelved form), FW-28.09
  (`FCHEM-WK-NOT-ADMITTED`), one item each, and FW-28.02 (no-runner, shelved form; item 4 already named them, no
  item); others unchanged: .05-.07 against §20.4 (GF-61; the evolving-state arms, wetting 0.5 to 0.25 and
  second-network residual 0.1000, stored 0.0100 recomputed), §50.2 G-RUNG-60, §51.1 KILL-RUNG-62, §54.6 and §54.9's
  module row (no plan hunk touches row 28 or these sections; quotes match); KILL-RUNG-62 is an M4 kill outside
  §54.10's cap; epic cells equal row 28
- FW-21 (17 children), substantive: FW-21.03: Purpose and step 5 had dropped §28A.1's "never treating an instantaneous
  passive law as a passive process"; restored, and the evolving-viscoelastic refusal (an untyped "Refused" row) now
  names `FCHEM-GYM-EXTENSION-GAP` (code [U]; default §28A.1's unjustified-operation refusal) in step 5, a unit test,
  the failure table and Done when; FW-21.03, .04: the `FCHEM-WK-NOT-ADMITTED` rows had no test; no-runner unit tests
  (§56.6 host-dependent rows); FW-21.08: `FCHEM-GYM-EXTENSION-GAP` and the mismatched-likelihood copy now asserted by
  a property test (G-GYM-43 (c)); FW-21.11: the `FCHEM-GYM-UNOBSERVABLE` row (PD-188, G-GYM-82 (c)) gains a unit test;
  FW-21.17: §54.0 rule 5's new no-data paragraph (beads D1): every record and log it assembles binds the F3 or RISK-07
  branch record and states the Estimated ceiling for the M3 exit inventory (FW-49.05), with a property test, failure
  line, Done when and refs; one acceptance item each; others unchanged: epic cells equal row 21; .16 already quotes
  §26.6 and G-GYM-511's continuous-set underbound text verbatim (no D1 fix edited FW-21); .01's §54.5 lane
  quote matches the live row (that hunk changes only SRP's 1-D path); the §29.6 IO row's added
  -FORMAT-SUBSET-UNSUPPORTED leaves .14's `FCHEM-IO-VIEW-UNBOUND` unchanged; .05-.07, .09, .10, .12-.15 refusal rows
  each tested
- FW-29 (11 children), substantive: FW-29.01: the §16.8/§23.3 PROT-DSC-60 minima edit reached Purpose, a unit test and
  items 1 and 5 but not Done when ("≥ 2 fitted after holding one out", the missed count named), the failure table
  (short-panel row, its [U] `Underpowered` default) or evidence; now carried; failure rows
  `FCHEM-PROT-SUPERCOOL-UNMODELLED` and no panel gain unit tests; a review id in Purpose replaced by "beads D1"; one
  acceptance item; FW-29.09: amended §16.8's "The fixture qualifies only the separating behaviour: a live integrity
  claim still needs independently eligible measured orthogonal evidence" (items 5-6) had no test, failure row or Done
  when, and the log lacked `capsule_state` and `sampled_volume`; a fixture-only unit test, a failure row, Done when
  and two log fields added, and PD-421's test now names `FCHEM-PROT-CAPSULE-INTEGRITY`, one item; FW-29.11:
  KILL-RUNG-61's decision record (kernel, S17, S20) named state and status only; step 3, the summary log and Done when
  carry §54.0 rule 7's conclusion and action and the re-open trigger, one item; failure rows with no test gain unit
  tests, one item each: FW-29.02 (`FCHEM-ID-MISSING-AXIS`), FW-29.04 (`FCHEM-PROT-SUPERCOOL-UNMODELLED`,
  `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, the single-variant refusal, fewer than three fractions, no panel),
  FW-29.05 (interface resistance in bulk k, the prescribed-history `FCHEM-RUNG-OUT-OF-DOMAIN`, shelved input),
  FW-29.07 (`FCHEM-RUNG-OUT-OF-DOMAIN` not scored, no sub-panel, step 5's `NotApplicable`), FW-29.08 (single-variant
  claim before resolution), FW-29.10 (phase state from a DSC peak alone, missing extension); FW-29.03 (wording): its
  `FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED` row points to FW-29.04's test; others unchanged: FW-29.06 against §16.8's
  recalescence DERIVATION (X(60 s) = 0.6321, 0.5713, 0.3199 and the 1.98 factor recomputed by RK4) and G-RUNG-61's
  thermal-coupling arms; KILL-RUNG-61 and the §54.9 module row quotes match; no plan hunk touches row 29 beyond
  §16.8's Data sentence and GF-75 text, both carried; epic cells equal row 29
- FW-30 (11 children), substantive: FW-30.09: the parent clause and Purpose still quoted the pre-amendment Work cell
  and §16.9 G-RUNG-62 row (`Indeterminate`) and called it plan residue, though both now read `Unavailable`,
  `Underpowered` or `CriterionNotMet`; now the current text; the pre-access registration rule written after round 4
  (`Pending` before the cut, `OperationallyBlocked` at it) is not plan text and is marked the [U] fail-closed default
  (§16.9 and §50.2 seal the thresholds before any holdout opens and preregister the adequacy check, but name no
  outcome for an unregistered design; the cut is the M4 exit); Done when folded into one paragraph (its added
  sentences followed the rch clause); item 2's late-seal case gains a unit test, the pair log `disposition`,
  `conclusion` and `registered`, one acceptance item; FW-30.11: that rule reached step 2 and item 2 only; a failure
  row, the summary log and Done when carry it, step 2's "full-history energy balance" is now the current cell, and one
  superseding item restates item 2, whose two sentences ran together; FW-30.10: the FW-30.09 input and a unit test
  carry the `Pending`/`OperationallyBlocked` outcome and its reason into the module record, never firing the kill, one
  item; FW-30.07: round 4's adequacy-check seal was missing from Done when and had no test; Done when, a unit test and
  a failure row carry it, and the `FCHEM-PROT-NO-ADHESION-LAW` and holdout-before-seal rows gain tests, one item;
  FW-30.01, .08: failure rows with no test (`FCHEM-PROT-OUT-OF-BOX` unnamed and `FCHEM-WK-NOT-ADMITTED`; no-runner and
  no data) gain unit tests, one item each; epic (wording): Decomposition rows and coverage for FW-30.03 and .09 quoted
  "the full-history energy balance" and "scoped disposition" (not plan text) after the row-30 cells were copied in;
  now the current cell, two bullets merged, an over-width line fixed; FW-30.03 (wording): its parent-clause cell quote
  updated; others unchanged: .02, .04-.06 against §16.9 (limits; GF-74's works and the 0.233916 = 8.2% gap recomputed;
  √2 = 1.414 and 2^(3/2) = 2.828), §50.2 G-RUNG-62, App. K PD-626 (both mutants) and PD-420, App. F UA-60; no other
  plan hunk touches row 30's sources; epic cells equal row 30
- FW-24 (13 children), substantive: FW-24.10: FW-10.10 now reads the G-RUNG-40 transfer arm's M4 interim disposition
  directly from this child (§56.6 rows 10 and 24), but step 6 handed it only to FW-24.13, which cannot close before
  the M5 final; the interim record is now written under `docs/delivery/`, bound to the M4 exit candidate's revision
  and cited by digest while the child stays open (reason stated when pending or `Unavailable`; no-data branch binding
  with the Estimated ceiling, §54.0 rule 5); step 7 quotes the amended §54.10 cap row verbatim ("among them ... the
  branch manifest, §56.7, lists each applicable one") and hands the cap-state record to FW-10.10 (§56.7 item 5); four
  failure rows (interim `PASS`, cap, pre-seal access, `FCHEM-WK-NOT-ADMITTED`) had no test: property tests, a
  `record_kind` log field, failure rows, Done when, evidence and refs; FW-24.13: Delivers quoted row 24's Closes-on
  without the transfer arm's "(scored by the M5 exit; KILL-RUNG-40's transfer arm decided there; beads D1)"; the
  transfer bullet routes the interim record to FW-10.10 with no wait on this close-out and cites FW-24.10's cap-state
  record, writing no second entry; new step 6 carries §54.0 rule 5's no-data binding for the M4 exit inventory (beads
  D1); two property tests, two failure rows, Done when and refs; FW-24.04, .06: untested `FCHEM-GYM-EXTENSION-GAP` and
  `FCHEM-WK-NOT-ADMITTED` rows gain property tests; one acceptance item each; epic (wording): clause coverage still
  said "the cells above predate" the D1P-058 amendment after the current row 24 cells were copied in; the amended
  clauses are folded into the Opens-on and Closes-on items and the table's FW-24.10 row names the interim and
  cap-state records; others unchanged: .01-.03, .05, .07-.09, .11, .12 against row 24, §50.2
  G-GYM-40/-43/-46/-510/-511 and G-ID-40, §26.6 (.07 carries the grid-restricted witness value and continuous-set
  underbound), §28A.1 and §54.6 (no plan hunk); the [U] defaults for an arm scored before the cap and for the flagship
  arm set stand; the whole-epic edges stand
- FW-25 (15 children), substantive: FW-25.05, .07, .11: the unset effect, power or false-transfer bound state
  (`Pending` before the cut, `OperationallyBlocked` at it, never `CriterionNotMet`, which §54.0 rule 7 keeps for a
  measured failure against the registered criterion) was in step 1, a unit test and acceptance item 4 but missing from
  the failure table and Done when; both now carry it, and each [U] default cites §54.0 rule 7; FW-25.06: the
  `FCHEM-CLM-PROXY-TRANSFER` row (PD-395's refusal, built here) had no test in this child: a unit test, and the
  OPEN-OWN-10 pooling-refusal test names its [U] default code; one acceptance item; FW-25.15: §54.0 rule 5's new
  no-data paragraph (beads D1): every close-out record and log binds the F3 or RISK-07 branch record and states the
  Estimated ceiling for the M5 and M6 exit inventories (FW-49.05), with a property test, failure row, Done when, refs
  and one acceptance item; epic (wording): clause-coverage item 10 still said the Closes-on cell predated the
  G-GYM-510 multi-task amendment after row 25's current cells were copied in; others unchanged: .01-.04, .08-.10,
  .12-.14 against row 25, §50.2 G-GYM-42/-44/-45/-510 and G-CLM-40, §28A.1, App. K PD-260/-266/-395/-459 and PD-148
  (no plan hunk touches them); the children's Parent lines keep the epic's older title wording (cosmetic; left)
- FW-36 (10 children), substantive: FW-36.10: FW-02.01 now requires the complete joint G-RUNG-05 record with FW-36's
  members (§17.6; §50.2 "No SR3 slot opens"); FW-36's side agreed in substance but said only "any new member fails";
  step 4, a completeness property test, a failure row, log fields (`members_present`, `joint_complete`) and Done when
  now state that a joint record lacking an applicable member, or with one pending or failed, is incomplete, never
  `PASS`, and opens no SR3 slot, W3 and W1 included, one acceptance item; step 4 also flags [U; P-J-1] that FW-01.14
  cites FW-36's members "when FW-36 closes", which under FW-36.09's M4 wait (P-R4-5 default) holds row 2's slots past
  the M4 exit; others unchanged: .01-.08 against §17.1-§17.7, §18.5 G-RUNG-64 (amended ratio rule carried), §48.5
  CG2-60/-61, §48.6 CG3-60/-61 and §50.2 G-RUNG-05 (no plan hunk; the §15 hunk's `dangling_fraction` is named by no
  child); .09's KILL-RUNG-150 and §54.9 recorder-rule quotes match the live plan, which leaves P-R4-5 open; FW-10.10
  cites FW-36 when it closes; epic cells equal row 36; §54.0 rule 5's no-data binding governs none of FW-36's
  known-answer and timing records (.09's data-absent path is already `UNMEASURED-KILLED`)
- FW-38 (12 children), substantive: FW-38.10: the missing-tolerance fix (step 2, failure table, Done when, acceptance)
  had not reached step 1, the tests or E2E; step 1 records `Unavailable` when eligible held-out series are missing (as
  Done when says), step 2 blocks holdout access as well as scoring, unit tests add the no-host case and assert
  `Pending` then a dated `OperationallyBlocked` with the data unopened, E2E covers both unmeasured paths
  (`tolerance_registered`, `test_disposition` logged), one acceptance item; FW-38.11: "Preserve the applicable M4
  fallback" left open how KILL-GYM-150 is decided when only the tolerance is missing; [U] default: G-GYM-60's virtual
  arm never reached `CriterionMet` (§50.2: "Mode stays measured-ingest only"), so the kill is `UNMEASURED-KILLED` with
  status `OperationallyBlocked` (§54.6 "decided: measured, or `UNMEASURED-KILLED`"; §56.7 item 5), the virtual mode
  shelved, never `MEASURED-MISS` or `Continue`; the cut-to-recorder test, a failure row, Done when, one acceptance
  item (item 1's rewritten run-on "where a kill fired FW-38.10's ..." left as written); FW-38.12: step 2, step 3, Done
  when and the failure table allowed only a scored or `Unavailable` virtual arm; they now carry the
  `OperationallyBlocked` record, never `PASS`; new step 6 carries §54.0 rule 5's no-data binding (beads D1) for its
  records and the comfort, envelope and robust-front outputs it cites (FW-49.05 inventories the M3 exit), with a
  property test, failure row, Done when, refs, one superseding acceptance item; FW-38.01, .12 (wording): the Opens-on
  quote carried "/ D1P-062" inside the cell text; epic (wording): coverage item 6 still quoted the pre-D1 Opens-on
  after M2's copy, so item 11's amended text is folded into it; others unchanged: .02-.09 against §26.4, §26.6 (its
  G-GYM-511 continuous-set hunk touches no FW-38 text; .05's sampled-set default agrees with it), §30.5, §36, §38.10,
  §50.2 G-GYM-60/-61/-62 and §51.1 KILL-GYM-150-152 (no hunk); the epic's cells equal the comfort-mode row, so P-R4-11
  is settled by M2; §54.9's recorder rule is unchanged, so P-R4-5 stays open
- FW-10 recheck after cod_f3 (11 children), substantive: FW-10.10: cod_f3's interim-transfer and no-data text landed,
  but step 6 closed two code spans with "»", the rewritten acceptance item 2 runs two sentences together, two failure
  rows exceeded 118, and the M4 no-data inventory sat only in step 6, one e2e line and Done when; step 6 now quotes
  §54.0 rule 5's no-data paragraph verbatim, Inputs cite BD-123 (D-003) and BD-124 (G-DATA-18) as the branch records,
  with a unit test (a planted affected journey receipt, passport, `--json` artefact, alert, gate record or log line
  without the Estimated ceiling fails; Verified exact arithmetic not flagged), a failure row ("fails that exit"),
  per-output logging and failing print, Done when and one acceptance item (also superseding item 2's run-on);
  later-epic Inputs cite FW-49.06's M4 bundle, no edge (§56.6 row 49 closes on "Each exit record"; FW-49.06 step 3
  already hands it here; P-R4-8's body option, no plan change); FW-10.11 (wording): later-epic list follows; epic
  (wording): sources add §52.1–§52.2 and row 49, later-epic list, body items carry the interim read and the inventory;
  others unchanged: this round's FW-10.02, .10, .11 and epic edits present (cap producers, KILL-RUNG-151,
  `FCHEM-CLM-ANOMALY-OPEN`); the dropped "FW-24.13 hands the M4 interim disposition" is superseded by the direct
  interim read (no plan text names that hand-off); items 1 and 2 rewritten in place left (no plan conflict)
- FW-14 recheck after cod_f3 (10 children), substantive: FW-14.04: under FW-14.01's new rule a pair whose KILL-DUR-02
  fired or whose holdout failed may be open; Inputs and a planted property case keep its DUR3 evidence incomplete and
  never counted (§9.8 fallback: "no DUR3 `AccelerationMapping` for the affected endpoint and family; DUR2 only where
  admitted"), and the incomplete-pair case gains its failure row; epic: coverage item 9 still kept a fired pair closed
  (R4 Q9's [U] default), now follows FW-14.01, and the body item names FW-14.04; FW-14.01 (wording): the over-width
  KILL-DUR-02 failure row shortened, a failed-holdout row added for its planted test, ragged Inputs, step 3 and
  property paragraphs reflowed; others unchanged: the FW-14.01 edit landed whole (Inputs, step 3, property tests,
  failure row, Done when; items 1, 2 and 4 rewritten in place, item 4's "; Once" capital left) and follows row 14's
  Opens-on ("admission attempted", no KILL-DUR-02 veto); this round's FW-14.01, .03, .04, .09, .10 edits present;
  FW-14.09 unchanged (its ruling needs FW-14.08's gate on FW-14.06's package, incomplete for a fired pair)
- FW-48 (8 children), substantive: FW-48.05: the dispatch-authorization fix (step 2's [U] default, the unit test, two
  failure rows, evidence and a rewritten item 1, with §47.7's split: missing, unverified or wrong-principal
  `FCHEM-SUB-PRINCIPAL-DENIED`; expired, replayed or widened `FCHEM-SUB-CAPABILITY-STALE`) had not reached Done when
  ("attempts run only through DSR and rch"), the property or E2E tests, or the outside-runner failure row ("Refused
  (default [U])"); Done when now carries the verified, once-consumed authorization and both codes, a property test
  asserts each nonce is consumed at most once, durably, before any attempt effect (a replay after a restart refuses
  `FCHEM-SUB-CAPABILITY-STALE`), E2E refuses a replayed nonce and a caller-written attestation and logs
  `dispatch_auth` and `nonce_consumed`, and the outside-runner row names `FCHEM-SUB-PRINCIPAL-DENIED`; Inputs, refs
  and a new edge name BD-608 (an ancestor through BD-180), whose capability records the default uses (§56.4: "bound to
  principal, action, artifact or campaign, scope, expiry and query digest, with nonces whose use is recorded in the
  durable store"); step 2's 169-character line reflowed; one acceptance item; epic (wording): the table names the
  edge; others unchanged: .01-.04, .06-.08 against §17.7, §46.2, §46.8 (`ResumableStudy` row and G-SUB-102, no hunk),
  §47.3, §50.2 G-SUB-102 and OPEN-OWN-02's default; §46.8 still does not say when the restart reference is declared,
  so P-R4-9 stays open and .04 and .07 keep their [U] default; .08's exit-record [U] stays; §54.0 rule 5's no-data
  binding governs no campaign execution record
- FW-19 recheck after cod_f3 (11 children), substantive: FW-19.01: the split no-runner refusals (unqualified host
  `FCHEM-SUB-HOST-UNQUALIFIED`, §46.1; qualified runner with the worker unadmitted `FCHEM-WK-NOT-ADMITTED`, §43.4 and
  §56.6's host-dependent rows) reached the failure table, property test and acceptance item 2 (rewritten in place, two
  sentences run together) but not step 5 or Done when, and both new rows were over 118 (185, 150) with bare codes;
  step 5 and Done when now carry the split, the rows are shortened with code spans, the stale "the epic quotes the
  earlier cell" and a review tag are dropped, the property paragraph is reflowed, and one acceptance item supersedes
  item 2's run-on; FW-19.02 (wording): the same stale clause dropped; others unchanged: this round's FW-19.02, .06,
  .08 and epic edits present; the "worker-backed claims refuse `FCHEM-WK-NOT-ADMITTED`" rows of .05-.07 and .10 quote
  §56.6's host-dependent rule and agree with the split; epic coverage items 8-9 hold
- FW-20 recheck after cod_f3 (7 children), substantive: FW-20.02–.05: the unopened-row receipt (dated `not opened`, or
  `G-RUNG-42 not run` in .05, bound to FW-20.01's record, listing the deferred scientific arms, no comparison or PASS)
  reached Inputs, Done when, evidence and the rewritten acceptance lists but no test or failure row; each gains a
  planted property test with its §56.0 log object and a failure row; the over-width opening-precondition bullets are
  reflowed and the "On the opened branch, Every/The/Each" glitches repaired (.05's Done when now leads with the opened
  branch); FW-20.05: two over-width PD-623 gate rows shortened; FW-20.06: Done when and evidence now carry the
  unopened path its property test and item 4 state; others unchanged: this round's FW-20.02 (`FCHEM-PROT-OUT-OF-BOX`)
  and FW-20.04 (`FCHEM-PROT-NO-ADMITTED-RUNG`) edits present; the in-place acceptance rewrites keep the measured
  interface resistance, both PD-623 forms and the effect, power and units seal (R4's superseding item folded into
  items 1–2; no plan conflict); FW-20.06's edge to .05 and the epic's exemption agree with §51.0 ("A deadline kill
  whose required decision has no eligible measurement at its registered date fires its named fallback as
  `UNMEASURED-KILLED`"); FW-20.07 left as is (Question)

## Summary

All 49 families were reviewed: 40 changed in substance, FW-16 and FW-26 in wording only, and FW-07, FW-15, FW-39,
FW-40, FW-43, FW-45 and FW-46 stand unchanged. So this was not a steady-state round. 142 children and 19 epics carry
an `R5 cc_p9` note, and 121 acceptance items were appended (some supersede a stale item, which each names). Two edges
were added: FW-10.02 → BD-159.03 (`fc-fw-10-2oy7.2` → `fc-bd-159-xeae.3`), the open-anomaly query K-PROMO now checks
for `FCHEM-CLM-ANOMALY-OPEN`, and FW-48.05 → BD-608 (`fc-bd-608-der`), the capability records its dispatch
authorization uses. No child was created, no label added, no edge removed, no status changed and `--force` was never
passed. Epic edits leave every Phase, Work, Opens-on and Closes-on cell as written.

Order and concurrent writers. The 12 families neither cc_f5 input names went first. cc_f5 passed at 20:15, and all its
forward writes were already in round 4's commit `3f46a99`. A second fixer, cod_f3 (applying
`D1_PROPOSALS_RECHECK_cod_v3.md`), started during this round and wrote the plan and forward issues. The families it
or cod_v3 named that had not started (FW-21, FW-24, FW-25, FW-28 to FW-30, FW-36, FW-38, FW-48) waited for its PASS
line (21:13). Of the families already polished, it wrote FW-10.10, FW-14.01, FW-19.01 and FW-20.02 to .06. Each of
those four families has a second, "recheck after cod_f3" line: this round's earlier edits were all still present,
and cod_f3's edits were reviewed whole.

What the round found, by kind:
- **Fixer edits that reached one place only.** cc_f5's and cod_f3's fixes often changed one step or one acceptance
  item but not the failure table, tests, Done when, log fields or siblings. Examples: FW-02.01's full G-RUNG-05
  record, FW-06.07's obligation digest, FW-08.08's unfunded close, FW-19.01's host/worker refusal split, FW-25.05/.07/
  .11's unset-bound state, FW-28.08, FW-29.01, FW-30.09/.11, FW-34.07 (whose step 2 still ended "unset = miss"),
  FW-38.10 and FW-48.05. All carried through.
- **Epics after cc_f5's M2.** The epics' cells now equal their §56.6 rows, but the Decomposition tables and clause
  coverage of FW-01, FW-02, FW-04, FW-08, FW-12, FW-16, FW-19, FW-26, FW-30 and FW-38 still quoted the old cells or
  called the copied cells "pre-amendment". Refreshed. This settles P-R4-11.
- **The amended §54.10 cap row.** It now names `KILL-GYM-494`, `KILL-RUNG-495` and KILL-RUNG-40's transfer arm, adds
  each kill's §54.0 rule 7 conclusion and action, and defers the list to the branch manifest (§56.7). Cap producers
  quote it verbatim and hand cap-state records to FW-10.10: FW-12.03, FW-24.10, FW-31.06, FW-32.10, FW-33.08 and
  FW-34.09, the last two new. FW-10.10 names each producer and writes a never-opened row's entry itself from the
  manifest.
- **KILL-RUNG-151 under OPEN-OWN-08's default.** FW-37 had given OPEN-OWN-08 a "default 36 months", but its default
  sets no horizon, and M5 needs a 36-month ruling (§54.7). The kill now falls due at the M4 exit, and FW-10.10 cites
  FW-37.10's entry.
- **§54.0 rule 5's new no-data inventory** (cod_f3's plan edit). It is carried at M4 by FW-10.10, which takes BD-123
  and BD-124 as inputs, and by the close-outs FW-21.17, FW-24.13, FW-25.15 and FW-38.12 and by FW-49.05.
- **Failure rows no test asserted.** In most changed families, failure-table codes or dispositions had no unit or
  property test that named them; each now has one (the families' lines name them).
- **P-R4-8 settled by its body option.** FW-10.10 now cites FW-49.06's M4 bundle, with no edge (§56.6 row 49 closes
  on "Each exit record").

Review-finding ids still stand as provenance tags inside 16 forward issues, mostly in cc_f5's text: FW-02.01,
FW-06.07, .08, FW-08.08, FW-10, FW-10.10, FW-14, FW-14.01, FW-19.08, FW-20, FW-20.06, FW-29.09, FW-34.03, .07,
FW-38.10 and FW-48.05. Each marks the source of a [U] default, so they were left; the lead may normalize them to plan
cites.

## Proposals

Each is a plan defect; its default stands in the beads until the proposals cycle rules. The lane letter is in
brackets.
- **P-R5-1 [A-1] No branch-manifest writer for the 24-month cap.** §54.10 now says "the branch manifest, §56.7, lists
  each applicable one". But §56.7 item 5 names manifest writers only for other branches ("BD-016 for a G-WK-00
  failure, BD-082 for a measured G-WK-01 miss, BD-143 for the D-003 freeze …"). Add a named writer for the OPEN-OWN-08
  cap branch to that sentence. Default: each cap record goes to FW-10.10, which checks it against the manifest's list.
- **P-R5-2 [D-1] §54.6's M4 kill list omits KILL-RUNG-151.** Change "(KILL-RUNG-60…62, KILL-DUR-60, -61,
  KILL-RUNG-150, KILL-GYM-150…152) decided" to "(KILL-RUNG-60…62, KILL-DUR-60, -61, KILL-RUNG-150, KILL-GYM-150…152,
  and KILL-RUNG-151 when OPEN-OWN-08 makes this the last exit) decided".
- **P-R5-3 [F-1] "Request kind" residue after D1P-054 (the rest of P-R4-2).** §54.5 now reads "Describe-declared
  capability operation (§43.6; no new frame kind)". Still old:
  - §20A.5 "whether that kind is added is OPEN-RUNG-40" → "whether that `Describe`-declared capability operation is
    added (§43.6; no new frame kind) is OPEN-RUNG-40";
  - §20A.7 "| **OPEN-RUNG-40** | One new worker request kind for the 1-D path." → "One `Describe`-declared capability
    operation for the 1-D path (§43.6, INV-SUB-06; no new frame kind).";
  - §53.1 OPEN-RUNG-40's resolution "the ratchet count (≤ 12)": recheck against the current count.
- **P-R5-4 [I-1] An unregistered design or adequacy check has no plan consequence.** In §50.2 G-RUNG-62, after "sealed
  before the holdout opens (§16.9)", add "; a design or adequacy check not registered at access blocks access and
  scoring (`Pending` before the M4 exit, `OperationallyBlocked` at it; §54.0 rule 7)". Add the same clause to §16.9's
  Gates bullet. FW-25 and FW-30.09 to .11 use this rule as a [U] default.
- **P-R5-5 [I-2] FW-28.08's R∅ selection rule has no plan text.** In §20.4's KILL-RUNG-62 row, after "(R∅ for this
  slot)", add "(chosen by a statistic predeclared on the discovery-side temperatures only, sealed before any held-out
  access)".
- **P-R5-6 [J-1] SR3 slots slip past M4.** FW-36.10 waits on FW-36.09, which closes only at the M4 exit (P-R4-5's
  default). FW-01.14 cites FW-36's members "when FW-36 closes", and FW-02.01 waits on FW-01.14. So row 2's M3 SR3
  slots (G-WEDGE-03 row 1) cannot open before M4. Two fixes:
  - (a) P-R4-5 option (a), with the plan changes P-R4-5 names;
  - (b) a bead-only fix with no plan change: FW-01.14 cites the member records of FW-36.02, .03, .04, .07 and .08,
    which close at M3.

  Default: wait as written (fail-closed).

Round-4 proposals still open: P-R4-1, P-R4-3 to P-R4-7, P-R4-9 and P-R4-10, and round 3's P-L3-1 and P-L3-2 (stale
"row at line N" pointers in every epic's first paragraph, which are import text). Settled this round: P-R4-2 in part
(§54.5, by cod_f3; the rest is P-R5-3), P-R4-8 (FW-10.10's body cites FW-49.06) and P-R4-11 (cc_f5's M2). Lane B's
FW-10.10 citation of FW-37 was made by lane D.

## Questions for the lead

Each carries the fail-closed default used.
1. **Which exit is "the last exit OPEN-OWN-08 sets" while its default governs?** The default sets no horizon. Default:
   the M4 exit (M5 needs a 36-month ruling, §54.7), for FW-37.10, .11 and FW-10.10.
2. **A forward row that opens before the M4 exit under the cap** (round 4's Question 16, now also reaching
   KILL-GYM-494 and KILL-RUNG-495; FW-33, FW-34). Default: a completed measured arm goes to FW-10.10 with its
   measured outcome; never `MEASURED-MISS` without a measured miss.
3. **FW-34.01: does a cap-killed G-RUNG-40 transfer arm count as "scored"?** Default: no. Nothing opens, and FW-34.09
   writes KILL-RUNG-495's cap record.
4. **FW-25's M5/M6 kills under the cap** (KILL-GYM-510's multi-task arm and the BET-46, -48 and -550 falsifiers).
   Default: FW-10.10's branch manifest decides and enters them; no FW-25 edit, and a removed gate is never `PASS`.
5. **KILL-DUR-02's portfolio action under the cap** (FW-12.03). Default: conclusion `Inconclusive`, action `Stop` for
   DUR3, §9.8's fallback unchanged ([U]).
6. **"The cut" in the `Pending` / `OperationallyBlocked` rule** (FW-25, FW-30.09 to .11). Default: the M4 exit
   (KILL-RUNG-60's date).
7. **Who carries §54.0 rule 5's no-data inventory at the M3, M5 and M6 exits**, whose exit-record beads are minted
   only at the exit? Default: each row's close-out inventories its own outputs (FW-21.17, FW-24.13, FW-25.15,
   FW-38.12); FW-49.05's phase review assembles them ([U]); at M4, FW-10.10 assembles them.
8. **The refusal code for an undeclared capability operation** (FW-17.02, FW-19.02). Default:
   `FCHEM-WK-UNSUPPORTED-ASSAY` ([U]); `FCHEM-WK-FRAME-MALFORMED` stays the code for an unknown request kind.
9. **Which crate emits `FCHEM-CLM-ANOMALY-OPEN` at K-PROMO** (FW-10.02, FW-41.02, .03)? Default: K-PROMO refuses
   with it whenever BD-159.03's query reports an open AN.
10. **FW-21.03's evolving-viscoelastic refusal** (§28A.1 names no code). Default: `FCHEM-GYM-EXTENSION-GAP` ([U]).
11. **How FW-24.10's M4 interim transfer record is bound to the M4 exit candidate.** Default: a record bound to the
    candidate's revision and cited by digest; its path is [U].
12. **FW-38.11: KILL-GYM-150 when only the tolerance was never registered.** Default: `UNMEASURED-KILLED`, status
    `OperationallyBlocked`, virtual mode shelved; never `MEASURED-MISS` or `Continue` (§50.2 G-GYM-60, §54.6, §56.7
    item 5).
13. **FW-47.04 arm (c) with fewer than three pathways.** Default: one or two pathways is `Underpowered`, none is
    `Unavailable`, and neither is ever `PASS`.
14. **FW-20.07 on a row that never opens.** The epic exempts only FW-20.01 to .06 from the opening rule. Default:
    FW-20.07 stays under it, so the epic stays open while the row is unopened.
15. **FW-08.08 item 6's "expiry".** Default: the month-24 seal date.
16. **FW-29.01: a panel short of a §23.3 count.** Default (round 4's): the affected arm is `Underpowered`, never a
    pass.
17. **FW-23.02: the exclusion rule for a contaminated cluster.** Default: excluded and recorded, never silently kept
    (a test now pins it).
18. **Acceptance lists rewritten in place by the fixers.** This hit FW-08.08 items 1, 2, 5 and 6; FW-10.10 item 5;
    FW-14.01 items 1 and 4; and FW-38.11 item 1. Default: left as written where the plan agrees. A superseding item
    was appended where one ran two sentences together: FW-10.10 item 2, FW-19.01 item 2, FW-30.11 item 2. FW-14.01
    item 4 ("; Once") and FW-38.11 item 1 (a run-on) still read awkwardly; their meaning is unaffected.

Round 4's other Questions keep their defaults, except Question 9, which cod_v3 H2 overtakes (cod_f3 applied it): a
pair whose KILL-DUR-02 fired may still open, and its DUR3 evidence is never counted (FW-14.01, FW-14.04).

## Checks

Run at 21:50, after every lane's last write:
- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  - `VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics,
    children and their edges follow DECOMPOSE_BRIEF.md`;
  - issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41;
  - plan: 258 beads, 693 edges; br: 3052 issues, 693 blocks edges between BD issues.
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`:
  - `258 beads; 258 pass; 0 still skeletons; 0 with problems`;
  - hierarchy: `307 of 258 plan beads decomposed; 2704 children; 0 with problems`.
- `br dep cycles --json`: `"count":0`.
- Width: no prose line over 118 characters was added to any forward issue (table rows and `# ` titles excepted), and
  no line of this log is over 118.

PASS BEADS R5 cc_p9 DONE
