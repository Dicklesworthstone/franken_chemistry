# Beads round 2 (polishing): cc_p2

## Partition

`planning/beads/partitions/R2_cc_p2.txt`: 47 M1 beads in §56.4 table order (BD-401 … BD-142), written in round 1
by cc_b3. `planning/beads/R2_PENDING_FIXES.md` lists no pending fix for this partition (its fixes are BD-093 for
cc_p1, BD-160 for cc_p3 and BD-551 for agy_p1).

- Slice A, rows 01–16 (BD-401 … BD-610): cc_p2 directly.
- Slice B, rows 17–32 (BD-123 … BD-132): one cc_p2 subagent; lead-checked by cc_p2.
- Slice C, rows 33–47 (BD-133 … BD-142): one cc_p2 subagent; lead-checked by cc_p2.
- At most two subagents ran at once; none was started after the lead note on usage limits.

Writes used only the brief's allowed commands: `br update --description-file`, `--add-acceptance` (one per call)
and `--append-notes "R2 cc_p2: ..."`. No priority or label change was needed. No issue was created, closed,
reopened or deleted; no edge, title, BD prefix or `external_ref` changed; the plan was not edited; `--force` was
never passed; no file was deleted. Every bead's Done-when stays verbatim and equal to acceptance item 1. A stale
acceptance item was never rewritten: a superseding or clarifying item was appended and the item is listed under
Questions.

## Bead log (table order)

