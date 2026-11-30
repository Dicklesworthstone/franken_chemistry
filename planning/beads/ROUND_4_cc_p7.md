# Round 4 (polishing the granular set): cc_p7

Partition: `planning/beads/partitions/R4_cc_p7.txt`, the 49 forward-epic families FW-01 to FW-49 (428 children),
decomposed in round D1f (cc_f1, cc_f2, cc_f3) and polished in round 3 by cc_p4 (`ROUND_3_cc_p4.md`). Brief:
`DECOMPOSE_BRIEF.md`, "Forward epics (FW-NN)" and "Polishing the granular set", read for R4. The families have no
archive, so each is checked against its §56.6 row and the plan sections that define the items it names.

`D1_PROPOSALS.md` names all 49 families (D1P-006, -007 and D1P-037 to D1P-064), so no family was touched until
`D1_PROPOSALS_INTEGRATION_agy_i1.md` ended with its PASS line (18:36). The integration's forward-child edits were
already in br at the round-3 commit (19b4b02): no forward issue changed between that commit and the PASS line.
Its 97 plan edits were not: the plan changed after round 3 in every §56.6 row and gate row D1P-038 to D1P-064 name,
plus §54.9, §54.10, §29.6 and App. K. 80 children and two epics (FW-12, FW-25) carry integration edits; 34 of those
children were edited after round 3's note on them, so round 3 never reviewed those edits. The R2 Phase C fix (cod_f1,
H1) also narrowed §47.3's signing rule before round 3 ended; round 3 aligned FW-46, and the lanes re-check the rest.

Applied by cc_p7 to the whole partition before the family reviews:
- **Over-width lines.** 50 children held paragraphs over 118 characters, all in text the D1 integration added (round
  3's Question 4 left them to the integration while it was still writing). Each paragraph is reflowed from its first
  over-width line to its end, with earlier lines as written, code spans never broken, and the word sequence checked
  unchanged; each child has an `R4 cc_p7` note. Children: FW-01.07, .10, .14; FW-03.02; FW-06.02, .03, .09; FW-07.02;
  FW-08.05, .08; FW-10.10; FW-11.08; FW-12.01; FW-13.06; FW-14.01, .10; FW-16.04; FW-17.03; FW-18.05; FW-19.01, .02;
  FW-20.05; FW-21.16; FW-24.13; FW-25.15; FW-26.04; FW-29.11; FW-30.02, .09, .10, .11; FW-31.03; FW-32.03, .10;
  FW-33.03, .05, .08, .09; FW-34.04; FW-35.03; FW-36.09; FW-38.01, .12; FW-41.07; FW-42.05; FW-43.07; FW-44.08;
  FW-45.02, .08; FW-48.07. One line stays over: FW-30.09's `# FW-30.09 ...` heading (127 characters), which is the
  child's title and is not wrapped.

Two subagents at a time then reviewed the families in six lanes (FW-01 to FW-08, FW-09 to FW-16, FW-17 to FW-24,
FW-25 to FW-32, FW-33 to FW-40, FW-41 to FW-49). Lines are appended as each family finishes, so lanes interleave.

## Families

- FW-09 (6 children): FW-09.03: failure-mode row drops the stale "(default ...)" on
  `FCHEM-CLM-INSUFFICIENT-CLUSTERS` that the D1P-046 edit to step 5 confirmed (A9; App. K; §56.6 row 8); others
  unchanged: row 9 and §7.2, §10.5, §34.3, §34.6 have no edit since round 3; no child restates §47.3's signing rule
- FW-01 (14 children): FW-01.01: Opens-on quote, gated form and Done when carry §56.6 row 1's "G-RUNG-07 re-run
  owned by WP-15" (D1P-038), one acceptance item; FW-01.02: step 5 lists the OpenMM parity member (PD-169) and step 7
  quotes "FD-19 `fsci-fft` admitted before SPME builds"; FW-01.05: Inputs quote that clause in place of the [U];
  FW-01.07: the integration's c_p/k step (§17.1, D1P-040) gains its quote, known-answer unit tests and Done-when
  clause, one acceptance item; FW-01.09: ρ, c_p and k all compared (the [U] deferral and "logged as a proposal"
  were stale after §17.1's edit), Inputs and Done when carry §17.1's CG2-61/CG3-60 sampler-record rule as FW-01.08
  does, one superseding acceptance item; FW-01.10: step 4 (integration text) stated the PD-169 arm twice and kept
  "logged as a proposal"; rewritten once with App. K's PD-169 wording; FW-01.14: core G-RUNG-05 and the 74-gate
  census "jointly with row 36" (§56.6 rows 1, 36), stale c_p/k deferral and proposal residue removed; others
  unchanged: .03, .04, .06, .08, .11-.13 checked against §17.1, §48.4-§48.9 (quotes match), §50.2 G-RUNG-05 and
  §48.14's M3 row (64 + 10 = 74 recomputed); no §47.3 signing residue.
- FW-10 (11 children): FW-10.02: delivers amended row 10's K-PROMO clause "coordinated with §56.6 row 41"; FW-41's
  live arms use this path, no edge, no second verifier (INV-CLM-02), one acceptance item; FW-10.06: the MVC-2 10/10
  planted promotion names `FCHEM-CLM-INSUFFICIENT-CLUSTERS` (amended §56.6 row 8, D1P-046); FW-10.07: delivers
  "exported via row 44's replay capsules when available" (D1P-039), FW-44.07 text cross-reference without an edge
  (D1P-047; R3 Q3 kept), and its [U] default holding row 3 for FW-44's export now follows "when available" (FD-09
  unadmitted is the red case), one acceptance item; FW-10.10: delivers the unified M4 exit record, step 4 quotes row
  10, §54.9's recorder rule and §54.10's cap row verbatim (D1P-007/-039), Inputs add FW-31 (KILL-RUNG-492) and FW-32
  (KILL-DUR-493), cap and recorder planted checks, one acceptance item; FW-10.11: Closes-on quote and step 1 add
  "unified M4 exit record", one acceptance item; epic: clause coverage items 10-13 for the amended clauses (cells
  left, P-B-1); others unchanged: .01, .03-.05, .08, .09 checked against row 10, §7.2, §10.5, §37.5 and §54.6
- FW-02 (7 children): FW-02.01: Delivers quotes the current Opens-on cell "G-RUNG-05 (and row 36's builder for
  network W2)" and step 5 records that precondition (§56.6 row 2, D1P-038); FW-02.02: the integration's §53.1
  sealed MAE/RMSE criterion (D1P-041) reached step 3 only; now dipole and density are computed (density method [U],
  no density comparison, no pass), a seal-order planted check, the failing-run print, Done when and evidence carry
  it, one acceptance item; FW-02.06: the D1P-038 network-cell precondition (Inputs only) gains a planted check, a
  failure-mode row and a Done-when clause, one acceptance item; FW-02.07: step 2 confirms it; others unchanged:
  .03-.05 checked against §12.2, §17.5-§17.7, §51.1 KILL-RUNG-07 and §54.9 as round 3 settled; no §47.3 residue.
- FW-11 (8 children): FW-11.08: the D1P-039 sentence named "FW-10's close-out" as the exit-record assembler; it now
  names FW-10.10 (writer) and FW-10.11 (close-out) and quotes amended row 10's "from rows 7, 11 and the §54.9 module
  verdicts"; epic: the same pointer fix in the Decomposition prose; others unchanged: row 11, §39.7, §51.1
  (KILL-WEDGE-13, KILL-RUNG-08) and §54.12 have no edit since round 3, and D1P-047's FW-11 defaults (BET-10 statistic,
  INV-RUNG-11 and OPEN-WEDGE-04 plateau, `FCHEM-RUNG-PLATEAU-PREMISE`/`-OFF-PLATEAU`) are carried
- FW-03 (7 children): FW-03.02: step 3's [U] on which DiffusionKind the cell measures was stale after §30.5's new
  row (`diffusion_fick_mutual`, FickMutual; D1P-042): kind stated, a `FCHEM-RUNG-DIFFUSION-KIND` check and failure
  row (G-RUNG-51), Done when, one acceptance item; FW-03.04 (not touched by the integration): steps 1 and 4 kept
  [U]s on the fixture source and the parity relation that §50.1's G-ID-07 cell now states, Purpose quoted the old
  cell; both follow the plan, one acceptance item; FW-03.05: Delivers quotes the new cell (the plan dropped
  "permutation-invariant"; CG3-01 kept as implied), a partition-parity property test, one acceptance item; others
  unchanged: .01, .03, .06, .07 checked against §23.1-§23.3, §50.2 G-PROT-02 and §50.1 G-ID-07; no §47.3 residue.
