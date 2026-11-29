# Beads round 1 (elaboration): cc_b3

Agent: cc_b3 (Claude Code, Opus 5.5). Brief: `planning/beads/BEADS_BRIEF.md`. Plan: the frozen PLAN_R7 (v0.9), read
only; no plan edit, no `br create`/`close`/`delete`/`reopen`, no status change, no `br dep` change, no `--force`, no
`--acceptance-criteria`, no file deleted. Work split: cc_b3 itself wrote BD-401 … BD-122 (15 beads, table rows 1–15);
two forks, never more than two subagents at once, wrote BD-610 … BD-131 (16) and BD-132 … BD-142 (16). Every bead's
progress block was appended to this log as its `br update` succeeded; this final form replaces those blocks with the
sections the brief asks for, carrying every proposal and question.

## Partition

`planning/beads/partitions/R1_cc_b3.txt`: 47 beads, all §56.4 (M1), in table order:
BD-401, BD-114, BD-350, BD-116, BD-117, BD-118, BD-119, BD-402, BD-120, BD-451, BD-452, BD-121, BD-554, BD-555,
BD-122, BD-610, BD-123, BD-124, BD-126, BD-453, BD-559, BD-560, BD-125, BD-557, BD-127, BD-556, BD-128, BD-454,
BD-129, BD-130, BD-131, BD-132, BD-133, BD-134, BD-351, BD-186, BD-135, BD-136, BD-137, BD-138, BD-139, BD-140,
BD-141, BD-185, BD-193, BD-300, BD-142.

## Beads (one line per bead, table order)

Counts are read back from `br show --json` after the last update. "Items" counts the acceptance list: the imported
Done-when stays first and unchanged, and the rest were appended with `--add-acceptance`. Each bead went from skeleton
to full body and has exactly one `kind:` label and one `R1 cc_b3` notes line.

- BD-401 (fc-bd-401-tly): full body (185 lines); kind:code, crate:fchem-rung-gc; 13 items (12 appended).
- BD-114 (fc-bd-114-45p): full body (177 lines); kind:code, crate:fchem-rung-gc; 12 items (11 appended).
- BD-350 (fc-bd-350-uth): full body (176 lines); kind:code, crate:fchem-claim; 13 items (12 appended).
- BD-116 (fc-bd-116-g1o): full body (188 lines); kind:code, crate:fchem-rung-network; 14 items (13 appended).
- BD-117 (fc-bd-117-r78): the `EXAMPLE_BODIES.md` reference body (199 lines), re-checked against PLAN_R7 and applied
  unchanged: Done-when cell byte-equal; §10.5 counts recomputed (n = 37, k = 34 at α 0.05: tail 0.0450, power 0.888;
  n = 31–36 below 0.80; α 0.025: n = 41 → 38 at 0.853); §12.5, the §25.5 `UtilityComparison` fields and the §50.2
  G-RUNG-06 row match; kind:gate, crate:fchem-arena, crate:fchem-claim; 14 items (13 appended).
- BD-118 (fc-bd-118-bam): full body (128 lines); kind:gate; 6 items (5 appended).
- BD-119 (fc-bd-119-cnj): full body (140 lines); kind:probe; 8 items (7 appended).
- BD-402 (fc-bd-402-oqq): full body (137 lines); kind:gate; 10 items (9 appended).
- BD-120 (fc-bd-120-h2g): full body (135 lines); kind:gate; 8 items (7 appended).
- BD-451 (fc-bd-451-gpa): full body (154 lines); kind:code, crate:fchem-claim; 11 items (10 appended).
- BD-452 (fc-bd-452-bqw): full body (145 lines); kind:code, crate:fchem-claim; 10 items (9 appended).
- BD-121 (fc-bd-121-j4i): full body (128 lines); kind:code, no crate label (the tool's home is not named: BD-121 P2);
  6 items (5 appended).
- BD-554 (fc-bd-554-afx): full body (162 lines); kind:code, crate:fchem-formulation; 12 items (11 appended).
- BD-555 (fc-bd-555-r02): full body (140 lines); kind:code, crate:fchem-packs; 9 items (8 appended). The body was
  re-applied once with `--description-file` only, to remove a false claim that BD-039 and BD-055 are ancestors.
- BD-122 (fc-bd-122-qdp): full body (120 lines); kind:gate; 6 items (5 appended).
- BD-610 (fc-bd-610-wug): full body (172 lines); kind:gate, crate:xtask; 14 items (13 appended).
- BD-123 (fc-bd-123-9lu): full body (124 lines); kind:owner-ruling; 7 items (6 appended).
- BD-124 (fc-bd-124-5pv): full body (118 lines); kind:gate; 7 items (6 appended).
- BD-126 (fc-bd-126-7ww): full body (133 lines); kind:gate, crate:fchem-packs; 7 items (6 appended). The body was
  republished once to name `FCHEM-DATA-AXES-MISSING`.
- BD-453 (fc-bd-453-piz): full body (146 lines); kind:code, crate:fchem-specimen; 9 items (8 appended).
- BD-559 (fc-bd-559-r1j): full body (125 lines); kind:code, crate:fchem-vv; 10 items (9 appended).
- BD-560 (fc-bd-560-821): full body (135 lines); kind:code, crate:fchem-vv; 11 items (10 appended).
- BD-125 (fc-bd-125-6fz): full body (138 lines); kind:data; 8 items (7 appended).
- BD-557 (fc-bd-557-413): full body (147 lines); kind:code, crate:fchem-packs, crate:fchem-specimen; 10 items
  (9 appended).
- BD-127 (fc-bd-127-p62): full body (132 lines); kind:code, crate:fchem-packs; 7 items (6 appended).
- BD-556 (fc-bd-556-dha): full body (112 lines); kind:code, crate:fchem-packs; 9 items (8 appended).
- BD-128 (fc-bd-128-22d): full body (132 lines); kind:code, crate:fchem-claim, crate:fchem-protocol; 10 items
  (9 appended). G-DATA-12 fixture (ii) recomputed with scipy NNLS: E_∞ 0.97712, max rel E′ 1.548 %, max |ΔE″| 0.0261,
  weights 0.98325 at 1.0 s and 1.04619 at 1.77828 s, in agreement with §36.
- BD-454 (fc-bd-454-fmvl): full body (114 lines); kind:code, crate:fchem-registry; 8 items (7 appended).
- BD-129 (fc-bd-129-xknn): full body (125 lines); kind:journey; 8 items (7 appended).
- BD-130 (fc-bd-130-zkt7): full body (149 lines); kind:journey; 8 items (7 appended). GF-02b recomputed
  ((1000·34 + 3000·24)/4000 = 26.5 °C).
- BD-131 (fc-bd-131-zhte): full body (113 lines); kind:journey; 6 items (5 appended).
- BD-132 (fc-bd-132-v9pc): full body (184 lines); kind:journey; 11 items (10 appended).
- BD-133 (fc-bd-133-7mtl): full body (155 lines); kind:gate; 10 items (9 appended).
- BD-134 (fc-bd-134-3ny7): full body (148 lines); kind:gate, crate:fchem-rung-gc; 10 items (9 appended).
- BD-351 (fc-bd-351-g315): full body (147 lines); kind:code, crate:fchem-protocol; 11 items (10 appended).
- BD-186 (fc-bd-186-o145): full body (148 lines); kind:journey; 11 items (10 appended).
- BD-135 (fc-bd-135-qdmm): full body (119 lines); kind:gate; 9 items (8 appended).
- BD-136 (fc-bd-136-cez7): full body (159 lines); kind:gate; 12 items (11 appended). Every M1 gate's producer bead
  was checked against BD-136's ancestor set; all are present (BD-048, BD-077, BD-079, BD-081, BD-088, BD-089, BD-101,
  BD-105, BD-114, BD-116, BD-125, BD-502, BD-505); 17 + CGR-80 = 18 additions, 29 + 18 = 47 live, as §48.14 states.
