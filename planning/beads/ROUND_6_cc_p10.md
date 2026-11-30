# Round 6 (polishing the granular set): cc_p10

Partition: `planning/beads/partitions/R6_agy_p3.txt`, lane 1's 106 families. Gemini (agy_p3) polished 42 of them
before its quota ran out, logged in `ROUND_6_agy_p3.md`; cc_p10 does the other 64. Brief: `DECOMPOSE_BRIEF.md`,
"Polishing the granular set", read for R6, and `BEADS_BRIEF.md`, "Rounds 2 onward". Each family's round-5 line in
`ROUND_5_agy_p1.md` was read first. Its settled points are not reopened unless the plan text says otherwise.

Order: lane 1's partition order, in subagent lanes (at most two at once), with BD-055 and BD-068 last, after
`D1_PROPOSALS_FIX2_cc_v5.md` ends with its PASS line. Lines are appended as each family finishes, so lanes
interleave. Each changed family's line is marked `wording only` or `substantive`.

The plan changed after round 5 (`65b1be5`). Commits `ff636e4` (cc_v4), `98e7921` (cc_f5, cod_f2) and `83f6da9`
(cod_f3) made these edits:
- §41.5's hash input encoding and canonical TOML payload;
- §47.3's restored "recorded attribution, never an authenticated signature" clause;
- §40.1's month 0–1 worker row (`Absent`, then `Refused(FCHEM-WK-NOT-ADMITTED)`);
- the month-6 freeze, now "[F]/[M] lanes; work only wedge rows" (§40.3 and §54.10);
- §54.0's no-data-branch ceiling rule;
- the §29.6 register at 253 canonical codes (D1 refusal numbers 950–958);
- the KILL-PORT-03 refusal name.

## Families

- BD-001 (3 children): unchanged: the 19 rulings (§53.0 count, OPEN-OWN-LAB in -06, OPEN-OWN-RIDER in -13), meta §6
  order then -40…43 and -100, every deadline against §54.13, the D-001/D-002/D-015 blocks against §17.4 and §53.2
  OPEN-OWN-04/-09/-08, the §40.4 effects and RISK-09 entry recheck against the live text (none of §40.4, §53 or
  §54.13 changed since 65b1be5); the D1 logs name BD-001 only in check output; 0 dropped tokens, 0 flags.
