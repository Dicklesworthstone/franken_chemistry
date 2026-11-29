# Round 3 (polishing the granular set): cc_p4

Partition: `planning/beads/partitions/R3_cc_p4.txt`, the 49 forward-epic families FW-01 to FW-49 (428 children),
decomposed in round D1f by cc_f1 (FW-01 to FW-23), cc_f2's subagents (FW-24 to FW-35) and cc_f3 (FW-36 to FW-49).
Brief: `DECOMPOSE_BRIEF.md`, "Forward epics (FW-NN)" and "Polishing the granular set". The families have no archive,
so each is checked against its §56.6 row and the plan sections that define the items its Work, Opens-on and
Closes-on cells name. cc_p4 ran the mechanical passes and the two edge fixes; two subagents at a time reviewed the
families in six lanes (FW-01 to FW-08, FW-09 to FW-16, FW-17 to FW-24, FW-25 to FW-32, FW-33 to FW-40, FW-41 to
FW-49). Lines are appended as each family finishes, so lanes interleave.

Applied by cc_p4 to the whole partition before the family reviews:
- **Edge fixes** (`DECOMPOSE_BRIEF.md`, the fixes the rulings left to polishing):
  - FW-14.01 (`fc-fw-14-lbz3.1`): the edge to the FW-12 epic now points at FW-12.08 (`fc-fw-12-aloe.8`), FW-12's
    close-out, which runs G-WEDGE-05. The child's Inputs and references and the FW-14 epic's Decomposition table and
    coverage line say so.
  - FW-32.01 (`fc-fw-32-8th8.1`): the edge to the FW-05 epic now points at FW-05.02 (`fc-fw-05-9ok1.2`), the FW-05
    child that builds G-DUR-02 arm (b) as a powered regression. Inputs, references and the FW-32 epic's table and
    coverage line say so. Its edges to the FW-16 and FW-18 epics stay (no ruling names them; see Questions).
- **`crate:` labels.** No forward child carried one. 344 of the 428 now carry `crate:<name>` for each crate their own
  `crate` log field or `## Files` paths name, each checked against the §44.2 crate table (plus the reserved
  `fchem-rung-qm`, `-mlip`, `-phasefield` and `-cg` rows). Children whose Files are `[U]` or record-only and whose
  logs name no crate get none.
- **Audit.** Every child has exactly one `kind:`, the epic's `phase:` and `wp:` labels, all starred template headings
  and at least two acceptance items; every close-out is `kind:receipt` and depends on every sibling; every `bead` log
  value is the child's own ref; every COVERAGE_CLOSURE row whose owner is an FW family is carried by a child of that
  family. Findings left to the family reviews: about 100 of cc_f1's children never say what a failing run prints;
  FW-27.02, FW-29.03 and FW-31.04 omit `ts` and `run` from the §56.0 field set; FW-01.06, FW-45.02, FW-45.07 and
  FW-45.08 break code spans across lines.

## Families

- FW-01 (14 children): FW-01.09: Purpose now states CG2-08 is not a G-RUNG-05 member (§17.6 and §50.2 list
  "CG2-03…05" only) but one of the ten gates §48.14's M3 row adds, so FW-01.14 counts it in the 74-gate census only;
  others unchanged: Work, Opens-on and Closes-on cells checked against §56.6 row 1, §17.1, §17.6, §17.7 (K2 bands
  verbatim), §44.2 row 16, §48.4–§48.9 rows CG1-05, CG2-03…05, -08, CG3-03, CG3-09, CG4-02, CG5-05, CGX-03 (quotes
  match), §48.10 CGR-80 counts, §48.14 M3 row (74) and §50.2 G-RUNG-05; edges follow build order; FW-01.06's two
  odd-backtick lines are its fenced `rust` block, not a broken span; cc_f1's FW-36, c_p/k and parity proposals stand;
  logging: every child names its failing-run print.
  - Question: FW-01.09's title calls CG2-08 "the G-RUNG-05 arm"; default used: the body governs (a §48.14 M3 tier
    gate, census only), and the title stays until a lead renames it.
- FW-02 (7 children): unchanged: checked against §56.6 row 2, §12.2 (W1–W3 run counts), §17.5, §17.6, §17.7
  (rulings and KILL-RUNG-07), §37.5 G-WEDGE-03 row 1 (quote matches), §50.4, §51.1, §53.1 OPEN-RUNG-02, §54.5 and the
  G-RUNG-06 fixture arms (a)–(c) with PD-184 as BD-117 states them; order W3 → KILL-RUNG-07 → W1 holds by edges, W2
  independent as the Work cell allows; every Opens-on precondition checked first; INV-RUNG-14, OPEN-RUNG-12 carried;
  logging: every child names its failing-run print.
- FW-03 (7 children): unchanged: checked against §56.6 row 3, §23.1–§23.3 (the `diffusion_cell` and PROT-PERM-01
  rows verbatim), INV-SUB-05/-06, INV-PROT-01, §47.4, §48.11 CGO-02/-04 with PD-61 and PD-63, §50.1 G-ID-07 and §50.2
  G-PROT-02 (quotes match); FW-03.02 needs no kernel (binding-free `ProtocolId`), FW-03.03 joins both; the SD-tag arm
  under a D-009 deferral stays deferred, never PASS; logging: every child names its failing-run print.
- FW-09 (6 children): FW-09.03: Inputs states the Opens-on precondition checked first (the other children take only
  regimes FW-09.01 records with a source); unit adds 35/37 at αᵣ = 0.025 and the underpowered n ≤ 40 and n = 47
  (0.793) at 0.025, so power is not assumed monotone in n (§10.5 FACT, C130); property adds G-CLM-05's planted
  28/30 at αᵣ = 0.025 (§50.2), one acceptance item appended; FW-09.04: design and property carry §10.5's one-bit
  rule ("A held-out unit contributes at most one bit, chosen by a registered rule"), one acceptance item appended;
  .01, .02, .05, .06 unchanged in substance: §10.5 DESIGN and G-CLM-05 worked cases, §34.3, §34.6 labels, §27.3
  `BlindedArchive` order, OPEN-CLM-02/-05 defaults, G-CLM-80 (PD-182), KILL-CLM-02 and G-WEDGE-04 row 4 checked;
  logging: failing-run line in all six
- FW-04 (5 children): FW-04.01, FW-04.02, FW-04.03: E2E gains a child-specific failing-run line (journey, claimed form
  and the missing discriminator or seal record; generating card, planted effect and n, expected and returned LLR sign
  and class; hypothesis pair, series with method key, hold and strain, rule hash, expected and returned outcome);
  FW-04.02 was missing one too, beyond cc_p4's list; others unchanged: checked against §56.6 row 4, §37.4 (J-A-04,
  J-B-05), §37.5 G-WEDGE-03 rows 4–5, §38.2 row 8b, §38.3, §39.6, §40.1 and §40.2 month-18 rows and §54.5's May claim
  (quotes match); the Opens-on data condition is FW-04.01's record, checked first by every later child; MVC-2 (FW-08)
  and G-PROT-50 (FW-17) cited when they close; logging: failing-run lines added in .01–.03.
- FW-05 (5 children): FW-05.01, FW-05.03, FW-05.04: E2E gains a child-specific failing-run line (design hash,
  alternative, computed and required power, window and broken registration field; seed, statistic and cutoff, expected
  and returned decision; arm, seed-list hash, count over seeds, exact binomial interval and acceptance region);
  others unchanged: content reviewed by cc_p4 against §9.4, §9.5, §9.8, §37.5, §48.2, §48.10, §49.3 and §50.4;
  logging: failing-run lines added in .01, .03, .04 (.02 and .05 had them).
- FW-06 (10 children): FW-06.06, FW-06.08: E2E gains a child-specific failing-run line (fingerprint in force,
  witness identity, ADR or UA-16 hash, request and expected outcome; planted enrollment and receipt state, expected,
  recorded firing, the ER-V request and its cap), both missing beyond cc_p4's list; others unchanged: checked against
  §56.6 row 6, §2 BET-21, §25.7 (repair attempts, 0.0975), §25.8, §50.2 G-CLM-01 (19/20, bound 0.784, 0.10 margin)
  and G-GYM-09, §51.1 KILL-GYM-01, -03, KILL-CLM-02 and KILL-WEDGE-07 (quotes match), §54.0 rule 7's three fields and
  four unmeasured dispositions (verbatim), §54.5's Kill / freeze row; edges follow the chain seal → arms → record and
  enrollment → live receipt → KILL-CLM-02; logging: failing-run lines added in .06 and .08.