- BD-137 (fc-bd-137-stzf): full body (114 lines); kind:gate; 9 items (8 appended).
- BD-138 (fc-bd-138-xn2k): full body (99 lines); kind:gate; 7 items (6 appended).
- BD-139 (fc-bd-139-8gsk): full body (104 lines); kind:owner-ruling; 9 items (8 appended); the eight appended items
  match §54.13's "Recorded by BD-139" rows (OPEN-OWN-14 shared with BD-011).
- BD-140 (fc-bd-140-eoqp): full body (101 lines); kind:ask; 6 items (5 appended).
- BD-141 (fc-bd-141-r7lw): full body (105 lines); kind:infra; 8 items (7 appended).
- BD-185 (fc-bd-185-kj94): full body (114 lines); kind:gate, crate:fchem-protocol; 9 items (8 appended).
- BD-193 (fc-bd-193-wn2t): full body (130 lines); kind:gate; 10 items (9 appended).
- BD-300 (fc-bd-300-1dys): full body (134 lines); kind:journey (the trace-0 fixture); 9 items (8 appended).
- BD-142 (fc-bd-142-vjyv): full body (195 lines); kind:exit; 10 items (9 appended). The body covers all 33 blockers
  (a table of what each contributes), rows 1–9 with their fallbacks and producers, the BD-016, BD-082 and BD-183
  records, every §54.3 kill check by name, the M1 gates outside the wedge rows and the defaults in force. Every
  producer cited is an ancestor (BD-016, -045, -068, -078, -079, -081, -088, -089, -122, -124, -125, -130, -132,
  -133, -136, -183, -452).

## Proposals

### Summary for the lead

Recurring patterns:
- **An e2e or input provider that is not an ancestor:** BD-350, BD-117, BD-451, BD-452, BD-554, BD-555, BD-122,
  BD-125, BD-351, BD-556, BD-454, BD-130, BD-131, BD-132, BD-300.
- **A refusal named with no §29.6 code:** BD-114 P1, BD-117 P2, BD-126 P2, BD-133 P1, BD-139 P1, BD-193 P1,
  BD-452 P2.
- **A gate with no planted-defect id:** BD-118 P2, BD-120 P1, BD-122 P2, BD-124 P1, BD-126 P3.
- **A code bead with no `e2e:` stage:** BD-127 P1, BD-128 P1.
- **The wedge-1A coupon has no journey id or directory:** BD-401 P2, BD-114, BD-133 P3.

Every proposed edge, checked against §56's table, the ancestor sets and §55.1's "Draws on" column:

| Proposal | Edge | WPs | §55.1 | Cycle |
|---|---|---|---|---|
| BD-401 P1 | BD-401 → BD-182 | WP-11 → WP-01 | already listed | none (BD-182 is above BD-401) |
| BD-555 P2 | BD-555 → BD-039 | WP-34 → WP-02 | already listed | none (BD-039's ancestors are BD-038's) |
| BD-122 P1 | BD-122 → BD-039 | WP-34 → WP-02 | already listed | none; covered transitively if BD-555 P2 is accepted |
| BD-559 P1 | BD-559 → BD-555 | WP-34 → WP-34 | same WP | none |
| BD-557 P1 | BD-557 → BD-453 | WP-08 → WP-03 | already listed | none |
| BD-131 P1 | BD-131 → BD-100 | WP-33 → WP-20 | already listed | none |
| BD-136 P1 (option) | BD-136 → BD-134 | WP-28 → WP-11 | already listed | none |
| BD-300 P1 | BD-300 → BD-452, BD-557 | WP-40 → WP-05, WP-08 | **not listed**: WP-40 draws on WP-07, 10, 12, 13, 14, 19, 31, 32, 33, 35, 38 | none |

Edges rejected because they cross §55.1 (each proposal rewords the clause instead): BD-610 → BD-057 (WP-37 → WP-28),
BD-117 → BD-116 (WP-10 → WP-12), BD-451 → BD-116 (WP-05 → WP-12), BD-452 → BD-067 (WP-05 → WP-32), BD-554 →
BD-452 (WP-02 → WP-05), BD-125 → BD-088 (WP-34 → WP-18), BD-556 → BD-100 (WP-09 → WP-20), BD-454 → BD-086 (WP-09 →
WP-18), BD-130 → BD-110 (WP-32 → WP-29). BD-350 → BD-116 would form a cycle (BD-116 depends on BD-350).