- BD-553 (7 children) [substantive]: the archive's `xtask journey --check-schema` was the wrong validator (it checks
  `journey.toml`: the BD-018 Done-when and §47.5's row; the log clause "the §56.0 log schema validates a sample line"
  is BD-018.06's). R5 fixed .06's Purpose and recorded it only in a note; .06's Inputs now names BD-018.06 and states
  the correction in the body, so drop-nothing is clean. .06's failure row "the job can read the author's home
  directory" had no test: an isolation check before the cases, run both ways (planted readable home fails, isolated
  job passes), with its log line, Done when, evidence and one acceptance item (§0.6, G-DATA-94 "without the author's
  home directory"); Purpose wrap fixed. .01-.05 and .07 unchanged: the index scan, entries with `Unavailable{reason}`
  and rights rule, the five-case resolver, `bundle-check` digest property, the HEAD plant both ways and the close-out
  hand-offs match §0.6, §50.1 (G-DATA-94), ADR-098 and D05; no D1 residue (cc_f5 and agy_i1 touch only FW-26's
  opener and the §56.1 edge note)
- BD-003 (9 children) [wording only]: the container's Corrections paragraph still gave §56.1's edge total as 689; it
  now states 693 (beads D1 added four, §56.1 FACT), matching BD-003.05's step 3. BD-003.03: the two paragraphs R5's
  D1P-011 edit left with short lines (step 1, Done when) are reflowed, word sequence kept. The other children recheck
  against live §44.1 (members, `exclude`, `registries/`), §46.1 (RULE 1.1 "1 hour of wall time", bootstrap exception,
  G-SUB-100 build arm both ways), §47.6 and §56.1 (R7 controls, 7-vertex chain to BD-016): none changed since
  65b1be5; the D1 logs name BD-003 only in check output and D1P-011; 0 dropped tokens, 0 flags.
- BD-022 (6 children) [substantive]: .03 paraphrased the shrink threshold per section ("no contract shrinks below 80
  %"); it now quotes CGR-07 (§48.10: "no `CONTRACT.md` cut below 80% unless the text moved (FrankenSim
  `check-contracts`, `main.rs:8-12`)") and §44.5 verbatim, enforces the plan's file-level rule, keeps the per-section
  check as a stricter [U] default that never replaces it, adds a file-level unit test (a 79 % preamble cut fails with
  no section shrunk; moved passes) and one acceptance item; the bare "None named by the plan" property heading gets
  its reason. .01, .02, .04-.06 unchanged: the ten pinned `CONTRACT_SECTIONS` strings with span check, the
  INV-SUB-13 dependency-target rule, `check-layers` with its no-`layer` refusal (INV-WEDGE-01, §44.3 layering) and the
  four arms both ways match §44.5, §47.5 and §48.10; no D1 mentions
- BD-005 (4 children) [substantive]: BD-005.03 still quoted §41.7 before D1P-017 ("a wrong blob is refused", "rejects
  the old receipt"); its quote, arm table, logging (`outcome` `Unavailable`/`FAIL`/`PASS`, `refusal` null), a new
  failure row and Done when now carry live §41.7's gate outcome `FAIL` with no §29.6 runtime code minted, as
  BD-004.07 already does; one acceptance item superseding items 1, 3 and 4's wording. Container: clause coverage item
  2 and the Corrections paragraph still said "cited when BD-020 closes"; they now record D1P-010's non-blocking
  hand-off to descendant BD-020 (BD-020.17's arm), matching BD-005.04. BD-005.04: the two paragraphs R5's D1P-010
  edit left with short lines are reflowed (wording only). .01 and .02 unchanged: harness, lock discipline (AR05) and
  binding match §41.3–§41.7, §44.1 and §50.1; 0 dropped tokens, 0 flags.
- BD-012 (8 children) [substantive]: BD-012.07's §39.5 table had dropped row 4's missing-link caveats (the regular
  solution excludes unequal sizes; equal partial molar volumes; the network's elastic resistance and substrate
  constraint) and row 6's "the local research lane"; both rows are now verbatim, and the record check compares each
  cell with §39.5; one acceptance item. .01–.06 and .08 unchanged: the 22 ids split 6/5/3/5/3 with every Appendix F
  row (owner, ask, source, priority, needed, fallback) verbatim, the KILL-SUB-05 clock and `Pending` rule against
  §51.1, UA-26–28 non-provisional, and the exact-set check; none of Appendix F, §39.5 or §51.1 changed since 65b1be5,
  no D1 log names BD-012, and no new §29.6 code fits a "no code" default here; 0 dropped tokens, 0 flags.
- BD-016 (7 children) [wording only]: Inputs lines named beads, not the producing children: BD-016.01 now names
  BD-005.04 (G-SUB-01 record), BD-006.02/.03, BD-008.03/.04/.05 (probe receipt, singleton arm, G-WK-00 or KILL-WK-03
  record) and BD-010.01–.04; BD-016.02 names BD-003.08; BD-016.06 names BD-007.03, BD-009.05, BD-181.06, BD-008.03 and
  BD-004.02, and its OPEN-RUNG-17 source is corrected: BD-009 holds no OPEN-RUNG-17 state beyond BD-009.01's default,
  the ruling is BD-072's at month 2 (outside the ancestry, never waited on), so the record lists the §53.1 default
  (timing half only). No edge added (each parent bead's edge already covers its subtree). .03–.05 and .07 unchanged:
  rehearsal (AR05), branch manifest (5 gated, 4 released, 17 forms), the §43.4 fail-closed rule and the three
  projection plants match §43.4, §46.1, §56.1 and §56.7; D1 logs name BD-016 only in check output; 0 dropped tokens,
  0 flags.
- BD-605 (8 children) [substantive]: checked against the new §41.5 encoding (BD-605 is a named recomputing check).
  .01: cod_f3's M2 fix had landed as a 163-column pointer ("Enforce §41.5's normative canonical TOML byte grammar")
  that left the implementer to open the plan. The child now quotes §41.5 verbatim: the hash input encoding (tags
  `0x00`/`0x01`/`0x02`/`0x10`/`0x11`, u64 little-endian lengths, the two domains, byte-wise UTF-8 order), the
  canonical TOML payload and the golden fixture bytes. It gains the uncarried refusal "A failed parse or unsupported
  value fails the integrity check" as a failure row with a unit test, plus unit tests for byte-wise path order, the
  absent-table, empty-table and escape rules and one golden-fixture digest shared with BD-004.04's command. A seeded
  canonical-TOML metamorphic property replaces "None beyond BD-605.03's". R5's dirty-tree rejection, misattributed to
  `deps_clone_blake3` (which covers `git ls-files` paths only), is now a separate clean-tree check [U command] beside
  BD-020.04's tracked-file re-hash. One superseding acceptance item. No replaced-rule residue ("normalized to one
  standard table form") in the family. .02 and .03 [wording only]: their Inputs name the producing children
  (BD-020.01/.02/.08; BD-010.01/.03), and .02 takes its covered locks from BD-020.02's active set. .04-.08 unchanged:
  the fail-closed classifier, `br create` against a scratch tracker, the four G-SUB-105 arms both ways, the e2e audit
  under `timeout 3600`/≤ 8 threads/`sbh check --need 20G` and the close-out match §41.6, §46.5 and §50.1
- BD-600 (13 children) [substantive]: .08's render-parse and regeneration properties ran "for generated specs" with
  no generator. They now have a seeded spec generator over every record kind (ids, edges, rule-7 values, and text
  needing table escaping), with the seed logged, the case count [U] and the failing seed printed; one acceptance
  item. .04's failure row "A retired kill omitted" had no test: a census check of per-kind counts against the §50,
  §51 (tombstones kept), §53 and App. J registers (CGR-07), with one acceptance item. .03 and .12 [wording only]:
  their property headings give a reason (.12's was a bare "None."). The R3 question on .12 item 1 ("bead = BD-600")
  stays settled by its superseding item 5. The others are unchanged: the eleven record kinds, the std-only parser,
  rule 7's nine dispositions (checked against live §54.0), the compiler checks with §50.5, the evaluator metamorphic,
  `--rendered`, the first-render report, the ten plants both ways and the M0 exit form (29 M0 gates, §48.14) match
  §37.5, §50.3–§50.5, §54.0 and §56.7 item 6. No D1 mentions. The new §54.0 rule-5 no-data ceiling binds the exit
  records (BD-075), not this form render
- BD-017 (8 children) [substantive]: BD-017.03's rows table had dropped §44.3's Closed column (`yes` for M0–M3,
  `by construction` for the M3–M6 lanes; a `yes` row's count is the closed count KILL-PORT-02's "more crates at a
  gate than its row's closed count" reads), and the M3 row's §17.7 cite; the table is now verbatim, the content
  check and Done when compare the Closed values, one acceptance item added; BD-017.04's typed rows carry the Closed value. BD-017.05's
  order-independence property names a seeded generator (seed in `inputs`, case count [U]), one acceptance item. D1
  residue: the direct-dependents list predated D1P-022's BD-071 → BD-017; BD-017.08's dependents and hand-off lists
  gain BD-071 (OPEN-OWN-09 re-check via `check-schedule`), one acceptance item; container Corrections paragraph and
  Plan references record it. BD-017.01's Inputs name BD-016.07/.02/.04, BD-003.04 and BD-004.05; BD-017.03's stale
  [U] ("registries/ may not exist yet") replaced by BD-003.04's skeleton. .02, .06, .07 unchanged (.07 matches live
  §53.1 per R5). No edge or child added; 0 dropped tokens, 0 flags.
- BD-602 (9 children) [substantive]: .06's `## Determinism class` default ("integer, exact ...; replay: exact;
  portability: all hosts") used none of §45.5's vocabularies and claimed a portability no test had shown. §45.5
  defines portability as "The ISAs and host classes on which the replay scope was shown", and CG5-01 requires the
  five-property product per public operation. The rows now declare all five, fail-closed (`ExactValue` for integer
  charging, the weakest input's class for operations on host measurements, no `cross-isa` without CG5-02 goldens).
  The failure row "a public operation without a row" now has a read-back test both ways, since `check-contracts`
  checks headings only, and the `CONTRACT.md` diff is evidence; one superseding acceptance item. .03's clock-tick
  oracle properties named no generator: a seeded interval-set generator with the seed logged and printed, one
  acceptance item. .05: the `FCHEM-SUB-CAMPAIGN-UNAPPROVED` refusal gains its §29.6 cause and a `fix` naming
  OPEN-OWN-02's ruling with the dry-run report (INV-CLM-12) and a unit test, one acceptance item. .08 [wording only]:
  its Inputs name BD-018.01 and BD-018.06. .01, .02, .04, .07 and .09 unchanged: the eleven currencies, the one
  allocator with the [U] thread-refusal code (§29.6 still has no SUB code for it; checked against the 253-code
  register), E17 two-ledger admission, the 11 s and 14 s worked fixture (recomputed) and the G-SUB-101 and G-SUB-102
  arms match §46.7, §46.8 and §50.1. The R3 question on .08 item 1 stays settled by its superseding item
- BD-601 (14 children) [substantive]: .04's two scheduler properties ("adding capacity never makes a feasible
  schedule infeasible"; "adding a `resource` annotation never adds precedence") named no generator. They now use a
  seeded small-graph generator below the exhaustive enumerator's size, with the seed logged and printed; one
  acceptance item. .01 and .13 [wording only]: their Inputs name the producing children (BD-600.02/.04/.05/.06,
  BD-070.02; BD-018.06). The others are unchanged: the A/B fixture (recomputed: 10 units on one A slot, a 9-unit
  optimum on two that may delay d), the §54.16 capacity-test rules (checked against live text, with bottleneck and
  shadow-price reporting in .05), the three scenarios with OPEN-PORT-100's default, runner-slot reconciliation, the
  lead-time forecast, the five G-PORT-102 arms, the 7, 27, 42 and 52 chain figures (D1P-009, matching live §56.1)
  and the container's Corrections paragraph match §50.4, §54.16 and ADR-116
- BD-018 (7 children) [substantive]: BD-018.06's log `outcome` listed only the three `AllowedOutcome`s (`Evaluated`,
  `Refused`, `Indeterminate`), so its validator would reject BD-064.08's honest `Absent` stage line; the vocabulary is
  now §37.2's five `StageOutcome` variants for journey lines plus a fail-closed listed set for non-journey lines
  (`PASS`, `PENDING`, `FAIL`, `Unavailable` [U]), with a unit test, a failure row, Done when and one superseding
  acceptance item. Direct dependents omitted BD-553 (beads R2 edge BD-553 → BD-018; its bundle-check e2e logs JSON
  lines): BD-018.07 lists it; the container gains a Corrections paragraph for both and BD-553 in Plan references.
  BD-018.04's and BD-018.06's properties are marked exhaustive (no generator needed); BD-018.01–.03 Inputs name
  BD-017.01/.03/.04; BD-018.01 quotes OPEN-WEDGE-08's default in full (ADR-016.10, by month 6). .05 unchanged (PD-455
  arms both ways match §37.2). D1 logs name BD-018 only as a dependency; no edge or child added; 0 dropped tokens, 0
  flags.
- BD-069 (4 children) [substantive]: .02's reorder property ("reordering the edit set or the runs never changes the
  reported value") named no generator: seeded random timing sets with ties and 60 s/90 s boundary values, permuted,
  seed logged and printed; one acceptance item. .01, .03, .04 unchanged: the ≤ 60 s TARGET, KILL-WEDGE-01 above 90 s
  with its amended response (checked verbatim against §51.1 and §37.5 row 5), the 59/60/61/90/91 s boundaries, the
  max-over-edits median-of-5 default, `Unavailable` never `PASS` and the parent's ten-run budget are carried; BD-070
  (OPEN-OWN-02) is cited as a reference, not an input, since it is not an ancestor and the default governs. D1
  mentions are only §56.1 chain dumps (no residue); the R3 question on .03 item 1 stays settled by its superseding
  item 4
- BD-070 (4 children) [substantive]: .01 attached "each attempt inside the per-run envelope" to the chains-allowed
  branch only. §53.2's campaign option (ADR-102) says "Under every answer, each execution attempt stays inside the
  per-run RULE 1.1 envelope". It is now recorded for every answer, with one acceptance item. .01 and .03 [wording]:
  their Inputs name BD-001.01/.02 and BD-003.03. .02 and .04 unchanged: the §53.0 rules 2–5, the month-2
  default-governs [U], `closed_by: ADR-nnn`, the dependents BD-075 and BD-601 (matching the graph) and "No compute."
  match live §53.0 and §53.2. The §47.3 signed-record clause does not apply: an ADR is a decision record, not a
  signed record
- BD-072 (3 children) [wording only]: .01's Purpose had a broken mid-sentence wrap, now reflowed with its words in
  the same order. .01 and .02 Inputs name BD-001.02 and BD-001.01. Unchanged: OPEN-RUNG-17's default and timing half
  (R5's atlas-freeze and month-6 KILL-RUNG-04 alignment re-checked against live §53.1) and OPEN-WEDGE-08's default
  with the OPEN-OWN-09 half kept apart. The D-002 figures (12 + worker, 13; 9 and 10 with the merges) match §37.4.
  The dependents BD-075 and BD-119 (M1) match the graph. D1P-026 (BD-119's UA bonded terms) touches BD-119 only, and
  the timing-half text is unaffected
- BD-019 (7 children) [substantive]: BD-019.01's fold had narrowed BD-006.01's script to an asupersync count, so
  retiring the script would drop two G-SUB-02 every-CI-run checks ("no fs-\* name twice"; none in `tier-a-smoke`'s
  closure) and the `exactly-one`/`at-most-one` modes; it now ports all of them, with parity on the harness lock and
  BD-006's three plants (BD-006.03–.05), unit tests both ways, a failure row, Done when and one superseding acceptance
  item; Inputs name BD-006.01–.05 and BD-017.01/.02. D1 residue (D1P-012): BD-019.06 gains step 3 quoting §56.0 rule 2
  verbatim; its real run covers crates whose beads closed with `check-substrate` logged unavailable (BD-031, -035,
  -044, -046, -049, -051, -056), never exempting them; Done when and one acceptance item; BD-019.07 and the container's
  Plan references record it. BD-019.05's presence-only property is marked exhaustive (16 subsets), one acceptance item;
  Inputs name BD-006.02 and BD-016.04. .02–.04 unchanged (`[production_gate]` list matches §41.5; feature ceilings are
  G-SUB-10's). No edge or child added; 0 dropped tokens, 0 flags.
- BD-041 (12 children) [substantive]: BD-041.03 paraphrased the §29.6 ID row's raising rule for
  `FCHEM-ID-UNKNOWN-COMPOSITION` (D1P-004); it now quotes it ("an `IngredientRef::OpaqueGrade` or unverified
  composition offered where resolved composition is required, §31.1"), and the second arm, untested before, gets a
  [U] default (an IW-06 ensemble member is a ledger hypothesis, §31.4), a two-way unit test (refused; resolved
  composition accepted), a failure row and one acceptance item. BD-041.06's random-recipe properties named no
  generator: seeded recipe (1 to 32 slots, §46.4) and measured-interval generators, seed in `inputs`, a failing case
  printing it; one superseding acceptance item replaces the stale "All four properties pass" (five since R3). .01,
  .02, .04, .05, .07-.12 unchanged: `PU-CONV-1` relations, the gate table (PD-09, PD-542, PD-31, overflow), G-DATA-15's
  three plants, the §46.4 "≤ 20 µs" row and the e2e recheck against live §31.1-§31.7, §46.4, §48.3 and §48.6 (none
  changed since 65b1be5; §54.0's new rule keeps Verified exact arithmetic under its own rules); 0 dropped tokens, 0
  flags.
- BD-043 (8 children) [substantive]: three properties over random inputs named no generator, or no seed and case
  count: BD-043.01 (record encode-decode-encode), .02 (`StructureRef` round trip, which had no seed at all) and .06
  (pack round trip). Each now states a seeded generator (records over every kind with random `BTreeMap` insertion
  order; random identities per `StructureKind`; record sets whose `MaterialStateId` takes a `phase` from .03's
  closed vocabulary at revision 0), with the seed in `inputs`, a [U] case count and a failing case that prints its
  seed; one acceptance item each. .03-.05, .07 and .08 unchanged: the closed `chemreg` vocabulary, the §30.3 mapping
  with its `FCHEM-ID-STATE-REQUIRED` [U] default (no 950-959 code covers `phase = unstated`), the G-ID-05 plant both
  ways and the identity e2e recheck against §30.1-§30.7 and §37.5 row 3 (none changed since 65b1be5); no D1 fix-log
  entry names the family; 0 dropped tokens, 0 flags.
- BD-045 (8 children) [substantive]: five properties over random inputs named no generator, or no seed and case
  count: BD-045.01 (specimen round trip and C1 replay), .02 (history reorder), .04 (observation round trip), .05
  (the G-ID-01 equal-dose pairs, now generated as one segment multiset in two orders, so the dose is equal by
  construction) and .06 (G-ID-06 combinations). Each states a seeded generator, with the seed in `inputs`, a [U] case
  count and a failing case printing its seed; one acceptance item each. BD-045.04 step 3 also notes that the
  emitter's place step refuses the same chain shape with `FCHEM-DATA-ROLE-DESTINATION` (§32.7 item 4; NL-05,
  G-DATA-02); the construction-time code stays a question (proposals). .03, .07 and .08 unchanged: the parent-bound
  checkpoint with its `FCHEM-ID-HISTORY-MISMATCH` default, the ambient-RH plant both ways and the close-out recheck
  against §8.6, §24.1, §30.1-§30.7 (none changed since 65b1be5); no D1 fix-log entry names the family; 0 dropped
  tokens, 0 flags.
  - Question: BD-045.04's NL-05 construction refusal has no §29.6 code; default used: the typed constructor error
    still refuses, with the downstream `FCHEM-DATA-ROLE-DESTINATION` noted.
- BD-050 (9 children) [substantive]: four properties over random inputs named no generator. .01 (deny-all over
  K-OBS/K-PROMO requests), .02 (digest binding and JSON round trip), .03 (recomputed enclosure over formulas) and .06
  (L12 mutations at boundaries) now use seeded generators, with the seed in `inputs`, the case count [U] and the
  failing seed printed; one acceptance item each. .03's failure row "caller-supplied interval differs ... Refused" had
  no typed code: [U] default `FCHEM-CLM-VERIFIER-DENY` (§29.6 CLM authority row, App. K "The AdmissionVerifier denies
  the admission"), with its unit test naming it. .09's budget row paraphrased §56.0 rule 5 and dropped the `DEBT-nnn`
  exception; it now quotes the rule verbatim with §44.2 row 10's 1–2.5k TARGET, one acceptance item. .01, .02, .04
  and .08 [wording only]: their Inputs name the producing children (BD-049.01/.02, BD-047.01–.05, BD-047.04,
  BD-023.01/.04, BD-041.04/.11, BD-018.01/.06). .05 and .07 unchanged: L2–L7 codes, the ν_e anchor, A-1 and A-2
  match §7.1–§7.7 and §50.1. §7 and the CLM authority row did not change since 65b1be5; no child calls a record
  "signed" (§47.3 n/a); the D1 logs name BD-050 only in FW-10's Work cell; 0 dropped tokens, 0 flags.
- BD-552 (11 children) [substantive]: §47.3 restored "so such a record is a recorded attribution, never an
  authenticated signature, until OPEN-OWN-100's ruling names an external custodian", which R4 had dropped from
  BD-552.02. The three children that call an `EquivalenceMapping` "signed" now carry it: .02 quotes it in step 2 and
  the Done when, its failure row "offered as a cryptographic signature" gets a two-way unit test (no API reports an
  `equivmap` record as authenticated or yields a signer; the recorded author, reviewer and rationale read back), and
  its "without author and review reference (default)" row now names rationale and cites §30.8 and §47.3; .03 (the
  lineage record's mapping) and .08 (the `OneToOne`) carry the clause and cite §47.3; one acceptance item each,
  plus .02's generator item. R4's §30.8 L6797 proposal is moot: §30.8 and §47.3 now agree. Seven properties over
  random inputs named no generator: .01 (serializations, version bumps), .02 (splits), .03 (lineages), .05 (specs),
  .06 (retrieval classes), .07 (the three honest controls) and .08 (migration sequences) state a seeded generator,
  seed in `inputs`, [U] case count, failing case printing its seed; one acceptance item each. .04, .09-.11 unchanged:
  the interpretation metamorphic, the acetic acid / sodium acetate PD-445 pair and the close-out match §30.7 G-ID-90
  and §30.8; cc_f5 H9's `FormulationConceptId` fix in .03 is whole (founding-id digest, append-only lineage, two-way
  test, item 5; no residue); 0 dropped tokens, 0 flags.
- BD-047 (10 children) [substantive]: R5's line for this family describes another bead's content
  (`Interval`/`ExactRational`, `FCHEM-NUM-OVERFLOW`), so it settled nothing here; the family was rechecked against
  §6.3, §6.7, §6.9, §50.1 (G-CLM-02, G-CLM-03) and the archive. Four properties over random inputs named no
  generator: BD-047.01 (origins), .04 (claims), .06 (boundaries and colours) and .08 (weakening). .01, .04 and .08
  state a seeded generator with the seed in `inputs`, a [U] case count or bound and a failing case printing its seed.
  .06 now crosses every recorded boundary with every `Color` variant exhaustively, as G-CLM-02's "every cross-pass
  boundary" asks, with seeded payloads per pair. One acceptance item each. .02, .03, .05, .07, .09 and .10 unchanged:
  INV-CLM-05 with `FCHEM-CLM-FLIP-UNCALIBRATED` both ways, the sealed `EstimatedDeclaration` with
  `FCHEM-CLM-RAW-COLOR`, the §6.7 rows, the ≥ 10⁵-DAG arm (its generator and envelope are verbatim) and the 60 kJ/kg
  `Prior` e2e (M0, before the month-3 no-data branch that §54.0's new rule binds). The D1 logs name BD-047 only as
  BD-450's ancestor (D1P-023) and in a BD-068 child's references (FIX2 cc_v5); 0 dropped tokens, 0 flags.
- BD-052 (12 children) [substantive]: .02's "Sign" paragraph stopped at R4's shortened §47.3; it now carries live
  §47.3's restored "so such a record is a recorded attribution, never an authenticated signature, until
  OPEN-OWN-100's ruling names an external custodian", one acceptance item superseding item 6's wording. Six
  properties over random inputs named no generator; each now has a seeded generator (seed in `inputs`, case count
  [U], failing seed printed) and one acceptance item: .01 (T-FACTS ≤ 32 cap, counts 31/32/33 always drawn), .02
  (byte-equal keys under whitespace, case and normalisation perturbations), .04 (seal order, tamper and re-tier on
  fixture corpora), .06 (manifest round trip), .09 (emit origin over the three §6.3 `ClaimOrigin` variants) and .10
  (CG3-04 "within 4 ulp per conversion", §48.6). .12's budget row paraphrased §56.0 rule 5 and dropped the
  `DEBT-nnn` exception; it now quotes the rule verbatim with §44.2 row 11's "5–10 (2–4 by mo 2)", one acceptance
  item. D1 residue: cc_f5's cod_v2b #3 entry-point guard landed whole in .04, pointing at BD-054.09. .07 and .11
  [wording only], and .01 and .09 besides: Inputs name the producing children (BD-051.01/.02, BD-047.01/.03/.04,
  BD-181.01/.02/.05/.06, BD-018.01/.06). .03, .05 and .08 unchanged: quarantine, the ≤ 1 s seal TARGET (§46.4) and
  the emit with NL-03 and INV-DATA-06/-07 match §32.7–§32.10 and §33.2. `FCHEM-DATA-EMIT-FAMILY-LIMIT` and
  `-EMIT-GRAMMAR` are not named: they cover §32.7 items 1–2 (manifest-rule lint, grammar), which .08 leaves to
  BD-127, and no "no code" default here covers their conditions. 0 dropped tokens, 0 flags.
- BD-053 (9 children) [substantive]: D1 residue: cc_f5's cod_v2b #15 landed in .02's Purpose (BD-081.16 re-imports
  a real trace "as an observation, as a holdout row and as a positive endpoint", each "refused by BD-053.02's NL-08
  check"). But .02 tested only the holdout-row plant, so two of the three §7.4 NL-08 uses ("refused as
  observations, holdout data or positive endpoints") had no test. A unit test and a failure row now cover the
  observation and positive-endpoint uses for a sidecar-carrying computed pack and a worker trace, with one acceptance
  item. Five properties over random inputs named no generator. Each now has a seeded generator (seed in `inputs`,
  case count [U], failing seed printed) and one acceptance item: .01 (check-order permutations), .02 (NL-01 emit
  sequences), .03 (id grammar, lengths past 128 bytes and non-ASCII), .04 (relabel and receipt-insertion chains) and
  .05 (consistent NASA-9 sets with analytically derived h and s constants). .09's LOC row offered `DEBT-nnn` as a
  general alternative; it now quotes §56.0 rule 5 verbatim with §44.2 row 11's cell, one acceptance item. .01, .02
  and .03 Inputs name the producing children (BD-052.01–.04/.06–.09, BD-047.01/.03). .06–.08 unchanged: the six NL
  plants and two honest packs, the A-9 roots with `FCHEM-DATA-ROLE-DESTINATION` and PD-18/PD-412 in both unit systems
  match §7.4, §32.8, §32.10 and §48.3. No new §29.6 code fits: `-LINEAGE-AUDIT-MISSING` is §33.6's ER-E1 audit
  (BD-122), not the NL-05 root walk, and the G-DATA-01/CG0-09 "no code" [U] stays. 0 dropped tokens, 0 flags.
- BD-048 (7 children) [substantive]: residue from cc_f5's cod_v2b #2 fix in BD-048.05. The fix added a third plant
  (an unmarked type returned from a rung entry point), but the Done when still said "fails both planted arms" and no
  failure row or unit test carried the new plant. Now the Done when names all three arms and the empty-workspace
  control, the plant has its failure row, and a unit test shows boundary discovery finds an unmarked type
  independently of the marker; one superseding acceptance item (G-RUNG-09, §12.7). The flagged over-long lines in .03
  and .04 (167 and 152 columns) are the §12.2 `SlotSpec` and §6.3 `SlotClaim` sketch spans; each now sits whole in a
  one-row table, so the span and its drop-nothing token stay intact. Five properties over random inputs named no
  generator: .01, .02, .03 (registry permutations), .04 (cache-key subject pairs) and .06 now state a seeded
  generator, with the seed in `inputs`, a [U] case count and a failing case printing its seed; one acceptance item
  each. .07 unchanged, and so is the rest of each child: the five `SlotSemantics`, the unconstructible `Admitted`, the
  `FCHEM-ID-STATE-REQUIRED` alias test and the PD-49 arm-1 hand-offs to BD-450 and BD-136 match §6.3, §12.2, §12.7 and
  §48.9 (none changed since 65b1be5). R5's line for this family describes another bead's content (seed derivation,
  `RngStream`). 0 dropped tokens, 0 flags.
- BD-551 (7 children) [substantive]: four properties over random inputs named no generator. .01 (single-byte table
  mutations change the hash), .02 (formulas with one atom relabelled to a rowed isotope), .03 (the ordinary-material
  enclosure, now drawing random atomic weights inside each element's interval with endpoints included) and .04
  (receipt table hash equals the pack's) now state a seeded generator, with the seed in `inputs`, a [U] case count
  and a failing case printing its seed; one acceptance item and a note each. .05 (fixed planted arms, no property),
  .06 (reproducibility only) and .07 unchanged. The rest matches §7.1, §13.1, §13.5 (INV-ID-92, G-ID-92), §31.2 and
  §56.3: no plan edit since 65b1be5 touches these sections, and no D1 fix log names the family. R3–R5 lines hold. 0
  dropped tokens, 0 flags.
- BD-054 (11 children) [substantive]: .09 D1 residue: cc_f5's reflow of its cod_v2b #3 seal-guard step broke the
  "`fchem-pack seal`" code span across lines 28–29; it is rejoined, with the words in the same order. .09's CI-config
  [U] default was `.github/workflows/`, which §47.6 rule 1 forbids ("DSR directly, never GitHub Actions. No workflow
  is created ..."), and `xtask integrate` refuses a candidate with one (rule 3). It now names the one CI command in
  `docs/delivery/CI.md` (BD-003), with a record check (no tracked workflow file; a planted one fails), a failure row
  and one acceptance item superseding item 2's location; BD-010.04's same default goes to proposals. §47.3: .02's
  counsel-signed `FactsOnly` basis (OPEN-DATA-01's default) and .10's "two-key-signed mapped licence" now carry the
  restored "recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external
  custodian" clause, one acceptance item each. Five properties over random inputs named no generator; each now has a
  seeded generator (seed in `inputs`, case count [U], failing seed printed) and one acceptance item: .01 (re-ordering),
  .02 (`permitted` terms), .03 (rename/move paths), .04 (cap-escaping splits) and .08 (renamed artefacts). .11 quotes
  §56.0 rule 5 verbatim (the `DEBT-nnn` exception had been dropped) with §44.2's `xtask` 3–6k row, one acceptance
  item. .02 drops a stale plan line cite (L7481–7488; §33.1 now starts at 7486) and carries §33.1's `fc82b4a`/`6383b27`
  qualifier. .01–.04 Inputs name the producing children (BD-017.01/.02, BD-052.01–.04, BD-013.01/.02/.04). .05–.07
  unchanged: checks (5)–(10) and the BD-550 hooks match §33.6 and §33.7. `FCHEM-DATA-LINEAGE-AUDIT-MISSING` is not
  named in .06: check (8) is the CI check, while the code is BD-122's refusal at the ER-E1 consumer, and no "no code"
  default covers it. 0 dropped tokens, 0 flags (the dossier's two odd-backtick flags are fixed).
- BD-058 (8 children) [substantive]: five properties over random inputs named no generator, or no case count and
  failing-seed print: .01 (verdict folds over `Pass`, `Fail`, `NotApplicable`), .02 (registration-order
  permutations), .04 (registries with arm outcomes fails, passes, ignored, missing, `NotApplicable`; now cites
  INV-VV-01 verbatim) and .05 (p, refinement ratio and prepended levels); .03's "None beyond the reader's round trip"
  is now an explicit seeded TOML round-trip property over each `semantics` value. Each states a seeded generator,
  seed in `inputs`, a [U] case count and a failing case printing its seed; one acceptance item each. .08's LOC step,
  failure row and Done when dropped §56.0 rule 5's `DEBT-nnn` exception; the rule is now quoted verbatim beside the
  parent's §44.2 row 26 budget line, one acceptance item superseding item 1's wording. .06 and .07 unchanged: PD-04's
  ladder (0.66, 1.22, 2.71, 2.00, 2.00; global 1.81), the 0.2 rule (`ORDER_GATE_TOLERANCE`), PD-57's two forms and
  KILL-VV-02 match §48.1, §48.2, §48.4 and §48.10, none changed since 65b1be5; the D1 logs name BD-058 only as
  BD-064's dependency (D1P-020); 0 dropped tokens, 0 flags.
- BD-550 (12 children) [substantive]: §47.3: .01's "Sign" paragraph stopped at R4's shortened text. It and the other
  children that call a FrankenChemistry-produced record signed (.03 and .09 for the counsel-signed `FactsOnly`/`Statute`
  basis, .05 for curator signatures and the counsel basis, .08 for counsel re-signing) now carry the restored "so such
  a record is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external
  custodian". One acceptance item each; .01's supersedes item 5's wording. D1 residue: cc_f5's cod_v2b #4–#6 landed
  in the design steps, unit tests and acceptance of .03, .04 and .08. But .03's scope-meet refusal
  (`FCHEM-DATA-RIGHTS-PURPOSE` for a commercial internal use of an `InternalOnly` ∧ `NonCommercialOnly` record) and
  its unrepresentable-conjunction denial, and .04's stale share-alike → T-QUARANTINE rule, had no failure row or Done
  when. They now have both, with one acceptance item each. .08's KILL-DATA-90 response is now §51.1 verbatim ("revoke
  and purge the artefact ... the affected source's grants freeze"). Seven properties over random inputs named no
  generator. Each now has a seeded generator (seed in `inputs`, case count [U], failing seed printed, never payload
  bytes) and one acceptance item: .01 (record round trip), .02 (admission over records and UTC dates around expiry),
  .03 (derivation DAGs with the conjoined-scope pair), .04 (one-step narrowing), .06 (≥ 8-byte payload windows), .07
  (audit equals evaluation) and .08 (renamed payload placements). .12 quotes §56.0 rule 5 verbatim (the row offered
  `DEBT-nnn` as a general alternative), with one acceptance item. .10 and .11 [wording only]: Inputs name BD-018.06 and
  BD-013.02, as .01, .04 and .05 now do too (BD-052.01–.04, BD-013.02/.03). R4's `rationale` question stands (default
  in force). `FCHEM-DATA-RIGHTS-PURPOSE` is unchanged in §29.6, and none of the new DATA codes fits a condition in this
  family. 0 dropped tokens, 0 flags.
- BD-561 (8 children) [substantive]: .07, the G-DATA-95 gate child, wrote no log at all ("None, because no journey
  consumes these reports"), and §56.0 gives gate checks the non-journey line (`"journey": null`, the fixture in
  `"stage"`). Each arm and direction now writes one JSON line with the full §56.0 field set (`bead` `BD-561.07`,
  `stage` `g-data-95/<arm>/<planted|honest>`, `outcome` from BD-018.06's non-journey list, with `PENDING` for a
  desk check, §50.0). A wrong-direction arm prints the arm, the lead and the census row; one acceptance item. .08's
  record-check, digest and date reruns log the same way (`bead` `BD-561.08`); one acceptance item. .01–.06
  unchanged: the §34.8 fields and sealing [U], Palle's V_e `IndirectUnderModel` with E′ and sol fraction
  `IndependentEndpoint` (`FCHEM-DATA-CIRCULAR-TARGET` left to BD-560), the four films as one dependence group,
  Serrano's thesis root, Vevere, the three requests and the OPEN-OWN-06 packet match §30.9, §34.1, §34.7 and §34.8
  (none changed since 65b1be5). No record is "signed" (§47.3 n/a: reports are sealed digest records). No D1 log names
  BD-561. `FCHEM-DATA-POOLING-UNREGISTERED` does not fit: G-DATA-95's dependence arm is a census count, not a pooled
  uncertainty (BD-559). 0 dropped tokens, 0 flags.
- BD-059 (11 children) [substantive]: BD-059.03's row freeze fired on KILL-VV-01 alone; live §40.3 and §54.10 now
  read "KILL-VV-01 or KILL-WEDGE-06 fires | Month 6 | Freeze new crates, new rows and all [F]/[M] lanes; work only
  wedge rows until the ratio holds". Step 10 quotes it, the freeze flag is set by either kill's record (BD-138,
  BD-135) and cleared only when the ratio holds [U], the crate and lane halves are left outside `check-chem-claims`,
  and the unit test, a new failure row, Done when and one superseding acceptance item (items 5 and 1's wording)
  cover both kills; the §51.1 KILL-WEDGE-06/KILL-VV-01 cells that still differ go to proposals. BD-059.04 gains the
  keyed-tally output that §51.1 names as KILL-VV-01's measurement ("`check-chem-claims` keyed tallies against the
  frozen keys"), which BD-138.02 reads and no child produced, with a unit test and one acceptance item. Seven
  properties named no generator: .01 (row round trip), .03 (rule-4 owner sets), .04 (registries; one-byte input
  mutations), .05 (battery supersets and floor removals), .07 (manifest permutations) and .08 (whitespace
  insertions) now state a seeded generator with seed in `inputs`, [U] case count and failing seed printed; .06's
  `permitted_uses` reorder is exhaustive (65 sequences); one acceptance item each. .11's LOC step had no §56.0 rule
  5 text: quoted verbatim with §44.2's `xtask` 3–6k row, a failure row, one acceptance item. .02, .09, .10
  unchanged: the 13 seed rows, PD-52, PD-450's five arms, PD-253 and PD-53 match §48.10 and §49.1–§49.4; cc_f5's
  cod_v2b #8 proxy-classification fix landed whole in .03 (step 9, unit test, item 6; no residue); 0 dropped
  tokens, 0 flags.
- BD-056 (6 children) [substantive]: .05's failure row ("A record digest that does not match the committed seal |
  Record rejected; rewritten from the seal") had no test. A record check now covers it: each digest equals the committed
  `data/chemdb/SEAL` and `data/chemreg` seal, and a planted altered digest is rejected and named. One acceptance item;
  .06 step 1 reruns it at the closing revision. [wording only] for the rest: .03 drops a stale line cite ("§32.2 (FACT,
  L7198–7203)"; §32.2 now starts at 7202, and its figures still match verbatim). .04's seal properties are named as
  BD-052.04's seeded generator (R6 gave it one). Inputs name the producing children: BD-052.07/.08 and BD-181.02/.05
  (.01), BD-054.05 and BD-053.03 (.02), BD-055.01/.03 and BD-054.09 (.04). D1P-012's non-blocking `check-substrate` in
  .02 (agy_i1 op 114) has landed. Unchanged: upstream without a fork, INV-DATA-05, NL-03, the §32.8 seal and
  append-only rule, and the OPEN-OWN-03 default match §32.4–§32.11 and §53.2. §47.3 n/a (seals are content digests,
  and nothing is signed). None of the new DATA codes fits (EMIT-* stay with BD-127's M1 emitter). 0 dropped tokens,
  0 flags.
- BD-450 (11 children) [substantive]: D1 residue in the container: D1P-023 moved the e2e fixture to BD-047's
  `ChemClaim`, but the Decomposition table still titled BD-450.10 "`SlotClaim`", and clause coverage item 11 and the
  outside-ancestry paragraph kept the BD-048 wait ("cited when BD-048 closes"); the table cell now matches the child
  and a Corrections paragraph records the live text (no BD-048 wait; P-450-1 moot). Three properties named no
  generator: .02 (policy row permutations) and .05 (interval pairs around the 2.29 K boundary, grant requests with
  and without an IR rule, offset prediction sets) state seeded generators with seed in `inputs`, [U] case count and
  failing seed printed; .07's `permitted_uses` permutation is exhaustive (65 sequences); one acceptance item each.
  .11's budget line paraphrased §56.0 rule 5's exception ("`DEBT-nnn` for correctness fixes"); the LOC step and a
  failure row now quote the rule verbatim, one acceptance item. .01, .03, .04, .06, .08–.10 unchanged: GR-0…GR-8,
  IR-1…IR-4 (z = 2.2414, 2.29 K, 0.445), PD-171's arms, the ≥ 10⁵-DAG PD-49 arm 2 and the fixture e2e match §6.3,
  §6.4, §6.9 and §48.9, none changed since 65b1be5; INV-CLM-12's `fix` is not added to the M0 CLM refusals because
  its `EvidenceActionPlan` type is BD-502's (M1, not an ancestor); no new §29.6 code fits a default here; R3's
  BD-450.10 item-1 question stays settled by item 4; 0 dropped tokens, 0 flags.
- BD-060 (8 children) [substantive]: D1 residue: cod_f2 #9's full-inventory fix to BD-060.03 landed in step 1, the
  unit test and item 2, but its failure table and property still covered only seed-registry rows; a failure row now
  names the later-registry, whole-registry and uncovered-registry cases ("fails closed"), and the non-deletion
  property runs on seeded base and candidate trees that include a non-seed registry and whole-registry removal. Two
  more properties named no generator: .02 (direction independence, seeded edits per `semantics` around the §48.13 K
  thresholds and the one-decade margin) and .04 (a duplicated valid close reason). Each states seed in `inputs`, [U]
  case count and a failing seed print; one acceptance item each. .08's LOC step now quotes §56.0 rule 5 verbatim
  with §44.2's `xtask` 3–6k and row 26's 4–8k, plus a failure row, one acceptance item. .01, .05–.07 unchanged: the
  §48.13 semantics, sealed-region scope and TARGET margins, PD-56, PD-451 (0.0052080443, 0.3840378682, 0.81928,
  0.7362, 0.0069, 0.9881), PD-452 (1e-15 vs 1e-14; 1e-13 honest), PD-58 and PD-59 match §48.10 and §48.13, none
  changed since 65b1be5; cc_v5's recheck confirms cod_f2 #9; 0 dropped tokens, 0 flags.
- BD-061 (7 children) [substantive]: BD-061.03's [U] default for "never generated in CI" scanned "CI workflow
  files", which §47.6 rule 1 forbids ("No workflow is created, enabled, dispatched or relied on for any check,
  build, test or release"); it now scans the one CI command in `docs/delivery/CI.md` (BD-003.02) and every script it
  invokes, with a two-way unit test (a planted external-tool call fails; the clean script passes) and one superseding
  acceptance item. BD-061.04 calls PD-62's planted record "signed"; it now quotes live §47.3's restored clause (a
  recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian),
  with a read-back unit test (transcriber and checker as attributions, no signer) and one acceptance item. .07's LOC
  step quotes §56.0 rule 5 verbatim, with a failure row and one acceptance item. .01, .02, .05 and .06 unchanged: FD-15
  under OPEN-VV-11's default, the §48.11 inventory (LSODA vs SciPy 1.17.1, n ≤ 9), CGO-04's never-loosen rule and the
  PD-60…PD-63 arms match §41.4, §47.4 and §48.11, none changed since 65b1be5; the deterministic-predicate property
  headings give their reason; no D1 log names the family; 0 dropped tokens, 0 flags.
- BD-064 (9 children) [substantive]: container: the "Dependency outside the ancestry" paragraph predated D1P-020
  (§56.3 now lists BD-059); a Corrections paragraph records P-064-1 closed, the BD-064.06 row gains BD-059.02, Plan
  references gain BD-059. BD-064.06: Inputs named the bead, not the producer: now BD-059.02 (`fchem-claims.json`, new
  edge .06 → BD-059.02); its tested §37.3 rule "A journey cannot print a number that has no registry row" had no
  failure row: added, with the plan's missing §29.6 code as [U]; one acceptance item. BD-064.08: cc_f5's cod_v2b #10
  fix landed whole (item 1 in place, item 4's lead-in gone, R3's `bead` question resolved), but item 4's
  "byte-identical to their pre-test state" was untested: design step 3 digests the maintained `data/journeys/` and
  `INDEX.toml` before and after, with a failure row, Done when and one acceptance item; Inputs names BD-018.06.
  BD-064.02 and .04: properties over random trees and stage graphs named no generator: seeded generator, seed in
  `inputs`, case count [U] (one acceptance item each). .01, .03, .05, .07, .09 unchanged: outcome rules, six-dependency
  target, INV-WEDGE-02 check, four arms both ways and the budget line match §37.1–§37.3, §44.2 row 26 and §44.4; no
  §41.5/§40.1/§54.0 citation; 0 dropped tokens, 0 flags; VERIFY OK.
- BD-604 (8 children) [substantive]: BD-604.01's long lines 26–29 (up to 362 columns) were the five-property table
  indented under step 1, so each row read as prose; the table now sits at the margin as table rows, no token lost.
  Against §45.5 the replay-scope row had dropped "`one-host` (fixed host and partition)" and the `Statistical`
  mapping ("a stochastic-estimand declaration whose runs carry the scope their seeds give (kinetic MC: `same-isa`
  per seed)"); both restored, with a §45.1-mapping unit test (a `Statistical` operation without an estimand is
  refused, fail-closed [U]). Generators for .01 (exhaustive over the 13 enumerated values, seeded for estimand and
  portability), .02 (provenance chains) and .03 (row permutations); .04 states seed in `inputs`, [U] case count and
  seed print. .08's LOC step quotes §56.0 rule 5 verbatim with a failure row. One acceptance item each (two on .01).
  .05–.07 unchanged: rule 5 (`FCHEM-CLM-BOUND-UNPROVEN`), the G-VV-103 and CG5-01 map arms with PD-483, OPEN-SUB-102
  and the e2e's `bead` = `BD-604.07` match §45.5, §50.3 and ADR-107, none changed since 65b1be5; the R3 BD-604.07
  question stands; no D1 log names the family; 0 dropped tokens, 0 flags.
- BD-065 (7 children) [substantive]: container: the "Dependency outside the ancestry" paragraph predated D1P-020;
  a Corrections paragraph records BD-059 as an ancestor through BD-064 and P-065-1 closed. BD-065.06: agy_i1's
  D1P-020 op changed Inputs and item 1 ("the index is checked directly against BD-059's fchem-claims.json row") but
  no design step did the check: step 4 checks the printed index against its row in BD-059.02's file (§37.3 "A
  journey cannot print a number that has no registry row"; which row stays [U], fail-closed), with a failure row and
  Done when; Inputs name BD-064.06, BD-018.06 and BD-059.02; one acceptance item. BD-065.07: cc_f5's cod_v2b #11 fix
  landed in step 2 and item 1, but item 4's planted windows were in no test: an e2e "Window check both ways"
  (missing and stale receipts unmet, honest met; one line per merge) and a Done when naming the commit-bound window
  (§37.5 row 7); one acceptance item. BD-065.02: the failure row "A card without its licence tier: Load refused" had
  no test: tested both ways (§37.2; code [U]); one acceptance item. .01, .03–.05 unchanged: the six §39.11 stages,
  §31.5's exact forms (56 105, 4 201.7, `count_water`), K-VER colour, `FCHEM-NUM-OVERFLOW`, the seeded metamorphic
  cases and the three arms both ways match §31.5, §37.1–§37.5 and §45.4; R3's BD-065.06 `bead` question stands (item
  4 governs); 0 dropped tokens, 0 flags.
- BD-062 (8 children) [substantive]: BD-062.01's ceiling order (`one-host` < `same-isa` < `cross-isa`) omitted
  §45.5's fourth replay scope, so a `none` row had no rank; `none` now sits below `one-host` and never exceeds a
  ceiling. Three properties named no generator: .01 (scope lowering, seeded rows with random owner sets including
  fs-thermochem), .02 (seeded ISA matrices) and .04 (seeded honest and planted `.rs` snippets moved across scope);
  each states seed in `inputs`, [U] case count and seed print. .08's LOC step quotes §56.0 rule 5 verbatim with
  §44.2's `xtask` 3–6k and row 26's 4–8k, plus a failure row. One acceptance item each. .03, .05–.07 unchanged: the
  goldens registry under GOLDEN_POLICY, R4's `FCHEM-NUM-OVERFLOW` and mismatch tests, the single-ISA branch with the
  deferred cross-ISA arm never `PASS` (OPEN-SUB-102; §54.0 rule 2) and the PD-39, PD-40, PD-41 arms match §45.4,
  §48.8 and §54.10, none changed since 65b1be5; no D1 log names the family; 0 dropped tokens, 0 flags.
- BD-066 (8 children) [substantive]: BD-066.08: cc_f5's cod_v2b #11 residue copied BD-065.07's child number, so step
  2 and item 1 started the gate window at "BD-066.06's merge-check step", but BD-066.06 is the planted arms and the
  transcript runs in the merge checks in BD-066.07 (its step 3): the body now names BD-066.07, and one acceptance item
  supersedes item 1's child ref. Item 4's planted windows were in no test: an e2e "Window check both ways" and a
  Done when naming the commit-bound window (§37.5 row 7). BD-066.04: the failure row "A plan claiming 'resolves' at
  M0" had no test: unit test added (step 5's default; §7.6). Properties over random inputs named no generator: .03
  (requirements), .04 (id subsets), .05 (source-text variants) state a seeded generator, seed in `inputs`, case count
  [U] (one acceptance item each; .04's shares the row's item). BD-066.07 [wording]: Inputs name BD-064.06 and
  BD-018.06. .01, .02, .06 unchanged: MR47 `FCHEM-DUR-SERVICE-LIFE` [402] (`FCHEM-DUR-BELOW-TESTED-T` accepted),
  the six cited ids plus §39.8's three, PROT-AGE-06's dark control, DUR0 `Absent` (first_phase M2) and the three arms
  both ways match §7.6, §23.3, §37.4, §39.8 and §39.11; R3's BD-066.07 `bead` question stands (item 4 governs); 0
  dropped tokens, 0 flags.
- BD-067 (9 children) [substantive]: BD-067.09: cc_f5's #12 fix rewrote step 3 and item 5, but the Purpose kept the
  pre-D1 §40.1 wording ("months 0–1 permit … and the worker stage refused"); it now quotes live §40.1 months 0–1
  ("no worker claim: the worker stages are `Absent` while their owner crate does not exist (§37.3; BD-067), then
  `Refused(FCHEM-WK-NOT-ADMITTED)` from BD-130 until G-WK-01") and month 2 verbatim. Items 4 (#11 windows) and 5
  (#12 `Absent` set) were in no test: two e2e checks both ways (missing and stale receipts per profile; a worker stage
  `Refused`, `Evaluated` or `Failed`, a missing and an extra stage), a failure row and a Done when naming both; one
  acceptance item. The other children match the row: .01 declares stages 5–11 `Absent` with BD-130 owning the M1
  refusal, .07's arm fails a green worker stage, .08's run asserts `Absent`. BD-067.02: the failure row "A synthetic
  card written into `data/chemdb`" had no test: corpus digests before and after, a planted card both ways (§32.4;
  NL-03); one acceptance item. BD-067.06: "generated exact rationals" named no generator: seeded, seed in `inputs`,
  case count [U]; one acceptance item. BD-067.08 [wording]: Inputs name BD-064.06 and BD-018.06. .03–.05 unchanged:
  GF-02a (2 kJ/(kg·K), 200 kJ/kg over 26–30 °C), `w_pcm` = 3/10 via K-VER with `FCHEM-NUM-OVERFLOW`, 60 kJ/kg as a
  Prior and the real-anchor `NoClaim` match §38.4 and §38.8; R3's BD-067.08 `bead` question stands (item 4 governs);
  0 dropped tokens, 0 flags.
- BD-063 (9 children) [substantive]: BD-063.01's long lines 38–65 (up to 246 columns) were the 29-gate table
  indented under step 1, read as prose; it now sits at the margin as table rows, no token lost, and the property
  heading's reason fits a checker (wording). BD-063.08 did not carry KILL-VV-01's rule "a missing or empty
  denominator cannot qualify" (§51.1) or the freeze timing ("frozen at M0 exit by BD-063 before M1 work opens"); it
  now quotes the row and the new month-6 freeze ("KILL-VV-01 or KILL-WEDGE-06 fires | Month 6 | Freeze new crates,
  new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds", §40.3, §54.10), says that freeze waits
  on KILL-VV-01's ratio over these keys (matching BD-059.03 step 10), refuses an empty key set, and its untested
  absent-key row and the new row get unit tests over a fixture `fchem-claims.json`; the selection default names
  G-WEDGE-01's rows (§37.5); two acceptance items. Container Plan references add §37.5, §40.3, §51.1, §54.10 and
  BD-135. §54.0 rule 5's no-data ceiling: no edit, because M0 runs months 0–2 (§54.2), before the month-3 branch
  record (D-003; BD-610 in M1), and the 29 records are model-free gate measurements under their own rules; M1+
  exits carry the inventory (BD-142.13, BD-180). .02–.07, .09 unchanged: 11 + 5 + 13 records, G-RUNG-01 bundle, 45
  rows (18/17/10) and G-VV-100 fixtures match §48.14, §50.0 and §50.2; cod_f2 and agy_i1 only cite BD-063's record
  form; 0 dropped tokens, 0 flags.
- BD-071 (6 children) [substantive]: container (wording): its "Dependencies outside the ancestry" paragraph predates
  D1P-022; a Corrections paragraph states the plan edge BD-071 → BD-017 (§56.3 row) closing P-071-1, so BD-071.04
  runs `check-schedule` (BD-017.05) without a wait, and P-071-2's rejection (BD-071.05's gate rerun a non-blocking
  hand-off). BD-071.01, .02: the failure row "a record written without the owner's written answer and before the
  deadline" had no test: tested both ways (planted record fails, honest ADR or dated default-governs record passes;
  §53.0 rules 2, 4), Done when; one acceptance item each; Inputs name BD-001.02. BD-071.03: KILL-PORT-02's row had no
  test: an order check both ways against the month-2 list of `registries/schedule.toml` (BD-017.03); it gains the
  same validity row and test, and the row quotes §51.1's response ("Freeze the crate; merge it or delete the plan row
  (BET-03)"); two acceptance items. BD-071.04: the G-SUB-05 row "a crate on a retired row" had no test: under the
  merges branch `check-schedule` passes the honest amended schedule and fails a planted retired-row crate, the
  not-required record otherwise; Inputs name BD-017.03 and .05; one acceptance item. BD-071.05: the licence row is
  split by owner: its gate half is BD-054's G-DATA-06 arms (BD-054.10; not an ancestor, per D1P-022), and its record
  half (a tier move recorded in force before `check-corpus-licenses` re-ran on the moved packs, step 2) is a new row
  tested both ways; the validity row and test per part (month 1); Inputs name BD-013.01, .02, .04; two acceptance
  items. BD-071.06: the "silent close" row had no test: planted silent close, agent ruling (§53.0 rule 2) and
  over-reaching partial reply (rule 5) fail, honest rows pass; step 3 names BD-142.13 as a reader that is not a build
  bead; one acceptance item. Checked against §33.2, §44.3, §48.14, §50.1, §51.1, §53.0, §53.2 and §54.13 (none of
  them changed in the PRP integration); PRP Q#1's BD-071.05 item 4 governs (default confirmed); no property tests
  (records only); 0 dropped tokens, 0 flags.
- BD-073 (6 children) [substantive]: BD-073.04: the check matched each hit's licence-evidence hash against
  `licence-map.toml`, which maps licence strings to tiers and holds no hashes (§33.3); the hash is now matched against
  BD-013.02's source register where the source is registered, and the tier against `licence-map.toml` (INV-DATA-08,
  quoted). The record's fields went unchecked: item 5 checks value, artefact, commit and date ("a recorded measurement
  against its threshold", §50.0) and the on-failure text (§50.1). Three more scratch-copy controls (tier-mismatch,
  register-hash-mismatch, record-commit-missing; seven in all), failure rows and Done when follow; Inputs name .01,
  .02, BD-013.01, .02; two acceptance items (one supersedes item 1's hash clause). BD-073.05: rows "the record names
  a branch" and "a hit written into `data/chemdb`" (§34.4) had no tests: both ways on scratch copies (a planted
  branch-naming record; `data/chemdb`'s git tree hash at the bead's first and last commits against a planted write);
  one acceptance item. BD-073.01, .02 (wording): Inputs name BD-014.01–.03, BD-015.01–.03 and BD-013.01, .02;
  step 3's [U] default states the hash and tier sources as above. BD-073.03 (wording): e2e names .04 item 5, and
  routes the "zero series and no lab" row to BD-123 and BD-610.10 as a month-3 branch consequence (OPEN-OWN-06), not
  a defect to plant here. Container (wording): Plan references reflowed to 118 columns. BD-073.06 unchanged:
  OPEN-DATA-11/-12 and OPEN-OWN-06 defaults, the BD-560 (§34.7) hand-off with its default, "No compute beyond
  hashing." match §34.1, §34.5 and §53.1. Checked against §33.2, §33.3, §34.1, §34.2, §34.4, §37.5 row 9, §50.0 and
  §50.1 (none changed in the PRP integration); no PRP or D1 item names BD-073 beyond D1 Q#3 (default confirmed); no
  property tests (records only); 0 dropped tokens, 0 flags.
  - Question: BD-073.04's title and archive item 4 say hit hashes "match licence-map.toml", which holds no hashes;
    default used: hash against BD-013.02's register where the source is registered, tier against
    `licence-map.toml`, unmapped T-QUARANTINE (fail closed).
- BD-077 (12 children) [substantive]: BD-077.04: step 6 put every incomplete item at `science: None`, but the §43.2
  sketch gives `science` as "completed science, or declared logical-checkpoint prefix" with `science_digest` scoped to
  it (§43.3; G-WK-100's checkpoint replay), so the wire could not carry a prefix: now a prefix or `None`, no claim
  either way (INV-WK-11), both round-tripped; a cancelled `BatchEnd` names its batch and carries `completed` (§42.5
  step 2; §43.6 table; BD-081.03 emits it); the keyless-result row tested both ways (code [U]); two acceptance items,
  one superseding item 1. BD-077.05: §22.3's `Cancelled{ drained: bool }` conflicts with §42.5 step 3's
  `RunOutcome::Cancelled { reason, completed }`, which BD-081.08 and BD-081.16 record: [U] with §22.3's form as the
  default, the conflict handed to BD-077.10's `CONTRACT.md` (proposal below); the verdict-field row tested both ways
  by an exhaustive field-list test; one item. BD-077.03: restated the §43.2 kind purposes, `Cancel { batch, reason }`
  (§42.5 step 1) and §42.4's relative budgets ("never absolute wall-clock deadlines"), with a no-clock encode test;
  the eighth-kind and short-prefix (INV-ID-09) failure rows tested both ways; the history-order property seeded; the
  132-column sketch span is now a fenced block (its token kept in a new acceptance item); Inputs name BD-025.01/.02,
  BD-032.04/.05 and BD-604.01; three items. BD-077.02: a length past the remaining bytes (G-WK-100's "malformed
  lengths") is refused before allocation under a [U] default `FCHEM-WK-FRAME-MALFORMED`, tested both ways; the
  allocation-bound property seeded; one item. BD-077.06, BD-077.07: generator (and .06's fuzz mutator) seeded, seed
  in `inputs`, failing seed printed (§56.0 rule 3); one item each. BD-077.10: `CONTRACT.md` also names the open field
  types and the `Cancelled` conflict; Inputs name BD-604.03; one item. BD-077.08 [wording]: cc_f5's #15 fix dropped
  the crate name `fchem-packs`; restored beside `fchem-fsim-client` (BD-053.02's crate). BD-077.01, .09, .11
  [wording]: Inputs name BD-076.01/.02, BD-025.03 and BD-018.01/.06. .12 unchanged: reruns every child, own `bead`
  ref, `kind:receipt`, the §44.2 row 21 1.5–3k LOC rule verbatim (§56.0 rule 5); no PRP entry names the family; 0
  dropped tokens, 0 flags.
  - Proposal: reconcile the cancelled `RunOutcome` variant, because `fchem-wire` (BD-077.05) builds §22.3's form and
    the client (BD-081.08, BD-081.16) records §42.5's, which cannot both compile against one enum; plan text: §22.3
    "pub enum RunOutcome { Completed, Cancelled{ drained: bool }, Invalid{ cause: InvalidCause }," and §42.5 step 3
    "The client records `RunOutcome::Cancelled { reason, completed }`."
  - Question: which code refuses a length larger than the remaining bytes, and an `ItemResult` payload missing its
    `ResultKey` (the §29.6 WK row's -FRAME-MALFORMED covers "trailing bytes, bad frame hash or unknown request kind"
    only); default used: `FCHEM-WK-FRAME-MALFORMED`, nothing allocated or decoded.
  - Question: how a declared logical-checkpoint prefix's scope is marked inside `ScientificResult`; default used: no
    wire field beyond the §43.2 sketch, the scope encoded as the worker declares it (BD-079) and named in
    `CONTRACT.md`.
- BD-074 (6 children) [substantive]: BD-074.02: CHECKS.md listed only §47.5 rows, but BD-074.03's docs test fails
  every `xtask` subcommand without an entry, so `cargo xtask ci` (BD-027; arms BD-027.06) and the `xtask journey`
  runner (BD-064; arms BD-064.07) would fail it: both get five-field entries; Inputs name BD-027.01, .02, .04, .06
  and BD-064.06, .07; one acceptance item. BD-074.05: Inputs cited BD-018 for the receipt schema, which is BD-064's
  (`JourneyReceipt`, BD-064.01; canonical JSON under `ledger/journeys/`, BD-064.02; executed example receipt
  BD-064.08); BD-018 owns `journey.toml`. Its rows "L3-RANK or L4-COUPON used" and "a status document calls a
  partial capability implemented" had no tests: both ways on scratch READMEs (`check-maturity`; a status check [U]
  over the seven §0.2 items); two acceptance items. BD-074.01: rows "a record cited but absent" (§56.0 rule 1) and
  the `PENDING` rule (§50.0) had no test: an index check both ways, a new failure row; Inputs name BD-016.01–.04,
  .07, BD-027.01, .04; one acceptance item. BD-074.04: "a record differs from App. J" untested: the diff fails a
  one-word change and a dropped source column; Inputs name BD-003 and BD-027.04, with App. J as plan text; one
  acceptance item. BD-074.03 (wording): Inputs name BD-017.01 and BD-027.02. Container (wording): its Corrections
  paragraph predated D1P-021 (BD-074 → BD-064, §56.3 row): a second Corrections paragraph states the edge and the
  direct citation (BD-074.06 item 4); Plan references reflowed. BD-074.06 unchanged: "No compute beyond the docs
  test, through rch.", the hand-offs and R5's superseding item match §0.2, §47.5, §54.2 and App. J ADR-015…019
  (none changed in the PRP integration; PRP Q#1 confirms BD-074.06's item). No property tests (docs only); 0 dropped
  tokens, 0 flags.
- BD-078 (8 children) [substantive]: BD-078.03: nothing tested the "2-crate wire closure" clause or acceptance item 2
  (a full `.deps/asupersync`, no other sibling clone): a closure check over `cargo metadata --locked` finds exactly
  `fchem-wire` and `fchem-elements`, "with no molgraph and no franken_networkx on the worker side" (§43.1 "Shared
  crates"), no other `.deps/` sibling and a non-sparse asupersync clone ([U] mechanism); one acceptance item.
  BD-078.04: the G-SUB-04 row (tokio, `asupersync-tokio-compat`, async-std, smol) ran honest only: a [U] tokio fixture
  fails `cargo tree -i` and the real manifest passes (§42.7); one item. BD-078.01: the branch rows had no test: the
  opening check runs on a PASS fixture (PASS) and a KILL-WK-03 fixture (gated, nothing closes), and the gated record
  cites the manifest's §43.4 fail-closed line (§56.7 item 5); one item. BD-078.02: the run-from-outside row tested
  both ways (salt and caps seen inside, a `--manifest-path` run flagged); one item. BD-078.07: the lock-rewrite row
  tested both ways through BD-020.16's plant; one item. Inputs name the producing children: .01 BD-008.03/.05 and
  BD-016.01/.02/.04; .02 BD-008.01/.02, BD-003.06, BD-004.02; .03 BD-006.01/.02/.05, BD-020.02/.03, BD-076.01,
  BD-077.12; .04 BD-006.01/.03/.05, BD-020.15; .06 [wording] BD-076.01, BD-077.12; .07 BD-020.06/.08/.16, BD-016.02.
  The archive cited BD-005 (the G-SUB-01 compile receipt) for the `.deps/` clones; .02 and .03 now name BD-004.02,
  which creates them, and the container's Plan references add BD-004. Container [wording]: the 119-column Purpose
  line reflowed and the Evidence's broken `cargo metadata --format-version 1 --locked` span rejoined, Done-when
  untouched. .05, .08 unchanged: INV-WK-09's fs-matdb-store fixture, the verbatim Worker-1 4–8k budget line and the
  evidence list match the §43 table, §44.2 and the archive; no PRP entry or D1 fix names the family (D1 Q#106–108
  defaults confirmed); 0 dropped tokens, 0 flags.
  - Question: the PD id for BD-078.04's tokio fixture (G-SUB-04's only planted arm is a `Cx` import in
    `fchem-rung-network`); default used: the fixture is the planted arm, as BD-078.05's fs-matdb-store fixture is
    for INV-WK-09.
- BD-192 (4 children) [substantive]: BD-192.03: a missing measurement only blocked the record, so KILL-WEDGE-01 could
  pass its week-2 date unrecorded; §54.0 rule 3 ("An unmeasured kill fires at its date and is recorded
  `UNMEASURED-KILLED`, kept apart from `MEASURED-MISS` (E036; D-004). Its fallback was written in §51 before it
  could fire, and ships unchanged.") is now step 2a: an unmeasured trigger at week 2 fires it `UNMEASURED-KILLED`,
  never rewritten later, and the bead stays open. The kill result had none of rule 7's three status fields: step 2b
  adds test disposition, conclusion (`Inconclusive`) and PRP-044's action, quoted ("until a kill has a registered
  policy, its §51.1 fallback is that policy …"): `Stop` on in-process consumption of Cx-bearing crates when it fires,
  `Continue` when it does not. Unit tests for the three cases, two failure rows, log fields and Done when follow;
  two acceptance items. BD-192.04: the re-check covers the three fields and an unchanged `UNMEASURED-KILLED` record;
  one acceptance item. BD-192.01 (wording): step 2's `Unavailable` path points at the rule 3 record. Container
  (wording): Purpose reflowed (a 119-column line); Plan references add §54.0 rules 3 and 7; the Corrections paragraph
  notes that D1P-035 removed `crate:xtask` and D1 Q#93's standalone-script default was confirmed. BD-192.02
  unchanged: drag, conflicts, the RISK-04 package-id and shim-share readings and R4's tests match §42.7, §51.1,
  §52.1 F4 and §52.2, and PRP Q#2 and Q#3 confirm its defaults. Checked against §37.5 row 5, §50.0, §51.1,
  §54.0 rules 3 and 7 (rule 7 changed in the PRP integration), §54.1 row 11 and §54.12; the classifier states no
  invariant, so it has no property test; 0 dropped tokens, 0 flags.
  - Proposal: add the unmeasured form to BD-192's Done-when, because §54.0 rule 3 fires the kill at week 2 while
    "each with value, artefact, commit and date" can then never hold, so BD-192 and its dependent BD-075 stay open
    forever; plan text (§56.3 row BD-192): "past any §51.1 threshold (> 90 s, > 20 %, > 10 working days)
    KILL-WEDGE-01 fires and its amended fallback is recorded"; proposed addition after it: "; a measurement not run
    by week 2 records KILL-WEDGE-01 `UNMEASURED-KILLED` with its fallback (§54.0 rule 3)".
  - Question: may BD-192 close on a week-2 record whose kill is `UNMEASURED-KILLED`? Default used: no (fail
    closed); the record is written at week 2 and the bead stays open until every row is measured.
- BD-183 (11 children) [substantive]: BD-183.05 listed five accounting quantities, but §46.3's Accounting row also
  names CPU entitlement and the "charged-memory peak (as the boundary reports it)". It also called BD-602 "an
  ancestor of BD-606, not of this bead" [U], but BD-030's row depends on BD-602, so BD-602 is in the ancestry. Now:
  the full row verbatim, with the §46.7 currency rules (CPU seconds a `ps` diagnostic on `macos-dev`; failed attempts
  stay charged; a retry clears no charge). Inputs are BD-602.01 and BD-030.03. A seeded charging property moved here
  from .03, which builds first, and a receipt check runs both ways (2 acceptance items). BD-183.06/.07/.08: the gate
  records said "`fchem-ledger` from M1", which predates D1P-025's §50.0 rule ("M1 gate beads outside `BD-084`'s
  descendants close on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142`
  ingests"). All three now follow it. .06 also gets §46.3's fixture form ("first-party code, no descendants, a fixed
  allocation and an exit backstop"). Its receipts name the host class (§50.1) and "the limit that mechanism actually
  enforced". New sibling edge .06 → .05, because the arms are "each stopped and charged" (2 items). .07 asserts that
  no child is spawned, runs the honest control on a fixture qualified class [U] and names PD-250's G-SUB-100 half as
  BD-606's (1 item). .08 said "uninterrupted outcome set"; §42.6 says "receipt set". It now also checks the 12 fed
  oracles with the OPEN-VV-09 limit, logs seeds in `inputs`, checks the report both ways ("all interleavings") and
  runs nightly through the DSR CI command (2 items). BD-183.09: the OPEN-SUB-100/-170 defaults were shortened. They
  are now verbatim from §53.1, with KILL-SUB-03's §51.1 consequence ("never as a measured KILL-WK-03 miss") and
  §46.1's "before affected work" and `Unavailable` list. A record check runs both ways with three plants (2 items).
  BD-183.10 said production arms on an unavailable class are `Unavailable`, which an implementer could apply to
  `macos-dev`. It now states that the in-process legs run on `macos-dev` (§42.6; §46.1; BD-606 row) and adds a
  record check with three plants (1 item). §56.0 rule 3: seeded properties with seed in `inputs` and a [U] count in
  .01 (plus a §46.6 rule 7 signalling test and BD-026.04/.05 tool declaration), .02 (enumerated grants plus a seeded
  over-grant generator), .03 (also a 14 GiB ceiling test and a no-hard-cap receipt check both ways) and .04
  (metamorphic, plus an over-TARGET flag test); 1 item each. BD-183.11 gathers the §50.0 records with no ledger wait
  (1 item). Wording: .01's broken code span `crates/fchem-runtime/tests/fixtures/`, `policy` null in every child,
  producing children named in Inputs. Container: the Decomposition row adds .05 to .06; a Corrections paragraph; Plan
  references add §50.0, §51.1, BD-063 and BD-142. 0 dropped tokens, 0 flags.
  - Question: which §29.6 code does a spawn (and BD-030.04's `enter`) refuse an unset or over-grant
    `RAYON_NUM_THREADS` with? None is registered; default used: refused before any child starts, reusing BD-030.04's
    refusal [U]; no code minted.
- BD-079 (16 children) [substantive]: D1 residue: the container's Evidence and .03, .10, .11, .14 and .16 still wrote
  the four `gate_evidence` records as "`fchem-ledger` from M1", the rule §50.0 replaced in beads D1 ("M1 gate beads
  outside `BD-084`'s descendants close on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form)
  that `BD-142` ingests into `fchem-ledger` at the M1 exit"); each now writes and checks that form with a stale-record
  case, Inputs BD-059.04 and BD-063.02–.04; container Corrections paragraph. BD-079.01: golden pairs carry the §43.2
  response kinds; `Hello` refuses a version mismatch `FCHEM-WK-VERSION-MISMATCH` (§43.6 rule 6) and reports the
  `fs_la::gemm` values as built (§41.7 FACT); `Describe` manifests carry operation id, schema version, units and
  domain (§43.6); acceptance item 2's diagnostic labelling is main-side (INV-WK-09; BD-082.01), and the worker test
  is that no response type has a claim, verdict, colour or gate field; two items. BD-079.02: the in-memory check
  covers the §32.8 tuple with `composite_manifest_digest`, tested by a manifest-only change (D03); no retry until the
  bump (§43.3); tamper property seeded; Inputs BD-077.03, BD-052.04, BD-056.04; two items. BD-079.03 also quotes the
  §50.1 row ("Gate stays red") and §54.3's KILL-WK-03 deferral of G-DATA-07 with owner BD-079. BD-079.04, .06, .08:
  properties over random inputs seeded, seed in `inputs`, [U] case count, failing seed printed (§56.0 rule 3); one
  item each, .06's also carrying GF-01. BD-079.06, .09: "the GF-01 point" and GF-03's inputs were undefined; the
  fixture inputs App. K points to (R1 §3.3, B3 GF-1/GF-3) are carried as [U]; .09 asserts 0.3894 on the ISO 815-1
  basis (§23.5; §36.4), one item; both note the CG2-01 worker half and its §54.3 deferral. BD-079.10, .11: §48.4's
  `fs-mms` harness and CG1-02's asymptotic-range rule via BD-058.05, the 0.2 bound read from BD-058.03's tolerance
  file, never a literal or the global fit (PD-04's 1.81 rejected); .11 adds the hand-derived forcing with its
  discrete-residual self-check (OPEN-VV-02 default), tested both ways; two items each. BD-079.12: the binding list
  omitted §41.7 item 3's "resolved package sources and features" and build-script inputs; added with writer refusal
  tests; Inputs BD-017.01, BD-078.02, BD-004.02/.05/.06, BD-603.03; the durable store is BD-084's [U] (proposal);
  one item. BD-079.14: §50.1 row and consequence quoted, Inputs BD-603.03; one item. BD-079.16: §56.0 rule 5 and
  §44.4's G-SUB-07 LOC rule quoted verbatim with a LOC step, the attestation's `ReceiptStore` entry cited when BD-084
  closes, KILL-WK-03 row adds G-DATA-07 and CG2-01/02; one item. BD-079.13 [wording]: the stage span broken as
  `build| verify-after` rejoined, §41.7 FACT receipt-tool background, Inputs BD-181.02/.05. BD-079.15 [wording]:
  Inputs BD-018.06, BD-077.11. Container [wording]: Plan references add §32.8, §44.4, §48.5, §53.1, §54.3 and eight
  beads. .05 and .07 unchanged: .05's thermal paths and DR-X2-15 match §43.1 and §38.2 row 6, its known-answer gap
  already [U]; .07's three lowering routes match the Done-when, its property per fixture, not random; no PRP entry
  names the family; 0 dropped tokens, 0 flags.
  - Proposal: add BD-084 to BD-079's dependencies with WP-21 in WP-26's §55.1 Draws-on, or amend §41.7 item 3 as
    D1P-025 amended §50.0 (a candidate-bound `docs/delivery/` artifact that BD-142 ingests), because the durable store
    is BD-084's `ReceiptStore`, neither ancestor nor descendant of BD-079, and WP-26 draws on WP-23–WP-25 only; plan
    text: "It is stored in the durable store (§42.8) and is not just a salt string."
  - Question: how the worker fills `ExecutionReceipt.attestation` when the artifact binds its own executable digest;
    default used: never computed by the worker, taken from the verified attestation at spawn (BD-081.09).
  - Question: whether GF-01 is evaluated on the Hongda card or its own one-branch card; default used: the GF-01 card
    on the same rebuild-and-wrap path, the Hongda card carrying the 2π–40π rad/s band checks.
  - Question: how the worker-workspace CG1 studies reach the main-workspace `fchem-vv` fitter (the worker closure is
    the 2-crate wire closure, §43.1); default used: per-level errors logged as JSON lines, fitted main-side.
- BD-606 (15 children) [substantive]: D1 residue: the five gate children (.08–.12) said "`fchem-ledger` from M1,
  §50.0", which predates D1P-025's §50.0 rule ("M1 gate beads outside `BD-084`'s descendants close on candidate-bound
  `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests"); BD-606 is outside BD-084's
  descendants, so all five now follow it (one superseding item each). BD-606.12: its honest column and item 1 ran
  "cancellation and terminal-intent handoff" deadlines, but §42.6 gives the terminal-intent handoff legs to BD-607; it
  now runs the cancellation deadline under a saturated pool and leaves the handoff to BD-607, adds the stalled
  `FinalizationPending` case (§50.1 "stalled pending"), a test both ways for its untested row ("A relevant shutdown,
  scheduler, storage or profile change invalidates this receipt"), §50.1's "Withhold the affected qualification" and
  its "after relevant changes" rerun (2 items). BD-606.08: the planner refusal named no code; it is now
  `FCHEM-SUB-HOST-UNQUALIFIED` (§46.3; §50.1 G-SUB-08 row), with a partial-receipt (fixture `linux-rlimit`) test for
  "opens only the arms its receipt covers"; container clause 19 adds .08. BD-606.09 carried only the grandchild
  fan-out, but §46.6 runs "the battery … scaled" on a class without a hard boundary: every other arm is now scaled,
  refused before launch or `NotApplicable` [U], with a plan check both ways; it, .10 and .11 now run nightly (§50.1:
  "nightly science arms from M1 (BD-606)"; G-SUB-08 "Nightly"). BD-606.14: PRP's §54.0 rule 7 change ("until a kill
  has a registered policy, its §51.1 fallback is that policy") now gives KILL-SUB-03 and each result its three status
  fields, KILL-SUB-03 recorded per class "from its first process-half disposition" (§54.2), and a record check both
  ways (1 item). BD-606.05: the ≤8 eligible-CPU refusal row and rule 7's namespace-reuse ban had no test; both now run
  both ways. BD-606.06: rule 5 ("No estimate keeps a kernel in process") gets an underestimate test both ways and a
  hard-limit receipt check. BD-606.13: the heavy child stage is a [U] fixture child kernel in
  `data/journeys/j-a-01-touch/`'s schema (§56.0 rule 3; BD-606 precedes BD-081), its refusal checked both ways.
  BD-606.04: a `cooperative-exception` build receipt covers nothing hard (§46.1), checked both ways. BD-606.07: a
  `prlimit`-under-default arm both ways. §56.0 rule 3: seeded generators, seed in `inputs`, failing seed printed and
  [U] case counts in .01, .02, .03, .06, .08 and .12. OPEN-SUB-100 (.04), OPEN-SUB-170 (.07), OPEN-SUB-05 (.06) and
  OPEN-OWN-02 (.11; §53.2, was §53.1) are now verbatim. One acceptance item per changed child (.12 two). Wording:
  Inputs name the producing children (BD-183.01–.10, BD-602.01–.03, BD-003.06–.08, BD-026.04/.05, BD-029.01–.06,
  BD-030.03/.06, BD-067.01/.02); `policy` null in every child; two broken `stage` code spans fixed (.10, .12); .15
  checks the §50.0 record form and the rule 7 fields. Container (wording): two 120-column lines reflowed; a
  Corrections paragraph; Plan references add §49.3, §50.0, §51.1, §53.2, BD-063 and BD-067. The PRP log's five BD-606
  mentions (PRP-015 FW-38, PRP-028 BD-180.09, PRP-012 FW-19.01, PRP-053 BD-075.05 twice) cite BD-606 as a host or
  recorder; no BD-606 edit follows from them. Checked against §42.6, §46.1, §46.3, §46.6, §46.7, §50.0, §50.1, §51.1,
  §53.1, §53.2, §54.0 rule 7, §56.0 and §56.7 item 5; 0 dropped tokens, 0 flags.
  - Question: which §29.6 code refuses a protected-cgroup namespace reused while a receipt can refer to it (BD-606.05;
    §46.6 rule 7)? None is registered; default used: refused before creation, no code minted.
  - Question: which portfolio action does a fired KILL-SUB-03 record on a candidate class, which has no registered
    policy (§54.0 rule 7)? Default used: its §51.1 fallback's `Stop` for jobs not bounded by construction on that
    class, `Continue` when the class qualifies, with §46.1's reopening on a later G-SUB-100 pass as the condition.
  - Question: are the cgroup-migration, quota-only attestation and kernel-task-cap arms of G-SUB-100 `NotApplicable`
    on `macos-dev`, which has none of those mechanisms (BD-606.09)? Default used: yes, each recorded with its reason,
    never `CriterionMet`, and the class stays under KILL-SUB-03.
- BD-081 (18 children) [substantive]: D1 residue: .11–.15 still wrote each `gate_evidence` record as "`fchem-ledger`
  from M1", the rule §50.0 replaced in beads D1 ("M1 gate beads outside `BD-084`'s descendants close on
  candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests into `fchem-ledger`
  at the M1 exit"); each, and .16's CGX-07 record, now writes that form with a stale-record case run both ways, Inputs
  BD-059.04 and BD-063.02–.04 and the §50.1 on-fail cell (G-WK-05, G-SUB-106 "Block merge"; G-WK-100 "Block merge; the
  worker stays unadmitted"; G-SUB-09 "Withhold the affected qualification (§42.6)"); one item each. BD-081.02: the
  unadmitted rule now quotes §43.4 items 1 and 3 and §38.8 step 5 and tests each of the four named blockers, with
  `Ping`/`Describe` unrefused as the honest control; protocol and qualification runs execute with receipts and no
  claim [U] (question); version-mismatch and EOF rows with honest controls; two items. BD-081.08: the cancel
  paraphrase dropped §42.5's five cancel reasons, "proof of quiescence" and a replacement "charged to the lineage only
  after reconciliation permits dispatch"; §42.5 now verbatim with tests for each; the
  `RunOutcome::Cancelled { reason, completed }` (§42.5) against `Cancelled{ drained: bool }` (§22.3) conflict takes
  BD-077.05's default (the `fchem-wire` variant, never a private one; reason and completed items on the cancel
  record), already BD-077's round-6 proposal; one item. BD-081.09: §41.7 item 4's `Hello` match (fs-la fingerprint,
  evidence kind and receipt digest against the attestation), which BD-079.01 hands to this child, was missing; now
  step 4, one plant per field plus a matching `Hello`, `ExecutionReceipt.attestation` from the verified attestation
  [U, as BD-079.01], and an attested-spawn honest control; one item. BD-081.10: the §43.3 table verbatim with its
  Retry column (drain timeout: the next batch cold-starts after reconciliation; mismatch: none until the bump lands),
  each row tested both ways; one item. BD-081.12: CG4-04's three typed outcomes named (`FCHEM-WK-FRAME-MALFORMED`,
  `Failed { WorkerCrashed }`, a truncated FSMATPK [U] code). BD-081.13: §42.6's "12 fed oracles" with §48.7's
  OPEN-VV-09 limit and a report check run both ways (an "all interleavings" claim fails); seeds in `inputs`.
  BD-081.14: BD-077.09 owns the codec arm; the broken stage span `g-wk-100/<transport>/<arm>/ <planted|honest>`
  rejoined. BD-081.15: §50.1 row quoted, version-mismatch row. BD-081.16: §38.8 step 5 verbatim with log assertions
  (verdict Indeterminate, journey green, nothing reaching stages 7–11), a re-import failure row; one item. BD-081.17:
  §56.7 item 5 quoted (forms compose; fail-closed manifest; no batch diagnostic among receipt producers; blocked
  owners), record check both ways with six plants; one item. BD-081.18: acceptance item 2's "LOC within the crate
  budget or a budget record" now §56.0 rule 5 and §44.4 verbatim (`DEBT-nnn` only for a correctness, security or
  data-integrity fix), with a §50.0 record-revision check and the full property rerun list; one item. BD-081.03, .10:
  the abbreviated `-STACK-MISMATCH`/`-SEAL-MISMATCH` now the canonical
  `FCHEM-WK-STACK-MISMATCH`/`FCHEM-WK-SEAL-MISMATCH`, with no retry until the bump; .03's session mismatch tested both
  ways. BD-081.01–.08, .10, .14: random-input properties seeded (seed in `inputs`, [U] case count, failing seed
  printed; §56.0 rule 3). BD-081.04: authentication and partial-frame failure rows; .05: Inputs BD-602.01/.02; .06:
  unit tests for the by-hash input cache and the batch lease (R6X E01); .07: golden-frame corruption refused
  `FCHEM-WK-FRAME-MALFORMED`/`-FRAME-LIMIT`, tested both ways. Every child: Inputs name the producing child; `policy`
  null. Container [wording]: the Corrections residue "cited when BD-607 closes" is now the non-blocking hand-off
  (D1P-010); a round-6 Corrections paragraph; Evidence names the §50.0 form; three over-width lines reflowed; Plan
  references add §44.4, §50.0, BD-059, BD-063 and BD-142. No child unchanged. The PRP register's one BD-081 mention
  (agy_p1 Q#1, BD-081.18's superseding item governs) holds. Checked against §22.3, §29.6, §38.8, §41.7, §42.5, §42.6,
  §43.3, §43.4, §43.6, §44.4, §46.1, §48.7, §50.0, §50.1, §56.0 and §56.7 item 5; 2 dropped tokens (the abbreviated
  `-STACK-MISMATCH` and `-SEAL-MISMATCH`, replaced by the §29.6 names), 0 flags.
  - Question: how does the client let a protocol-test or qualification run (§43.4 item 3) execute while it refuses
    every continuum-backed claim before G-WK-01 (BD-081.02)? Default used: every request is claim-bearing unless it
    belongs to this bead's G-WK-05, G-WK-100, CG4 or e2e arms or BD-082's G-WK-01; such a run keeps its receipts and
    nothing it returns carries or feeds a claim, verdict, score or gate PASS.
  - Question: which code refuses a `Hello` whose fingerprint, evidence kind or receipt digest misses the attestation,
    given that §41.7 item 4 names `FCHEM-WK-ATTESTATION` only for a digest miss (BD-081.09)? Default used:
    `FCHEM-WK-ATTESTATION`, the session closed before any `Ingest`.
  - Question: which §29.6 code refuses CG4-04's truncated FSMATPK, which no code names (BD-081.12)? Default used: a
    canonical `FCHEM-WK-*` code [U], refused before any byte is ingested.
  - Question: which arm carries §42.6's "the ledger stay consistent" for G-SUB-09 (BD-081.13)? Default used: BD-183's
    runtime arm and BD-607's ledger legs; the fsim-client arm checks the fed oracles and the receipt-set comparison.
- BD-082 (11 children) [substantive]: BD-082.09: the records were "in `fchem-ledger` from M1", D1P-025 residue
  (BD-082 is outside BD-084's descendants; BD-142 descends from it); now candidate-bound `docs/delivery/`
  `gate_evidence` records in BD-063.01's form that BD-142.07 ingests (§50.0 quoted), with a stale-copy schema check
  and failure row. The G-WK-01 record lacked §50.1's build conditions ("the worker workspace builds with FrankenSim's
  patch, with no fsqlite (DR-X5-10); one asupersync id"); it now cites BD-078.03–.05's receipts, and a record missing
  them stays `PENDING`. BD-082.03: no child carried §54.0 rule 7's three status fields; the writer now maps
  `MEASURED-MISS` to `CriterionNotMet` and `UNMEASURED-KILLED` to one of the four unmeasured dispositions (rule text
  quoted), defaults the conclusion to `Inconclusive` and takes each fired kill's action from its §51.1 fallback
  (PRP-044 sentence), with unit tests both ways and two failure rows. BD-082.10: §56.7 item 5's manifest contents
  (released edges as existing edges, added projected edges, blocked owners), the worker-branch fail-closed rule ("no
  batch diagnostic appears among its receipt producers") and BD-003's import graph check with recorder ancestry were
  missing; each is now in the entry and tested both ways (non-edge BD-162 → BD-161, a live bead on a gated
  dependency). BD-082.08: §51.1's KILL-WK-01 fallback is quoted; a fired record must name its response and the
  disclosures (unit test both ways). Rule 3: the properties of .01, .03, .04 and .08 name seeded generators, [U] 256
  cases, the seed in `inputs` and the failing seed. BD-082.05: the e2e reads `data/journeys/j-a-01-touch/` (§37.2;
  §38.8 stages 5–6). BD-082.11: checks the record form, the rule 7 fields and .10's checks; Evidence PASS bullet
  re-formed. Wording: Inputs name the producing children in .01 and .03–.10, and the stray space in the
  `<planted|honest>` stage spans of .06 and .08 is removed. Container: the Evidence PASS bullet takes the §50.0 form
  and the build receipts, three 119–121-column lines are reflowed, and the Plan references add §56.1, BD-003 and
  BD-063. Superseding items: .01 one, .03 two, .04 one, .05 one, .08 two, .09 two, .10 two, .11 one. .02 unchanged:
  the fail-closed rule both ways in every form matches §43.4 items 1–2. The PRP diff changes no BD-082 text; 0 dropped
  tokens, 0 flags.
  - Question: which portfolio action does a fired KILL-WK kill record (§54.0 rule 7; no registered policy, and the
    §51.1 rows leave `Stop` versus `Shelve` open)? Default used: KILL-WK-03 on the G-WK-00 failure or a measured miss
    `Stop`; KILL-WK-03 `UNMEASURED-KILLED` under no-runner `Shelve` with §46.1's re-entry ("A host that later passes
    G-SUB-100 reopens those arms there, and a G-WK-01 PASS on it admits the worker"); KILL-WK-01 `Shelve` for the
    affected workload with G-WK-07's next measurement ("M1, then each bump") as re-entry, never `Continue` when fired
    (BD-610.02's check).
  - Question: which unmeasured disposition does `UNMEASURED-KILLED` carry on the KILL-WK-03 form when a host exists?
    Default used: `OperationallyBlocked`, and `Unavailable` with no eligible host and under no-runner (the Done-when
    names only the latter; BD-135.11 uses the same defaults).
- BD-084 (12 children) [substantive]: BD-084.04: §42.8 step 4's reader rule ("Readers use the writer's published
  head or the verified recovered head.") was in no child; it is now a design step, a unit test both ways (a record
  reachable only from an unpublished segment returns nothing, and is returned once published or recovered and
  verified), a failure row and a Done-when clause. BD-084.05: design step 2 refuses a listed store "without a
  receipt", and its failure row had a test one way only; unit tests now pass a listed store with its receipt and
  refuse the same store with an empty receipt field before any byte is written, plus a failure row. Rule 3: the
  random-input properties of .01 (payloads), .02 (command batches), .03 (error injection points), .04 (interior
  damage, every referenced record at seeded offsets), .07 (permit sequences) and .09 (receipts) now name seeded
  generators, [U] 256 cases, the seed in `inputs` and the failing seed; .08 logs its N lab seeds in `inputs` and
  replays a failing seed through `lab::run`. Superseding items: one each on .01–.05, .07, .08 and .09. Wording:
  Inputs name the producing children (BD-083.01/.02, BD-032.04/.05, BD-029.02/.03/.05, BD-064.02/.06, BD-047.04,
  BD-018.01/.06). BD-084.10
  quotes §46.4's row verbatim ("Receipt commit (blob, segment and head publication, §42.8) | ledger | ≤ 5 ms p50,
  batched, measured per qualified filesystem (G-SUB-104) | none measured"). BD-084.12 names every seeded rerun. The
  container's 119-column Purpose line is reflowed. BD-084.06 unchanged: the write/recovery arm, byte cuts, faults,
  lost-ACK and one-nonce retry, the nightly reruns and BD-675's separate restore receipt match §42.8 and §50.1
  G-SUB-104. Its `gate_evidence` / `fchem-ledger` record form stays: §50.0's D1P-025 sentence covers "M1 gate beads
  outside `BD-084`'s descendants", and BD-084 is the code bead that builds the ledger. PRP-021 (titles "ledger when
  BD-084 closes") is Resolved and touches no BD-084 child; the PRP diff changes no §42.8 text; 0 dropped tokens,
  0 flags.
- BD-675 (10 children) [substantive]: BD-675.07: the Done-when's "spent campaign-budget fixture (BD-602; campaigns
  stay refused under OPEN-OWN-02)" had no arm; a campaign-budget arm (a restore that resets or refunds the spent
  fixture fails; honest: the amount reproduced exactly and a campaign still refuses
  `FCHEM-SUB-CAMPAIGN-UNAPPROVED`); §29.7's arm text and G-SUB-104's On fail quoted ("missing restore proof fences
  restore activation", §50.1); the unplaced `gate_evidence` record is now a `fchem-ledger` entry, because BD-675
  descends from BD-084 (§50.0: "Gate records are `fchem-ledger` entries from M1"), so the `docs/delivery/` form does
  not apply; one item. BD-675.05: §29.7's
  "Failure of closure, authority or accounting verification withholds restore admission until repaired" was in no
  child; a rerun test both ways (the same unrepaired input refuses again, the supplied blob proceeds) and a failure
  row; §29.7's refusal sentence quoted; one item. BD-675.03: "rebuild the derived state" is now §29.7's verbatim
  "rebuild the derived index" (at M1 the receipt-log query state, BD-675.06; BD-150 at M2). Three of the four entry
  conditions (manifest, verified copy, authorized destination) had no test: tested both ways, code [U]; one item.
  BD-675.04: an altered continuation fails verification, imports nothing and refuses
  `FCHEM-SUB-STORE-RESTORE-INCOMPLETE` (§29.7 "verified journal continuation"), tested both ways; one item.
  BD-675.06: the "query that differs" failure row had no test: a planted dropped or altered replay record fails the
  comparison, the faithful one matches; one item. BD-675.01: the untyped "Store not qualified: Refused" is now
  `FCHEM-SUB-STORE-UNQUALIFIED` (§29.6 SUB row; OPEN-SUB-101), tested both ways; one item. BD-675.01, .05, .06: their
  random-input properties are seeded (seed in `inputs`, [U] case count, failing seed printed; §56.0 rule 3); .04's
  fixed-fixture property says why the rule does not apply. BD-675.10: the budget line's "100 % needs
  `BUDGET-AMEND-nnn` or a `DEBT-nnn` fix record" is now §56.0 rule 5 and §44.4 verbatim (`DEBT-nnn` only for a
  correctness, security or data-integrity fix), with a LOC step and failure row; the D1P-010 hand-off (never waits on
  descendants BD-607, BD-608, BD-109, BD-142); one item. BD-675.09: names BD-109's consumption of the record as its
  policy record (BD-109 row; §56.1) and states D1P-010's non-blocking fence; one item. Wording: Inputs now name the
  producing children (BD-084.02–.07, .09, .11; BD-018.01, .06; BD-047.04; BD-450.01, .04; BD-602.02, .05); every
  child's `policy` is null (no admission decision, §56.0); .02 and .08 wording only; container: two 120-column lines
  reflowed, Plan references add §44.4, §50.0, §56.1, D1P-010 and BD-018. The coordinator's `fchem-ledger` correction
  applies: no child used the `docs/delivery/` form, and .07 now states the ledger form. No child unchanged. Checked
  against §29.6, §29.7, §42.8, §44.2 row 23, §44.4, §46.8, §50.0, §50.1 (G-SUB-104), §53.1, §54.3, §56.0 rules 1, 3,
  5, §56.1, BD-109's row and D1P-010; no PRP entry names BD-675; 0 dropped tokens, 0 flags.
  - Question: which code refuses a restore with its rights manifest missing, its independent copy unverified or an
    unauthorized recovery destination (§29.7 entry conditions; BD-675.03)? Default used:
    `FCHEM-SUB-STORE-RESTORE-INCOMPLETE` naming the missing entry item, nothing published.
  - Question: is G-SUB-104's restore receipt per filesystem, like the write receipt ("restore qualification on that
    path", §50.1; BD-675.07)? Default used: one restore receipt per filesystem listed in `registries/storage.toml`.
  - Question: §56.0 rule 1 says "no close reason cites a gate before that gate's record exists in `docs/delivery/`",
    while §50.0 makes BD-084 descendants' M1 gate records `fchem-ledger` entries; where does BD-675.07's record live
    for rule 1? Default used: the `fchem-ledger` entry is the record; the close reason cites it by its ledger digest.
- BD-087 (11 children) [substantive]: BD-087.08: D1 residue: its gate record read "`fchem-ledger` from M1, §50.0",
  the rule §50.0 replaced in beads D1 ("M1 gate beads outside `BD-084`'s descendants close on candidate-bound
  `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests into `fchem-ledger` at the M1 exit");
  BD-087 is outside BD-084's descendants (`beads_graph.json`). It now writes that form with a stale-record check both
  ways, Inputs BD-025.02/.03, BD-059.04, BD-063.02–.04; the §50.2 row's "Lint" and "Block merge" are quoted, and its
  "[U: the parent carries no `crate:xtask` label]" is resolved by D1P-035; one item. BD-087.07 (§56.0 rule 3): seeded
  generators, [U] 256 cases, seed in `inputs`, failing seed printed; each property now fails on a planted test-only
  kernel (a hard-coded constitutive expression; a branch on `code`); one item. BD-087.04: its unit test said the
  kernel "integrates" h(T), against design step 2's default that the kernel only sequences; the test now asserts the
  trace equals the provider's answers point for point; the "no admitted binding (PROT-DSC-04, TGA)" row had no test:
  a zero-binding fixture refuses `FCHEM-PROT-NO-PHYSICS` at BD-086.05's gating, a bound card runs; one item.
  BD-087.05: the "Virtual probe tack" row had no test: a virtual PROT-TACK-01 run refuses `FCHEM-PROT-NO-ADHESION-LAW`
  at that gating, a bound PROT-TOUCH-01 runs; one item. BD-087.03 and .06: the "Provider queried outside its domain"
  row had no test; each now refuses with no clamped value, and an in-domain card passes; one item each. BD-087.01 and
  .02: the out-of-domain, no-provider, stage-set and `FCHEM-PROT-KERNEL-CLOSED` tests gain their honest cases; .02's
  zero-variant `Kernel` [U] cites D1P-036's confirmed default; one item each. BD-087.09: a determinism-row check both
  ways [U] for its "A kernel without a row" row; one item. BD-087.10: the worker-backed
  `Refused(FCHEM-WK-NOT-ADMITTED)` case is now a logged case beside the trace and the no-provider refusal, and the
  outputs are asserted absent from `inputs` (INV-WEDGE-02). PROT-TOUCH-01 is BD-088.01's card (a descendant), so
  the e2e reads it from `data/journeys/j-a-01-touch/protocols.toml` when present, else from a bead-owned fixture in
  that schema, never writing `data/journeys/` (§56.0 rule 3: "or from a bead-owned fixture in that directory's schema
  when the composing journey bead lands downstream"; BD-086.10's pattern); two items. BD-087.11 checks the record
  form and its binding; one item. Wording: `policy` null in every child (§56.0's PRP definition, "or null for an
  event that records no admission decision"); Inputs name BD-086.01–.05/.07/.08, BD-025.01/.02, BD-018.01/.06; the
  container's 119-column Purpose line is reflowed and its Plan references add §50.0, BD-059, BD-063 and BD-142. The
  PRP integration names BD-087 only as BD-167's ancestor (PRP-023), and its plan diff changes no §23.2 text;
  0 dropped tokens, 0 flags.
- BD-086 (11 children) [substantive]: D1 residue: the container's Evidence, BD-086.09 (step 4, Evidence, item 3) and
  BD-086.11 still wrote the G-PROT-03 record as "`gate_evidence` record (from M1 in `fchem-ledger`, §50.0)", the rule
  §50.0 replaced in beads D1 ("M1 gate beads outside `BD-084`'s descendants close on candidate-bound
  `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests into `fchem-ledger` at the M1
  exit"). BD-086 is not a BD-084 descendant (checked in the graph), so .09 now writes that form with a stale-record
  check both ways and Inputs BD-059.04 and BD-063.02–.04, .11 cites it with a stale-record row, and the container
  gets a Corrections (R6) paragraph; one item each. BD-086.09: §23.3's "while their virtual runs refuse
  `FCHEM-PROT-NO-PHYSICS` (`FCHEM-PROT-KERNEL-CLOSED` only where an eighth driver would be needed)" had no per-card
  arm; a measured-only virtual-refusal arm with §23.3's table codes (PROT-DSC-04, PROT-AGE-06 `-NO-PHYSICS`;
  PROT-SPEC-01, PROT-SURF-01 `-KERNEL-CLOSED`); the binding arm's honest side keeps prior observation identities;
  §50.2's on-fail row. BD-086.10: the e2e reads "the PROT-TOUCH-01/-02 cards in
  `data/journeys/j-a-01-touch/protocols.toml`", which BD-088.01 writes as data, and BD-088 depends on BD-086; its [U]
  default ("the e2e fails and names the missing card") waited on a descendant. It now takes §56.0 rule 3's form
  ("or from a bead-owned fixture in that directory's schema when the composing journey bead lands downstream"): the
  file when it holds the cards, else a fixture, the source named in `inputs`; PROT-TACK-01 likewise (J-B-02's file
  lists it by id, BD-066.02); BD-088.01 and BD-130 rerun downstream; one item. BD-086.07: "units and boxes admit" had
  no units test: an observable kind or stage-dimension mismatch fails both ways (code [U]); honest controls per
  check; one item. BD-086.04, .06: `-OUT-OF-BOX` and `-UNBOUND-READOUT` rows tested both ways; one item each.
  BD-086.01–.07: random-input properties seeded (seed in `inputs`, [U] case count, failing seed printed; §56.0 rule
  3); one item each. BD-086.11: §56.0 rule 5 verbatim with a LOC step and failure row; descendant hand-offs (BD-088,
  BD-130, BD-136, BD-142). Wording: Inputs name the producing children (BD-085.01/.02, BD-032.04/.05, BD-604.01/.03,
  BD-045.01–.04, BD-047.01–.03, BD-048.01/.04, BD-025.01/.02, BD-018.01/.06); every child's `policy` is null
  (`protocol.check` records no §7.2 admission decision); stale plan line cites dropped (.06, .07); .08 wording only;
  container line 9 reflowed, Plan references add BD-059, BD-063, BD-066, BD-142. No child unchanged. Checked against
  §22.2, §23 (table), §23.1–§23.3, §23.5, §24.3 item 4, §29.6 (PROT rows), §44.2 row 18, §50.0, §50.2 (G-PROT-03),
  §53.1, §56.0 rules 3 and 5, BD-088's row and D1P-036 (the ratchet-order default stands); no PRP entry names BD-086;
  0 dropped tokens, 0 flags.
  - Proposal: amend BD-086's Done-when e2e clause to "e2e: `J0-touch`/initial touch (`protocol.check` over the
    PROT-TOUCH-01/-02 cards in the `data/journeys/j-a-01-touch/protocols.toml` schema, a bead-owned fixture until
    BD-088 writes them; BD-088 reruns it over the production cards), JSON-lines log (beads R1, Phase C)", because
    BD-088 (BD-088 → BD-087 → BD-086) writes those cards, so the literal clause waits on a descendant; plan text:
    "e2e: `J0-touch`/initial touch (`protocol.check` over the PROT-TOUCH-01/-02 cards in
    `data/journeys/j-a-01-touch/protocols.toml`), JSON-lines log (beads R1, Phase C)".
  - Question: which §29.6 code refuses a card whose units do not admit (an observable kind or stage dimension
    mismatch; G-PROT-03 "units and boxes admit"; BD-086.07, .09)? Default used: the card does not run, the failed
    check named, no code minted.
- BD-088 (13 children) [substantive]: D1 residue: BD-088.03 (step 3, Evidence) and BD-088.13 (Evidence) still wrote
  the gate records as "`fchem-ledger`, §50.0", the rule §50.0 replaced in beads D1 ("M1 gate beads outside `BD-084`'s
  descendants close on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests
  into `fchem-ledger` at the M1 exit"); BD-088 is outside BD-084's descendants (`beads_graph.json`). BD-088.03–.10 now
  write that form binding the closing revision, with a stale-record row and check (Inputs BD-059.04, BD-063.02–.04),
  and BD-088.13 checks each binding; the container's Evidence is left as imported and its new Corrections paragraph
  records the fix (BD-079's precedent). Live-Done-when residue: the container's clause coverage items 1 and 4 quoted
  pre-D1 text ("-DSC-01/02, -DMA-01/02"; GF-54's ledgers without the CGR-05 tolerance clause), now verbatim; BD-088.01
  and .06 had "/ D1P-003" and "/ D1P-019" inside their clause quotes, now outside; BD-088.03's KILL-WK-03 quote
  dropped a parenthesis, and BD-088.10 quoted CG2-01 as "analytic fixtures reproduced", now the §48.5 row's
  "GF-01…GF-07 analytic fixtures (§23, §25)" with criterion "Reproduced". Both-ways tests: .01 the §23.3 out-of-domain
  flag ("where heat penetration depth is comparable to cell size (C111, C112)") set inside its band, absent outside
  [U: band bounds]; .02 a complete observation accepted, same-key pooling; .03 adds GF-02a (§23.1 "not admitted": no
  declared baseline and window) and GF-03 (original-thickness basis, §36.4) plants, which .10's failing direction
  names; .04 `FCHEM-WK-NOT-ADMITTED` refusal naming its blocker (§43.4 rule 1) beside the qualification receipt (rule
  3); .06 PD-154 refuses while GF-11's own scenario does not, tolerances from BD-058.03's file; .08 A-3 beside a
  source-mode replay [U]; .12 the record check fails three planted records and passes the honest one. Seeded
  generators (§56.0 rule 3) in .02, .07, .08, .09. BD-088.12: the G-WK-01 record is BD-082's, neither ancestor nor
  descendant, so it is read when present, else the before-G-WK-01 form, never waited on. Inputs name producing
  children (BD-079.05/.06/.09, BD-081.02, BD-064.03/.06, BD-016.04, BD-183.09, BD-606.14, BD-086.02/.07, BD-087.06);
  `policy` null in every child; .11 reads BD-088.01's real PROT-TOUCH cards, while BD-086.10 and BD-087.10 (corrected
  this round) use bead-owned fixtures (§56.0 rule 3). One item per child, none on the container; the container's
  119-column Purpose line is reflowed and its Plan references add BD-059, BD-063, BD-084, BD-142. The PRP integration
  names BD-088 only in BD-167.04's text ("The existing `fchem-protocol` extraction functions (BD-087, BD-088,
  BD-128)") and its plan diff changes no BD-088 row text; 0 dropped tokens, 0 flags.
- BD-089 (12 children) [substantive]: D1 residue: the container's Evidence and BD-089.12 wrote "Gate records
  (`fchem-ledger`, §50.0)", the rule §50.0 replaced in beads D1 ("M1 gate beads outside `BD-084`'s descendants close
  on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form) that `BD-142` ingests into
  `fchem-ledger` at the M1 exit"); BD-089 is outside BD-084's descendants (`beads_graph.json`). BD-089.02, .05, .06,
  .08 and .09 now write that form with a stale-record check both ways (Inputs BD-059.04, BD-063.02–.04); .12 cites it,
  adds §56.0 rule 5 verbatim with a LOC step and failure row, and never waits on BD-097, BD-101, BD-132, BD-136,
  BD-142 or BD-082; one item each. D1P-034 residue: BD-089.06 and .11 listed CG3-05's deferred worker arm "with owner
  BD-079", while §54.3 now reads "CG3-05's worker arm with owner BD-089" and BD-136's row "BD-089 for CG3-05's worker
  arm"; both now name owner BD-089, deferred with BD-079 as the Done-when says, and carry BD-136's measured-miss rule
  (receipts never PASS); .11's record gets a five-branch status table (BD-082, G-WK-01's recorder, is not an ancestor,
  so an absent record lists the arms deferred, as the Evidence allows) and a record check both ways with four plants;
  one item each. BD-089.04: INV-RUNG-17 (§20.3) refuses a run whose range "intersects" the Tg band, not only one that
  spans it: a partial-overlap case, the §38.7 decides head ("Measured master curve across Tg, or from M3 the
  multiphase provider inside its admitted hull"), deferral owner [U]; one item. BD-089.01: §38.7's trigger is
  "Recharge or crystallization": a crystallization case, the J-A-02 repair verbatim, a melt honest control; one item.
  BD-089.07: the "or without its lost-tail bound" form of `FCHEM-PROT-TAIL-UNBOUNDED` had no test: a planted case and
  honest controls; CG3-10's criterion verbatim; the repair is grounded in CG3-10 (the §29.6 register row gives none);
  one item. BD-089.03: stale plan line cites (L570…L8824) replaced by row names; the random-subset property is an
  exhaustive 24-case table, with an undeclared cell structure refusing (§38.3 "Refused unless closed-cell with
  measured inputs", [U] default); one item. §56.0 rule 3: .01, .02, .04, .05, .06 and .07's random properties name a
  seeded generator, a [U] 1,000 cases, the seed in `inputs` and the failing seed printed. BD-089.10: Inputs name
  BD-067.02 (the GF-02a card) and BD-088.01 (PROT-DSC-02), both ancestors, so no fixture; a missing card fails [U];
  one item. Wording: `policy` null in every child; Inputs name BD-088.01/.04/.08/.09, BD-086.02/.04/.05, BD-079.08,
  BD-016.04, BD-183.09, BD-606.14; the container's 119-column Purpose line is reflowed, a Corrections (R6) paragraph
  added and its Plan references extended. No child unchanged. Checked against §20.3, §23.1, §23.3, §29.6 (PROT rows
  and register), §36.1, §37.5 row 3, §38.3, §38.7, §38.8, §48.6, §48.9, §48.14, §50.0, §54.3, §56.0 rules 3–5,
  BD-136's row and D1P-034/-035; no PRP entry names BD-089; 0 dropped tokens, 0 flags.
  - Question: who owns the deferred through-Tg worker arm (BD-089.04)? §54.3 and BD-136 name BD-089 for CG3-05's
    worker arm only, and the R1 acceptance item read "owner BD-079"; default used: owner BD-089, deferred with BD-079.
- BD-055 (7 children) [substantive]: BD-055.01: cod_f2 finding 7 and FIX2 Low 4 landed in step 2, the unit tests and
  the property ("exactly when … `heating_rate` is a known value"), but the Done when and failure table kept "a query
  without `heating_rate`"; both now carry the explicit unknown (`heating_rate_known [0,0]` refuses
  `FCHEM-ID-MISSING-AXIS` naming it, OPEN-ID-01). §30.4 rule 6 ("The key registry records both spellings for every
  upstream key it reuses") was in no child for the reused legacy key: a step, a unit test both ways
  (`glass_transition_temperature`, `glass-transition-temperature`) and a failure row. The random-subset property is
  seeded (§56.0 rule 3). Inputs name BD-043.01/.02/.04/.06; two acceptance items. BD-055.02: step 3 checked "every
  added axis is one the target key declares", but the legacy target declares none (§8.2 "—"), so every §30.6 record
  would refuse; it now checks the registered target, the five `method_family` values and §30.6's axis spellings,
  with a unit test both ways. "Both key spellings" is defined as §30.6's source and compiled keys, `UpstreamPackRef`
  as §30.2's triple, and the round-trip property is seeded; two items. BD-055.03: the records carried no key
  spellings; rows 1–2 now carry `glass-transition-temperature` (§30.6), rows 3–5 [U], with a unit test and a
  failure row; row 1 "outside C124's scope"; one item. BD-055.04: no test showed that re-keyed claims keep their
  added axes, the honest side of G-ID-02's plant: a step, a unit test against §30.6's rows (INV-ID-03) and a failure
  row, plus a lint unit test; the injectivity and idempotence properties also run seeded random record sets; Inputs
  name BD-053.01–.04 and BD-052.07; two items. BD-055.05: the arms named plants with no oracle; each plant now has
  one (§30.6 axis comparison, a two-triples-one-image set, `anchor_eligible = true` on row 1), and §51.1's two
  trigger arms and §54.2's PRP-053 form are quoted. KILL-ID-01 gets §54.0 rule 7's three fields with the PRP
  fallback-as-policy rule (`Continue` unfired, `Stop` fired) and a blocked-re-key test both ways. §48.2's PRP
  conformance entry ("one entry per gate arm or rule … written by the bead that runs that arm") goes into
  `crates/fchem-packs/CONTRACT.md`; three items. BD-055.07: the receipt now carries §50.0's "value, evidence
  artefact, commit, date" and the three-field kill status, with two failure rows; one item. BD-055.06 [wording]:
  `policy` null (§56.0 log line, beads PRP); Inputs name BD-052.04, .07 and BD-018.06. Container [wording]: two
  over-width lines reflowed; Plan references add §29.6, §30.2, §30.4, §48.2, §50.0, §54.0 rule 7, §54.2, §56.0
  rule 3 and BD-018. The five rows, canonical axes, OPEN-ID-05, the OPEN-DATA-10 read and the §44.2 budget match
  §8.5, §30.6, §32.10 and the archive. The record form is right as registry `gate_evidence` (M0, §50.0). FIX3 and
  RECHECK cc_v6 do not name the family. 0 dropped tokens, 0 flags.
  - Question: which portfolio action does a fired KILL-ID-01 record (§54.0 rule 7; §51.1's fallback "Block the
    re-key; legacy rows only through `glass_transition_temperature`; push UA-03" names no re-entry criteria)? Default
    used: `Stop` for the re-key, with the fallback text, and `Continue` when unfired.
  - Question: §30.6's "Source key → compiled key" column gives the compiled spelling only for rows 1–2 (`as #1`).
    What are rows 3–5's compiled spellings? Default used: each record reads the compiled spelling from its pack's
    manifest at import and records it beside the source key, never guessing it, and a record with one spelling is
    refused.
  - FIX2 Low 4's open proposal stands: should an explicit `*_known [0,0]` on a mandatory axis other than
    `heating_rate` refuse? BD-055.01 follows §8.7 as written, so only `heating_rate` refuses.
- BD-091 (14 children) [substantive]: D1 residue: the container's Evidence, BD-091.12 and .14 wrote "G-GYM-04
  `gate_evidence` record (from M1 in `fchem-ledger`, §50.0)", the rule §50.0 replaced in beads D1 ("M1 gate beads
  outside `BD-084`'s descendants close on candidate-bound `docs/delivery/` `gate_evidence` records (`BD-063` form)
  that `BD-142` ingests into `fchem-ledger` at the M1 exit"); BD-091 is outside BD-084's descendants
  (`beads_graph.json`). .12 now writes that form with a stale-record check both ways (Inputs BD-059.04,
  BD-063.02–.04); .14 cites it, adds §56.0 rule 5 verbatim with a LOC step and failure row, and never waits on its
  eleven dependents; one item each. Archive mis-cite: .12's "BD-136 records it at HEAD" has no support (BD-136's row:
  "The 17 gates §48.14 adds at M1" and CGR-80); corrected in .12 and the container's Corrections (R6). Dropped plan
  clauses: .07 lacked §25.6's "An unused invalid run does not erase other usable evidence for its cell, and weight
  zero in a fit removes no run from the counts or from a controlled comparison" and "Only the frozen cohort enters
  comparative qualification" (now tested, with a failure row); .06 lacked §25.4's "An owner ruling fills the slot and
  makes a new task" (new `TaskId`; an in-place slot edit refuses -TASK-MUTATED); .05 now quotes §25.3's post-hoc
  witness clause and tests a witness outside the family; one item each. Refusals both ways: .01 (-TASK-MUTATED with
  §25.1 verbatim, new-task and re-store controls, a foil finding leaving the `TaskId`), .02 (`forall-tol` vs
  `forall-cond`, psychophysical vs `contact_temperature`, unbound vs bound readout), .03 (-ATOM-UNSCALED vs `:scale`
  and §25.2's `:exact`; INV-GYM-01/02 tests), .04 (`:grid 1` per Nat ≥ 1, a `:log` grid, "Satisfied on grid G"); §29.6
  repairs on every GYM failure row; one item each. The two COVERAGE_CLOSURE children's stale line cites (.02: §23.3
  L4889, §53.1 L12658, K L16325; .09: §32.3 L7204-7226, §32.10 L7443) are now row names; .09 adds §38.8 stage 9's J-A
  NULL-0; one item each. .08's [U] owner of `CandidateDesign` is resolved: BD-041.05, an ancestor (through
  `fchem-claim`, [U] import path); one item. .13: no ancestor child populates `TASK-J-A-01-01.req` or `-02`, so a
  bead-owned fixture as §56.0 rule 3 allows ([U] content default; a missing file fails); stage 9's NULL-2 is BD-154's;
  one item. §56.0 rule 3: the random properties of .01–.09 and .12 name a seeded generator, a [U] 1,000 cases (100
  batteries for .12), the seed in `inputs` and the failing seed printed. Wording: .10, .11 (`policy` null;
  -NULL-MISSING repair); `policy` null in every child; Inputs name BD-090.01/.02, BD-032.04, BD-018.01/.04/.06,
  BD-086.02/.04/.05/.06, BD-087.01–.06, BD-045.01/.03, BD-047.03, BD-048.03, BD-067.01; the container's 120-column
  Evidence line is reflowed and its Plan references extended. No child unchanged. Checked against §22.3, §22.5, §23.3,
  §25–§25.6, §25.8, §29.6 (GYM rows), §31.1, §32.3, §32.10, §38.5, §38.8, §50.0, §50.2, §53.1, §56.0 rules 1, 3–5,
  BD-136's and BD-142's rows, D1P-036 (no new §29.6 code) and D1 lead ruling Q-4; no PRP entry names BD-091; 0 dropped
  tokens, 0 child flags.
  - Proposal: let BD-067 (J-A's journey bead, an ancestor) own `tasks/TASK-J-A-01-01.req` and `-02`, so BD-091.13
    reads journey data rather than a fixture; the plan names no owner for the two files.
  - Question: what margin does an `:exact` atom report (BD-091.03)? §25.2 admits `:exact` in place of `:scale`, and
    §25.3 defines ρ only with a scale; default used: its verdict with no ρ, and a composite's margin absent, never a
    number.
  - Question: does any bead rerun G-GYM-04 at HEAD after BD-091 closes? The archive said BD-136, whose row names
    §48.14's 17 M1 gates and CGR-80 only; default used: BD-091.12's record binds its own closing revision and BD-142
    ingests it.
- BD-068 (11 children) [substantive]: FIX2 Medium 1, Low 3 and Low 5 landed in full in BD-068.06 (typed
  `FCHEM-CLM-GATE-AS-EVIDENCE`, KILL-WEDGE-14 for a J-A or J-B claim only, the non-flagship control, its own Done
  when) and in the container's Done-when and item 1, which match live §56.3. One residue remained: the container
  Purpose still said "refuses `FCHEM-CLM-PROXY-TRANSFER` and fires KILL-WEDGE-14" unscoped. It now carries both fixes.
  PRP and plan changes: BD-068.07 had the pre-R7 "to the refusal it derives". It now quotes INV-WEDGE-03 verbatim
  ("the refusal or downgrade the event derives … withdraws or downgrades as derived"), with steps 3–4 and a downgrade
  test both ways. It also quotes live §47.3's restored "recorded attribution, never an authenticated signature, until
  OPEN-OWN-100's ruling names an external custodian", with a two-way attribution-only test; BD-068.08 reads the
  Done-when's "signed, versioned record" under §47.3 (wording). BD-068.01: §37.0's green rule ("after a registered
  invalidation event, the refusal or downgrade the event derives … never turns the journey red") was missing, so its
  red classifier could make a derived withdrawal red. It is now quoted, with a unit test both ways and a failure row.
  §54.0 rule 7's three fields and PRP's fallback-as-policy rule were in no kill record. BD-068.02 now gives each
  frozen crate KILL-WEDGE-10's row with `Shelve`, and `Continue` when unfired. BD-068.05 gets §51.1's KILL-PORT-02 row
  (both triggers and "Freeze the crate; merge it or delete the plan row") and INV-SUB-15 quoted (until now that
  token sat only in .02's acceptance), with `Shelve` and `Continue`. BD-068.06 gets KILL-WEDGE-14 with `Stop` and
  `Continue`. Each has a unit test and a failure row. §48.2's PRP conformance entries go into
  `crates/fchem-claim/CONTRACT.md` (.06, both arms) and `crates/fchem-vv/CONTRACT.md` (.09, PD-453). §56.0 rule 3:
  .04's seed now goes in `inputs` and a failing seed is printed; .06's properties get a seeded claim generator; .07's
  master seed goes in `inputs`. BD-068.11: arm records are M0 registry `gate_evidence` (§50.0) with "value, evidence
  artefact, commit, date", and the kill results carry their three fields; two failure rows. Wording: .03 gives its
  None headings reasons; .10 quotes §56.0's `policy` rule; the container reflows one Purpose line and the Plan
  references and adds §29.6, §37.0, §37.1, §44.3, §48.2, §50.0, §54.0 rule 7, §56.0 rule 3 and BD-058. Inputs now
  name the producing children (BD-065.01/.06, BD-066.01/.07, BD-067.01/.04/.05/.08, BD-027.01–.03, BD-064.01/.04/.06,
  BD-021.04, BD-017.03–.06, BD-047.04/.05, BD-050.03/.06, BD-058.02/.04, BD-018.06). One 119-column line in .07 is
  reflowed. Acceptance items: .01 one, .02 one, .04 one, .05 one, .06 three, .07 three, .09 one, .11 one. The freeze
  arms, census, `w_pcm` revocation fixture, PD-453 arms and merge-block e2e match §37.3, §44.4, §7.3 and the archive.
  0 dropped tokens, 0 flags.
  - Question: §51.1's KILL-PORT-02 trigger also names "a product crate absent from a journey receipt for 14 days",
    which is KILL-WEDGE-10's freeze (G-SUB-06). Is that one event or two? Default used: the freeze is recorded once,
    under KILL-WEDGE-10 by BD-068.02, as the Done-when maps it, and BD-068.05's KILL-PORT-02 record covers the
    early-crate arm.
  - Question: which portfolio action do the fired kills record (§54.0 rule 7; no registered policy)? Default used:
    KILL-WEDGE-10 `Shelve`, with re-entry on re-entering a receipt or on the operator's row ruling; KILL-PORT-02
    `Shelve`, with re-entry on the operator's ruling; KILL-WEDGE-14 `Stop` for the withdrawn row. Each records
    `Continue` when unfired.
  - Question: the xtask arms (.03, .05, .10) have no `CONTRACT.md` conformance list, because the plan gives `xtask`
    no `CONTRACT.md`. Default used: no entry is written, and the arms are listed by BD-027.05's CI log.
  - R3/R4's BD-068.10 question stands: acceptance item 1 says `bead` = `BD-068`, and the superseding item governs.
- BD-075 (10 children) [substantive]: PRP-053 landed in BD-075.05's step 2 and item 5, but no test asserted either
  KILL-ID-01 arm; .05 now cites BD-055.05's two trigger arms (a non-invertible re-key; an anchor from a
  method-unstated row) and fails a one-arm line. .05 also lacked §54.0 rules 3 and 7: its kill table quotes each
  §51.1 row (trigger, measured by, date, fallback) with its owner child; each line keeps its owner's rule 3 form and
  three fields, derived under PRP's fallback-as-policy rule where the owner wrote none (`Continue` unfired, the
  fallback's action fired); KILL-WEDGE-05's G-DUR-80 (e) arm is listed not live at M0. BD-192's `UNMEASURED-KILLED`
  week-2 form is handled fail-closed: .05 records it as fired, never relabelled, given `Continue` or rewritten by
  BD-069's M0 value; .03 puts row 5 on its fallback, never PASS; .01's blocker check refuses the exit while BD-192
  stays open with a `PENDING` row (BD-192's Done-when proposal left unresolved). Mis-cite: .01–.04 and .10 used
  `check-maturity` for receipt freshness, but INV-WEDGE-04's row (§37.2) gives freshness to "Exit-record checks
  (BD-075, BD-142, BD-180)" and `check-maturity` (BD-024) only L1–L5 and M-phase notation; .01 now builds the check
  with the "matching `spec_hash`" and §50.0's stale-leaves-`PENDING` rule and lints the record's notation, the others
  call it, and the container gets a Corrections paragraph. .01 states §50.0's M0 registry `gate_evidence` form, from
  BD-600.12's rendered exit form. .09 lacked §54.0 rule 5's no-data paragraph (added after R5): quoted, with a
  branch-state step (no D-003 record before month 3; BD-073.05) and an inventory that fails the exit on an affected
  output without the Estimated ceiling. Every failure row of .01–.09 now has a both-ways check over fixture records
  (the "None, because this is a record" Unit headings replaced); .03: a BD-069 record `PENDING` or `Unavailable`
  never gives PASS; .04: row 9 counts "none found" (D-004); .07: check 2 logs the policy fingerprint (§56.0), and
  every other line `policy` null. Inputs name the producing children (BD-600.03/.07/.11/.12, BD-024.02/.03,
  BD-016.01, BD-019.01/.06, BD-039.03/.05, BD-069.01/.03, BD-192.03, BD-050.03/.05/.07/.09, BD-055.04/.05/.07,
  BD-068.01/.05, BD-054.08/.10/.11, BD-450.05/.09, BD-601.06, BD-602.02/.04/.08, BD-030.03/.08, BD-062.02,
  BD-063.03/.07, BD-073.05 and others). Acceptance items: .01 three (two supersede items 1 and 4's `check-maturity`
  cite), .05 two, the others one each. Container (wording): the Evidence line reflowed; Plan references reflowed and
  extended (§8.7, §37.2, §52.1, §52.2, §54.0 rules 3 and 5, D-003, BD-024). No child unchanged. Checked against live
  §37.2, §37.5, §50.0, §50.2, §51.1, §54.0 rules 1–7, §54.1, §54.2 (PRP-053's kill row), §56.0 and §56.7 rule 4,
  PRP_INTEGRATION_cod_i2 (PRP-053 and the lead-released edit) and this round's BD-192, BD-055, BD-068, BD-063 and
  BD-074 lines; D1 Q#97–101 defaults kept; 0 dropped tokens, 0 flags.
  - Question: does a fired week-2 KILL-WEDGE-01 record (`MEASURED-MISS` or `UNMEASURED-KILLED`, BD-192) keep §37.5
    row 5 on its fallback when BD-069's later M0 value is ≤ 60 s? Default used: yes; row 5 is recorded on its
    fallback with the week-2 record cited unchanged, never PASS (BD-075.03).
  - Question: which portfolio action does a fired M0 kill record when its owner's record names none (KILL-SUB-01,
    KILL-CLM-01, KILL-WEDGE-04, -05, KILL-DATA-05)? Default used: `Stop`, until a registered policy names `Shelve`
    with re-entry criteria; `Continue` when not fired (BD-075.05; §54.0 rule 7).
  - Question: KILL-WEDGE-05 is measured by "G-CLM-02, CGR-03, rule 14, G-DUR-80 (e)", and G-DUR-80 is live from M2
    (§50.2). Default used: the M0 line lists the G-DUR-80 (e) arm as not live, never `CriterionMet`, and measures
    the kill on the other three (BD-075.05).
  - Question: can §54.0 rule 5's no-data branch govern an M0 output before the month-3 D-003 record? Default used:
    the review states that it governs none and cites BD-073.05, and runs the inventory whenever a branch record
    binds an output at the candidate revision (BD-075.09).

## Proposals and questions

They sit under each family's line above (`  - Proposal:` and `  - Question:`, each question with its fail-closed
default). cc_p10's 64 families: 60 substantive, 3 wording only, 1 unchanged.

## Checks

Run after the last family (BD-075), against the live plan:

```
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41
plan: 258 beads, 694 edges; br: 3052 issues, 694 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md
$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 307 of 258 plan beads decomposed; 2704 children; 0 with problems
$ br dep cycles --json
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

Archive token check over the last 21 families: 0 dropped tokens and no wrap, backtick or `bead` field flags in any
child, except BD-081's two abbreviated codes (`-STACK-MISMATCH`, `-SEAL-MISMATCH`), which now appear as the
canonical §29.6 names `FCHEM-WK-STACK-MISMATCH` and `FCHEM-WK-SEAL-MISMATCH`.

PASS BEADS R6 cc_p10 DONE
