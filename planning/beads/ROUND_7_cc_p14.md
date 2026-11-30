# Round 7 (polishing the granular set): cc_p14

Partition: `planning/beads/partitions/R7_cc_p14.txt`, 34 lane-1 families (189 children at intake) that Gemini (agy_p3)
polished in round 6, changing 2 of its 42. cc_p14 is the cross-model check on that half. Brief: `DECOMPOSE_BRIEF.md`,
"Polishing the granular set", read for R7, and `BEADS_BRIEF.md`, "Rounds 2 onward". Each family was checked first
against its container, children, archive (`planning/beads/archive/BD-NNN.md`) and the live plan sections it cites,
then against its round-6 line in `ROUND_6_agy_p3.md`, whose settled points are not reopened unless the plan text says
otherwise. BD-181 is reviewed last, after `PRP_FIX3_cc_v8.md` ends with its PASS line. Families run in forked lanes,
at most two at once, so lines interleave. Each changed family's line is marked `wording only` or `substantive`.

Start-of-round state: lint 258 of 258 pass, 0 child problems; the archive drop-nothing check (`contain_missing`
over each archive against the live children) finds 0 missing tokens in all 34 families. Since agy_p3's pass (plan at
`ff636e4`, 2026-11-29 19:20) only BD-034.01 (PRP-010) and the BD-181 children (PRP-027, cod_f4, cc_v8) were edited.

Plan changes since `ff636e4` that the families were checked for (commits `98e7921`, `83f6da9`, `81e47a6`, `901e062`,
`08e4204`, and the uncommitted KILL-GYM-151/152 rows, which touch no family here):
- §56.0 rule 3: a property test over random inputs states its generator and case count, logs its seed in `inputs`
  and prints a failing case's seed (PRP-045);
- §56.0's `policy` log field: the admission policy fingerprint (§7.2 A10), or null for an event with no admission
  decision; decision-function or design digests go in `inputs` (PRP-040);
- §48.2: one `CONTRACT.md` conformance entry per gate arm or rule (id, planted defect, test names), written by the
  bead that runs the arm (PRP-046); BD-505 declares each gate's kind and a gate bead never re-declares it (PRP-048);
- §54.0 rule 7: until a kill has a registered policy, its §51.1 fallback is the policy (`Stop`, `Shelve` or
  `Continue`); §54.0's no-data-branch Estimated-ceiling paragraph (beads D1);
- §40.1's month 0–1 worker row; the month-6 freeze, now "[F]/[M] lanes; work only wedge rows until the ratio holds"
  (§40.3, §54.10);
- §41.5's hash input encoding and canonical TOML payload; §32.5's per-sibling tracked-file hash (BD-181);
- §13.2's sign-first charge comment (PRP-010); §29.6 at 254 canonical codes (refusal nos. 950–959);
  `FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED` for KILL-PORT-03.

## Families

- BD-015 (4 children): unchanged: the 1–2-day bounded search with every query, database and date logged, the six-field
  hit record with CC-BY-only counting and separate initial-touch and sustained-absorption observables, the dated DOI
  table including "none", §34.8's one-article-one-source rule, the OPEN-DATA-12 default with the month-4 PM-3 and
  KILL-DATA-03 tripwire, the D-003 freeze-branch input and the hand-offs (BD-073, BD-121, BD-122, BD-555, BD-559,
  BD-560, BD-561) match live §34.1, §34.5, §34.8, §50.1 (G-DATA-17), §53.1 (OPEN-DATA-12) and §53.2 (OPEN-OWN-05),
  none changed since `ff636e4`. No random-input property, `policy` value or kill record to update; agrees with
  agy_p3. 0 dropped tokens.
- BD-028 (5 children): unchanged: the M0 row (L0, no `fchem-*` deps, FD-16, TARGET 2–5k with 1.5–3k by month 2,
  first receipt "all journeys"), the empty `--locked` crate with `#![forbid(unsafe_code)]` and no dependency until
  BD-029, the ten `CONTRACT.md` headings with the empty per-operation determinism table, rule 2(e)'s seven owned gates
  with their planted defects, the seven honest-control checks and the close-out's first-receipt, budget and hand-off
  record match live §44.2 row 24, §44.5, §45.5, §48.7 (CG4-01, CG4-05), §48.8 (CG5-01), §50.1 (G-SUB-08, -09, -101,
  -102) and §56.0 rules 1, 2 and 5. §48.2's PRP conformance entries belong to the arm beads (BD-029, BD-030,
  BD-602, BD-183), not the row, whose list is rule 2(e)'s; no D1 or PRP entry names BD-028; agrees with agy_p3.
  0 dropped tokens.
- BD-029 (10 children) [substantive]: PRP residue. BD-029.03 and .04: the replay property (64 seeds from a recorded
  master seed) and the `meet` properties over random budgets now follow §56.0 rule 3 (seeded generator, [U] form;
  64 seeds, or [U] 1,000 cases each; seed in `inputs`; a failing case prints its seed); one item each. BD-029.06
  logged the profile version in `policy`, which §56.0 now reserves for the §7.2 A10 admission fingerprint; the
  version and digest move to `inputs`, `policy` null; one item. BD-029.08 runs the G-VV-CG4-01 arm in
  `fchem-runtime`'s tests and wrote no §48.2 conformance entry; it now writes one (id, PD-34, test names) with a
  read-back unit test and failure row, and names §50.0's record fields; the G-SUB-04 and G-SUB-02 arms are BD-019's
  `xtask` checks and the profile refusals carry no gate id, so no entry; one item. BD-029.10 and the container's
  Evidence cite the entry (one item); the container's Coverage closure line cites (L11589 …) are now row names
  (wording). .01, .02, .05, .07 and .09 unchanged: the §42.2 sketch types and signatures, the §42.3 M0 regions with
  poisoning and closure, the per-operation rows and the `j-b-01-network` fixture e2e match live §42.2–§42.4, §42.6,
  §45.5, §48.7, §48.14, §50.0 and BD-063's row (which does record the 29 at HEAD); D1 names BD-029 only in its
  integration log; R3–R5's BD-029.09 question stands. 0 dropped tokens.