- FW-12 (8 children): FW-12.01: the capped branch now binds FW-12.04-.07 only, FW-12.02 and FW-12.03 run on either
  branch, J-A's cycle programs listed on either branch (amended row 12, D1P-006; §54.10), superseding item for
  acceptance item 1; FW-12.02: opening precondition is row 12's "M3 measured J-A-05 opens on BD-147 and cycling
  data", not 36 months, and a non-original `mass_basis` refuses `FCHEM-ID-MISSING-AXIS` (D1P-048, §30.5; was [U]),
  superseding item; FW-12.03: step 4 and Done when carry §54.10's cap record (`UNMEASURED-KILLED`, `Unavailable`, at
  the M4 exit beside OPEN-DUR-80's default), an attempt executed under the cap keeping its measured outcome ([U],
  Q-B-2), one item; FW-12.08: Closes-on quote and capped step 1 add "or M4-exit cap disposition", one item; epic:
  Decomposition and coverage items 6-8 follow amended row 12 (cells left, P-B-1); others unchanged: .04-.07 rightly
  keep the 36-month precondition (M5 forecasts); D1P-048's non-vacuous row-1 `Unavailable` (FW-12.01 step 5) holds
- FW-13 (7 children): FW-13.06: the D1P-007 sentence named OPEN-OWN-06 for the horizon cap; it is OPEN-OWN-08
  (§53.2, §54.10), checked by FW-10.10, and amended §54.10's "a shorter fully ascertained H may qualify and is
  assembled in the M4 exit record" is quoted and cited in step 4; FW-13.01: the capped-branch [U] "no bead owns it"
  now follows that rule (FW-10.10 assembles it); FW-13.04: step 4 hands a capped shorter-H claim to FW-10.10 (and
  FW-10.10's later-epics Inputs now list FW-13, no second note); others unchanged: .02, .03, .05, .07 checked against
  row 13, §9.6 and §37.5 G-WEDGE-06; D1P-048's CR-07 seal-before-enrollment default (FW-13.01) and row 2 red on any
  non-replaying receipt (FW-13.05) hold
- FW-04 (5 children): D1P-043 was "verified aligned" by the integration but its Opens-on clause was not carried;
  FW-04.01: step 4's [U] becomes the seal of each journey's "minimum cohort and hypothesis signatures sealed before
  opening" (§56.6 row 4; values [U], fail-closed), with a seal-order check, Done when, evidence, one acceptance
  item; FW-04.02: card signatures come from that seal, not a freeze before outcome access, one acceptance item;
  FW-04.04: Delivers and tests carry "ordinal hydrolysis claims from measured rates" (§40.2, §54.5) with
  `FCHEM-DUR-KINETICS-OWNER` (§29.6) for an unowned rate, hypotheses use the seal, two acceptance items;
  FW-04.05: step 2 and evidence cite the seal and row 5's ordinal claims; others unchanged: FW-04.03 (row-4
  `FCHEM-DUR-CHEMICAL-SET` already carried), `data/journeys/j-a-04/` and `j-b-05/` match §37.2's names.
- FW-05 (5 children): FW-05.01: step 6's [U] on the 0.05 false-positive acceptance count was stale after §48.2's
  worked count (D1P-044); quoted verbatim, the plan's 200/500-seed choice left [U] with the 500-seed (≤ 38)
  fail-closed default, and an acceptance-arithmetic check added (0.0095, 0.0058, 0.0046, 0.372, 0.039 recomputed),
  one acceptance item; FW-05.04: step 2 (integration text) paraphrased §48.2; now verbatim and tied to FW-05.01's
  registration; others unchanged: .02, .03, .05 checked against §9.4, §9.5, §9.8 G-DUR-02 arms (a)-(d), §37.5 row 2
  and §50.4; §9.8's G-DUR-61 edit (D1P-060) is not this family's.
- FW-06 (10 children): FW-06.02, FW-06.03: the integration's PD-620 steps kept "logged as a proposal" /
  "(proposal)" though §50.2's G-CLM-01 cell now names PD-620 (D1P-045); removed, and the liveness tests (and .02's
  Done when) name PD-620; FW-06.09: Purpose quoted §51.1's old KILL-WEDGE-07 trigger; now the D1P-045 text
  (off-graph frankenjax workspace under FD-23, benchmark sealed before run, expired W7 slot), Inputs cite the seal
  rule in place of the stale [U] and "logged as proposals", one acceptance item; others unchanged: .01, .04-.08,
  .10 checked against §25.7 (0.0975), §25.8, §50.2 G-CLM-01 (19/20, 0.784, 0.10), §51.1 KILL-GYM-01/-03,
  KILL-CLM-02, §27.3 G-GYM-09 and §54.0 rule 7; the witness texts concern external evidence (§7.2 A3, §27.3), so
  §47.3's narrowed signing rule leaves them as they are.
- FW-14 (10 children): FW-14.01: reopened per the lane note (R3 Q1): Inputs, design, tests, failure modes and Done
  when follow amended row 14's Opens-on (D1P-049, Plan Edit 52): M5 DUR2/DUR3 series under way (OPEN-OWN-08 at 36
  months; edge added to FW-12.04, which registers and seals the series) and a DUR3 admission attempted (FW-12.03), no
  G-WEDGE-05 wait; under the 24-month cap the row does not open and OPEN-DUR-80's default is recorded at the M4 exit
  (§54.10, FW-10.10); a pair whose KILL-DUR-02 fired stays closed ([U], Q-B-3); the FW-12.08 edge stays (removal is
  P-B-2); Parent's unclosed parenthesis closed; superseding item for acceptance item 1; FW-14.07: the draft explicitly
  reconciles NONGOAL-01/INV-DUR-01 (amended Closes-on), one item; FW-14.09: Closes-on quote and step 1 carry that
  reconciliation, step 3 cites §54.10's M4-exit default in FW-10.10, one item; FW-14.10: D1P-007 sentence's
  OPEN-OWN-06 corrected to OPEN-OWN-08 and Closes-on quote amended; epic: Decomposition, table row and coverage items
  8-10 follow the amended row; others unchanged: .02-.06, .08 checked against §9.1-§9.8, G-DUR-80 and OPEN-DUR-80
- FW-15 (6 children): unchanged: row 15 and §10.3, §26.5, §27.3-§27.4, §34.3, G-GYM-81 and G-GYM-08 have no edit
  since round 3 (Plan Edit 63 touches §26.6's outer LP, which no child cites); D1P-050 confirmed: every physical VOI
  path reuses `FCHEM-GYM-VOI-GATED`, calibration needs each family `CompatibleWithRegisteredTolerances` against
  tolerances registered before scoring (FW-15.05), and MVC-1 records release per chosen action after its sealed
  prediction (FW-15.04)
- FW-07 (10 children): FW-07.02: Purpose quotes §50.2's current G-RUNG-08 cell (D1P-045); step 2's [U] on the
  harness home is now the plan's expired off-graph probe slot (which slot [U], fail-closed), the reference "pinned
  before run" reaches Inputs and Done when, and step 6 and the liveness test read PD-621 as the ordering defect
  (the integration had folded it into the at-spread method); one acceptance item; FW-07.03: step 8 (D1P-037) gives
  FW-47/48/49's real ids (rows 37, 48, 49 checked against §56.6) in place of `fc-fw-47-*` and process text, refs no
  longer split row 37 and "At SRM-QM entry"; others unchanged: .01, .04-.10 checked against §18-§18.4, §50.2,
  §54.9 and KILL-WEDGE-07's new text (FW-06.09's record is still the input); no child carries G-RUNG-64's §18.5
  seal, which is FW-47's; §54.9's M4-assembler rule (edit 40) concerns ADR-063 modules, not the SRM lanes.
- FW-16 (7 children): FW-16.06: repaired the D1P-051 edit (never reviewed by round 3), which left a dangling "(a
  mobility of the wrong sign ... listed as a proposal.]" fragment in step 3; PD-622 now fails in both forms (the
  wrong-sign mobility and a [U] leaked-mass mutant), step 1's [U] tolerance is §50.2's "1e-12 relative on computed
  fixtures", background quotes the amended G-RUNG-50 row, superseding item for item 1's "the dissipation fixture";
  round 3's P-L2-1 (no dissipation PD) is answered by PD-622 and its Q7 is closed; FW-16.04: Closes-on quote and a
  property check carry row 16's 1e-12 moving-boundary balance (D1P-051 edit checked whole), one item; FW-16.01:
  Opens-on quote carries row 16's host clause, worker-free fallback check, one item; FW-16.07: Closes-on quote and
  step 1 carry both 1e-12 rules and PD-622, one item; epic: coverage items 10-12; others unchanged: .02 (BD-606,
  `FCHEM-WK-NOT-ADMITTED`), .03, .05 checked against §16.4, §16.6-§16.7 and row 16
