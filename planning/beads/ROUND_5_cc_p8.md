# Round 5 (polishing the granular set): cc_p8

Partition: `planning/beads/partitions/R5_cc_p8.txt`, 67 families: the six pilots (BD-004, BD-020, BD-035, BD-036,
BD-039, BD-130), then lane 3 (BD-152 to BD-180 with BD-400, BD-403, BD-404, BD-456 to BD-460, BD-500, BD-501,
BD-503, BD-506, BD-301 to BD-311, BD-352 to BD-354, BD-184, BD-187 to BD-191). Decomposed in rounds D1 and D1b
(cc_d1, cc_d2, cc_e3), polished in round 3 by cc_p1 and in round 4 by cc_p6 (`ROUND_4_cc_p6.md`). Brief:
`DECOMPOSE_BRIEF.md`, "Polishing the granular set", read for R5.

Order: families that neither `D1_PROPOSALS_VERIFY_cod_v2.md` nor `D1_PROPOSALS_VERIFY_cod_v2b.md` names first; the
families either file names (and those whose D1 questions the still-unfinished cod_v2b was due to reach) only after
`D1_PROPOSALS_FIX_cc_f5.md` ends with its PASS line. Lines are appended as each family finishes, so lanes interleave.

The plan changed after round 4: cc_v4's M1 (`R2_PROPOSALS_FIX2_cc_v4.md`, commit ff636e4) restored §47.3's "so such
a record is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external
custodian", scoped to records FrankenChemistry produces. Round 4 had aligned nine children of this partition to the
version without it (BD-166.04, .06; BD-400.11, .13; BD-403.10, .12; BD-404.10, .12; BD-458.05). cc_v4's L2 also
rewrote acceptance items in place in BD-157.06, BD-172.06, BD-188.07, BD-189.01, BD-189.02, BD-501.10 and BD-180.05.

## Families

- BD-161 (9 children): .03 quotes the §50.1 G-WK-01 criterion verbatim (with G-WK-101's hermeticity and two-clean-
  build clause) and gains the `J0-touch` digest, `ResourceContract` (§46.7) and clean-build test; .05 quotes the §26.4
  discard rule and its "exploratory: selection not covered" shortlist line, and its discard-guard test now checks the
  deprioritized-in-denominator outcome with a covered honest control; one acceptance item each. .01, .02, .04, .06-.09
  unchanged: CGX-07 envelope, WK refusal names (§29.6), CG1-06 row (§48.4) and §56.0 fields match the plan; archcheck
  residual is the parent `bead` value only.
- BD-460 (7 children): property tests over random inputs named no generator: BD-460.02 (nested chains), .03
  (bracket pairs, with its `δ`), .04 (sets and margins) and .05 (the mutant evaluator, on .02's generator) state a
  seeded generator with the seed in `inputs` and case count [U], a failing case printing its seed (one acceptance
  item each); .01 marks the invented identifiers (`AmbiguitySetId`, `CalibratedSetRef`, the four variant names) and
  .04 the helper name [U] (§11.3 names the families in prose only). .06, .07 unchanged: the J-B-01 e2e with its exact
  refusal, the evidence list, budget lines and out-of-scope lines recheck against §11.3, §11.4 and §50.2.
- BD-162 (9 children): unchanged: re-checked every child against live §27.4 (arms (a)-(d), the ED-04 fixture values,
  the sealed 100-candidate panel, the selection-coverage label, STOP and `IdentifiedResult` invariance), §50.2
  G-GYM-08, §51.1 KILL-GYM-02, §29.6 `FCHEM-GYM-VOI-GATED` and §45.6's coupling refusals; thresholds are quoted
  verbatim, every arm runs both ways, the §56.0 field sets are complete and the edges match the inputs; archcheck
  residual is the parent `bead` value only.
- BD-155 (7 children): BD-155.03 produced the three-field record for every outcome but enumerated only kill
  dispositions: it now records `CriterionMet` on `PASS`, `CriterionNotMet` with `Stop` on `MEASURED-MISS`, and
  `Unavailable` or `Underpowered` on `UNMEASURED-KILLED` (§51.1 KILL-RUNG-01 row), never `Pending`, `NotApplicable`
  or `Superseded`, and its action type holds rule 7's four values (`Continue`, `Stop`, `Shelve`, `Reopen`; §54.0
  rule 7), with a unit test and one acceptance item. .01, .02, .04-.07 unchanged: the §15.4 arithmetic (0.0625,
  28 pairs one unit, ≥ 5 units), the seal refusal tested by name in .01, .04 and .06, the CGR-80 sizing [U], the
  not-run and freeze forms and the budget lines recheck against §15.4, §50.2, §51.1 and §56.5.
- BD-506 (8 children): .05 hands BD-502's `NoKnownIdentifyingAction` its equivalence (structural class or confusion
  set) and missing intervention when `best_next` is `None` (§7.6 type; INV-CLM-12; §27.4 G-GYM-82 (a) "or name the
  missing intervention"), with a unit test on §7.6's computed `k₁k₂` readout; .06 quotes the §50.2 G-GYM-82 criterion
  verbatim and its gate run records the criterion's contraction row (orthogonal assay, justified order reversal) and
  the ρ = 0.5 / 0 values; one acceptance item each. .01-.04, .07, .08 unchanged: the ED-18/ED-19 and ester-band
  numbers re-derived (Bayes error, KL 9/(1+ρ), LLR 3/(1+ρ), 174 specimens) and match §27.4; J-B-05 refusal, D-003 form
  and §56.0 fields stand; archcheck residual is the parent `bead` value only.
- BD-157 (8 children): BD-157.06 (cc_v4 L2 rewrite) planted case 6 now carries the rewritten item 1's wording
  (offered for DUR4, `FCHEM-DUR-INSUFFICIENT-UNITS` naming the missing §9.6 element; §27.3, §50.2), and its lead-in no
  longer says all six refuse `[850]`: cases 1-4 do, with the K-OBS cause, cases 5 and 6 refuse with their own codes
  (§50.2 G-GYM-09 row; BD-157.04's mapping); one acceptance item superseding item 1's lead-in only. Wording only:
  BD-157.01's design states the attribution rule its item 1 holds, with the restored §47.3 clause (§47.7 rule 4);
  BD-157.02's non-admission test names the codes .04 asserts. .03-.05, .07, .08 unchanged: [850] precedence, PD-447,
  custody vocabulary under OPEN-OWN-100, the registration and the four e2e paths recheck against §27.3 and §50.2.
- BD-163 (6 children): .01's Inputs name BD-506.01 (in the parent's dependency BD-506) as the producer of the
  forward-operator type its menu fixtures instantiate, with a new edge .01 -> BD-506.01 and the container's table cell
  updated; no acceptance item (Inputs only). .02-.06 unchanged: GF-04's Fox numbers re-derived (272.7 K, 285.7 K),
  G-GYM-05 matches §26.5 and §50.2 (≥ 90 of 100, VOI only after G-GYM-08, "Gap ladder only"), §39.6's pair, the
  permutation and decoy controls, the selector field and §56.0 sets stand; archcheck residual is the parent `bead`
  value only.
- BD-457 (8 children): .06 now owns the G-DATA-71 entry of `fchem-vv/CONTRACT.md` (the parent's evidence item
  "`CONTRACT.md` updated in `fchem-vv` (`G-DATA-71`, `CG5-01`)"; .02 and .05 carried only the CG5-01 rows), with a
  `check-contracts` read-back test and the diff in its evidence; one acceptance item. .01-.05, .07, .08 unchanged: the
  six-lab values (0.1826, 0.8367, 2.2361, 2.3875) and `n_eff` 1.105 re-derived, §10.4 and §10.6 quotes, the §50.1
  G-DATA-71 row's six arms and fallback, OPEN-DATA-03's lineage default and the §56.0 sets match the plan; .01's "as
  above" points inside the child; archcheck residual is the parent `bead` value only.
- BD-458 (8 children): BD-458.05 (§47.3 delta) PD-62†'s attribution sentence gains the restored clause: the check
  record is "a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external
  custodian" (§47.3; §47.7 rule 4), every test kept. Properties over random inputs named no generator: .01 (threat
  models), .02 (row permutations), .03 (seal chains, timestamps, nonces), .04 (ensembles) and .05 (fixtures) state a
  seeded generator, seed in `inputs`, case count [U], a failing case printing its seed (one acceptance item each).
  .06-.08 unchanged: G-GYM-70's four arms, the registered probe seeds, the J-A-01 e2e with its exact refusal and the
  BD-309 hand-off recheck against §27.1, §27.3 and §50.2.
- BD-165 (10 children): the parent's evidence item "`CONTRACT.md` conformance entries updated in `fchem-protocol`,
  `fchem-packs`, and `fchem-rung-meso`" had no owner but the close-out: .07 now adds the generated-card G-DATA-13 arm
  to `fchem-packs/CONTRACT.md` and .08 the G-VV-CG3-05 arm (with PD-07) to the `fchem-protocol` and `fchem-rung-meso`
  conformance lists plus the parent's CG5-01 determinism line, each with a `check-contracts` read-back test and the
  diff in evidence (§48.2 "Gates live in the crate under test (`tests/` plus the `CONTRACT.md` conformance list)");
  one acceptance item each. .01-.06, .09, .10 unchanged: §36.1 quotes, the 248.4 K pole and 16.5 % plateau re-derived,
  the CG3-05 row (§48.6) values and the §29.6 codes match; archcheck residual is the parent `bead` value only.
- BD-158 (8 children): BD-158.03's invariance property and .04's random scores-and-maps property state a seeded
  generator, seed in `inputs`, case count [U], a failing case printing its seed (one acceptance item each). Wording
  only: .01's design pointed at "the signatures above", which only its acceptance held: it now states them; .01, .03,
  .04 and .05 mark the identifiers the plan does not give [U] (the API, `FrozenClusterMap`, `StratumScope`,
  `AggregatedScore` and the view's fields beyond §10.3's states and `{scope, record}`). .02, .06-.08 unchanged: the
  closed forms, the [U] Monte Carlo sizing, the five gate rows, the G-DATA-04 conformance entry and the J-A-01 e2e
  recheck against §10.2-§10.6 and §50.1.
- BD-161 (addendum, same round): the parent's evidence item "Updated `CONTRACT.md` entries in `fchem-fsim-worker`,
  `fchem-fsim-client`, and `fchem-gym`" had owners only for the worker part (.02): .04 now owns the
  `fchem-fsim-client` entry (CGX-07 mapping, §43.4 fail-closed) and .07 the `fchem-gym` conformance entries for
  G-VV-CG1-06 and real-surrogate G-VV-CGX-05 (§48.2), each with a `check-contracts` read-back test and the diff in
  evidence; one acceptance item each.
- BD-456 (9 children): the parent's evidence item "`CONTRACT.md` conformance lists updated in `fchem-vv` and
  `fchem-gym`" was cited by .09 but produced by no child (the gap round 4 closed in BD-158.06): BD-456.07 now owns it
  (design step 3, a unit check, Files, Evidence; entry form [U]; `crate:fchem-gym` label; one acceptance item).
  Properties over random inputs named no generator: .01 (registrations), .04 (latent laws, noise variances) and .05
  (withdrawal patterns) state a seeded generator, seed in `inputs`, case count [U] (one acceptance item each). .02,
  .03, .06, .08, .09 unchanged: every §10.2 number, the [U] planted forms, the seeded G-DATA-70 sizing, the bead-owned
  J-B fixture with its exact codes and the §50.1 on-failure lines recheck against §10.1, §10.2, §10.6 and §50.1.