### BD-401
- `BD-401 P1 (missing dependency)`: §14.1 makes each group "a SMARTS pattern from the admitted subset" and the
  Done-when's correction terms carry SMARTS, but the subset and matcher are BD-182's, and BD-182 is not an ancestor
  of BD-401 (only of BD-114). Plan text: `| BD-401 | … | WP-11 | BD-113 |`. Proposal: Depends on `BD-113, BD-182`.
  WP-11 draws on WP-01 (§55.1), so the draws-on check passes.
- `BD-401 P2 (plan gap)`: the `e2e:` stage "the wedge-1A coupon screen" has no `data/journeys/` directory in §37.2
  and no row in §37.4's journey register; WP-31 lists "wedge-1A coupon" only. Proposal: name the coupon's journey id
  and directory in §37.2/§37.4 (BD-113's first receipt "wedge-1A Tg coupon" and BD-182's and BD-114's e2e use it too).

### BD-114
- `BD-114 P1 (plan gap)`: §14.4 lists "a homopolymer result quoted for a crosslinked network" as a failure mode, but
  no refusal code or gate catches it. Proposal: state in §14.1 that a card's domain statement excludes networks, so
  `FCHEM-RUNG-OUT-OF-DOMAIN` [301] applies (the body uses that reading as its default).
- Shares BD-401 P2 (the wedge-1A coupon journey directory).

### BD-350
- `BD-350 P1 (missing dependency)`: the Done-when ends "e2e: `J0-network`/network logs the plateau bracket's
  semantics and a refused G_N → `e_inf` fill", but the bracket's provider is `fchem-rung-network` (BD-115, BD-116),
  BD-116 depends on BD-350, and §37.4 reads "Network stages `Absent` until then". Proposal: state in the cell that
  the e2e uses a fixture `SlotClaim` with the plateau semantics, and that BD-116's e2e reruns it on the real
  bracket (an edge to BD-116 would make a cycle).

### BD-116
- `BD-116 P1 (plan gap)`: §15.3's DESIGN (INV-RUNG-11) says "SR1b emits a G_N bracket only when a method-keyed
  measured Tg band for the family lies below the use-temperature band by a declared margin; otherwise it refuses with
  `FCHEM-RUNG-PLATEAU-PREMISE`", but no §56 Done-when cell names the premise check or that code, and BD-116 is the
  bead that emits the bracket. Proposal: add "the plateau premise checked or refused (`FCHEM-RUNG-PLATEAU-PREMISE`;
  INV-RUNG-11)" to BD-116's cell, and fix the margin or give it an OPEN item. The body carries it as in scope.
- `BD-116 P2 (plan gap)`: CG0-11's rational gel-point fixture is named but not specified (only the irrational
  r = 1/2, f_w = g_w = 3 case is). Proposal: state one rational fixture in §48.3.

### BD-117
The reference body's P1–P4, carried unchanged:
- `BD-117 P1 (missing dependency)`: the `J0-network` e2e's Rank-slot provider is `fchem-rung-network` (BD-115,
  BD-116), not an ancestor; §37.4 "Network stages `Absent` until then". Name a fixture provider in the cell, or add
  an edge to BD-116 (crosses WP-10 → WP-12, which WP-10's draws-on list (WP-05, WP-19, WP-26) lacks).
- `BD-117 P2 (plan defect)`: "a planted underpowered test is refused", but §29.6 holds no code; §12.5 item 4 gives
  `Pending` and §10.5 says such a design "is not run". Mint a code or state that `Pending` is the refusal.
- `BD-117 P3 (plan gap)`: §12.5 item 2b requires NULL-2 and NULL-R among the arms, but ADR-016.4 puts NULL-2 and
  NULL-R at M2. State how an M1 record lists arms that do not exist yet.
- `BD-117 P4 (missing dependency)`: arms (a) and (b) are stated as probabilities, but BD-505's OC-envelope driver
  (CGR-80) is not an ancestor. Fix a deterministic realisation in G-RUNG-06's text, or add the edge; state the
  joint law behind "95 %" (independent per-unit errors give 0.9526).

### BD-118
- `BD-118 P1 (plan gap)`: G-RUNG-10 requires "a measured, batched worker round trip (cold, warm, cancel, replay)",
  but BD-082's G-WK-07 receipt measures "cold and warm start, per-item round trip … and overhead" only; no receipt is
  named for the cancel and replay timings. Proposal: name the receipt (G-WK-07 extended, or G-WK-06 and the CG4-03
  cancel test) in G-RUNG-10's §50.2 row. Default used: the cost stays withheld until all four are measured.
- `BD-118 P2 (plan gap)`: G-RUNG-10 names no planted-defect id, no publication surfaces and no withheld-cost
  representation. Proposal: mint a PD id for "per-candidate worker cost published before the measured round trip".

### BD-402
- `BD-402 P1 (plan defect)`: §17.1 says "An NVT or NPT result is admissible only from a sampler that passed
  G-VV-CG2-61 and G-VV-CG3-60 at its convention vector", but G-VV-CG3-60 is `fchem-rung-md`, M3 (§48.6), and §17.3
  and BD-120 license the pilot density on BD-402's CG2-61 arms alone. Proposal: state in §17.1 that the W7 pilot
  density needs the CG2-61 pilot arms only, or add CG3-60 pilot arms to BD-402.
- `BD-402 P2 (plan gap)`: CG2-61 and the Done-when name the kinetic-energy mean and variance and MC detailed balance
  without the known-answer formulas or a planted defect for detailed balance; the body uses the canonical
  (N_f/2)k_BT and (N_f/2)(k_BT)², marked deduced. Proposal: state them in CG2-61.

### BD-120
- `BD-120 P1 (plan gap)`: G-RUNG-07 names no planted defect, and the reference liquid, its admitted value and its
  stated uncertainty are open (OPEN-RUNG-01 covers only the parameter source). Proposal: name the alkane and its
  reference in §17.3, or add an OPEN item with a deadline before the run.

### BD-451
- `BD-451 P1 (missing dependency)`: the e2e "`J0-network`/network ranks a shortlist picked by a fixture optimizer"
  needs a network-stage provider, but `fchem-rung-network` (BD-116) is not an ancestor of BD-451 (deps BD-450,
  BD-505) and §37.4 keeps network stages `Absent` until it lands. An edge BD-451 → BD-116 would cross WP-05 → WP-12,
  which WP-05's draws-on list (WP-03, WP-27, WP-28) lacks. Proposal: state in the cell that the shortlist is scored
  by a fixture model and that BD-129 reruns the check on the real network stage.

### BD-452
- `BD-452 P1 (missing dependency)`: the e2e "`J0-touch`/latent budget writes its named sources" needs the latent
  budget stage, which is BD-067's ("latent budget Prior with `EstimatedDeclaration`"), and BD-067 is not an ancestor
  of BD-452 (deps BD-450 only). An edge BD-452 → BD-067 crosses WP-05 → WP-32, which WP-05's draws-on list (WP-03,
  WP-27, WP-28) lacks. Proposal: state that the e2e drives `fchem-claim::budget` on the journey's ingredient inputs
  directly and that BD-067's stage reruns it, or route through an existing ancestor.