- FW-08 (8 children): FW-08.01, FW-08.08: the unfunded disposition stayed the pre-D1 `NotApplicable` (in .08
  everywhere but the Delivers line the integration changed); now §56.6 row 8's "`NoClaim`/`Unavailable`" (D1P-046),
  read as test disposition `Unavailable` plus no claim above `NoClaim` [U], never `CriterionMet`; .01 gets one
  acceptance item, .08 two superseding items; FW-08.05: the failure row, no-ER-V test and Done when still gave a
  "default" refusal; now row 8's `FCHEM-CLM-INSUFFICIENT-CLUSTERS` (§7.2), Delivers quotes the clause, one
  acceptance item; FW-08.06: Delivers quotes the new Work-cell item "(and G-WEDGE-03 row 3's L4 assimilation attempt
  on MVC-2)"; others unchanged: .02-.04, .07 checked against §34.3, §34.5, §35.1-§35.5, §54.6 and §54.12 (no D1
  change reaches them).
- FW-17 (6 children): FW-17.03: repaired the D1P-052 edit (never reviewed by round 3), which left a dangling
  "applicable" with that reason.]" fragment in Inputs; Purpose quoted §23.5's old "runs when UA-51 or a surrogate
  exists", now the amended §23.5 and §50.2 G-PROT-50 text (surrogates never run GF-57, so round 3's GF-57 [U] is
  settled by the plan); PD-624 names the planted defect in Done when and two failure rows (mutant form [U]: the
  strain-independent offset), one acceptance item; FW-17.06: step 1 and Done when rerun GF-57 with PD-624 failing,
  one item; others unchanged: .01, .02, .04, .05 checked against §23.5, §50.2 G-PROT-50 (high-strain quote matches),
  §36.4 and row 17 (no edit since round 3); no §47.3 signing residue
- FW-25 (15 children): FW-25.15: Delivers quotes §56.6 row 25's Closes-on as amended by D1P-061 (adds "G-GYM-510
  multi-task arm (X02/A09; beads D1)"; the integration's version paraphrased it and kept the old cell), step 1 cites
  the arm's "X02 not opened", A09-not-entered or KILL-GYM-510-fired state where it did not run, refs add G-GYM-510
  and KILL-GYM-510, one acceptance item; FW-25.08: Delivers names that Closes-on item; epic: table row FW-25.08 and
  clause-coverage item 10 carry the amended clause (cell left, cc_p7 proposes the refresh); others unchanged: the
  §54.9 model-revision workbench row (D1P-061) is G-GYM-494's, FW-33's; §28A.1, §50.2 G-GYM-42/-44/-45/-510,
  G-CLM-40 and §7.2 A1–A3 have no edit since round 3; no §47.3 signing residue; .01–.14 still cite the pre-D1 epic
  title (cosmetic, left)
- FW-18 (6 children): FW-18.03 (not touched by the integration): Purpose's [U] "G-DUR-50 states no tolerance for its
  measured arms" was stale after amended §50.2 G-DUR-50 (D1P-053); step 3 seals "measured-card closure within combined
  measurement uncertainty sealed before scoring" before any arm is scored (combination rule [U]), a late-seal test and
  failure row, log, Done when and evidence, one superseding item; FW-18.05: the D1P-053 sentence ("...; Per §50.2")
  made grammatical; step 3, unit test, failure rows and Done when name PD-625 (round 3's "not a plan PD [U]" settled),
  wipe closure within the sealed uncertainty, one superseding item; FW-18.04: step 2's closure uses that seal, one
  superseding item; FW-18.06: step 1 and Done when carry PD-625 and the seal, one item; epic: Decomposition prose and
  body items name PD-625 and the seal (cells unchanged); others unchanged: .01, .02 checked against §9.8 G-DUR-50
  (no edit), §39.2, §39.7 and row 18
- FW-26 (6 children): FW-26.04: the integration's engine bullet and step 2 left an unclosed "[U" bracket and an
  unclosed parenthesis; rewritten once quoting §56.6 row 26's amended Opens-on ("`fchem-rung-md` (§56.6 row 1) or the
  live BD-402-passing probe engine (BD-120; gas-phase leg `Unavailable` if it exceeds RULE 1.1 ...)", D1P-058), the
  gas-phase [U] narrowed to the method, one acceptance item; FW-26.01, .02, .03, .05, .06: Inputs add that engine
  clause as a first check (§56.6 opening rule); all six keep "the SR3 row open (BD-120 ... G-RUNG-07 passed)", which
  the amended cell no longer states, as a [U] fail-closed default (Question); epic: clause-coverage item for the
  amended Opens-on (cell left); cc_f2's FW-26-P1 and P2 are answered by that cell; others unchanged: G-CLM-90 (§50.2,
  App. I.4) has no edit since round 3; no §47.3 signing residue
- FW-27 (9 children): FW-27.05: Purpose quoted §9.3.1's pre-D1 sentence; now the amended text verbatim (card
  admitted "only when G-DUR-60's held-out check passes on measured family data (never on synthetic data alone)",
  `FCHEM-PROT-NO-PHYSICS` naming the missing card; D1P-059); FW-27.07: the integration added that refusal to step 2
  and the failure table but no test; unit test and one acceptance item; FW-27.08: property test that a synthetic-only
  pass (FW-27.06) never admits the card, one acceptance item; others unchanged: the integration's step 4 (.05), step 2
  (.07) and step 4 (.08) match the amended §9.3.1 and landed whole; §56.6 row 27, §9.8 G-DUR-60, KILL-DUR-60 and
  PROT-AGE-60 have no edit since round 3; cc_f2's FW-27-P1 and P2 are answered by §9.3.1, Q1 and Q2 stand; no §47.3
  signing residue; FW-27.09 (found in the §54.9 recorder sweep made at FW-29): steps 3, 4 and 6, Done when and refs
  decided KILL-DUR-60 at the M4 exit and wrote the month-24 module entry themselves, with "[U: ids]" for the M4 exit
  record; amended §54.9 has the row-10 assembler record that entry for modules M2 or M3 beads build, so it now writes
  the decision record and module state for FW-10.10, one superseding acceptance item; epic: the kill coverage bullet
  names FW-10.10
- FW-28 (10 children): FW-28.09: Purpose quoted §20.4 stage 2 as it was before D1P-059; now the amended sentence
  (`FCHEM-PROT-THROUGH-TG`, and the evolving-state `FCHEM-RUNG-OUT-OF-DOMAIN` it also adds, FW-28.05's); its
  integration edits (R3-after: step 4, unit test, failure row) landed whole and match; FW-28.05: the integration's
  undeclared-driving-force failure row had no test; unit test and one acceptance item; others unchanged: §56.6 row
  28, G-RUNG-60, KILL-RUNG-62, CG0-80 and §36.1 have no edit since round 3; cc_f2's FW-28-P2 and P3 are answered by
  §20.4, P1 and Q1–Q3 stand; no §47.3 signing residue; FW-28.10 (same sweep): it decided KILL-RUNG-62 at the M4 exit
  and wrote the month-24 module entry itself, with "[U: ids]" for the M4 exit record; it now writes the decision
  record and module state for FW-10.10 (amended §54.9), one superseding acceptance item; epic: the kill coverage
  bullet names FW-10.10
- FW-19 (11 children): FW-19.01: Delivers quotes amended row 19's Opens-on (D1P-054), under which the row opens on
  OPEN-RUNG-40's ADR and only live worker measurements close `Unavailable` without a BD-606 runner; the property
  check, failure row and acceptance item 2 still left the row unopened (superseding item), Purpose quotes amended
  §53.1, step 1 restores the ADR's ratchet count (§53.1) and refuses an ADR adding a frame kind, Done when; FW-19.02:
  request-kind residue removed (Delivers, §20A.5 quote, Inputs' "ADR's form", Files, the ratchet unit test, failure
  row, Done when; acceptance item 1 offered both forms, superseding item), step 1's doubled manifest phrase merged;
  epic: Decomposition prose, FW-19.02's Delivers and coverage item 2 follow the amended row, items 14-15 quote the
  amended Work and Opens-on clauses (cells left); others unchanged: .03-.11 hold no request-kind text and already
  list live arms `Unavailable` without a runner; G-RUNG-491 has no plan edit, so P-L3-1 stands; plan residue is P-C-1
- FW-20 (7 children): FW-20.05: Purpose quoted §50.2 G-RUNG-42 up to "passes" and paraphrased D1P-055; now the
  amended cell verbatim; step 5, the gate table, unit test, failure rows and Done when name PD-623 in both its forms
  (the stale "both refusal checks, not plan PDs" removed); round 3's sealed [U] now follows the plan's "effect size,
  power and units sealed before scoring": units added to the seal, a seal lacking any of the three is refused, values
  stay [U], superseding item; FW-20.07: step 1 and Done when rerun PD-623 in both forms, one item; epic: body items
  name PD-623 and the seal (cells unchanged); others unchanged: .01-.04, .06 checked against row 20, §26.3, §31.3
  GF-45, §51.1 KILL-RUNG-41 and §54.0 rule 7 (no edit since round 3); R3 Q9's superseding item stands
- FW-21 (17 children): FW-21.16: repaired the D1P-056 edit (never reviewed by round 3), which ended step 2 with a
  dangling "]" from the [U] it replaced; Purpose quoted §26.6's old "gives set minima of `1.49907`" and G-GYM-511's
  "set minimum `1.49907`", now the current text (grid-restricted witness values; the `t = 10` s invariance only from a
  verified continuous-set underbound ≥ `1.25` MPa by the τ-interval outer relaxation or a certified dual bound; the
  two G-GYM-511 rows carry it in the working-tree plan, cod_v2 H5), step 2, a point-grid-only planted check (the
  honest outer-relaxation underbound lies between `1.25` and `1.49907` MPa, checked), a failure row and Done when, one
  acceptance item; others unchanged: no other child cites §26.6's LP values, and §28A, §28A.1, §50.2
  G-GYM-41/-42/-43/-46/-510 and G-IO-40 have no edit since round 3
- FW-22 (6 children): FW-22.03: the D1P-057 sentence (never reviewed by round 3) cited "§29.6 NL-70 scope refusal";
  now App. K's meaning of `FCHEM-CLM-ENDPOINT-SCOPE` with §6.7, §29.6 and NL-70 (§7.4), and §29.6 in Plan references;
  the edit landed whole otherwise (the out-of-axes use was the [U]); others unchanged: row 22, §20A.6, §50.2
  G-RUNG-140 and NL-07/NL-70 have no edit since round 3; D1P-057's other defaults (K-PROMO deny-all at M3, digest
  mismatch ineligible, joint analysis with arm (r)) are carried in .01-.04