- BD-166 (6 children): §47.3 delta: BD-166.04's shortfall-record attestation and BD-166.06's "signed shortfall record"
  reading now quote live §47.3 with the restored "so such a record is a recorded attribution, never an authenticated
  signature, until OPEN-OWN-100's ruling names an external custodian" and "Each record type retains its specified
  signer and reviewer requirements" (wording only, tests kept). BD-166.05's KILL-DUR-01 record gains §54.0 rule 7's
  scope and three fields (PASS `CriterionMet`, MEASURED-MISS `CriterionNotMet`, UNMEASURED-KILLED an unmeasured
  disposition; conclusion `Inconclusive` by default; action with its policy [U]), §51.0's zero-eligible audit case [U,
  fires the fallback, recorded apart] and a record check on planted records; one acceptance item. .01-.03 unchanged:
  §34.3-§34.5 quotes, OPEN-DATA-750 and OPEN-OWN-06/-10 defaults, G-DATA-14/-91/-98/-99 arms and the §56.0 sets
  recheck against the plan; archcheck residual is the parent `bead` value only.
- BD-353 (11 children): .09 quotes the §50.2 G-RUNG-51 and G-RUNG-52 rows verbatim (criterion, method, refusal)
  and now names the `fchem-rung-meso/CONTRACT.md` conformance entries the parent's evidence item had only listed
  (G-RUNG-51 M2 arms with PD-151 and PD-418, G-RUNG-52 with PD-152, their test names, and the CG5-01 determinism line;
  §48.2, §45.5), with a `check-contracts` read-back test and the diffs as evidence; its Inputs name .03, .04 and .07;
  one acceptance item. Wording only: .10's body carries its acceptance's multi-species sol plus additive inventory and
  `crates_exercised`. .01-.08, .11 unchanged: GF-51, GF-52, PD-418's rates, the J bounds and the four refusal codes
  recheck against §16.4, §16.6 and §29.6; archcheck residual is the parent `bead` value only.
- BD-190 (9 children): .05's `CONTRACT.md` step now states the §48.2 conformance-list entry (G-VV-CG1-01 on the
  `migration-with-partition` rows with its PD-03-analogue planted defect and test names) and gains a `check-contracts`
  read-back test and the diff as evidence (one acceptance item). Wording only: .01's design states the conservative
  forms, units and inputs its acceptance item 1 holds (§16.4); .08's body names its arms' migrants and
  `crates_exercised`, as its acceptance does. .02-.04, .06, .07, .09 unchanged: CG0-02 (1e-11, PD-15 analogue),
  CG0-03, CG1-01/CG1-02 (0.2, PD-03 p = 1.015) and the §16 module (d) ceiling recheck against §48.3-§48.4 and §16.4;
  archcheck residual is the parent `bead` value only.
- BD-191 (11 children): wording only: .10's body names the four cards (PROT-AGE-06 with its matched dark control) and
  `crates_exercised`, as its acceptance does. .01-.09, .11 unchanged: the four cards' axes and observables, the six
  §30.5 keys' axes, G-PROT-03 (§23.3 criterion quoted whole, PD-442), G-PROT-02, G-DATA-13 with PD-549, the K-OBS
  boundary and the fingerprint-keyed store guard (integrity, not identity; no record called signed) recheck against
  §23.3, §29.6, §30.5, §50.1 and §50.2; the parent's evidence names no `CONTRACT.md` entry; archcheck residual is the
  parent `bead` value only.
- BD-167 (9 children): the parent's evidence "`CONTRACT.md` updated in `fchem-gym` and `fchem-protocol` (`G-DATA-10`,
  `G-DATA-11`)" had no owner but the close-out: .06 now adds the G-DATA-10 entry to `fchem-gym/CONTRACT.md` and .07
  the G-DATA-11 entry to `fchem-protocol/CONTRACT.md` (gate-to-crate mapping [U]), each with a `check-contracts`
  read-back and the diff in evidence (§48.2). `mass_tracking` is BD-152's kernel (§56.5, §23.2) and BD-152 is outside
  BD-167's ancestry: .02 (trace family), .04 (parity case), .06 (J-B leg) and .09 mark those cases "cited when BD-152
  closes", reported not run until then [U], plan edge proposed. .08's body names the `crates_exercised` its acceptance
  required (§37.1). One acceptance item each on .02, .04, .06-.09. .01, .03, .05 unchanged: OPEN-GYM-12, NL-09/-10,
  the §35.2 and §50.1 G-DATA-10/-11 quotes and the production-ingest refusal recheck; archcheck residual is the parent
  `bead` value only.
- BD-404 (12 children): §47.3 delta: BD-404.10's step 3 and BD-404.12's "Signed §54.9 record" note quote live §47.3
  with the restored "so such a record is a recorded attribution, never an authenticated signature, until
  OPEN-OWN-100's ruling names an external custodian" and its per-type signer and reviewer sentence (wording only,
  every test kept). .08 quotes §9.8's arm (a) verbatim and its `CONTRACT.md` step now names the §48.2 conformance
  entries in both G-DUR-60 crates (arm (a) with its three planted defects and test names), with a `check-contracts`
  read-back test and both diffs as evidence (one acceptance item). .01-.07, .09, .11 unchanged: the [U] inequality and
  its `CONTRACT.md` entry, INV-DUR-60, the §23.3 PROT-AGE-60 row, the §30.5 axes, the shelved switch and the e2e
  recheck against §9.3.1, §9.8, §23.3, §24.2, §30.5 and §56.7 item 5; archcheck residual is the parent `bead` value
  only.
- BD-173 (9 children): wording only: .02 quotes the §43.4 and §50.1 G-WK-02 rows verbatim (criterion, evidence, on
  failure) and states that its eight conditions are their union (§50.1 omits the worker-API and suite-pin terms, §43.4
  "committed"). .01, .03-.09 unchanged: the streak machine and its `Pending` [U] default, the KILL-WK-03 verbatim form
  with `FCHEM-WK-NOT-ADMITTED`, KILL-WK-02 at four (earliest month 15), the churn boundary 49/50, the eight planted
  arms and the quarterly records recheck against §43.4, §50.0, §50.1 and §51.1; the parent's evidence names no
  `CONTRACT.md` entry; archcheck residual is the parent `bead` value only.
- BD-189 (10 children): cc_v4 L2 delta: BD-189.01's design step 2 and its copy unit test said the frozen timestep and
  constraint set must equal BD-188.07's values; they now say what the rewritten item 1 says (covered by BD-188.07's
  passing drift control or a passing frozen-value rerun before timing), the test covering a covered tuple and an
  uncovered one, with one item superseding item 3's equality clause only. Wording only: BD-189.02's failure row reads
  as its rewritten item 2 (no passing control covers the exact frozen tuple); its steps and tests already matched.
  .03-.10 unchanged: the host disposition under OPEN-SUB-100/-170, the envelope and cap-before-window rule, PD-550's
  two arms, the C2 reuse rule, BET-18's 25 % line and the No-runner record recheck against §17.7, §46.1, §50.2 and the
  Done-when; the parent names no crate and no `CONTRACT.md` entry.
- BD-400 (13 children): §47.3 delta: BD-400.11 step 3 and BD-400.13's "Signed `§54.9` record" gloss now quote live
  §47.3 with the restored "so such a record is a recorded attribution, never an authenticated signature, until
  OPEN-OWN-100's ruling names an external custodian" (wording only, tests kept). Wrong cites: G-RUNG-61's row is in
  §50.2, not §50.1 (.02, .09); BD-152's and BD-303's rows are §56.5, not §56.4 (.02, .03, .12, and the container's
  Plan references). .12's Purpose said "§37.2 lists no J-A-02 directory": §37.2 names `data/journeys/j-a-02/` and the
  fixture is bead-owned because BD-169 lands downstream (§56.0 rule 3); its body now names the `crates_exercised` its
  acceptance required (§37.1); one superseding acceptance item; the tree comment's "(BD-170, BD-400" is proposed as
  BD-169. .01, .04-.08, .10 unchanged: GF-60, S05, S17 and S20 numbers, the §16.9 G-RUNG-61 and KILL-RUNG-61 rows,
  OPEN-RUNG-60 and the seeded property suite recheck against §16.8-§16.9; archcheck residual is the parent `bead`
  value only. cc_f5's uncommitted §16.8 edits touch this family (reported, not chased).
- BD-169 (11 children): BD-169.01's Purpose still said "§37.2 lists no J-A-02 directory yet, so its name is [U]"
  after round 4 fixed its Files line: it now names `data/journeys/j-a-02/`, and Files flags the §37.2 comment's
  BD-170 as a slip for this bead (proposed; wording only). .10's row 2 record follows §37.5 under the shelved form: it
  names the fallback and its receipt producer and "a fallback receipt never sets the replaced physical gate to PASS"
  (G-RUNG-61), with a record check on planted records and a failure row. .11's budget adds §56.0 rule 5 verbatim
  (`timeout` ≤ 3600 s), which the parent's "every-merge CI wall-time target" [U] never relaxes. One acceptance item
  each on .10 and .11. .02-.09 unchanged: §37.5 row 2 and its KILL-WK-03 cell, GF-60 in the journey, INV-RUNG-65 and
  -490, the shelved-input refusals, BD-103.04's qualification and the §56.0 sets recheck; deepscan's
  `FCHEM-WK-NOT-ADMITTED` hit is BD-177's refusal (.11's failure row says so); archcheck residual is the parent
  `bead` value only.
- BD-176 (10 children): .05 carries the rest of its §28.4 guards: INV-GYM-18 quoted, G-GYM-13's planted retry storm
  (charged in full) and envelope-exceeded count against the ledger, `FCHEM-GYM-EXCEEDS-MACHINE-LAW` test and failure
  row, a cumulative-charging property (one acceptance item); .02 and .07 quote KILL-VV-02's §51.1 action verbatim
  (rows, not the gate, turn `ungated`); .08 names §54.0 rule 7's three fields. .01, .03, .04, .06, .09, .10
  unchanged: the freeze-form selector, the foil and seal-chain arms (no "signed" record, no `CONTRACT.md` item), the
  flagship-stage arms, the battery run and the close-out recheck against §28.1-§28.4, §37.5, §51.1 and §54.0 rule 7.
- BD-170 (11 children): BD-170.01's Purpose kept round 3's "§37.2 lists no J-A-03 directory yet, so its name is
  [U]" after round 4 fixed Files and acceptance: it now names `data/journeys/j-a-03/` (wording only). .04's
  `n_eligible_foams` is a field the plan never names: marked [U], default the BD-166.04 manifest's achieved foam
  count (wording only). .10's row 1 record follows §37.5 in the unscored mode: it states the fallback ("ranking
  recorded as unscored") with its producer (.06) and BD-166's shortfall record, and "a fallback receipt never sets
  the replaced physical gate to PASS", with a record check on planted records and a failure row; one acceptance
  item. .02-.03 and .05-.09, .11 unchanged: G-RUNG-04 (§16.6, "HS brackets Maxwell-Eucken; G-VV-CG3-08"),
  KILL-RUNG-06's §51.1 row, §37.5 row 1 and the D-003 scoped and widest forms recheck; deepscan's "as above" hits
  are the `bead`/`stage` back-references in the §56.0 field lists; archcheck residual is the parent `bead` value.
