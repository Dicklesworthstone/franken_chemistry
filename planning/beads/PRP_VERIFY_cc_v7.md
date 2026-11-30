# PRP Phase C cross-family verify — cc_v7

- **Verifier:** `cc_v7` (Claude), checking Codex's integration `cod_i2`, with two read-only subagents.
- **Briefs:** `POLISH_PROPOSALS_BRIEF.md`, under `D1_PROPOSALS_BRIEF.md`, `R1_PROPOSALS_BRIEF.md` (Phase C) and
  `R2_PROPOSALS_BRIEF.md` (the lesson for integrators: a lost clause or a narrowed rule is a High).
- **Inputs:**
  - the register `PRP_PROPOSALS.md` (`aeec255`);
  - the integration commit `901e062`, with log `PRP_INTEGRATION_cod_i2.md`;
  - the plan diff `3512c3b..901e062`: 50 hunks. No plan commit lands after `901e062`, and the working-tree plan equals
    HEAD;
  - the live `br` text, read with `br show` and a full `br list --json` export on 2026-11-29/30.
- **Concurrent edits:** polishers were editing during the check. Where a later edit changed a bead the log wrote, its
  row names the editor. The editors were `ROUND_7_cod_p9` (uncommitted) and cod_i2's own later passes. `ROUND_8_cc_p11`
  has no PASS line yet, and `ROUND_10_agy_p5` is in progress.
- **Read-only:**
  - nothing in the plan or `.beads/` was edited, and no file was deleted;
  - `import_beads.py` was not run;
  - only `check_plan_ids.py` and `check_beads_dag.py` were run, and they write nothing.

## Verdict

The integration mostly holds.

**Plan.** Every accepted entry's plan edit is in the diff, matches its register text and matches once:

- 29 Accept and 11 Accept-with-correction entries;
- the overlap read-back edits to §56.7, §54.10 and §56.0.

The three Done-when changes are exact:

- BD-139's, BD-167's and BD-353's br Done-when sections and acceptance item 1 equal their §56 rows verbatim;
- items 2–3 are unchanged, and one item is appended to each of BD-139 and BD-353;
- BD-167 → BD-152 is a live `blocks` edge.

**Checkers.** `check_beads_dag.py` reports 258 beads, 694 edges, ALL OK, with the chain lengths and largest SCC
unchanged from baseline. `check_plan_ids.py` reports 0 duplicates in App. K and the same 21 known undefined references.

**br edits.** 173 of the 182 logged br diffs are live verbatim. The other nine are explained under "Changed later"
below, and none was lost.

**Problems.** The clause moves in the forward children did not all survive intact. One moved predicate loosened a
kill (H1). One overturned-default fix narrowed §45.5 (H2). The PRP-001 reservoir rule has residue that Codex declined
on grounds the plan does not support (M1).

**Totals:** 2 High, 11 Medium, 26 Low.

## Findings

### High

**H1. FW-10.10 (PRP-015): the moved KILL-GYM-152 predicate drops "physical" and "on its planted worlds".**
- **Plan, §51.1 (L12547):** "By the M4 exit G-GYM-62 has not passed on its planted worlds, or no physical measurement
  chosen by `study.identify` has identified a parameter combination that the gap-ladder design left flat".
- **Pre-integration FW-38.11** quoted the same clause and decided "whether any physical measurement chosen by
  `study.identify` identified a combination the gap-ladder design left flat".
- **Current FW-10.10 text:** "- KILL-GYM-152: check G-GYM-62 and a `study.identify`-chosen measurement identifying a
  gap-ladder-flat combination. Its fallback keeps designs on the gap ladder and preserves the harness."
- **Why it is a High:** a virtual or synthetic measurement would now stop the kill. That loosens an epistemic rule in
  a clause the integration moved.
- **Fix, description:** "- KILL-GYM-152: check G-GYM-62 on its planted worlds and whether a physical measurement chosen
  by `study.identify` identified a parameter combination the gap-ladder design left flat (§51.1). Its fallback keeps
  designs on the gap ladder and preserves the harness."
- **Fix, appended acceptance item:** "- [ ] KILL-GYM-152 counts only a physical measurement chosen by `study.identify`
  that identified a combination the gap-ladder design left flat, after G-GYM-62 passed on its planted worlds (§51.1).
  A planted virtual-measurement receipt still fires the kill."
- **Notes line:** "PRP verify cc_v7: H1".
- **Pre-existing, for the lead:** §26.6's own KILL-GYM-152 row (L5699) reads "no measurement chosen by
  `study.identify`", without "physical". §51.1 governs the kill; align §26.6 to it in a later cycle.

**H2. BD-308.01, .02, .03 and .05 (cc_p8 Q#17, §3.4): the new determinism rows narrow §45.5 from five properties to
two.**
- **Plan, §45.5 (L10793):** "Every operation and mode declares a product of five properties". The table's five are
  numerical semantics, bound provenance, replay scope, stochastic estimand and portability.
- **Plan, CG5-01 (L11676):** "The §45.5 property product (numerical semantics, bound provenance, replay scope,
  stochastic estimand, portability) declared per public operation".
- **Current text, all four bodies:** "Declare each operation's applicable numerical and replay properties (BD-604,
  CG5-01)."
- **Current text, all four appended items** (BD-308.01 shown): "… The read-back test checks its §45.5 numerical and
  replay properties (BD-604, CG5-01)."
- **Effect:** bound provenance (which a `Verified` enclosure needs), stochastic estimand and portability are dropped
  from both the declaration and the test.
- **Fix, each body:** "Declare each operation's five §45.5 properties (numerical semantics, bound provenance, replay
  scope, stochastic estimand, portability; BD-604, CG5-01)."