- FW-23 (5 children): FW-23.04: D1P-057's accepted granular change ("FW-22/FW-23 share one sealed analysis record
  digest") was not carried; step 3 and a planted check have arm (r)'s and G-RUNG-140's records cite the one joint
  seal's digest on shared clusters (§20A.6), one acceptance item; others unchanged: .01-.03, .05 checked against
  row 23, §50.2 G-GYM-40 arm (r), §51.1 KILL-GYM-40, §20A.6 and §54.15 (no edit since round 3)
- FW-29 (11 children): FW-29.01: quotes §23.3's PROT-DSC-60 counts as amended (≥ 3 hold temperatures × ≥ 3 capsule
  size fractions, "≥ 2 fitted after holding one out" × ≥ 5 cycles; D1P-059); step 2's default of "at least two hold
  temperatures" and its [U] cycle count contradicted them; a short panel is recorded non-conforming ([U] default: the
  affected arm `Underpowered`); Done when follows, one superseding acceptance item; §16.8's "at least two size
  fractions" still stands in the plan (proposal); FW-29.09: unit test for amended §16.8's admission of the orthogonal
  observation model, then aligned to the working-tree §16.8 of the D1 Phase C fix (world (i) separated from both (ii)
  and (iii), `capsule_state` recorded), two acceptance items, two notes; FW-29.11: the integration's steps 5 and 7
  handed to "FW-10" and paraphrased §54.9 while step 3 and Done when still decided KILL-RUNG-61 at the M4 exit here;
  now it writes the decision record and module state and FW-10.10 records both (§54.9 recorder rule quoted, D1P-039),
  one superseding acceptance item; epic: KILL-RUNG-61 coverage bullet names FW-10.10; others unchanged: FW-29.04's
  `Underpowered` rule (fewer than three fractions) matches; .02, .03, .05–.08, .10 have no plan edit since round 3
  (FW-29.10's "two size fractions" is the §16.8 DERIVATION, not the panel count); cc_f2's FW-29-P2, P3 and Q1 are
  answered by the plan, P1 and Q2–Q4 stand; no §47.3 signing residue
- FW-24 (13 children): FW-24.10: steps 6-7, failure rows, Done when and +1 item carry amended §56.6 row 24's Closes-on
  (transfer arm "scored by the M5 exit", D1P-058) as an M4 interim never-PASS disposition plus the M5 final, and
  §54.10's OPEN-OWN-08 cap record (UNMEASURED-KILLED, Unavailable, OPEN-DUR-80 beside; scored-before-M4 case [U]);
  FW-24.13: the D1P-058 bullet had pinned the MVC Opens-on clause to the transfer arm; split into a transfer bullet
  (amended Closes-on quote, cap record) and a flagship-arm bullet ([U] which arms; default .03-.07), close-out
  property checks, Done when and a superseding +1 item for interim vs final (cod_v2 M7: M4 hand-off no longer waits on
  the M5 record); FW-24.03, FW-24.04: measured-card [U] source replaced by amended row 24's Opens-on quote (.04 had
  also allowed other admitted cards; +1 item); FW-24.07: "set minimum 1.49907" residue now the §26.6/G-GYM-511
  grid-restricted witness value with the >= 1.25 MPa continuous-set underbound, point-grid-only Sampled (D1P-056; +1
  item); epic: clause-coverage item quoting the amended Opens-on and Closes-on (cells untouched; refresh proposed by
  cc_p7); others unchanged: .01, .02, .05, .06, .08, .09, .11, .12 checked for MVC, M5-transfer, 1.49907, request-kind
  and FW-10-assembler residue (none); .13 step 5 already names FW-10 as the unified M4 assembler (D1P-039); round 3's
  Question 2 whole-epic edges stand
- FW-30 (11 children): FW-30.09: the no-separation outcome was D1P-060's `Underpowered`; the plan now reads (§16.9
  Gates, §50.2 G-RUNG-62, row 30; D1 Phase C fix in the working tree) `Unavailable` without eligible data,
  `Underpowered` when the preregistered adequacy check fails, `CriterionNotMet` for an adequately powered completed
  comparison, conclusion `Inconclusive` unless a registered rule applies; step 4, three unit controls, failure row and
  Done when follow, one superseding item; §16.9's G-RUNG-62 row still says `Indeterminate` (proposal); FW-30.07: seals
  that adequacy check ([U] form), one item; FW-30.10: the integration's FW-30.09 input bullet was a run-on fragment,
  BD-175's "[U: writer of the M4 entry]" is resolved by §54.9's recorder rule, step 4 and Done when hand the decision
  and module state to FW-10.10 (D1P-039), one superseding item; FW-30.11: step 2 disposition, step 5 hand-off to
  FW-10.10; FW-30.02: PD-626 is only the geometry-swapped pull-off (App. K), the area-normalization mutant is
  unnumbered, one superseding item; FW-30.03: pooling-guard property (each complete history checked alone, §50.2 as
  restored), one item; epic: coverage items for the discrimination rule and FW-10.10 (cells left); cc_f2's FW-30-P1
  is answered by PD-626 (both arms), P2 by the disposition rule, P3 stands; others unchanged: .01, .04–.06, .08
  (G-DUR-61 arm (c)'s PD-629 edit changes no FW-30 input); no §47.3 signing residue
- FW-31 (7 children): FW-31.06: the integration's cap clause read "records the kill at the M4 exit via FW-10" and
  dropped §54.10's "with `OPEN-DUR-80`'s governing default recorded beside them" (and the plan's current rule-7
  conclusion and action); it now quotes §54.10 (D1P-007), names FW-10.10, adds a cap step 5, a cap-fixture unit test,
  a Done-when clause and one acceptance item, with a [U] for the cap case where this row opened at M4 (Question);
  FW-31.07: hand-off names FW-10.10 and the cap record; epic: KILL-RUNG-492 coverage bullet adds the cap record;
  others unchanged: FW-31.03's integration edits (drained "solid plus capillary, zero viscous suction", undrained
  "Stefan term at conserved layer volume", PD-627 (i)–(ii)) landed whole and match §50.2 and App. K; no
  `Indeterminate` residue in the family; cc_f2's FW-31-P1, P2 and P3 are answered by §50.2, PD-627 and §54.10, Q1–Q3
  stand; no §47.3 signing residue