- BD-184 (11 children): .02 splits its missing-axis test: a query omitting an axis refuses `FCHEM-ID-MISSING-AXIS`
  (§37.6 step 3; §39.10) and a card missing one is refused by `fchem-packs lint` (G-DATA-13's own text), with a
  failure row (one acceptance item); .07's Inputs name BD-183 (no-runner host-availability record, §56 BD-097 row)
  and BD-606 (§46.6), the records its `inputs` digest cites (wording). .01, .03-.06, .08-.11 unchanged: the six-field
  emitter, the data-only and emitter-first gate, the §37.6 step 4-8 stages, the same-contract missing-rung arm and the
  close-out recheck against §29.6 and §37.6; no "signed" record, no `CONTRACT.md` item.
- BD-171 (11 children): BD-171.01's Purpose kept "§37.2 lists no J-B-04 directory yet, so its name is [U]" after
  round 4 fixed Files and acceptance: it now names `data/journeys/j-b-04/` (wording only). .07's KILL-WEDGE-12
  record gets §54.0 rule 7's portfolio action "chosen by the registered decision policy": `Stop` from the row's
  fallback "Stop J-B-04 screen investment" (§40.5, §51.1), `Continue` on PASS [U], the policy named and an empty
  field refused; and §51.0's "recorded apart from missing evidence and from a measured miss": the zero-eligible
  audit, missing evidence and the miss each get a record ([U] `basis` field), with fixtures and a failure row. .08
  gains a `crates_exercised` unit test (§37.1 "Reachability"; §37.4's J-B-04 row names `fchem-arena`,
  `fchem-rung-network`; `fchem-rung-meso` when it fed the G′ covariate). .10 states row 3's KILL-WEDGE-12
  fallback per §37.5 and never records the TARGET met; the freeze form, in acceptance only, now sits in Design. One
  acceptance item each on .07, .08 and .10. .02-.06, .09, .11 unchanged: G-GYM-12, OPEN-OWN-10, §39.12 and RISK-10,
  OPEN-GYM-09 and the D-003 forms recheck. Their `L` line cites (OPEN-GYM-09 L12663, RISK-10 L12564, §37.4 L8359)
  have drifted (HEAD L12677, L12578, L8368) but the § anchors and row names stand, so they were left. Archcheck
  residual is the parent `bead` value.
- BD-177 (9 children): .03's KILL-WK-03 form record is BD-016's G-WK-00 failure or BD-082's G-WK-01 miss (§56.1:
  "recorded by BD-016 or BD-082"), not BD-082 alone; its Inputs now name BD-016, BD-183 and BD-606, whose records
  its `inputs` digest cites (one superseding acceptance item); .06 names §54.0 rule 7's three fields (wording). Same
  fix in BD-184.07 (one acceptance item; its earlier line said wording only). .01, .02, .04, .05, .07-.09
  unchanged: the ADR-106 comparator, G-GYM-14 with OPEN-GYM-02's MCP admin refusals, the BD-066 MR47 fallback, the
  §40.1 month-12 ceiling, the KILL-GYM-01 manifests against §51.1's trigger and the close-out recheck; no "signed"
  record, no `CONTRACT.md` item.
- BD-178 (10 children): unchanged: rechecked the 17-row registry, the per-owner arms, the scoped (`BD-178 → BD-153`)
  and widest (`BD-178 → BD-144, BD-145, BD-147, BD-148, BD-153`) releases and the KILL-WK-03 form (BD-148, BD-161)
  against §56.5, KILL-VV-03's trigger and action against §51.1 and BET-19, the CGR-80 counts, and the `policy` null
  and `inputs` manifest-digest lines; no "signed" record, no `CONTRACT.md` item; archcheck and lint2 clean.
- BD-301 (3 children): .01's PD-144 failure row now names its owner, BD-302's guard and planted query "only if
  OPEN-OWN-40 rules (a)" (BD-302's Done-when), with no test here (wording only). .02, .03 unchanged: Appendix F rows,
  source fidelity, the SPATIAL/RATE-FORM by-name checks, §53.0 rule 4 silence honesty, §56.0 rule 6 graph check and
  the §56.0 field sets recheck against live §20A.3, §53.0, §56.0 and App. F; nothing calls a record "signed".
- BD-179 (8 children): unchanged: rechecked the manifest-generated MCP tool docs with OPEN-GYM-02's exclusion, the
  ADR-106 transcript match, the catalogue generator over both §29.6 tables and the alias table (`FCHEM-RUNG-PROCESS-*`
  is the three registered codes; no child states a code count), the two planted-emitter checks against §29.6's
  catalogue-check text, the journey READMEs and the `docs/delivery/` audit against §0.2 item 7; no "signed" record,
  no `CONTRACT.md` item. cc_f5's uncommitted §29.6 edit (register 164 -> 168, 244 -> 248 canonical codes) changes no
  text BD-179 carries.
- BD-306 (10 children): wording only. .03's and .07's e2e full field lists now put the decision-function digest
  in `inputs`, as their first bullets and .03's superseding item 5 say; .06's background loses a duplicated arm (r)
  fragment and says .05 seals the plan and .06 the arm (r) design (§20A.6 joint seal). .01, .02, .04, .05, .08-.10
  unchanged: the §20A.6 numbers (cluster floor 5/6/7, 146/200, 18, 5, 0.062, 1.3e-35, 0.8⁴⁰), OPEN-DATA-40,
  OPEN-OWN-06 and OPEN-CLM-02 defaults (§53.1, §53.2), the cited ancestors (BD-091, BD-117, BD-156, BD-300, BD-450,
  BD-451, BD-505, BD-561 all in BD-306's ancestry; BD-157, BD-500, BD-301 named as unrelated) and the RATE-FORM row
  (tested in BD-302.04) recheck; no "signed" record, no `CONTRACT.md` item.
- BD-304 (6 children): .01 and .04 had acceptance item 3 requiring the `fchem-process/CONTRACT.md` determinism rows
  (CG5-01) and the parent's evidence names them, but .01 carried them only under Files and .04 nowhere: each now has a
  step quoting CG5-01's per-operation §45.5 property product and the row diff in its evidence (no new acceptance
  item; item 3 already requires it). .02, .03, .05, .06 unchanged: GF-76 numbers, the 0.448 planted provider, GF-77
  (c), §39.4 row 1b's claim class and three refusals, and the single-store arm recheck against §20A.2, §20A.7 and
  §50.2; no child calls a record signed; the parent's evidence names no conformance entry.
- BD-302 (12 children): .08 and .10 now own the §48.2 conformance entries in `crates/fchem-process/CONTRACT.md` for
  the parent's two first owned gates (.01 lists them with planted defects, §56.0 rule 2(e), but no child added the
  arms' tests): G-RUNG-41's element, energy and open-system arms with PD-141, PD-424, PD-425 and the GF-77 mutants
  (the CO₂ arm, PD-140, left to BD-303), and G-RUNG-491's M2 arms with the planted thermal-Bi-only provider; each
  with BD-302.01 as input, a `check-contracts` read-back test, the diff as evidence and one acceptance item; entry
  form [U]. .01-.07, .09, .11, .12 unchanged: RATE-FORM is tested by name in .04, the §20A.2/§20A.6 values (GF-40,
  GF-41, GF-43, GF-76, GF-77), the §50.2 G-RUNG-41 and G-RUNG-491 rows and the cited ancestors (BD-004, -005, -018,
  -020, -026, -048, -116, -144, -166, -350, -450, -604) recheck; .11's item 2 keeps the parent `bead` value,
  superseded by its item 6 (left, as round 4 did); no "signed" record.
- BD-305 (8 children): unchanged: the §56.5 row's seven clauses, §31.6's recipe and route, the three journey refusal
  cases, `FCHEM-PROT-EXTRACT-UNDEFINED` [103], the INV-RUNG-490 / G-GYM-06 seal arms, G-SUB-06 and KILL-WEDGE-10
  quoted from §50.1 and §51.1, and every e2e field set recheck against §20A.1, §20A.4, §27.3, §37.2 and §56.0; no
  child calls a record signed and the parent's evidence names no `CONTRACT.md` entry. cc_f5's uncommitted §16.8 edit
  (the orthogonal model must separate GF-75's world (i) from (ii) and (iii), `capsule_state` recorded) refines
  BD-400's admission of the model .05 pairs with `as_made_intact_fraction`; .05 already requires an admitted model.
- BD-302 (addendum, same round): .08's G-RUNG-41 entry also names the GF-40 (.05), GF-41 (.07) and GF-43 tests,
  since the §50.2 G-RUNG-41 row requires "GF-40…44 pass", and leaves the CO₂ arm (PD-140), GF-42 and GF-44 to BD-303;
  .05 named as input; one superseding acceptance item (scope of the item added earlier this round).
- BD-303 (9 children): G-RUNG-41's `fchem-process/CONTRACT.md` conformance entry (written by BD-302.08) gains its
  BD-303 lines from the children that run them (§48.2; §50.2 G-RUNG-41 row "GF-40…44 pass"; phase "M2 (BD-302,
  BD-303)"): .02 GF-42 with PD-142, .03 the CO₂ arm with PD-140, .04 GF-44's three property tests; each names
  BD-302.08 as an ancestor input and adds a `check-contracts` read-back test, the diff as evidence and one acceptance
  item; entry form [U]. .01, .05-.09 unchanged: the CO₂ stoichiometry (§20A.2 gas row), GF-42's 62-76 kg/m³
  arithmetic, INV-RUNG-490 with `IdentifiedSet` (§16.8 row), `FCHEM-PROT-CAPSULE-INTEGRITY` (§29.6), the
  shelved-input form (§56.7 item 5), J-A-03 / `J0-rise` (§37.2 tree) and the CG5-01 determinism rows recheck. cc_f5's
  uncommitted §16.8 GF-75 edit (world (i) separated from (ii) and (iii), `capsule_state` recorded) refines what
  "admitted orthogonal observation" means for BD-400; .06 quotes no GF-75 text, so nothing changes here. No "signed"
  record.
- BD-307 (10 children): .07 gains two before-scoring unit tests with failure rows: SRP predictions whose fit consumed
  a held-out cluster refuse `FCHEM-DATA-CIRCULAR-TARGET` (`TrainTestLeakage`, §29.6; §20A.6 seals "G-RUNG-40's
  analysis, SRP fit and predictions", "each fitted or chosen on discovery clusters disjoint from the holdout"; only
  the baseline's fit was tested), missing fit provenance not scored [U]; an observable left with fewer than §50.2's "≥
  5 independent route clusters" after eligibility is recorded unmeasured (§20A.6), so KILL-RUNG-40 `UNMEASURED-KILLED`
  (disposition [U], default `Underpowered`); one acceptance item. deepscan's `policy=§56` hits on .04 and .07 are the
  sentence stating the rule: both log `policy` null. .01-.06, .08-.10 unchanged: the §20A.6 joint-seal fixture arms,
  `ClusterAccessLog` fail-closed eligibility, KILL-RUNG-40's three fields and the passports recheck against §20A.6,
  §50.2 and §51; no child calls a record signed; the parent's evidence names no `CONTRACT.md` entry. cc_f5's
  uncommitted §54.0/OPEN-OWN-08 row (KILL-RUNG-40's transfer arm recorded `UNMEASURED-KILLED` at the M4 exit if its
  forward row does not open) touches only the transfer arm .10 lists out of scope.
- BD-308 (9 children): unchanged: the §31.1 records and §30.2 identity, §12.2's `TensorSpec` block and Tensor
  admission with its five refusal rows, PD-231's diag(1, 1, 4) W·m⁻¹·K⁻¹ fixture (4 vs 2.5, units as §31.3 gives
  them), GF-45's closed form with its [U] fixture, the §26.3 interface-resistance arm, one layer ≡ `None` and the
  J-A-01 e2e field set recheck against §12.2, §26.3, §26.5, §31.1, §31.3 and §56.5; no child calls a record signed,
  the parent's evidence names no `CONTRACT.md` entry, and cc_f5's uncommitted edits touch none of these sections.
- BD-311 (11 children): the family's type, variant, key and field names (`ReceiptClass` and its nine variants, the
  three scorecard keys, `never_evidence_for`, `evidence_basis`, the per-task field names and `GapLadder`,
  `ProductExit` / `ToolingExitWithValueDeficit` and the exit-record fields) appear nowhere in the plan, which names
  the §54.15 sources, the §54.0 rule 6 metrics and the exit rule only: .01, .02, .03 and .07, which define them, now
  mark them [U] with a one-schema fail-closed default (a field outside the schema fails validation), and .04, .06,
  .08, .09 and .10 mark the names they reuse (wording only, no acceptance item). GOAL-49 is §4.1 (App. K), not §1.2:
  .01 and .11 Plan references and the container's (`cont.py`) now cite §4.1. .05 unchanged; the PD-149, PD-265 and
  G-PORT-100 arms, KILL-PORT-100's quoted consequence and BD-180's 26 blockers recheck against §50.4, §51.1 and §56.5;
  no child calls a record signed and the parent's evidence names no `CONTRACT.md` entry.