- **Fix, appended item in each:** "- [ ] Supersedes the previous item's "numerical and replay properties": each added
  §45.5 row declares all five properties (numerical semantics, bound provenance, replay scope, stochastic estimand,
  portability; §45.5, CG5-01), and the read-back test fails a row missing any of them."
- **Also fix:** the appended items in BD-308.02 ("for the public operations for SlotSemantics::Tensor") and BD-308.03
  ("for any new public tensor-fill operations") have a templating slip. Reword both when superseding.

### Medium

**M1. PRP-001 residue: four plan clauses still close balances over five reservoirs without the counterface. Codex
declined to fix them for a reason the plan does not support.**
- **Codex's reason:** "INV-DUR-50 and BD-354's §56 row still enumerate the earlier five without saying the list is
  exhaustive."
- **Why that reason fails:** each list is the closure domain of a balance equation. §39.2 (L8972) requires "the wipe
  extract or counterface transfer measured as a reservoir: a pure transfer (rub, wipe, bloom) leaves the species total
  unchanged". So a `CounterfaceTransfer`, now one of the ten §39.2 kinds, breaks a five-reservoir closure on honest
  code.
- **The br children already disagree with their container:**
  - BD-354.04 (L37): "across bulk, surface, wipe, counterface, medium and vapour";
  - BD-354.04 item 4: "all six reservoirs";
  - BD-354.09: "across all six reservoirs".
- **Current BD-354 container text:** its Done-when section, acceptance item 1 and clause-coverage item 4 all read
  "+ net transferᵢ across bulk, surface, wipe, medium and vapour".
- **Fix (plan).** Each current string matches once.
  - §9.8 INV-DUR-50 (L2046): "each species closes its amount balance across bulk, surface, wipe, medium and vapour
    reservoirs and the network's bound groups" → "each species closes its amount balance across bulk, surface, wipe,
    counterface, medium and vapour reservoirs and the network's bound groups (beads PRP)".
  - §12.3 (L2700): "each species' amount balance across bulk, surface, wipe, vapour and external reservoirs, nᵢ(t)" →
    "each species' amount balance across bulk, surface, wipe, counterface, vapour and external reservoirs, nᵢ(t)".
  - §16.6 G-RUNG-52 (L3356): "every species conserves mass across bulk, surface, wipe, vapour and external reservoirs
    to 1e-12 relative" → "every species conserves mass across bulk, surface, wipe, counterface, vapour and external
    reservoirs to 1e-12 relative".
  - §56.5 BD-354 row (L14202): "+ net transferᵢ across bulk, surface, wipe, medium and vapour, element" → "+ net
    transferᵢ across bulk, surface, wipe, counterface, medium and vapour (beads PRP), element".
- **Fix (br).**
  - BD-354: replace the "Done when (plan text, verbatim)" section and acceptance item 1 with the new row text, and
    keep items 2–3 in order.
  - BD-354 clause-coverage item 4: add "counterface" to its list.
  - Log the R2 clause table. One token is added and no clause is removed.
  - Notes line on BD-354: `beads PRP: PRP-001 (cc_v7 M1)`.

**M2. FW-35.06, FW-36.09 and FW-38.11 (PRP-015): acceptance items that still require the moved M4 decisions were
never superseded.** Each new item supersedes only "the M4 decision clauses in item 1". These items still stand:
- **FW-35.06:**
  - item 2: "Decision table: MEASURED-MISS only on a measured CriterionNotMet; UNMEASURED-KILLED with Unavailable or
    OperationallyBlocked otherwise; never CAP-QUEUED";
  - item 3: "After firing, virtual PROT-AGE-07 runs refuse FCHEM-PROT-NO-PHYSICS";
  - item 5: "the decision record and module state go to FW-10.10".
- **FW-36.09:**
  - item 2: "Validator rejects a planted `MEASURED-MISS` without data and a shelving without re-open trigger";
  - item 4: "Decision record and module state handed to FW-10.10".
- **FW-38.11:**
  - item 1: "KILL-GYM-150, -151 and -152 decided at the M4 exit in the §51 form …";
  - item 2: "Validator rejects a planted MEASURED-MISS without evidence …";
  - item 4: "Decision records and module states handed …";
  - item 5: "… the cut-to-recorder test asserts it". That test is no longer in the body.

Fix, appending one item to each bead:
- **FW-35.06:** "- [ ] Supersedes items 2, 3 and 5 on the decision. The decision table, the never-CAP-QUEUED rule,
  the post-firing PROT-AGE-07 refusal and the decision record belong to FW-10.10 (its step 2 and property tests). This
  child hands FW-10.10 its M3 evidence digest and module state, and its tests validate that hand-off."
- **FW-36.09:** "- [ ] Supersedes items 2 and 4 on the decision. The check against `MEASURED-MISS` without data and
  the KILL-RUNG-150 decision record belong to FW-10.10. This child's validator rejects a missing or mismatched
  evidence digest and a shelving without a re-open trigger, and hands its M3 evidence and module state to FW-10.10."
- **FW-38.11:** "- [ ] Supersedes items 1, 2, 4 and 5 on the decisions. The M4 decisions, the check against
  `MEASURED-MISS` without evidence, the three decision records and the unset-tolerance cut-to-recorder test
  (KILL-GYM-150 `UNMEASURED-KILLED`, `OperationallyBlocked`, virtual mode shelved, never `MEASURED-MISS` or
  `Continue`) belong to FW-10.10. This child publishes the M3 entries, the gate evidence and the dated pending inputs
  by digest."

**M3. FW-35.06, FW-36.09 and FW-38.11 (PRP-015): the fail-closed re-open trigger defaults were dropped.**
- **The defaults the old texts carried:**
  - FW-35.06: "[U: trigger; default: a new measured PROT-SURF-60 series with sealed held-out counts]";
  - FW-36.09: "[U: default: a new G-RUNG-06 attempt on held-out measured network data]";
  - FW-38.11: "[U: default: a new passing gate record plus the missing evidence]".