- BD-021 (7 children) [substantive]: BD-021.03 reported KILL-SUB-04 with no result fields; its report line now carries
  §54.0 rule 7's three fields with §51.1's row quoted and the fallback-as-policy action (`CriterionNotMet`,
  `Inconclusive`, `Shelve` with "until it reports" when fired [U: no registered policy]; `Continue` within the summed
  ceilings), a unit test both ways, a failure row, Done when and one acceptance item. BD-021.04: the date-monotonicity
  property now states a seeded generator ([U] form), 1,000 cases [U], the seed in `inputs` and a failing-seed print
  (§56.0 rule 3, PRP-045); one item. .01, .02, .05–.07 unchanged: every §44.2 row and slice matches live §44.2 (the
  `[M]` in .01 is the reserved crate lanes, not the month-6 freeze); .02's cost columns, .05's charter rule and the
  four PD-252 arms match §44.4, §50.1 (G-SUB-07) and ADR-118; the arms run in `xtask`, so no §48.2 entry (R6 BD-068
  default). Upholds agy_p3 otherwise; 0 dropped tokens.
- BD-603 (10 children) [substantive]: BD-603.07: §47.6 rule 6's "The integration principal invokes the installed
  verifier without building candidate orchestration at integration privilege" (with "the protected runner identity or
  writer alone can issue accepted receipts …") and rule 4's `xtask integrate --check` were in no child and not in the
  archive; now two steps, two unit tests (a marker-writing fixture candidate, integrated and refused, writes no
  marker; `--check` changes no ref, index or file), a failure row, Done when and two items. BD-603.05: the digest
  property gains §56.0 rule 3's sizing (seeded single-read-input-mutation and receipt-only-commit generator [U],
  [U] 1,000 cases, master seed in `inputs`, failing seed printed; PRP-045); one item. BD-603.09: the G-SUB-103 record
  went "under `docs/delivery/`", M1's form; it is now §50.0's M0 registry `gate_evidence` record bound to the
  candidate revision (§49.3 rule 2), the form BD-075.01 reads; one item. BD-603.01: `policy` carried the
  qualification-policy digest; it moves to `inputs`, `policy` null (§56.0 log line, PRP-040); one item. .02–.04,
  .06, .08 and .10 unchanged: export and pins, the E08 hermetic boundary, receipt fields, DSR hosting with the full
  receipt join, the thirteen G-SUB-103 arms both ways and the close-out's budget and hand-offs match live §47.6
  rules 1–6, §49.3 rule 2, §50.1 (G-SUB-103) and §44.2, none changed since `ff636e4`. 0 dropped tokens.
  - Question: §47.6 rule 4 names `xtask integrate --check` without its behaviour. Default used (BD-603.07): the
    step 1–2 checks and refusals with no ref transaction and no write, non-zero exit on a refusal.
  - Question: G-SUB-103's arms run in `xtask`, which has no `CONTRACT.md` (§48.2, PRP-046; R8 Group B). Default
    used: no conformance entry; BD-603.08's arm log lists them.
- BD-030 (10 children) [substantive]: PRP residue. BD-030.03: the lineage split-invariance property (BD-602's
  metamorphic relation on the charging path) stated no generator, count or seed; it now reuses BD-602.03's seeded
  interval-set generator, 1,000 cases ([U] default), seed in `inputs`, failing seed printed (§56.0 rule 3); one item.
  BD-030.08 runs the four G-SUB-08 in-process arms and G-VV-CG4-05 in `fchem-runtime`'s tests and wrote no §48.2
  conformance entry; it now writes five (id, PD-38 or the planted fixture, since the plan names no PD id for the
  G-SUB-08 arms, and test names) with a read-back unit test and failure row; one item. BD-030.10 and the container's
  Evidence cite them (one item). .01, .02, .04–.07 and .09 unchanged: admission, the cooperative `KernelBudget`, the
  §46.3 thread layer (`ensure_thread_env` once in place, `enter` refusing), the `[env]` check, the reservation and
  the e2e retry on one lineage match live §42.2, §46.1–§46.3, §46.6, §46.7, §48.7 and §50.1 (G-SUB-08); the
  [U] runtime refusal code still holds (§29.6's SUB row has no envelope or thread code); no `policy` value is set;
  KILL-SUB-03 is a hand-off, not a recorded status; R3–R5's BD-030.09 question stands. 0 dropped tokens.
- BD-031 (5 children): unchanged: the M0 row (L0, no `fchem-*` deps, FD 01, 02, TARGET 1–3k, first receipt
  `J0-network` stoichiometry), the empty `--locked` crate, the ten `CONTRACT.md` headings with the empty determinism
  table and no-colour boundary, rule 2(e)'s owned gates (G-ID-92, CG3-04 with the PD-29 arm in `fchem-packs`, CG5-01
  PD-39, CGO-01 PD-60, the `interval-source-fact` mandatory set), D1P-012's non-blocking `check-substrate` wording
  and the close-out's OPEN-SUB-07, OPEN-DATA-13, budget and hand-off record match live §13.1, §44.2 row 1, §44.5,
  §45.5, §48.6 (CG3-04), §48.12, §50.1 (G-ID-92), §53.1 and §56.0 rules 1, 2 and 5; the row's gate list is rule
  2(e)'s, and the §48.2 entries are the arm beads' (BD-032, BD-551, BD-052); agrees with agy_p3. 0 dropped tokens.
- BD-113 (5 children): unchanged: the M1 row after G-WEDGE-00 (KILL-PORT-02), the empty `--locked` crate with its
  three L1 edges and FD-02, `CONTRACT.md` (ten headings, the wedge-1A Tg coupon, INV-RUNG-09/-10/-60, SeedPrior with
  Rank only after G-RUNG-06, the empty determinism table, and G-RUNG-02, CG2-06 with PD-230, CG3-07 with PD-31,
  G-RUNG-63 and G-RUNG-14 listed with their planted defects under §56.0 rule 2(e)), the five checks both ways and the
  close-out's first-receipt, budget and hand-off records match live §14.4, §44.2 row 13, §44.5, §48.5, §48.6, §50.2
  and §56.0 rule 2. No PRP or D1 hunk touches these rows; a row bead runs no arm, so §48.2's per-arm entries stay
  with BD-114, BD-401 and BD-134. Agrees with agy_p3. 0 dropped tokens.