- BD-400 (addendum, cc_p8 after cc_f5's PASS): BD-400.03 carries the amended §16.8 GF-75 admission rule (cod_v2 H6,
  D1P-059): an orthogonal observation model narrows integrity only once admitted on the planted GF-75 fixture by
  separating world (i) from both (ii) and (iii) with `weighting`, `method`, `capsule_state` and `sampled_volume`
  recorded; a retained-core-only reading fails; the fixture qualifies only the separating behaviour. Step 3, three
  unit tests, Done when and one acceptance item. BD-400.09 unchanged: §16.9's G-RUNG-61 arm text is unamended.
- BD-004 (8 children): D1 Phase C fix checked (cod_v2 M1, cc_f5 §41.5 hash input encoding; L3 needs no bead
  edit). The fix landed in .02 and .04 as a paraphrase without the record format; both now quote §41.5's encoding
  (one-byte tags 0x00/0x01/0x02, and 0x10/0x11 in .04, u64 little-endian lengths, byte-wise UTF-8 order, the full
  canonical-TOML rule), and their Done when and evidence name the encoding fixtures (fixer's acceptance items cover
  them). .04 gains a canonical-TOML property test (dotted spelling, key order and comments leave the digest unchanged,
  array order changes it; one acceptance item). Old-rule lines the fixer missed: .03's sibling hash said "same [U]
  default" and .05 step 5 restated the hash without the encoding; both now name it (wording). .07 quotes the archived
  parent's compile-half sentence instead of "as the parent's body states" (wording). .01, .06, .08 unchanged: bundle,
  source record and close-out recheck against §41.5-§41.7; lint residue is the known split code spans in .01 and .05.
- BD-020 (18 children): D1 Phase C fix checked (cod_v2 M1): cc_f5 edited no BD-020 child, though §41.5 now says
  "every recomputing check (BD-020, BD-605) use this one encoding". .04 still called the clone-hash field and
  definition "[U] (D2P-01)"; it now quotes §41.5's `deps_clone_blake3` line and hash input encoding and gains the
  a/bc versus ab/c unit test with the one-digest cross-check against BD-004's lock value (one acceptance item). .03
  names the encoding and now tests what §41.5's "`.deps/` clones sit at the lock revs with matching hashes" asks of
  `.deps/asupersync` (FD-16's hash; unit test, Done-when clause, one acceptance item). .01's row model lists
  `deps_clone_blake3`, which the §41.5 FD-01 example row it parses carries. .02, .05-.18 unchanged: D1P-016/-018 and
  the Holds (Q#5 std-only BLAKE3, Q#6 bump base, Q#7 MCP workspace) recheck; .03's long line is its br title.
- BD-035 (3 children): D1 Phase C fix checked (cod_v2 M5): .03's summary events carry `bead` = `BD-035.03` with the
  literal-ref check, and D1P-012's conditional check-substrate clause survives; the event now states its field values
  (`crate` fchem-molgraph, `outcome` PASS/FAIL, `refusal`, `colour` and `policy` null, `grants` []) and its Done when
  names the literal-ref check (wording; item 6 covers it). .01 and .02 logged their checks without any §56.0 event;
  each now writes one per check with its own ref, `journey` null (§56.0 "non-journey plan ... checks"), stage
  spellings [U]; one acceptance item each. Row criteria (a)-(e), the IO codes and the eight-gate table unchanged.
- BD-036 (17 children): D1 Phase C names BD-036 only in Holds (cc_d1 Q-2 to Q-5) and in passing in M5 (BD-036.17
  already logs its own ref), so nothing to check. The §56.0 log lines of .01-.15 and .17 carried `policy` [U] and
  .16's "value for a claim-free event [U]": all now `policy` null (no admission policy applies; identity carries no
  colour or grant, §13.5; §56.0, §7.2 A10), wording only. .15's sanity check gains its failing-run print (one
  acceptance item). .16's E2E section restates step 4's full field set. The plan edits since R4 (§29.6 IO row adds
  §51.1 and -FORMAT-SUBSET-UNSUPPORTED) touch no code this family emits. Everything else is unchanged: §13.3, §13.5,
  the §46.4 row, §48.6 CG3-01/02/11 and §48.9 CGX-04 re-read against the children (they match); archcheck and lint2
  are clean.
- BD-039 (6 children): D1 Phase C checked: cod_v2/v2b name BD-039 only in passing (M5 is BD-035's) and in Holds
  (Q#2, Q#7-Q#10, D1P-011), all of which recheck. The lead's §29.6 sweep hit on .01 is benign: its "no code is
  minted" default is for a source-file pin mismatch, none of the nine D1-minted conditions. All six children logged
  `policy` [U]; it is now null (no admission policy applies), as §56.0 reserves the field for the admission policy
  fingerprint and the BD-036 pilot writes it (wording, no acceptance item names the field). Pins, md5 and size, the
  three-arm table, `cache/raw/<source>/`, the TARGET-miss default and the e2e sets otherwise unchanged.
- BD-130 (14 children): D1 Phase C fixes checked. M4 (D1P-027) landed in BD-142.06, and no BD-130 child still names
  BD-130 as KILL-WEDGE-11's recorder: .13 already cites BD-135 (R4). #1 landed in BD-130.07 (exact code asserted in
  every form, planted other refusal); this round adds the matching failure row and names the exact-code check in its
  Done when (item 4 already covers it). The old .02 step 3 sent stages 6-8, recharge included, stage 5's
  FCHEM-WK-NOT-ADMITTED, against .07's exact code. .02 now exempts the `recharge` stage (cc_d2 Q-08; §38.8 log
  excerpt). #12 changed §40.1's month 0-1 row to name BD-130's typed refusal (§37.3 Absent vs Refused). .02 gains that
  ceiling (step 6), a recharge-exception check and an Absent-is-not-Refused check with failure rows, Done when and one
  acceptance item. .12's §40.1 ceiling check covers the pre-G-WK-01 form under the months 0-3 rows (planted
  pre-G-WK-01 worker claim; one superseding item). Wording only: .05 and .06's SCENARIO-AS-ENVELOPE rows name their
  crate-level test (PD-154 in BD-088, cited by .14), and .14's stage list gains .01's `load`. .01, .03, .04 and
  .08-.11 are unchanged: R3/R4's contact-transient, pass-through, D1P-019 and Q-08 to Q-12 defaults stand; archcheck
  and lint2 are clean.
- BD-164 (7 children): D1 Phase C checked: cod_v2b's one block (cc_e3 Q#8, GGym10 reused) holds. D1-minted §29.6
  code: .04's deterministic-receipt guard refused with no code; it now refuses `FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL`
  (§29.6 GYM row, owner BD-104), quoting §27.2's sentence and the code's repair, in its step, unit test, log
  `refusal` value and failure row, and names BD-104.04 as the code's producer (new edge BD-164.04 -> BD-104.04, in
  the parent's dependency; container cell updated); .05's deterministic-grid promotion mutant expects the code (one
  superseding or new acceptance item each). .04's L9 "no code minted" default stays (not a D1-minted condition).
  .01-.03, .06, .07 unchanged: round 3's ED-22 numbers, the cluster rule and the full §56.0 sets recheck; archcheck
  residual is the parent `bead` value only.
