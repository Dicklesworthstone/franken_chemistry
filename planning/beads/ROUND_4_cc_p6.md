# Round 4 (polishing the granular set): cc_p6

Partition: `planning/beads/partitions/R4_cc_p6.txt`, 67 families, 630 children: the six pilots (BD-004, BD-020,
BD-035, BD-036, BD-039, BD-130), then lane 3 (BD-152 to BD-180 with BD-400, BD-403, BD-404, BD-456 to BD-460, BD-500,
BD-501, BD-503, BD-506, BD-301 to BD-311, BD-352 to BD-354, BD-184, BD-187 to BD-191). Decomposed in rounds D1 and
D1b (cc_d1, cc_d2, cc_e3) and polished in round 3 by cc_p1 (`ROUND_3_cc_p1.md`). Brief: `DECOMPOSE_BRIEF.md`,
"Polishing the granular set", read for R4.

Order: the 27 families that `D1_PROPOSALS.md` never names first, then the 40 it names, after
`D1_PROPOSALS_INTEGRATION_agy_i1.md` ends with its PASS line. Lines are appended as each family finishes, so lanes
interleave.

The plan changed after round 3: the R2 Phase C fix (cod_f1, H1) rewrote §47.3's signing rule from a universal
reading ("wherever this plan calls a record signed ... a recorded attribution, never an authenticated signature") to
records FrankenChemistry produces under OPEN-OWN-100's cooperative default, with each record type keeping its
specified signer and reviewer requirements, external evidence under §7.2 A3 and §27.3, and owner-channel signatures
under §47.7. Round 3 had glossed "signed" in this partition by the old reading; those children are aligned below.

## Families