- `BD-452 P2 (plan gap)`: G-CLM-73 says "unit or sensitivity mis-scaling refuses" with no §29.6 code. Proposal: name
  the code (or the fs-qty error) in §6.9.

### BD-121
- `BD-121 P1 (plan defect)`: KILL-DATA-02 (§34.5, §51.1) drops "a source whose resolved two-key disagreement exceeds
  the OPEN-OWN-11 threshold", but OPEN-OWN-11 is "Thresholds and duty distributions for tack, cooling, compression
  set, lot tails and retention", with no disagreement threshold. Proposal: give KILL-DATA-02 its own OPEN item (or a
  fixed threshold) with a fail-closed default.
- `BD-121 P2 (plan gap)`: the tool's home (an `fchem-pack` subcommand or `xtask`) and the G-DATA-14 fixture set's
  size are not named (§34.4 step (3); §34.5 "caught by the two-key diff on 100 % of a fixture set"). Proposal: name
  both in §34.4/§34.5.

### BD-554
- `BD-554 P1 (plan gap)`: the e2e stage "J-A-03/foam-body composition" belongs to an M2 journey (§37.4: J-A-03 Foam
  body, `fchem-rung-meso`), §37.2's layout has no J-A-03 directory, and §31.6's recipe path
  `data/journeys/J-A/recipes/illustrative-visco-pcm-b.toml` is outside §37.2's `j-a-01-touch/` layout. Plan text:
  "e2e: J-A-03/foam-body composition from the §31.6 recipe, JSON-lines log (G-DATA-90)". Proposal: name the M1 stage
  the composition runs in (or a J-A-03 directory available at M1) and reconcile the recipe path.
- `BD-554 P2 (plan gap)`: "shared balance calibration as covariance … one shared source (§6.0, EP-04)" refers to
  BD-452's joint source graph, which is not an ancestor (deps BD-041, BD-045); an edge would cross WP-02 → WP-05
  (WP-02 draws on WP-01, WP-03 only). Proposal: state that `JointLaw` carries the covariance locally at M1 and that
  BD-452's graph adopts it, or route through an ancestor.

### BD-555
- `BD-555 P1 (plan gap)`: the e2e "the MVC-0 Tg slice census, JSON-lines log (G-DATA-91)" runs before the slice
  exists: MVC-0 is curated and sealed by BD-125, which is downstream (BD-125 → BD-560 → BD-555). Proposal: state in
  the cell that the census runs on a fixture manifest in the slice's shape, then on the real manifest once BD-039
  (P2) and BD-125 have produced it, and is rerun at BD-125's seal (the body's default).
- `BD-555 P2 (missing dependency)`: the MVC-0 Tg slice's rows come from the PolyMetriX parse BD-039 (WP-02; 7,367
  PSMILES, record 15210035 pinned by md5), which is not an ancestor of BD-555. Plan text: `| BD-555 | Measurement
  identities and event de-duplication (§30.9; R3X review, D02) | WP-34 | BD-052, BD-045 | …`. Proposal: Depends on
  `BD-052, BD-045, BD-039`. WP-34 already draws on WP-02, so §55.1's derived column is unchanged, and BD-039
  (deps BD-038) is not a descendant of BD-555, so no cycle forms.

### BD-122
- `BD-122 P1 (missing dependency)`: the G-DATA-03 audit samples the Tg corpus (the PolyMetriX "Gold" rows, C137),
  whose parse is BD-039 (WP-02), not an ancestor. Plan text: `| BD-122 | Lineage audit and de-duplication | WP-34 |
  BD-052, BD-555 | …`. Proposal: Depends on `BD-052, BD-555, BD-039` (WP-34 already draws on WP-02; no cycle), or
  accept BD-555 P2, which covers it transitively.
- `BD-122 P2 (plan gap)`: G-DATA-03 ("Before a Tg corpus is used for ER-E1, a lineage audit runs on a sample (e.g. 50
  "Gold" polymers, C137)", §10.6, §50.1) has no PD id for a planted defect, and the sample's draw rule and the
  "declared regime" of KILL-DATA-01 are not fixed. Proposal: name a PD (for example two datasets sharing upstream
  source material counted as independent clusters) and state the draw rule.

### BD-610
- `BD-610 P1 (missing dependency)`: §50.3's G-VV-101 owner column reads "`xtask plan check`; `fchem-vv`", but `fchem-vv`'s row bead BD-057 is not an ancestor of BD-610 (ancestors: BD-001…BD-017, BD-073, BD-181, BD-600). Proposal: drop `fchem-vv` from G-VV-101's M1 owner column (its runtime graph is §29.7's M3 work) or state which M1 arm `fchem-vv` runs; an edge BD-610 → BD-057 crosses WP-37 → WP-28, which WP-37's draws-on list (WP-23, WP-27, WP-34) does not hold.
- `BD-610 P2 (plan gap)`: §54.0 rule 7 says propagation runs "only along evidence dependencies (the §29.7 graph)", but §29.7's graph is M3/M4 and §54.16 item 2's edge kinds (`science`, `policy`, `resource`) do not say which are evidence dependencies. Proposal: state in rule 7 that at M1 the query walks `plan/spec/`'s `science` edges and dataset → record links, never `policy` or `resource`.
- `BD-610 P3 (wording)`: "e2e: the month-3 scenarios evaluated and logged" names no journey or stage for the §56.0 log's `journey`/`stage` fields; proposal: name them (e.g. `journey` null for plan scenarios) in §56.0.