- BD-152 (11 children): unchanged. D1 Phase C fix checked: cc_f5's M2 names BD-152 only in FW-38's Opens-on cell
  ("The `diffusion_cell` kernel row (§56.6 row 3, after BD-152; beads D1)"), which no BD-152 child carries; .01's
  M3 `diffusion_cell`/PROT-PERM-01 line matches §56.6 row 3 (opens on BD-152). D1P-005 (`FCHEM-PROT-NOT-EQUILIBRATED`
  in .03 and .07) and D1P-031 (.10's `data/journeys/j-a-02/` and `j-b-05/` per §37.2) recheck. No child states a
  no-code default for a D1-minted condition (.07's δ-partition card refusal is §23.3's, not -PARTITION-UNMEASURED's
  thermo-bridge request). The "as above" hits point inside each child; archcheck residual is the parent `bead` value.
- BD-180 (11 children): D1 Phase C names BD-180 only in Holds and M8 (FW-20's fix, not a BD-180 child), so nothing to
  check. R5 deltas: .05's in-place rewrite of item 2 (cc_v4 L2: honest RCB nominal-0.05 control, both RMSEs, both
  deviations, full enrollment, PD-484 refusals; item 5 dropped) is already said by .05's step 2, tests and Done when
  (no edit). No child carries §47.3 or calls a suite record "signed". .09's steps were thinner than its items. They
  now carry items 1-2's topological order and §56.6 opening conditions: BET-09/BD-174, the KILL-RUNG-04 gate,
  `fchem-gym`'s downward edge accepted by `check-schedule` (§44.3), BD-606 no-runner wiring and ADR-063 shelved forms
  (wording). A new step 3 maps each forward child of a minted row to its new BD bead (DECOMPOSE_BRIEF, BD ids), with a
  test, failure row, Done when, evidence and one acceptance item; the plan text goes to qp_I as a P. .01-.08, .10 and
  .11 are unchanged: round 3's G-WEDGE-02, §54.0 rule 6, §54.4 and §56.6 checks and the fifteen-field log lines stand;
  archcheck and lint2 are clean.
- BD-500 (8 children): D1 Phase C checked: cod_v2b's one block (cc_e3 Q#5, one set of selection types, endpoint
  checks through admission enforcement) holds; no D1-minted §29.6 code applies. The parent's evidence item
  "`CONTRACT.md` conformance lists updated in `fchem-claim` and `fchem-vv` (`CG5-01`)" lacked owners for .02's
  operations and for the gate: .02 now adds the CG5-01 Determinism-class rows for serialization, the fingerprint hash
  and the guard to `fchem-claim/CONTRACT.md` (the parent's budget line, quoted), and .06 lists G-CLM-80 with PD-182
  and its test names in both owning crates' conformance lists (§48.2; §50.2 owners), each with a `check-contracts`
  read-back test (one acceptance item each; .06 gains `crate:fchem-claim`). .06 also declares G-CLM-80's `GateKind`
  (INV-VV-80, §48.2; [U] `DeterministicInvariant` from §10.5's "No count: a type check plus the planted pair"; BD-505
  input). .02's step 1 states §10.5's four variants and marks the `PerClaim` field [U] (§10.5 writes `use`, a Rust
  keyword; default `use_contract`, as item 1 has it; P in qp_K). .08's step 2 maps clauses to siblings (wording).
  .01, .03-.05, .07 unchanged: §10.5's worked numbers, §49.3 rules 11 and 14 (verbatim) and the §56.0 sets recheck;
  archcheck residual is the parent `bead` value only.
- BD-153 (12 children): D1 Phase C named it with a Holds line only (cc_e3 Q#1, BD-153.06's Robertson control and
  integer-count CG0-02), nothing to check. .04 quotes §15.3's plateau-premise rule verbatim (was paraphrased) and
  gains its arms (no method-keyed measured Tg band, short margin, missing margin [U: declared input, refuse without
  it], deciding Tg measurement named), a C4-citation unit test (its Done when claimed the refusal fires;
  FCHEM-GYM-C4-CITED was untested) and a check-contracts read-back of its Determinism rows; .05-.10 each list their
  gate in `fchem-rung-network/CONTRACT.md` `## Conformance tests` with a check-contracts read-back and the diff in
  evidence (§48.2 "Gates live in the crate under test"); .10 gains CG5-05's "C2 replay bitwise at a fixed worker
  count" arm (§48.8, untested); one acceptance item each (.04-.10); .11 wording (§15.3 condition). .01-.03, .12
  unchanged: round 4's refusal case, close-out field set and round 3's stochastic sizing stand.
- BD-154 (9 children): D1 Phase C named it with a Holds line only (cc_d2 Q#12, NULL-2 added here for §38.8 stage 9),
  nothing to check. .02's failure row `FCHEM-GYM-NULL-MISSING` had no test: it gains one, and §25.5's "Every scored
  claim reports its strongest null arm beside it. A claim that does not beat it is printed as not beating it" is
  stated and tested for NULL-2; .07 lists G-GYM-12 in `fchem-arena/CONTRACT.md` `## Conformance tests` with a
  check-contracts read-back and the diff in evidence (§48.2); one acceptance item each. .01, .03-.06, .08, .09
  unchanged: round 4's unsealed-score refusal and round 3's NULL-R partition, sealed plan and cost forms stand; the
  unsourced-rule refusal (OPEN-GYM-11) has no §29.6 code (question filed).
- BD-501 (10 children): D1 Phase C named it with a Holds line only (cc_e3 Q#4, .07 extends the CLI-owned `lab.sheet`),
  nothing to check. cc_v4's in-place rewrite of BD-501.10 item 1 checked: steps and Purpose already carried the four
  hand-off cases; its Done when now states them with "never waited for" and "closure on BD-501's own evidence"
  (wording). .05 (arms (a), (d)), .06 ((b), (c)) and .08 ((e)) list their G-GYM-80 arms in `fchem-gym/CONTRACT.md`
  `## Conformance tests` with a check-contracts read-back and the diff in evidence (§48.2); one acceptance item each.
  .01-.04, .07, .09 unchanged: §25.7's computed fixtures, §35.1's sheet rule and round 4's refusal assertions stand.
- BD-159 (11 children): D1 Phase C fix checked (cod_v2b Medium cc_e3 Q#6; cod_f2 #32 and its catalogue section):
  the §29.6 CLM row and App. K now register `FCHEM-CLM-ANOMALY-OPEN` (refusal no. 953) and cod_f2's .03 edit landed
  (step 3, unit test, failure row, item 2 rewritten in place). .03 now quotes the §29.6 row, uses its repair wording
  ("require its human resolution", for cod_f2's "as the first repair"), logs the refused promotion's `refusal`,
  family and AN id and the lifted freeze in its e2e, names the code in Done when and cites §29.6 (item 2 already
  covers it, no new item). .11 still stated the old rule ("a promotion in the frozen family is refused"): its Inputs,
  step 4, unit test, a new failure row, e2e `refusal` value and Done when now name the code (one superseding item on
  item 2's "the freeze"). The parent's evidence "`CONTRACT.md` updated in `fchem-vv`" had no gate entry: .08 lists
  G-CLM-07 with PD-185b, PD-431, PD-433, PD-481, PD-497 and its arm tests (§48.2) and declares its `GateKind`
  (INV-VV-80; [U] `StochasticOperatingCharacteristic`, §48.2 "the envelope is the gate"), with a `check-contracts`
  read-back test; .02 adds the analytic-stream Determinism-class row (budget line; one item each); .06's step 5 and
  .11's read-back state rows their items already name. .01, .04, .05, .07, .09, .10 unchanged: the ED-03 and ED-11
  numbers, the OC sizing and the §56.0 sets recheck; archcheck residual is the parent `bead` value only.
- BD-156 (8 children): D1 Phase C named it with a Holds line only (cc_e3 Q#4, .02-.04 place the predict handlers
  behind the §29.2 verb registry): .02 said so, .03 and .04 now do too (Files, wording). .06 lists G-GYM-06 in
  `fchem-gym/CONTRACT.md` `## Conformance tests` with a check-contracts read-back and the diff in evidence (§48.2);
  one acceptance item. No child calls a suite record "signed" (§47.3 delta n/a: seals are hash-chained). .01, .02,
  .05, .07, .08 unchanged: round 4's [850] assertion, round 3's truncation, BlindedArchive and RISK-15 tests stand;
  .04's `FCHEM-CLM-SEAL-AFTER-ACQUISITION` row stays BD-157's.
- BD-459 (8 children): D1 Phase C named it with a Holds line only (cc_e3 Q#3, .01 resolves both Scope names to the
  Design fields), nothing to check. .03's production deny-all refused untyped: it now names BD-050.01's verifier
  codes, `FCHEM-CLM-VERIFIER-DENY` (§7.6) and `FCHEM-CLM-POLICY-MISMATCH` for a request carrying the test-only
  fingerprint (§7.2 A10), with a unit test and a failure row; .06's conformance-list step (the parent's evidence item,
  moved there in round 3) now names planted defects and test names, gains a check-contracts read-back and the diffs in
  evidence (§48.2), and its deny-all arm asserts the two codes; one acceptance item each. .01, .02, .04, .05, .07, .08
  unchanged: round 4's named refusals, field sets and round 3's GR-0 tests stand.
- BD-160 (9 children): D1 Phase C checked: cod_v2's one block (cc_e3 Q#7, the `fchem-vv` label and `GateId` work)
  holds. D1-minted §29.6 code: .04's deterministic-grid guard "refuses statistical promotion" with no code; it now
  refuses `FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL` (§29.6 GYM row, owner BD-104), quoting §27.2's sentence and the
  row's repair, in step 1, unit test, e2e `refusal` value, failure row and Done when, with BD-104.04 as the code's
  producer (new edge BD-160.04 -> BD-104.04, in the ancestry; container cell updated). .01's step 2 now states the
  four scope boundaries its item 2 lists, (a) naming the code. .07's structural arms lacked the deterministic-grid
  guard the parent's evidence lists ("draw commitments, atomic `α_i` debits, family retirement, receipt-only boundary,
  deterministic-grid guard, the custody label"); they are now listed with their planted violations, the gate declares
  its `GateKind` (INV-VV-80; [U] `StochasticOperatingCharacteristic`, §27.2's binomial count) and
  `fchem-gym/CONTRACT.md` lists G-GYM-07 (§48.2), with `check-contracts` read-back tests (one acceptance item each for
  .01, .04, .07). .02, .03, .05, .06, .08, .09 unchanged: the [840]-[845] codes, PO-GYM-02 sum, the 2,000 × 500
  numbers and §56.0 sets recheck; archcheck residual is the parent `bead` value only.
- BD-503 (8 children): D1 Phase C checked: cod_v2b's one block (cc_e3 Q#8, GGym81 registered once with both crate
  labels) holds. .02's "no new code is minted" default for an infeasible action stays: no D1-minted §29.6 code covers
  it. The parent's evidence "`CONTRACT.md` conformance list updated in `fchem-gym` (`G-GYM-81`, `INV-GYM-81`,
  `CG5-01`)" had owners only for CG5-01 (.01): .06 now lists G-GYM-81 (four planted policies, test names) and
  INV-GYM-81 (.02's validator test) in `fchem-gym/CONTRACT.md` (§48.2), with a `check-contracts` read-back test, and
  declares G-GYM-81's `GateKind` (INV-VV-80; [U] `DeterministicInvariant`, §50.2 "Frozen planted worlds"); one item.
  .07's item 1 still called the J-B-04 directory [U]; one superseding item cites §37.2's `data/journeys/j-b-04/`
  (D1P-031), as the body already does. Wording: .01's e2e typo, .08's clause-to-sibling map. .03-.05 unchanged: the
  45.00/22.00 world, 14/24 batching, the stopping rules and §56.0 sets recheck; archcheck residual is the parent
  `bead` value only.
- BD-168 (12 children): D1 Phase C checked: cod_v2b's one block (cc_e3 Q#9, .10 measures latency, bytes and copy
  charge under the local JSON default, transport change left to OPEN-GYM-07's ruling) holds; no D1-minted §29.6 code
  applies. G-GYM-14 goes live in .09 (§50.2, M2): it now declares its `GateKind` (INV-VV-80; [U]
  `DeterministicInvariant`, byte-identical pass rule) and fills its `adapters/mcp/CONTRACT.md` conformance entry with
  both planted arms and their tests (§48.2), with `check-contracts` and `GateKind` read-back tests (one item).
  Wording: .01's step 3 states the `CONTRACT.md` contents its item 3 names; .03 and .10 drop stale plan line cites
  (§53.1 L12661, App. K L16328; OPEN-GYM-07 has moved). .02, .04-.08, .11, .12 unchanged: the runtime-id and
  toolchain rule, the §29.1 never-exposed list, the two admin refusals, G-SUB-106's socket arm and the §56.0 sets
  recheck; archcheck residual is the parent `bead` value only.
- BD-352 (8 children): .06 puts G-RUNG-50 on the `fchem-rung-meso/CONTRACT.md` conformance list with PD-150, PD-410
  and their test names beside INV-RUNG-51 and CG5-01 (parent evidence item; §48.2), with a `check-contracts` read-back
  test, and quotes the §50.2 row's on-fail cell ("Swelling and crosslinked uptake stay Rank from δ mismatch") with a
  two-way test; one acceptance item. Wording only: .07's body names `colour` ≤ `SeedPrior` and `crates_exercised` as
  its item 2 says; .08 names OPEN-RUNG-07's refusal `FCHEM-PROT-PARTITION-UNMEASURED` (§29.6; raised by BD-144, not
  here). D1 Phase C fix checked: cc_f5 M2 changed only FW-16's cells, which match .06's PD-622 note. .01-.05
  unchanged: GF-50 roots, Π values, the §16.7 sampler and INV-RUNG-51 recheck against live §16.7 and §50.2; archcheck
  residual is the parent `bead` value only.
- BD-174 (11 children): unchanged: D1 Phase C checked: cod_v2b's one block (cc_e3 Q#10, .03/.04/.08 exercise the three
  unnamed plants and PD-550 stays on eligibility) holds, and cc_f5 M2 names BD-174 only in FW-01's Opens on ("BD-174
  sets its scope", kept verbatim; no child carries the FW-01 cell). No plan edit since R5 start touches §2 BET-18,
  §17.7, §50.2 G-RUNG-15, §51.1 KILL-RUNG-02 or the §54.9 SR3 K2 row, and the quotes in .01, .02, .06 and .07 recheck
  live; no D1-minted §29.6 code applies; no `CONTRACT.md` entry is due (the parent's evidence names none: the
  decision-record generator is an off-graph tool, not a crate). §56.0 field sets, the planted-fixture prints and the
  three-field KILL-RUNG-02 status stand; archcheck, lint2 and deepscan clean.
- BD-354 (9 children): D1 Phase C fix checked: cod_f2 #41 landed in FW-45.06 as its Fix says (FW-18.04/.05 measured
  G-DUR-50 (a)/(b) receipts checked first; BD-354's synthetic proof kept for entry only); no BD-354 child stated the
  old rule. .07 now scopes its G-DUR-50 record to §50.2's "M2 schema (BD-354); measured-card arms M3", so it serves
  G-GYM-530's synthetic entry (§24.3) and never stands in for the measured receipts; it puts G-DUR-50 on the
  `fchem-durability/CONTRACT.md` conformance list with every planted defect and test name beside INV-DUR-50 and CG5-01
  (parent evidence item; §48.2), with a `check-contracts` read-back test, quotes the §50.2 on-fail cell and gains a
  unit test for arm (d)'s unbooked-loss refusal; one acceptance item. Wording only: .06's arm (b) planted defect is
  named as PD-625's mutation (§50.2; App. K registers PD-625 to FW-18); .08's body states the sequence, payload and
  `crates_exercised` that its items 1-2 name. .01-.05, .09 unchanged: the hydrolysis numbers, INV-DUR-50, the eight
  kinds and the OPEN-DUR defaults recheck against §9.8, §39.2 and §53.1; archcheck residual is the parent `bead` value
  only.
- BD-403 (12 children): .08 puts G-DUR-61's M2 arms on the `fchem-durability/CONTRACT.md` conformance list with their
  planted defects and test names beside INV-DUR-61 and the CG5-01 rows (parent evidence item; §48.2), with a
  `check-contracts` read-back test, quotes the §50.2 on-fail cell and names arm (c)'s PD-629 as M3 (§9.8; FW-35.03);
  one acceptance item. Wording only (§47.3 delta): .10's step 3 now scopes the sentence to records FrankenChemistry
  produces and reads "so such a record is a recorded attribution, never an authenticated signature, until
  OPEN-OWN-100's ruling names an external custodian"; .12's "Signed `§54.9` record" gloss gains that clause; every
  test kept, no other child calls a suite record signed. D1 Phase C: cod_v2b holds only (cc_f2 Q#23); cc_f5's sweep
  left .09's fail-closed unreadable-record default as is, which rechecks. .01-.07, .09, .11 unchanged: §39.2 fields,
  the card box, the footprint and counterface [U] defaults, PROT-SURF-60's §23.3 content and the §30.5 keys recheck
  against the live plan; archcheck residual is the parent `bead` value only.
- BD-187 (8 children): D1 Phase C checked: cod_v2's three blocks hold (cc_e3 Q#12 and D1P-032: NS-08 in both §5 places
  and .06 name `FCHEM-DUR-CHEMICAL-SET` on the intended forms; D1P-030: .04 registers it in `fchem-claim` under §56.0
  rule 3), and cc_f5 M2 names BD-187 only in FW-04's Work cell (kept verbatim; no child quotes §56.6 row 4). The
  lead's sweep hit on .01 is benign: its pooling row is method-key pooling (INV-ID-04), not the D1-minted
  `FCHEM-DATA-POOLING-UNREGISTERED` (cross-source pooling, BD-559). But .01's two failure rows named no canonical
  code: they now name `FCHEM-DATA-AXES-MISSING` for a missing axis (`fchem-packs lint`, G-DATA-13; §29.6 DATA row) and
  `FCHEM-ID-POOLED-METHOD` for key pooling (INV-ID-04, DR-X1-11; §36's compression-set row, alias
  `FCHEM-PROT-METHOD-POOL`), with a unit test asserting each by name; one acceptance item. No `CONTRACT.md` entry is
  due (journey data only; the gates it relies on are BD-351's and BD-082's, and the parent's evidence names none).
  .02-.08 unchanged: no plan edit since R5 start touches §23, §38 or §43.4, and the guards, MVC-1 scoring, branch
  forms, C144 arithmetic and §56.0 sets recheck; archcheck and lint2 clean.
- BD-172 (13 children): wording only. BD-172.06 (cc_v4 L2 rewrite) carries the rewritten item 1 in its body: the
  purpose, the unit test (outputs present and matching BD-506's own run in the ordinary journey and each of the three
  shelved-input forms, a form that skips the step failing) and the log record per form; its Inputs name BD-172.01's
  modes, reached through .03; item 1 not touched again. .10's `crates_exercised` example names `fchem-thermo-bridge`
  through BD-352.07's rerun, as that child logs it (G-SUB-06). D1 Phase C: cod_v2b holds only (cc_e2 Q#102). .01-.05,
  .07-.09, .11-.13 unchanged: the §37.2 directory, the G-ID-01 orders, the M2 no-binding rule for PROT-AGE-06/-07, the
  kept shelved refusals by name, the MR47 classes and §39.8 golden refusal, the §9.7 conformance elements and the
  D-003 forms recheck against the live plan; the plan diff touches none of it; archcheck residual is the parent `bead`
  value only.
- BD-188 (10 children): wording only. BD-188.07 (cc_v4 L2 rewrite) carries the rewritten item 2 in its body: the child
  closes on its local evidence and needs nothing from BD-189, which qualifies the frozen values with a prior pass
  covering them or a passing frozen-value rerun before timing (purpose and Done when), and the NVE drift control at
  the declared timestep and constraint set is listed under Unit; item 2 not touched again, every test kept. D1 Phase
  C: cod_v2's two D1P-026 Holds lines need nothing (round 4 put the UA-chain split and regression test in .01).
  .01-.06, .08-.10 unchanged: the §17.1 1-4 source-string rule, the declared electrostatics choice, the §17.2
  force-field postures with OPEN-OWN-13 (a), the C1/C2 modes, the CG3-03 and CG2-03 criteria and `check-schedule`
  confinement recheck against the live plan; no crate, so no `CONTRACT.md`; archcheck drops nothing.
- BD-309 (9 children): D1 Phase C fix checked: cod_v2 M2 names BD-309 only in FW-24's Opens on; cc_f5's fix landed in
  the FW-24 epic ("BD-309; the relevant lane entries; measured cards from MVC-1 or MVC-2 ...", BD-309 kept verbatim,
  live in §56.6 row 24), and no child carries that cell. No D1-minted §29.6 code applies (.03, .07 and .08's "none
  minted" defaults are for a digest mismatch, a second reveal and an early seal). §48.2 ("Gates live in the crate
  under test (`tests/` plus the `CONTRACT.md` conformance list)"): no child listed G-GYM-40's four design-freeze arms
  in `fchem-gym/CONTRACT.md`; .08, which seals only after all four pass, now lists them (digest adoption .03, overlap
  .04, parity .06, assay count .07) with planted defects and test names, a `check-contracts` read-back test, BD-022 as
  the template input and the diff in its evidence ([U] entry form). The `FCHEM-GYM-PRESEAL-INGEST` [850] failure row
  in .05 and .08 had no test: each gains a by-name unit test. .08 gains two acceptance items (the second corrects the
  first's arm-to-child pairing); .05's item 2 already states the refusal. .01-.04, .06, .07, .09 unchanged: no plan
  edit since R5 start touches §20A.6, §27.3, §50.2 G-GYM-40 or §54.15, and the paired-budget, disjointness
  (`FCHEM-DATA-SPLIT-CUTS-GROUP`), panel and §56.0 sets (`policy` null) recheck; archcheck and lint2 clean.
- BD-310 (4 children): D1 Phase C fix checked: cc_f5 H1 (D1P-033) landed in §40.2's month-6 row, but its log says no
  bead quotes the calendar row and that BD-310.02 quotes §51.1's month-12 arm; in fact .02 quoted the month-6 freeze,
  citing §54.10, as "Freeze new crates, new rows and all [M] lanes" (truncated, and stale against the restored text).
  .02 now quotes §40.2 verbatim ("Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the
  ratio holds (per §54.10; beads D1)") and notes that §54.10's conditional path gives the same action (cod_f3's
  uncommitted H1 edit makes it "[F]/[M]"; the HEAD text still reads "[M]"). The restored "work only wedge rows" clause
  undercuts round 3's [U] ("writing the records is not lane work, so they are still written"), since BD-180 lists
  these records among "the M2 records outside the wedge rows": the fail-closed default now defers the records while
  such a freeze is in force, and once the ratio holds every capped lane and A01 is recorded un-entered for the frozen
  interval (question logged). .02's KILL-WEDGE-06 failure row now quotes §51.1's action verbatim ("Freeze new crates
  and all [M] lanes until the wedge gates pass with fresh receipts", unchanged by D1), and it gains a freeze row tied
  to the pre-wedge entry planted record; one acceptance item. The other blocks hold (D1P-036: §1.7 orientation only;
  cc_f1 Q#45: FW-21.01 keys its lane state to BD-310's register). The lead's sweep hit on .02 is benign (OPEN-OWN-10's
  cross-family default names no refusal; no D1-minted code applies). .01, .03, .04 unchanged: §28A.1's register
  transcription, the tranche default, the no-crate check and the six per-clause summary lines recheck; archcheck and
  lint2 clean.
- BD-004, BD-020, BD-035, BD-310 (addendum, cc_p8 after cod_f3's PASS): cod_f3 (`D1_PROPOSALS_FIX_cod_f3.md`,
  applying `D1_PROPOSALS_RECHECK_cod_v3.md`) edited BD-004.04, BD-020.04 (§41.5 canonical TOML payload, M2) and
  BD-035.03 (M3, acceptance list rewritten in place) after lane H's R5 lines, building on them. Checked: no child in
  the partition still carries the replaced §41.5 TOML rule ("normalized to one standard table form ..."); archcheck
  and lint2 show only the known residue; BD-310.02's "KILL-VV-01 or KILL-WEDGE-06" and its §54.10 "[F]/[M]" clause
  match cod_f3's H1 edits to §40.2 and §54.10, now live. No change needed.
- BD-175 (10 children): D1 Phase C fix checked (cc_f5 H2; cod_f3 L1, M7; M2's FW-38 cell names BD-175 only as input).
  .07 carried §54.9's ADR-063 table at 12 rows, but live §54.9 has 13 since D1P-061 (A05 model-revision workbench,
  G-GYM-494, KILL-GYM-494): row added, `design` at M2 with its G-GYM-494 entry condition, unit test. Its OPEN-OWN-08
  note named a fixed three (KILL-RUNG-492, KILL-DUR-493, KILL-RUNG-151) that "exist only under the longer horizon"; it
  now quotes §54.10's amended row (H2) and takes the applicable kills from the branch manifest, KILL-GYM-494 among
  them, with a cap test; FW-10.10 is named as the single month-24 recorder, as the fixed FW-30.10 says (L1); two
  items. .09's G-PORT-101 honest control and .10's evidence count 13 rows (one item each); .01 wording only. .02-.06
  and .08 unchanged: §18 and §54.9 lane rows unchanged since R4, the §56.5 row is verbatim, no "signed" record, no new
  §29.6 code applies, no `CONTRACT.md` item (G-RUNG-11 and G-PORT-101 check the portfolio record; the parent names no
  crate).
- BD-175 (addendum, cc_p8): the container's Purpose, Evidence and Decomposition, and BD-175.07's title, still said
  twelve ADR-063 modules; §54.9 has 13 since D1P-061. A **Corrections** paragraph at the end of `## Decomposition`
  (DECOMPOSE_BRIEF) names each stale phrase and the 13-row reading; the plan's Done-when gives no count. The title
  change is the lead's (Proposals).

## Proposals

Each names its reason and the exact plan text it would change. None was applied.

- BD-167: the Shadow Lab traces and the G-DATA-11 parity fixtures include mass tracking (§35.1 protocol table; §35.4
  "mass-tracking sheets are J-B's"), and the `mass_tracking` kernel is BD-152's (§56.5 BD-152 row; §23.2, first phase
  M2), but BD-152 is neither an ancestor nor a descendant of BD-167 (no cycle); children now mark the mass-tracking
  cases "cited when BD-152 closes"; plan text §56.5 row BD-167 "| WP-35 | BD-151, BD-165 |" -> "| WP-35 | BD-151,
  BD-152, BD-165 |". (lane C)
- BD-400 (also BD-169): the §37.2 tree comment gives the J-A-02 directory to BD-170, which is J-A-03 (§56.5 row BD-170
  "J-A-03 foam body"); the J-A-02 journey bead is BD-169 ("J-A-02 recharge"); plan text "├── j-a-02/ # J-A-02, PCM
  thermal recharge (BD-170, BD-400; beads D1)" -> "├── j-a-02/ # J-A-02, PCM thermal recharge (BD-169, BD-400; beads
  D1)". (lane C)
- BD-303: the row's Done-when and evidence do not mention G-RUNG-41's `CONTRACT.md` conformance lines for the CO₂ arm,
  GF-42 and GF-44, although §50.2 makes BD-303 a G-RUNG-41 owner; plan text (§56.5 BD-303 Done-when) "G-RUNG-41's CO₂
  arm (a planted route dropping escaped CO₂ fails, PD-140)" -> "G-RUNG-41's CO₂ arm (a planted route dropping escaped
  CO₂ fails, PD-140), entered with GF-42 and GF-44 in `fchem-process`'s `CONTRACT.md` conformance list (§48.2)". (lane
  F)
- BD-307: name the disposition so the bead need not; plan text (§20A.6) "A cluster opened before a seal is ineligible
  for every analysis sealed after it; that analysis uses untouched disjoint clusters or is recorded unmeasured." -> "A
  cluster opened before a seal is ineligible for every analysis sealed after it; that analysis uses untouched disjoint
  clusters or is recorded unmeasured (`UNMEASURED-KILLED`, `Underpowered` when fewer than the sealed design's clusters
  remain, `Unavailable` when none do)." (lane G)
- BD-004: name the sibling hash so the beads need not; plan text (§41.5) "`deps_clone_blake3` holds one file pair per
  `git ls-files` path in that order." -> "`deps_clone_blake3` holds one file pair per `git ls-files` path in that
  order; the sibling-clone hashes `upstream.lock` records (§32.5) use the same stream and domain record." (lane H)
- BD-180: BD-180.09 now maps each forward child of a minted row to its new BD bead (DECOMPOSE_BRIEF, "BD ids"), but
  §56.6 does not say so, so a later minting round reading only the plan could duplicate the FW epics; plan text "and
  is listed above its first dependent (§56.0). Nothing below may start" -> "and is listed above its first dependent
  (§56.0); the minting maps each forward child (FW-NN.NN) of the rows it mints to its new bead (beads R5). Nothing
  below may start" (lane I)
- BD-500: §10.5's `ErrorControlTarget` sketch names the `PerClaim` field `use`, a Rust keyword, so the type as written
  does not compile; BD-500.02 carries it [U] with default `use_contract` (its acceptance item 1); plan text "PerClaim{
  claim: ClaimDigest, alpha: TestAlpha, use: UseRiskContract } }" -> "PerClaim{ claim: ClaimDigest, alpha: TestAlpha,
  use_contract: UseRiskContract } }" (lane K)
