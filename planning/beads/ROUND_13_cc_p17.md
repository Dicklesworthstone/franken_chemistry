# FrankenChemistry forward beads — round 13 (cc_p17)

Partition `planning/beads/partitions/R13_cc_p17.txt`: the 49 forward-epic families FW-01–FW-49 (49 epics, 428
children).

## Method

- **Snapshot.** At the start of the round, `.beads/issues.jsonl` was copied (477 FW issues). The only FW issues that
  differ from `HEAD` are the 20 that round 12 (cc_p15) wrote, so no other agent had touched the partition since then.
  The plan SHA-256 was `770f663a312ed513f0eb80b44ecd6e4bc1c143e344951b7c4856c6cef1a1b27b`.
- **Epic cells and tables (mechanical, all 49 families).**
  - Every epic's Phase, Work, Work packages, Opens-on and Closes-on cells equal its §56.6 row after whitespace
    normalisation, and each header cites the right row.
  - Every Decomposition table lists exactly the family's children. Each row's Depends-on cell equals the child's
    blocks edges.
  - FW-39–FW-44 tables give each child's title up to its colon, a consistent short form, not a mismatch.
  - Every `FCHEM-*` code and registered ID in the partition appears in the plan. Four tokens fail to match: family
    names (`G-GYM` rows, the `G-PROT` ratchet, `PROT-AGE` segments) and FW-01's title, which the importer cut at
    "CG4-0" (titles are not editable).
- **Checklist (`PRP1_AMENDMENT_CHECKLIST.md`).** The three PRP cycle 1 rules were checked against the plan's live
  text:
  - §48.2's conformance entry ("one entry per gate arm or rule, naming its id, its planted defect where it has one,
    and its test names, written by the bead that runs that arm");
  - §56.0 rule 3's property-test duties;
  - §54.0 rule 7's kill-record action.

  The sweep marked 159 children as gate-arm or record children. Only FW-01, FW-03 and FW-07 wrote any conformance
  entry. The sweep also flagged 27 property tests and every child that records a kill. Each hit was judged in
  context, family by family, and each family's round-12 line was read only after that judgment.
- **Entry form.** It follows round 12's lane-3 form (cc_p16):
  - a design step quoting live §48.2;
  - the entry in the crate under test's `CONTRACT.md` `## Conformance tests`, naming the gate id, its planted defects
    and the child's test names;
  - a local read-back test, with `xtask check-contracts` checking headings only (§44.5);
  - a Done-when clause, an evidence item and one `Adds to item 1` acceptance item.

  Arms that only replay another bead's arms, record children and `xtask` arms take no entry.
- **Workers.** Two forks of this session each took half the partition (FW-01–FW-24 and FW-25–FW-49) under the same
  rules. Family lines are appended in the order the families finished.

## Family log