- FW-32 (11 children): FW-32.10: the integration's cap clause read "recorded at the M4 exit via FW-10" without
  §54.10's OPEN-DUR-80 default (and the plan's current rule-7 conclusion and action); it now quotes §54.10 (D1P-007),
  names FW-10.10, adds a cap step 5, a cap-fixture unit test, a Done-when clause and one acceptance item, with a [U]
  for the cap case where the row opened (Question); FW-32.11: hand-off adds the cap record; FW-32.01: Purpose quoted
  §39.3's Thiele sentence before D1P-060; now with its k-source clause (`FCHEM-DUR-KINETICS-OWNER`); FW-32.03:
  Purpose quote now carries §39.3's bulk-rate refusal (`FCHEM-DUR-MECHANISM-CHANGE`), verbatim, though the plan
  inserts it mid-phrase ("never a bulk (...) rate"; proposal); epic: KILL-DUR-493 coverage bullet adds the cap
  record; others unchanged: FW-32.01's k-source Inputs, FW-32.03's bulk-rate step and FW-32.07's PD-628 mutant (the
  integration's edits) landed whole and match §39.3, §50.2 and App. K; cc_f2's FW-32-P1 to P4 are answered by §39.3,
  PD-628 and §54.10, Q1–Q3 stand; no §47.3 signing residue
- FW-33 (9 children): FW-33.05: its "verbatim" G-GYM-494 quote still ended "picks one by marginal fit fails"; now the
  amended row ("or proposes a non-conserving/dimensionally inconsistent amendment fails (PD-630; beads D1)", D1P-061),
  and the triple arm runs PD-630's amendment form too (rejected by FW-33.03's checks, obligation named; Inputs, step
  5, property, failure row, Done when), one acceptance item; FW-33.06: compiler plants cite PD-630; P-L5-1 answered
  only in part: PD-630 covers the marginal-fit selector and the non-conserving/inconsistent amendment, not the margin
  or false-discovery arms, so their [U] fixtures stay proposed, one acceptance item; FW-33.08: Inputs name this family
  as the recorder of §54.9's new A05 workbench row and read its kill cell "KILL-GYM-494 (tranche end)" as §51.1's
  "Month 30 (M5 exit)" (§28A.1 agrees), an earlier tranche end being KILL-PORT-40's case [U; P-E-1], one acceptance
  item; epic: clause coverage items 9 (PD-630 clause: .03, .05, .06, .09) and 10 (§54.9 row: .08), cells left; others
  unchanged: .03's and .09's integration edits read whole (PD-630 on the right plants, no stray fragment), .01, .02,
  .04, .07 against §28A.1 and §51.1 KILL-GYM-494 (quotes match); no §47.3 signing text
- FW-34 (10 children): FW-34.04: the D1P-061 integration edit left step 1 reading "is rejected. (refuses
  `FCHEM-GYM-STUDY-MIXED` under NONGOAL-08; ...)."; now one clause naming the code, and the unit test names it too,
  one acceptance item; others unchanged: no plan edit since round 3 touches row 34, §20A.7 G-RUNG-495, §51
  KILL-RUNG-495 or KILL-GYM-05; §20A.5's one edit (D1P-054: SRP lowers as a `Describe`-declared worker capability
  operation) is FW-19's and no FW-34 child states the old "worker request kind"; GF-76 numbers, the 10% threshold and
  FW-34.07's R3 comparator default re-read; no §47.3 signing text
- FW-41 (7 children): unchanged: §56.6 row 41, §6.9 G-CLM-71 and G-CLM-72, §7.2 K-PROMO, OPEN-CLM-01, KILL-CLM-02 and
  OPEN-CLM-70 have no edit since round 3; FW-41.02 already runs on FW-10.02's K-PROMO path, which carries amended row
  10's "coordinated with §56.6 row 41" (D1P-039), and FW-41.07 hands its records to FW-10.10, the unified M4 exit
  assembler; no §47.3 signing residue
- FW-42 (6 children): FW-42.05: Purpose quoted G-GYM-102's §50.2 criterion "verbatim" as it read before D1P-063; now
  the amended text (PD-631, PD-632, "non-smooth points leave scope"); step 5's PD-631 planted the flagship-named
  module and journey-id branch only, so the PD-631 case "flagship-named crate" (INV-SUB-05) is added and the failing
  run names PD-631, one acceptance item; others unchanged: §37.6 and row 42 have no edit since round 3; cc_f3's
  FW-42-P1 is answered by PD-631, FW-42-P2 (no code for an invalid package) stands with FW-42.02's default
- FW-35 (7 children): FW-35.03: both G-DUR-61 quotes were the pre-D1 text; now amended §9.8 arm (c) ("with tolerance
  declared and held-out counts reserved by digest before fitting ... (PD-629 ...)") and §50.2 ("reserved by digest
  with declared tolerance before fitting ... (PD-629 fails)"), D1P-060; step 1 checks both predate the fit (else
  rejected as planted arm (i)'s case), unit test, Done when, one acceptance item; FW-35.02: step 4 declared the
  tolerance only "before the holdout is opened", with the fit's own prediction interval as the [U] default; now a
  pre-fit declaration cited in the `FitReceipt`, never a fit-derived value, unit test, Done when, one superseding
  item; FW-35.01: arm (c) quote refreshed, paragraph reflowed; FW-35.06: Inputs said "FW-10" and steps 3-4 kept the
  stale "[U: M4 exit-record bead]"; now §54.9's recorder rule quoted (D1P-039), the module state handed to FW-10.10,
  Done when and refs follow, one superseding item; FW-35.07: step 5's M4 hand-off names FW-10.10; epic: coverage names
  FW-10.10 and adds the amended arm (c) clause (.01-.03), cells left; others unchanged: .04, .05 (no plan edit to
  §23.1, §23.3 PROT-AGE-07 or PROT-SURF-01, §39.2, §16.4 since round 3); KILL-DUR-61 (§9.8, §51.1) and §54.9's surface
  row re-read (match); row 35's Closes-on still pins the M3 row to the M4 exit against the recorder rule's "keeping
  the M3 bead free to close at M3" (P-E-2); no §47.3 signing text
- FW-43 (9 children): unchanged: the integration's PD-632 edits to FW-43.02, .04, .05 and .07 (R3-after) landed whole
  and match §50.2 G-GYM-102's amended text ("wrong unit/checkpoint/law version or smooth sensitivity at a planted
  kink"; non-smooth points leave scope `FCHEM-GYM-EXTENSION-GAP`); partial G-GYM-102 quotes in .05, .08, .09 are still
  substrings of the amended row; §37.6 and row 43 have no edit since round 3; cc_f3's FW-43-P3 is answered by PD-632
  and FW-43-P2's gap default is confirmed by the plan, while its stale-checkpoint and law-version codes (FW-43.03
  [U]), FW-43-P1 and FW-43.06's unequal-budget PD stay open
- FW-44 (9 children): FW-44.08: Purpose quoted G-GYM-103's §50.2 criterion "verbatim" without D1P-063's PD-633 clause;
  now the amended text; step 6 named the independent-branch requalifier as PD-633, which PD-633 does not name, so it
  is kept beside PD-633 as an unnumbered [U] case and each PD-633 case is mapped to its wording; the failing run names
  PD-633, one acceptance item; FW-44.06: its "signed" parenthetical, aligned by round 3, quoted §47.3 without the
  narrowed rule; now it quotes the current text (OPEN-OWN-100's cooperative default, refused without author, reviewer
  and rationale (§30.8), a recorded attribution until a custodian is named); others unchanged: FW-44.07 claims no edge
  to FW-10.07 (D1P-047, R3 Q3 kept), §29.7, §33.7 and row 44 have no edit since round 3; cc_f3's FW-44-P1 is answered
  by PD-633 except the independent-branch case