- BD-175: since D1P-061 (commit 0cda2d5, before R4), §54.9's ADR-063 module table has 13 rows (the A05 model-revision
  workbench added), but the container still says 12. Its Purpose reads "twelve ADR-063 research modules", its Evidence
  reads "all 4 lanes + 12-row ADR-063 module table", and its Decomposition calls BD-175.07 a "twelve-module table".
  The children now carry 13 rows (BD-175.07, .09, .10). Container text, not plan text, so the lead decides: "12-row
  ADR-063 module table" -> "13-row ADR-063 module table (§54.9; D1P-061)", or a Corrections paragraph at the end of
  `## Decomposition`. The BD-175.07 title "Carry §54.9's ADR-063 twelve-module table with M2-entry states" -> "Carry
  §54.9's ADR-063 module table with M2-entry states" (a title change is outside the child-body edits this lane may
  make). cc_p8 then added the Corrections paragraph; the title change remains the lead's. (lane N)

## Questions for the lead

Each gives the fail-closed default the child now uses.

- BD-460, BD-458, BD-158, BD-456: the plan gives no seed, case count or generator for property tests over random
  inputs (§56.0 rule 3 names unit, property and e2e tests but no sizing); default used: a seeded generator with the
  seed in the run's `inputs` and the case count stated in the test and logged, marked [U], a failing case printing its
  seed (the BD-308 precedent of round 4). Should §56.0 carry this as a rule so every family states it the same way?
  (lane A)