- FW-10 (11 children): FW-10.02, .07, .08: edges added to FW-09.06 (the Opens-on cell's sealed registration, or
  FW-09's no-ER-V disposition), so no root child starts before the row opens (§56.6 DESIGN), each with its Inputs
  line, and the epic's Decomposition table and coverage item 7 updated; FW-10.02: A6 also refuses
  `FCHEM-ID-REFERENCE-SCOPE` (§7.2 A6), one acceptance item appended; FW-10.04: carries G-CLM-04's anchor case
  (`FCHEM-CLM-MISSING-ANCHOR`, INV-CLM-13; §7.7), one acceptance item appended; FW-10.10: kill list adds KILL-GYM-40
  (arm (p)) and KILL-PORT-40 with §54.6's E036 and BET-14 wording, and step 6 and the schema check carry §54.6's
  Goal, Artifacts, Crates created and Process, architecture and lanes fields, one acceptance item appended; .01, .03,
  .05, .06, .09, .11 unchanged in substance: A1–A13 codes, G-CLM-05 tails and powers (recomputed: 0.044179,
  0.024358, 0.812, 0.554, 0.853, 0.107374), G-WEDGE-04 rows 1–4 and fallbacks, INV-WEDGE-04, §54.6 May-claim
  verbatim checked; logging: failing-run line in all eleven
- FW-07 (10 children): FW-07.01–.07, FW-07.09: E2E gains a child-specific failing-run line (G-RUNG-11 condition and
  cap count; pathway preflight against the 3,600 s cap and reserve, error against spread; job, slot and grant with
  the G-RUNG-06 counts; species and bridge route; host timing receipt and momentum drift; worst force against finite
  difference and OOD bound; capsule size, rate and held-out loss against R∅; lane states found), .01, .02 and .04
  beyond cc_p4's list; others unchanged: checked against §56.6 row 7, §18 portfolio rules, §18.1–§18.4 (C105 budget
  arithmetic 5,142 / 4,628), §50.2 G-RUNG-06, -08, -11, -12 and G-RUNG-51's GF-72 arm (numbers match), §51.1
  KILL-PORT-01, KILL-RUNG-05, §54.9 entry order and "All lanes" row (verbatim); SRM-MLIP waits on SRM-QM (FW-07.03)
  and KILL-WEDGE-07 (FW-06.09); logging: failing-run lines added in .01–.07 and .09.
- FW-11 (8 children): bodies unchanged in substance: BET-10 (§2) and §51.1's KILL-WEDGE-13 and KILL-RUNG-08 rows and
  fallbacks, §15.4's Kendall planning checks (0.2887 at n = 8; ≥ 0.571, tail 0.031), PROT-TACK-01, PROT-DMA-01 and
  PROT-AGE-03 axes (§39.7), INV-RUNG-11 and OPEN-WEDGE-04/-05 defaults, the §54.0 rule 7 status fields, §54.6 and
  §54.12 month 24 checked; the Opens-on precondition is in .01–.04, and .05–.08 rightly run without it, since an
  unmet condition must still yield `UNMEASURED-KILLED` at the M4 exit; logging: failing-run line in all eight
- FW-08 (8 children): FW-08.01–.08: E2E gains a child-specific failing-run line (branches held and the missing
  funded-branch field; manifest row, cluster or holdout breach with the seal digest; nonce expected and derived or the
  leaking sheet field; planted import mismatch with native and export values; rung, label and promotion tail; row
  state and outcome; seal digest and unaccounted coupon; branch, check and disposition); content unchanged: checked
  against §56.6 row 8, §34.1, §34.3 (0.8¹⁰ = 0.107374, pilot), §34.5 manifest fields, §35.1–§35.2 and §35.5
  (INV-DATA-11, INV-DATA-97, G-DATA-96 arms), §37.5 G-WEDGE-03 row 3, §53.2 OPEN-OWN-06, §54.6 and §54.10 (quotes
  match); the unfunded branch closes `NotApplicable`, never `CriterionMet`; logging: failing-run lines added in all
  eight.
- FW-12 (8 children): FW-12.05, .06, .07: Inputs state the Opens-on precondition (OPEN-OWN-08 sets 36 months,
  FW-12.01) that the epic says every later child checks first; FW-12.08: the gate record carries §54.7's Process,
  architecture and lanes row (A05 G-GYM-42, A06 G-CLM-40, A09 G-GYM-44, A10 G-GYM-45, G-RUNG-40's transfer arm),
  cited when FW-25 and FW-24 close, one acceptance item appended; .01–.04 unchanged in substance: §9.2 DUR3, §9.5
  equivalence, §9.7 `DurabilityForecast` fields, §9.8 KILL-DUR-02 (TARGET 0.8, month 30 or 24), G-DUR-02/-03/-80,
  §10.1–§10.2 scoring, G-WEDGE-05 rows 1–2 and the capped-branch row, OPEN-WEDGE-09's default and §54.7's
  Acceptance, kills and may-claim checked; logging: failing-run line in all eight
- FW-13 (7 children): bodies unchanged in substance: §9.6's enrollment, ascertainment and one-look rules, the §9.6
  counts and exact bounds (recomputed: 0/59 0.049508, 0/58 0.050339, 1/59 0.0779, 1/93 0.049994, 2/124 0.049900,
  3/153 0.049895, 12 lots 0.220922; 299 at q_max = 0.01), G-DUR-04's frozen cases, §9.2 DUR4 output and refusals,
  G-WEDGE-06 rows 1–2 and the capped-branch row, §54.8's five fields (Process row cited to FW-25) and
  KILL-RUNG-151 cited to FW-37 checked; logging: failing-run line in all seven
- FW-17 (6 children): FW-17.01, .02, .04, .05, .06: E2E now says what a failing run prints (FW-17.04 was missing it
  too; the audit undercounted); others unchanged: checked against §56.6 row 17 and its host-dependent rule, §23.5
  INV-PROT-50 and G-PROT-50, §36.4, §50.2 G-PROT-50 high-strain arm (quote matches), PD-157, PD-223, GF-03, GF-57,
  App. F UA-51, BD-351's §56.4 row and §54.5's May claim; order 01 → {02 → 03, 04} → 05 → 06 holds by edges; the GF-57
  `[U]` (a surrogate cannot reach strain → 0) and its unnamed planted defect stand as cc_f1 recorded; logging: every
  child now names its failing-run print.
- FW-12 (addendum): FW-12.06: the G-DUR-80 (e) rerun now carries `FCHEM-DUR-BELOW-TESTED-T` on the bare print and
  the fixture emission firing KILL-WEDGE-05 (§9.8 G-DUR-80 (e)), one acceptance item appended
- FW-14 (10 children): FW-14.01: Inputs name FW-12.03 (reached through FW-12.08) as the producer of the DUR3
  `AccelerationMapping` admission and KILL-DUR-02 records, replacing a [U] that said no bead admits (cc_p4's edge
  fix kept); .02–.10 unchanged in substance: OPEN-DUR-80 (§9.8, §53.1) and its default, §6.0 rule 4, INV-CLM-71,
  §7.2 new-fingerprint rule, §9.1 and G-DUR-80 (a)–(e) (C141 50× to 332×), §9.2 DUR3 and DUR4 anchors, §9.5
  holdout, §9.7 type and INV-DUR-80, A1/A3/A6/A8/A10/A13 codes, `FCHEM-GYM-PRESEAL-INGEST` alias [850] checked;
  logging: failing-run line added in .01, .03–.07, .09, .10 (.02 and .08 had one)
  - Question: FW-14.03 lists FW-14.05's field anchors as an input while FW-14.05 binds each anchor to FW-14.03's
    prognoses, and neither has an edge to the other (either edge would be a cycle in intent); default used: the two
    run concurrently and the anchor scores are joined to the series in FW-14.06, which depends on both
- FW-15 (6 children): bodies unchanged in substance: G-GYM-81 arms (a)–(d) (22.00 against 45.00; cost 14 against
  24), G-GYM-08's per-objective admission and KILL-GYM-02, GF-10, §26.5 (INV-GYM-81), §27.3 Shadow Lab and
  OPEN-GYM-12's default, §10.3 `CalibrationAssessment` statuses (n = 2 interval [0.15811, 1.00000]),
  `FCHEM-GYM-VOI-GATED` as the [U] default (§29.6: "VOI before G-GYM-08") and the Opens-on precondition in every
  child's Inputs checked; logging: failing-run line added in .01, .03–.06 (.02 had one)
- FW-16 (7 children): bodies unchanged in substance: §16.4 kinematics and PD-417, G-RUNG-51's moving-domain arm (1e-2
  against 1.41; 1 − 1/J; 4j at J = 8), G-RUNG-50's text (PD-150, PD-410, mass closure, dissipation), §16.7's ψ and
  INV-RUNG-51, GF-50's constrained roots (3.028, 2.194), UA-50 and OPEN-RUNG-50's default, the host-dependent rule
  (BD-606, KILL-WK-03, `FCHEM-WK-NOT-ADMITTED`) checked; logging: failing-run line added in .01, .02, .05, .07
  (.03, .04, .06 had one)
  - Question: FW-16.06 step 3 says its wrong-sign mobility fixture is "listed as a proposal", and none was; default
    used: the fixture stands as the [U] default, and the proposal is now in `lanes/lane2.md` (G-RUNG-50 names no
    planted defect for its dissipation clause)