- BD-115 (5 children): unchanged: the M1 row (ADR-016.3), the empty crate with FD-01/FD-02 and no FD-18 before M2
  (BD-153), `CONTRACT.md` (ten headings, the `J0-network` network stage, INV-RUNG-11, `FCHEM-RUNG-PLATEAU-PREMISE`
  and `-OFF-PLATEAU`, per-operation determinism, D-005's gel-point colour, and CG0-11 with PD-20/PD-64/PD-65,
  G-RUNG-03, CG0-02 with PD-15, CG5-04/-05 and G-RUNG-13), the both-way checks with the FD-18-at-M1 refusal and the
  close-out records match live §15 (table), §15.1–§15.4, §44.2 row 14, §44.3, §48.3, §48.8 and §50.2. §15's new
  `dangling_fraction` output (beads D1) is BD-116's public type, not the row's. Agrees with agy_p3. 0 dropped tokens.
- BD-023 (5 children) [substantive]: BD-023.02 checked only public `AdmittedColor` fields (carried from the archive),
  but CGR-03 (§48.10) says "never a bare `AdmittedColor` field": a private bare field outside `fchem-admit` now fails
  too (`fchem-admit` exempt, INV-CLM-02), and INV-CLM-01's G-VV-CGR-03 half (§6.9: "No `fchem-*` public type exposes a
  raw `fs_evidence::Color` field", enforced by "Type + G-VV-CGR-03") is added; unit tests, failure rows, Done when and
  one superseding item. BD-023.04: the handle arm plants both visibilities and a raw-colour arm is added
  (`EstimatedDeclaration` control); one superseding item. .01, .03, .05 unchanged: the literal rule (construction vs
  pattern, untokenisable-file refusal), CGR-04's container-aware return check with the empty-set pass at M0, the
  deterministic rename metamorphics and the close-out match §47.5, §48.10 (CGR-03/-04/-06, PD-54, PD-55) and ADR-004;
  no random-input property, kill or `policy` value; xtask arms, so no §48.2 entry. 0 dropped tokens.
- BD-090 (3 children): unchanged: the M1 row (ADR-016.4) with `claim`, `protocol` and FD-02, the verbatim 5–10k
  budget with its 2–4k slice, `CONTRACT.md` (ten headings, `J0-network` beside R∅, INV-GYM-01/-03/-04/-16,
  `Deterministic` verdicts per §45.5, `UtilityComparison` never feeding `grant()`, OPEN-OWN-11 `Unset`, and G-GYM-04,
  G-GYM-03, CG2-01, CGX-08 with PD-51, G-RUNG-06's utility half with PD-184 and G-GYM-12, plus G-RUNG-13 (BD-155),
  G-CLM-01 and G-GYM-82 as later gates) and the close-out match live §25, §44.2 row 19, §44.3, §45.5 (arena row),
  §48.5, §48.9, §50.2 (G-GYM-03, -04, -12, G-RUNG-13) and §56.0 rule 2; no D1 or PRP hunk touches them. Agrees with
  agy_p3. 0 dropped tokens.
- BD-092 (3 children): unchanged: the M1 row (ADR-016.6) with `protocol`, `arena`, `wire` and no fs-ir, fs-session,
  fs-exec or fs-ledger (DR-X4-13), the opcode ratchet row at `ceiling` 8 with `current` 0, `CONTRACT.md` (ten
  headings, the `J0-touch` study and G-WK-03 trace, INV-SUB-06, the Five Explicits, `FCHEM-GYM-EXPLICIT-MISSING` and
  `-OPCODE-UNKNOWN`, and G-WK-03 with its KILL-WK-03 client-arm form) and the close-out match live §26, §26.2, §29.3,
  §43.4, §44.2 row 20, §44.3, §50.1 (G-WK-03), §51.1 (KILL-WK-03) and §56.0 rule 2. Agrees with agy_p3. 0 dropped
  tokens.