- BD-155: §54.0 rule 7 requires three fields on every gate result, but §15.4 and §51.1 state the K1 conclusion and
  action only for a measured miss (`Inconclusive` unless the upper-effect bound lies below the minimum useful effect;
  `Stop`). For `PASS` and `UNMEASURED-KILLED` records; default used (BD-155.03): conclusion `Inconclusive` (rule 7's
  default) unless a registered rule supports another, and the portfolio action the registered decision policy chooses
  among `Continue`, `Stop`, `Shelve` and `Reopen`; `PASS` records `CriterionMet`, `UNMEASURED-KILLED` `Unavailable` or
  `Underpowered`. (lane A)
- BD-157: BD-157.06 acceptance item 1 (cc_v4's in-place rewrite) still opens "Planted pre-seal measurements all refuse
  `[850]`", although its cases (5) and (6) refuse `FCHEM-CLM-EXPOSED-BENCHMARK` and `FCHEM-DUR-INSUFFICIENT-UNITS`
  (§50.2 G-GYM-09 row; BD-157.04's mapping). Not rewritten again; default used: an appended R5 item that supersedes
  only that lead-in, and the body now says cases 1-4 refuse `[850]`. (lane A)
- BD-161, BD-165, BD-457: each parent's evidence names "`CONTRACT.md` (conformance) entries updated in <crates>"
  without saying what the entries hold, and no child but the close-out carried them. R5 gave each crate's part to the
  child that runs its gates or rules (BD-161.04 `fchem-fsim-client`, BD-161.07 `fchem-gym`; BD-165.07 `fchem-packs`,
  BD-165.08 `fchem-protocol` and `fchem-rung-meso`; BD-457.06 `fchem-vv`). Should §56.0 rule 2 or §48.2 state the
  minimum entry content?; default used: the gate ids (and rule ids) with their planted defects and test names in the
  crate's conformance list (§48.2 "Gates live in the crate under test (`tests/` plus the `CONTRACT.md` conformance
  list)"), plus the parent's CG5-01 determinism line where it names one, checked by `check-contracts` and read back by
  a unit test. (lane B)
- BD-166: §51.0 says "A completed audit with zero eligible opportunities is recorded apart from missing evidence and
  from a measured miss, and the row states which of the three it treats as firing", but the §51.1 and §9.8 KILL-DUR-01
  rows do not state it, and the plan registers no decision policy for its portfolio action (§54.0 rule 7); default
  used: a completed search with zero eligible datasets fires the fallback, recorded as `UNMEASURED-KILLED`
  (`Unavailable`) apart from a search that never ran, and the record names the policy that chose its action and is
  refused with the action empty (BD-166.05). (lane C)
- BD-167: the parent's evidence "`CONTRACT.md` updated in `fchem-gym` and `fchem-protocol` (`G-DATA-10`, `G-DATA-11`)"
  gives no gate-to-crate mapping; default used: G-DATA-10 in `fchem-gym` (Shadow backend and tag, BD-167.06) and
  G-DATA-11 in `fchem-protocol` (the shared extractor, BD-167.07), each read back by `xtask check-contracts`. (lane C)
- BD-171: §51.0 requires a completed audit with zero eligible opportunities to be "recorded apart from missing
  evidence and from a measured miss", and §54.0 rule 7 wants a portfolio action "chosen by the registered decision
  policy", but KILL-WEDGE-12's rows (§40.5, §51.1) name no field separating the zero-pairs case from missing evidence
  and no action for a PASS; default used: a `basis` of `zero-eligible` or `missing-evidence` (both
  `UNMEASURED-KILLED`, `Unavailable`), `Stop` from the row's fallback when the kill fires and `Continue` on PASS, with
  the policy named in the record (BD-171.07). (lane C)
- BD-353: §16.6 and §50.2 list G-RUNG-51's crates as `fchem-rung-meso`, `fchem-claim` and G-RUNG-52's as
  `fchem-rung-meso`, `fchem-rung-network`, but the parent's evidence names a `CONTRACT.md` update in `fchem-rung-meso`
  only; default used: BD-353.09 adds both gates' conformance entries to `fchem-rung-meso/CONTRACT.md` alone (§48.2
  "Gates live in the crate under test"); `fchem-claim` and `fchem-rung-network` keep the entries their own beads
  (BD-350, BD-116) wrote. Should their conformance lists also cite these gates? (lane D)
- BD-176: G-GYM-13 (§28.4) is BD-102's month-4 gate, and §37.5 row 5 does not list which §28.4 planted cases the
  month-12 battery reruns; the parent named "§28.4 chunking and envelope guards (`FCHEM-GYM-CHUNKING`, `INV-GYM-18`,
  G-GYM-13)" but its arm carried only the chunked campaign; default used (BD-176.05): the arm reruns all three
  G-GYM-13 planted cases (chunked campaign refused, retry storm charged in full, envelope-exceeded count equal to the
  ledger) and the `FCHEM-GYM-EXCEEDS-MACHINE-LAW` over-envelope case on the M2 stage list, each a row-5 candidate that
  must be caught. (lane E)
- BD-184: G-DATA-13 refuses a card "missing its endpoint's mandatory axes", and its planted PD-549 names §30.5's
  mandatory axes, but J-C's `thermal_impedance` is an illustrative key registered only in §37.6 step 3, not in §30.5;
  default used (BD-184.02): `fchem-packs lint` treats the axes the J-C data declares (`contact_pressure`, `thickness`)
  as mandatory and refuses a card missing one, and the query check refuses `FCHEM-ID-MISSING-AXIS` separately. (lane
  E)
- BD-176, BD-177: §54.0 rule 7 requires a portfolio action "chosen by the registered decision policy" on every kill
  record, but the plan registers no decision policy for KILL-GYM-07 or KILL-GYM-06, whose fallbacks are not stated as
  one of `Continue`, `Stop`, `Shelve` or `Reopen` (the lane A and C question, for these two kills); default used
  (BD-176.08, BD-177.06): a fired kill records `CriterionNotMet`, conclusion `Inconclusive` unless a registered rule
  supports another, and the action the registered policy chooses, with the kill's §51.1 fallback text recorded beside
  it; no action is invented in the bead. (lane E)
- BD-302, BD-303: G-RUNG-41's register owner is `fchem-process`, phase "M2 (BD-302, BD-303)", and §48.2 puts each gate
  in the crate's `CONTRACT.md` conformance list, but neither bead's evidence names that entry (BD-302's names only
  "first owned gates listed with planted defects (G-RUNG-41, G-RUNG-491)", which BD-302.01 lists at row time, before
  any test exists). Split used: BD-302.08 writes G-RUNG-41's entry (element, energy, open-system arms with PD-141,
  PD-424, PD-425 and the GF-77 mutants; GF-40, GF-41, GF-43 tests), BD-302.10 G-RUNG-491's M2 arms; BD-303.02 adds
  GF-42 (PD-142), BD-303.03 the CO₂ arm (PD-140), BD-303.04 GF-44. Is a per-child split the intended form?; default
  used: each child that runs an arm adds its own line, read back by `check-contracts`, with the diff as evidence.
  (lane F)
- BD-302.08, BD-302.10, BD-303.02-.04: the plan gives no form for a conformance-list entry; default used: [U], one
  line per arm naming the gate id, its planted defect (if any) and its test names, and an entry naming a missing test
  or an arm without its planted defect fails `check-contracts`. (lane F)
- BD-307: when eligibility (BD-307.06) leaves an observable a non-empty set below G-RUNG-40's "≥ 5 independent route
  clusters" (§50.2), which `UNMEASURED-KILLED` disposition applies? §20A.6 says only "recorded unmeasured"; default
  used: `Underpowered` ([U] in BD-307.07; `Unavailable` stays for no eligible set, as BD-307.08 has it). (lane G)
- BD-307: §20A.6 seals "G-RUNG-40's analysis, SRP fit and predictions", "each fitted or chosen on discovery clusters
  disjoint from the holdout", but no record field carries the SRP fit's cluster provenance to BD-307; default used:
  BD-307.07 refuses an SRP fit that consumed a held-out cluster with `FCHEM-DATA-CIRCULAR-TARGET` (`TrainTestLeakage`)
  and does not score predictions without fit provenance ([U], no §29.6 code minted). (lane G)
- BD-311: §54.15 and §54.0 rule 6 name the scorecard sources, metrics and exit rule but no schema identifiers; the
  children use `ReceiptClass` (nine variants), the three scorecard keys, per-task field names, `ProductExit` /
  `ToolingExitWithValueDeficit`. Should BD-018 or §54.15 fix these names? Default used: [U], declared once in the
  `xtask scorecards` output schema and read unchanged by every sibling and BD-180. (lane G)