- **The current step 1 texts name only the field:**
  - FW-35.06: "…the module state, re-open trigger, fallback and month-24 kill date.";
  - FW-36.09: "…the graph-first shelved form, recorder and re-open trigger.";
  - FW-38.11: "…shelved forms, recorders and re-open triggers.".
- **FW-10.10** also says only "… fallback and re-open trigger".
- **Why it matters:** the validators still reject a shelving without a trigger, so an implementer would have to invent
  one.
- **Fix, restoring each default at the end of its step 1:**
  - FW-35.06: "… re-open trigger [U: default: a new measured PROT-SURF-60 series with sealed held-out counts], fallback
    and month-24 kill date."
  - FW-36.09: "… recorder and re-open trigger [U: default: a new G-RUNG-06 attempt on held-out measured network
    data]."
  - FW-38.11: "… recorders and re-open triggers [U: default: a new passing gate record plus the missing evidence]."

**M4. FW-10.10 (PRP-015): the moved KILL-DUR-61 bullet lost the no-delete guard, and KILL-GYM-150 lost "with its
harness".**
- **Old FW-35.06 step 2:** "The design, cards, harness, planted arms and this record stay in the tree; nothing is
  deleted or renamed". Its failure row: "| Module deleted or renamed | ADR-015 violated |".
- **Current FW-10.10, KILL-DUR-61:** "… Revoke the virtual PROT-AGE-07 binding on firing so it refuses
  FCHEM-PROT-NO-PHYSICS and the surface slot stays measured-only." It has no retention clause.
- **Current FW-10.10, KILL-GYM-150:** "The virtual mode stays shelved and comfort measured-ingest only …". §51.1
  (L12545) says "the virtual mode is shelved with its harness".
- **Why Medium, not High:** the guard survives in FW-35.06's Purpose ("a shelved module is never deleted or renamed
  (ADR-015)") and in G-WEDGE-04 row 5.
- **Fix, appended to the KILL-DUR-61 bullet:** "The design, cards, harness, planted arms and FW-35.06's record stay in
  the tree; nothing is deleted or renamed (ADR-015)."
- **Fix, KILL-GYM-150 bullet:** "The virtual mode stays shelved with its harness, and comfort measured-ingest only,
  when …"
- **Fix, new failure row:** "| A fired module kill deletes or renames the module, its harness or planted arms |
  ADR-015 violated; G-WEDGE-04 row 5 red |".

**M5. FW-10.10 (PRP-052): the cap property test still covers never-opened rows only.**
- **Current text:** "an entry that neither cites its producer's handed cap-state record (FW-12.03, FW-24.10,
  FW-31.06, FW-32.10, FW-33.08, FW-34.09) nor, for a row that never opened, is written from the manifest;".
- **The rule it should test:** step 4 and item 9 now quote §54.10 as amended: "opened with that arm incomplete".
- **Fix:** "… nor, for a row that never opened or opened with its arm incomplete and handed no receipt, is written from
  the manifest; a fixture row opened at M4 with its arm incomplete and missing from the record;".

**M6. FW-47.04 (PRP-019): the superseding item names the wrong item.**
- **Current item 7:** "Supersedes item 6’s unverified ratio direction. …".
- **The real target:** the `[U]` direction is item 4 ("… §18.5 leaves the direction open [U] …"). Item 6 is the
  reserve-scaling test, which now reads as superseded.
- **Fix, appended item:** "- [ ] Corrects item 7's pointer: it supersedes item 4's [U] on the ratio direction
  (§18.5: estimate ÷ measured wall time). Item 6's reserve-scaling test stands."

**M7. FW-38, FW-36 and their siblings (PRP-015): clause-coverage text still gives the kill decisions to the M3
children.**
- **Current FW-38:**
  - clause item 11: "FW-38.11 writes the decision records and module states";
  - Body items: "KILL-GYM-150, KILL-GYM-151, KILL-GYM-152 (FW-38.11)".
- **Current FW-36:**
  - "FW-36.09 the `SpatialCure` module record and KILL-RUNG-150";
  - item 6: "module record and kill FW-36.09, whose decision record FW-10.10 records".
- **Stale sibling pointers:**
  - FW-35.03: "and FW-35.06 decides KILL-DUR-61 at the M4 exit";
  - FW-35.02: "FW-35.06 records KILL-DUR-61 `UNMEASURED-KILLED` with status `OperationallyBlocked`";
  - FW-36.06: "(FW-36.09 records that)";
  - FW-38.04: "if KILL-GYM-151 fires (FW-38.11)";
  - FW-38.07: "if KILL-GYM-152 fires (FW-38.11)";
  - FW-38.10 item 4: "(KILL-GYM-150; FW-38.11)";
  - BD-175.07: "kill decisions, e.g. … FW-38.11 for modules 10–12".
- **Fix, FW-38 item 11:** "11. §54.9's recorder rule (beads D1 / D1P-039) for the three month-24 module kills:
  FW-38.11 publishes the M3 module entries and evidence digests; FW-10.10 decides the kills and records the entries in
  BD-175's table (beads PRP)."
- **Fix, FW-38 Body:** "KILL-GYM-150, KILL-GYM-151, KILL-GYM-152 (FW-10.10, from FW-38.11's M3 hand-off)".
- **Fix, FW-36:**
  - "FW-36.09 the `SpatialCure` M3 module record and evidence hand-off for FW-10.10's KILL-RUNG-150 decision";
  - item 6: "module record FW-36.09, whose M3 evidence FW-10.10 uses to decide KILL-RUNG-150 and record the month-24
    entry".
- **Fix, siblings:**
  - "FW-35.06 decides" → "FW-10.10 decides (from FW-35.06's M3 hand-off)";
  - "FW-35.06 records" → "FW-10.10 records";
  - "(FW-36.09 records that)" → "(FW-10.10 records that)";
  - "(FW-38.11)" → "(FW-10.10)".