- BD-032 (9 children) [substantive]: PRP residue. BD-032.03, .04 and .05: the enclosure, canonical round-trip and
  field-sensitivity, and `Id<K>` properties over random inputs stated no generator, count or seed; each now states a
  seeded generator ([U] form; .05 reuses .04's), 1,000 cases ([U] default), seed in `inputs` and a failing case's
  seed printed (§56.0 rule 3); one item each. BD-032.07 runs the G-VV-CG3-04 and CGX-04 (PD-47) arms in
  `fchem-elements`' tests and wrote no §48.2 conformance entry; it now writes both (id, planted defect, test names;
  PD-29's kcal/kJ arm stays BD-052's) with a read-back unit test and failure row; the midpoint plant has no gate or
  PD id, so no entry; one item. BD-032.09 and the container's Evidence cite them (one item). .01, .02, .06 and .08
  unchanged: the pinned CIAAW pack with second-agent check, `FCHEM-ID-UNKNOWN-ELEMENT`, the per-operation rows and
  the `J0-network` stoichiometry e2e match live §13.1, §30.1, §45.5, §48.6, §48.9, §48.12, §53.1 (OPEN-SUB-07,
  OPEN-DATA-13) and §29.6's ID row; D1 names BD-032 only in a confirmed default (cc_e1 Q#48); R3–R5's BD-032.08
  question stands. 0 dropped tokens.
  - Question: CGX-04's registered owners are `fchem-molgraph`, `fchem-registry` and `fchem-gym` (§48.9), but its
    `Id<K>` arm (PD-47) runs in `fchem-elements`' tests (BD-032.07). Which `CONTRACT.md` holds the entry? Default
    used: `crates/fchem-elements/CONTRACT.md`, the crate under test (§48.2, as R8's Q-b13-3).
- BD-024 (5 children) [substantive]: BD-024.02's whitespace and key-order permutation property now states a seeded
  generator ([U] form), 1,000 cases [U], the seed in `inputs` and a failing-seed print (§56.0 rule 3, PRP-045); one
  item. .01, .03–.05 unchanged: the `registries/` schema with FrankenSim's five level names verbatim, the
  `M<n>`-in-time-field notation rule with ADR-017's phase months, the level and notation arms both ways and the
  INV-WEDGE-04 hand-off match live §0.1 rule 3, §6.6, §37.2, §47.5, §54.14 and App. J (ADR-014, ADR-017); no kill or
  `policy` value; xtask arms, so no §48.2 entry. Agrees with agy_p3 otherwise; 0 dropped tokens.
- BD-025 (4 children): unchanged: the three ratcheted enums with ceilings 7, 8 (TARGET) and 12, M0 `current` 0 and the
  planned path kept out of `current`, absent-enum counting, the ADR-cited ceiling rule, the fixture round-trip
  metamorphic (deterministic, so no §56.0 rule 3 generator) and the two INV-SUB-06 arms both ways match live §26.2,
  §44.1, §47.5's ratchet row, INV-SUB-06 (§23.3's seven kernels, §26.2's ≤ 12 request kinds) and §50.1 (G-WK-04);
  D1P-054's "never a new frame kind" lives in the FW children, not here. No kill or `policy` value; xtask arms, so no
  §48.2 entry. Agrees with agy_p3; 0 dropped tokens.
- BD-026 (7 children) [substantive]: BD-026.03's monotone-closure property now states a seeded generator of fixture
  closures with an allowed or GPL package inserted at a random closure position ([U] form), 1,000 cases [U], the seed
  in `inputs` and a failing-seed print (§56.0 rule 3, PRP-045); one item. .01, .02, .04–.07 unchanged: the BLAKE3
  licence registry with the rider FACT, `license_file` and root-`LICENSE` resolution (FD-19's own source), §44.5's
  trusted-boundary list (BD-606's launchers kept out), the clean-room and undeclared-process checks (G-SUB-11 exempts
  only `tests/oracles/`), the seven arms both ways and the boundary-diff close-out match live §44.5, §47.1, §47.2
  items 1–3, §50.1 (G-SUB-10, G-SUB-11) and D1 lead ruling Q-3; no kill or `policy` value; xtask arms, so no §48.2
  entry. Agrees with agy_p3 otherwise; 0 dropped tokens.
- BD-080 (3 children): unchanged: the M1 row with `wire`, `runtime` and FD-16 by git rev (one asupersync identity,
  no tokio), the verbatim 2–4k budget, `CONTRACT.md` (ten headings, `J0-touch` worker request, INV-WK-10/-11,
  INV-SUB-04, the §29.6 WK row, cancel → drain → finalize, and CG4-03 with PD-36/PD-200, CG4-04 with PD-37, G-WK-05,
  G-WK-100, CGX-07 with PD-50, G-SUB-106's pipe arm and G-WK-03) and the close-out match live §44.2 row 22, §48.7,
  §48.9, §50.1 (G-WK-05, -100, G-SUB-106) and §56.4's Airlock sentence. The journey note (worker stage
  `Refused(FCHEM-WK-NOT-ADMITTED)` from BD-130 until G-WK-01) agrees with §40.1's month 0–1 row (beads D1); the
  `RunOutcome::Cancelled` receipt names no field form, so the §42.5/§22.3 question (R6) does not bite here. Agrees
  with agy_p3. 0 dropped tokens.
- BD-083 (3 children): unchanged: the M1 row with `claim`, `specimen`, `runtime`, FD-16 and no FD-17 before M2, the
  verbatim 5–10k budget with its 1.5–3k slice, `CONTRACT.md` (append-only BLAKE3 segments, the §42.8 crash-durable
  ack, `FCHEM-SUB-STORE-UNQUALIFIED` and `-RESTORE-INCOMPLETE`, two-phase writes, and G-SUB-104, CG4-03, G-GYM-100,
  G-GYM-09 and the obligation-leak oracle) and the close-out match live §37.3 (quoted verbatim), §44.2 row 23, §44.3,
  §48.7, §50.1 and §50.2. Its "from M1" is §37.3's receipt store, not a gate-record form (§50.0). Agrees with agy_p3.
  0 dropped tokens.
- BD-085 (3 children) [wording only]: BD-085.02's error model said "typed `FCHEM-PROT-*` refusals, §29.6"; the live
  PROT row now also names `fchem-thermo-bridge` (-PARTITION-UNMEASURED) and `fchem-rung-meso` (-FH-NO-BRIDGE for a
  ψ_mix provider; beads PRP), and the line says so. .01, .03 and the rest of .02 unchanged: the M1 row with
  `specimen`, `claim`, `wire` and FD-02, the verbatim 8–15k budget, the invariants, `Deterministic` extraction, and
  G-PROT-01/-02/-03, G-GYM-01 (PD-222), G-GYM-02, CG2-01, CG3-10, CG3-05's card-boundary arm, CGX-08 and G-PROT-50
  with their planted defects match live §23.2–§23.5, §44.2 row 18, §44.5, §48.5, §48.6, §48.9 and §50.2, none of
  those rows changed since `ff636e4`. 0 dropped tokens.
- BD-027 (8 children) [substantive]: BD-027.01's order-independence property now states a seeded generator of
  fake-check registries and orderings ([U] form), 1,000 cases [U], the seed in `inputs` and a failing-seed print
  (§56.0 rule 3, PRP-045); one item. .02–.08 unchanged: the registration list against live §47.5's rows (later
  checks wired by their own beads), `Unavailable` blocking never failing (§46.1), the three lanes under `timeout
  3600`, ≤ 8 threads and `sbh check --need 20G` (§46.5), `docs/delivery/CI.md` with the ISA matrix and OPEN-SUB-102's
  single-ISA default (§45.4, §53.1), the visible-arms log, the three arms both ways, the real-candidate runs and the
  close-out match §45.4, §46.1, §46.5, §47.5, §47.6, §48.10 (CGR-06) and §56.0 rules 1 and 5; no kill or `policy`
  value. Agrees with agy_p3 otherwise; 0 dropped tokens.
  - Question (§48.2, PRP-046; R8 Group B): `xtask` has no `CONTRACT.md`, so the arms of BD-021, BD-023–BD-027 have no
    conformance list to write to. Default used: no entry, as R6's BD-068 question; BD-027.05's CI log is the only
    per-arm listing, and it names check, arm and direction but not the gate or PD id or the test names.
- BD-033 (5 children): unchanged: the M0 row (L1, one edge to `elements`, FD 01, TARGET 2–4k, first receipt
  `J0-network` stoichiometry), the empty `--locked` crate, the ten `CONTRACT.md` headings with the empty determinism
  table, the C0 no-claim boundary, the four §29.6 refusals with OPEN-SUB-06, rule 2(e)'s owned gates (CG0-01 with
  PD-13 and BD-038's PD-14, CG3-01 with PD-540, CG5-01 PD-39, CGO-01 PD-60, CG0-01 in G-RUNG-01), D1P-012's
  non-blocking `check-substrate` items and the close-out's arithmetic, budget and hand-off record match live §13
  (table, FACT), §13.2, §44.2 row 2, §44.5, §48.3, §48.6, §48.8, §48.11, §50.2 and §56.0 rules 1, 2 and 5; a row runs
  no arm, so §48.2's entries are BD-034's and BD-038's. Agrees with agy_p3. 0 dropped tokens.
- BD-044 (3 children): unchanged: the M0 row (ADR-016.2) with `registry` only and FD 01, 03 deferred to BD-045,
  the 4–8k budget with its 1.5–3k slice, `CONTRACT.md` (ten headings, J-B-02 and A-4, INV-ID-11 and NL-05, the §29.6
  ID row's `FCHEM-ID-REFERENCE-SCOPE` and `-HISTORY-MISMATCH`, the empty determinism table, and G-ID-01, G-ID-06,
  G-ID-90 with PD-444/PD-445, G-ID-04 with PD-175, G-DATA-97, CG5-01 with PD-39 and CGO-01 with PD-60, plus G-DUR-60,
  G-GYM-530 and G-GYM-531 later) and the close-out with D1P-012's non-blocking `check-substrate` match live §29.6 (ID
  row), §30.7, §44.2 row 8, §44.3, §48.8, §48.11, §50.1, §50.2 and §56.0 rule 2's D1 sentence; no hunk since
  `ff636e4` touches these rows. The container's Evidence still lists `check-substrate` green, read through
  BD-044.03's qualified form, as fork B left BD-028 and BD-031. Agrees with agy_p3. 0 dropped tokens.