- BD-308: its children add public operations to `fchem-formulation` and `fchem-claim`, and CG5-01 asks every crate's
  `CONTRACT.md` to list each operation's §45.5 properties, but BD-308's row and evidence name no determinism rows
  (BD-304's do); default used: none added to BD-308's children (not in its plan row). (lane G)
- BD-004: §41.5's hash input encoding defines `deps_clone_blake3` for "the `.deps/` clone" (the FD-01 and FD-16 lock
  rows), but the five sibling clones beside `.deps/frankensim` (§32.5) carry hashes that BD-181 records in
  `upstream.lock`, not in a lock row, and the plan names no encoding or domain record for them; default used:
  BD-004.03 hashes each sibling with the same recorded command and encoding (`fchem-deps-clone-v1` domain record).
  (lane H)
- BD-020: §41.5 says "every recomputing check (BD-020, BD-605) use this one encoding" and "both paths compute one
  digest identically", while BD-004.02 says its "one recorded command" is reused by BD-020 and BD-605; BD-020's xtask
  is std-only Rust (BD-020.06 already carries an in-house BLAKE3). Does xtask run BD-004's recorded command or
  reimplement the encoding? Default used: BD-020.04 tests whichever re-hash path xtask runs against the a/bc and ab/c
  fixtures and against BD-004's lock value (one digest on both paths), so either form is checked. (lane H)
- BD-152: BD-152.07 tests §23.3's sorption-row refusal "partition from δ without a declared model" but names no §29.6
  code; the D1-minted `FCHEM-PROT-PARTITION-UNMEASURED` ("a partition coefficient requested with no measurement under
  OPEN-RUNG-07's default", owner `fchem-thermo-bridge`) may be that condition, since OPEN-RUNG-07's default is
  "partition coefficients from measurement or refused". Default used: BD-152.07 unchanged (no code asserted for the
  card-level δ-partition refusal); a code would come from the plan or BD-144, not from this child. (lane H)
- BD-036: what does a claim-free event (identity, benchmark, gate run) put in the §56.0 `policy` field?; default used:
  `policy` null (§7.2 A10: the admission policy fingerprint or null), now in all 17 children. `policy` [U] is still in
  BD-608.03, FW-26.01/.02/.03/.05 and FW-29.03 (not this lane's families). (lane I)
- BD-130: BD-130.02 step 3 said stages 6–8 all take stage 5's `FCHEM-WK-NOT-ADMITTED`, which included `recharge`, but
  BD-130.07 asserts the exact code `FCHEM-PROT-SUPERCOOL-UNMODELLED` in every form; default used: `recharge` is the
  one exception and keeps its card-boundary refusal (cc_d2 Q-08; §38.8 log excerpt), now stated and tested in .02 and
  .07. (lane I)
- BD-154: an unsourced NULL-R rule is "not admitted" (§25.5, OPEN-GYM-11) but §29.6 names no FCHEM- code for it, so
  BD-154.03/.07 log the refusal as "Refused (OPEN-GYM-11)"; default used: the rule is not admitted, the log line
  carries `refusal` = null and names OPEN-GYM-11, and no code is invented. (lane J)
- BD-500, BD-159, BD-160, BD-503, BD-168: INV-VV-80 (§48.2) requires every register gate to declare its `GateKind`,
  but no §50 row states the kind, and no gate child of these families declared one; default used: each gate child that
  registers its gate declares a [U] kind read from the gate's own count or pass rule (G-CLM-80, G-GYM-81 and G-GYM-14
  `DeterministicInvariant`; G-CLM-07 and G-GYM-07 `StochasticOperatingCharacteristic`), with a read-back test. Other
  families' gate children likely have the same gap. (lane K)
- BD-159: the container's Body items still say "Promotion refused during an open AN (.03)" and "a promotion during an
  open AN is refused" without `FCHEM-CLM-ANOMALY-OPEN`; only the lead edits container bodies beyond the table cell;
  default used: left as is (not wrong, the children name the code). (lane K)
- BD-352: BD-352.01 refuses a `ψ_mix` from neither the bridge nor a measured card (a local FH solve) with "code [U]";
  §29.6 has `FCHEM-PROT-FH-NO-BRIDGE` ("a Flory–Huggins fit without `fchem-thermo-bridge`", owned at M2 by BD-144,
  §36.5), which names a fit, not a ψ_mix provider. Is that the code for this condition, or does §29.6 need a RUNG
  row?; default used: code [U], a typed provider-admission error, the request refused (OPEN-RUNG-07). (lane L)
- BD-310: may BD-310's lane records be written while a month-6 KILL-VV-01 or KILL-WEDGE-06 freeze is in force? §40.2's
  restored action (D1P-033) is "Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the
  ratio holds", and BD-180's row lists these records among "the M2 records outside the wedge rows". Default used
  (BD-310.02): the records wait until the ratio holds; then every capped lane and A01 is recorded un-entered for the
  frozen interval. (lane M)
- BD-310: BD-310.02 now says §54.10's conditional path gives the same "[F]/[M]" action. That is cod_f3's uncommitted
  H1 edit; HEAD still reads "all [M] lanes" there. Default used: the child follows the live text. If cod_f3's edit
  does not land, drop that clause from BD-310.02 and keep the §40.2 quote. (lane M)
- BD-309: G-GYM-40 declares no `GateKind` in the plan (INV-VV-80, §48.2), and BD-309 registers no `GateId` for its
  four design-freeze arms. Default used: BD-309.08 lists the arms in `fchem-gym/CONTRACT.md` (§48.2) but declares no
  kind; the scored arms (r) and (p), at M3 and M4, declare it when they register. (lane M)
- BD-175: which manifest carries the applicable M5/M6 kill list under an OPEN-OWN-08 24-month cap at M2? §54.10's
  amended row says only "the branch manifest, §56.7, lists each applicable one", and §56.7 item 5 names no writer for
  a horizon branch. Default used (BD-175.07, [U]): BD-143's branch manifest; where it lists none, every module row
  whose kill falls after month 24 (KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-151). The M4 exit record
  (FW-10.10) writes the `UNMEASURED-KILLED` entries; BD-175.07 only notes them. (lane N)

Lane notes (corrections to lane lines above; no bead change needed):

- the BD-307 line says cc_f5's edit is in a "§54.0/OPEN-OWN-08 row"; the OPEN-OWN-08 row (KILL-RUNG-40's transfer arm
  recorded `UNMEASURED-KILLED` at the M4 exit) is in §54.10 (Conditional paths). (lane G)
- cc_f5's H1 log says BD-310.02 "quotes §51.1's month-12 arm". It quoted the month-6 freeze (citing §54.10) with the
  old "all [M] lanes" text. Fixed in the child; no plan text needed. (lane M)
- BD-175.07 got two superseding acceptance items (the module-row count; the OPEN-OWN-08 kill list), not one. One
  scratch file landed at `$T/laneN_plan.diff` (`git diff 9018fc5` of the plan), not under `$T/laneN/`. (lane N)

## Process notes

- Work split: cc_p8 coordinated and wrote the post-fix addenda; 14 fresh subagent lanes (A to N) did the families,
  at most two at once, each on one lane brief (plus an addendum for the named families). Lanes A to G took the 38
  families neither D1 Phase C file names. Lanes H to N took the 29 named families, only after
  `D1_PROPOSALS_FIX_cc_f5.md` ended with `PASS D1P FIX cc_f5 DONE`. BD-164 became named while lane B ran, so lane B
  skipped it and lane H did it. A third fixer, cod_f3 (applying `D1_PROPOSALS_RECHECK_cod_v3.md`), was editing
  BD-004, BD-020, BD-035 and BD-175 children late in the round, so BD-175 waited for `PASS D1P FIX cod_f3 DONE`
  (lane N). cc_p8 checked cod_f3's other edits against lane H's lines (addendum above).
- Round-5 deltas: all nine children round 4 had aligned to the shortened §47.3 now carry the restored "recorded
  attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian" clause.
  The bodies of cc_v4's in-place acceptance rewrites now match them (BD-157.06, BD-189.01, BD-189.02, BD-172.06,
  BD-188.07; BD-501.10's Done when). BD-180.05 already matched.
- Recurring gap found this round: a parent's evidence named `CONTRACT.md` conformance entries that only the
  close-out carried. Each crate's entry now belongs to the child that runs its gates (§48.2), with a
  `check-contracts` read-back test and the diff as evidence. The plan gives no entry format, so the children carry
  it as [U] (questions from lanes B, D and F).
- D1 Phase C fixes that had not fully reached this partition, now carried: §41.5's hash input encoding, which
  cc_f5's M1 fix paraphrased (BD-004.02, BD-004.04, BD-020.03, BD-020.04), later extended by cod_f3's canonical TOML
  payload; BD-130.02 against .07's exact recharge code (cc_d2 Q-08); D1P-007's branch-manifest kill list
  (BD-175.07); the restored month-6 freeze (BD-310.02); the amended GF-75 admission rule (BD-400.03, after cc_f5's
  H6). The new §29.6 codes are named where a child stated a "no code" default for exactly their condition:
  `FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL` (BD-160.04, BD-164.04, BD-164.05), `FCHEM-CLM-ANOMALY-OPEN` (BD-159.03,
  BD-159.11) and `FCHEM-PROT-PARTITION-UNMEASURED` (BD-352.08, as BD-144's). Every other fix checked holds.
- Graph and label changes: three new edges, each to an input in the parent's ancestry, with the container's
  Decomposition cell updated: BD-163.01 -> BD-506.01, BD-164.04 -> BD-104.04 and BD-160.04 -> BD-104.04. Two labels:
  `crate:fchem-gym` on BD-456.07 and `crate:fchem-claim` on BD-500.06. No new children. The other container edits:
  Plan references in fc-bd-400-3n6m (§56.4 -> §56.5 row BD-152) and fc-bd-311-ejre (GOAL-49 at §4.1), and the
  Corrections paragraph in fc-bd-175-zoev. No plan-bead or container Done-when changed.
- Incidents: one lane-A command contained `rm -f /dev/null`, which failed ("Operation not permitted") and deleted
  nothing; the lane brief then forbade `rm`, `unlink` and `mv` in any command. Lane N left a scratch plan diff,
  `laneN_plan.diff`, in the shared tools folder of the session scratchpad; it stays in place (RULE 1). Lane D's
  report named two lane-B children as its own; their notes show one R5 write each, by lane B.
- Outside this partition: BD-010.02 still quotes the replaced §41.5 TOML rule ("inline, dotted and standard tables
  normalized to one standard table form ..."), which cod_f3's M2 canonical-TOML payload superseded; `policy` [U]
  remains in BD-608.03, FW-26.01, FW-26.02, FW-26.03, FW-26.05 and FW-29.03 (lane I).
- Steady state: this round changed content (new tests, failure rows and about 115 appended acceptance items, by the
  lanes' tallies), so it is not a steady-state round for this partition.
- The log's family lines were rewrapped at the end (one split code span rejoined; word sequence unchanged).

## Checks

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: VERIFY OK (258
  plan beads, 693 edges; 3052 issues).
- `lint` and `lint --decomposed`: 258 of 258 pass; hierarchy 2704 children, 0 with problems.
- `br dep cycles --json`: 0 cycles.
- `planning/tools/bead_coverage.py`: 359 subsections, 0 uncovered (1 exempt); 1578 Appendix K IDs, 0 uncovered.
- Drop-nothing (`contain_missing` against each archive, all 67 families): 28 clean; the other 39 lack only their own
  superseded parent `bead` value (`bead = "BD-NNN"` or `bead: "BD-NNN"`), as in round 4; no other token is missing.
- Partition scans over all 630 children: 0 unqualified §47.3 readings, 0 broken title lines, 0 stale `bead` asides,
  0 displaced quote markers, 0 `policy` values other than the fingerprint or null. Prose-lint residue, unchanged
  from round 4 and left as is: BD-004.01 and BD-004.05 odd-backtick lines, BD-020.03's br title, BD-302.11's
  acceptance item 2.
- 199 of the 630 children changed this round (each with an `R5 cc_p8:` notes line); 67 of 67 families logged.

PASS BEADS R5 cc_p8 DONE