- **Fix, FW-38.10 appended item:** "- [ ] Supersedes item 4's FW-38.11 pointer: FW-10.10 reads this dated receipt and
  applies KILL-GYM-150's fallback at M4."
- **Fix, BD-175.07:** "… hand it their module states and evidence (e.g. FW-30.10 for debonding, FW-38.11's M3
  hand-off for modules 10–12)".

**M8. BD-181.01 and BD-181.03 (PRP-027): the hash the producer records is not the §41.5 hash its consumer checks.**
- **The consumer:** BD-181.05 now checks "the revision and §41.5 tracked-file hash of each sibling equal BD-181.01's
  record". The register asked that "BD-181's children record the hash beside the revision".
- **Current BD-181.01 (not edited):**
  - step 2: "Record each revision, its reason and its tree hash (the input to BD-181.05 and to BD-181.03's re-hash
    arm)";
  - Done when: "… with its reason and tree hash".
- **Current BD-181.03 Inputs:** "the recorded sibling revisions and tree hashes".
- **Plan, §41.5 (L9631):** "each sibling clone's hash in `upstream.lock` (§32.5) uses the same records and domain
  record over that clone's `git ls-files` paths".
- **Fix, BD-181.01 step 2:** "2. Record each revision, its reason and its tracked-file hash (§41.5 encoding: the
  `deps_clone_blake3` file-pair and domain records over that clone's `git ls-files` paths; §32.5; beads PRP), the
  input to BD-181.05 and to BD-181.03's re-hash arm."
- **Fix, BD-181.01 appended item:** "- [ ] Each sibling's recorded hash is the §41.5 tracked-file hash, and a planted
  git tree hash in its place fails the record check."
- **Fix, BD-181.03 Inputs:** change "tree hashes" to "§41.5 tracked-file hashes".
- **Notes line on both:** `beads PRP: PRP-027`.

**M9. BD-167.02, .04 and .06 (PRP-023): the Done-when sections still wait on BD-152.**
- **The dependency itself holds:** `br show BD-167` lists `fc-bd-152-ukt7 blocks`.
- **Current Done-when texts:**
  - BD-167.02: "(the mass-tracking family once BD-152's kernel exists; until then reported not run)";
  - BD-167.04: "(the mass-tracking case once BD-152 closes, reported not run until then)";
  - BD-167.06: "(the J-B mass-tracking leg cited when BD-152 closes, the DMA leg live here)".
- **BD-167.06 item 6** still requires "Done when reflects … the BD-152 mass-tracking deferral". Its item 7 supersedes
  only item 5.
- **Later edit:** R7 cod_p9 touched .04 and .06 but left their Done-when.
- **Fix, BD-167.02:** "(the mass-tracking family from BD-152's `mass_tracking`, a parent prerequisite)".
- **Fix, BD-167.04:** "(the mass-tracking case included, on BD-152's `mass_tracking`, a parent prerequisite)".
- **Fix, BD-167.06 parenthetical:** "(the J-B mass-tracking and DMA legs both live here, on BD-152's
  `mass_tracking`)".
- **Fix, BD-167.06 appended item:** "- [ ] Supersedes item 6's "and the BD-152 mass-tracking deferral": Done when names
  no BD-152 wait, and the J-B mass-tracking leg runs here on the parent's BD-152 prerequisite (§56.5; beads PRP)."

**M10. BD-302.08, BD-302.10, BD-303.02 and BD-303.03 (PRP-046): the design steps still assign the entry read-back to
`check-contracts`.**
- **Current text, the same in all four** (BD-302.08 step 4; step 3 in the others): "only formatting syntax is [U]
  (default: one line per arm, read back by `check-contracts`)."
- **The conflict:** this contradicts their appended items and §48.2, under which `check-contracts` checks "ten
  headings" (L11256). BD-303.04 was cleaned correctly.
- **Fix, all four:** "(default: one line per arm, read back by this bead's read-back test; `check-contracts` checks
  the headings only)".

**M11. BD-163.04 (PRP-048): acceptance item 2 still has the gate declare its kind.**
- **Current item 2:** "The gate declares its `GateKind` in the register (§48.2; INV-VV-80; CGR-80), …".
- **Why it conflicts:** item 6 clarifies item 4 only, and §48.2 (L11539–11540) now says "a gate's own bead reads that
  declaration and never re-declares it".
- **Fix, appended item:** "- [ ] Supersedes item 2's "The gate declares its GateKind in the register": G-GYM-05 reads
  the GateKind BD-505 declared (§48.2, INV-VV-80) and never re-declares it; the read-back test verifies the register
  entry, and the ≥ 90 / 100 criterion and the "gap ladder only" disposition stand."

### Low

#### Plan and App. K

**L1. App. K Total (PRP-006/008/041/042).**
- **Current:** "Total: 1,584 IDs (counting".
- **Why it is wrong:** App. K has 1,586 ID rows, all unique, counted with python3 per group. The Total is the row
  count, as `PLAN_R7.md` (1,529 = 1,529) and `PLAN_R6X.md` (1,519 = 1,519) show. Codex's baseline of 1,579 undercounted
  1,581, probably by skipping the backticked `J0-rise` and `trace-0`.
- **Fix:** "Total: 1,586 IDs (counting".

**L2. PD-637's App. K row cites a section that does not contain it (PRP-041, carried from the register).**
- **Current:** "| PD-637 | a ternary frame map dropping the Maxwell–Stefan cross terms | §16.6 (G-RUNG-51; BD-353; beads PRP) |".
- **Why it is wrong:** PD-637 appears only at §50.2 (L12335), §56.5 (L14198) and App. K. §16.6's G-RUNG-51 text names
  PD-151, PD-417 and PD-418, not PD-637.