- BD-093 (11 children) [substantive]: PRP residue. BD-093.01, .03, .04, .05, .06 and .07: their random-input
  properties (AST round trip, `StudyId` stability, Explicit subsets, quantity kinds, total and deterministic lowering,
  colour-free `EvalItem`s) stated no generator, count or seed; each now states a seeded generator [U] (BD-093.01's
  study generator reused by .03, .06 and .07), [U] 1,000 cases, the master seed in `inputs` and the failing seed
  printed (§56.0 rule 3; PRP-045), with Done when, Plan references and one item each. BD-093.09 runs the Five
  Explicits, INV-SUB-06, `StudyId` and G-WK-03 arms in `fchem-ir`'s tests and wrote no §48.2 conformance entry; it now
  writes four (id, planted arm, since the plan names no PD id, and test names) with a read-back test, failure row and
  one item; BD-093.11 and the container's Evidence cite them (one item). .02 (a fixed variant-count check, not a
  random property), .08 and .10 unchanged; the opcode table, admission list, Five Explicits, `FCHEM-GYM-*` codes and
  the §26.2 example match live §26.1, §26.2, §29.3, §29.6 and §56.4's BD-093 row, none changed since `ff636e4`.
  0 dropped tokens.
- BD-046 (3 children) [wording only]: the container's and BD-046.02's Plan references sent CGR-03 to §48.12 and the
  G-CLM gates and G-RUNG-06 to §50.1 (archive cites); the live plan holds them at §48.10 and §50.2, and both now say
  so. .01, .03 and the rest of .02 unchanged: the M0 row with `registry`, `specimen` and FD 01–03 deferred to BD-047,
  the 4–8k budget, `CONTRACT.md` (ten headings, all journeys, the ADR-003 charter and tombstone grep, the §29.6 CLM
  authority and use rows by example, the `fchem-admit`-only colour boundary, and G-CLM-02, G-CLM-03, CGX-06 arms,
  G-CLM-70, G-RUNG-06, G-CLM-06/-73, G-CLM-71/-72/-80, CG5-01 and CGO-01 with their planted defects) and the D1P-012
  close-out match live §29.6, §44.2 row 9, §48.9, §48.10, §50.2 and §56.0 rule 2. The CLM use row's new
  `-ANOMALY-OPEN` (`fchem-vv` with `fchem-claim`) and `-GATE-AS-EVIDENCE` (BD-068) are code beads' to raise; the
  error model lists the rows by example, so neither is owed here. Agrees with agy_p3 otherwise. 0 dropped tokens.
- BD-049 (3 children) [wording only]: the container's and BD-049.02's Plan references put G-CLM-04, -05, -72,
  -100 and G-GYM-09 under §50.1 (archive cite); the live plan holds them at §50.2 and only G-ID-92 at §50.1, and both
  now say so. .01, .03 and the rest of .02 unchanged: the M0 row with `claim` and FD-02 deferred to BD-050, the
  1–2.5k budget, `CONTRACT.md` (ten headings, all journeys, INV-CLM-02, ADR-004 as amended, the §29.6 CLM authority
  row by example, OPEN-CLM-03's default, and G-CLM-04, G-ID-92, G-GYM-09's M0/M1/M2 staging, G-CLM-05, G-CLM-72 with
  PD-172, G-CLM-100 with the OPEN-OWN-100 OS-arm qualifier, CG5-01 and CGO-01) and the D1P-012 close-out match live
  §7.1, §7.7, §29.6, §44.2 row 10, §50.1, §50.2 and §56.0 rule 2. BD-049.01's "`ReceiptStore` (`fchem-ledger`, M1)"
  is an out-of-scope pointer to the receipt store, not a gate-record form (§50.0). Agrees with agy_p3 otherwise.
  0 dropped tokens.