### BD-124
- `BD-124 P1 (plan gap)`: G-DATA-18 (§50.1) has no planted defect, so its bead cannot meet §56.0 rule 4's "both directions live". Proposal: add to G-DATA-18's row a planted miscount (e.g. a duplicate reprint or a quarantined benchmark counted) that must fail.
- `BD-124 P2 (plan gap)`: PM-6's "formulation-level measured pairs" and G-DATA-18's "matched formulation-level evidence item" are not defined; proposal: define "matched" in §34.3 or §50.1.

### BD-126
- `BD-126 P1 (plan defect, ordering)`: the Done-when's "G-ID-04's lint arm refuses ER-V for a reference without a complete `MeasurementModel` budget" needs the `MeasurementModel` type, which BD-453 mints, and BD-453 depends on BD-126 (not the reverse). Proposal: state in BD-126's cell that the lint reads the card's declared component kinds from the pack (the §8.4 same-lab set), or move the lint arm into BD-453.
- `BD-126 P2 (plan gap)`: G-DATA-13's lint refusal is `FCHEM-DATA-AXES-MISSING` (§29.6, §36.6), but G-ID-03 (a durability card missing `recovery_time`, §8.7) and G-ID-04's lint arm (ER-V refused for an incomplete budget) name no code. Proposal: state in §8.7 that G-ID-03 refuses `FCHEM-DATA-AXES-MISSING` and name G-ID-04's lint code (default used: G-ID-03 takes `FCHEM-DATA-AXES-MISSING`).
- `BD-126 P3 (plan gap)`: G-DATA-13 has no PD id; proposal: name its planted card in §50.1.

### BD-453
- `BD-453 P1 (plan gap)`: G-ID-04 (§8.7, §50.1) includes "an incomplete budget is refused for ER-V and admitted for ER-E1 with a declared bracket", but BD-126's cell names only the ER-V lint arm and BD-453's cell only the scope arms; the ER-E1-with-bracket half has no named bead. Proposal: add it to BD-453's Done-when ("…and an incomplete budget admitted for ER-E1 with a declared bracket"). The body tests it under G-ID-04.

### BD-559
- `BD-559 P1 (missing dependency)`: BD-559's cell requires "pooling only through a registered hierarchical model with dependence groups", and G-DATA-98 (a) needs "ten copies of one biased table give one event", but `DependenceGroupId` and `PhysicalMeasurementEventId` are minted by BD-555, which is not an ancestor of BD-559 (BD-560 depends on both). Proposal: add the edge BD-559 → BD-555 (both WP-34, so the §55.1 draws-on check is unaffected); §56.4 row BD-559 Depends on "BD-121, BD-045, BD-057, BD-453" becomes "BD-121, BD-045, BD-057, BD-453, BD-555".

### BD-560
- `BD-560 P1 (plan defect, later-phase criterion)`: BD-560 (M1) requires "`FittedParameter` / `LatentStateInference` scoring follows §10.2 `ScoringTarget`", but `ScoringTarget` is minted by BD-456 (§56.5, M2: "Representation-proper scores, `ScoringTarget` and IPCW missingness modes"), which is not an ancestor; §56.7 item 3 calls a criterion needing a later phase "a planning error". Proposal: reword the clause to "`FittedParameter` / `LatentStateInference` targets are refused as observations until BD-456's `ScoringTarget` exists", or split it into a BD-456 child. Default used in the body: refused as observations at M1.
- `BD-560 P2 (wording)`: "four classes" is ambiguous between §34.7's four shared-node kinds and its four target classes; the body covers both; proposal: say "four shared-node kinds and four target classes".

### BD-125
- `BD-125 P1 (missing dependency)`: the Done-when ends "G-VV-CG2-02 synthetic oracles pass", but CG2-02's owner (§48.5) is "Journeys harness in `fchem-gym` + `data/journeys/`; worker", and the bead that runs the GF-11 fixture "also under G-VV-CG2-02" is BD-088 (WP-18), which is not an ancestor of BD-125; nor is the worker's `PcmComposite`. WP-34 draws on WP-02, WP-03, WP-08 and WP-28 only (§55.1), so an edge to BD-088 would trip the draws-on check. Proposal: reword the clause to "MVC-0 item 4's oracle fixtures curated and sealed with their closed-form references (G-VV-CG2-02 is run by BD-088)", or route the dependency through an existing upstream bead. Default used: BD-125 cites the CG2-02 record only once it exists and stays open until then.

### BD-557
- `BD-557 P1 (missing dependency)`: §36.8's `ProvenanceStep.model: Option<MeasurementModelRef>` and `ChainRoot::EvaluatedReference { evaluation: MeasurementModelRef, … }`, and §32.7 item 4's "each step keeps its measurement model and uncertainty", need BD-453's `MeasurementModel`, but BD-453 is not an ancestor of BD-557. Proposal: add the edge BD-557 → BD-453 (WP-08 draws on WP-03, so the §55.1 draws-on check passes; BD-453's row is above BD-557's; no cycle: BD-453's ancestors are BD-045, BD-452, BD-126 and theirs). §56.4 row BD-557 Depends on "BD-053, BD-045, BD-555" becomes "BD-053, BD-045, BD-555, BD-453".

### BD-127
- `BD-127 P1 (plan gap)`: BD-127 builds code (two emitters) but its Done-when names no `e2e:` stage, which §56.0 rule 3 requires of a code bead. Proposal: add an `e2e:` tag (for example the stage whose cards first use `interface-tsv-v1` or `constitutive-v1`), or classify the bead as a gate bead for G-DATA-05/-16.