- **Fix:** "… | §50.2 (G-RUNG-51; BD-353; beads PRP) |", which matches PD-634–636 and PD-638.

**L3. RATE-DYNAMICS-UNDECLARED's App. K meaning breaks the twelve-word rule (PRP-051).**
- **Current:** "Rate claim without dynamics, a rate asked of a free-energy method, or a rate reused at an unequal spec" (19
  words).
- **Fix:** "Rate without dynamics, asked of free-energy methods, or reused at unequal spec" (12 words).

**L4. §56.1's edge history does not record the new edge (PRP-023).**
- **Current:** "… and after beads D1 proposals, 2026-11-29).**" and "… BD-106 → BD-102; beads D1). At R3 it".
- **Fix:**
  - "… after beads D1 proposals, 2026-11-29, and after beads PRP proposals, 2026-11-29).**", changing the preceding
    "and after beads D1" to "after beads D1";
  - "… BD-106 → BD-102; beads D1); beads PRP added one edge (BD-167 → BD-152; beads PRP). At R3 it".

**L5. Five plan prose lines run over 118 columns** (PRP-012, 027, 046, 028; the register said "reflow" for each).
Replace each block with the rewrapped text below. The words are unchanged.
- **L4329–4331, now 125 columns:** "reaction-source law node offered upstream as UA-20). It lowers through
  `worker.call` as one new `Describe`-declared / worker capability operation under §43.6's seven control verbs (never
  a new frame kind; beads D1) under the ≤ 12 / ratchet (INV-SUB-06; v1 uses 7), so the opcode set stays closed;
  whether that capability operation is added is / OPEN-RUNG-40. …" ("/" marks the new line breaks).
- **L7297–7298, now 169 columns:** "… The binary's BLAKE3 and each sibling's revision and / tracked-file hash (§41.5
  encoding; beads PRP) go in `upstream.lock`; `import-upstream` and G-DATA-05 run that binary / with absolute paths.
  The week-1 smoke test decides".
- **L9632, now 130 columns:** "`git ls-files` paths. `normal_build_inputs_blake3` holds, per crate in package-name
  order, a crate record (tag `0x10`, / the package name), the file pairs of its `src/**` and `build.rs` paths in path
  order, then one TOML record (tag / `0x11`) holding the".
- **L11555–11559, now 146 columns:** "- **DESIGN. Gates live in the crate under test** (`tests/` plus the `CONTRACT.md`
  conformance list: one entry per gate / arm or rule, naming its id, its planted defect where it has one, and its test
  names, written by the bead that runs / that arm; beads PRP). Shared drivers, planted fixtures, convention vectors,
  the asymptotic-range fitter and the / closed-system σ auditor live in `fchem-vv` behind a non-release `gauntlet`
  feature; no crate is added for / verification (ADR-009)." Continuation lines are indented two spaces.
- **L14234–14235, now 181 columns:** "minted (BD-675 in this revision), so no id collides (R7 review), and is listed
  above its first dependent (§56.0); the / minting maps each forward child (FW-NN.NN) of the rows it mints to its new
  bead (beads PRP). Nothing below may start / before its opening condition. As each row opens, the bead that opens it
  also adds `fchem-gym`'s downward edge to that / crate (rung-meso, durability, io and process at M2, rung-md".

**L6. The PRP-010 comment misparses its own example.**
- **Current:** "// sign first: sulfate(2-) is SO4-2; SO42- is O42 with charge -1".
- **Why it is wrong:** under the grammar, `SO42-` is S plus O×42.
- **Fix:** "// sign first: sulfate(2-) is SO4-2; SO42- is S, O42, charge -1".

**L7. App. K "also" cells miss the new restatements (PRP-047).**
- **Current:** "… without fchem-thermo-bridge (UA-08) | §29.6 (also §36) |" and "… (D1 refusal no. 958) | §29.6 (also §19.3;
  BD-144) |".
- **Fix:** "§29.6 (also §16.7, §36)" and "§29.6 (also §19.3, §23.3; BD-144)".

#### br, across the integration

**L8. cod_i2's br edits added over-width prose lines, which reopens the Resolved claim of cc_p4 Q#4.**
- **The register's claim:** "Live scan: 0 prose lines over 118 in any FW child".
- **The counts, over wrapped description prose (table rows and the verbatim Done-when excluded):**
  - FW children: 1 at `17b9dba`, 37 after `901e062`;
  - all children: 22 before, 91 after.
- **Codex's recheck** calls these "other over-width prose".
- **Children whose over-width count rose in `901e062`:**
  - FW: FW-10.10 (5), FW-19.01 (3), FW-19.08, FW-19.11 (2), FW-26.01, .02, .03, .05, FW-28.08, FW-29.03, FW-30.10 (2),
    FW-30.11, FW-33.08, FW-35.06 (2), FW-35.07 (3), FW-36.09, FW-36.10 (2), FW-37.01 (2), FW-38.10, FW-38.11,
    FW-38.12, FW-44.08, FW-47.04;
  - BD: BD-004.03, BD-130.04, BD-139.05, BD-147.11, BD-159.08, BD-160.07, BD-161.07, BD-165.07, BD-165.08, BD-168.09,
    BD-175.07, BD-180.09, BD-181.05 (4), BD-181.07, BD-302.08, BD-302.10, BD-303.02, BD-303.03, BD-303.04 (2),
    BD-308.01, .02, .03, .05, BD-352.01, BD-353.06, BD-354.06, BD-354.08, BD-400.11, BD-500.06.
- **Fix:** reflow those paragraphs to 118 columns in the next polishing pass, without changing the text.

#### br, log lines 406–3595