- FW-25 substantive: §48.2 as amended (beads PRP) has the bead that runs an arm write its conformance entry; no
  arm child did, and each had only a [U] test path and a `docs/delivery/` record. Now each writes its entry, with a
  local read-back test, Done when, evidence and one item:
  - FW-25.03 (G-GYM-42 physical, PD-260), .07 (G-GYM-44, PD-395) and .08 (G-GYM-510's A09 arm, no registered PD),
    all in `fchem-gym`;
  - .05 (G-CLM-40's planted analyses, `fchem-claim`);
  - .09 (G-GYM-45 physical, PD-266) and .11–.12 (the longitudinal arms, PD-459), in `fchem-vv`;
  - .13 (G-IO-40 on the new views, PD-148, `fchem-cli`).
  FW-25.14 now records KILL-PORT-40's portfolio action per lane from its §51.1 fallback (`Shelve` when it fires,
  `Continue` when the lane graduates; §54.0 rule 7), with a validator test, a log field and one item. Checked §50.2
  (G-GYM-42/44/45/510, G-CLM-40, G-IO-40), §51.1 KILL-PORT-40, §28A.1–§28A.2 and §54.0 rule 7. R12's points stand.
- FW-01 substantive: live §48.2 has the bead that runs an arm write its entry (id, planted defect, test names).
  FW-01.04 (CG1-05, PD-23), .05 (CG2-03, PD-25/26), .10 (OpenMM parity, PD-169, PD-61), .11 (CG3-09 MD part), .12
  (CG5-05 MD part) and .13 (CGX-03 MD part) wrote none; .03, .06, .08 and .09 wrote theirs without test names or a
  read-back. All ten now carry the lane-3 step, entry with test names, local read-back test, Done-when clause,
  evidence and one acceptance item. FW-01.06's pause-step property already states its generator and count duty
  (§56.0 rule 3); FW-01.02 and .14 cite BD-068's KILL-WEDGE-10 record. Checked §17.1, §48.5–§48.10, §50.2 G-RUNG-05.
- FW-02 substantive: FW-02.03 (W3) and .05 (W1) run G-RUNG-06's per-slot arm, whose owners are `fchem-claim` and
  the rung crate (§50.2), with PD-184 (and PD-151 on W3) failing on the slot record, but wrote no §48.2 entry. Each
  now writes it in `fchem-rung-md` with a local read-back test, Done when, evidence and one item, as FW-07.03 does
  for `fchem-rung-qm`. FW-02.06 runs no gate arm (an advisory pilot; its claims check is `xtask`'s). FW-02.04
  already records KILL-RUNG-07's action (`Shelve` or `Continue`, §54.0 rule 7). Checked §12.5, §17.4, §17.7, §50.2.
- FW-26 substantive: FW-26.05 runs G-CLM-90's two planted arms, but it named its labeller only as a [U] home and wrote
  no entry. Under amended §48.2 it now writes the G-CLM-90 entry in `fchem-gym`, §50.2's owner crate: no registered
  PD, App. I.4's planted defect as arms (a) and (b), and its test names wherever the [U] home puts them. A local
  read-back test, Done when, evidence and one item go with it, and the `crate:fchem-gym` label was added. Wording
  only: the epic's clause-coverage line of 180 columns was reflowed. Checked §50.2 G-CLM-90, App. I.4 and §56.6
  row 26. R12's points stand.
- FW-27 substantive: the G-DUR-60 arm children wrote no §48.2 entry. Each now writes or extends its entry (no
  registered PD; the plant named instead), with a local read-back test, Done when, evidence and one item:
  - FW-27.03 (arm (b), the erasure-ignoring provider) and .04 (arm (d), the single-cause attributor and the
    `FCHEM-DUR-AGING-UNSEPARATED` refusal arms), in `fchem-durability`;
  - .06 (arm (c), the aging-time-blind card) and .08 (the measured held-out arm, with the preseal-ingest plant), in
    the fitter's crate, `fchem-protocol` by FW-27.05's default. Both gained a `crate:fchem-protocol` label.
  FW-27.09's KILL-DUR-60 decision record (handed to FW-10.10, as R12 settled) named no portfolio action. It now
  records `Shelve` from the §51.1 fallback when the kill fires and `Continue` when it does not (§54.0 rule 7), with
  one item. Checked §9.8, §50.2 G-DUR-60, §51.1 KILL-DUR-60 and §54.0 rule 7.
- FW-03 substantive (§48.2 live entry rule): FW-03.05 (G-ID-07 graph arms, PD-63, `fchem-molgraph`) and .06
  (BigSMILES in `fchem-polymer`, SD-tag in `fchem-io` when open) wrote entries without test names or a read-back;
  each now writes them in a design step with a local read-back test, Done when, evidence and one item. FW-03.02
  (PROT-PERM-01) and .03 (its binding) run G-PROT-03's PD-442 arm and now extend BD-152.09's `fchem-protocol` entry.
  FW-03.01's G-PROT-02 check is an `xtask` lint (§50.2 owner `xtask`): no entry. FW-03.06's random-SDF property
  gets a [U] count default of 200 (§56.0 rule 3). Checked §23.2–§23.3, §50.1 G-ID-07, §50.2, §51.1 KILL-PORT-03.
- FW-01 addendum: a second FW-01.06 write gives its random-pause property a [U] default generator and count (a seeded
  PRNG, 200 cases), which §56.0 rule 3 requires the test to state; the FW-01 line's "already states" is superseded.
- FW-28 substantive: the G-RUNG-60 arm children wrote no §48.2 entry. Each now writes or extends its `fchem-laws`
  entry, with a local read-back test, Done when, evidence and one item:
  - FW-28.06: the fixture arms (GF-61; the single-master-curve and negative-weight plants have no registered PD);
  - .07: the evolving-state arms (PD-426 and the scalar-ν_e provider);
  - .08: the measured held-out arm (the contaminated-selection plant).
  FW-28.10's KILL-RUNG-62 decision record named the portfolio-action field but not its value. It now records
  `Shelve` when the kill fires (the provider kept as tooling with its gates) and `Continue` when it does not
  (§54.0 rule 7), with one item. Checked §20.4, §50.2 G-RUNG-60, §51.1 KILL-RUNG-62 and §54.0 rule 7.
- FW-04 substantive: FW-04.02's planted-truth property over synthetic worlds drawn from each card named no generator,
  count or seed; it now states a seeded generator with a [U] count default of 200 worlds per card, logs the seed in
  `inputs` and prints a failing world's seed, with one item (§56.0 rule 3). No child runs a gate arm: PD-438 and
  PD-188 are G-GYM-82's (§27.4), reused locally, and the journeys cite crate arms. KILL-WEDGE-05 is only cited.
  Checked §27.4, §36.7, §38.7, §39.6, §40.2 and §56.6 row 4. R12's FW-04.04 point stands.
- FW-05 substantive: G-DUR-02's arms (b) and (c) are judged by FW-05.04's envelope ("Seeded fixtures stay as
  code-path checks; the envelope is the gate", §48.2), which wrote no entry. FW-05.04 now writes both in
  `fchem-durability` (the missed-switch and always-flag mutants, no registered PD; its and FW-05.02/.03's test
  names) with a local read-back, Done when, evidence and one item. FW-05.02 and .03's seeds come from FW-05.01's
  frozen list (count and seed logged), so §56.0 rule 3 holds. Checked §9.4–§9.8, §48.2, §48.10 and §50.2 G-DUR-02.
- FW-29 substantive: the G-RUNG-61 arm children wrote no §48.2 entry. Each now writes or extends its
  `fchem-rung-meso` entry, with a local read-back test, Done when, evidence and one item:
  - FW-29.04: the measured size-fraction and hold-protocol arm;
  - .06: the M3 thermal-coupling arm (PD-427);
  - .07: the measured S17 demonstration, in §50.2's owner crate, with the `crate:fchem-rung-meso` label added;
  - .10: the S20 joint-fit and identifiability arms.
  FW-29.11's KILL-RUNG-61 decision record named the portfolio-action field but not its value. It now records
  `Shelve` for a fired kill or a shelved extension and `Continue` when nothing fires (§54.0 rule 7), with one item.
  Checked §16.8, §50.2 G-RUNG-61, §51.1 KILL-RUNG-61 and §54.0 rule 7.
- FW-30 substantive: the six G-RUNG-62 arm children wrote no §48.2 entry. Each now writes or extends its
  `fchem-rung-meso` entry, with a local read-back test, Done when, evidence and one item:
  - FW-30.02: limits (PD-626 and step 3's mutants);
  - .03: energy (PD-626);
  - .04: GF-74 (PD-420);
  - .05: synthetic equal-G′; .08: M4 transfer; .09: measured discrimination (tack-by-modulus plants, no registered
    PD).
  FW-30.10 recorded `Continue` for an unfired KILL-RUNG-60 but no action for a fired one. It now records `Shelve`
  from the §51.1 fallback (the lane shelved with its record; §54.0 rule 7), with one item. FW-30.11 only cites the
  record. Checked §16.9, §50.2 G-RUNG-62, §51.1 KILL-RUNG-60 and §54.0 rule 7.
- FW-06 substantive: FW-06.02 and .03 run G-CLM-01's ordinal and magnitude arms (PD-620) in `fchem-arena` (§50.2)
  and wrote no §48.2 entry; each now does, with a local read-back test, Done when, evidence and one item. FW-06.07
  reruns BD-157's G-GYM-09 arm tests with the live fingerprint, so the entry stays BD-157's. Under §54.0 rule 7,
  FW-06.05 (KILL-GYM-01) and .09 (KILL-WEDGE-07) recorded the three fields but no action: each now records `Stop`
  when fired (their §51.1 fallbacks name no re-entry) and `Continue` otherwise, with a record check and one item.
  FW-06.09's polymer-order permutation test now names a seeded generator, a [U] count of 200, the seed in `inputs`
  and the failing seed (§56.0 rule 3). Checked §25.7–§25.8, §27.3, §50.2, §51.1 and §54.0 rules 3 and 7; R12 holds.
- FW-31 substantive: the G-RUNG-492 arm children wrote no §48.2 entry. Each now writes or extends its
  `fchem-rung-meso` entry, with a local read-back test, Done when, evidence and one item:
  - FW-31.02: the Stefan arm (PD-429);
  - .03: the drained, undrained and debond-mode arms (PD-627);
  - .05: the measured wet-panel arm (the PD-429 provider and the tack-by-modulus null).
  FW-31.06 named `Continue` for an unfired KILL-RUNG-492 but no action for a fired one or the cap-state record. It
  now records `Shelve` from the §51.1 fallback (the branch shelved with its record, the dry lane's gates kept; §54.0
  rule 7), with one item. FW-31.07 only cites the record, as R12 found. Checked §16.9, §50.2 G-RUNG-492, §51.1
  KILL-RUNG-492, §54.0 rule 7 and §54.10.
- FW-07 substantive (§48.2 live entry rule): FW-07.03 (G-RUNG-06, PD-184, `fchem-rung-qm`), .05 (`fchem-rung-cg`),
  .06 (G-RUNG-12 and G-RUNG-06 once `fchem-rung-mlip` exists) and .07 (G-RUNG-06 and G-RUNG-61's scalar-reduction
  arm, `fchem-rung-phasefield`) wrote entries without test names (and .07 without planted defects). Each now writes
  them in a design step, with a local read-back test, Done when, evidence and one item. FW-07.08's step 6 already
  named PD-418, the clamped mutant and test names; it gains the read-back test and items. FW-07.02's G-RUNG-08 test
  runs in a probe (no crate, no `CONTRACT.md`) and records KILL-RUNG-05's action (`Shelve` or `Continue`). FW-07.01
  records KILL-PORT-01's fallback ("lane stopped"). Checked §18.1–§18.4, §16.8, §50.2 and §51.1; R12's point holds.
- FW-32 substantive: the G-DUR-493 arm children wrote no §48.2 entry. Each now writes or extends its
  `fchem-durability` entry, with a local read-back test, Done when, evidence and one item:
  - FW-32.06: the reproduction, depth-profile and thickness arms (PD-428);
  - .07: the cross-regime refusal and buffer arms (PD-628 and the total-acid law);
  - .09: the measured arm (PD-428's planted direction).
  FW-32.10 named `Continue` for an unfired KILL-DUR-493 but no action for a fired one or the cap-state record. It now
  records `Shelve` from the §51.1 fallback (the provider shelved with its record, the regime map a diagnostic;
  §54.0 rule 7), with one item. FW-32.11 only cites the record, as R12 found. Checked §9.8, §39.3, §50.2
  G-DUR-493, §51.1 KILL-DUR-493, §54.0 rule 7 and §54.10.
- FW-08 substantive: FW-08.04 runs G-DATA-96 (owner `fchem-protocol`, §50.1) on the first real DMA and DSC files,
  with its three planted mismatches, and wrote no entry. It now extends BD-558's entry with its test names, with a
  local read-back test, Done when, evidence and one item. The other children seal, score and record (no gate arm,
  no kill, no random property). Checked §34.3, §35.1–§35.5, §50.1 and §56.6 row 8; R12 had no FW-08 point.
- FW-09 unchanged: FW-09.03's planted 10-coupon cohort is §56.6 row 9's qualification check, and it reads
  G-CLM-05's planted refusals rather than running a G-CLM-05 arm (FW-10.05 runs the gate), so no §48.2 entry is
  due. No child records a kill (FW-09.05 applies FW-06.08's KILL-CLM-02 record) and no property draws random inputs.
  Checked §10.4–§10.5, §34.6, §50.2 (G-CLM-05), §51.1 KILL-CLM-02 and §56.6 row 9.
- FW-33 substantive: the G-GYM-494 arm children wrote no §48.2 entry. Each now writes or extends its `fchem-gym`
  entry, with a local read-back test, Done when, evidence and one item:
  - FW-33.05: the first demonstration (PD-630, both forms);
  - .06: the M4 synthetic arm (PD-630, PD-635, PD-636);
  - .07: the M5 physical arm (the late-sealed-intervention plant).
  FW-33.08 described the shelving and the pass without naming the portfolio action. It now records `Shelve` when
  KILL-GYM-494 fires, the cap-state record included, and `Continue` on a pass (§54.0 rule 7), with one item. R12's
  KILL-PORT-40 boundary holds. Checked §28A.1, §50.2 G-GYM-494, §51.1 KILL-GYM-494, App. K (PD-635, PD-636) and
  §54.10.
- FW-10 substantive: FW-10.04 (G-CLM-04's K-PROMO arm: forgeries L2–L7, the ν_e anchor, L12's planted reuses)
  and .05 (G-CLM-05's planted refusals) run arms in `fchem-admit`, their §50.2 owner, and wrote no §48.2 entry; each
  now does, with a local read-back test, Done when, evidence and one item. FW-10.07–.09 check G-WEDGE-04 rows (exit
  records, no entry); FW-10.09 checks kill classes, not a kill's action; FW-10.10's actions stand. Checked §6.9,
  §7.7, §10.5, §37.5, §50.2 and §54.6. R12's FW-10.10 point holds.
- FW-34 substantive: the G-RUNG-495 arm children wrote no §48.2 entry. Each now writes or extends its
  `fchem-process` entry, with a local read-back test, Done when, evidence and one item:
  - FW-34.03: the M4 synthetic arm (GF-76's mean-fitted uniform model);
  - .07: the M5 measured and control arms (the accepted-material controller), with the `crate:fchem-process` label
    added as the crate under test.
  FW-34.08 now records `Stop` when KILL-GYM-05 fires (its §51 fallback reduces the annex with no re-entry criteria)
  and `Continue` otherwise. FW-34.09 now records `Shelve` when KILL-RUNG-495 fires (the controller shelved), cap
  state included, and `Continue` otherwise. One item each (§54.0 rule 7). FW-34.05, .06 and .10 only cite the
  kills. Checked §20A.5, §20A.7, §50.2 G-RUNG-495, §51 KILL-GYM-05, §51.1 KILL-RUNG-495 and §54.0 rule 7.
- FW-11 wording only: FW-11.05 (KILL-WEDGE-13) and .06 (KILL-RUNG-08) gave their portfolio action as an
  unregistered-policy [U] with a fail-closed default. They now cite §54.0 rule 7 as amended: the §51.1 fallback is
  the policy, `Stop` when fired (neither fallback names re-entry criteria) and `Continue` otherwise. The actions and
  tests are unchanged. FW-11.06 step 4's [U] (mixed measured and missing families count as `UNMEASURED-KILLED`)
  stays: the plan does not settle it and the default fails closed (E036). Checked §15.4, §40.5, §51.1 and §54.0 rule
  7; R12 had no point here.
- FW-12 substantive: FW-12.06 recorded the continuous KILL-WEDGE-05 check at the M5 exit with no §54.0 rule 7
  fields. It now records them, `Continue` when not fired (a fired kill keeps its §51.1 fallback and blocks the
  close), with a planted-record test and one item. FW-12.03 reruns G-DUR-02 arms (a) and (c), whose entries the M2
  bead and FW-05.04 write, and states KILL-DUR-02's `Stop` for DUR3. FW-12.05 and .06 check G-WEDGE-05 rows and
  replay G-DUR-80 (e): records and replays, so no §48.2 entry. FW-12.08 takes KILL-PORT-100 from BD-311's
  scorecards. Checked §9.5, §9.8, §37.5, §51.1, §54.0 rule 7 and §54.10. R12's BD-139.05 point holds.
- FW-35 substantive: FW-35.03 (G-DUR-61 arm (c)) wrote no §48.2 entry. It now writes or extends the
  `fchem-durability` entry for arm (c) and PD-629's three planted arms, with a local read-back test, Done when,
  evidence and one item. FW-35.06 hands the KILL-DUR-61 decision to FW-10.10, which records it (§54.9 recorder rule),
  so it is unchanged, as R12 settled. Checked §9.8, §50.2 G-DUR-61 and §51.1 KILL-DUR-61. Separately, the
  conformance Files line I added in 21 earlier children (FW-27.03 to FW-32.09) sat unbulleted under a bulleted
  list. Each is now its own list item (wording only, one write each).
- FW-36 substantive: the five gate children wrote no §48.2 entry. Each now writes or extends its `fchem-rung-md`
  entry, with a local read-back test, Done when, evidence and one item:
  - FW-36.02: G-VV-CG2-60 (PD-169);
  - .03: G-VV-CG2-61 (PD-167, PD-168, PD-545);
  - .04: G-VV-CG3-60 (PD-167, PD-168);
  - .07: G-VV-CG3-61 (PD-415, PD-416 and the planted builders);
  - .08: G-RUNG-64's SR3 arm (the planted over-cap and guessed-count jobs).
  Under §56.0 rule 3, three random properties now state a seeded generator, a [U] count (default 200; no sibling
  default), the seed in `inputs` and a failing-case seed print, each with one item: FW-36.01 (INV-RUNG-61), .03
  (detailed balance) and .05 (INV-RUNG-64 and relabelling). FW-36.09 and .10 leave KILL-RUNG-150 to FW-10.10
  (§54.9 recorder rule), as R12 settled. Checked §17.6, §17.7, §18.5, §48.5, §48.6, §50.2 G-RUNG-05 and G-RUNG-64,
  and App. K.
- FW-13 substantive: §54.8 checks KILL-RUNG-151 at the M6 exit at the latest (month 36, §51.1), but FW-13.06
  cited it "when FW-37 closes" with a "later epic's kill not yet decided" row. It now cites FW-37.10's decision or,
  with none at the exit revision, records `UNMEASURED-KILLED`, `Unavailable`, `Inconclusive`, `Shelve` (the module
  shelved with its harness). KILL-PORT-100 now carries BD-311.07's mapped action, with a planted-record test, failure
  row, Done when and one item; the epic summary matches. FW-13.03 runs G-DUR-04's physical arm in `fchem-durability`
  and now writes its §48.2 entry with a read-back test. Its metamorphic test uses fixed cases, so no seed is due.
  Checked §9.6, §9.8, §18.5, §51.1, §54.0 rules 6–7 and §54.8. R12's roster point holds.
- FW-14 substantive: FW-14.08 runs the OPEN-DUR-80 amendment's own admission gate through `fchem-admit` with a
  sealed planted defect, and wrote no §48.2 entry. Where the gate runs it now writes one (the id and planted defect
  from FW-14.07's draft), with a read-back test, Done when, evidence and one item. Its G-DUR-80 and KILL-WEDGE-05
  reruns replay BD-504's arms. FW-14.07's [U] asks whether the amendment changes KILL-WEDGE-05, not a kill's
  action; FW-14.09 cites FW-10.10's capped record. Checked §6.0 rule 4, §9.1, §9.8, §48.2, §51.1 and §56.6 row 14;
  R12's §53.1 point holds. Also FW-07.06: this round's conditional step read ", Write"; a second write fixed it.
- FW-15 unchanged: FW-15.01 reads G-GYM-81 and G-GYM-08 from BD-503's and BD-162's records. KILL-GYM-02 falls due
  in months 9–12 on G-GYM-08's record, so FW-15.01 lists each firing and its fallback (fixed purchase ladders, no
  deployed policy), and writes no kill record of its own. FW-15.02's random-world property already states its
  seeded generator, a [U] count of 200 and the seed (§56.0 rule 3). FW-15.03's rehearsal comparisons belong to no
  gate arm, so no §48.2 entry is due. Checked §26.5, §27.4, §51.1 KILL-GYM-02 and §56.6 row 15; R12 holds.
- FW-37 substantive: four gate children wrote no §48.2 entry. Each now writes or extends its `fchem-rung-md`
  entry, with a local read-back test, Done when, evidence and one item:
  - FW-37.06: the G-RUNG-66 free-energy arms (the non-overlapping windows);
  - .07: the G-RUNG-66 rate arms (PD-419 and the coarse-step clock);
  - .08: the G-RUNG-66 committor arm (the orthogonal coordinate);
  - .09: G-RUNG-06's rare-event slots (PD-184 and the planted attempts), with a [U] test-file default.
  The .06 and .07 `fchem-rung-qm` arms extend `fchem-rung-qm`'s entry once its host is admitted. FW-37.10 now records
  `Shelve` when KILL-RUNG-151 fires (the module shelved with its harness) and `Continue` otherwise (§54.0 rule 7).
  FW-37.01's reuse property now states a seeded generator, a [U] count (default 200; no sibling default), the seed
  in `inputs` and a failing-case seed print (§56.0 rule 3). Each has one item. FW-37.02 and .11 only cite the kill.
  Checked §18.5, §50.2 G-RUNG-66 and G-RUNG-06, §51.1 KILL-RUNG-151, App. K (GF-73, PD-419) and §54.0 rule 7.
- FW-16 substantive: FW-16.04 (G-RUNG-51's moving-domain arm, PD-417) and .06 (G-RUNG-50's coupled-transport arm,
  PD-150, PD-410, PD-417, PD-622) run arms in `fchem-rung-meso`, their §50.2 owner, and wrote no §48.2 entry; each
  now does, with a read-back test, Done when, evidence and one item. FW-16.02 and .06 already state the seeded
  sampler property (200 states, seed in `inputs`, failing seed); each gains its missing acceptance item (§56.0 rule
  3; wording only for .02). Checked §16.6, §16.7, §43.6, §50.2 and §56.6 row 16; R12's control-verb point holds.
- FW-38 substantive: five gate children wrote no §48.2 entry. Each now writes or extends its `fchem-gym` entry,
  with a local read-back test, Done when, evidence and one item:
  - FW-38.03: G-GYM-60's M3 arms;
  - .06: G-GYM-61, whose robust-front arms also extend `fchem-arena`'s entry;
  - .08: G-GYM-62 arm (a);
  - .09: arm (b) (PD-437);
  - .10: G-GYM-60's virtual arm.
  FW-38.08's coverage property already stated its seeded replicates, count and missed seeds. It now also logs the
  replicate seed in `inputs` (§56.0 rule 3), with a second item. FW-38.11 hands the KILL-GYM-150/151/152 decisions
  to FW-10.10 (§54.9 recorder rule): unchanged. Checked §26.6, §38.10, §50.2 G-GYM-60, -61 and -62, and App. K.
- FW-17 substantive: FW-17.03 runs G-PROT-50's GF-57 arm (PD-624) and .05 its high-strain arm (PD-223, PD-157) in
  `fchem-protocol` (§50.2 owner), and neither wrote a §48.2 entry. Each now does, .03 where GF-57 runs on the
  finite-strain owner, with a read-back test, Done when, evidence and one item. FW-17.04's random-request property
  already meets §56.0 rule 3 (R10). No child records a kill; KILL-WK-03 is cited as `Unavailable`. Checked §23.5,
  §36.4, §50.2 (G-PROT-50) and §56.6 row 17; R12 had no point here.
- FW-18 substantive: FW-18.04 (G-DUR-50 measured arm (a), PD-153) and .05 (arm (b), PD-625) run the M3
  measured-card arms in `fchem-durability`, their §50.2 owner, and wrote no §48.2 entry. Each now does, with a
  read-back test, Done when, evidence and one item. FW-18.03's seeded pure-transfer property already stated its
  generator, [U] count, `inputs` seed and failing seed; it gains its acceptance item (§56.0 rule 3; wording only).
  Checked §9.8 (G-DUR-50), §50.2 and §56.6 row 18; R12 had no point here.
- FW-39 substantive: FW-39.06 (G-CLM-71's selection arm per bound family) wrote no §48.2 entry. It now writes or
  extends the `fchem-claim` entry (PD-170, PD-121), with a local read-back test, Done when, evidence and one item.
  Under §56.0 rule 3, four properties now state a seeded generator and a [U] count (default 200; no sibling default),
  log the seed in `inputs` and print a failing case's seed, each with one item:
  - FW-39.02: route (b) coverage, which printed no seed;
  - .03, .04 and .05: the bound invariances, which logged `seed` but named no generator or count.
  No kill in the family. Checked §6.9 G-CLM-71 and OPEN-CLM-70, §50.2 and App. K (PD-121, PD-170).
- FW-40 substantive: FW-40.06 (G-CLM-74 on journey receipts) wrote no §48.2 entry. It now writes or extends the
  `fchem-arena` entry (PD-178 and the bare-label receipt), with a local read-back test, Done when, evidence and one
  item. Under §56.0 rule 3, the random nested-set properties in FW-40.04 and FW-40.06 now state a seeded generator
  and a [U] count (default 200; no sibling default), log the seed in `inputs` and print a failing case's seed, each
  with one item. No kill in the family. Checked §11.3, §11.4 G-CLM-74, §50.2 and App. K (PD-178).
- FW-19 substantive: FW-19.08 (G-RUNG-491's `UniformTSpatialSpecies` arm, PD-634) and .09 (G-RUNG-41 on the new
  spatial routes, PD-140, PD-141) run arms in `fchem-process`, their §50.2 owner, and wrote no §48.2 entry. Each
  now does, with a read-back test, Done when, evidence and one item. FW-19.09's 0-D reruns (PD-424, PD-425) stay
  BD-302/BD-303's. FW-19.10 rescores G-RUNG-40 with BD-306's sealed decision function and BD-307's planted defects
  (a scored record), so no entry. FW-19.03 and .07's seeded properties meet §56.0 rule 3 (R10). Checked §20A.2,
  §20A.6, §20A.7, §50.2 and §56.6 row 19; R12 had no point here.
- FW-41 substantive: the two live gate children wrote no §48.2 entry. Each now writes or extends its `fchem-admit`
  entry, with a local read-back test, Done when, evidence and one item:
  - FW-41.05: G-CLM-72's live arm (PD-172);
  - .06: G-CLM-71's live arm (PD-170, PD-121, the unselected-scoring mutant).
  Under §56.0 rule 3, four random properties now state a seeded generator and a [U] count, log the seed in `inputs`
  and print a failing case's seed, each with one item: FW-41.02, .03 and .05 (default 200; no sibling default), and
  .06, which reruns BD-451.03's property with BD-451.03's generator and count. No kill in the family. Checked §6.7,
  §6.9 G-CLM-71 and G-CLM-72, §50.2 and App. K (PD-121, PD-170, PD-172).
- FW-20 substantive: FW-20.05 runs G-RUNG-42's sealed comparison (PD-623, both forms) in `fchem-arena` and wrote
  no §48.2 entry; where the row opens it now does, with a read-back test, Done when, evidence and one item. FW-20.06
  recorded KILL-RUNG-41's action "by the registered decision policy", but none is registered. Its §51.1 fallback is
  now the policy (§54.0 rule 7): `Stop` on a miss or an unmeasured kill (no re-entry criteria named), `Continue` on
  `CriterionMet`, with a record test and one item. Checked §26.3, §31.3, §50.2, §51.1 KILL-RUNG-41 and §56.6 row 20;
  R12 had no point here.
- FW-42 substantive: FW-42.05 (G-GYM-102's level-2 arm) wrote no §48.2 entry. It now writes or extends the
  `fchem-gym` entry (PD-631's cases), with a local read-back test, Done when, evidence and one item. Under §56.0
  rule 3, the random properties in FW-42.02 (package completeness) and .04 (the declared numerical properties) now
  state a seeded generator and a [U] count (default 200; no sibling default), log the seed in `inputs` and print a
  failing case's seed, each with one item. No kill in the family. Checked §37.6 G-GYM-102, §45.5, §50.2 (PD-631)
  and §56.0 rule 3.
- FW-43 substantive: the three G-GYM-102 sensitivity gate children wrote no §48.2 entry. Each now writes or
  extends its `fchem-gym` entry, with a local read-back test, Done when, evidence and one item:
  - FW-43.04: the analytic fixture (PD-632);
  - .06: A01's decision arm, and .08: A03/SRP's (the unequal-budget plant; no PD minted).
  The duality properties in FW-43.03, .05 and .07 already meet §56.0 rule 3 (R10 agy_p5). No kill in the family.
  Checked §37.6 G-GYM-102, §28A.1, §50.2 and App. K (PD-632).
- FW-21 substantive: eight gate children ran §50.2 arms with test paths "[U]" and no §48.2 entry: FW-21.07
  (G-GYM-43 arm (a), PD-315/437/316/263, `fchem-gym`), .08 (arm (c) drift battery with PD-410, `fchem-ir`), .10
  (G-GYM-41, PD-261/262, `fchem-arena`), .12 (G-GYM-42 synthetic, PD-260), .13 (G-GYM-46 inputs, PD-147), .14
  (G-IO-40, PD-148, `fchem-cli`), .15 (G-GYM-510 synthetic) and .16 (G-GYM-511 synthetic, PD-482/436). Each now writes
  its entry, with a read-back test, Done when, evidence and one item. FW-21.02, .13 and .14's seeded properties gain
  their acceptance items (§56.0 rule 3). FW-21.05 cites KILL-GYM-02; FW-21.14's KILL-PORT-40 shelving is stated.
  Checked §26.6, §27.4, §28A.1, §50.2 and §56.6 row 21.
- FW-44 substantive: FW-44.08 (G-GYM-103's capsule battery) wrote no §48.2 entry. It now writes or extends the
  `fchem-gym` entry (PD-633's four cases), with a local read-back test, Done when, evidence and one item. The random
  properties in FW-44.04 to .07 already meet §56.0 rule 3 (R10 agy_p5). No kill in the family. Checked §29.7
  G-GYM-103, §50.2 and App. K (PD-633).
- FW-22 substantive: FW-22.03 (G-RUNG-140's endpoint-risk arm, PD-172) and .04 (its utility arm, PD-220 and
  PD-221) run the M3 arms in `fchem-arena` and wrote no §48.2 entry; each now does, with a read-back test, Done when,
  evidence and one item. FW-22.04 gave KILL-RUNG-40's endpoint action "by the registered decision policy", but none
  is registered. It now records `Stop` from the §51.1 fallback (§54.0 rule 7), re-opened by a new route-varied set,
  as BD-307.08 records the observable arms; the record test and a second item cover it. Checked §20A.6, §25.5,
  §50.2, §51.1 KILL-RUNG-40 and §56.6 row 22. R12's no-eligible-endpoint point holds.
- FW-45 substantive: four gate children wrote no §48.2 entry. Each now writes or extends its `fchem-gym` entry,
  with a local read-back test, Done when, evidence and one item:
  - FW-45.05 (PD-448) and .06 (PD-448 rerun, plus the planted G-DUR-50 receipts): G-GYM-530's M3 and M4 arms;
  - .09 (PD-449, the double-counting update and the firewall planner) and .10 (PD-449 rerun): G-GYM-531's.
  FW-45.11, which decides KILL-GYM-530 and -531, named no portfolio action. It now records `Stop` when a kill fires:
  each §51.1 fallback reverts the planner mode and keeps records for audit, with no re-entry criteria and no §54.9
  row. It records `Continue` otherwise (§54.0 rule 7), with one item. The random properties in FW-45.02 and .03
  already meet §56.0 rule 3. Checked §23.1, §24.3, §50.2 G-GYM-530 and G-GYM-531, §51.1, §54.9 and App. K (PD-448,
  PD-449).
- FW-46 substantive: four gate children wrote no §48.2 entry. Each now writes or extends its `fchem-vv` entry,
  with a local read-back test, Done when, evidence and one item:
  - FW-46.05 and .06: G-GYM-532's M3 and M4 arms (the stale-grant and full-rerun mutants);
  - .11 and .12: G-GYM-533's M3 and M4 arms (the three planted violations).
  .06 and .12 gain the `crate:fchem-vv` label, for the reused suite's crate. FW-46.13 now records `Stop` when
  KILL-GYM-532 or -533 fires (each §51.1 fallback narrows to a read-only or core-maintainer form with no re-entry
  criteria) and `Continue` otherwise (§54.0 rule 7), with one item. Checked §29.7, §37.6, §50.2 G-GYM-532 and
  G-GYM-533, and §51.1.
- FW-23 substantive: FW-23.04 scores G-GYM-40 arm (r) in `fchem-gym` with three planted checks and wrote no §48.2
  entry; on the measured branch it now does, with a read-back test, Done when, evidence and one item. FW-23.05
  recorded KILL-GYM-40 (r)'s action "chosen by the registered decision policy", but none is registered. Its §51.1
  fallback is now the policy (§54.0 rule 7): `Continue` on a pass, `Stop` when fired (no re-entry criteria named).
  The record test and one item cover it. Checked §25.7, §51.1 KILL-GYM-40, §54.0 rule 7, §54.15 and §56.6 row 23.
  R12's no-run-chain point holds.
- FW-47 substantive: the two gate children wrote no §48.2 entry. Each now writes or extends its entry, with a
  local read-back test, Done when, evidence and one item:
  - FW-47.02: G-RUNG-65's SRM-QM arm, in `fchem-durability` beside BD-146's M2 arms (arms (a)–(d)'s plants);
  - .04: G-RUNG-64's SRM-QM preflight arms, in `fchem-rung-qm` (the 4,550 s pathway and guessed-count budget).
  FW-47.01 only reads KILL-RUNG-05's disposition from FW-07.02, so it is unchanged. Checked §18.1, §18.5
  G-RUNG-64 and G-RUNG-65, §50.2 and App. E.15.
- FW-48 substantive: the two G-SUB-102 gate children wrote no §48.2 entry. Each now writes or extends the
  `fchem-runtime` entry beside BD-602's pre-ruling arm, with a local read-back test, Done when, evidence and one
  item:
  - FW-48.06: the scaled-down campaign arm (the budget-reset mutants);
  - .07: the multiday restart arm (no planted defect; its negative case is the unqualified host).
  The random properties in FW-48.03 to .05 already meet §56.0 rule 3. No kill in the family. Checked §46.8 and §50.1
  G-SUB-102.
- FW-49 substantive: FW-49.01's G-WK-02 arm takes no §48.2 entry: it is a quarterly measurement record, and the
  union checker and its tests are BD-173's. Its KILL-WK-02 record named no portfolio action. It now records `Stop`
  for in-process migration when the kill fires (the §51.1 fallback keeps the worker permanent) and `Continue`
  otherwise, with one item. FW-49.05's phase review now names the actions of the kills it records, with one item:
  KILL-PORT-03 `Stop` (non-flagship `fchem-io` extensions frozen) and KILL-PORT-100 `Shelve` (its fallback names
  each target task's re-entry route and budget), each `Continue` when unfired. The M4 cap kills stay FW-10.10's.
  Checked §43.4, §51.1 (KILL-WK-02, KILL-PORT-03, KILL-PORT-100), §54.0 rules 5–7 and §54.10.
- FW-24 substantive: ten gate children named test files "[U: name; default ...]" but wrote no §48.2 entry: FW-24.02
  (PD-457 validator), .03 (G-GYM-40 arm (p)), .04 and .05 (G-GYM-43 arm (b), X01 with PD-410), .06 and .07 (G-GYM-510
  and -511 flagship arms; PD-482, PD-436), .09 (G-ID-40, PD-264, `fchem-formulation`), .10 (G-RUNG-40 transfer,
  PD-220/221), .11 (G-GYM-46, PD-147/268) and .12 (G-GYM-45, PD-266). Each now does, flagship arms where they run,
  with a read-back test, Done when, evidence and one item. FW-24.10's "rule 7 action" for KILL-RUNG-40's transfer arm
  is now `Stop` when fired, `Continue` on a pass (as BD-307.08). FW-24.13 now records `Stop` for KILL-GYM-40 (p), -510
  and -511 and `Shelve` for KILL-PORT-40; each change has a record test and an item. Checked §26.6, §27.4, §28A,
  §50.2, §51.1, §54.0 rule 7, §54.6, §54.9 and §56.6 row 24. R12's FW-24.05 reflow and branch points hold.

## Summary

49 families: 2 unchanged (FW-09, FW-15), 1 wording only (FW-11) and 46 substantive. FW-01 has a second line, an
addendum for its second FW-01.06 write. 174 issues were written in 197 writes. Each write appended one
`R13 cc_p17` notes line, and every acceptance change is an appended item. The substantive changes carry the three
PRP cycle 1 rules that the forward children lacked:
- **§48.2 conformance entries.** Gate-arm children in 43 families now write or extend their entry in the crate under
  test's `CONTRACT.md`, with a local read-back test. FW-01, FW-03 and FW-07 had some entries, but they lacked test
  names or a local read-back. Replays, records, close-outs and `xtask` arms take none; each family line says why.
- **§54.0 rule 7 portfolio actions.** Kill records now name the fallback's action (`Stop` or `Shelve` when fired,
  `Continue` otherwise), and none says "[U]" or "not yet decided". This covers the round-12 search's FW-13 hit,
  where FW-13.06 left KILL-PORT-100's action open and deferred KILL-RUNG-151.
- **§56.0 rule 3 property tests.** Random-input properties now state a generator and case count, log the seed in
  `inputs` and print a failing seed, with an item each. This covers FW-06.09's polymer-order permutation test.

Seven `crate:` labels were added where an entry goes into a crate the child did not yet label: FW-26.05, FW-27.06,
FW-27.08, FW-29.07, FW-34.07, FW-46.06 and FW-46.12.

## Proposals

None new. The R10 and R11 proposals stay with the later proposals cycle.

## Questions for the lead

Each default below was used; nothing is blocked on an answer.
- **Q-01. Kill actions under §54.0 rule 7.** The action follows the §51.1 fallback, which no plan text maps to `Stop`
  or `Shelve`:
  - **`Stop`** where the fallback narrows or freezes the scope and names no re-entry criteria: KILL-GYM-01,
    KILL-WEDGE-07, KILL-WEDGE-13, KILL-RUNG-08, KILL-RUNG-41, KILL-GYM-40, KILL-GYM-510, KILL-GYM-511, KILL-GYM-05,
    KILL-GYM-530, KILL-GYM-531, KILL-GYM-532, KILL-GYM-533, KILL-WK-02 and KILL-PORT-03. KILL-RUNG-40 is also
    `Stop`, matching BD-307.08.
  - **`Shelve`** where the fallback keeps the design with re-entry criteria: KILL-PORT-40, KILL-RUNG-151 (the module
    shelved with its harness) and KILL-PORT-100 (a tooling exit with per-task next-review items, as BD-311.07
    maps it).
- **Q-02. KILL-RUNG-151 at month 36.** §54.8 checks it at the M6 exit "at the latest". If FW-37.10 has written no
  record by the exit revision, FW-13.06 records `UNMEASURED-KILLED`, `Unavailable`, `Inconclusive`, `Shelve`, using
  §51.1's never-entered form. A module that entered but was never decided might fit `OperationallyBlocked` better.
- **Q-03. New [U] case counts.** No forward family has a sibling default, so each new count defaults to 200, the
  most common forward default: FW-01.06, FW-03.06, FW-04.02, FW-06.09 and the 16 FW-36–FW-42 properties. FW-41.06
  reruns BD-451.03's property and takes its count. P-R8-3 (PRP cycle 2) still decides the count.
- **Q-04. Entry crates where the plan leaves a choice.**
  - FW-24.10's harness crate is [U]: `fchem-arena` by default. FW-24.09's G-ID-40 entry goes in
    `fchem-formulation`.
  - Arms that span two crates name both `CONTRACT.md` files: FW-37.06 and .07 (`fchem-rung-qm`), FW-38.06
    (`fchem-arena`).
  - FW-46.11 uses `fchem-vv`, where its tests live, although §50.2 lists `fchem-gym`, `fchem-protocol` and
    `fchem-cli` as G-GYM-533's owners.

## Concurrent edits

After the last write, every issue was diffed against the start snapshot:
- Within FW-01–FW-49, exactly the 174 issues in the forks' write logs changed. Each change is append-only in
  acceptance and notes, and each new notes line reads `R13 cc_p17:`.
- No title, status, type, external ref, priority or dependency changed. Labels only grew, by the seven `crate:`
  labels above.
- Outside the partition, 182 issues changed during the round. None carries an `R13 cc_p17` line, so those are other
  lanes' work.

## Checks

The plan SHA-256 was `770f663a312ed513f0eb80b44ecd6e4bc1c143e344951b7c4856c6cef1a1b27b` before and after the round.
`docs/delivery/` shows only `beads_graph.json`, which was already modified when the round began.

`python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`

```text
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 694 edges; br: 3052 issues, 694 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
```

`python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --decomposed`

```text
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems (--decomposed: every plan bead must be decomposed)
```

`br dep cycles --json`

```json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

`python3 -I planning/tools/bead_coverage.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md --list`

```text
issues read: 3052
subsections: 359; named by a bead 358; exempt 1; uncovered 0
Appendix K IDs: 1584; uncovered 0 — by family:
uncovered subsections:
uncovered IDs:
```

PASS BEADS R13 cc_p17 DONE