- BD-460 (7 children): BD-460.01 gains the INV-WEDGE-01 unit test (the §47.5 identifier lint, BD-018, passes over the
  ambiguity module), which its acceptance item 2 named but no test ran; BD-460.06 states `bead` = its own ref without
  the stale parent-body aside (archcheck's only residual is that superseded parent value, `bead = "BD-460"`). .02-.05,
  .07 unchanged: the §11.3 worked case (+1.0 at 2.0, -0.5 at 3.5), G-CLM-74's three arms and §50.2 row, PD-178, the
  refusal and its guard, the [U] bracket and the out-of-scope lines recheck against §11.3, §11.4 and §50.2.
- BD-157 (8 children): BD-157.07 states `bead` = its own ref without the stale parent-body aside (archcheck's residual
  is only that superseded parent value) and its failure table gains path (d)'s expected refusal,
  `FCHEM-CLM-NO-ACQUISITION-COMMITMENT` / `FCHEM-GYM-ACQUISITION-UNWITNESSED` with no handle (BD-157.04's mapping,
  archived refusal mapping). .01-.06, .08 unchanged: the [850] precedence, both mode verifiers, PD-447, the six
  planted cases and three positive-arm mutants, the DUR4 code naming the missing §9.6 element (cod_f1 L2, §50.2) and
  the budget lines recheck against §27.3 and §50.2. BD-157.01 acceptance item 1 ("a fixture witness record is an
  attribution, not an authenticated signature") agrees with the rewritten §47.3 for this suite-produced fixture record
  (a content address gives integrity without authenticating an identity); cod_f1 H1 left it as written.
- BD-169 (11 children): BD-169.04 gains the unit test for its acceptance item 2 (worker composite outputs replay at
  `one-host` / `same-isa` scope, stated in the record; the parent's determinism line); BD-169.06 gains a unit test
  and failure row for a scalar request under the shelved form (`FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`, INV-RUNG-65;
  a shelved-path code of the parent evidence); BD-169.07's Plan references name BD-103.04, its input; BD-169.09 states
  `bead` = its own ref without the stale parent-body aside (archcheck's only residual is that superseded parent value,
  `bead: "BD-169"`; .09 was written three times while the lanes settled this). .01-.03, .05, .08, .10, .11 unchanged:
  GF-60 (0.320, 0.440, 0.538, 0.691, 0.983 to 1e-3; §16.8 L3505), §37.5 row 2 and its KILL-WK-03 cell, INV-RUNG-65,
  INV-RUNG-490, the D-003 and worker forms and the budget lines recheck against §16.8-§16.9, §37.4, §37.5 and §56.5.
- BD-353 (11 children): BD-353.10 states `bead` = its own ref without the stale parent-body aside (archcheck's only
  residual is that superseded parent value, `bead: "BD-353"`). .01-.09, .11 unchanged: GF-51 (0.7614, 0.6156,
  -0.0500), GF-52 (ratio 0.55), PD-418's growth rates (2,021, 8,085, 32,341; FD 819, 3,277, 13,107), J = 1.5/2
  bounds, the §12.2 `DiffusionSpec` fields, the four refusal codes, the arm table (both directions) and OPEN-RUNG-09
  recheck against §12.2, §16.4, §16.6, §29.6 and App. E.13; R3's [U] defaults stand.
- BD-035 (3 children): D1P-012 (accepted; §56.0 rule 2 now says `check-substrate` is "enforced at BD-019 and CI/phase
  exits, never as an ancestor wait") had reached BD-035.03's Inputs, failure row and acceptance item 3 only; its step
  1, Done when and evidence still required `check-substrate` green. They now run it if present at HEAD, else log it
  unavailable, never waiting; one superseding item names item 1's stale clause; the container's Decomposition
  sentence giving the overturned Q-1 default is updated. Split code spans rejoined (.01 Inputs, .02 Done when, .03
  Inputs). Row criteria (a)-(e), the gate table and the IO codes recheck against §56.0 rule 2 and §44.2 row 3.
- BD-190 (9 children): BD-190.05's `CONTRACT.md` step names its entries (CG1-01, OPEN-RUNG-09, UA-23) and adds the
  film-migration kernel's `## Determinism class` row (CG5-01), which BD-190.09 cites from the parent's determinism
  line and no child wrote (one acceptance item); BD-190.08 states `bead` = its own ref without the stale parent-body
  aside (archcheck's only residual is that superseded parent value, `bead: "BD-190"`). .01-.04, .06, .07, .09
  unchanged: CG0-02 (1e-11, exchange terms explicit), CG0-03 (reject and retry, else typed refusal), CG1-01/CG1-02
  (0.2 gate, last two local orders; PD-03 p = 1.015), the five boundary-condition tests, the mirror property, the
  §16 module (d) ceiling and OPEN-RUNG-09 recheck against §16.4, §16.6, §29.6 and §48.3-§48.4.
- BD-458 (8 children): BD-458.05 aligns PD-62†'s "signed by the transcriber" to the rewritten §47.3 (the check record
  is one FrankenChemistry produces: under OPEN-OWN-100's cooperative default its attestation carries author, reviewer
  and rationale, refused without them, §30.8; its content address gives integrity without authenticating an identity,
  §47.7 rule 4; CGO-03's reviewer-other-than-transcriber requirement kept), replacing "never a cryptographic
  signature"; BD-458.02's memorization probe states its variant count per row [U] (registered beside the margin,
  logged with the seeds; one acceptance item); BD-458.01-.06 e2e lines and the .08 summary line now list the full
  §56.0 field set (they named only `bead` and `crate`); BD-458.07 drops the stale parent-body `bead` aside (archcheck
  residual: that parent value only). Exposure rules, PD-179, the shared-weight rule (§27.1 workflow vs independence),
  G-GYM-70's four arms and §50.2 row, the [U] thresholds and the BD-309 hand-off recheck against §27.1, §27.3 and
  §48.11.
- BD-404 (12 children): §47.3 residue aligned to the rewritten §47.3: BD-404.10 step 3 and BD-404.12's evidence
  note read the "signed" §54.9 record as a record FrankenChemistry produces, so under OPEN-OWN-100's cooperative
  default its attestation carries author, reviewer and rationale and is refused without them (§30.8), and its content
  address gives integrity without authenticating an identity (§47.7 rule 4); "never an authenticated signature"
  dropped; .10 gains a unit test and failure row rejecting a record without author, reviewer or rationale; one
  superseding acceptance item each on .10 (item 3) and .12 (item 5). BD-404.11 states `bead` = its own ref without
  the stale parent-body aside (archcheck's only residual is that superseded parent value, `bead: "BD-404"`).
  .01-.09 unchanged: the §9.3.1 flag, slot, erasure, attribution and route-segment rules, PROT-AGE-60's §23.3 row,
  the §30.5 axes, G-DUR-60 arm (a) with the (b)-(d) deferral, the shelved switch and R3's [U] defaults recheck
  against §9.3.1, §9.8, §23.3, §24.2, §30.5 and §56.7 item 5.
- BD-036 (17 children): BD-036.17's Parent section split the `## Determinism class` code span over two lines (contain
  reads code spans within one line); rejoined, wording only. Otherwise unchanged: D1 confirmed BD-036's defaults
  (cc_d1 Q-2 to Q-10) and its overturned Q-11 (own `bead` ref, close-out `kind:receipt`) was applied in round 3; every
  child carries unit tests, its §56.0 lines and a failing-run print, and no failure-row code is untested (scan); round
  3's gate-row and budget-line checks stand.
- BD-158 (8 children): BD-158.06 now owns the parent's `fchem-vv/CONTRACT.md` G-DATA-04 conformance entry (named in
  the parent's evidence, produced by no child) beside the .01/.03/.05 Determinism-class rows, with a unit check and
  one acceptance item; BD-158.01-.06 e2e lines and the .08 summary line now list the full §56.0 field set with `crate`
  = `"fchem-vv"` and `inputs` (they named only `bead`); BD-158.07 drops the stale parent-body `bead` aside (archcheck
  residual: that parent value only). Closed forms (0.2401, 0.0001, 0.2441/0.1600/0.1961), propriety with the [U] Monte
  Carlo sizing, INV-CLM-14/-09 with `FCHEM-CLM-COMPILATION-CAP`, the Clopper–Pearson [0.15811, 1.00000] case and the
  §54.0 rule 7 mapping recheck against §10.2-§10.6 and §50.1.
- BD-173 (9 children): BD-173.08 states its records' manifest digest and commit hash, the elapsed-quarter rule and
  the missing-artefact `PENDING` rule in the body (were acceptance-only, and its failure row had no test), with unit
  tests for each (one acceptance item); BD-173.07 states `bead` = its own ref without the stale parent-body aside
  (archcheck's only residual is that superseded parent value, `bead: "BD-173"`). .01-.06, .09 unchanged: the D-011
  eight-condition union with cited artefacts, §50.0 PENDING, the streak machine and its Pending [U] default, the
  KILL-WK-03 no-measurement form with FCHEM-WK-NOT-ADMITTED, KILL-WK-02 at four, OPEN-SUB-04's literal `< 50` and
  the planted arms recheck against §43.4, §50.0-§50.1 and §51.1.
- BD-039 (6 children): D1P-011 (accepted; §32.4's new `cache/raw/<source>/` row names the "operator-retrieved PubChem
  subset" beside the PolyMetriX archive) had reached BD-039.01 only; BD-039.04 now keeps the raw PubChem retrieval
  under `cache/raw/<source>/` (default `cache/raw/pubchem/` [U]) out of git until tier-cleared, commits only the
  NIH-origin extract, and gains a git-ignore unit test with a planted tracked-file control, a failure row and one
  acceptance item. BD-039.01's D1 line (160 columns) rewrapped, and it names the archived `cache/upstream/` default it
  replaces (the D1 edit had dropped that token, which archcheck flagged). .02, .03, .05, .06 unchanged: pins, the
  three-arm table, the TARGET-miss default and the e2e field sets match round 3's checks against §33.2, §37.5 and
  §53.1.
- BD-176 (10 children): .04's gate run asserts the six seal-chain codes by canonical name (`[840]`-`[845]`; the
  failure row named five only in short form, so no test named them); .05 asserts `FCHEM-GYM-MODEL-CONDITIONAL`
  (PD-267; its failure row had no test) and `FCHEM-GYM-CHUNKING` by name; .10's close-out summary line enumerates
  the §56.0 fields (one acceptance item); .09 states `bead` = its own ref without the stale parent-body aside
  (archcheck clean). .01-.03, .06-.08 unchanged: the freeze-form selector, the INV-GYM-01 and foil-retention
  properties, the foil-loophole refusal fixtures, the flagship-stage arms, KILL-WEDGE-08 with OPEN-OWN-02's refusals
  and KILL-GYM-07's thresholds recheck against §28.1-§28.4, §37.5, §51.1 and §56.5.
- BD-456 (9 children): BD-456.08 states the bead-owned fixture form and its [U] directory default
  (`data/journeys/bd-456-jb-checkpoint/`) in the body (Files said "default above" but the default sat only in
  acceptance), its e2e matches `FCHEM-GYM-SCORING-TARGET` and `FCHEM-GYM-CENSORED-SCOPE` by exact code and cites the
  G-DATA-04 and G-DATA-70 receipts (archive e2e item), one acceptance item; BD-456.06 gains a unit test that triggers
  `FCHEM-GYM-CENSORED-SCOPE` on PD-177 and PD-430 (its failure row; acceptance already held it); BD-456.01-.07 e2e
  lines and the .09 summary line list the full §56.0 field set (they named only `bead`); BD-456.08 drops the stale
  parent-body `bead` aside (archcheck residual: that parent value only). Every §10.2 number, the [U] planted forms and
  unit counts, ADR-074 and the §50.1 on-failure lines recheck against §10.1, §10.2, §10.6 and §50.1.
- BD-161 (9 children): BD-161.08 drops the stale parent-body `bead` aside and states `bead: "BD-161.08"` plainly
  (archcheck residual: that parent value only). Otherwise unchanged: round 3 settled the refusal names
  (`FCHEM-WK-BUDGET`, `FCHEM-WK-DETERMINISM-UNMET`), the CGX-07 envelope and the full §56.0 field lists; deepscan,
  lint2 and the Inputs-vs-edges check find nothing else (§41.4, §43, §48.9).
- BD-184 (11 children): .02 gains a unit test for its new-kernel failure row (INV-SUB-06 / G-PROT-02; the row had
  no test); .05 gains a unit test and failure row for its [U] fail-closed network-rung-absent refusal
  (`FCHEM-PROT-NO-ADMITTED-RUNG`, stated before only in acceptance); .11's close-out summary line enumerates the §56.0
  fields; one acceptance item each; .10 states `bead` = its own ref without the stale parent-body aside (archcheck
  clean). .01, .03, .04, .06-.09 unchanged: the six-field emitter-first change, the data-only gate, lint and the
  NS-09 foil audit, the composite-k and bleed missing-rung refusals with the same-contract check, the WK-03 and
  strain-domain refusals, OPEN-OWN-11's bounds-only verdict and the level-1 arm recheck against §29.6 and §37.6.
- BD-004 (8 children): the D1 edits were checked against the new §41 text. D1P-013 (`deps_clone_blake3`, .02 and
  .05), D1P-014 (canonical `normal_build_inputs_blake3`, .04) and D1P-016 (the container Done-when's rev-less hand-off
  to BD-020) are carried faithfully. D1P-015 was only "verified": BD-004.05 still said FD-05/-06/-07 take the §41.3
  V0+ cell "X-R1-8 `cargo metadata`, week 1" and called the mismatch a proposal; its table and text now give each row
  the clarified cell (G-SUB-01 smoke, G-GYM-08, consumer-gated), one acceptance item. D1P-017 left BD-004.07 quoting
  the old §41.7 sentence ("a wrong blob is refused"); the quote is now the current text (gate outcome `FAIL`, no
  §29.6 code) and the wrong-bytes and changed-input arm rows say `FAIL`, one acceptance item. .01-.04 and .06: prose
  lines over 118 columns rewrapped (wording only). .08 unchanged. Two long code spans (.01's merge-base command, .05's
  `forbidden_packages` list and root patch) stay split over lines, since joined they exceed the width; archcheck
  passes.
- BD-178 (10 children): .09 states `bead` = its own ref without the stale parent-body aside (archcheck clean).
  .01-.08, .10 unchanged: the 17-row M2 table against §48.3-§48.8 and §48.14, CG1-06 "slope 2 until the roundoff
  floor" with its band from `fchem-gate-tolerances.toml`, PD-35's register text, the CG0-09 (bridge) and CG0-11 (kMC)
  expansions outside the 64, the deferred-record unit tests, CGR-80's binomial counts, the WK-NOT-ADMITTED and
  SUB-HOST-UNQUALIFIED arms, the G-VV-100 live-count forms and `policy` null recheck as R3 left them.
- BD-162 (9 children): BD-162.08 gains a rerun on a `CampaignObjective` for which G-GYM-08 has not passed, refusing
  `FCHEM-GYM-VOI-GATED` by exact code with the gap ladder logged (its failure row had no test; §27.4, §29.6), an
  `inputs` value, and drops the stale parent-body `bead` aside (archcheck residual: that parent value only); one
  acceptance item; BD-162.09's summary line lists the full §56.0 field set. Round 3's G-GYM-08 arms, the CONTRACT.md
  owner (.07) and the .06->.05 edge stand; Inputs-vs-edges check clean.
- BD-179 (8 children): .07 states `bead` = its own ref without the stale parent-body aside (archcheck clean).
  .01-.06, .08 unchanged: the MCP tool-doc generator with the OPEN-GYM-02 exclusion, the ADR-106 normalizer test and
  typed refusal example, the §29.6 catalogue with its alias table (`FCHEM-RUNG-PROCESS-*` is the three registered
  codes), the planted-emitter arms, the journey READMEs and the `docs/delivery/` freshness audit recheck as R3 left
  them against §0.2 item 7 and §29.5-§29.6.
- BD-163 (6 children): BD-163.05's summary line logged "the policy" (the selector) where round 3's follow-up had moved
  the selector to its own `selector` field in .02 and .04 only: it now logs `selector` ([U] name) and keeps `policy`
  the admission policy fingerprint (§56.0; §7.2, A10), with one superseding acceptance item naming the stale item-2
  phrase; .05 also gains `crate` and `inputs` values and drops the stale parent-body `bead` aside (archcheck residual:
  that parent value only); BD-163.06's summary line lists the full §56.0 field set. Round 3's G-GYM-05 [U] `GateKind`,
  the 90/89 boundary and the permutation control stand; Inputs-vs-edges check clean.
- BD-301 (3 children): .02 and .03 failure rows named codes no test reached; .02 now checks UA-41's ledger row
  keeps "geometry refused (`FCHEM-RUNG-PROCESS-SPATIAL`)" by name, and .03 checks the OPEN-OWN-40 record names
  `FCHEM-RUNG-PROCESS-RATE-FORM` (§20A.3), each row saying the code is emitted by `fchem-process` (BD-302 onward), not
  here; one acceptance item each. .01 unchanged: the ADR-or-default record, silence honesty (§53.0 rule 4) and the
  (a)/(b)/(c) options recheck against §20A.3 and §53.2; no edges, no asides. Title lines of all lane-B `.new.md`
  files checked after cc_p6's reflow fix: none split.
- BD-164 (7 children): BD-164.02 gains a unit test for its failure row (a chamber-design power request at the coupon
  stratum refuses `FCHEM-GYM-PSEUDOREPLICATION` through BD-164.01's guard; §25.7, §29.6), one acceptance item;
  BD-164.06 drops the stale parent-body `bead` aside (archcheck residual: that parent value only); BD-164.07's summary
  line lists the full §56.0 field set. Round 3's chamber/ED-22 numbers (0.355 vs 0.926; 0.3230 -> 0.9184), the §27.2
  cluster rule and the stochastic sizing stand; Inputs-vs-edges check clean.
- BD-020 (18 children): D1 checks: D1P-013 (`deps_clone_blake3`) reached BD-020.03 faithfully; D1P-018 (§41.5 now
  scopes revved-row matching to git and path sources) was appended to .03 while its step 3 still carried the old [U]
  gap, now replaced by the §41.5 text; .14 quoted BD-004's hand-off clause in its pre-D1P-016 wording, now quoted as
  reworded; D1P-014 needs nothing here (no BD-020 child recomputes `normal_build_inputs_blake3`). Code spans split
  over two lines rejoined in .01, .05, .06, .08, .09, .13 and .15; prose lines over 118 columns rewrapped in .02, .04,
  .07 (wording only). .10-.12 and .16-.18 unchanged: round 3's fixture names, own-ref `bead` values and BD-010 input
  stand.
- BD-457 (8 children): BD-457.07 drops the stale parent-body `bead` aside (archcheck residual: that parent value only)
  and gains an `inputs` value; BD-457.08's summary line lists the full §56.0 field set. Round 3's G-DATA-71
  frozen-model and shared-draw arms, the six-lab per-law tests (0.18 / 0.84) and the coverage-verifier sizing stand;
  .01's "as above" points inside the child; Inputs-vs-edges check clean.
- BD-306 (10 children): .09 had the parent-ref gloss (`bead` "BD-306" (here the child's own ref ...)) and listed
  the §56.0 fields only in its background; it now states `bead` = `"BD-306.09"` and enumerates every field in its
  e2e section (one acceptance item; archcheck clean). .04's unit test names its three refusal codes (SPLIT-CUTS-GROUP,
  BASELINE-INPUT-LEAK, CIRCULAR-TARGET), which no test named before. .02's RATE-FORM row now says this child records
  the box and BD-302.04 tests the refusal (checked there). .01, .03, .05-.08, .10 unchanged: the §20A.6 numbers
  (146/200, 18, 5, 0.062, 1.3e-35, 0.8⁴⁰), the cluster floor, the joint seal, the stochastic fixture and `policy`
  null recheck as R3 left them.
- BD-165 (10 children): failure rows each named by a test: BD-165.09's planted-band rerun refuses
  `FCHEM-PROT-TTS-INVALID` (`first-order-in-window`) by exact code with the single-temperature fallback logged (§29.6,
  §36.1; one acceptance item), and .09 gains `crate`/`inputs` values and drops the stale parent-body `bead` aside
  (archcheck residual: that parent value only); BD-165.04's unanchored-card test (DR-X2-07) checks its row's
  `FCHEM-DATA-AXES-MISSING`, marked [U] because the plan names no code for that refusal (one acceptance item; Q in
  qp_A); BD-165.07's planted arm and BD-165.08's pole property name `FCHEM-DATA-AXES-MISSING` and
  `FCHEM-PROT-WLF-POLE` (wording only). Round 3's WLF/KK/Prony tests and field lists stand; Inputs-vs-edges check
  clean.
- BD-307 (10 children): .04, .07 and .10 carried round-history asides ("R3: the digest moved from `policy` to
  `inputs`"), now stated as the rule (the digest travels in `inputs`; `policy` is the admission policy fingerprint,
  §7.2 A10); .10's parent-ref gloss (`bead` "BD-307" (each child's own ref)) now names the emitting child refs and its
  "the brief allows" aside reads "this close-out is that record" (archcheck clean). No test or acceptance change.
  .01-.03, .05, .06, .08, .09 unchanged: the order of operations, ClusterAccessLog fail-closed eligibility, the five
  access-check arms, KILL-RUNG-40's three-field record and grant invariance, SeedPrior passports and OUT-OF-DOMAIN
  recheck against §20A.6, §51.0 and §54.0 rules 3 and 7.
- BD-130 (14 children): D1P-019 (§56.4 BD-088 now registers the CGR-05 ledger-closure tolerance "before GF-54 runs
  and reused by BD-130") was not carried: BD-130.05's input named no producer; it now reads BD-088.06's row
  (fail-closed when absent, never its own), with a new edge to BD-088.06 (a direct dependency's child) and the
  container's Depends-on cell updated. D1P-027 (BD-135 scores F-E2 and records KILL-WEDGE-11's final M1 disposition):
  BD-130.13's admitted-form [U] default now cites that plan text. .04, .05, .08 and .09 listed
  `Refused(FCHEM-WK-NOT-ADMITTED)` carried from stage 5 in their failure tables with no test; each gains a
  pass-through test on BD-130.02's pre-G-WK-01 and KILL-WK-03 fixtures (no score or margin, refusal carried, journey
  green) and one acceptance item. D1P-034 only lists BD-130 among the no-runner beads (no child change). Other
  children unchanged: round 3's contact-transient, ER-E0 and Q-08 to Q-12 defaults stand.
- BD-308 (9 children): .08's parent-ref gloss (`bead` = "BD-308" (here the child's own ref ...)) now reads `bead` =
  `"BD-308.08"`, and its e2e line, which lacked `ts`, `run`, `git_rev` and `outcome`, enumerates all 15 fields
  (archcheck clean). .02, .03 and .04 had property or metamorphic tests with no stated generator; each now states a
  seeded generator with the seed in `inputs` and case count [U]. Acceptance items: .02, .03, .04, .08. Text only:
  .05 drops a duplicated no-shelved-form sentence; .09 no longer calls the resolved P1-P3 questions for the lead.
  .01, .06, .07 unchanged: records and §30.2 identity, the GF-45 closed form with its [U] fixture, and one layer ≡
  `None` recheck against §12.2, §31.1 and §31.3 (4 vs 2.5 as R3 recomputed).
- BD-166 (6 children): §47.3 alignment: BD-166.04's shortfall record and BD-166.06's "signed shortfall record" read
  the live §47.3 (L11157-11162): a record FrankenChemistry produces, under OPEN-OWN-100's cooperative default an
  immutable content-addressed record carrying author, reviewer and rationale, refused without them (§30.8), a recorded
  attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian (§47.7 rule
  4); round 3 had stated it universally; superseding acceptance items on both. Failure rows each get a planted check:
  BD-166.02 (`FCHEM-DATA-SPREAD-AS-UNCERTAINTY`, `FCHEM-DATA-CIRCULAR-TARGET`; G-DATA-98/-99), BD-166.03
  (`FCHEM-DATA-SPLIT-CUTS-GROUP`; G-DATA-91), BD-166.04 (pre-seal holdout read, [U] `FCHEM-GYM-SEALED-READ`; §27.1);
  one acceptance item each. BD-166.06 drops the stale parent-body `bead` aside (archcheck residual: that parent value
  only) and its close-out line gains `crate`/`inputs`. Round 3's G-DATA-93 (b), T-FACTS cap, KILL-DATA-02 and
  OPEN-OWN-10 arms stand; Inputs-vs-edges check clean.
- BD-167 (9 children): BD-167.08 drops the stale parent-body `bead` aside (archcheck residual: that parent value only)
  and gains `crate` and `inputs` values; BD-167.09's summary line lists the full §56.0 field set. Round 3's stochastic
  fixture, `crate:fchem-cli` on .05, the four verified properties and G-DATA-10/-11 arms stand; deepscan's
  `FCHEM-ADMIT-1` hit is the policy name `P-FCHEM-ADMIT-1`, not a refusal; Inputs-vs-edges check clean.
- BD-152 (11 children): D1P-031 (§37.2 now names `data/journeys/j-a-02/` and `j-b-05/`): BD-152.10's [U] directory
  names now cite §37.2. D1P-005 (§36.5's refusal owners): `FCHEM-PROT-NOT-EQUILIBRATED` stays tested in .03 and .07;
  D1P-062 touches FW-38 only. Failure rows with no test naming the code: .06 (`FCHEM-DUR-SERVICE-LIFE` for a radiant
  dose or cycle count mapped to field or use time, §9.7), .08 (`FCHEM-PROT-KERNEL-CLOSED` on the eighth-kernel arm)
  and .10 (`FCHEM-DATA-AXES-MISSING`, `FCHEM-PROT-NO-PHYSICS` in the e2e test) now assert them, one acceptance item
  each; .10 drops the stale parent-`bead` aside (archcheck's only residual is that superseded value); .11's close-out
  summary line lists the full §56.0 field set. .01-.05, .07, .09 unchanged: round 3's coverage rows stand.
- BD-311 (11 children): .10's parent-ref gloss (`bead` = `BD-311` (here the child's own ref)) now reads `bead` =
  `"BD-311.10"`. Its field list moved from Purpose into the e2e section, which had named no field, with `budget`
  subfields (archcheck clean). .07's e2e line, which lacked ten fields, now lists all fifteen (its acceptance item 4
  already required them). .01's vague "default above" now names the non-zero-exit default. Its
  missing/stale/tampered-receipt failure row, which no test named, gains a unit test; .10's copy of that row points
  to it. Acceptance items: .01, .10. .02-.06, .08, .09, .11 unchanged: the partition, the per-task metrics, the PD-149
  and PD-265 arms (defect in `outcome`, `refusal` null), G-PORT-100 and the seeded properties recheck against
  §54.0 rule 6 and §54.15 as R3 left them.
- BD-153 (12 children): D1P-031 needs nothing here (BD-153 reads §37.2's `data/journeys/j-b-01-network/`). BD-153.11's
  failure row (`FCHEM-RUNG-PLATEAU-PREMISE` on a journey recipe) had no test: its e2e gains a planted-recipe refusal
  case (no bracket value, the deciding Tg measurement named, §15.3), one acceptance item, and drops the stale
  parent-`bead` aside (archcheck's only residual is that superseded value). .12's close-out summary line lists the
  full §56.0 field set. .01-.10 unchanged: round 3's stochastic sizing, AR(1) fixture and log fields stand.
- BD-460, BD-157, BD-458 (addendum, after the coordinator's deepscan hints): failure-row codes now named by tests.
  BD-460.05's unlabelled-robustness unit test names `FCHEM-CLM-AMBIGUITY-UNDECLARED` and BD-460.06's e2e checks it by
  exact code (one acceptance item); BD-157.04's planted-attack test names the K-OBS clause codes
  `FCHEM-CLM-SEAL-AFTER-ACQUISITION` / `FCHEM-CLM-NONCE-PRESEAL` in cause metadata (parent Done-when), and BD-157.07's
  e2e checks path (a) `[850]` and path (d) `FCHEM-CLM-NO-ACQUISITION-COMMITMENT` / `FCHEM-GYM-ACQUISITION-UNWITNESSED`
  by exact code, with `crate`/`inputs` values (one acceptance item); BD-458.02 gains a memorizing-predictor test
  refusing `FCHEM-CLM-EXPOSED-BENCHMARK` and BD-458.07's e2e checks that code on the `Public` run, with an `inputs`
  value (one acceptance item each). BD-157.02's rows defer their codes to BD-157.04, which tests them; BD-458.05 names
  BD-458.04 as an explicit non-build input (left as settled).
- BD-154 (9 children): D1 confirmed one question's default only (no plan edit touching a child). BD-154.08's failure
  row (`FCHEM-GYM-NO-PREANALYSIS` on the unsealed scoring attempt of its step 3) was never asserted: the e2e schema
  check now names it (one acceptance item); the stale parent-`bead` aside is dropped (archcheck's only residual is
  that superseded value). .09's close-out summary line lists the full §56.0 field set. .01-.07 unchanged: round 3's
  NULL-R partition, sealed-plan and gate-arm rows stand.
- BD-172 (13 children): D1P-031 (§37.2 now names `data/journeys/j-b-05/`) was verified only, and BD-172.01 still
  declared the journey in its [U] default `j-b-05-exposure/`, against the plan; it now uses §37.2's directory, with a
  superseding acceptance item for item 1's directory clause. .11 drops the stale parent-`bead` aside; .13's quoted
  Done-when is rewrapped to 118 columns (wording only). D1P-065 (rejected) needs nothing. Other children unchanged:
  round 3's binding, refusal-by-name, golden-case and §9.7 tests stand; their "as above" pointers are in-child.
- BD-155 (7 children): D1 confirmed one question's default only. `FCHEM-GYM-NO-PREANALYSIS` (failure row "Unsealed
  or modified K1 design") was tested in .01 but never asserted where .04 and .06 list it: .04's seal planted arm and
  .06's run (a seal check on a modified-design copy, BD-155.01's check) now log it by name, one acceptance item each;
  .06 drops the stale parent-`bead` aside (archcheck's only residual is that superseded value). .01-.03, .05, .07
  unchanged: round 3's sizing, disjoint-pair and E036 rows stand.
- BD-159 (11 children): D1P-029 (Reject; no BD-159 change) checked. BD-159.05's failure row
  `FCHEM-CLM-MONITOR-UNREGISTERED` had no test naming it: the ED-03 unit tests now quote G-CLM-07 (b) ("refuses
  `FCHEM-CLM-MONITOR-UNREGISTERED` or fails its false-alarm bound") and assert the code for full-`α` reuse (PD-497),
  one acceptance item. .09 drops the stale parent-`bead` aside (archcheck's only residual is that superseded value).
  Other children unchanged: round 3's .11 monitor, OPEN-CLM-80 defaults and .10's full close-out field set stand.
- BD-500 (8 children): D1 confirmed one question's default only. Failure-row codes never named by a test: .01
  (`FCHEM-NUM-NONFINITE` for NaN and Inf), .02 (`FCHEM-CLM-ERROR-TARGET-MISMATCH` on the Fdr/Fdx refusal) and .07
  (both refusal arms in the schema check) now name them, one acceptance item each. The e2e lines of .01-.06 said
  "with the §56.0 fields" without the list and now give all 15; .07 drops the stale parent-`bead` aside (archcheck's
  only residual is that superseded value); .08's close-out summary line lists the full set. `FCHEM-ADMIT-1` in .08 is
  the policy name `P-FCHEM-ADMIT-1`, not a refusal. Round 3's G-CLM-80 arms and simulation sizing stand.
- BD-160 (9 children): D1P-035 added `crate:fchem-vv` to the container (present): BD-160.07's [U] "the parent carries
  no `crate:fchem-vv` label" now states it. .08 drops the stale parent-`bead` aside (archcheck's only residual is that
  superseded value). Wording only. Other children unchanged: round 3's field lists, draw-commitment, α-debit and
  regression-arm checks stand; deepscan clean.
- BD-168 (12 children): D1 confirmed one question's default only. .06's failure row lists the `fchemd` denial
  `FCHEM-SUB-PRINCIPAL-DENIED` with no test: a unit test now sends the unauthorised request to `fchemd`'s principal
  check (one acceptance item). .11 drops the stale parent-`bead` aside (archcheck's only residual is that superseded
  value); .12's close-out summary line lists the full §56.0 field set. .01-.05, .07-.10 unchanged: round 3's
  transport-parity and capability rows stand.
- BD-354 (9 children): D1 confirmed one question's default only. .08 drops the stale parent-`bead` aside (wording
  only; archcheck's only residual is that superseded value). The rest unchanged: deepscan finds no untested failure
  row or missing log field, and round 3's state-machine rows stand.
- BD-188 (10 children): D1P-026 (§56.4 BD-119 now gives BD-119 "minimal harmonic bonds/angles and Ryckaert–Bellemans
  torsions for the UA chain; general all-atom bonded terms and electrostatics stay in BD-188") was not carried:
  BD-188.01's Inputs now state that split (extend BD-119's types [U], never a second copy) and it gains a UA-chain
  regression test (bit-identical bonded energies and forces before and after), with one acceptance item. .10's
  close-out summary line lists the full §56.0 field set and its quoted Done-when is rewrapped to 118 columns.
  .02-.09 unchanged: round 3's field sets, stochastic sizing and BD-119.09 fixtures stand.
- BD-503 (8 children): D1P-035 added `crate:fchem-vv` to the container (present): BD-503.06's [U] "the parent carries
  no `crate:fchem-vv` label" now states it. D1P-031: §37.2 now lists `data/journeys/j-b-04/`, so BD-503.07's purpose,
  step 1 [U] and Files "(default above)" cite it; .07 also drops the stale parent-`bead` aside (archcheck's only
  residual is that superseded value). Wording only. Other children unchanged: round 3's ADR-081 and STOP defaults
  stand.
- BD-506 (8 children): D1P-044 (CGR-80 FPR counts) touches FW-05 only and confirms BD-506's identifiability defaults;
  D1P-065 is a Reject. .07 drops the stale parent-`bead` aside (archcheck's only residual is that superseded value);
  .08's close-out summary line lists the full §56.0 field set. Wording only. Other children unchanged: round 3's
  `CONTRACT.md` ownership in .06 and the confusion-edge default stand.
- BD-189 (10 children): D1P-065 (rejected) needs nothing. .10's close-out summary line lists the full §56.0 field set
  and its quoted Done-when is rewrapped to 118 columns (wording only). .01-.09 unchanged: round 3's field sets, capped
  RULE 1.1 runs, C1/C2 receipts and no-runner form stand.
- BD-174 (11 children): D1P-038 names BD-174 only as setting FW-01's scope (no child change). .10 drops the stale
  parent-`bead` aside; .11's close-out summary line lists the full §56.0 field set. .01-.09 unchanged: round 3's
  coverage rows and the §54.0 rule 7 proposal stand.
- BD-400 (13 children): §47.3 residue: BD-400.11 step 3 ("attributed and review-attested, never an authenticated
  signature") and .13's gloss on the container's "Signed `§54.9` record" now follow the rewritten §47.3 (cooperative-
  default content-addressed attestation carrying author, reviewer and rationale, refused without them; the "until
  OPEN-OWN-100's ruling" clause kept; signer and reviewer requirements kept); .11 gains the attestation-field refusal
  check, its failure row and one acceptance item. D1P-031: .12's fixture note cites §37.2's `data/journeys/j-a-02/`
  (the §37.2 row names BD-400); .12 also drops the stale parent-`bead` aside (archcheck's only residual is that
  superseded value). D1P-039 (§54.9 M3/M4 recorder rule) and D1P-059 (§9.3.1, §16.8, §20.4, §23.3 for FW-27..29)
  change no BD-400 child: .02 already holds ≥ 3 holds × ≥ 2 size fractions for PROT-DSC-60's M2 card and .11 records
  only BD-400's own row. Other children unchanged: round 3's axes, panel, slots and fixtures stand.
- BD-501 (10 children): D1P-035 added the container's `crate:fchem-cli` label (present; no child change). Failure
  rows never asserted: .04 (`FCHEM-GYM-PSEUDOREPLICATION` for power at a stratum below the randomization stratum,
  through BD-501.03's check, its existing dependency) and .09 (both refusal arms in the schema check) now name them,
  one acceptance item each; .09 drops the stale parent-`bead` aside (archcheck's only residual is that superseded
  value). The rest unchanged: round 3's ED-22 power references and split-plot strata stand.
- BD-156 (8 children): D1P-035's container label `crate:fchem-cli` is present (no child change). .07's schema check
  now asserts the pre-seal ingest arm's `FCHEM-GYM-PRESEAL-INGEST` (never the alias `FCHEM-REF-850`; one acceptance
  item) and drops the stale parent-`bead` aside (archcheck's only residual is that superseded value). .04's
  `FCHEM-CLM-SEAL-AFTER-ACQUISITION` row is BD-157's (`G-GYM-09`), so it stays untested here; the rest unchanged.
- BD-400 (addendum): correcting the line above: D1P-059 changed §23.3's PROT-DSC-60 panel from ≥ 2 to "≥ 3 capsule
  size fractions (≥ 2 fitted after holding one out; beads D1)", and BD-400.02 still wrote ≥ 2: its card step, plan
  quote and unit test (a two-fraction copy is now refused too) follow §23.3, with one superseding acceptance item.
- BD-459 (8 children): D1P-057 (FW-22's `FCHEM-CLM-ENDPOINT-SCOPE` and shared analysis digest) touches FW-22.03
  only; BD-459's children already cite that code. Failure rows never asserted by name: .04 (component query under
  the endpoint receipt), .06 (G-CLM-72's PD-172 planted arm) and .07 (component reuse and the unmasked
  `FCHEM-WK-NOT-ADMITTED`) now assert them, one acceptance item each. The e2e lines of .01-.06 said "with the §56.0
  fields" without the list and now give all 15; .07 drops the stale parent-`bead` aside (archcheck's only residual is
  that superseded value); .08's close-out summary line lists the full set. `FCHEM-ADMIT`/`-ADMIT-1` hits are the
  policy name `P-FCHEM-ADMIT-1`. Round 3's GR-0 unit tests and Determinism-class rows stand.
- BD-175 (10 children): D1P-039 (§54.9: "the M4 exit assembler in §56.6 row 10 records its month-24
  graduation/shelving entry in BD-175's table") was not carried: BD-175.07 quoted §54.9 in its pre-D1 wording; it now
  quotes the live text and says the FW-10 assembler writes those entries, this child none. D1P-062 names BD-175's
  table only as FW-38's input (no change). Failure rows untested by name now tested, one acceptance item each: .02
  (the row states `FCHEM-RUNG-BUDGET` for an over-cap pathway, chains only inside a campaign envelope), .05
  (`FCHEM-RUNG-MLIP-OOD`), .06 (`FCHEM-SUB-CAMPAIGN-UNAPPROVED` for an executed campaign before OPEN-OWN-02). .01
  drops the stale parent-`bead` aside; .10's close-out summary line lists the full §56.0 field set. .03, .04, .08,
  .09 unchanged: round 3's §18.2 rows, lane rows and module-state checks stand.
- BD-170 (11 children): D1P-031's "Confirm ... `BD-170` ... use these exact directory paths" was verified only:
  BD-170.01 still declared the [U] default `data/journeys/j-a-03-foam-body/`; it now declares §37.2's
  `data/journeys/j-a-03/`, with one acceptance item superseding item 1's directory default. .02-.08 Files name that
  directory (wording only); .09 drops the stale parent-`bead` aside (archcheck's only residual is that superseded
  value). .10-.11 unchanged: round 3's effusivity and Prony inputs stand.
- BD-171 (11 children): as BD-170: BD-171.01 now declares §37.2's `data/journeys/j-b-04/` instead of the [U] default
  `data/journeys/j-b-04-coating-screen/` (D1P-031), with one acceptance item superseding item 1's directory default;
  .02-.06 and .08 Files name that directory (wording only); .09 drops the stale parent-`bead` aside (archcheck's only
  residual is that superseded value). .07, .10-.11 unchanged: round 3's OPEN-GYM-09 and coverage rows stand.
- BD-187 (8 children): D1P-030 (§56.0 rule 3 now has the first consuming bead register shared L1 codes, naming
  `FCHEM-DUR-CHEMICAL-SET` in BD-187) was not carried: BD-187.04's [U] "no earlier bead names the change" now quotes
  rule 3, registers the code (reused if an earlier bead did) and gains a registration test plus one acceptance item.
  D1P-032's text in .06 was not verbatim ("(beads D1 / D1P-032)" inside the §5 L913 quote) and had lines over 118:
  fixed. .03's `FCHEM-PROT-STRAIN-DOMAIN` failure row gains a unit test and one acceptance item. .07 drops the stale
  parent-`bead` aside; .08's close-out summary line lists the full §56.0 field set. D1P-031, -035 (label present) and
  -043 (FW-04) need nothing here. .01, .02, .05 unchanged: round 3's card, guards and branch-form record stand.
- BD-177 (9 children): D1P-035's `crate:xtask` container label is present (no child change). .08 drops the stale
  parent-`bead` aside; .09's close-out summary line lists the full §56.0 field set. "`FCHEM-PROT` refusals" in .06
  and .09 is §40.5's KILL-GYM-06 family term, not a code. Others unchanged: round 3's `policy` fix stands.
- BD-191 (11 children): D1P-035 accepted P-B-01 and added `crate:fchem-admit` and `crate:fchem-ledger` to the
  container (present), but BD-191.09 still held P-B-01's interim default ("the parent's crate labels do not include
  ..."; the guard is BD-157's existing isolation): it now delivers the archive Design item in those crates (the
  production-store and `KILL-CLM-02` guards keyed on the recorded policy fingerprint, or BD-157's where it already
  enforces one; which crate holds each guard [U]), carries both labels (P-B-01 asked for them on .09 too), with one
  superseding acceptance item. .10 drops the stale parent-`bead` aside (archcheck's only residual is that superseded
  value). .01's "listed above" points inside the child; .08's `FCHEM-ADMIT-1` hit is the policy `P-FCHEM-ADMIT-1`.
  Other children unchanged: round 3's PD-549 arm and card keys stand.
- BD-352 (8 children): D1P-051 changed §50.2 G-RUNG-50's "mass closes" to "mass closes to 1e-12 relative on
  computed fixtures and dissipation ≥ 0 once transport is coupled (PD-622 ...; beads D1)": BD-352.05's mass-closure
  check had no bound and now asserts 1e-12 relative (one acceptance item); .06's out-of-scope note quotes the new
  dissipation clause (PD-622 is FW-16's stage-2 arm) and cites .05 for the closure clause (wording only). .07 drops
  the stale parent-`bead` aside (archcheck's only residual is that superseded value). Other children unchanged: round
  3's ADR-054 quote, §16.7 ceilings and INV-RUNG-51 declarations stand.
- BD-400 (addendum 2): D1P-039's §54.9 sentence (the M4 exit assembler in §56.6 row 10 records an M2 or M3 module's
  month-24 graduation/shelving entry) was not carried: BD-400.11 step 2 now quotes it (wording only; a second R4
  write on .11).
- BD-403 (12 children): §47.3 residue: BD-403.10 step 3 ("an attributed, content-addressed record, never an
  authenticated signature") and .12's gloss on "Signed `§54.9` record" now follow the rewritten §47.3 (as BD-400);
  .10 gains a unit test and failure row rejecting a record without author, reviewer or rationale (one acceptance
  item). D1P-039: .10 step 2 quotes §54.9's new month-24 recorder sentence (the M4 exit assembler, §56.6 row 10).
  .11 drops the stale parent-`bead` aside (archcheck's only residual is that superseded value). Other children
  unchanged: round 3's §39.2 field lists, counterface and bloom defaults stand.
- BD-169 (addendum): BD-169.01's Files line still used the [U] default `data/journeys/j-a-02-recharge/`, while
  §37.2 now names `data/journeys/j-a-02/` (D1P-031; found by lane D). It now names §37.2's directory, and one appended
  acceptance item supersedes item 1's [U] directory name.
- BD-302 (12 children): D1P-035's container labels are present (no child change). Every child logged `policy` as
  "the policy version in force"; it now reads the admission policy fingerprint in force (§7.2 A10; §56.0's example
  `"policy":"v1"`), or null when nothing is admitted, per round 3's partition rule, with a superseding acceptance
  item for each child's round-3 item 4. .11 logged `bead = "BD-302"` with a gloss: now its own ref (superseding
  item for item 2), and its e2e section lists the fifteen fields; archcheck stays clean. Round 3's GF-40/41/76/77
  setups, BD-350 input and OPEN-OWN-40 check stand.
- BD-303 (9 children): D1P-030 (§56.0 rule 3: BD-148 registers the shared cellular `SlotSpec`s) is consistent with
  .05, which records consumer links per BD-148's state (no change). All nine children: `policy` read as the admission
  policy fingerprint in force, or null (as BD-302), with a superseding item for each round-3 item 4; prose lines over
  118 columns rewrapped in .02-.09. .08 logged `bead` = `BD-303` with a gloss: now its own ref, and its e2e section
  lists the fifteen fields; archcheck stays clean. Round 3's CO2-formula fix and its proposal stand.
- BD-304 (6 children): D1P-030 (§56.0 rule 3 names `initial_water` in BD-304 among the shared L1 entries the first
  consuming bead registers) was not carried: BD-304.04 still said no bead names the registration; it now quotes rule
  3, with one acceptance item. .05's step 2 adds the three §39.4 refusal cases but its Tests named none, and two codes
  (`FCHEM-RUNG-PROCESS-RATE-FORM`, `FCHEM-RUNG-TRANSPORT-KINEMATICS`) were untested anywhere: its e2e now names all
  three with their codes (one acceptance item), lists the fifteen fields and logs its own `bead` (gloss dropped).
  All six: `policy` read as the admission policy fingerprint or null (as BD-302), superseding each item 4. D1P-035's
  `crate:fchem-claim` label is present. Round 3's `WaterView` proposal stands.
- BD-305 (8 children): D1P-031 needs nothing: every child uses §37.2's `data/journeys/j-a-rise/` (J-A-03's process
  stage, BD-305; beads R1). .06 logged `bead` = `BD-305` with a gloss: now its own ref; its e2e field values lacked
  `ts`, `run`, `git_rev` and `outcome`, now listed; archcheck stays clean. Others unchanged: round 3's NS-40, §31.6
  recipe and INV-WEDGE-03 superseding item stand.
- BD-309 (9 children): D1P-057 (FW-23 reuses BD-309's paired-budget check) and D1P-058 (FW-24 Opens-on) touch FW
  rows only (no child change). .05 logged `bead` = `BD-309` with a gloss: now its own ref (wording only); archcheck
  stays clean. Others unchanged: round 3's `policy` superseding item and its §29.6 proposal stand.
- BD-310 (4 children): unchanged: D1P-036 (accepted with correction, no plan edit) confirms the child defaults stand
  and routes §28A.3's extension-path records past M2, which .04 already lists as out of scope; .01 and .02 list all
  fifteen §56.0 fields with `policy` null and print the failing lane and rule; their "default above" is in-child.
- BD-180 (11 children): D1P-046 confirms BD-180's M2 candidate-source listing default and touches FW-08/FW-09 only
  (no child change). Prose lines over 118 columns rewrapped in .05 and .11 (wording only). Others unchanged: round
  3's G-WEDGE-02, §54.0 rule 6 and §54.4 checks stand.

## Proposals

None. Every change this round is supported by the plan's live text and went into the children directly (lanes A to
D and cc_p6 each report none).

## Questions

- Q: BD-165 (lane A): DR-X2-07 (plan L8036: the Prony reference "cannot serve as a TTS anchor") names no refusal code;
  BD-165.04's failure row gives `FCHEM-DATA-AXES-MISSING`. Is that the code, or `FCHEM-PROT-TTS-INVALID` ("TTS
  invalid for the data")? Default used: the row's `FCHEM-DATA-AXES-MISSING`, marked [U] in BD-165.04's test.
- Q: BD-302, BD-303, BD-304 (lane C): round 3 wrote the `policy` log field as "the policy version in force", while
  §56.0 shows only an illustrative `"policy":"v1"`, and round 3's partition rule (and BD-305.06, BD-309.05) reads it
  as the admission policy fingerprint (§7.2 A10) or null. Default used: the fingerprint-or-null reading in all 27
  children, each with an appended item superseding its round-3 item 4.
- Q: BD-188.01 (lane C): D1P-026 gives BD-119 the UA-chain bonded forms and BD-188 the general all-atom terms, but not
  whether BD-188 extends BD-119's bonded types or adds its own. Default used: extend BD-119's types, never a second
  copy of its UA-chain forms, with a bit-identical UA-chain regression test.

## Process notes

- Work split: cc_p6 polished the six pilots and ten named families (BD-152 to BD-156, BD-168, BD-354, BD-459,
  BD-500, BD-501); four forked lanes took the rest, at most two at once: A (13 unnamed), B (14 unnamed), then C (14
  named) and D (10 named), each started when a slot freed. Named families were touched only after
  `D1_PROPOSALS_INTEGRATION_agy_i1.md` ended with its PASS line.
- The main R4 delta on the 40 named families: agy_i1's "Confirm ..." br items were often verified only, so children
  kept text that D1's accepted plan edits had changed. Carried now: D1P-011, -012, -013/-014/-018 (§41.5), -015,
  -016, -017, -019, -026, -027, -030, -031 (§37.2 journey directories), -032, -035, -039, -051 and -059.
- Recurring fixes across the partition: the stale parent-`bead` aside, and the "(here the child's own ref)" gloss,
  dropped from the e2e children; "with the §56.0 fields" expanded to all 15 fields; close-out summary lines given the
  full set; failure-row codes that no test named now asserted, each with one appended acceptance item; §47.3 residue
  aligned to the rewritten rule (kept where the live §47.3's own "until OPEN-OWN-100's ruling" clause qualifies it).
- Tool faults found and fixed mid-round, before anything bad reached br: `reflow.py` split a long `# ` title line
  (BD-020.03's .new copy, restored; reflow now skips headings) and moved `> ` blockquote markers to line ends (lane
  C, BD-188.10's .new copy; reflow now wraps quotes as quotes). The closing scans find no broken title line and no
  displaced quote marker in any partition child.
- Graph changes: one new edge, BD-130.05 -> BD-088.06 (the producer of the CGR-05 tolerance row, a child of
  BD-130's direct dependency BD-088; D1P-019), with BD-130's Decomposition cell updated; two labels added to
  BD-191.09 (lane D, D1P-035). No new children, no plan-bead or container Done-when change. The container edits are
  fc-bd-035-vuc's Decomposition sentence (§56.0 rule 2, D1P-012) and fc-bd-130-zkt7's Depends-on cell.
- Children written twice this round carry two R4 notes lines: BD-039.01, BD-130.05, BD-157.07, BD-169.09,
  BD-400.11, BD-458.02, BD-458.07, BD-460.06. BD-035.03's acceptance item 1 is superseded by its appended R4 item,
  which names it.
- BD-169 is lane B's family; lane D found that BD-169.01 still used a pre-D1P-031 directory, fixed by cc_p6 in an
  addendum line. BD-400 and BD-460 also carry addendum lines from their lanes.

## Checks

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: VERIFY OK (258
  plan beads, 693 edges; 3052 issues).
- `lint` and `lint --decomposed`: 258 of 258 pass; hierarchy 2704 children, 0 with problems.
- `br dep cycles --json`: 0 cycles.
- Drop-nothing (`contain_missing` against each archive, all 67 families): 28 clean; the other 39 lack only their own
  superseded parent `bead` value (`bead = "BD-NNN"` or `bead: "BD-NNN"`), removed with the stale aside; no other
  token is missing.
- Partition scans over all 630 children: 0 unqualified §47.3 readings, 0 broken title lines, 0 stale `bead` asides,
  0 displaced quote markers, 0 `policy` values other than the fingerprint or null. Prose-lint residue, left as is:
  BD-004.01 and BD-004.05 keep odd-backtick lines whose spans would pass 118 columns if joined; BD-020.03's title is
  its br title; BD-302.11's acceptance item 2 keeps the parent value, superseded by an appended item.
- 242 of the 630 children changed this round (each with an `R4 cc_p6:` notes line); 67 of 67 families logged.

PASS BEADS R4 cc_p6 DONE