### BD-556
- `BD-556 P1 (missing dependency)`: the e2e clause "the passport printing `Downgraded`" needs `fchem.passport.v1`, which BD-100 (Claim Passport, WP-20) mints; BD-100 is not an ancestor of BD-556, and WP-09 draws on WP-02, WP-05 and WP-08 only (§55.1), so an edge would trip the draws-on check. Proposal: reword to "the view record carrying `Downgraded` and its loss report" (the passport rendering then checked by BD-100's G-GYM-15 audit), or route through an existing upstream bead. Default used: the e2e asserts the status on the view record.

### BD-128
- `BD-128 P1 (plan gap)`: a code bead without an `e2e:` stage (§56.0 rule 3). Proposal: add one (for example the J-B coating DMA stage that first consumes a Prony card).
- `BD-128 P2 (plan gap)`: G-DATA-12 (c) "synthetic DSC with known ΔH is recovered" states no tolerance; proposal: state it in §36.

### BD-454
- `BD-454 P1 (missing dependency)`: the Done-when has "records hashed into keys and `ProtocolCard`s", but the `ProtocolCard` schema is BD-086's (WP-18), which is not an ancestor of BD-454; WP-09 draws on WP-02, WP-05 and WP-08 only (§55.1), so an edge would trip the draws-on check. Proposal: move the `ProtocolCard` half to BD-086's successor in WP-18 (the card references the estimand by digest), or reword BD-454's clause to "hashed into keys, with the digest exported for `ProtocolCard`s". Default used: the key side lands here and the `ProtocolCard` field stays an open clause.

### BD-130
- `BD-130 P1 (missing dependency)`: the Done-when cites "same-ISA replay of scientific digests (G-WK-06; ADR-106)", but G-WK-06's owner is `fchem-cli` (`fchem replay`) + worker (§50.1), provided by BD-110 (WP-29), which is not an ancestor of BD-130; WP-32's draws-on list (§55.1) omits WP-29, so an edge would trip the draws-on check. Proposal: reword to replay through BD-096's `fchem-vv` replay check (ADR-106), leaving the G-WK-06 gate record to BD-110. Default used: that reading.
- `BD-130 P2 (plan gap)`: the four-ledger closure tolerance is "declared" (§38.1) but stated nowhere; proposal: state it in §38.1 or on PROT-TOUCH-02.

### BD-131
- `BD-131 P1 (missing dependency)`: "the same … receipt schema as `J0-touch`" includes `JourneyReceipt.passport` (§37.3), and from M1 `J0-touch`'s passport is BD-100's `fchem.passport.v1` (BD-130 depends on BD-100), but BD-100 is not an ancestor of BD-131. Proposal: add BD-131 → BD-100 (WP-33 → WP-20 is in WP-33's draws-on list, §55.1; BD-131 is not an ancestor of BD-100, so no cycle). Default used: the receipt carries the schema's passport field as the M0 journey produced it, and no `fchem.passport.v1` conformance is claimed.

### BD-132
- `BD-132 P1 (wording)`: §37.2's layout tree names only `j-a-01-touch/`, `j-b-01-network/` and `j-b-02-coating-refusal/`, so J-B-03 has no named `data/journeys/` directory (WP-33 says `data/journeys/j-b-*`). Proposal: add the J-B-03 directory to the §37.2 tree.
- `BD-132 P2 (plan gap)`: the Done-when says "from a measured master curve", but the §37.4 J-B-03 row reads "M1 protocol, M2 data", §32.9 row 7 places the coating master curve in MVC-1 (months 6–12), BD-128 (master-curve and Prony workflows) is not an ancestor, and §36 says "The two-Tg coating has no global master curve (`FCHEM-PROT-TWO-TG`)". Proposal: name the M1 input curve (a fixture or seed card) for the J-B-03 stage, or state that the M1 stage closes on its refusals and the evaluated arm waits for M2 data.

### BD-133
- `BD-133 P1 (plan defect)`: "a planted repair scored on the retired holdout is refused" has no code in §29.6, and §25.7 gives none. Proposal: mint the code in §29.6's GYM row, or state the refusal's outcome.
- `BD-133 P2 (plan gap)`: G-WEDGE-01 row 7 and the Done-when score a "PCM T_m/ΔH_f ranking ρ ≥ 0.85", but BD-114's Done-when reads "Tg, ρ, c_p and δ screens" and §14.1's Joback row outputs "T_b, T_c, ΔH_f"; no ancestor names the T_m/ΔH_f predictor. Proposal: name it in BD-114 or in the BD-133 row.
- `BD-133 P3 (wording)`: the wedge-1A coupon has no journey id in §37.4 and no `data/journeys/` directory in §37.2 (WP-31 lists "wedge-1A coupon"). Proposal: add the coupon's id and directory.

### BD-134
- `BD-134 P1 (plan defect)`: §14.3's learner row says "solved in closed form with `fsci-linalg`", but §41.3's FD-19 row reads "Consume (`fchem-rung-md`, M3) + Oracle (dev: `fsci-integrate`, `fsci-special`, `fsci-opt`, `fsci-constants`; …)", so `fchem-rung-gc` (M1) may not name `fsci-linalg` as a direct dependency and `check-stack-lock` would refuse it. Proposal: add `fchem-rung-gc` (normal, M1, `fsci-linalg` only) to FD-19's confinement, or replace the §14.3 text with an in-crate closed-form solve.
- `BD-134 P2 (plan gap)`: BET-07 and G-RUNG-14 say "beats" without a registered loss, margin or decision rule, and §14.3 leaves the descriptor set and ridge penalty unstated. Proposal: state the loss and decision rule in G-RUNG-14's pass cell and the frozen learner settings in §14.3.

### BD-351
- `BD-351 P1 (missing dependency)`: the Done-when ends "e2e: the J-A-04 journey logs the 50% and 90% refusals and the small-strain pass", but the J-A-04 inputs are BD-186's deliverable ("`data/journeys/j-a-04/` keyed to `compression_set_iso1856` …"), and BD-186 depends on BD-351, not the reverse. Proposal: let BD-351's integration test carry its own J-A-04 request fixtures that BD-186 later adopts, or state that the J-A-04 rerun in BD-186 is this bead's e2e.
- `BD-351 P2 (plan gap)`: INV-PROT-50 requires every provider to declare `admitted_max_strain`, but no section gives linear Prony recovery's value or the deformation-mode type. Proposal: state GF-03's validated small-strain limit as the M1 provider's `admitted_max_strain`.

### BD-186
- `BD-186 P1 (plan defect)`: the Done-when reads "the chemical part refuses `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the coupon test", but §37.4's J-A-04 row reads "chemical part `Refused(FCHEM-DUR-CHEMICAL-SET)`" and §38.7 maps "Permanent or chemical compression set requested" to `FCHEM-DUR-CHEMICAL-SET`. Proposal: choose one code for J-A-04's chemical part and align the BD-186 cell, §37.4 and §5 NS-01.
- `BD-186 P2 (wording)`: §37.4's J-A-04 row says "PROT-CS-01/-02 physical part by Prony recovery (GF-03)", while BD-088 and §38.6 make PROT-CS-04 J-A-04's card and keep PROT-CS-01/02 as foils. Proposal: read "PROT-CS-04 physical part" in §37.4.

### BD-135
- `BD-135 P1 (plan gap)`: the census counts "distinct protocols green at HEAD with fresh receipts", but no section defines "fresh" for this census, and BD-133 (the wedge-1A Tg coupon, a GC screen scored on a holdout) is a dependency although it runs no `PROT-*` card. Proposal: define the freshness window (e.g. produced at the certified HEAD) and state whether the Tg coupon counts as a virtual-experiment protocol in G-WEDGE-01 row 8.

### BD-136
- `BD-136 P1 (missing dependency)`: the G-RUNG-02 bundle is "written from its component gates", and §50.2's G-RUNG-02 row includes "lineage-clean blind slice for any Rank claim", whose producer (BD-134, G-RUNG-14's scaffold-grouped blind split) is not an ancestor of BD-136. Proposal: state in the G-RUNG-02 row that the blind-slice component is required only once a GC `Rank` claim exists, or add BD-134 as a blocker. (Lead check, cc_b3: WP-28 already draws on WP-11, so that edge leaves §55.1's column unchanged, and BD-136 is not an ancestor of BD-134, so no cycle.)
- `BD-136 P2 (wording)`: §48 lists `fchem-rung-meso` (an M2 crate) among the owners of CG1-01, CG1-03 and CG3-05, all three dated M1 in §48.14. Proposal: state that their M1 arms are the worker's (BD-079, BD-089) and their rung-meso arms activate at M2.

### BD-137
- `BD-137 P1 (plan gap)`: KILL-VV-04 counts "non-equivalent mutants alive" with "a `cargo-mutants`-class tool [U]", but no section says how equivalence is adjudicated or names a budget for the audit. Proposal: state the equivalence rule (e.g. a recorded reason per excluded mutant) and the audit's job budget under RULE 1.1 in §48.15 or the KILL-VV-04 row.

### BD-138
- `BD-138 P1 (plan gap)`: KILL-VV-01 counts "over the claim-row keys frozen with the wedge acceptance manifest", but no bead or section names who freezes that manifest or when (the phrase occurs only in KILL-VV-01's row and BD-138's cell). Proposal: name the producer (BD-063 or BD-136) and the freeze date in KILL-VV-01's evidence cell.

### BD-139
- `BD-139 P1 (plan defect)`: "a planted roster entering after month 36 − H is refused" has no code in §29.6, and §9.6 names none. Proposal: mint the code in §29.6's DUR row, or state that a late entry is excluded from the DUR4 denominator.

### BD-140
- `BD-140 P1 (plan gap)`: KILL-SUB-05 says "not accepted within two quarters" without defining acceptance, and its date cell ("Month 6, two quarters after each ask's filing date") does not say what the M1 exit records for an ask filed after week 1, whose checkpoint falls after month 6. Proposal: define "accepted" (an upstream merge or a written maintainer acceptance) and state that a later checkpoint is listed with its date.

### BD-185
- `BD-185 P1 (plan gap)`: KILL-GYM-04 fires when "no flagship observable gains agreement … and no rate refusal fires on real traffic", but neither BET-20 nor the kill row states the pass rule (gain alone, a rate refusal alone, or both), and the Done-when marks the data's existence [U] ("whether MVC-0 holds them is [U]"). Proposal: state the PASS rule in KILL-GYM-04's row, and name in §34.3 whether MVC-0 item (1) or (3) carries raw DSC traces at ≥ 2 scan rates.

### BD-193
- `BD-193 P1 (plan defect)`: "an all-pairs design … is refused as underpowered, and a design whose outcomes arrive after month 9 is refused", but §29.6 holds no code for either refusal (the same gap as BD-117's underpowered design). Proposal: mint one code for an ineligible K1 design, or state that the record's `UNMEASURED-KILLED` disposition is the refusal.
- `BD-193 P2 (wording)`: the Done-when names no crate for the unit builder; BD-117's out-of-scope list assigns it to BD-193 but neither says whether it lives in `fchem-claim` or `fchem-arena`. Proposal: name the owning crate.

### BD-300
- `BD-300 P1 (missing dependency)`: "which uncertainty sources it shares" and PD-146's "drops a shared source" need BD-452 (`fchem-claim::budget`, the joint uncertainty source graph). "Measured and inferred" need BD-557 (`TransformRole`s). Neither bead is an ancestor of BD-300, although both are upstream of BD-142. Proposal: add BD-452 and BD-557 to BD-300's Depends-on (both are M1, WP-05 and WP-08), or name the M1 stand-in. (Lead check, cc_b3: BD-300 is WP-40, whose §55.1 "Draws on" is WP-07, WP-10, WP-12, WP-13, WP-14, WP-19, WP-31, WP-32, WP-33, WP-35, WP-38. Neither WP-05 nor WP-08 is listed, so both edges change §55.1's derived column and trip `check_beads_dag`'s draws-on check unless the column is updated with them. Neither forms a cycle: BD-300 is an ancestor of neither bead. The stand-in option avoids the crossing.)
- `BD-300 P2 (plan gap)`: the source of the "measured DMA or DSC trace" at M1 is unnamed. J-B-03 is "M1 protocol, M2 data" (§37.4), and MVC-0 (BD-125) is not an ancestor. Proposal: name the trace's source (a sealed seed or MVC-0 item with its rights record) in §54.15.
- `BD-300 P3 (plan gap)`: trace-0 has no KILL-WK-03 or no-runner form, unlike BD-132, which it depends on, and §54.15 requires it to pass before the M1 exit. Proposal: state whether a worker-evaluated link refused `FCHEM-WK-NOT-ADMITTED` passes the trace.

### BD-142
- `BD-142 P1 (wording)`: §56.7 rule 5 lists BD-143 as the writer of the D-003 freeze manifest, but BD-143 is BD-142's successor. BD-142's Done-when therefore cites only the worker records (BD-016, BD-082, BD-183). Proposal: state in §56.7 or §54.3 that the D-003 freeze changes no M1 bead's form, so the M1 exit cites BD-123's ADR and BD-193's disposition only.
- `BD-142 P2 (ambiguity)`: G-WEDGE-01 row 7 marks its metrics as **TARGETs** (Tg ρ ≥ 0.80, MAE ≤ 35/25 K; PCM ρ ≥ 0.85), but its fallback is "none". §37.5 says "a row whose fallback is 'none' blocks the exit", whereas G-WEDGE-00 row 4 gives a TARGET the fallback "target miss recorded". Proposal: state whether a row-7 TARGET miss blocks the exit or is recorded.

No proposal: BD-119, BD-123, BD-129, BD-141 (BD-119, BD-123 and BD-129 raise questions below).

## Questions for the lead

Each carries the fail-closed default the body uses.

- **BD-114.** Does a recorded miss of the ≤ 10 µs TARGET (§46.4, "~1 µs derived, not measured") block closure?
  Default: the miss is reported and the bead stays open.
- **BD-119.** OPEN-RUNG-17's default reads "until the operator confirms, only the timing half runs (the X-B2-1 kernel
  receipt)", and BD-072 may close on that default. Does the default bar building and unit-testing the W7 engine
  (BD-119), or only its density run (BD-120)? §56.0 rule 6 says an owner-ruling bead never blocks a build bead the
  default allows, and this default does not plainly allow the engine. Default: the engine's code and tests may land,
  but no NVT/NPT production run happens before BD-072 records the confirmation (applies to BD-402 and BD-120 too).
- **BD-610.** Which law does the one-law requalification fixture use (the plan names none)? Default: any law record
  in `plan/spec/` with at least one dependent claim, named in the test.
- **BD-123.** Kind choice for a branch record that closes on an ADR, with OPEN-OWN-06 in its title. Default:
  `kind:owner-ruling`, so §56.0 rule 6's close rule applies; `kind:exit` stays reserved for BD-016, BD-075, BD-142,
  BD-180.
- **BD-453.** Which DSC reference does the `J0-touch`/identity e2e use (the plan names none)? Default: any admitted
  DSC reference card under `data/journeys/j-a-01-touch/`.
- **BD-128.** Which crate hosts the Prony and DSC workflows (WP-36 lists `fchem-protocol`, `fchem-packs`)? Default:
  `fchem-protocol`, with `IdentifiedResult` in `fchem-claim` as the Done-when says.
- **BD-129.** The Done-when allows "at most one family-scoped `RankGrant`", but BD-117 (G-RUNG-06 admission
  machinery, the only way a slot earns a grant beyond `PriorUse`) is not an ancestor of BD-129, and §40.2 month 6
  reads "Network outputs in `Prior` form, holding only `PriorUse` (`SeedPrior`)". Default: the stage holds `PriorUse`
  only unless `grant()` has already issued a family-scoped `RankGrant` through G-RUNG-06; no edge is proposed (zero
  grants satisfies "at most one").
- **BD-131.** "Contract" is not defined further in the plan. Default reading: the `journey.toml` schema, §37.1's
  three rules, §37.3's RULE 1.1 envelope and the `fchem journey run <id> --json` entry point.

### Defaults recorded where no question was raised

- **BD-402, BD-120.** The OPEN-RUNG-17 question under BD-119 applies; the BD-120 run waits on BD-072's confirmation.
- **BD-124.** Tied to P2: a pair counts only if both members are admitted measured rows of one formulation family
  under one protocol.
- **BD-132.** The stage evaluates only a curve whose TTS validity is recorded upstream; otherwise it refuses with the
  existing code.
- **BD-133.** The planted repair is refused and scores nothing.
- **BD-134.** Learner settings and the "beats" rule are frozen before the split opens.
- **BD-351.** A provider with an undeclared `admitted_max_strain` is admitted for no compression-set request.
- **BD-186.** The Done-when's code is used; either way no number is returned.
- **BD-135.** Fresh = produced at HEAD; the coupon counts only if its receipt names a `PROT-*` card.
- **BD-136.** The blind-slice component is not required without a GC `Rank` claim; a `Rank` claim leaves G-RUNG-02
  ungated.
- **BD-137.** A mutant is non-equivalent unless the auditor records why not.
- **BD-138.** Without a frozen manifest the ratio cannot qualify.
- **BD-139.** A late entry is excluded and its refusal recorded by name.
- **BD-140.** Only a merge or a written acceptance counts, and silence is "not accepted"; a later checkpoint is listed,
  not decided.
- **BD-141.** The generator's location and format are unstated: one `xtask` generator run in CI, its output checked in
  and diffed.
- **BD-185.** PASS on either arm, as the kill's negation; term forms vanish at zero scan rate.
- **BD-193.** The design is not run and the record names the shortfall.
- **BD-300.** A computed trace never stands in for the measured one; a refused link does not pass the trace; PD-146 is
  an integration-test failure with no runtime code.
- **BD-142.** A row-7 miss blocks the exit (the fail-closed reading). See also BD-138 P1: the producer of the wedge
  acceptance manifest, which KILL-VV-01 counts over, is unnamed.
- **BD-121, BD-555, BD-122, BD-554** (cc_b3): the [U] defaults are stated in each body's "OPEN items and defaults in
  force"; for example, BD-121 admits no source with an unresolved two-key disagreement, and BD-122's audit sample is
  drawn by a registered rule before the audit.

## Checks

Run on 2026-11-29 after the last update in this partition (`export RUST_LOG=error`):

```text
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md   # rc=0
plan: 258 beads, 674 edges; br: 258 issues, 674 blocks edges between BD issues
VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a BD id

$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md     # rc=1
lint: 258 beads; 191 pass; 67 still skeletons; 0 with problems

$ br dep cycles --json                                                                         # rc=0
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

Lint's rc=1 comes from the 67 skeletons, all in other agents' partitions. A read-back of this partition's 47 beads
through `br show --json` found every body starting with its `# BD-NNN` heading, exactly one `kind:` label and one
`R1 cc_b3` notes line on each, and no problems.

PASS BEADS R1 cc_b3 DONE