- FW-36 (10 children): FW-36.08: G-RUNG-64's bracket ratio was a bare [U]; amended §18.5 (D1P-064) now gives the
  gate's rule, "sealed per model family before evaluation; default conservative factor [0.5×, 3×] unless tightened by
  ADR", carried as the SR3 arm's default ([U]: the SR3 sentence names no ratio), unit test, Done when, one acceptance
  item; FW-36.09: step 5 (integration) said "without pinning open through M4" and handed to "FW-10" while step 3
  decides KILL-RUNG-150 at the M4 exit; now §54.9's recorder rule quoted, decision record and module state handed to
  FW-10.10, the conflict with row 36's kill-free Closes-on flagged [U; P-E-2]; step 2's stray "(owned here per beads
  D1 / D1P-061)." fragment rejoined; Done when, refs, one acceptance item; FW-36.10: step 7 names FW-10.10; epic:
  coverage items 6 and 11 updated, item 12 for amended rows 1 and 2's row-36 clauses (D1P-038), cells left; others
  unchanged: .01-.07 have no plan edit since round 3 (§17.1's c_p/k edit is CG2-08's, FW-01's; PD-169 per App. K); the
  G-RUNG-05 opening-rule point is left to cc_f5 (cod_v2b finding 33); no §47.3 signing text
- FW-45 (11 children): FW-45.02: Purpose quoted §24.3 item 4(b) without D1P-064's "else
  `FCHEM-ID-COMPOSITION-UNCLOSED`"; now the amended text, and the non-closing unit test asserts the code, one
  acceptance item; FW-45.08: Purpose quoted §8.4 without D1P-064's `FCHEM-GYM-STUDY-MIXED` clause; now the amended
  text; step 4's integration edit was a lowercase parenthetical sentence after its own full stop, now one sentence; a
  unit test asserts the code, one acceptance item; FW-45.11: step 5 left the M4 exit record to an unminted "[U: id]"
  bead; amended §56.6 row 10 makes FW-10.10 the unified M4 exit record writer and FW-10.10 cites FW-45 (KILL-GYM-530,
  -531), so the records go to FW-10.10 with no edge, one acceptance item; others unchanged: G-GYM-530 and G-GYM-531
  §50.2 rows, KILL-GYM-530/-531, §26.5 and §23.1 have no edit since round 3; no §29.6 count in the family; cc_f3's
  FW-45-P1 and P2 are answered by D1P-064, FW-45-P3 (cost-per-bit and net-gain metric) stands
- FW-37 (11 children): FW-37.05: the D1P-061 edit (never reviewed by round 3) put `FCHEM-RUNG-OUT-OF-DOMAIN` in step 3
  and the failure table but the unit test still said only "refuses"; it now names the code and covers the network form
  too, one acceptance item; others unchanged: no plan edit since round 3 touches row 37, §18.5's rare-event text,
  INV-RUNG-470, G-RUNG-66 (GF-73, PD-419) or KILL-RUNG-151 (§18.5's one edit is G-RUNG-64's bracket ratio, which no
  FW-37 child states); KILL-RUNG-151's date ("second phase review after host admission; ≤ month 36") keeps §54.9's
  recorder rule out of FW-37.10; FW-37.03's declared-method [U] stands as D1P-061 verified; round 3's FW-37.01 and
  FW-37.10 defaults stand; no §47.3 signing text
- FW-46 (13 children): FW-46.01: INV-WEDGE-03's "signed", aligned by round 3, read "means §47.3's recorded
  attribution" without the cooperative-default scope; now it quotes the current §47.3 (OPEN-OWN-100's cooperative
  default, recorded attribution until a custodian is named, external evidence under §7.2 A3 and §27.3), and the
  G-GYM-102 entry quote, no longer verbatim after D1P-063, carries PD-631's clause; FW-46.03: the current §47.3
  refuses a signed record "without them (§30.8)" and no test carried it: unit test and failure row for an event
  lacking author, reviewer or rationale (code [U], §47.3 and §30.8 name none), one acceptance item; FW-46.05: step 2's
  "signed" parenthetical aligned the same way; FW-46.13: step 5's "[U: id]" exit-record bead replaced by FW-10.10, the
  unified M4 exit record writer, which cites FW-46 (D1P-039), one acceptance item; others unchanged: FW-46.03's §47.3
  quote already matches the current text; G-GYM-532/-533 rows, KILL-GYM-532/-533, §29.7 and §37.6 have no edit since
  round 3; cc_f3's FW-46-P1 to P3 stand
- FW-38 (12 children): FW-38.02-.10: each opening precondition still quoted the pre-D1 cell "The `diffusion_cell` row
  (BD-152)"; now amended row 38's "The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1)" (D1P-062),
  FW-03.01 precondition and round 3's edges unchanged, bullet reflowed; FW-38.11: Inputs carry the amended Opens-on;
  step 4 (integration) said "M3 beads close without pinning open through M4" and handed to "FW-10" while step 2
  decides the three kills at the M4 exit; now §54.9's recorder rule quoted, records handed to FW-10.10, the conflict
  with row 38's kill-free Closes-on flagged [U; P-E-2]; step 1's recorder cell quoted; Done when, refs, one acceptance
  item; FW-38.12: step 6 names FW-10.10; epic: coverage items 11 (amended Opens-on) and 12 (recorder rule), cells
  left; others unchanged: FW-38.01's D1P-062 edit reads whole; no other BD-152-as-opener text remains; §26.6's
  G-GYM-511 LP edit (D1P-056) and §30.5's new PROT-PERM-01 row (D1P-042) change no FW-38 text; FW-38.10's
  unset-tolerance-is-a-miss default is left to cc_f5 (cod_v2b finding 40); no §47.3 signing text
- FW-47 (5 children): FW-47.04: Purpose quoted G-RUNG-64 "verbatim" as it read before D1P-064; now the amended §18.5
  text ("sealed per model family before evaluation; default conservative factor [0.5×, 3×]", which step 1 already
  carried); arm (c) left the ratio's direction implicit and §18.5 does not fix it, so it is [U] with the fail-closed
  reading estimate_s / measured_wall_s in [0.5, 3] (a wall time above twice the estimate fails), one acceptance item;
  others unchanged: no child cites §18.4 for G-RUNG-08 (FW-47.01 cites §18.1 and §50.2); G-RUNG-08's amended cell
  (PD-621, D1P-045) is FW-07.02's and FW-47.01 only reads its record; G-RUNG-65, INV-RUNG-62/-63, §18.1's costs and
  §54.9's SRM-QM row have no edit since round 3; FW-47.05 keeps its lane hand-off to FW-07.09 (edit 40 concerns
  ADR-063 modules, as lane A found); cc_f3's FW-47-P1 is answered by D1P-064
- FW-39 (8 children): unchanged: no FW-39 child was edited by the D1 integration and no plan edit since round 3
  touches row 39, §6.4 routes (a)-(c), §6.9 G-CLM-71, §50.2's row, OPEN-CLM-70 (§6.9 and §53.1, default and "Month 18
  (M3 exit); before the first K-PROMO attempt" re-read) or ADR-072 (the only §54.4 edits that name G-CLM-71 add
  CG3-05's worker arm and M1 ledger ingestion, which no FW-39 child states); D1P-062's confirmed defaults stand; round
  3's FW-39.07 planted registers kept; no §47.3 signing text
- FW-40 (7 children): unchanged: no FW-40 child was edited by the D1 integration and no plan edit since round 3
  touches row 40, §11.3 (four families, `AssumedAmbiguity`, the e = 3 case), §11.4 or §50.2 G-CLM-74 with PD-178, §7.6
  or §27.4 (§29.6's edits add `FCHEM-SUB-CHECKPOINT-MISMATCH` and recount; the CLM use row with
  `FCHEM-CLM-AMBIGUITY-UNDECLARED` is unchanged); D1P-062's confirmed defaults and round 3's FW-40.07 pending list
  stand; `AssumedAmbiguity{author, rationale}` is a typed label, not a §47.3 signed record
- FW-48 (8 children): FW-48.04: Purpose quoted §46.8's ResumableStudy row as it read before D1P-064; now verbatim with
  the restart reference and `FCHEM-SUB-CHECKPOINT-MISMATCH`; step 3 names the reference (when it is declared is [U],
  default with the criterion before the first attempt), and the wrong-hash unit test asserts the code, one acceptance
  item; FW-48.07: the D1P-064 integration left step 3 ending in a parenthetical after its own full stop and added
  "declared before the run", which the plan does not say; rewritten as sentences quoting §46.8 verbatim (a multiday
  campaign exceeds the cap, so its reference is the multi-segment one), the declaration time now [U]; FW-48.02: step 3
  aligned to the narrowed §47.3 (OPEN-OWN-100's cooperative default, recorded attribution, owner-channel signatures on
  §47.7's qualified strong-separation path); others unchanged: OPEN-OWN-02's default, G-SUB-102's §46.8 and §50.2 text
  and §46.8's default quotes still match; FW-48.05 step 2's runner-attestation default left to cc_f5 (cod_v2b finding
  42); FW-48.08's exit-record [U] stays (row 10's assembler covers rows 7 and 11 and §54.9 modules, not FW-48);
  cc_f3's FW-48-P2 is answered, and FW-48-P1's no-declared-criterion part stays open