- **L9. FW-30 epic (PRP-033).** Its copied `## Work (plan text)` lacks the amended row-30 clause. It is the only one of
  the 245 epic cells that differs from the live row. Current: "… `Underpowered` when the evidence fails the
  preregistered adequacy check or `CriterionNotMet` …". Fix: after "adequacy check", insert " (an unregistered design
  or adequacy check blocks holdout access and scoring: `Pending` before the M4 exit, `OperationallyBlocked` at it;
  beads PRP)".
- **L10. FW-37.01 (PRP-051).** A "verbatim" quote is a paraphrase. Current: "(unequal specs refuse the same code) and
  INV-RUNG-63's mandatory axes (R6X review, S15)." Fix: the plan text (L3949), "(a reuse at an unequal spec refuses
  the same code) and INV-RUNG-63's mandatory axes (R6X review, S15; beads PRP)."
- **L11. FW-33.08 (PRP-014).** Current: "…The row dates KILL-GYM-494 at month 30 (§54.9, §51.1 and §28A.1). A tranche
  ending without its gate / record still uses KILL-PORT-40 (§51.1).." The line has a double period and an unindented
  continuation, and it lost "earlier" and "not this kill's". Fix: "  §56.6", this family. The row dates KILL-GYM-494 at
  month 30 (§54.9, §51.1, §28A.1); an A05 tranche that ends earlier without its acceptance-gate record is
  KILL-PORT-40's case (§51.1), not this kill's."
- **L12. FW-36.08 (PRP-019).** The "SR3 part verbatim" quote is stale. Current: "the estimate brackets the wall time
  (R3X review, S21)." Fix: the plan text (L3947), "the estimate brackets the measured wall time within the same
  declared ratio (R3X review, S21; beads PRP)."
- **L13. FW-28.08 (PRP-034).** Current failure row: "| R∅ selection reads the terminal held-out isotherm or is
  unsealed | Seal check fails; arm not scored ([U] default) |". Fix: "([U] default)" → "(§20.4)".
- **L14. FW-24.10, FW-31.06, FW-32.10, FW-33.08 and FW-34.09 (PRP-052).** They still quote the old §54.10 text,
  "every M5/M6 kill whose forward row does not open". Four of them also keep "[U: the cap case where this row opened at
  M4 …]". Their defaults match the new rule, and the register asked only for notes lines. Fix: quote the amended row,
  and replace each such [U] with "(§54.10 as amended, beads PRP)".