01. BD-401 (`fc-bd-401-tly`) [slice A]: repaired R1-fix residue (BD-182 input and out-of-scope lines, overlong); WEDGE-1A and data/journeys/wedge-1a-tg-coupon/ now named (R1P-077; stale [U] removed); e2e uses a bead-owned fixture in that schema (BD-133 is a descendant) and never scores the sealed MVC-0 holdout; crates_exercised rule corrected to 14 days of crate creation (§56.0 rule 3); G-RUNG-63 source-statistics arm stated; +2 acceptance items
02. BD-114 (`fc-bd-114-45p`) [slice A]: Joback T_m/ΔH_f screens carried into purpose, scope and e2e (Done-when and §14.1 now name them; R1P-110); homopolymer-on-network refusal got a unit test and a planted arm (R1P-078); stale wedge-1A [U] removed (WEDGE-1A named, R1P-077); e2e on a bead-owned fixture (BD-133 descends), no score on the sealed holdout; crates_exercised rule corrected to 14 days of crate creation; R1-fix residue rewrapped; +3 acceptance items
03. BD-350 (`fc-bd-350-uth`) [slice A]: e2e section rewritten as one statement of the Done-when fixture SlotClaim with plateau semantics (bead-owned fixture in the j-b-01-network schema; BD-116 reruns), removing the appended R1P-079 sentence and the old claim that the test logs the real plateau bracket; BD-450 removed from "Transitively" (not an ancestor); stale OPEN [U] on the network provider resolved; acceptance already covers the fixture (item 12)
04. BD-116 (`fc-bd-116-g1o`) [slice A]: plateau-premise design and unit tests aligned with the R1P-080 Done-when (margin declared by card or query; undeclared margin refuses; method-keyed measured band only; transition regime and two-phase seed rule from §15.3); rational CG0-11 fixture line and in-scope line rewrapped (R1-fix residue); the R1P-033 sentence split out and corrected (BD-450 is an ancestor; the rerun waits on BD-117 G-RUNG-06, which is not); crates_exercised rule corrected to 14 days of crate creation; +2 acceptance items
05. BD-117 (`fc-bd-117-r78`) [slice A]: e2e rewritten as one statement (fixture Rank-slot provider on J-B-01 inputs, full §56.0 field list, BD-136 rerun on BD-116 beside BD-450 GrantSet), removing the appended R1P-081 residue; canonical-realization (R1P-083) and NULL-2/NULL-R staging lines rewrapped; stale OPEN [U] on the e2e provider resolved; the unstated seal-after-outcome-access code kept [U] with its fail-closed default (Q-A-1); crates_exercised rule stated; +1 acceptance item
06. BD-118 (`fc-bd-118-bam`) [slice A]: repaired the broken receipt-coverage sentence left by the R1 fix pass; withheld form stated as the explicit Withheld(missing_receipts) of §50.2; post-receipt arm and evidence corrected from "G-WK-07 receipt" to all four receipts (G-WK-07, G-WK-05/100, G-WK-06) and deferred to BD-142 (BD-110 not an ancestor); BD-081 (cancel receipts) added to the inputs; overlong OPEN line rewrapped; +2 acceptance items (item 4 superseded; Q-A-2)
07. BD-119 (`fc-bd-119-cnj`) [slice A]: overlong OPEN-RUNG-17 default (R1P-039 insert) rewrapped and tied to the test scope (unit and liveness on small fixtures; no production density run); probe JSON-lines now follow the §56.0 non-journey rule (journey null, stage names the fixture) instead of "stage null [U]"; +1 acceptance item
08. BD-402 (`fc-bd-402-oqq`) [slice A]: epistemic rule restated exactly as the restored §17.1 rule (CG2-61 and CG3-60; the M1 pilot density is a G-RUNG-07 gate receipt, never admitted; R1P-085) instead of "passed its arms"; PD-545 (Hastings ratio) carried into design, unit test and acceptance; three overlong R1-fix inserts rewrapped; pilot log fields follow the §56.0 non-journey rule; +2 acceptance items
09. BD-120 (`fc-bd-120-h2g`) [slice A]: OPEN-RUNG-17 confirmation made step 0 of the run with its fail-closed default (an unconfirmed OPEN-RUNG-17 means no run, and the Done-when has no closing form for it: proposal P-A-1); PD-546 got a harness test and an acceptance item; w7-reference.toml line (R1P-086) and OPEN line rewrapped; log fields follow the §56.0 non-journey rule; +2 acceptance items
10. BD-451 (`fc-bd-451-gpa`) [slice A]: e2e rewritten as one statement (fixture scoring model on J-B-01 inputs because BD-116 is not an ancestor; live-network run recorded at BD-142), removing the appended R1P-087 sentence; stale OPEN [U] on the shortlist provider resolved; crates_exercised rule stated; acceptance item 10 already covers the fixture model
11. BD-452 (`fc-bd-452-bqw`) [slice A]: FCHEM-CLM-UNIT-SENSITIVITY (now in §29.6 and App. K) carried into design, unit test and acceptance, replacing the stale "no code [U]" default; stale OPEN [U] lines resolved; e2e rewritten around the Done-when direct drive on j-a-01-touch ingredient inputs (BD-130 does not descend) with the BD-142 record, removing the appended R1P-088 sentence; "### Unit" heading normalized; +1 acceptance item
12. BD-121 (`fc-bd-121-j4i`) [slice A]: the two new Done-when fixture cases (missing uncertainty; honest agreeing pair; R1P-089) added to scope, unit tests and the gate table; tool home fchem-packs carried into the budget (stale [U home] removed) and fixture composition no longer [U]; OPEN-DATA-750 lines rewrapped; a binary-level integration test with §56.0 non-journey log fields stated; +2 acceptance items
13. BD-554 (`fc-bd-554-afx`) [slice A]: e2e restated as the Done-when recipe-fixture integration test (journey null, stage names illustrative-visco-pcm-b; BD-170 reruns in J-A-03 at M2) instead of journey J-A-03; overlong R1-fix inserts (shared calibration with the BD-142 adoption, R1P-090; recipe directory) rewrapped; stale OPEN [U] on the data directory resolved; +2 acceptance items (item 11 superseded; Q-A-3)
14. BD-555 (`fc-bd-555-r02`) [slice A]: e2e restated as one statement of the Done-when fixture manifest in the MVC-0 Tg slice shape over BD-039 (BD-125 reruns on the sealed manifest), with §56.0 non-journey log fields, removing the appended R1P-091 sentence and the "[U for values]" journey/stage; BD-039 input line rewrapped with its row facts; stale OPEN [U] resolved; +1 acceptance item
15. BD-122 (`fc-bd-122-qdp`) [slice A]: PD-547 and the registered seeded audit sample (R1P-092) carried into a unit test and an acceptance item; the stale "default until BD-039 lands" removed (BD-039 is an ancestor through BD-555 since R1P-091) and the closing audit tied to the real Tg corpus; four overlong R1-fix inserts rewrapped; log fields follow the §56.0 non-journey rule; +1 acceptance item
16. BD-610 (`fc-bd-610-wug`) [slice A]: propagation stated once from §54.0 rule 7 (science edges and dataset->record links only, never policy or resource; R1P-093), replacing the appended sentence and the stale "policy edge not reached under the default"; dataset->record unit test added; Home, resolved-OPEN and log-field inserts rewrapped; local defaults separated; +1 acceptance item
17. BD-123 (`fc-bd-123-9lu`) [slice B]: scope tuple and three status fields (§54.0 rule 7) on the branch record; K1 kill record left to BD-193 (KILL-RUNG-01, KILL-DATA-04 only on its trigger); G-VV-101 arms as §50.3 states; OPEN-OWN-06 ED-16 ceiling; e2e log fields; +2 acceptance (one clarifies item 5, Q-B-1)
18. BD-124 (`fc-bd-124-5pv`) [slice B]: matched-item definition and PD-548 from the current G-DATA-18 row (stale [U] OPEN line replaced); month-2 audit source stated (BD-560 not an ancestor, unaudited items excluded); status fields without relying on non-ancestor BD-610; e2e log fields with journey null; G-DATA-14 fixture set per BD-121 row; +2 acceptance
19. BD-126 (`fc-bd-126-7ww`) [slice B]: fix-pass residue merged (G-ID-04 lint reads declared §8.4 fields, not a MeasurementModel type; one refusal-form statement, wrapped); ER-V-use failure row now FCHEM-CLM-UNSTATED-UNCERTAINTY (A6); codes in unit tests; e2e log fields with journey null; +2 acceptance (one clarifies stale item 4, Q-B-2)
20. BD-453 (`fc-bd-453-piz`) [slice B]: fix-pass residue repaired (broken scope sentence, stale see-P1 pointer, overlong e2e line); BD-126 input restated (its lint reads declared §8.4 fields, not this type); bracket arm row and FCHEM-CLM-UNSTATED-UNCERTAINTY at ER-V use; BD-557 listed as dependent; all §56.0 log fields and the rule-3 fixture fallback; +2 acceptance
21. BD-559 (`fc-bd-559-r1j`) [slice B]: stale BD-555-not-an-ancestor line removed (edge added in R1, R1P-098) and its input detailed; e2e reads a bead-owned MVC-0-schema fixture (sealed manifest is BD-125s, a dependent) with journey null and all §56.0 fields, replacing two [U]; arm (c) planted marked as derived from §50.1; +1 acceptance
22. BD-560 (`fc-bd-560-821`) [slice B]: stale P1 pointers removed (M1 latent-target refusal is now in the Done-when) and two overlong residue lines rewrapped; BD-456 marked a non-ancestor; M1 latent-target unit test and failure row (code [U], Q-B-3); all §56.0 log fields and the rule-3 fixture fallback; +1 acceptance
23. BD-125 (`fc-bd-125-6fz`) [slice B]: stale CG2-02-pass statements (purpose, unit checks, evidence, P1 pointer) aligned with the R1P-100 Done-when (fixtures sealed here, CG2-02 executed by BD-136); item 5 sourced from BD-073 (BD-123 not an ancestor); non-journey log fields; overlong line rewrapped; +1 acceptance clarifying item 7 (Q-B-4)
24. BD-557 (`fc-bd-557-413`) [slice B]: BD-453 input restated and wrapped (R1P-101 edge); BD-300 listed as dependent; e2e set to journey null with all §56.0 fields and the rule-3 bead-owned fixture default (two [U] resolved); FCHEM-DATA-RIGHTS-PURPOSE failure row; crates_exercised; +1 acceptance
25. BD-127 (`fc-bd-127-p62`) [slice B]: fix-pass residue in the e2e paragraph rewritten (journey J-A-01, cards from data/journeys/j-a-01-touch/ or a rule-3 fixture, all §56.0 fields, parity check as a journey-null gate check, crates_exercised); deferred G-DATA-05 arm with owner, date and acquisition; +2 acceptance
26. BD-556 (`fc-bd-556-dha`) [slice B]: stale passport statements and P1 pointer aligned with the R1P-103 Done-when (Downgraded on the view record here, passport form at BD-142 under G-GYM-15); overlong e2e residue rewrapped with all §56.0 fields and journey null; protocol-extension strip arm; +1 acceptance
27. BD-128 (`fc-bd-128-22d`) [slice B]: stale [U] on the ΔH tolerance (now <= 1e-9 relative on GF-02a, CGR-05) and on the fitter crate (fchem-protocol) replaced by the R1P-104 text; overlong residue lines rewrapped; e2e split into the journey-null Prony suite and the J-A-01 GF-02a extraction with all §56.0 fields and crates_exercised; +2 acceptance
28. BD-454 (`fc-bd-454-fmvl`) [slice B]: stale ProtocolCard-hash statements and P1 pointer aligned with the R1P-105 Done-when (digest exported here, verified on cards at BD-142); overlong residue rewrapped; BD-453 non-ancestor stated (operator held as a reference; fchem-specimen depends on fchem-registry, §44.1); all §56.0 log fields; +2 acceptance (one clarifies stale item 2, Q-B-5)
29. BD-129 (`fc-bd-129-xknn`) [slice B]: dangling see-Questions pointer replaced by the RankGrant path (PriorUse only until a G-RUNG-06 record; BD-136 reruns the GrantSet check with BD-117s record); FCHEM-RUNG-PLATEAU-PREMISE carried from BD-116; ts and run log fields; +1 acceptance
30. BD-130 (`fc-bd-130-zkt7`) [slice B]: R1P-107 residue merged (ledgers close within the CGR-05 registered tolerance; replay through BD-096s fchem-vv check, G-WK-06 record left to BD-110; stale [U] and P1 pointer removed, duplicate replay sentence folded); transitive inputs corrected (KILL-WK-03 projections are BD-016s and BD-082s, BD-008 is the probe); ts and run log fields; +1 acceptance
31. BD-131 (`fc-bd-131-zhte`) [slice B]: stale [U] reading of contract replaced by the R1P-108 Done-when definition; BD-100 input wrapped with its G-GYM-15 audit (PD-543); passport check and failure row; overlong residue rewrapped; ts and run log fields; +1 acceptance
32. BD-132 (`fc-bd-132-v9pc`) [slice B]: measured-master-curve wording aligned with the R1P-109 Done-when (single-Tg seed/synthetic fixture at M1, MVC-1 in M2); FCHEM-PROT-TWO-TG brought into scope with unit test, planted arm, failure row and log value (detector [U], Q-B-7); P2 pointer and overlong residue removed; G-WK-00 failure projection is BD-016s (BD-008 is the probe); +2 acceptance (one clarifies stale item 2, Q-B-6)
33. BD-133 (`fc-bd-133-7mtl`) [slice C]: row 7 text aligned to the Phase C §37.5 wording (TARGETs; fallback none, a miss blocks G-WEDGE-01) and rewrapped; BD-114 input now Joback T_m/dH_f plus benchmark TARGET; e2e names WEDGE-1A, data/journeys/wedge-1a-tg-coupon/ and all §56.0 fields; row 7 boundary unit test and failure row; +2 acceptance items
34. BD-134 (`fc-bd-134-3ny7`) [slice C]: fix-pass residue merged (duplicated frozen-settings sentence, unwrapped lines); G-RUNG-14 pass text now carries the frozen loss, margin and decision rule; BD-136 added as dependent; pre-analysis-plan and FD-19 confinement unit tests; frozen-rule planted arm; all §56.0 fields with journey null; +2 acceptance items
35. BD-351 (`fc-bd-351-g315`) [slice C]: stale [U] on the deformation-mode type replaced by §12.2 MechanicalMeasure.mode (Phase C §36.4) in inputs and OPEN; fix-pass unwrapped lines rewrapped; e2e names the bead-owned J-A-04 fixture (§56.0 rule 3) and all §56.0 fields; undeclared-strain admits-no-request unit test; +2 acceptance items
36. BD-186 (`fc-bd-186-o145`) [slice C]: chemical-part design and failure row aligned to the fixed §37.4 J-A-04 row (stale conflict caveat removed); acceptance item 6 still cites the old conflict, so a clarifying item was added (Q-C-1); fix-pass long lines rewrapped; e2e names its stage, the j-a-04 inputs and all §56.0 fields; BD-351 rerun item; +2 acceptance items
37. BD-135 (`fc-bd-135-qdmm`) [slice C]: background no longer calls BD-133 a protocol-running journey; fix-pass long lines rewrapped; INV-WEDGE-04 freshness stated in full and tested (stale "default above" removed); coupon-exclusion and freshness planted arms; all §56.0 fields with journey null; +2 acceptance items
38. BD-136 (`fc-bd-136-cez7`) [slice C]: scope-table owners updated to the current §48.4/§48.6 phase annotations (CG1-01, CG1-03, CG3-05) and §48 CG4-03 owner (fchem-fsim-client added); stale [U] on M2/M3 arms resolved from §48.14; broken G-RUNG-02 sentence (unclosed fix-pass insert) repaired with BD-134 as blind-slice and KILL-RUNG-03 source and the default; GrantSet and G-RUNG-06 reruns get planted/honest arms; branch live-count unit tests; all §56.0 fields; +2 acceptance items
39. BD-137 (`fc-bd-137-stzf`) [slice C]: fix-pass residue merged (equivalence and job-budget sentences, unwrapped lines); "recorded reason" replaced by §51.1 written equivalence proof in tests and evidence (item 2 clarified by a new item, Q-C-2); equivalence planted arm; 20 % boundary test; all §56.0 fields; +2 acceptance items
40. BD-138 (`fc-bd-138-xn2k`) [slice C]: fix-pass unwrapped lines merged and rewrapped; BD-063 wedge-1-manifest.json named as the KILL-VV-01 denominator input; frozen-key planted arm; all §56.0 fields; +2 acceptance items
41. BD-139 (`fc-bd-139-8gsk`) [slice C]: OPEN-OWN-14 default completed from §53.2 (L3 time integration in the worker, ADR-040; LawNode only with a ConstitutiveGraph consumer, ADR-011); FCHEM-DUR-OUT-OF-HORIZON and the denominator exclusion carried into scope, arm and log; fix-pass long line rewrapped; [U] that no M1 crate is named for the roster check; +1 acceptance item
42. BD-140 (`fc-bd-140-eoqp`) [slice C]: fix-pass unwrapped lines rewrapped; §51.1 KILL-SUB-05 acceptance definition (merge or written acceptance; silence not accepted) and the Pending (<checkpoint date>) form carried into the record checks and two new planted arms; +1 acceptance item
43. BD-141 (`fc-bd-141-r7lw`) [slice C]: fix-pass long line split into its own one-generator design item (generated-file paths marked [U]); xtask docs --check drift unit tests; all §56.0 fields; +1 acceptance item
44. BD-185 (`fc-bd-185-kj94`) [slice C]: BD-089 (FCHEM-PROT-RATE-EXTRAPOLATION, the counted rate refusals) is not an ancestor: proposal P-C-1 (edge), body now says so and records a zero count while BD-089 is open as unmeasured; fix-pass duplicated disposition text merged into one PASS/MEASURED-MISS/UNMEASURED-KILLED list matching §51.1 and the §34.3 note; disposition unit tests; unmeasured-as-measured planted arm; all §56.0 fields; +2 acceptance items
45. BD-193 (`fc-bd-193-wn2t`) [slice C]: fix-pass unwrapped lines rewrapped; FCHEM-GYM-DESIGN-INELIGIBLE tied to §12.5 item 4 and carried into the arm table and log; e2e names the j-b-01-network inputs (from ancestor BD-065), fchem-arena and all §56.0 fields; crates_exercised; +1 acceptance item
46. BD-300 (`fc-bd-300-1dys`) [slice C]: scope and link (4) aligned to the Done-when (committed seed-v1 card with its BD-550 RightsRecord); fix-pass long lines rewrapped; stale "once present" on BD-452 removed (now an ancestor, PD-173 and G-CLM-73); BD-016/BD-082/BD-183 cited as ancestor branch records; failure row no longer contradicts the KILL-WK-03 form; OPEN-SUB-100/170 listed; branch-form and link-4 unit tests; e2e stage and crates_exercised; +2 acceptance items
47. BD-142 (`fc-bd-142-vjyv`) [slice C]: row 7 aligned to Phase C §37.5 wording and the stray unwrapped OPEN-section residue removed; explicit §56.7 item 5 branch-records list (BD-016, BD-082, BD-183, BD-606, BD-123 D-003 ADR, BD-193 K1; no shelving record on the M1 path, BD-400/403/404 not ancestors) and §54.3 manifest statuses by branch; blocker table completed from the §56.4 rows (G-WK-04/-07/-100/-101, G-DATA-12/-13, G-ID-03/-04, KILL-SUB-03, G-GYM-100/101, G-CLM-100); defaults from §54.13/§53.1 (earlier OPEN-OWN items, OPEN-RUNG-17, OPEN-WEDGE-08 full defaults; -13 (a) via non-ancestor BD-174 noted); ancestor list re-verified (all cited beads ancestors); record-completeness unit checks, §56.0 fields, four planted arms (fallback none, open blocker, unmeasured-as-measured, silence); CLI verb-set evidence tied to BD-108 row; P-C-2 (Done-when omits G-GYM-100/G-CLM-100/G-GYM-101/G-SUB-104 of its own blockers); acceptance +4.