- FW-49 (6 children): FW-49.05: the amended §54.10 cap row (beads D1) records every M5/M6 kill whose forward row does
  not open at the M4 exit as `UNMEASURED-KILLED` with status `Unavailable` and OPEN-DUR-80's default beside it, and
  the M4 phase review lists kills; step 3 quotes it verbatim for M4 under OPEN-OWN-08's cap, refs add §54.10 and
  §56.7, one acceptance item; FW-49.06: step 3's "[U: its bead id]" exit record is, for M4, FW-10.10, the unified M4
  exit record writer (§56.6 row 10, D1P-039), with no edge; the [U] narrows to M3, M5 and M6, one acceptance item;
  others unchanged: FW-49.04 states no §29.6 count and regenerates the catalogue "whenever a code is minted", so
  `FCHEM-SUB-CHECKPOINT-MISMATCH` and the on-disk "register 168: 248" (the integration log's 164/244 is superseded by
  the Phase C text) need no edit, and no child in FW-41 to FW-49 quotes the count; §41.6 rules 1-6, §0.2 item 7, §54.0
  rules 5 and 6, §54.6's OPEN-OWN-08 ruling, G-WK-02, KILL-WK-02/-03 and INV-WEDGE-04 still match their quotes; the
  new §41.5 transitive-registry clause belongs to BD-020/BD-605, not to the bump procedure

## Summary