- **L15. FW-26.04 and FW-26.01 (cc_p7 Q#15).**
  - FW-26.04's Purpose and references read "the SR3 row opened by BD-120". Fix: "the engine row 26 admits
    (`fchem-rung-md`, §56.6 row 1, or the live BD-402-passing probe engine, BD-120)".
  - FW-26.01 reads "If neither engine qualifies, the row stays gated." Fix: "If neither engine qualifies, the row
    stays gated, never closed as dropped (ADR-015)."
- **L16. FW-25.05 (cc_p9 Q#6).** It calls G-CLM-40, the perception study, "this workbench arm". Fix: "The
  unregistered-input cut for this perception-study arm …".
- **L17. FW-38.10 (PRP-015).** Current: "applies the applicable §54.6 fallback". Fix: "applies KILL-GYM-150's §51.1
  fallback".
- **L18. FW-10.10, KILL-RUNG-150 bullet (PRP-015).** Current: "Without eligible data or SR3 entry, record
  `Unavailable`." The bullet also has no pass outcome. Fix: "Without eligible data, or if `fchem-rung-md` never opened
  (KILL-RUNG-04), record `UNMEASURED-KILLED`, `Unavailable`. Both passing keeps `SpatialCure` eligible (`Continue`)."
- **L19. FW-37.10 item 6 (PRP-032).** Current: "Keep the earlier due date if already decided". Fix, appended item: "-
  [ ] Clarifies item 6: a KILL-RUNG-151 decision already recorded before the M4 exit keeps its disposition."

#### br, log lines 3660–5412

- **L20. BD-176.08 (PRP-044).** In its appended item, "Otherwise record Continue (§51.1, §54.0 rule 7)" can be read as
  "if a policy is registered". The `Stop` is right: KILL-GYM-07's fallback (§51.1 L12527) keeps no design with re-entry
  criteria. Fix: "With no separately registered policy, a fired KILL-GYM-07 records `Stop` for the standalone foil
  audit and keeps the in-campaign check on winning candidates; a KILL-GYM-07 that does not fire records `Continue`
  (§51.1, §54.0 rule 7)."
- **L21. BD-174.06 item 4 and BD-171.07 item 5 (PRP-044).** Both still mark the action [U]. Current: "portfolio action
  [U], fail-closed default `Stop` on all-atom MD when fired and `Continue` when not" and "`Continue` on PASS ([U]
  default)". Fix, appended items:
  - BD-174.06: "Supersedes item 4's "portfolio action [U]": the action is §54.0 rule 7's fallback-as-policy, `Stop` on
    all-atom MD when KILL-RUNG-02 fires and `Continue` when it does not (§51.1; beads PRP)."
  - BD-171.07: "Supersedes item 5's "([U] default)": `Continue` on PASS is §54.0 rule 7's rule for a kill that does
    not fire (beads PRP)."
- **L22. BD-503.06 (PRP-048).** Current Done when: "the gate declares its `GateKind` from BD-505". Fix: "the gate reads
  its `GateKind` from BD-505".
- **L23. BD-159.08 step 3, BD-160.07 step 3, BD-168.09 step 4 and BD-503.06 step 3 (PRP-046/048 residue).** Current:
  "[U: the entry's form; default one line per gate id with its planted defects and test names.]". BD-503.06 says "per
  gate or invariant id". Fix: "§48.2 fixes the entry: one per gate arm or rule with its id, planted defect where it has
  one, and test names; only formatting syntax is [U]."
- **L24. BD-457.06 and BD-163.04 item 6 (PRP-046).**
  - In BD-457.06, cod_i2's paragraph "Add the G-DATA-71 conformance entries to `fchem-vv/CONTRACT.md` (§48.2) …" sits
    under `## Files`, where it repeats step 4. Fix: move it into step 4.
  - BD-457.06 item 6 reads "… verified by xtask check-contracts", and BD-163.04 item 6 reads "entry for G-GYM-05
    verified by xtask check-contracts". Fix, appended to each: "- [ ] Supersedes "verified by xtask check-contracts"
    for the entry content: this bead's read-back test checks the arms and test names; `check-contracts` checks the
    headings (§48.2)."
- **L25. BD-139.05 (PRP-031).** The writer, the planted missing-kill test and the new acceptance item are present, and
  the 36-month H, deadline, late-roster and default-governs clauses survive. Four parts were not brought along. Fix:
  - Delivers: add "- The Done-when clause 'when OPEN-OWN-08 caps the plan at 24 months, the record writes the cap's
    branch manifest listing each applicable M5/M6 kill (§54.10, §56.7 item 5; beads PRP)'".
  - Files: add "the branch-manifest record [U: path; default beside the OPEN-OWN-08 record]".
  - Plan references: add §54.10, §56.7 item 5, FW-10.10 and BD-175.07.
  - The unit test: add "the reference set is §51.1's M5/M6-dated kills, at least §54.10's named KILL-DUR-02,
    KILL-RUNG-492, KILL-DUR-493, KILL-GYM-494, KILL-RUNG-495 and KILL-RUNG-40's transfer arm".
- **L26. PRP-022 and PRP-037 (register §3.5).** The fail-closed trigger is still open. Both fixes hold live:
  - BD-141.01's title and its superseding item give 254 canonical codes (80 + 174), 6 named and 32 numeric aliases,
    and refusal no. 959;
  - BD-100.07 refuses `FCHEM-CLM-GATE-AS-EVIDENCE` with no KILL-WEDGE-14 event.

  But the register's trigger was cc_p11's PASS line, and `ROUND_8_cc_p11.md` still has none. Codex closed the check
  "under the lead ruling", and no ruling is filed. Fix: re-run these two checks when cc_p11 writes its PASS line, and
  apply the fix then only if either has regressed.

## Entries Codex declined (its "Findings" section)

| Codex's bullet | Supported by the plan? |
|---|---|
| PRP-015: the FW-38 family does not close at M3 | **Yes.** §38.10 G-GYM-60 says "virtual runs after the fs-porous vapour path is admitted (M4)", §50.2 says "M3; virtual M4", and row 39 closes on G-GYM-60. FW-38.12 keeps its FW-38.10 edge. |
| PRP-001: INV-DUR-50 and BD-354's row keep five reservoirs | **No.** See M1. §12.3 L2700 and §16.6 G-RUNG-52 carry the same residue. |
| PRP-011: FW-07's §18.4 citation stays | **Yes.** FW-07 and FW-07.07/.08 cite §18.4 for SRM-PF's square-gradient consumer (GF-72). No live br text cites G-RUNG-08 to §18.4. |
| PRP-025 stays rejected | **Yes.** §48.2 binds every gate's `CONTRACT.md` entries; PRP-046 now gives their content. |
| PRP-045 is plan-only | **Yes.** The register's own text says "Granular `br` changes: none required". |
| PRP-048: mixed-arm gates are left to BD-505 | **Yes.** The register says so, and the plan adds no tie-breaker. |
| PRP-007's importer follow-up and the §3.5 residue stay with their owners | **Yes.** Both are outside Phase B by the register. The importer still writes "row at line N", so a re-import would revert PRP-007, and the tooling owner should take that up. |

## Resolved and pending rows

**Proposal rows.** All Resolved proposal rows hold in live text: PRP-002, 003, 004, 005, 009, 017, 020, 021, 022, 036
and 037. PRP-022 and PRP-037 are pending a re-check (L26).

**Question rows.** All 16 Resolved question rows hold, except cc_p4 Q#4, which L8 reopens. The 16 are:

- cc_p1 Q#4, Q#7, Q#13 and Q#17;
- cc_p8 Q#3 and Q#28;
- cc_p4 Q#1, Q#4, Q#7, Q#9 and Q#10;
- cc_p7 Q#4, Q#9, Q#11 and Q#17;
- the cc_p9 note.

**Spot checks.** BD-159's banner reads 11 children. BD-157.06 item 1 reads "Planted cases (1)–(4)". FW-34.07 keeps
`Pending` then `OperationallyBlocked` for an unset comparator. FW-30.09's title reads "its scoped disposition".

**§3.5 residue.** It is still open and left to a polisher, as the register says:

- BD-159's "Ten children";
- FW-14.01 item 4;
- FW-38.11 item 1, which M2 now covers;
- the `fchem-admit` crate naming in FW-10.02 and FW-41.02/.03.

The 0-byte root files `BD-111.05` and `BD-119.02` are untouched.

## Changed later (the nine script flags, and other later edits)

| Bead | Logged at | Live state |
|---|---|---|
| FW-10.10 | L1826 | Superseded by cod_i2's own consistency edit (L3887). The result is coherent apart from H1, M4, M5 and L18. |
| BD-004.03 | L2848 | R7 cod_p9 merged the duplicated BD-181 sentence. BD-181 still writes the tracked-file hash (§32.5, §41.5). Holds. |
| BD-130.04 | L3341 | R7 cod_p9 aligned the refusal, Done when and evidence. `FCHEM-PROT-SCALE-SEPARATION` holds. |
| BD-152.07 | L1532 | R7 cod_p9 extended the typed refusal. Consistent with PRP-047. |
| BD-457.06 | L4118 | R7 cod_p9 changed step 1. Consistent. |
| FW-30.11, BD-161.07, BD-165.07, BD-176.08, BD-139, BD-139.05 | various | False flags: each removed line is the leading part of its own extended line. |

## Per-entry status

| Entry | Disposition | Status |
|---|---|---|
| PRP-001 | Accept | Plan and br landed (ten kinds; BD-354.01–.03/.08, BD-403.02). Residue: M1 |
| PRP-002 | Resolved | Holds |
| PRP-003 | Resolved | Holds |
| PRP-004 | Resolved | Holds |
| PRP-005 | Resolved | Holds |
| PRP-006 | Accept | Holds (PD-634; FW-19.08) |
| PRP-007 | Accept w/ corr. | Holds: 49 of 49 epics give the right row ordinal and Phase |
| PRP-008 | Accept | Holds (PD-635, PD-636; FW-33.06) |
| PRP-009 | Resolved | Holds |
| PRP-010 | Accept w/ corr. | Holds; L6 |
| PRP-011 | Accept | Holds (§50.2, App. K); the FW-07 decline is supported |
| PRP-012 | Accept w/ corr. | Holds (L4329, L4504, L12790; FW-19.01/.11); L5 |
| PRP-013 | Accept | Holds |
| PRP-014 | Accept w/ corr. | Holds (FW-33.08, BD-175.07); L11 |
| PRP-015 | Accept (a) | Plan holds (row 35). br: H1, M2, M3, M4, M7, L17, L18. The FW-38 decline is supported |
| PRP-016 | Accept | Holds (PD-633's fourth form; FW-44.08) |
| PRP-017 | Resolved | Holds |
| PRP-018 | Accept | Holds (FW-48.04/.07) |
| PRP-019 | Accept | Plan holds (both clauses); M6, L12 |
| PRP-020 | Resolved | Holds |
| PRP-021 | Resolved | Holds (0 titles) |
| PRP-022 | Resolved | Holds live; trigger open (L26) |
| PRP-023 | Accept | Plan, 694 edges, BD-167 verbatim, edge live; M9, L4 |
| PRP-024 | Accept | Holds (BD-169.01, BD-400.12) |
| PRP-025 | Reject | Supported |
| PRP-026 | Accept w/ corr. | Holds (BD-307.07/.08) |
| PRP-027 | Accept w/ corr. | Plan holds (§32.5, §41.5); BD-004.03 changed later by R7 cod_p9 and holds; M8, L5 |
| PRP-028 | Accept w/ corr. | Holds (BD-180.09); L5 |
| PRP-029 | Accept w/ corr. | Holds (BD-500.02) |
| PRP-030 | Accept | Holds (BD-175 reads 13; BD-175.07 retitled) |
| PRP-031 | Accept w/ corr. | Plan holds (§56.7 item 5 reconciled with PRP-052); BD-139 verbatim; BD-139.05 writer present; L25 |
| PRP-032 | Accept | Holds (FW-10.10, FW-37.10); L19 |
| PRP-033 | Accept w/ corr. | Holds (all four restatements; FW-30.09–.11); L9 |
| PRP-034 | Accept | Holds (FW-28.08); L13 |
| PRP-035 | Merge → 015 | As PRP-015 |
| PRP-036 | Resolved | Holds |
| PRP-037 | Resolved | Holds live; trigger open (L26) |
| PRP-038 | Accept | Holds (rows 42 and 45; FW-10, FW-10.02, FW-10.07) |
| PRP-039 | Accept w/ corr. | Holds (BD-400.11, BD-403.10, BD-404.10) |
| PRP-040 | Accept | Holds (§56.0 rule and example; six children) |
| PRP-041 | Accept | Holds (PD-637; BD-353 verbatim; .06/.09); L2 |
| PRP-042 | Accept | Holds (PD-638; BD-354.06) |
| PRP-043 | Accept | Holds (§29.6 GYM row; BD-403.03) |
| PRP-044 | Accept | Plan holds; six children cite the rule; the actions match §51.1; L20, L21 |
| PRP-045 | Accept | Holds (plan only) |
| PRP-046 | Accept | Plan holds; M10, L23, L24; L5 |
| PRP-047 | Accept | Holds (four plan edits; BD-352.01; BD-152.07 extended later by R7 cod_p9); L7 |
| PRP-048 | Accept | Plan holds; M11, L22, L23 |
| PRP-049 | Accept | Holds (113 columns; BD-550.01) |
| PRP-050 | Accept | Holds (FW-01.09 title) |
| PRP-051 | Accept | Holds (three plan edits; FW-37.01); L3, L10 |
| PRP-052 | Accept | Plan holds; FW-10.10 quotes the amended row; M5, L14 |
| PRP-053 | Accept | Holds (§54.2; BD-075.05 has both arms) |
| cc_p1 Q#3 (§3.4) | Overturned | Holds; BD-130.04 changed later by R7 cod_p9 |
| cc_p3 Q#2 (§3.4) | Overturned | Holds (≥ 170 of 200; ≤ 38 of 500) |
| cc_p5 Q#3 (§3.4) | Overturned | Holds (as PRP-053) |
| cc_p7 Q#15 (§3.4) | Overturned | Holds; L15 |
| cc_p8 Q#17 (§3.4) | Overturned | **H2** |
| cc_p8 Q#20 (§3.4) | Overturned | Holds (BD-152.07) |
| cc_p9 Q#6 (§3.4) | Overturned | Holds; L16 |
| 16 Resolved question rows | Resolved | Hold; cc_p4 Q#4 is reopened by L8 |

## Outside this cycle (not graded, for the lead)

- App. K's FCHEM heading reads "(282)" but has 292 rows (254 + 6 + 32). This predates `3512c3b`.
- §56.1's chain sentence, "After the R3X review the chains are 7, 27, 41 and 50", is stale. The checker reports 7, 27,
  42 and 52 both before and after this integration.
- §26.6's KILL-GYM-152 row lacks "physical" (see H1).

PASS PRP VERIFY cc_v7 DONE