- FW-18 (6 children): FW-18.02: Inputs name BD-403.05 and BD-403.06 (PROT-SURF-60 as measured-ingest and its §30.5
  keys `wipe_extract_mass`†, `surface_liquid_mass`†, which step 1 registers; BD-403's row), edges added; FW-18.03:
  Inputs name BD-403.02 (removals booked to the surface and removed reservoirs, INV-DUR-61), edge added; the epic's
  table lists both; FW-18.01, .02, .06: E2E now says what a failing run prints (FW-18.02 was missing it too); others
  unchanged: checked against §56.6 row 18, §9.8 INV-DUR-50, INV-DUR-61 and G-DUR-50 arms (a), (b) and PD-153 (quotes
  match), §50.2, BD-354's and BD-403's §56.5 rows, §39.2 and §39.7; arm (c) stays computed as the Work cell names only
  the exposure-and-dry and oil-wipe arms; the arm-(b) wipe-dropping mutant is marked not a plan PD `[U]`; logging:
  every child now names its failing-run print.
- FW-19 (11 children): FW-19.08: G-RUNG-491's M3 arm had no planted defect ("—"), against §56.0 rule 4 and CGR-06;
  it now plants a uniform profile at the mean (no substrate side, no skin, flat cure profile), which fails the
  GF-76 Bi_m = 10 substrate 0.783 and surface 0.114 values and the 0.933/0.156 cure profile (`[U]`; Question), with
  a failure-mode row and an appended acceptance item; FW-19.01, .02, .03, .05, .06, .07, .10, .11: E2E now says what
  a failing run prints; others unchanged: checked against §56.6 row 19 and its host-dependent rule, §20A.2
  (INV-RUNG-491, GF-76), §20A.5, §20A.7 (G-RUNG-40, -41, -491, OPEN-RUNG-40), §50.2 G-RUNG-40/-41/-491 (quotes match),
  §53.1 OPEN-RUNG-40 (ADR form and ratchet ≤ 12), §43.6, §48.4 CG1-01 with PD-03, BD-302/303/304/307 children cited
  as inputs; order 01 → {02, 03} → 04 → {05, 06} → 07 → {08, 09} → 10 → 11 holds by edges; logging: every child now
  names its failing-run print.
  - Question: G-RUNG-491's M3 arm names no planted defect; default used: FW-19.08 plants a uniform-profile provider
    (`[U]`), and the arm is never PASS unless it fails.
- FW-20 (7 children): FW-20.06: `UNMEASURED-KILLED` listed three unmeasured dispositions; §54.0 rule 7 gives four
  ("`Underpowered`, `Unavailable`, `AwaitingAcquisition` or `OperationallyBlocked`"), so step 1 now names all four
  and a superseding acceptance item is appended; FW-20.01–.07: E2E now says what a failing run prints (FW-20.03 was
  missing it too); others unchanged: checked against §56.6 row 20, §26.3, §26.5, §31.3 (GF-45), §37.6, §50.2
  G-RUNG-42, §51.1 KILL-RUNG-41 and §51.2 BET-41 (quotes match), BD-308's §56.5 row, ADR-043; the comparison's
  effect size, power and decision rule stay `[U]`, sealed in FW-20.05; FW-20.06 runs at month 18 whether or not the
  row opened (§51.0); order 01 → {02, 03} → 04 → 05 → 06 → 07 holds by edges; logging: every child now names its
  failing-run print.
  - Question: FW-20.06's acceptance item 1 lists three unmeasured dispositions; default used: the appended item 4
    (all four of §54.0 rule 7) governs.
- FW-25 (15 children): FW-25.02: the A1–A3 rejections now name their §29.6 codes (`FCHEM-CLM-SEAL-AFTER-ACQUISITION`,
  `-NONCE-PRESEAL`, `-NO-ACQUISITION-COMMITMENT`, as in G-CLM-04's L3) and A2's "appear in the raw artefact's metadata
  under the independent witness" (§7.2); FW-25.08: KILL-GYM-510 is dated "By the M4 exit" (Month 24, §51.1), so a
  fired kill is checked first (the arm then does not run) and an M5 miss is BET-510's falsifier, not a kill input;
  FW-25.15: step 6 records the exit rows fed (§54.7 M5, G-WEDGE-05; §54.8 M6, G-WEDGE-06), and its "PD-NNN not
  detected" was a pattern, now naming each planted defect's own id; one acceptance item appended to each; others
  unchanged: §28A.1 rows A05, A06, A07, A09, A10 (entry gates, acceptance, phases), KILL-PORT-40 (§28A.2, §51.1),
  §50.2 G-GYM-42, -44, -45 (ablation and longitudinal arms, PD-459's four arms, honesty conditions), G-CLM-40,
  G-GYM-510, OPEN-OWN-10 and -41 defaults, BET-45/46/48/180/550 falsifiers and consequences, FD-35 and G-IO-40 quotes
  all match; edges follow build order; logging: all fifteen §56.0 fields and a failing-run line in every child
- FW-21 (17 children): FW-21.11: Inputs name BD-128 (`IdentifiedResult`, which its reports carry), edge added and
  listed in the epic's table; FW-21.01, .03, .04, .05, .06, .09, .11, .12, .13, .14, .15, .16, .17: E2E now says what
  a failing run prints (FW-21.09 and .13 were missing it too; FW-21.06's print never shows the true state); others
  unchanged: checked against §56.6 row 21, §28A (cap, order, A01 and A03 outside the cap, shelved states), §28A.1
  rows A01, A02, A05, A07, A08, §28A.2, §50.2 G-GYM-41, -42, -43 (a) and (c), -46, G-IO-40, G-GYM-510, -511 (quotes
  match), §54.5's lanes row, §54.0 rule 7, BET-42, -43, -45, -181, PD-147, -148, -260…263, -315, -316, -410, -436,
  -437, -482 and the COVERAGE_CLOSURE rows; FW-21.14, .15, .16 state their lane or X02/X05 preconditions first; the
  close-out keeps G-IO-40 and G-GYM-511 pending, never PASS; logging: every child now names its failing-run print.
- FW-22 (6 children): FW-22.01, .02, .04, .05, .06: E2E now says what a failing run prints; others unchanged:
  checked against §56.6 row 22, §20A.6 (joint seal, records (1) and (2) kept apart, attribution control, cluster
  floors 5/6/7), §50.2 G-RUNG-140 (quote matches), §51.1 KILL-RUNG-40, §53.1 OPEN-DATA-40, BD-305/306/307/459 rows,
  NL-07, NL-70 and PD-172, PD-220, PD-221; K-PROMO endpoints record no `EndpointValidation` under deny-all and a pass
  under a policy that refuses its kind is kept with the refusal, never live; the audit's "signed" hit in FW-22.04 is
  "assigned per-test α"; order 01 → 02 → {03, 04, 05} → 06 holds by edges, with FW-06.04 earlier forward work;
  logging: every child now names its failing-run print.
- FW-26 (6 children): all six: the e2e log line now lists `ts` and `run`, which every child omitted from the §56.0
  field set (cc_p4's audit named only three children in this lane; every child of FW-26 to FW-32 omits them); bodies
  otherwise unchanged: §50.2 and App. I.4 G-CLM-90 (pass condition, both planted defects, on-fail consequence), the
  App. I.4 matrix and FACT paragraph, BD-553's bundle row, G-RUNG-07 and PD-546, D-012, NONGOAL-04, INV-VV-03,
  G-SUB-11, NL-01 and NL-05 quotes all match; the BD-120 opening precondition is stated first in every child; edges
  follow build order; cc_f2's FW-26-P1/P2 and Q1/Q2 stand; logging: every child names its failing-run print
- FW-23 (5 children): FW-23.01, .02, .03, .05: E2E now says what a failing run prints; others unchanged: checked
  against §56.6 row 23, §50.2 G-GYM-40 arm (r) (quote matches), §51.1 KILL-GYM-40, BD-309's §56.5 row (EP-24 screen
  "via BD-458's `EvaluationThreatModel` after BD-180"), §20A.6's joint seal and eligibility, §27.1, §54.15 and
  `FCHEM-GYM-PANEL-INCOMPLETE`; the audit's "signed" hit in FW-23.03 is "jointly designed"; order 01 → 02 → 03 → 04
  → 05 holds by edges, with FW-22.02/.03/.04 earlier forward work; logging: every child now names its failing-run
  print.
- FW-27 (9 children): all nine: `ts` and `run` added to the e2e log line (every child omitted them, not only
  FW-27.02); bodies otherwise unchanged: §9.3.1 (structural slot, both coupling forms, erasure and annealing actions,
  the attribution rule), §9.8 G-DUR-60 arms (a)–(d) and KILL-DUR-60 (Month 24, E036, fallback), PROT-AGE-60 (§23.3),
  `enthalpy_relaxation_aging`, App. F UA-61 and §39.5 row 8, §20.1's adapter row and 4–10k LOC, §54.9's module row and
  §56.7 item 5's shelved and `MEASURED-MISS` rules all match; the three Opens-on conditions are stated first (BD-404
  edge; series checked in FW-27.08; worker on a BD-606 host before the live arm, BD-082 edge); arms are live both
  ways; edges follow build order; cc_f2's FW-27-P1/P2 and Q1/Q2 stand; logging: every child names its failing-run
  print
- FW-28 (10 children): all ten: `ts` and `run` added to the e2e log line; bodies otherwise unchanged: §20.4 (FACT,
  GF-61 DERIVATION numbers 0.051, 0.040, 0.0005, representation, evolving-state contract, stage 1 and stage 2,
  routing), the G-RUNG-60 rule and §50.2 row (all four evolving-state cycles; the second-network residual 0.1000 and
  stored 0.0100 recomputed), KILL-RUNG-62 (Month 24, E036, fallback), CG0-80 (i)–(iii) and PD-426, §36.1's routing,
  §54.9's module row and the COVERAGE_CLOSURE row FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL (FW-28.04, rerun in FW-28.06) all
  match; the three Opens-on conditions are stated first (BD-165 edge; isotherms checked in FW-28.04 and .08; worker on
  a BD-606 host, BD-082 edge); planted and honest arms are live; edges follow build order; cc_f2's FW-28-P1 to P3 and
  Q1 to Q3 stand; logging: every child names its failing-run print
- FW-29 (11 children): all eleven: `ts` and `run` added to the e2e log line (not only FW-29.03); bodies otherwise
  unchanged: §16.8 (capsule state, nucleation, thermal coupling, growth and phase states, identifiability,
  heterogeneity type, scalar reduction), the GF-60, GF-75 and recalescence DERIVATIONs (0.6321, 0.5713, 0.3199, 1.98×;
  0.153518; determinant 0.032), §16.9's G-RUNG-61 arms (PD-421, PD-422, PD-427) and KILL-RUNG-61 with its S17 and S20
  extensions, OPEN-RUNG-60 (§53.1), PROT-DSC-60's axes (§38.6), App. F UA-62, INV-RUNG-490 and §54.9's module row all
  match; the worker-free kernel needs no BD-606 edge (§56.6); BD-400 and PROT-DSC-60 data are checked first; edges
  follow build order; cc_f2's FW-29-P1 to P3 and Q1 to Q4 stand; logging: every child names its failing-run print
- FW-24 (13 children): FW-24.01: edges to FW-19, FW-21 and FW-23, whose gate records its Inputs check for the A03, A01
  and A10 entries (none was in its ancestry); FW-24.02: edge to FW-24.01 (its opening precondition), added to its Plan
  references; FW-24.12: edge to FW-24.04, named in its Inputs for the shared graph; the epic's table lists all five;
  FW-24.02, .09, .11: E2E now says what a failing run prints (.09 and .11 gave only the uncaught-plant print);
  FW-24.05, .06, .07, .10, .13: quotes restored verbatim (§56.6 Work cell, §51.1 KILL-GYM-510, §27.4 PD-482
  invariance, §50.2 G-RUNG-40 "(G-RUNG-06; R5 review)", §20A.6 sign test, §54.6 "fixed-selection-policy" split across
  a line); others unchanged: checked against §56.6 row 24 (plan line 14183), §28A, §28A.1 rows A01, A03, A04, A08,
  A10, §31.1, §50.2 G-GYM-40 (p), -43 (b), -45, -46, -510, -511, G-ID-40, G-RUNG-40 (quotes match), §51.1, BET-42,
  -44, -47, -49, -180, -510, -511, ED-04 (50.0/49.0, 40.0/39.0, 0.0/−1.0), the Prony values, g(x) values, PD-264,
  -266, -268, -410, -436, -457, -482 and the COVERAGE_CLOSURE rows; whole-epic edges kept; FW-08 left as the [U]
  default lab source, not an edge (it is OPEN-OWN-06-conditional); logging: all 15 fields in every child.
  - Question: every FW epic body cites its §56.6 row 6 lines early (FW-24 says 14177, the row is at 14183; 46 of 49 FW
    epics, all lanes); default used: left unchanged for one cc_p4 sweep, proposed in lanes/lane3.md.
- FW-30 (11 children): FW-30.05: edges to FW-30.03 and FW-30.04 added, since its step 5 and Done when write the joint
  "G-RUNG-62 synthetic arms" record covering .02–.05 (FW-31's entry, §16.9 "after G-RUNG-62's synthetic arms") while
  it depended only on .01 and .02; Inputs, references and the epic's Decomposition row name them; all eleven: `ts` and
  `run` added to the e2e log line; others unchanged: §16.9 (FACT, inputs, model, limits, energy-not-monotonicity,
  permission), the GF-74 DERIVATION values (1.739533, 2.866357, 2.398524; 1.398937, 1.952992, 1.998801; 0.233916,
  8.2%), G-RUNG-62's clauses and sealing order, KILL-RUNG-60 (Month 24, E036, fallback), PD-420, PROT-TACK-60 (§23.3,
  refusal "while G-RUNG-62 has not passed"), App. F UA-60 and §39.5 row 6, ADR-019, G-WEDGE-02 row 6 and G-WEDGE-04
  row 5 (§37.5) and §54.9's debond row all match; the Opens-on arm (c) condition is carried by FW-30.08's FW-35.03
  edge and the BD-403 shelved-input form; cc_f2's FW-30-P1 to P3 and Q1 to Q3 stand; logging: every child names its
  failing-run print
- FW-31 (7 children): FW-31.01: entry check (2) no longer offers "the wet panel's same-specimen record", since the wet
  panel (FW-31.04) is built after the synthetic arms and cannot open the branch (§16.9 "phase M4, after G-RUNG-62's
  synthetic arms. Entry also needs a measured surface liquid inventory"); it reads FW-35.01's series; FW-31.02: the
  Stefan fixture's measured-layer default drops the same downstream wet panel for FW-35.01's inventory; all seven:
  `ts` and `run` added to the e2e log line (not only FW-31.04); others unchanged: §16.9's wet-contact paragraph
  (Stefan F = 3πηR⁴ḣ/(2h³), ×16 and ×2 against ×2.828 and ×1, first demonstration), G-RUNG-492 (§16.9 and §50.2 rows),
  KILL-RUNG-492 (Month 30, E036, fallback), BET-491 (§2), PD-429, PROT-TACK-60's wet panel (§23.3), §54.7's "decided:
  measured, or `UNMEASURED-KILLED`" and §54.9's wet-contact row all match; `FCHEM-RUNG-OUT-OF-DOMAIN` is an existing
  §29.6 code; the FW-30.05 synthetic-arms edge now carries all four G-RUNG-62 arms; cc_f2's FW-31-P1 to P3 and Q1
  to Q3 stand (OPEN-OWN-08's 24-month cap removes M5, §54.6); logging: every child names its failing-run print
- FW-33 (9 children): FW-33.03: unit adds the conjugate-pair rejection (the third obligation §28A.1 names) and an
  honest control that compiles and reaches the scorer (CGR-06), one acceptance item appended; FW-33.04: Inputs name
  FW-21.05 (the experiment-selection pass and each action's `ExperimentActionSpec` cost coupling, §27.4), edge added;
  FW-33.06: property adds [U] arm-liveness fixtures for the margin and false-discovery arms, which G-GYM-494 leaves
  without a planted defect (always-accept fails the bound, accept-nothing stays within it, a catch-all restatement
  misses the margin), one acceptance item appended; .01, .02, .05, .07, .08, .09 unchanged: §28A.1 workbench and
  first-demonstration quotes, the 0.2851 and 0.1049 oracle values (recomputed), G-GYM-494 and KILL-GYM-494 rows,
  BET-494, §54.7's M5 kill line, §54.9 shelving and §56.7 item 5 state rules checked; "signatures" means residual
  signatures, no §47.3 issue; FW-33's Decomposition table omits the new FW-21.05 edge (epic left unedited); logging:
  every child names its failing-run print, .03 and .06 now with expected, actual and the sealed bound
- FW-32 (11 children): FW-32.01: edges to FW-16.04 (G-RUNG-51's moving-domain arm, PD-417) and FW-18.04 and FW-18.05
  (G-DUR-50 arms (a) and (b) on measured records) added beside the kept FW-16 and FW-18 epic edges, since its entry
  check reads exactly those records ("G-DUR-50 and G-RUNG-51 green", §39.3, §56.6); Inputs, references and the epic's
  Decomposition row and coverage line name them; cc_p4's FW-05.02 retarget kept; all eleven: `ts` and `run` added to
  the e2e log line; others unchanged: §39.3 (regime map, η = tanh φ/φ, φ ≤ 0.584, reactive transport, free acid
  activity, evidence-conditional `Crosslinking`), the DERIVATION values (φ 2.308, 3.033; η 0.924, 0.425, 0.328; 0.887,
  0.197, 0.096; 0.599; 64.0 kJ/mol; 1.95-fold), G-DUR-493 (§9.8 and §50.2), KILL-DUR-493 (Month 30, E036, fallback),
  BET-493 (§2), PD-428, the §29.6 codes used (`FCHEM-DUR-MECHANISM-CHANGE`, `-KINETICS-OWNER`, `-MECHANISM-UNRANKED`,
  `-BELOW-TESTED-T`, `-SERVICE-LIFE`) and §54.9's reaction–diffusion row all match; cc_f2's FW-32-P1 to P4 and Q1 to
  Q3 stand; logging: every child names its failing-run print
- FW-34 (10 children): FW-34.07: the measured transfer arm now tests the powered edge KILL-RUNG-495 names ("no
  powered edge on held-out manufacturing regimes for field-based transfer"), which the child scored only against
  tolerances; comparator [U], one acceptance item appended; FW-34.03: unit adds GF-76's film mean 0.388 (§20A.7);
  .01, .02, .04, .05, .06, .08, .09, .10 unchanged: §20A.5 (transfer, annex feedback path, BET-495, entry text),
  §20A.7 G-RUNG-495 synthetic and control arms, §50.2 row, GF-76 (0.933, 0.156; 0.232 and 0.545 recomputed),
  KILL-GYM-05's "≥ 10%" at equal compute (§26 and §51), KILL-RUNG-495, NONGOAL-08 and BET-495 checked; the annex
  takes no `crate:` label (not a §44.2 crate); logging: every child names its failing-run print
  - Question: KILL-RUNG-495's "powered edge ... for field-based transfer" names no comparator; default used:
    G-RUNG-40's transfer arm on the same held-out clusters, statistic, effect and power sealed in FW-34.07's
    analysis, unset = miss.
- FW-35 (7 children): FW-35.02–.07: e2e log field lists gain `ts` and `run`, so each names all fifteen §56.0
  fields; FW-35.01: step 2 named FW-35.04 as the scorer of the reserved counts; it is FW-35.03 (G-DUR-61 arm (c));
  others unchanged: §9.8 G-DUR-61 arms (a)–(e) and KILL-DUR-61 (quotes match), §50.2 and §51.1 rows, §54.9's
  surface-transitions module row (verbatim), §23.3 PROT-SURF-60, PROT-AGE-07 and PROT-SURF-01 refusals, §36.8 D11
  roles, §39.2 (ADR-060) later providers, §56.7 item 5 shelving, §54.0 rules 3 and 7 checked; every child states the
  "BD-403; rub and wipe series" precondition or inherits it from the child that does; cc_f2's FW-35-P1, -P2 and
  -Q1, -Q2 stand; logging: every child names its failing-run print
- FW-36 (10 children): unchanged: checked against §56.6 row 36, §17.1 (1-4 scale strings, network builder and
  `SpatialCure` text verbatim), §17.2 charge posture, §17.7 INV-RUNG-61, INV-RUNG-64 and KILL-RUNG-150, §48.5–§48.6
  rows CG2-60, CG2-61, CG3-60 and CG3-61 with PD-167, -168, -169, -415, -416 and -545 (quotes match), §18.5
  INV-RUNG-62 and G-RUNG-64's SR3 arm, §50.2 G-RUNG-05 and G-RUNG-64 rows, §51.1 KILL-RUNG-150 (verbatim, its
  "§56.7 item 5" included), §54.9's Spatial cure row; the opening precondition is stated first in every child;
  planted defects fail and honest controls pass in every gate child; `SpatialCure`'s shelved form is read at call
  time; cc_f3's FW-36-P1, -P2, -Q1, -Q2 stand; logging: every child names its failing-run print
- FW-41 (7 children): FW-41.06: the live M1 rerun now carries G-CLM-71's "mutant that scores the picks as if
  unselected" (fails the OC envelope), the ρ = 1.0, n_eff = 1.00 episode variant and the "registered hierarchical or
  finite-population analyses remain admitted once covered under §10.4" control (§6.9), which the child dropped; its
  failing-run print names the mutant; one acceptance item appended; .01–.05, .07 unchanged: the §56.6 row, K-PROMO
  (§7.2), G-CLM-71 and G-CLM-72 (§6.9, §50.2), INV-CLM-71, KILL-CLM-02 and its fallback, OPEN-CLM-01 and OPEN-CLM-70
  defaults, P-FCHEM-ADMIT-1 ("in full, including an independent acquisition commitment") and RULE 1.1 checked; BD-505
  is in BD-180's ancestry (no edge needed); logging: all fifteen fields present, every child names its failing-run
  print
- FW-42 (6 children): FW-42.02, FW-42.03: edges to BD-184.01 (the flagship-blind 6-part `FCHEM-GYM-EXTENSION-GAP`
  emitter both name as an input; inherited through BD-184 before, now documented); bodies unchanged; .01, .04–.06
  unchanged: the §56.6 row, §37.6's level-2 row (seven package parts), "Stable ids", "Gaps are contracts", the eighth
  kernel (INV-SUB-06), the G-GYM-102 paragraph and §50.2 row, BD-184's level-1 arm, INV-WEDGE-01, INV-SUB-05, §43.6
  and the BD-606/KILL-WK-03 host rule checked; outputs `Estimated`, no colour minted; cc_f3's FW-42-P1, P2, Q1, Q2
  stand; logging: all fifteen fields present, every child names its failing-run print
- FW-37 (11 children): FW-37.01: reuse at a different `KineticDynamicsSpec` now refuses (INV-RUNG-470: "A rate is
  reused only at an equal `KineticDynamicsSpec`"), code [U], with a unit test and failure row, one acceptance item
  appended; FW-37.10: the decision covers a host admitted with G-RUNG-66 passed but no measured in-family rates by
  the kill date (`UNMEASURED-KILLED`, `Unavailable`, [U] on E036 and §54.0 rule 3), with a validator plant, one
  acceptance item appended; .02–.09, .11 unchanged: §18.5 design, INV-RUNG-62, -63 and -470, G-RUNG-66 with GF-73
  (36.4835/D, ratio 10.000000, 10.5601/D and 3.455×, 37.088/D within 1.7%, 38.4/D at Δt·D = 10⁻³, all
  recomputed against each other) and PD-419, KILL-RUNG-151 (§18.5 and §51.1, quotes match), §54.9 lane and module
  rows, §12.2 slot row checked; "designed" in .02, .06, .11 is "stays designed", no §47.3 issue; hosts' children
  carry no edge to an unopened host, by design; logging: every child names its failing-run print
  - Question: INV-RUNG-470 names no refusal for reuse at a different `KineticDynamicsSpec`; default used:
    `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED` (FW-37.01).
  - Question: KILL-RUNG-151 does not name the admitted-host, no-measured-rates case; default used: the kill fires
    `UNMEASURED-KILLED`, `Unavailable` at its date (FW-37.10).
- FW-43 (9 children): FW-43.01: Inputs name FW-19.08 (G-RUNG-491's `UniformTSpatialSpecies` record, which its SRP
  primal-qualification default reads) and the edge is added; .02–.09 unchanged: the §56.6 row, §37.6's sensitivity
  extension (seven product fields, one-sided/generalized/unsupported outside smooth regions, FCHEMWK typed operations
  and checkpoint hashes, the fixed-budget TARGET, "no RECONV"), the G-GYM-102 fixture (`y = 2p + 3q`, JVP 8, inner
  products 32, `h = 1/8, 1/64, 1/512` within `10⁻¹²`, `abs(p)` pair `(-1, 1)`; recomputed), §43.5, §43.6, §50.2 and
  the A01-then-SRP order checked; sensitivities stay `Estimated`; cc_f3's FW-43-P1 to P3, Q1, Q2 stand; logging: all
  fifteen fields present, every child names its failing-run print
- FW-38 (12 children): FW-38.04, .05, .07: edge added to FW-03.01, the opening precondition their Inputs state first
  ("FW-03.01 built", cc_f3's FW-38-P1 default); as root children they had no path to it, so they and .06, .08, .09
  could start before it (lane 2 made the same fix for FW-10); others unchanged: §38.10 comfort mode (keys, owners,
  TASK-J-A-60-01, perception), §30.5 key and axis row, §26.6 G-GYM-61 and G-GYM-62 (a) and (b) (ED-17's θ̂ 3.6364
  recomputed as 8.0/2.2), §26.4 knob-flip return, INV-GYM-40, §50.2 G-GYM-60…62 rows, §51.1 KILL-GYM-150…152 and the
  three §54.9 module rows (quotes match) checked; the epic's Decomposition table omits the three new edges (epic
  left unedited); cc_f3's FW-38-P1, -P2 and -Q1…-Q4 stand; logging: every child names its failing-run print
- FW-44 (9 children): FW-44.06: "Signed §7.3 invalidation events" now quotes §47.3's meaning (a content-addressed
  record with author, reviewer and rationale; no signing keys) and §47.7 rule 4; FW-44.07: the `RightsRecord` [U]
  resolved to BD-550.01 and BD-550.02 (cc_f3's FW-44-Q2 left it to polishing), Inputs and references name them,
  edges added; FW-44.02: edges to BD-604 and BD-609, the inputs it names; .01, .03–.05, .08, .09 unchanged: the §56.6
  row, §29.7's capsule table and items 1–5, the G-GYM-103 paragraph and §50.2 row, OPEN-SUB-03, FD-09, §33.7 tiers
  and `FCHEM-DATA-RIGHTS-PURPOSE`, the `FCHEM-GYM-REPLAY-INCOMPLETE` coverage row and INV-IO-40 checked; the epic's
  Decomposition table omits the new edges (epic left unedited); cc_f3's FW-44-P2 (edge FW-10.07 → FW-44.07) is still
  unapplied: FW-10.07 depends only on BD-007 and FW-09.06; logging: all fifteen fields present, every child names its
  failing-run print
- FW-39 (8 children): FW-39.07: its property heading said "None" while the child's consistency check had no planted
  case; it now plants three inconsistent registers (a registered row with a `CriterionNotMet` or absent arm record, a
  missing argument digest, route (b) covering an unregistered row) against an honest one (CGR-06), one acceptance
  item appended; others unchanged: §6.4 routes (a)–(c) and the 1% island text, §6.9 G-CLM-71 arms (PD-170, PD-121,
  400 frames, ≤ 5 of 400, 0.99335, ED-20 ICC 0.9 and 1.0, M 20 → 10,000 at +1.8675 and +3.8516; quotes match),
  §50.2 row, OPEN-CLM-70 in §6.9 and §53.1 (default and month-18 deadline verbatim), ADR-072 checked; edges to
  BD-451.03, .04, .10 and BD-505 name the producing children; cc_f3's FW-39-P1, -P2 and -Q1 stand; logging: every
  child names its failing-run print
- FW-40 (7 children): FW-40.07: the close-out never listed pending items; step 3 now lists them with owner and
  date, never `PASS` (§54.0 rule 2; §56.0 rule 4), one acceptance item appended; others unchanged: §11.3 declared
  ambiguity sets (the four families, `AssumedAmbiguity`, the infimum rule, "robust to declared set S", the e = 3
  worked case; quotes match), §11.4 and §50.2 G-CLM-74 with PD-178, §29.6 CLM use row
  (`FCHEM-CLM-AMBIGUITY-UNDECLARED`), §7.6 `EvidenceActionPlan`, §27.4 and INV-WEDGE-01 checked; edges to BD-460.01,
  .03–.06 and BD-502 name the producing children; cc_f3's FW-40-P1, -P2, -Q1, -Q2 stand; logging: every child
  names its failing-run print
- FW-45 (11 children): FW-45.07, FW-45.08: one alignment space dropped from each 119-character code line (the §8.4
  `InstrumentCalibrationState` and `CalibrationActionKind` heads; text unchanged); the odd-backtick lines in .02, .07
  and .08 are code-fence lines, not broken spans; FW-45.06, FW-45.10: `crate:fchem-gym` added (their harnesses sit
  beside the sibling suites in `fchem-gym`'s gate tests); others unchanged: the §56.6 row, §24.3 item 4 (a)–(d) and
  the `MaterialFlowEffect` block (matches the plan), §26.5's deposit, §8.4 and §23.1 (DSC fixture: net VOI −5.0,
  +46.0000, +43.9968, Bayes errors 2.87e-7 and 3.17e-5, no-drift ≤ −3.90; recomputed), G-GYM-530 and G-GYM-531 §50.2
  rows, KILL-GYM-530 and -531 with fallbacks, BET-530 and -531, PD-448, PD-449 and the coverage rows checked; cc_f3's
  FW-45-P1 to P3 and Q1 to Q3 stand; logging: all fifteen fields present, every child names its failing-run print
- FW-46 (13 children): FW-46.03: its §47.3 quote ("Wherever this plan calls a record signed ...") is not in the plan;
  replaced with §47.3's text ("The system holds no long-lived secrets: no credentials, signing keys or passwords" and
  the attestation "is an immutable content-addressed record carrying author, reviewer and rationale") beside §47.7
  rule 4; FW-46.01: INV-WEDGE-03's "signed" now carries that meaning and rule 4; FW-46.05: step 2's "signed" adds rule
  4; FW-46.10: the conservation obligations and planted defects (solvent mass, contact non-penetration), which §37.6
  leaves open, are marked [U] with the same default; FW-46.07: a stray space in a §37.6 quote removed; .02, .04, .06,
  .08, .09, .11–.13 unchanged: the §56.6 row, §29.7 item 2 (`S_cal`, 4.0 over 20.0 and 30.0), §37.6's pathway and
  five declarations, G-GYM-532 and G-GYM-533 §50.2 rows, KILL-GYM-532 and -533 with fallbacks, BET-532 and -533,
  INV-WEDGE-03, INV-IO-40, the G-GYM-510, G-SUB-103 and G-DATA-93 quotes checked; FW-47.01, FW-48.01 and FW-48.05's
  audit "signed" flags are "designed" (no issue); cc_f3's FW-46-P1 to P3 and Q1 to Q4 stand; logging: all fifteen
  fields present, every child names its failing-run print
- FW-47 (5 children): FW-47.02: the unit test now uses App. E.15's RT·ln(24.47) = 1.894 kcal·mol⁻¹ (the child's
  RT·ln(24.5) gives 1.895, so the test would have failed; recomputed); FW-47.03: the reserve default is defined as 10%
  of the cap (phases below 3,240 s), the only reading that reproduces §18.1's 4,628 gradients and 324 s (10% on top
  of the estimate gives 4,675), one acceptance item appended; .01, .04, .05 unchanged: the §56.6 row, G-RUNG-08 and
  KILL-RUNG-05 (§18.1), §54.9's SRM-QM row, ADR-062, INV-RUNG-62, INV-RUNG-63, INV-RUNG-06, G-RUNG-64 and G-RUNG-65
  (§18.5, §50.2), §18.1's cost band (4,550 s, 5,142, 910 s) and `Underpowered` (§54.0) checked; computed descriptors
  stay `Estimated` at the Ordinal ceiling; cc_f3's FW-47-P1 and Q1 to Q3 stand; logging: all fifteen fields present,
  every child names its failing-run print
- FW-48 (8 children): FW-48.02: step 2 named FW-48.04 (`ResumableStudy`) as the admission rule; corrected to
  FW-48.05; .01, .03–.08 unchanged: the §56.6 row, OPEN-OWN-02 and its default (§53.2), BD-070, §46.8's object table,
  approval paragraph, fail-closed default and G-SUB-102 text (three 60 s attempts, 120 s budget, multiday restart),
  §50.2's G-SUB-102 row, ADR-102, §46.2, §17.7's chains row and INV-RUNG-62 checked; "signed" flags on .01 and .05
  are the word "designed"; .02 already states §47.3 (no signing keys) and §47.7 rule 4; cc_f3's FW-48-P1, P2 and
  Q1, Q2 stand; logging: all fifteen fields present, every child names its failing-run print
- FW-49 (6 children): unchanged: the §56.6 row ("—" opens; "Each exit record" closes), G-WK-02's D-011 union,
  KILL-WK-02's streak and the KILL-WK-03 form, OPEN-SUB-04's default, §37.3 receipts and KILL-WEDGE-10's 14-day
  freeze, INV-WEDGE-04, §41.6 rules 1–6 (one window every 4 weeks as TARGET, one PR, hold the old pin), KILL-SUB-02,
  §0.2's seven items, §29.6's catalogue, §54.0 rules 5 and 6, §53.0 rule 4, G-PORT-100 to -102 and the M3 and M4
  owner rulings (§54.5, §54.6, OPEN-OWN-08's cap) checked against the plan text; no cadence beyond the plan's; every
  input bead (BD-173, BD-068, BD-112, BD-004 to -006, BD-010, BD-605, BD-179, BD-311) has its edge; logging: all
  fifteen fields present, every child names its failing-run print

## Summary

245 of the 428 children and 11 epics changed in body, acceptance or edges (each with an `R3 cc_p4` note), and 344
children gained `crate:` labels (the label-only ones have a note too). 45 of the 49 families changed; FW-02, FW-03,
FW-36 and FW-49 stand unchanged. The audit undercounted two gaps, which the lanes closed in full: every child of
FW-26 to FW-32 and of FW-35.02 to .07 had left `ts` and `run` out of its §56.0 field set (not only FW-27.02, FW-29.03
and FW-31.04), and many more of cc_f1's children than listed never said what a failing run prints. A strict re-audit
of the live beads finds all fifteen §56.0 fields, the child's own `bead` ref and a failing-run line in every one of
the 428 children. FW-01.06's and FW-45.02, .07, .08's odd-backtick lines are code-fence lines, not broken spans.

Edges added this round (no edge removed except the two the rulings retarget):
- the two ruled retargets: FW-14.01 → FW-12.08 (was the FW-12 epic); FW-32.01 → FW-05.02 (was the FW-05 epic);
- lane 2: FW-10.02, FW-10.07, FW-10.08 → FW-09.06 (the row's sealed registration or no-ER-V disposition);
- lane 3: FW-18.02 → BD-403.05, BD-403.06; FW-18.03 → BD-403.02; FW-21.11 → BD-128; FW-24.01 → the FW-19, FW-21 and
  FW-23 epics (as its Inputs name them); FW-24.02 → FW-24.01; FW-24.12 → FW-24.04;
- lane 4: FW-30.05 → FW-30.03, FW-30.04; FW-32.01 → FW-16.04, FW-18.04, FW-18.05;
- lane 5: FW-33.04 → FW-21.05; FW-38.04, FW-38.05, FW-38.07 → FW-03.01 (their stated opening precondition);
- lane 6: FW-42.02, FW-42.03 → BD-184.01; FW-43.01 → FW-19.08; FW-44.02 → BD-604, BD-609; FW-44.07 → BD-550.01,
  BD-550.02.

Every epic whose children gained an edge names it in its Decomposition table (FW-10, FW-14, FW-18, FW-21, FW-24,
FW-30, FW-32 by the lanes; FW-33, FW-38, FW-42, FW-43, FW-44 by cc_p4).

## Proposals

Each is a plan defect; its default stands in the beads until the proposals cycle rules. cc_f1's, cc_f2's and cc_f3's
D1f proposals for these families are not re-raised (most are in `D1_PROPOSALS.md`).
- **P-L2-1 (G-RUNG-50's dissipation clause has no planted defect).** FW-16.06 needs a live planted test for
  "dissipation is non-negative once transport is coupled" (CGR-06); the plan names none, so the child carries a [U]
  wrong-sign mobility fixture. Plan text (§16.7, G-RUNG-50 row): "total mass closes; dissipation is non-negative once
  transport is coupled." → "total mass closes; dissipation is non-negative once transport is coupled, and a planted
  wrong-sign mobility (flux up the μ gradient) fails.", with a PD id the lead mints, also named in §56.6 row 16's
  Closes-on cell beside "(PD-417 fails)".
- **P-L3-1 (G-RUNG-491's M3 arm has no planted defect).** §56.0 rule 4 and CGR-06 need one per live arm. FW-19.08
  plants, as a [U] default, a provider that returns a uniform profile at the mean, which must fail GF-76's Bi_m = 10
  substrate (0.783) and surface (0.114) values and the cure profile (0.933 surface, 0.156 substrate). Plan text
  (§50.2, G-RUNG-491's M3 clause): add "; a planted provider that reports a uniform profile at the profiled mean fails
  the substrate and surface values".
- **P-L3-2 (stale row pointers in the forward epics).** 46 of the 49 FW epic bodies say "row at line N" with N six
  lines before where the §56.6 row now sits (FW-24: 14177, the row is at 14183), because `import_beads.py forward`
  (`do_forward`, L697) writes the line number at import and the plan has grown since. The plan beads' "table row at
  line" pointer has the same property. Proposed: the importer cites the row by its Phase and Work text, or the lead
  refreshes the pointers in one sweep after the D1 plan edits land. No plan text changes.
- **P-L5-1 (G-GYM-494's margin and false-discovery arms have no planted defect).** FW-33.06 now carries [U] fixtures:
  an always-accept workbench on the in-bank worlds (must exceed the bound and fail), an accept-nothing control (stays
  within it), and an amendment that restates the catch-all (must not beat it by the margin). Plan text (§50.2,
  G-GYM-494 row): "in worlds whose truth is in the bank, accepted amendments stay within the sealed false-discovery
  bound;" → "... bound (a planted always-accept workbench exceeds it and fails; a planted catch-all restatement does
  not beat the catch-all by the margin);", with PD ids the lead mints beside cc_f3's FW-33-P2.

## Questions for the lead

Each carries the fail-closed default used.
1. **FW-14.01's ruled edge against D1P-049.** The ruling retargeted FW-14.01's edge from the FW-12 epic to FW-12.08,
   FW-12's close-out, which runs G-WEDGE-05 (done). D1P-049, accepted in the D1 proposals cycle, removes G-WEDGE-05
   from §56.6 row 14's Opens-on cell to break a self-blocking cycle (Closes-on records OPEN-DUR-80's default "at the
   G-WEDGE-05 exit"), and the D1 bead integration has already rewritten FW-14.01's clause line to the amended cell;
   the plan row still reads "G-WEDGE-05", and FW-14.01's Inputs and edge still wait on it. Default used: the ruled
   edge and the Inputs bullet stand (waiting longer is fail-closed); whoever applies D1P-049 retargets the edge to the
   FW-12 child that starts the M5 DUR2/DUR3 series (FW-12.04 or FW-12.05) and rewrites the Inputs bullet.
2. **Whole-epic edges.** FW-24.01 (FW-19, FW-21, FW-23), FW-24.03 (FW-22, FW-23), FW-24.04 to .07 and .11 (FW-21),
   FW-24.10 (FW-19, FW-22), FW-24.12 (FW-23) and FW-32.01 (FW-16, FW-18) depend on whole FW epics; by containment
   each waits for that epic's whole subtree and its formal close. No ruling names them and polishing removes no edge.
   Default used: they stand; FW-32.01 now also has edges to the exact producing children (FW-16.04, FW-18.04,
   FW-18.05), so narrowing it later loses nothing.
3. **FW-10.07 → FW-44.07 (cc_f3's FW-44-P2; D1_PROPOSALS.md says "add polishing cross-reference").** Not added:
   FW-44 opens only on "BD-610's dependency query; FD-09 admitted", and FD-09 waits on OPEN-SUB-03, so the edge could
   hold FW-10.07's M4 verification bundle (which §56.6 row 10 requires "completed independently of ER-V") behind a
   row that may never open. Default used: no edge; FW-10.07 adopts FW-44.07's export format by citation when FW-44
   has opened, and the bundle never waits for it.
4. **Over-width lines from the concurrent D1 integration.** 62 lines over 118 characters in forward children sit in
   text the D1 bead integration added ("beads D1, D1P-0NN"); none is in this round's edits. Default used: left to
   that integration, which is still writing these bodies, so a rewrap here could race it.
5. **FW-01.09's title** calls CG2-08 "the G-RUNG-05 arm", but §17.6 and §50.2 list G-RUNG-05's members as
   "CG2-03…05" and §48.14's M3 row adds CG2-08 as a separate tier gate. Default used: the body governs (CG2-08 counts
   in FW-01.14's 74-gate census only); polishing changes no title.
6. **FW-14.03 and FW-14.05 consume each other's records** (field anchors; prognoses), with no edge either way, and
   either edge would starve the other. Default used: they run concurrently, and FW-14.06, which depends on both,
   joins the anchor scores to the series.
7. **FW-16.06's dissipation fixture** said it was "listed as a proposal" and none was. Default used: the [U] fixture
   stands; P-L2-1 is that proposal.
8. **FW-19.08's planted defect for G-RUNG-491's M3 arm.** Default used: the uniform-profile provider of P-L3-1, [U];
   the appended acceptance item governs.
9. **FW-20.06's acceptance item 1** lists `UNMEASURED-KILLED` with "Unavailable, AwaitingAcquisition or
   Underpowered", omitting §54.0 rule 7's fourth disposition `OperationallyBlocked`. Default used: the body names all
   four, and appended item 4, which names item 1 and supersedes its list, governs.
10. **FW-34.07's comparator for KILL-RUNG-495's transfer edge** ("no powered edge on held-out manufacturing regimes
    for field-based transfer" names no comparator). Default used: G-RUNG-40's transfer arm on the same held-out
    clusters, with statistic, effect and power sealed in FW-34.07's analysis; unset counts as a miss.
11. **FW-37.01's refusal for reusing a rate at a different `KineticDynamicsSpec`** (INV-RUNG-470 names a code only for
    undeclared dynamics). Default used: `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`.
12. **FW-37.10: host admitted and G-RUNG-66 passed, but no measured in-family rates by the kill date.** KILL-RUNG-151
    names "misses measured in-family rates" and "never admitted", not absent data. Default used: the kill fires
    `UNMEASURED-KILLED`, status `Unavailable` (E036; §54.0 rule 3), never `MEASURED-MISS`.
13. **FW-46.10's conservation obligations and planted defects** for the third-domain package (§37.6 says only
    "conservation obligations" and "known-answer and planted-defect fixtures"). Default used: solvent mass across the
    network and the transport domain, and contact non-penetration, with a solvent-mass leak and a contact penetration
    as the planted defects, marked [U].
14. **FW-47.03's "10% reserve"** (§18.1): 10% of the cap or 10% added to the estimate? Default used: 10% of the RULE
    1.1 cap (phases below 3,240 s), the only reading that reproduces §18.1's 4,628 gradients at 0.70 s and its 324 s
    bound for ×10 sampling (10% added to the estimate gives 4,675).

## Checks

Run 1, after all six lanes and cc_p4's last body and edge edits:
- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `VERIFY OK: br equals
  the plan (ids, titles, blocks edges); no cycles; every issue has a BD, WP or FW id; epics, children and their edges
  follow DECOMPOSE_BRIEF.md`; issues by kind: child 2276, fw 49, fwchild 428, plan 258, wp 41; 258 plan beads with
  689 edges, and 689 blocks edges between BD issues in br.
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `258 beads; 258 pass; 0
  still skeletons; 0 with problems`; hierarchy: `2704 children; 0 with problems`.
- `br dep cycles --json`: `"count":0`.

Run 2, minutes later, after the crate-label notes (notes only), while the D1 proposals integration was editing the
plan (uncommitted: 45 insertions, 36 deletions in the plan, 38 "beads D1" cites):
- `verify`: `VERIFY FAILED`: the plan now has 693 edges; `edges in the plan but not br: [('BD-064', 'BD-059'),
  ('BD-071', 'BD-017'), ('BD-074', 'BD-064'), ('BD-106', 'BD-102')]`; BD-135 and BD-142 "Done-when text not present
  verbatim".
- `lint`: `258 beads; 250 pass; 0 still skeletons; 8 with problems` (BD-004, BD-088, BD-119, BD-135, BD-136, BD-142,
  BD-351, BD-450: "Done-when text not present verbatim"); hierarchy: `2704 children; 0 with problems`.
- `br dep cycles --json`: `"count":0`.

Every run-2 failure is a plan bead outside this partition whose plan row the D1 integration has changed but not yet
applied to `br` (§56 table edges and Done-when cells). This round edited no plan bead, no plan edge and no plan text.
The forward set passes both runs.
- cc_p4's strict re-audit of the 428 live forward children (scratch `audit2.py`): every child has the fifteen §56.0
  fields, its own `bead` ref, a failing-run line and one `kind:` label; every cited gate, kill, OPEN, invariant,
  planted-defect, ADR and refusal id exists in the plan; every COVERAGE_CLOSURE row an FW family owns is carried.

PASS BEADS R3 cc_p4 DONE