44 of the 49 families changed in substance; FW-15, FW-39, FW-40, FW-41 and FW-43 stand unchanged. 139 children and
21 epics carry an `R4 cc_p7` content note; six more children were only reflowed (50 reflowed in all). No label was
added, no child created, no status changed, no edge removed and no `--force` passed. One edge was added: FW-14.01 →
FW-12.04 (`fc-fw-14-lbz3.1` → `fc-fw-12-aloe.4`), the child that registers and seals the M5 DUR2/DUR3 series that
amended §56.6 row 14 opens on (D1P-049). Epic edits leave every Phase, Work, Opens-on and Closes-on cell as written;
they touch the Decomposition table, its clause coverage and the epics' body-item notes. A few children carry two
`R4 cc_p7` notes (the reflow and a content change, or FW-29.09's two content steps), and FW-10.10's second body edit
(FW-13 in its later-epics Inputs) carries none of its own; the FW-13 line records it.

What the round found, by kind:
- **Integration edits that never landed whole.** Dangling fragments of the replaced text (FW-16.06, FW-17.03,
  FW-21.16, FW-26.04, FW-30.10, FW-34.04, FW-36.09, FW-45.08, FW-48.07), a clause stated twice (FW-01.10), and "[U]"
  or "logged as a proposal" text that the same plan edit made stale (FW-01.09, FW-01.14, FW-03.02, FW-03.04, FW-05.01,
  FW-06.02, FW-06.03). All repaired.
- **D1 clauses no child carried.** D1P-043 was only "verified aligned", and no FW-04 child carried its sealed cohort
  and hypothesis signatures or its ordinal hydrolysis claims. Other D1 edits reached one part of a child (a step or
  the failure table) but not its tests, its Done when or the siblings quoting the same clause: D1P-038 (FW-02.06),
  D1P-041 (FW-02.02), D1P-059 (FW-27.07, FW-28.05), D1P-061 (FW-37.05), D1P-062 (FW-38.02 to .10). All now carried.
- **The unified M4 exit assembler (D1P-039).** Children that handed their records to "FW-10" or to an `[U]` bead now
  name FW-10.10, which writes the M4 exit record, and FW-10.11, its close-out: FW-11.08, FW-13, FW-27.09, FW-28.10,
  FW-29.11, FW-30.10, FW-31.06, FW-32.10, FW-35.06, .07, FW-36.09, .10, FW-38.11, .12, FW-45.11, FW-46.13, FW-49.06.
- **The §54.10 24-month-cap rule (D1P-007).** Quoted and applied in FW-10.10, FW-12, FW-13, FW-14, FW-24.10,
  FW-31.06, FW-32.10 and FW-49.05; two corrections, OPEN-OWN-06 → OPEN-OWN-08 (FW-13.06, FW-14.10).
- **§47.3's narrowed signing rule.** Aligned in FW-44.06, FW-46.01, .03, .05 and FW-48.02; no other family restates
  the old reading.

Round 3 items the plan now answers: P-L2-1 (G-RUNG-50's dissipation PD) by PD-622 (FW-16.06), with Question 7
closed; Question 1 (FW-14.01's G-WEDGE-05 wait) by D1P-049, lane B's FW-12.04 edge and cc_f5's later fix (below); the
cc_f2 and cc_f3 D1f proposals the family lines name as answered. Partly answered: P-L5-1 by PD-630 (narrowed below).
Still open: P-L3-1 (G-RUNG-491's M3 arm PD) and P-L3-2 (stale "row at line N" pointers; they have moved again).

**Concurrent writers.** Rounds 5 and 6 polished other partitions, and cc_f5, applying the D1 Phase C findings that
`D1_PROPOSALS_VERIFY_cod_v2.md` and `D1_PROPOSALS_VERIFY_cod_v2b.md` raised (handed over by
`D1_PROPOSALS_FIX_cod_f2.md`), wrote forward issues during this round and edited the working-tree plan. Every lane
re-fetched a body right before writing it.
- 18 issues have a cc_f5 (or cod_f2) note after this round's note: FW-08.08, FW-10, FW-10.10, FW-12, FW-14,
  FW-14.01, FW-16, FW-19, FW-19.01, FW-19.02, FW-20, FW-24, FW-25, FW-26, FW-29.01, FW-29.09, FW-30, FW-33.06.
  Compared against each lane's last written body, every line this round added is still present, except where cc_f5's
  later fix supersedes it: FW-10.10's kill list (cod_v2 H2), FW-14's and FW-14.01's text on the FW-12.08 edge (cod_v2
  H3; cc_f5 removed that edge and retitled FW-14.01), one FW-19.01 line (H4), and FW-29.01's note that §16.8 predates
  §23.3's counts (M6; §16.8 now matches).
- Lane D aligned FW-29.09, FW-30.03, .07, .09, .10, .11, FW-31.06 and FW-32.10 to the working-tree plan text of that
  fix (cod_v2 H2, H6 to H8: §16.8, §16.9, §50.2 G-RUNG-62, §54.10, §56.6 row 30), not to the integration log.
- cod_v2b findings 33 (FW-36's G-RUNG-05 opening rule), 40 (FW-38.10's unset tolerance) and 42 (FW-48.05 step 2) are
  cc_f5's and were left to it.

## Proposals

Each is a plan defect; its default stands in the beads until the proposals cycle rules. The lane id is in brackets.
- **P-R4-1 [A-1] G-RUNG-08 cites the wrong section.** G-RUNG-08 is the SRM-QM gate of §18.1 ("Gate (G-RUNG-08;
  D-014)", L3858); §18.4 is SRM-PF. §50.2 L12271 `| G-RUNG-08† | SRM-QM within-family test (§18.4) |` → `(§18.1)`;
  App. K L15974 `| G-RUNG-08 | SRM-QM within-family test (§18.4) | §18.4 (also §50.2) |` → `(§18.1) | §18.1 (also
  §50.2) |`.
- **P-R4-2 [C-1] "Request kind" residue after D1P-054.** The 1-D path is now a `Describe`-declared capability
  operation, "never a new frame kind". Still in the old terms: §20A.5 L4329 "whether that kind is added is
  OPEN-RUNG-40"; §20A.7 L4504 "| **OPEN-RUNG-40** | One new worker request kind for the 1-D path."; §54.5 L13056
  "SRP's 1-D path if OPEN-RUNG-40 adds the worker kind"; §53.1 OPEN-RUNG-40's resolution "the ratchet count (≤ 12)".
  Each should name the capability operation (D1P-054's wording).
- **P-R4-3 [D-3] §39.3's parenthetical splits "bulk rate".** L9095–L9096 read "never a bulk (a bulk-rate claim outside
  the regime boundary refuses `FCHEM-DUR-MECHANISM-CHANGE`; beads D1)" and then "rate."; move the parenthetical after
  "rate".
- **P-R4-4 [E-1] A05's kill date.** §54.9's Model-revision workbench row (L13137) reads "KILL-GYM-494 (tranche end)";
  §51.1 says "Month 30 (M5 exit)" and §28A.1 "Kill: KILL-GYM-494 at the M5 exit". Change the cell to "KILL-GYM-494
  (month 30)"; a tranche that ends earlier without the G-GYM-494 record falls under KILL-PORT-40.
- **P-R4-5 [E-2] The recorder rule against M3 rows that decide a month-24 kill.** §54.9: "...records its month-24
  graduation/shelving entry in BD-175's table, keeping the M3 bead free to close at M3". But row 35 closes on
  "G-DUR-61 arm (c); KILL-DUR-61 at the M4 exit", and FW-36.09 and FW-38.11 decide KILL-RUNG-150 and KILL-GYM-150 to
  -152 at the M4 exit though rows 36 and 38 name no kill. Either (a) move those decisions to FW-10.10 (row 10
  "assembles the unified M4 exit record from rows 7, 11 and the §54.9 module verdicts"), make FW-36.09 and FW-38.11 M3
  entry records and amend row 35's Closes-on; or (b) add to §54.9 that a forward M3 row deciding a month-24 kill stays
  open until it does. Default in force: the families wait (fail-closed), and FW-10.10 records the entries.
- **P-R4-6 [L5-1, narrowed] G-GYM-494's margin and false-discovery arms.** PD-630 plants the marginal-fit selector
  and the non-conserving or dimensionally inconsistent amendment, not these two arms; FW-33.06 keeps its `[U]`
  fixtures. §50.2 G-GYM-494: add "(a planted always-accept workbench exceeds the sealed false-discovery bound and
  fails; a planted catch-all restatement does not beat the catch-all by the margin)", with PD ids the lead mints.
- **P-R4-7 [F-1] PD-633 omits the independent-branch case.** §50.2 G-GYM-103: "PD-633 (replay tolerating missing
  dependency, stale calibration retained, or T-QUARANTINE bytes exported) fails (beads D1)" → "PD-633 (replay
  tolerating missing dependency, stale calibration retained, a requalification that touches an independent branch, or
  T-QUARANTINE bytes exported) fails (beads D1)".
- **P-R4-8 [F-2] FW-49 in the M4 exit record.** FW-49 closes on "Each exit record", but FW-10.10 cites FW-44, FW-45
  and FW-46, not FW-49. A body edit in FW-10.10 (cite FW-49.06's M4 bundle, no edge) needs no plan change; if the plan
  should say it, §56.6 row 10 reads "assembles the unified M4 exit record from rows 7, 11, row 49's exit bundle and
  the §54.9 module verdicts".
- **P-R4-9 [F-3] When a `ResumableStudy` restart reference is declared.** §46.8's row: after "where RULE 1.1 caps a
  single run" add "(the reference kind declared with the criterion before the first attempt)".
- **P-R4-10 [F-4] G-RUNG-64's ratio direction.** §18.5: "brackets the measured wall time within its declared ratio
  (sealed per model family" → "brackets the measured wall time within its declared ratio (estimate ÷ measured wall
  time; sealed per model family".
- **P-R4-11 [B-1, C-2, D-4, A Q1] Stale epic cells.** The epic bodies quoted the §56.6 cells as they were before the
  D1 edits; cc_f5 has since copied the amended cells into every epic but one. FW-38's Opens-on still reads "The
  `diffusion_cell` row (BD-152); BD-175's §54.9 module table for the module record" against the plan's "The
  `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1); ...". Left for cc_f5 (it holds cod_v2b finding
  40 on FW-38). No plan text changes.

Settled during the round: [B-2] (remove FW-14.01 → FW-12.08 and retitle FW-14.01; cc_f5 did both under cod_v2 H3);
[D-1] (§16.8's "at least two size fractions") and [D-2] (§16.9's `Indeterminate`), both fixed in the working-tree
plan by the D1 Phase C fix; [D-4] (FW-25's body heading now matches its title).

## Questions for the lead

Each carries the fail-closed default used.
1. **FW-05.01: 200 or 500 seeds** for the CGR-80 count? Default: 500 seeds at ≤ 38, registered before any run.
2. **FW-02.02's condensed-phase density method and reference** are `[U]`. Default: frozen in the manifest with the
   sealed thresholds; no density comparison means no pass.
3. **FW-04.01's cohort size and hypothesis signatures** are `[U]`. Default: sealed per journey before opening; a
   journey with no seal, or below its cohort, takes its row's typed refusal.
4. **Row 8's unfunded `NoClaim`/`Unavailable` against §54.0 rule 7's `NotApplicable`.** Default: row 8 governs (test
   disposition `Unavailable`, no claim above `NoClaim`, never `CriterionMet`); cc_f5 has since rewritten FW-08.08's
   items under cod_v2 M3.
5. **§50.1 G-ID-07 dropped "permutation-invariant".** Default: CG3-01 stays in FW-03.05 as a property the identity
   partition implies.
6. **The expired probe slot that G-RUNG-08 (FW-07.02) and KILL-WEDGE-07 (FW-06.09) reuse** is `[U]`. Default: with
   no slot free, `UNMEASURED-KILLED` (`OperationallyBlocked`).
7. **FW-10.10 and FW-11.08.** FW-10.10 assembles the M4 exit record "from rows 7, 11 and the §54.9 module verdicts"
   with no edge to FW-11.08, a later epic. Default: no edge; FW-11 is "cited when FW-11 closes", never PASS.
8. **FW-12.03 under the 24-month cap**, when row 12 opens at M3 with a "KILL-DUR-02 qualification attempt" but
   §54.10 covers kills "whose forward row does not open". Default: with no attempt run, `UNMEASURED-KILLED`,
   `Unavailable` at the M4 exit; an attempt run before M4 keeps its measured outcome.
9. **FW-14.01: amended row 14 asks only that a DUR3 admission be "attempted".** Default: a pair whose KILL-DUR-02
   fired stays closed (no DUR3 mapping for the package).
10. **FW-10.07: "exported via row 44's replay capsules when available"** replaces the old `[U]` that held G-WEDGE-04
    row 3 short of green until FW-44's export existed. Default: the bundle is built from the journey receipts' replay
    handles until FW-44.07's export exists and never waits for FW-44; with FD-09 unadmitted there is no bundle and
    row 3 stays red.
11. **FW-20.06's month-18 record and the containment opening rule** (cod_v2 M8). Default: left as is; cc_f5 has
    since exempted the deadline record (cod_v2 M8).
12. **PD-624's mutant form (FW-17.03)** and **FW-18.03's combination rule**. Default: both `[U]`, fail-closed.
13. **FW-24.10: a transfer arm scored before the M4 exit under the cap.** Default: it keeps its measured disposition;
    only an unscored arm gets the cap record.
14. **FW-24.13: which arms count as "flagship".** Default: every arm in FW-24.03 to .07 run on measured J-A or J-B
    cards.
15. **FW-26: does G-RUNG-07 passed still bind** now that amended row 26's Opens-on no longer says "the SR3 row open
    (BD-120)"? Default: yes, kept in all six children.
16. **FW-31 and FW-32 open before the M4 exit**, a case §54.10's cap rule ("whose forward row does not open") does not
    cover. Default: FW-10.10 records the measured outcome if the measured arm completed; never `MEASURED-MISS`
    without a measured miss.
17. **FW-30.09's title** says "recorded Underpowered (Inconclusive)", while the working-tree §16.9 and §50.2 now give
    a three-way no-separation disposition. Default: the body governs; titles are not changed in polishing.
18. **Does amended §18.5's ratio rule** ("sealed per model family before evaluation; default conservative factor
    [0.5×, 3×] unless tightened by ADR") bind G-RUNG-64's SR3 sentence? Default (FW-36.08): yes, as `[U]`.
19. **The form of G-DUR-61 arm (c)'s pre-fit tolerance (FW-35.02).** Default: a numeric tolerance per reserved
    observable in a pre-fit declaration, never derived from the fit.
20. **FW-44.08's independent-branch requalifier: a PD id?** Default: an unnumbered `[U]` planted case beside PD-633
    (P-R4-7).
21. **FW-46.03: the code that refuses an event with no author, reviewer or rationale** (§47.3 and §30.8 name none).
    Default: rejected naming the missing field, as FW-46.02 rejects an unregistered event.
22. **FW-47.04: which way G-RUNG-64's ratio runs.** Default: estimate ÷ measured wall time within [0.5, 3] (P-R4-10).
23. **FW-48.04 and .07: when the restart reference kind is declared.** Default: with the criterion, before the first
    attempt (P-R4-9).
24. **The bead ids of the M3, M5 and M6 exit records** (FW-47.05, FW-48.08, FW-49.06). Default: `[U]`, minted at the
    exit; only M4 has a named writer (FW-10.10).

## Checks

Run at 20:06, after every lane's last write, with cc_f5 still editing:
- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `VERIFY OK: br equals
  the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges
  follow DECOMPOSE_BRIEF.md`; issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41; plan: 258 beads, 693
  edges; br: 3052 issues, 693 blocks edges between BD issues.
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `258 beads; 258 pass;
  0 still skeletons; 0 with problems`; hierarchy: `307 of 258 plan beads decomposed; 2704 children; 0 with problems`.
- `br dep cycles --json`: `"count":0`.
- Width: one forward-child line over 118 characters, FW-30.09's title heading (127).
- The same three checks, run as the first two lanes started and before any lane wrote, were also clean.

PASS BEADS R4 cc_p7 DONE