- BD-034 (9 children) [substantive]: PRP residue. BD-034.05: the fuzz and round-trip properties named no generator
  for "random valid formulas" and no failing-seed print; each now states a seeded generator ([U] forms: 0–256-byte
  strings, and grammar-valid formulas over every §13.2 construct with BD-032's symbols), keeps its counts (10 000 and
  1 000, [U]), puts the seed in `inputs` and prints a failing case's seed (§56.0 rule 3); one item. BD-034.06: the
  CG3-01 permutation property over random formulas stated no size; it now has a seeded generator ([U] form), §48.6's
  1,000 permutations per case over [U] 100 cases, seed in `inputs` and a failing seed printed; and it runs the
  G-VV-CG0-01 (PD-13) and CG3-01 (PD-540) arms in `fchem-formula`'s tests with no §48.2 conformance entry; it now
  writes both, with a read-back unit test and failure row (PD-14's arm stays BD-038's); two items. BD-034.07: the rows
  read "Exact (C0), `cross-isa`", §45.1's class name, where CG5-01 and §45.5 require the five-property product; each
  row now states `ExactValue`, `cross-isa` (§48.8), no stochastic estimand, portability, and bound provenance none
  [U]; one item. BD-034.09 and the container's Evidence cite the entries (one item; the container's Plan references
  rewrapped to 118 columns, wording). .01–.04 and .08 unchanged: the grammar with PRP-010's sign-first charge parses
  (`SO4-2`, `SO42-`, `[Cu(NH3)4]2+`, `[Cu(NH3)4]+2`), the [U] `[` rule, the typed refusals with
  `-COMPOSITION-UNCLOSED` [203], canonical order and the LCM-scaled balance, and the `J0-network` e2e match live §13
  (table, FACT), §13.2, §29.6 (ID, NUM rows), §30.2, §48.3, §50.0 and §56.0. R3–R5's BD-034.01 and BD-034.08
  questions stand. 0 dropped tokens.
  - Question: §45.5 gives no bound-provenance value for an `ExactValue` operation. Default used (BD-034.07): none,
    since an exact value carries no bound.
- BD-037 (5 children): unchanged: the M0 row (ADR-016.1; L1, one edge to `molgraph`, FD 01, 02, TARGET 5–10k with
  2–4k by month 2, scope "records, MWD with basis, BigSMILES subset; no network maths", first receipt `J0-network`),
  the empty `--locked` crate, the ten `CONTRACT.md` headings with the empty determinism table, the identity and
  inherited-claim boundary (INV-RUNG-07, INV-ID-91), `FCHEM-IO-BIGSMILES-DESC` and `-MWD-INVALID`, rule 2(e)'s owned
  gates (CG0-12 PD-21, CG0-01's PD-14 arm, CG3-11 PD-33 with molgraph's PD-541, G-ID-91 at M2, G-ID-07 at M3, CG5-01,
  CGO-01), D1P-012's non-blocking `check-substrate` items and the close-out's D-009, budget and hand-off record match
  live §13 (table), §13.4, §13.5, §29.6 (IO row), §44.2 row 5, §44.3 (.1), §44.5, §48.3, §48.6, §50.1 (G-ID-07,
  G-ID-91) and §56.0 rules 1, 2 and 5; a row runs no arm, so §48.2's entries are BD-038's. Agrees with agy_p3.
  0 dropped tokens.
- BD-051 (3 children) [substantive]: BD-051.02's error model listed four DATA codes as `fchem-packs`'s; the live
  §29.6 DATA row now gives it three more by default (beads D1: `-LINEAGE-AUDIT-MISSING`, BD-122; `-EMIT-FAMILY-LIMIT`
  and `-EMIT-GRAMMAR`, BD-127) and assigns `-LAB-PROVENANCE-INCOMPLETE` to `fchem-cli` and `-POOLING-UNREGISTERED` to
  `fchem-vv`, so `CONTRACT.md` names all seven with their beads and the other owners; the CGO-03 owner cell gains
  `fchem-vv` (driver, M0 fixture) as §48.11 has it (wording); one item. .01, .03 and the rest of .02 unchanged: the M0
  row with `registry`, `claim`, the `fchem-pack` bin and FD 02, 03 deferred to BD-052, the 5–10k budget with its
  2–4k slice, NL-01…NL-05 and NL-08, the licence-tier boundary, the empty determinism table, the CG0-09, CG3-04,
  G-DATA-01/-02/-06/-93/-13/-91/-97 and G-ID-03 rows, and the D1P-012 close-out match live §7.4, §44.2 row 11,
  §44.3 (ADR-016.13), §48.3, §48.6, §50.1 and §56.0 rule 2. 0 dropped tokens.