## Lead checks

- Slice A: cc_p2's own beads; `check_one` OK after each update (template headings in order, Done-when verbatim,
  acceptance item 1 unchanged and none lost, one kind label, notes a pure append, title, `external_ref`, status
  and edges unchanged against the round-2 start snapshot).
- Slice B: `check_one` OK on all 16. Four overlong prose lines left by the slice edits were rewrapped by cc_p2
  (BD-123 plan references, BD-453 budget line, BD-560 and BD-132 purpose paragraphs); each reflow is
  word-identical, and each bead got one extra `R2 cc_p2 (lead check)` note.
- Slice C: `check_one` OK on all 15; no overlong prose line. P-C-1's premise re-checked on `beads_graph.json`
  (BD-089 is not an ancestor of BD-185, BD-185 is not an ancestor of BD-089, both WP-18); P-C-2's premise
  re-checked (BD-607, BD-608 and BD-609 are direct dependencies of BD-142; its Done-when names no G-GYM-100).

## Proposals

Each needs the lead's decision; none was applied to the plan or the graph. The bead bodies carry the fail-closed
default stated in each entry.

### P-A-1 (BD-120)

- **P-A-1 (BD-120; plan defect: a missing closing form).** Since beads R1 (R1P-039), §53.1 OPEN-RUNG-17's default
  withholds "production NVT/NPT density runs (BD-120) and any W7 descriptor ... until confirmation", and BD-072
  closes either on the confirming ADR or with "defaults recorded (only the pilot's timing half runs until
  confirmed)". §53.0 rule 4 says past the deadline "Its default stays in force ... Nothing is decided by silence."
  So if the operator never confirms, BD-120 can never run, yet its Done-when gives closing forms only for a run, for
  "no pilot sampler passed BD-402" and for the no-runner case. BD-120 then stays open forever and blocks BD-142 (the
  M1 exit) and BD-174. Proposed: give BD-120 the same unmeasured form the other operational blocks use (§56.7
  item 5; §54.0 rule 7).
  - §56.4 BD-120 Done-when (plan line 13945). Current text: `KILL-RUNG-04 status recorded, as \`UNMEASURED-KILLED\`
    with status \`OperationallyBlocked\` if no pilot sampler passed BD-402, never as BET-09's measured miss (§56.7
    item 5; R4 review).`
  - Replacement: `KILL-RUNG-04 status recorded, as \`UNMEASURED-KILLED\` with status \`OperationallyBlocked\` if no
    pilot sampler passed BD-402, or if BD-072 recorded the OPEN-RUNG-17 default (production runs withheld) and no
    confirmation exists at G-RUNG-07's date, never as BET-09's measured miss (§56.7 item 5; R4 review; beads R2).`
  - Also §53.1 OPEN-RUNG-17's default cell, after "withheld until confirmation (beads R1)": add `; an unconfirmed
    item at G-RUNG-07's date records KILL-RUNG-04 \`UNMEASURED-KILLED\`, status \`OperationallyBlocked\` (BD-120;
    beads R2)`. No edge change; `check_beads_dag.py` regexes do not read this cell.
  - Default applied in the bead until then: no run while unconfirmed; the bead stays open; no measured miss is
    recorded for a run that did not happen.

### P-C-1 — Edge: BD-185 needs BD-089's rate refusals (missing dependency)
- **Bead:** BD-185 (`fc-bd-185-kj94`), dependency BD-089 (resolve its br id through `docs/delivery/bead_map.tsv`).
- **Category:** edge (missing dependency).
- **Reason:** BD-185's Done-when records "the rate-refusal count on real traffic", and KILL-GYM-04 (§51.1, L12426)
  passes when "a rate refusal fires on real traffic". The rate refusal is BD-089's: "G-VV-CGX-08: a cross-rate
  comparison without a rate card refuses `FCHEM-PROT-RATE-EXTRAPOLATION` [303] and PD-51 fails (NS-04's refusal)"
  (§56.4 BD-089, L13890). BD-089 is not an ancestor of BD-185 (its deps are BD-088 and BD-125; closure checked in
  `docs/delivery/beads_graph.json`). Without the edge, BD-185 can run before the refusal exists, and a zero count
  would then read as KILL-GYM-04's measured "no rate refusal fires". Both beads are WP-18; BD-089's row (L13890) is
  above BD-185's (L13995) and BD-089's only ancestor chain (BD-088) does not reach BD-185, so the edge adds no cycle
  and keeps table order.
- **Exact plan text (§56.4, L13995):** `| BD-185 | BET-20 realistic-instrument test (KILL-GYM-04) | WP-18 | BD-088, BD-125 |`
- **Replacement:** `| BD-185 | BET-20 realistic-instrument test (KILL-GYM-04) | WP-18 | BD-088, BD-125, BD-089 |`
  (and `br dep add fc-bd-185-kj94 <BD-089 br id>`; §56.1 edge count +1; rerun the graph checks).
- **Applied meanwhile (body only):** BD-185 names BD-089 as a non-ancestor and records a zero count read while BD-089
  is open as unmeasured, never as a measured miss.

### P-C-2 — Plan defect: BD-142's "M1 gates outside the wedge rows" omits the M1 gates of three of its own blockers
- **Bead:** BD-142 (`fc-bd-142-vjyv`).
- **Category:** plan defect (Done-when incomplete against §50.2).
- **Reason:** BD-142 depends on BD-607, BD-608 and BD-609, whose M1 gates are registered in §50.2: G-GYM-100
  (`fchem-gym`, `fchem-ledger`; "Every CI run from M1 (BD-607)"), G-GYM-101 (`fchem-gym`; "Every CI run from M1
  (BD-609)"), G-CLM-100 (`fchem-cli` (`fchemd`), `fchem-admit`; "M1 (BD-608); the OS arm only after OPEN-OWN-100
  chooses strong separation"), and G-SUB-104 (`fchem-ledger`; M1, "extended by BD-607 and BD-608"). None appears in
  BD-142's Done-when list of M1 gates recorded outside the wedge rows, nor in §54.3's Acceptance cell, while the
  sibling R3X gates (G-CLM-71, G-CLM-73, G-ID-70, G-DATA-90, G-DATA-92) are listed. The exit record would cite those
  blockers' closes but not their gates by ID.
- **Exact plan text (§56.4 BD-142, L13998):** `G-DATA-90 (BD-554), G-DATA-92 (BD-556), the worked trace (BD-300; G-GYM-15, §54.15)`
- **Replacement:** `G-DATA-90 (BD-554), G-DATA-92 (BD-556), G-GYM-100 (BD-607), G-CLM-100 (BD-608; its OS arm only after OPEN-OWN-100 chooses strong separation), G-GYM-101 (BD-609), G-SUB-104's M1 extension (BD-607, BD-608), the worked trace (BD-300; G-GYM-15, §54.15)`
  (Done-when change: re-import BD-142's acceptance item 1 and body heading text together.)
- **Applied meanwhile (body only):** BD-142's blocker table and evidence list cite these records from the blockers'
  close evidence, never as wedge rows. No acceptance item was added for them (the Done-when does not require them).

### Q-B-7's optional edge (BD-132 → BD-128)

Recorded under Questions (Q-B-7): the default applied needs no edge; the edge is offered only as an alternative.

## Questions for the lead

Each lists the fail-closed default applied in the bead (§53.0 rule 4: a default stays in force until the owner
decides; nothing is decided by silence).

### Slice A

- **Q-A-1 (BD-117).** §12.5 and §12.7 G-RUNG-06 require the validity record to be frozen "before outcome access", but
  no §29.6 code is mapped to a record whose seal postdates outcome access in the per-slot admission path. The nearest
  catalogued codes belong to other layers: `FCHEM-CLM-SEAL-AFTER-ACQUISITION` (the admission verifier, §6) and
  `FCHEM-GYM-NO-PREANALYSIS` (a fixed-n study without a pre-analysis, §25). Fail-closed default applied in the bead:
  such a record admits nothing and the slot stays `Prior`; the code stays [U]. The lead may map it (likely to
  `FCHEM-GYM-NO-PREANALYSIS` or a new GYM code) in a later proposal pass.
- **Q-A-2 (BD-118).** Acceptance item 4 still reads "with BD-082's complete G-WK-07 receipt the cost is published and
  cites it", but §50.2 G-RUNG-10 (beads R1, R1P-084) now needs four timings from G-WK-07, G-WK-05/100 and G-WK-06,
  and BD-110 (G-WK-06) is not an ancestor. Items cannot be edited without `--acceptance-criteria`/`--force`, so a
  superseding item 7 was appended. Default applied: item 7 governs; the lead may rewrite item 4 when it next
  replaces acceptance lists.
- **Q-A-3 (BD-554).** Acceptance item 11 still reads "e2e: J-A-03/foam-body composition from the §31.6 recipe", while
  the current Done-when (beads R1) names an integration test over `data/journeys/recipes/illustrative-visco-pcm-b.toml`
  composed into J-A-03 at M2 by BD-170. A superseding item was appended. Default applied: the appended item governs;
  the e2e logs `journey` = null with the fixture named in `stage` (§56.0 non-journey rule).

### Slice B

#### Q-B-1 (BD-123, acceptance item 5)
Item 5 ends "K1 recorded UNMEASURED-KILLED, never MEASURED-MISS, under no series and no lab". BD-123 is due at month 3;
K1's record is BD-193's at month 6 (BD-193 row, plan line 13996: "records KILL-RUNG-01 `UNMEASURED-KILLED` (E036) ...;
KILL-DATA-04 is cited only when its own trigger holds"). Read literally, item 5 asks BD-123 to write a kill record
early. Fail-closed default applied: added item 9 ("Clarifies item 5: the ADR states K1's §34.2 consequence only; the
K1 record itself ... is written by BD-193 at month 6"); the body says the ADR writes no kill record. Lead: confirm, or
re-word item 5 with `--acceptance-criteria` under your own authority.

#### Q-B-2 (BD-126, acceptance item 4)
Item 4 reads "a reference offered for ER-V without a complete MeasurementModel budget ... is refused for ER-V". The
current Done-when (plan line 13960, after R1P-096) says G-ID-04's pack-level lint arm reads "the §8.4 declared
uncertainty-component fields" and that "typed `MeasurementModel` and scope arms are BD-453's" (BD-453 depends on
BD-126). Item 4 names a type this bead cannot use. Fail-closed default applied: added item 8 ("Clarifies item 4 ...
never a MeasurementModel type ...; refused FCHEM-DATA-AXES-MISSING at fchem-packs lint and its ER-V use refuses
FCHEM-CLM-UNSTATED-UNCERTAINTY (A6)"); the body states the declared-field form. Lead: confirm, or re-word item 4.

#### Q-B-3 (BD-560, M1 latent-target refusal code)
The Done-when (plan line 13963) says "`FittedParameter` / `LatentStateInference` targets are refused as observations
at M1 until BD-456's §10.2 `ScoringTarget` lands in M2", but names no §29.6 code for that refusal, and §50.1
G-DATA-99 (line 12177) still reads "`FittedParameter` / `LatentStateInference` scoring follows §10.2 `ScoringTarget`".
Fail-closed default applied: the body refuses such targets as observations with the code marked [U] and never scores
them at M1. Lead: name the code (an existing §29.6 DATA or CLM code, or a new one through the §29.6 register).

#### Q-B-4 (BD-125, acceptance item 7)
Item 7 reads "G-VV-CG2-02 synthetic oracles pass (Stefan slab GF-11, ...; PD-154 and PD-222 fail), cited only once
its record exists". The current Done-when (plan line 13964, after R1P-100) asks only that "MVC-0 item 4's planted-truth
oracle fixtures [be] curated and sealed with their closed-form references (executed under G-VV-CG2-02 on these sealed
fixtures when BD-136 records the M1 gates at HEAD ...)"; BD-136 depends on BD-125, so the pass cannot precede this
close. Fail-closed default applied: added item 9 (seal here; execution in BD-136; this close reason never cites a
CG2-02 pass). Lead: confirm, or re-word item 7.

#### Q-B-5 (BD-454, acceptance item 2)
Item 2 reads "Estimand ... and ProtocolTransfer ... in fchem-registry, hashed into keys and ProtocolCards". The
current Done-when (plan line 13969, after R1P-105) says the records are "hashed into `fchem-registry` keys, exporting
the canonical estimand digest for `ProtocolCard`s to carry (verified on cards at BD-142 ...)"; `ProtocolCard` is
BD-086's (`fchem-protocol`, L4), not an ancestor. Fail-closed default applied: added item 9 (digest exported; this
bead does not modify ProtocolCard; verified at BD-142). Lead: confirm, or re-word item 2.

#### Q-B-6 (BD-132, acceptance item 2)
Item 2 reads "PROT-DMA-01 near 1 Hz at 32–37 °C evaluates a measured master curve in the worker's visco". The
current Done-when (plan line 13978, after R1P-109) runs it "from a committed single-Tg seed/synthetic master-curve card
fixture at M1 (MVC-1 measured coating master curves enter in M2 per §37.4 ...)". Fail-closed default applied: added
item 12 (the M1 fixture; outputs stay Estimated and never enter the measured corpus). Lead: confirm, or re-word item 2.

#### Q-B-7 (BD-132, who detects two Tg events)
The Done-when (line 13978) says "two-Tg curves refuse `FCHEM-PROT-TWO-TG`", but the data-level two-Tg detection the
plan names is G-DATA-12 (b) in BD-128 (line 13968), which is not an ancestor of BD-132; BD-089 (an ancestor) lists
`FCHEM-PROT-THROUGH-TG`, `-OUT-OF-BOX`, `-SUPERCOOL-UNMODELLED` and `-TTS-INVALID`, not `-TWO-TG`. Fail-closed
default applied: the stage refuses a master-curve card that declares two Tg events, before evaluation, without using
any BD-128 output ([U] in the body). If the lead wants BD-128's detector instead, that is an edge proposal:
`br dep add fc-bd-132-v9pc fc-bd-128-22d` with BD-132's §56.4 Depends-on cell changed from "BD-089, BD-096, BD-082"
to "BD-089, BD-096, BD-082, BD-128" (graph check to rerun; BD-128 sits above BD-132 in table order).

### Slice C

#### Q-C-1 — BD-186 acceptance item 6 still cites the resolved §37.4 conflict
- **Bead:** BD-186 (`fc-bd-186-o145`).
- **Issue:** item 6 reads "Chemical part refuses with a typed code naming the coupon test (FCHEM-PROT-NO-ADMITTED-RUNG
  per the Done-when; P1 conflict with §37.4's FCHEM-DUR-CHEMICAL-SET logged)". R1P-113 fixed §37.4 (plan L8355 now
  reads "chemical part `Refused(FCHEM-PROT-NO-ADMITTED-RUNG)` at M1 (BD-186) and under widest D-003 freeze, and
  `Refused(FCHEM-DUR-CHEMICAL-SET)` from M2 once `fchem-durability` opens (BD-187; beads R1)"), so the "conflict"
  clause is stale. Items cannot be edited without `--acceptance-criteria`/`--force`.
- **Fail-closed default applied:** kept item 6; added a clarifying item stating that §37.4 now agrees and the M1 code
  is `FCHEM-PROT-NO-ADMITTED-RUNG`, `FCHEM-DUR-CHEMICAL-SET` belonging to BD-187 from M2. The item's operative part
  (the Done-when code) is still correct, so no test changes.

#### Q-C-2 — BD-137 acceptance item 2 says "equivalence reasons", weaker than §51.1's written equivalence proof
- **Bead:** BD-137 (`fc-bd-137-stzf`).
- **Issue:** item 2 reads "Offline mutation audit of CG0-gated code by an agent other than the gate authors, with
  tool, scope and equivalence reasons recorded". §51.1 KILL-VV-04 (plan L12412) now reads "a mutant counts as
  non-equivalent unless the independent auditor records a written equivalence proof; the audit runs as independent
  ≤ 1-hour RULE 1.1 jobs; beads R1". A "reason" is not a proof.
- **Fail-closed default applied:** kept item 2; added an item requiring the written proof (an unproved exclusion
  counts as non-equivalent, planted arm) and the ≤ 1-hour job rule. The stricter item governs.

## Checks (run after the last bead update)

```text
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
(exit 0)
plan: 258 beads, 685 edges; br: 258 issues, 685 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id

$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
(exit 0)
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems

$ br dep cycles --json --lock-timeout 60000
(exit 0)
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}

$ check_one.py over the 47 partition beads (round-2 snapshot vs current)
47/47 OK
```

PASS BEADS R2 cc_p2 DONE