- BD-038 (10 children) [substantive]: PRP residue and one gap. BD-038.03 and .05: the repeat-unit atom-permutation
  property stated no generator or count, and the no-panic property ("arbitrary input", 10 000 [U] from a logged
  seed) no generator; each now states a seeded generator ([U] forms: atom-order permutations of BD-038.01's fixture
  specs; 0–256-byte strings and single-character mutations of the unit strings), a count (1,000 permutations, [U]
  from CG3-01's, §48.6; 10 000 kept), the seed in `inputs` and a failing seed printed (§56.0 rule 3); one item each.
  BD-038.08 runs the G-VV-CG0-12 (PD-21) and CG0-01 polymer (PD-14) arms in `fchem-polymer`'s tests with no §48.2
  conformance entry; it now writes both, with a read-back unit test and failure row; the grammar suite has no M0
  gate id (G-ID-07, which includes it, is M3), so no entry; one item. BD-038.07: "exact (C0), `cross-isa`" is §45.1's
  class name; each row now states §45.5's five properties (`ExactValue`, an interval-carrying MWD check
  `CertifiedEnclosure` with `VerifiedInterval` per §45.5 rule 3, `cross-isa` per §48.8, no estimand, portability,
  bound provenance none [U]) as CG5-01 requires; one item. BD-038.02: the moments-only refusal (§13 table) had no
  code; it now refuses `FCHEM-IO-MWD-INVALID` [U]; one item. BD-038.10 and the container's Evidence cite the entries
  (one item; container Plan references gain §48.2, wording). .01, .04, .06 and .09 unchanged: the types with PD-14's
  compile-fail, `NetworkModelId` as output only, the committed grammar suite (fixed strings, so no rule 3 sizing) and
  the polyol e2e match live §13.4, §13.5, §29.6 (IO row), §30.2, §44.3 (.1, .3), §48.3 and §50.1 (G-ID-07, G-ID-91).
  R3–R5's BD-038.09 question stands. 0 dropped tokens.
  - Question: §29.6's `FCHEM-IO-MWD-INVALID` lists Mn ≤ 0, Mw < Mn, Đ < 1 and missing basis, not a moments-only
    record, which the §13 table refuses with no code. Default used (BD-038.02): `FCHEM-IO-MWD-INVALID`.
- BD-057 (3 children) [substantive]: BD-057.02's error model was "none at the row" [U], but four live §29.6 rows name
  `fchem-vv` as an owner (CLM authority `-BOUND-UNPROVEN`; CLM use `-ERROR-TARGET-MISMATCH`, `-MONITOR-UNREGISTERED`
  and, since beads D1, `-ANOMALY-OPEN`; GYM `-COUPLING-UNDECLARED` … `-SCORING-TARGET`; DATA `-SPLIT-CUTS-GROUP`,
  `-SPREAD-AS-UNCERTAINTY`, `-CIRCULAR-TARGET` and D1's `-POOLING-UNREGISTERED`), so `CONTRACT.md` names those rows
  and raises nothing at the row; its gate table also lacked the live §48.10 planted defects PD-450 (CGR-01) and
  PD-451, PD-452 (CGR-05), now listed with a note that the parent's table omits them; Done when and Plan references
  follow; two items. .01 and .03 unchanged: the six normal dependencies, FD-05/-08/-09 and FD-15 as dev-dependencies,
  the 4–8k budget, the CGR-06 receipt exemption and the close-out match live §41.4, §44.2 row 26, §44.3 (ADR-016.7),
  §48.4, §48.8, §48.10, §48.11, §50.3 and §56.0 rule 2. 0 dropped tokens.
- BD-076 (3 children): unchanged: the M1 row (ADR-007) with `elements` and FD-01…03 only, Cx-free, the
  OPEN-SUB-02 toolchain default, the verbatim 1.5–3k budget, `CONTRACT.md` (ten headings, `J0-touch` worker request
  quoting §38.8 step 5, INV-WK-08, INV-SUB-06's ≤ 12 kinds, INV-WK-04, the §29.6 WK row, OPEN-SUB-07/-11 defaults,
  and G-WK-04, CGX-07 with PD-50, G-WK-100's §43.6 arms and the INV-WK-08 lint) and the close-out match live §29.6
  (WK row, unchanged), §43.1, §43.4, §44.2 row 21, §48.9, §50.1 (G-WK-04, G-WK-100), §53.1 and §56.0 rule 2. The
  journey note (worker stage `Refused(FCHEM-WK-NOT-ADMITTED)` in BD-130 until G-WK-01) agrees with §40.1's month 0–1
  row (beads D1); its gate records are §50.0's M1 `docs/delivery/` form. Agrees with agy_p3. 0 dropped tokens.
- BD-040 (5 children) [substantive]: BD-040.03: §29.6's ID row now lists `fchem-formulation` as owner of
  `FCHEM-ID-UNKNOWN-COMPOSITION` (an `IngredientRef::OpaqueGrade` or unverified composition where resolved
  composition is required, §31.1; beads D1), which the row's Error model omitted; it now names the code, raised from
  BD-041, beside `FCHEM-NUM-OVERFLOW` and BD-554's two DATA codes; Plan references rewrapped; one item. .01, .02, .04
  and .05 and the rest of .03 unchanged: the M0 row (L1, edges to `molgraph` and `polymer`, FD 01, TARGET 4–8k, first
  receipt `J0-network`), the empty `--locked` crate, the ten headings with the per-operation table, the D12 index
  boundary, rule 2(e)'s owned gates (CG0-04 PD-09, CG0-03 PD-02/PD-542, CG3-01, CG3-07 PD-31, CG3-11 PD-33, G-DATA-15,
  G-DATA-90 at M1, G-ID-40 at M4, CG5-01, CGO-01), D1P-012's non-blocking `check-substrate` items and the close-out's
  OPEN-SUB-06, budget and hand-off record match live §13 (table), §13.4, §13.5, §29.6, §30.2, §31.3, §44.2 row 6,
  §44.5, §48.3, §48.6, §50.1 and §56.0 rules 1, 2 and 5; a row runs no arm, so §48.2's entries are BD-041's.
  0 dropped tokens.
- BD-042 (5 children) [substantive]: BD-042.03: §29.6's ID row assigns `FCHEM-ID-SOURCE-AMBIGUOUS` and
  `-JOINT-SUPPORT` to `fchem-registry` (§8.1; BD-454; beads D1), and the row's Error model named only
  `-EQUIVALENCE-TRANSPORT` and `-ESTIMAND-MISMATCH`; it now names all four, arriving with BD-552 and with BD-454 at
  M1; Plan references gain §8.1 and are rewrapped; one item. .01, .02, .04 and .05 and the rest of .03 unchanged: the
  M0 row (L1, edges to `molgraph`, `polymer` and `formulation`, FD 01, 03, TARGET 2–4k, first receipt `J0-network`),
  the empty `--locked` crate, the ten headings with the per-operation table, the identity and Sev-0 collision
  boundary, INV-ID-09's 32 bytes, rule 2(e)'s owned gates (G-ID-05, CG3-02 PD-27, CGX-04 PD-47, G-ID-90
  PD-444/PD-445 with BD-552, G-ID-70 PD-176 at M1, G-WEDGE-00 row 3, CG5-01, CGO-01), D1P-012's non-blocking
  `check-substrate` items and the close-out's ED-14 equivalence rule, budget, CGX-04 [U] and hand-off record match
  live §13 (table), §13.3, §29.6, §30.1, §30.2, §30.7, §30.8, §37.5, §44.2 row 7, §44.5, §48.6, §48.9, §50.1 and §56.0
  rules 1, 2 and 5; a row runs no arm, so §48.2's entries are BD-043's, BD-552's and BD-454's. 0 dropped tokens.
- BD-181 (7 children) [wording only]: reviewed last, after PASS PRP FIX3 cc_v8 DONE. The container's Evidence still
  listed `upstream.lock` with "sibling revisions and reasons"; live §32.5 now puts "each sibling's revision and
  tracked-file hash (§41.5 encoding; beads PRP)" there, so it names the hashes as BD-181.05 and .07 already do.
  BD-181.05's Plan references add §41.5, which its body uses. The PRP-027, cod_f4 M4 and cc_v8 L2 edits hold: .01
  records and recomputes each sibling's `fchem-deps-clone-v1` digest (domain and 0x01/0x02 file-pair records over
  `git ls-files`) with the Git-tree-hash and same-HEAD controls; .02 logs the clone's `deps_clone_blake3`; .05 and .07
  recheck the same digest. .02's and .07's restoration checks are fixed recomputations, not random properties, so
  §56.0 rule 3 does not apply. The revisions with reasons, the two planted controls, the external compile and the
  OPEN-DATA-10 default match live §32.5 (FACT, DESIGN), §41.5, §41.7 DESIGN 2(b) and §53.1's OPEN-DATA-10 row.
  0 dropped tokens.

## Lead follow-up after the family lines

- M0 gate-record form (§50.0; beads D1, D1P-025): BD-029.08, BD-030.08, BD-034.06 and BD-038.08 already said "write
  the `gate_evidence`" in their steps, but their Files lines placed the record "under `docs/delivery/`", the form
  D1P-025 gives M1 gate beads outside BD-084's descendants. §50.0 reads "Gate records are `fchem-ledger` entries from
  M1 and registry `gate_evidence` before", and BD-058 and BD-059 put that registry in `fchem-claims.json` at the
  workspace root. Each Files line now names the registry `gate_evidence` entry there, bound to the candidate revision
  (§49.3 rule 2), with one superseding acceptance item and a notes line. This is the same rule BD-603.09 applies, and
  R6 cc_p10 applied it in lane 1 (BD-068.11 among others). It is substantive, and its four families were already
  marked substantive. The text predates round 6, and agy_p3's lines do not discuss it. 0 dropped tokens after the
  edit.
- Fork D's BD-044 line leaves the container's Evidence listing `check-substrate` green, read through the close-out's
  non-blocking form (§56.0 rule 2's D1 sentence), as fork B did for BD-028 and BD-031. One convention for the round.
- BD-057's log line was rewrapped to 118 columns, with its word sequence unchanged.

## Concurrent edits

The start-of-round export (223 partition issues) was diffed against `.beads/issues.jsonl` at close. 59 issues in 20
families changed, and every change carries an `R7 cc_p14` notes line. No other pane edited a partition issue during
the round; PRP FIX3's only BD-181 edit (cc_v8 L2 on BD-181.02) predates the round start and was checked in BD-181's
line.

## Questions

All six take the default stated under the family line; none blocks a close.
- `xtask` has no `CONTRACT.md`, so §48.2's per-arm entries for xtask arms have nowhere to go (R8 Group B): BD-603
  (G-SUB-103) and BD-021, BD-023–BD-027. Default: no entry; the arm logs list the arms.
- §47.6 rule 4's `xtask integrate --check` has no stated behaviour (BD-603.07). Default: the checks and refusals with
  no ref transaction and no write, non-zero on a refusal.
- CGX-04's §48.9 owners are `fchem-molgraph`, `fchem-registry` and `fchem-gym`, but its PD-47 arm runs in
  `fchem-elements`' tests (BD-032.07). Default: the entry goes in the crate under test.
- §45.5 gives no bound-provenance value for an exact operation (BD-034.07, BD-038.07). Default: none.
- §29.6's `FCHEM-IO-MWD-INVALID` does not list a moments-only record, which the §13 table refuses with no code
  (BD-038.02). Default: `FCHEM-IO-MWD-INVALID`.

## Proposals

None. Every change in this round is supported by live plan text.

## Checks at close

- `python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: VERIFY OK; br
  equals the plan (258 beads, 694 blocks edges; 3052 issues), no cycles.
- `python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: 258 of 258 pass, 0
  skeletons; hierarchy 2704 children, 0 with problems.
- `br dep cycles --json`: 0 cycles.
- Archive drop-nothing (`contain_missing` over each archive against the live children): 0 missing tokens in all 34
  families.

## Totals

34 families (189 children): 14 unchanged, 4 wording only (BD-046, BD-049, BD-085, BD-181), 16 substantive (BD-021,
BD-023, BD-024, BD-026, BD-027, BD-029, BD-030, BD-032, BD-034, BD-038, BD-040, BD-042, BD-051, BD-057, BD-093,
BD-603). 59 issues written. Agy_p3 changed 2 of its 42 families. The cross-model check changed 20 of these 34, mostly
for plan text that postdates its pass: §56.0 rule 3 sizing, §48.2 conformance entries, §29.6 owner columns and the
§50.0 M0 record form. Nothing was committed, closed or deleted, and `--force` was never passed.

PASS BEADS R7 cc_p14 DONE
