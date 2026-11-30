# Polishing-round proposals register, cycle 1 (Phase A): PRP

- **Consolidator:** `cc_r3` (Claude), with two read-only forks of the same session for the question rows (lane 3 and
  pilots; lanes 1–2 and the forward epics). Every row was checked against the live plan and live `br` text.
- **Brief:** `planning/beads/POLISH_PROPOSALS_BRIEF.md`, under `D1_PROPOSALS_BRIEF.md`, `R1_PROPOSALS_BRIEF.md` (Phase A
  rules, categories, order of fix preference) and `R2_PROPOSALS_BRIEF.md` (earlier decisions bind; the lesson for
  integrators).
- **Baseline:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` at HEAD `c5ac214` (17,312 lines; the working tree's plan
  has no diff against HEAD); 258 plan beads and 693 edges (§56.1 L13656); `br` read from `.beads/issues.jsonl` as it
  stood during this pass. `br` was being edited concurrently by R8 `cc_p11`, which has no log yet; rows that depend on
  its edits say so and carry a fail-closed re-check. During the pass HEAD moved to `fd4cf4f` (cod_p5's and cod_p6's
  forward-epic polish, the R8 partition); none of those commits touched the plan, so every plan line number here
  holds. Their `br` edits to FW children belong to cycle 2, and Phase B re-reads any FW child before changing it.
- **Sources (cycle 1):** the Proposals and Questions sections of `ROUND_3_cc_p1.md`, `ROUND_3_cc_p2.md`,
  `ROUND_3_cc_p3.md`, `ROUND_3_cc_p4.md`, `ROUND_4_cc_p5.md`, `ROUND_4_cc_p6.md`, `ROUND_4_cc_p7.md`,
  `ROUND_4_cod_p1.md`, `ROUND_5_agy_p1.md`, `ROUND_5_agy_p2.md`, `ROUND_5_cc_p8.md`, `ROUND_5_cc_p9.md`,
  `ROUND_6_cod_p3.md` and `ROUND_7_cod_p4.md` (which has neither section; its two open follow-up items, L131–133, are
  taken as proposals). Family lines were not re-read. Unfinished logs (`ROUND_6_agy_p3.md`, `ROUND_6_cc_p10.md`,
  `ROUND_6_cod_p5.md`, R8 `cc_p11`) go to cycle 2.
- **Family marking:** `cc_*` claude-only, `cod_*` codex-only, `agy_*` gemini-only; a merged entry raised by more than
  one family is multi-family.
- **Resolved checks:** each entry was checked against `D1_PROPOSALS.md` (its rulings bind without new plan evidence),
  the D1 fix and re-check logs (`D1_PROPOSALS_FIX_cc_f5.md`, `_FIX_cod_f2.md`, `_FIX_cod_f3.md`, `_FIX2_cc_v5.md`,
  `_FIX3_cc_v6.md`, `D1_PROPOSALS_RECHECK_*`), the R2 fix logs, later rounds' logs for the same families, `git log -S`
  on the plan, and the live `br` text.
- **New IDs (beads PRP):** PD-634…PD-659 and 960–999 in every family (959 is taken: refusal no. 959,
  `FCHEM-CLM-GATE-AS-EVIDENCE`). Each number below was confirmed unused by grep before it was assigned.
- **Phase A discipline:** read-only on the plan and `.beads/`; no file deleted; the only file written is this
  register. Container Done-when edits land in Phase B only with the matching §56 row, under R2's lesson for integrators.

---

## 1. Proposal register (PRP-001…PRP-053)

Categories are R1_PROPOSALS_BRIEF.md's: 1 `e2e:` stage or input outside the ancestry; 2 other missing dependency;
3 refusal with no §29.6 code; 4 gate arm with no planted defect; 5 code bead with no `e2e:` stage; 6 owner or register
mismatch; 7 wording. "Resolved" means a later commit already made the fix; the integrator re-checks it at Phase B and
applies nothing more. Line numbers are the live plan's at HEAD `c5ac214` (17,312 lines; the working tree's plan equals
HEAD).

### PRP-001 — The migrant reservoirs lack the counterface, and the ledger has no bulk-to-surface transfer
- **Sources:** ROUND_3_cc_p1.md Proposals L584 (BD-403); its Questions on counterface booking and bloom booking
  (BD-403, L653 and L655; register rows in §2).
- **Family:** claude-only.
- **Category:** 6 (two §39.2 sketches disagree with §39.2's own rule).
- **Verification:** §39.2 L8968–8971 requires closure "across bulk, surface and removed reservoirs … with the wipe
  extract or counterface transfer measured as a reservoir: a pure transfer (rub, wipe, bloom) leaves the species total
  unchanged", and `SurfaceTransitionCard.removed` (L9012) books "mass to the wipe, counterface or medium". Yet every
  reservoir list omits the counterface: §16.4 L3275 `// bulk, surface layer, wipe, external medium, vapour`, §39.2
  L9016–9017 `(bulk, surface, wipe, medium,` / `vapour)` and the glossary L14511 `(bulk, surface layer, wipe, medium,
  vapour)`. `MigrantTransition` (L9021–9034) has eight kinds and no bulk-to-surface move, though L8972–8973 make
  "additive migration to the surface and removal from it … separate transitions". The plan's own rule needs the
  reservoir and the transition, so the bead default (a counterface removal refuses `FCHEM-DUR-SURFACE-MASS-UNCLOSED`)
  refuses honest data the plan says is booked. Not settled by D1 (no D1P names it).
- **Disposition:** **Accept.**
- **Exact edit (plan):** four replacements, each matching once.
  - §16.4 L3275: `    pub reservoirs: Vec<Reservoir>,          // bulk, surface layer, wipe, external medium, vapour` →
    `    pub reservoirs: Vec<Reservoir>,          // bulk, surface layer, wipe, counterface, external medium, vapour`
  - §39.2 L9016–9017:
    ```text
        inventory: MobileSpeciesInventory,   // per species, the amount in each reservoir (bulk, surface, wipe, medium,
                                             //   vapour): moles where a booked reaction or binding touches it (§16.4)
    ```
    →
    ```text
        inventory: MobileSpeciesInventory,   // per species, the amount in each reservoir (bulk, surface, wipe,
                                             //   counterface, medium, vapour): moles where a booked reaction or
                                             //   binding touches it (§16.4; beads PRP)
    ```
  - §39.2 L9026, after `    WipeTransfer { species: SpeciesId },               // to a wipe reservoir, mass counted there`
    insert two lines:
    ```text
        CounterfaceTransfer { species: SpeciesId },        // to the counterface reservoir, mass counted there (beads PRP)
        SurfaceMigration { species: SpeciesId },           // bulk to surface layer (bloom at rest); total unchanged
    ```
  - Glossary L14511: `each with its amount per reservoir (bulk, surface layer, wipe, medium, vapour)` →
    `each with its amount per reservoir (bulk, surface layer, wipe, counterface, medium, vapour)`
- **New IDs:** none. **Clause survival:** additive; INV-DUR-61's unbooked-removal refusal stays for a removal no
  reservoir books.
- **Granular `br` changes:** BD-354.02 ("All eight `MigrantTransition` kinds") → ten kinds, with tests for the two new
  ones; BD-354.03 classes both as `Transfer` kinds; BD-354.08 logs the counterface amount. BD-403.02 drops design
  step 5's [U] default and its failure row "A removal to the counterface …", books a counterface removal as
  `CounterfaceTransfer` and a rest-only bloom as `SurfaceMigration`; acceptance items 2 and 4 get a superseding item.
  Notes line `beads PRP: PRP-001` on each.

### PRP-002 — An owner bead for §36.5 sorption fitting
- **Sources:** ROUND_3_cc_p3.md Proposals L171 (BD-144, kept from D1_LEAD_RULINGS L64).
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** D1P-005 (D1_PROPOSALS.md L118) named the M2 refusal owners (BD-152 for
  `FCHEM-PROT-NOT-EQUILIBRATED`, BD-144 for `FCHEM-PROT-FH-NO-BRIDGE`) and the M3 workflow owner; the live §36.5
  L8091 reads "`PROT-PERM-01` sorption-and-diffusion workflow lands at M3 in §56.6 row 3".
- **Disposition:** **Resolved** by D1P-005 (integrated in `0cda2d5`). No edit.

### PRP-003 — One owner bead and crate for `ForecastRegistrationRef`, `MechanismBankRef` and the seal trait
- **Sources:** ROUND_3_cc_p3.md Proposals L172 (BD-147, kept from ROUND_D1b_cc_e2 L333).
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** D1P-030 added the shared-L1 rule to §56.0 rule 3 (live L13628): these types "are registered by
  the first consuming bead in topological order under `crate:fchem-claim` and reused by later beads". BD-147 (L14139)
  sits above BD-504 (L14140), so BD-147 registers and BD-504 reuses; BD-147.01's title carries the types and the seal
  trait.
- **Disposition:** **Resolved** by D1P-030 (`0cda2d5`). No edit.

### PRP-004 — BD-148.03 → BD-303 edge, or confirm the fixture-id default
- **Sources:** ROUND_3_cc_p3.md Proposals L174 (BD-148).
- **Family:** claude-only.
- **Category:** 2.
- **Verification:** D1P-030 rejected the edge (BD-148 at L14075 then, now L14143, sits above BD-303, so the edge is
  topologically impossible) and moved registration of the cellular input `SlotSpec`s to the first consumer (§56.0
  rule 3, L13628, "cellular input `SlotSpec`s in BD-148/BD-303"). BD-148.03's live acceptance carries no
  "cited when BD-303 closes" wait.
- **Disposition:** **Resolved** by D1P-030 (`0cda2d5`): no edge; the fixture-id default is the plan's rule.

### PRP-005 — G-RUNG-50's coupled-transport dissipation arm has no planted defect
- **Sources:** ROUND_3_cc_p4.md Proposals L449 (P-L2-1) and Question 7 (L501).
- **Family:** claude-only.
- **Category:** 4.
- **Verification:** D1P-051 minted PD-622. Live §50.2 L12321: "dissipation ≥ 0 once transport is coupled (PD-622
  negative-dissipation / leaked-mass transport mutant fails; beads D1)"; App. K L16982 has the PD-622 row; FW-16.06
  carries PD-622 in both forms (acceptance item 4).
- **Disposition:** **Resolved** by D1P-051 (`0cda2d5`). No edit. (P-L2-1's optional second half, naming PD-622 in
  §56.6 row 16's Closes-on beside "(PD-417 fails)", was not taken by D1P-051 and is not needed: §50.2 owns the gate's
  planted defects.)

### PRP-006 — G-RUNG-491's M3 `UniformTSpatialSpecies` arm has no planted defect
- **Sources:** ROUND_3_cc_p4.md Proposals L455 (P-L3-1) and Question 8 (L503); ROUND_5_cc_p9.md L620 (still open).
- **Family:** claude-only.
- **Category:** 4.
- **Verification:** §50.2 L12360's M3 clause, "at M3 substrate-side solvent, a dry skin and a concentration-dependent
  cure profile reach the achieved state", names no planted defect, which §56.0 rule 4 and CGR-06 require for every
  live arm. The proposed plant fails on the plan's own numbers: at Bi_m = 10 the substrate holds 0.783 and the surface
  0.114 (§20A.2 L4224), and the cure profile is 0.933 surface, 0.156 substrate (L4225; GF-76 at L16761); a uniform
  profile at the mean reproduces neither. FW-19.08 item 4 carries it as an unnumbered [U] fixture.
- **Disposition:** **Accept.**
- **Exact edit (plan):** §50.2 L12360: `cure profile reach the achieved state |` → `cure profile reach the achieved
  state, and PD-634 (a provider reporting a uniform profile at the profiled mean) fails the Bi_m = 10 substrate and
  surface values and the cure profile (beads PRP) |` (the old text matches once). App. K, after the PD-633 row
  (L16993): `| PD-634 | uniform-at-the-mean profile provider for G-RUNG-491's M3 arm | §50.2 (G-RUNG-491; FW-19;
  beads PRP) |`.
- **New IDs:** PD-634 (grep: unused). App. K heading `### PD — Planted defects (219)` (L16771) and the Total line
  (L15597) are recounted after PRP-006, PRP-008 and any other minted PD (python3).
- **Granular `br` changes:** FW-19.08: the [U] plant becomes PD-634; superseding acceptance item naming PD-634;
  `beads PRP: PRP-006`.

### PRP-007 — Stale "row at line N" pointers in the forward epics
- **Sources:** ROUND_3_cc_p4.md Proposals L460 (P-L3-2); ROUND_5_cc_p9.md L620 (still open).
- **Family:** claude-only.
- **Category:** 7 (`br`-only).
- **Verification:** all 49 FW epic descriptions open "Forward epic: §56.6 of `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`,
  row at line N" (FW-01 says 14154; §56.6's first row is now at L14226). `import_beads.py` writes the number at import
  (`do_forward`, L700). Plan-bead containers no longer carry a "table row at line" pointer (0 hits). A line number
  cannot stay right in a 17,000-line plan that many agents edit; and FW ids do not equal row ordinals after row 36
  (D1P-037: FW-47 is row 37; FW-37…46 are rows 38…47).
- **Disposition:** **Accept with correction:** cite the row by its ordinal and Phase, not by line, and leave the
  importer to the tooling owner (Phase B edits only the plan, `br` and its own log).
- **Exact edit (plan):** none.
- **Granular `br` changes:** in each of the 49 FW epics, replace "row at line N" with "row R (Phase P)", R being the
  row's ordinal in §56.6 (counted with python3 over the table, not assumed from the FW id) and P its Phase cell.
  `beads PRP: PRP-007`. Follow-up for the tooling owner, outside this cycle: `import_beads.py forward` should write the
  same form.

### PRP-008 — G-GYM-494's margin and false-discovery arms have no planted defect
- **Sources:** ROUND_3_cc_p4.md Proposals L465 (P-L5-1); ROUND_4_cc_p7.md Proposals L509 (P-R4-6, narrowed);
  ROUND_5_cc_p9.md L620 (still open).
- **Family:** claude-only.
- **Category:** 4.
- **Verification:** §50.2 L12363 G-GYM-494 has three scored arms beyond the compiler and selector checks: "beats the
  catch-all by the sealed margin in at least the sealed fraction of those worlds" and "in worlds whose truth is in the
  bank, accepted amendments stay within the sealed false-discovery bound". PD-630 (App. K L16990) plants only "A05
  marginal-fit selector or non-conserving/dimensionally inconsistent amendment"; the margin and false-discovery arms
  have none. FW-33.06 carries [U] fixtures for both.
- **Disposition:** **Accept.**
- **Exact edit (plan):** §50.2 L12363: `in worlds whose truth is in the bank, accepted amendments stay within the
  sealed false-discovery bound;` → `in worlds whose truth is in the bank, accepted amendments stay within the sealed
  false-discovery bound (PD-635, an always-accept workbench, exceeds it and fails; PD-636, an amendment that restates
  the catch-all, does not clear the margin; beads PRP);` (matches once). App. K after PD-634: `| PD-635 | always-accept
  A05 workbench breaching the false-discovery bound | §50.2 (G-GYM-494; FW-33; beads PRP) |` and `| PD-636 |
  catch-all restatement credited as beating the catch-all | §50.2 (G-GYM-494; FW-33; beads PRP) |`.
- **New IDs:** PD-635, PD-636 (grep: unused); recount as in PRP-006.
- **Granular `br` changes:** FW-33.06: the two [U] fixtures become PD-635 and PD-636 (the accept-nothing control stays
  an honest control, unnumbered); superseding acceptance item; `beads PRP: PRP-008`.

### PRP-009 — §30.8's `equivmap` attestation against §47.3
- **Sources:** ROUND_4_cc_p5.md Proposals 1 (L407); ROUND_5_agy_p1.md Proposals 1 (L345).
- **Family:** multi-family (claude cc_p5; gemini agy_p1).
- **Category:** 7.
- **Verification:** the premise was right when raised: R2's cod_f1 H1 had dropped "a recorded attribution, never an
  authenticated signature" from §47.3. cc_v4's R2 Phase C fix M1 (`ff636e4`, R2_PROPOSALS_FIX2_cc_v4.md L25–37)
  restored it, scoped to suite-produced records: live §47.3 L11204–11208 "when FrankenChemistry produces a signed
  record … such a record is a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling
  names an external custodian". §30.8 L6802–6803 now says the same of the `equivmap` record (a record the suite
  produces), so the two agree. BD-552.02 cites §47.3 and keeps author, reviewer and rationale.
- **Disposition:** **Resolved** by `ff636e4`. No edit.

### PRP-010 — §13.2's charge rule needs a worked example (`SO42-` is not sulfate)
- **Sources:** ROUND_4_cc_p5.md Proposals 2 (L413) and Question 1 (L420); ROUND_5_agy_p1.md Proposals 2 (L351) and
  Question 3.
- **Family:** multi-family (claude, gemini).
- **Category:** 7.
- **Verification:** §13.2 L2829–2834: `group := atom count? …`, `count := positive integer`, `charge := ("+" | "-")
  digits?`. So `SO42-` parses as S, O×42, charge −1, `[Cu(NH3)4]2+` as the bracket group ×2 with charge +1, and
  sulfate(2−) is `SO4-2`. The rule is right; BD-034.01's archived item 1 read the examples chemically, and item 5
  supersedes it. A comment prevents the misreading without changing a rule.
- **Disposition:** **Accept with correction** (comment shortened to keep the line within 118 characters).
- **Exact edit (plan):** L2834 `charge   := ("+" | "-") digits?` → `charge   := ("+" | "-") digits?                  //
  sign first: sulfate(2-) is SO4-2; SO42- is O42 with charge -1` (one line; the comment column aligns with the `count`
  line's, column 50).
- **Granular `br` changes:** none (BD-034.01 item 5 already pins the grammar-literal parses); `beads PRP: PRP-010` on
  BD-034.01.

### PRP-011 — G-RUNG-08 cites §18.4 (SRM-PF) instead of §18.1 (SRM-QM)
- **Sources:** ROUND_4_cc_p7.md Proposals L487 (P-R4-1); ROUND_5_cc_p9.md L620 (still open).
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** the gate is defined in §18.1 (L3861 "**Gate (G-RUNG-08; D-014).**", under `### 18.1 SRM-QM`,
  L3815); §18.4 (L3902) is SRM-PF. §50.2 L12299 and App. K L16007 say §18.4.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L12299 `| G-RUNG-08† | SRM-QM within-family test (§18.4) |` → `| G-RUNG-08† | SRM-QM
  within-family test (§18.1) |`; L16007 `| G-RUNG-08 | SRM-QM within-family test (§18.4) | §18.4 (also §50.2) |` →
  `| G-RUNG-08 | SRM-QM within-family test (§18.1) | §18.1 (also §50.2) |`.
- **Granular `br` changes:** grep FW-07 and BD-175 children for "G-RUNG-08" beside "§18.4" and correct any carried
  citation; `beads PRP: PRP-011`.

### PRP-012 — "Worker request kind" residue for SRP's 1-D path after D1P-054
- **Sources:** ROUND_4_cc_p7.md Proposals L491 (P-R4-2); ROUND_5_cc_p9.md Proposals L597 (P-R5-3, the remainder).
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** D1P-054 made the 1-D path a `Describe`-declared capability operation, "never a new frame kind"
  (§20A.5 L4328; §56.6 L14244; §53.1 L12790's question). §43.6 L10437–10440: scientific operations extend through
  capability manifests "never a new frame kind (INV-SUB-06 keeps its ceiling on control verbs)". Still in the old
  terms: §20A.5 L4329 "whether that kind is added is OPEN-RUNG-40"; §20A.7 L4504 "| **OPEN-RUNG-40** | One new worker
  request kind for the 1-D path."; §53.1 L12790's resolution "the ratchet count (≤ 12)", which a capability operation
  does not change. §54.5 L13089 was fixed by cod_f3 (`83f6da9`).
- **Disposition:** **Accept with correction** (§54.5 already done; the §53.1 resolution names the manifest entry).
- **Exact edit (plan):** three replacements, each matching once.
  - L4329 `so the opcode set stays closed; whether that kind is added is` → `so the opcode set stays closed; whether that
    capability operation is added is`
  - L4504 `| **OPEN-RUNG-40** | One new worker request kind for the 1-D path. Default:` → `| **OPEN-RUNG-40** | One new
    `Describe`-declared worker capability operation for the 1-D path (§43.6; never a new frame kind). Default:`
  - L12790 `the journey step and the ratchet count (≤ 12)` → `the journey step and the `Describe` manifest entry
    (operation id, schema version, units, domain; §43.6), with the control-verb count unchanged (INV-SUB-06)`
- **Granular `br` changes:** FW-19 children that quote the §20A.7 row or the §53.1 resolution (grep "request kind"
  under FW-19 and BD-302) get the new wording; `beads PRP: PRP-012`.

### PRP-013 — §39.3's parenthetical splits "bulk rate"
- **Sources:** ROUND_4_cc_p7.md Proposals L496 (P-R4-3); ROUND_5_cc_p9.md L620.
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** L9095–9096 read "never a bulk (a bulk-rate claim outside the regime boundary refuses
  `FCHEM-DUR-MECHANISM-CHANGE`; beads D1)" then "rate. An `AccelerationMapping`"; L9095 is also over-width.
- **Disposition:** **Accept.**
- **Exact edit (plan):** `never a bulk (a bulk-rate claim outside the regime boundary refuses
  `FCHEM-DUR-MECHANISM-CHANGE`; beads D1)` + newline + `rate. An` → `never a bulk` + newline + `rate (a bulk-rate claim
  outside the regime boundary refuses `FCHEM-DUR-MECHANISM-CHANGE`; beads D1). An` (the rest of L9096 reflowed to the
  118-column wrap).
- **Granular `br` changes:** none.

### PRP-014 — §54.9 dates the A05 workbench kill "tranche end"
- **Sources:** ROUND_4_cc_p7.md Proposals L499 (P-R4-4).
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** §54.9 L13170 `KILL-GYM-494 (tranche end)`; every other row gives a month (L13158–13169); §51.1
  L12543 dates KILL-GYM-494 "Month 30 (M5 exit)"; §28A.1 L6250 "Kill: KILL-GYM-494 at the M5 exit". A tranche that
  ends without its record already falls under KILL-PORT-40 (§51.1 L12524).
- **Disposition:** **Accept with correction:** the date only; the KILL-PORT-40 sentence is dropped, since §51.1
  L12524 already states it.
- **Exact edit (plan):** L13170 `| G-GYM-494 | KILL-GYM-494 (tranche end) |` → `| G-GYM-494 | KILL-GYM-494 (month 30)
  |`.
- **Granular `br` changes:** BD-175.07 (the module table) and FW-33's kill child, where either quotes "tranche end".

### PRP-015 — §54.9's recorder rule against M3 rows that decide a month-24 kill
- **Sources:** ROUND_4_cc_p7.md Proposals L502 (P-R4-5); merged: ROUND_5_cc_p9.md Proposals L611 (P-R5-6, the SR3
  slip it causes), Questions 1–2 of cc_p9 and Question 16 of cc_p7 where they rest on it.
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** §54.9 L13154 (beads D1): "where an M2 or M3 bead builds the module, the M4 exit assembler in §56.6
  row 10 records its month-24 graduation/shelving entry in BD-175's table, keeping the M3 bead free to close at M3".
  But row 35 (L14260) closes on "G-DUR-61 arm (c); KILL-DUR-61 at the M4 exit", though arm (c) is M3 (§50.2 G-DUR-61:
  "arm (c) M3"); and FW-35.06, FW-36.09 and FW-38.11 decide KILL-DUR-61, KILL-RUNG-150 and KILL-GYM-150…152 "at the M4
  exit" (their titles), holding three M3 epics open to month 24. P-R5-6 traces the cost: FW-01.14 cites FW-36's
  members "when FW-36 closes" and FW-02.01 waits on FW-01.14, so row 2's M3 SR3 slots cannot open before M4. Option
  (a) follows the plan's stated rule; option (b) would rewrite §54.9 against its own design.
- **Disposition:** **Accept option (a).** PRP-035 (P-R5-6) merges here: with (a), FW-36 closes at M3, so its option
  (b) is not needed.
- **Exact edit (plan):** row 35 L14260 Closes-on `| G-DUR-61 arm (c); KILL-DUR-61 at the M4 exit |` → `| G-DUR-61 arm
  (c); KILL-DUR-61 is decided at the M4 exit by row 10's assembler (§54.9; beads PRP) |` (matches once). Rows 36 and
  39 name no kill, so they keep their cells.
- **Clause survival:** KILL-DUR-61's date (month 24), predicate and fallback are unchanged; only its recorder moves,
  as §54.9 already says. A row-35 arm (c) never completed leaves row 35 open, and FW-10.10 records KILL-DUR-61
  `UNMEASURED-KILLED` at the exit (fail-closed).
- **Granular `br` changes:** FW-35.06, FW-36.09 and FW-38.11 become M3 module-entry records that hand the kill
  decision, with its evidence digest, to FW-10.10 (titles reworded; no wait on the M4 exit); FW-10.10 step 2 decides
  KILL-DUR-61, KILL-RUNG-150 and KILL-GYM-150…152 from those records or, without them, records `UNMEASURED-KILLED`
  (no new edge: FW-10.10 cites, never waits). FW-01.14 then cites FW-36's members at FW-36's M3 close.
  `beads PRP: PRP-015`.

### PRP-016 — PD-633 omits the independent-branch case
- **Sources:** ROUND_4_cc_p7.md Proposals L513 (P-R4-7) and Question 20 (L580).
- **Family:** claude-only.
- **Category:** 4.
- **Verification:** §29.7 L6541–6542: "Changing one calibration withdraws or recomputes exactly the dependent claims,
  and an independent branch keeps its qualification." §50.2 L12318's PD-633 plants "replay tolerating missing
  dependency, stale calibration retained, or T-QUARANTINE bytes exported" and no over-reaching requalification, so the
  "exactly" half has no live plant. Extending PD-633 uses what exists.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L12318 `PD-633 (replay tolerating missing dependency, stale calibration retained, or
  T-QUARANTINE bytes exported) fails (beads D1)` → `PD-633 (replay tolerating missing dependency, stale calibration
  retained, a requalification that touches an independent branch, or T-QUARANTINE bytes exported) fails (beads D1;
  beads PRP)`; App. K L16993 `replay capsule missing dependency, retaining stale calibration or exporting quarantine
  bytes` → `replay capsule missing dependency, stale calibration, independent-branch requalification or quarantine
  export`.
- **Granular `br` changes:** FW-44.08: the unnumbered [U] case becomes PD-633's fourth form; superseding acceptance
  item; `beads PRP: PRP-016`.

### PRP-017 — FW-49 in the M4 exit record
- **Sources:** ROUND_4_cc_p7.md Proposals L517 (P-R4-8).
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** FW-10.10's live description (L37–40) cites "FW-49, cited when FW-49.06 assembles the M4 bundle
  rather than when FW-49 closes after the last exit". The body edit sufficed; no plan text needed.
- **Disposition:** **Resolved** by ROUND_5_cc_p9.md (`4396a11`; its L622 "P-R4-8 (FW-10.10's body cites FW-49.06)").

### PRP-018 — §46.8: when a `ResumableStudy` restart reference kind is declared
- **Sources:** ROUND_4_cc_p7.md Proposals L521 (P-R4-9) and Question 23 (L585).
- **Family:** claude-only.
- **Category:** 7 (a timing rule the plan leaves open).
- **Verification:** §46.8 L11123 offers "a single-run reference for small benchmarks, or a checkpoint-free
  multi-segment reference at matched tolerances where RULE 1.1 caps a single run" and says nothing of when the choice
  is made; a choice made after the attempts would let the result pick its reference.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L11123 `where RULE 1.1 caps a single run—within the declared criterion)` → `where RULE 1.1 caps a
  single run, the reference kind declared with the criterion before the first attempt—within the declared criterion)`.
- **Granular `br` changes:** FW-48.04 and FW-48.07 cite the clause instead of [U]; `beads PRP: PRP-018`.

### PRP-019 — G-RUNG-64's ratio direction
- **Sources:** ROUND_4_cc_p7.md Proposals L523 (P-R4-10) and Question 22 (L584).
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** §18.5 L3946: "brackets the measured wall time within its declared ratio (sealed per model family
  before evaluation; default conservative factor [0.5×, 3×] …)". Read as measured ÷ estimate, [0.5×, 3×] would accept
  a run three times over its estimate, which breaks the preflight's purpose; "conservative" fixes estimate ÷ measured.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L3946 `within its declared ratio (sealed per model family before evaluation;` → `within its
  declared ratio (estimate ÷ measured wall time; sealed per model family before evaluation;` (matches once).
  Merged: cc_p7 Question 18 (L576; §2.2 row): the SR3 sentence in the same row, "on ≥ 3 measured SR3 runs the
  estimate brackets the wall time (R3X review, S21)", states no ratio; the default (the same declared ratio binds) is
  confirmed, and the plan should say it: `the estimate brackets the wall time (R3X review, S21)` → `the estimate
  brackets the measured wall time within the same declared ratio (R3X review, S21; beads PRP)` (matches once).
- **Granular `br` changes:** FW-47.04 and FW-36.08 drop the [U] on the direction; `beads PRP: PRP-019`.

### PRP-020 — Stale FW-38 epic cells
- **Sources:** ROUND_4_cc_p7.md Proposals L526 (P-R4-11).
- **Family:** claude-only.
- **Category:** 7 (`br`-only).
- **Verification:** FW-38's live Opens on (description L15) reads "The `diffusion_cell` kernel row (§56.6 row 3, after
  BD-152; beads D1); BD-175's §54.9 module table for the module record", the amended cell.
- **Disposition:** **Resolved** by cc_f5 (D1_PROPOSALS_FIX_cc_f5.md, cod_v2b finding 40; `98e7921`), as cc_p9 L622
  records.

### PRP-021 — Thirteen child titles still say "ledger when BD-084 closes"
- **Sources:** ROUND_4_cod_p1.md Proposals L98; ROUND_5_agy_p2.md Proposals L112.
- **Family:** multi-family (codex cod_p1; gemini agy_p2).
- **Category:** 7 (`br`-only).
- **Verification:** no live title contains "when BD-084 closes"; all 13 (BD-121.07 … BD-560.09) end "BD-142 ledger
  ingestion", matching §50.0 L12172. Notes: "D1P fix cc_f5: cod_v2 L1 (title matches the operative text)".
- **Disposition:** **Resolved** by cc_f5 (`98e7921`).

### PRP-022 — BD-141.01's title gives a stale canonical-code count
- **Sources:** ROUND_4_cod_p1.md Proposals L99 (243 → 244); ROUND_5_agy_p2.md Proposals L113; ROUND_7_cod_p4.md
  L131 (253 against the live 254).
- **Family:** multi-family (codex, gemini).
- **Category:** 7 (`br`-only).
- **Verification:** §29.6 L6411 now reads "register 174: 254 canonical codes"; refusal no. 959
  (`FCHEM-CLM-GATE-AS-EVIDENCE`) came with cc_v5's FIX2. The live BD-141.01 title reads "254 canonical codes", and its
  notes carry "R8 cc_p11: §29.6 count 253 -> 254 … in title, steps, unit tests and Done when".
- **Disposition:** **Resolved** by R8 cc_p11, whose `br` edits are live but uncommitted, and which has written no log
  yet. Fail-closed: Phase B re-checks the title and the count tests once cc_p11's log ends with its PASS line, and
  applies the fix itself if they do not stand.

### PRP-023 — BD-167 needs BD-152's `mass_tracking` kernel
- **Sources:** ROUND_5_cc_p8.md Proposals L592 (lane C).
- **Family:** claude-only.
- **Category:** 1.
- **Verification:** §56.5 BD-167 (L14172) deps "BD-151, BD-165"; its Done-when needs "ingest = virtual extraction
  byte-for-byte on shared synthetic traces", and the J-B Shadow traces include mass tracking (§35.4 L7958
  "mass-tracking sheets are J-B's"; PROT-SORP/SOL/MIG run on `mass_tracking`, L4869, L4901–4903, an M2 kernel that
  BD-152 delivers, L14148). BD-167.02/.04/.06/.09 now hold those cases "cited when BD-152 closes", which is a wait on
  a non-ancestor (the D1P-010/D1P-012 anti-pattern). The edge is clean: BD-152 (L14148) is above BD-167 (L14172), its
  ancestry (BD-143, BD-087) cannot contain BD-167, and WP-35 already draws on WP-18 (L13573), so §55.1 does not change.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L14172 `| BD-167 | Shadow Lab round trip | WP-35 | BD-151, BD-165 |` → `| BD-167 | Shadow Lab
  round trip | WP-35 | BD-151, BD-152, BD-165 |`. Update the §56.1 edge count (L13656 "693 dependency edges" → 694) and any chain-length or SCC
  sentence `check_beads_dag.py` reports changed.
- **Granular `br` changes:** `br dep add` BD-167 → BD-152; the four children drop "cited when BD-152 closes" for a
  direct ancestor citation (superseding items); `import_beads.py verify` must show 694 edges.
  `beads PRP: PRP-023`.

### PRP-024 — §37.2 gives the J-A-02 directory to BD-170 (J-A-03)
- **Sources:** ROUND_5_cc_p8.md Proposals L597 (lane C; BD-400, BD-169).
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** L8273 `├── j-a-02/ … # J-A-02, PCM thermal recharge (BD-170, BD-400; beads D1)`; §56.5 L14175
  "BD-169 | J-A-02 recharge"; L14176 "BD-170 | J-A-03 foam body".
- **Disposition:** **Accept.**
- **Exact edit (plan):** L8273 `# J-A-02, PCM thermal recharge (BD-170, BD-400; beads D1)` → `# J-A-02, PCM thermal
  recharge (BD-169, BD-400; beads D1; beads PRP)`.
- **Granular `br` changes:** BD-169's and BD-400's children citing the tree comment; `beads PRP: PRP-024`.

### PRP-025 — BD-303's Done-when omits G-RUNG-41's `CONTRACT.md` entries
- **Sources:** ROUND_5_cc_p8.md Proposals L601 (lane F).
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** §48.2 L11544 already binds every gate: "**Gates live in the crate under test** (`tests/` plus the
  `CONTRACT.md` conformance list)". BD-303.02 and BD-303.03 carry the GF-42/PD-142 and CO₂/PD-140 entries in
  `crates/fchem-process/CONTRACT.md` (R5). Naming it in one row's Done-when would single BD-303 out among every
  gate-owning bead without adding a requirement; the general entry form is §2's question rows on CONTRACT.md entries.
- **Disposition:** **Reject** (§48.2 L11544 covers it).

### PRP-026 — §20A.6's "recorded unmeasured" names no disposition
- **Sources:** ROUND_5_cc_p8.md Proposals L606 (lane G, BD-307) and its Question on BD-307's `Underpowered`.
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** L4453–4454 "that analysis uses untouched disjoint clusters or is recorded unmeasured". §54.0 rule
  7 (L12972–12979) gives four unmeasured dispositions, `Underpowered` (evidence fails the adequacy check) and
  `Unavailable` (no eligible data) among them; G-RUNG-40 needs "≥ 5 independent route clusters" (§50.2). Which applies
  follows from rule 7, and the sentence should say so.
- **Disposition:** **Accept with correction** (worded against rule 7's definitions).
- **Exact edit (plan):** L4453–4454 `that analysis uses untouched disjoint clusters or is` + newline + `recorded
  unmeasured.` → `that analysis uses untouched disjoint clusters or is` + newline + `recorded unmeasured
  (`UNMEASURED-KILLED`: `Underpowered` when fewer eligible clusters remain than the sealed design needs,
  `Unavailable` when none remain; §54.0 rule 7; beads PRP).` (reflow L4454 to the wrap).
- **Granular `br` changes:** BD-307.07 and BD-307.08 drop the [U]; `beads PRP: PRP-026`.

### PRP-027 — The sibling-clone hash has no encoding or record
- **Sources:** ROUND_5_cc_p8.md Proposals L611 (lane H, BD-004) and its Question on BD-004's sibling hash.
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** BD-181's Done-when (L13823) says "planted: a sibling at the wrong revision fails the re-hash", so
  the plan re-hashes the siblings. But §32.5 L7294–7295 records only "The binary's BLAKE3 and the sibling revisions"
  in `upstream.lock`, §41.5 L9677–9678 checks siblings "against the revisions `upstream.lock` records", and §41.5's
  encoding (L9617–9624) defines only `deps_clone_blake3` for the `.deps/frankensim` clone. The hash BD-181 checks has
  no encoding and no place to live. BD-004.03 step 4 already hashes each sibling with the §41.5 command.
- **Disposition:** **Accept with correction:** also name the record (§32.5), so the re-hash has a stored value.
- **Exact edit (plan):** two replacements, each matching once.
  - §32.5 L7294–7295 `The binary's BLAKE3 and the sibling revisions go in` + newline + `` `upstream.lock`; `` → `The
    binary's BLAKE3 and each sibling's revision and tracked-file hash (§41.5 encoding; beads PRP) go in` + newline +
    `` `upstream.lock`; `` (reflow).
  - §41.5 L9623–9624 `` `deps_clone_blake3` holds one file pair per `git ls-files` path in that`` + newline + `order.` →
    the same + `order; each sibling clone's hash in `upstream.lock` (§32.5) uses the same records and domain record
    over that clone's `git ls-files` paths.` (reflow).
- **Granular `br` changes:** BD-004.03 step 4 drops the [U] and cites §41.5; BD-181's children record the hash beside
  the revision; `beads PRP: PRP-027`.

### PRP-028 — §56.6 does not say the minting maps the forward children
- **Sources:** ROUND_5_cc_p8.md Proposals L614 (lane I, BD-180).
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** §56.6 L14212–14214 says how M3+ beads are minted but not that the minting consumes the FW epics;
  the rule lives only in DECOMPOSE_BRIEF.md L219–220 ("that minting maps each FW child to its new bead"). The plan
  cites FW ids in 16 places, so a minting round reading only the plan could mint duplicates beside the FW children.
  L14214 is also over-width.
- **Disposition:** **Accept with correction** (provenance "beads PRP", not "beads R5"; reflowed).
- **Exact edit (plan):** L14214 `and is listed above its first dependent (§56.0). Nothing below may start before its
  opening condition.` → `and is listed above its first dependent (§56.0); the minting maps each forward child
  (FW-NN.NN) of the rows it mints to its new bead (beads PRP). Nothing below may start before its opening condition.`
  (reflow to the 118-column wrap).
- **Granular `br` changes:** BD-180.09 cites the clause; `beads PRP: PRP-028`.

### PRP-029 — §10.5's `PerClaim` field `use` is a Rust keyword
- **Sources:** ROUND_5_cc_p8.md Proposals L619 (lane K, BD-500).
- **Family:** claude-only.
- **Category:** 7 (the sketch does not compile).
- **Verification:** L2336 `PerClaim{ claim: ClaimDigest, alpha: TestAlpha, use: UseRiskContract } }`; `use` is a
  reserved word, so a field named `use` is a compile error (it would need `r#use`). No other plan line names the field.
- **Disposition:** **Accept with correction** (the comment moves to its own line to keep the width).
- **Exact edit (plan):** L2336 `    PerClaim{ claim: ClaimDigest, alpha: TestAlpha, use: UseRiskContract } } // one
  explicitly justified per-use risk` → two lines: `    PerClaim{ claim: ClaimDigest, alpha: TestAlpha, use_contract:
  UseRiskContract } }` and `// PerClaim: one explicitly justified per-use risk`.
- **Granular `br` changes:** BD-500.02 drops the [U] (its item 1 already uses `use_contract`); `beads PRP: PRP-029`.

### PRP-030 — BD-175's container says twelve module rows; BD-175.07's title
- **Sources:** ROUND_5_cc_p8.md Proposals L623 (lane N).
- **Family:** claude-only.
- **Category:** 7 (`br`-only).
- **Verification:** §54.9's ADR-063 table has 13 rows (L13158–13170, the A05 row from D1P-061). The live BD-175
  container still says "twelve ADR-063 research modules" (description L10), "twelve-row" (L18), "12-row" (L29),
  "twelve-module table" (L39, L55), with a Corrections paragraph (L87–90) telling the reader to read 13; BD-175.07's
  title says "twelve-module table". The plan's BD-175 row gives no count.
- **Disposition:** **Accept** (integration may edit container text and titles; polishing could not).
- **Exact edit (plan):** none.
- **Granular `br` changes:** BD-175 container: the five phrases read 13 / thirteen; the Corrections paragraph becomes a
  one-line record of the change. BD-175.07 title → "Carry §54.9's ADR-063 module table (13 rows) with M2-entry
  states". `beads PRP: PRP-030`.

### PRP-031 — No branch-manifest writer for the OPEN-OWN-08 24-month cap
- **Sources:** ROUND_5_cc_p9.md Proposals L590 (P-R5-1); merged: ROUND_5_cc_p8.md's BD-175 Question (which manifest
  carries the cap kill list) and cc_p9 Question 4.
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** §54.10 L13194: "every M5/M6 kill whose forward row does not open (… the branch manifest, §56.7,
  lists each applicable one) is recorded at the M4 exit". §56.7 item 5 (L14294–14299): a branch is "written by the bead
  that selects it before any bead whose edges or form it changes runs: BD-016 for a G-WK-00 failure, BD-082 for a
  measured G-WK-01 miss, BD-143 for the D-003 freeze", and no writer for the cap. The cap is selected by OPEN-OWN-08's
  month-6 ruling or default, which BD-139 records (§56.5 L14064: "OPEN-OWN-04, -05, -08, … each closed by ADR or
  recorded as governed by its default"; §53.2 L13285 names BD-139). BD-143 (cc_p8's default) records a different
  branch.
- **Disposition:** **Accept with correction:** the writer is BD-139, the selecting bead (§56.7 item 5's own rule),
  not BD-143 and not FW-10.10, which only checks the list at M4.
- **Exact edit (plan):** two replacements, each matching once.
  - §56.7 item 5 L14296: `BD-143 for the D-003 freeze (scoped by default, §56.5; R4 review;` → `BD-143 for the D-003
    freeze, BD-139 for the OPEN-OWN-08 24-month cap (the M5/M6 kills it leaves unopened, §54.10; beads PRP) (scoped by
    default, §56.5; R4 review;` — the integrator places the parenthesis so that "scoped by default" still binds
    BD-143 alone (reflow).
  - §56.5 BD-139 Done-when L14064: before ` |` at its end, add `; when OPEN-OWN-08 caps the plan at 24 months, the
    record writes the cap's branch manifest listing each applicable M5/M6 kill (§54.10, §56.7 item 5; beads PRP)`.
- **Clause survival:** BD-139's existing clauses are unchanged; one is added.
- **Granular `br` changes:** BD-139's OPEN-OWN-08 child writes the manifest (step, test with a planted missing kill,
  acceptance item); BD-175.07 and FW-10.10 read it from BD-139; container BD-139's Done-when section and acceptance
  item 1 replaced with the new text (R2 lesson: clause table in the log). `beads PRP: PRP-031`.

### PRP-032 — §54.6's M4 kill list omits KILL-RUNG-151 under the cap
- **Sources:** ROUND_5_cc_p9.md Proposals L594 (P-R5-2).
- **Family:** claude-only.
- **Category:** 6.
- **Verification:** §51.1 KILL-RUNG-151's date: "month 36 at the latest, or the last exit OPEN-OWN-08 sets". §54.6
  L13098: "The ADR-063 module kills dated at this exit (KILL-RUNG-60…62, KILL-DUR-60, -61, KILL-RUNG-150,
  KILL-GYM-150…152) decided", with no KILL-RUNG-151 although a 24-month cap makes M4 the last exit.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L13098 `KILL-RUNG-150, KILL-GYM-150…152) decided` → `KILL-RUNG-150, KILL-GYM-150…152, and
  KILL-RUNG-151 when OPEN-OWN-08 makes this the last exit; beads PRP) decided`.
- **Granular `br` changes:** FW-10.10 item 6 and FW-37.10 cite the amended cell; `beads PRP: PRP-032`.

### PRP-033 — An unregistered design or adequacy check has no consequence (G-RUNG-62)
- **Sources:** ROUND_5_cc_p9.md Proposals L604 (P-R5-4).
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** §16.9 L3606 and §50.2 L12346 give `Underpowered` "when the evidence fails the preregistered
  adequacy check", and the tolerances "sealed before the holdout opens", but say nothing of a check that was never
  registered. Reading the holdout then is a sealed read (`FCHEM-GYM-SEALED-READ`), and at the kill date the arm is
  unmeasured for an operational reason, which rule 7 calls `OperationallyBlocked` (L12975).
- **Disposition:** **Accept with correction** (one clause, placed beside the adequacy check in both rows).
- **Exact edit (plan):** at all four restatements (§16.9 L3606, §16.9's gate table L3627, §50.2 L12346, §56.6 L14255;
  the phrase occurs exactly four times, once per line), `` `Underpowered` when the evidence fails the preregistered
  adequacy check`` → `` `Underpowered` when the evidence fails the preregistered adequacy check (an unregistered design
  or adequacy check blocks holdout access and scoring: `Pending` before the M4 exit, `OperationallyBlocked` at it;
  beads PRP)`` (the integrator anchors each edit with its line's neighbouring text, so each matches once).
- **Granular `br` changes:** FW-30.09–.11 drop the [U]; `beads PRP: PRP-033`. FW-25 does not take this clause: its
  arms are M5–M6, so its "cut" is the decision date of the gate each arm feeds (cc_p9 Question 6, Overturned in §2).

### PRP-034 — KILL-RUNG-62's comparator: how the "best" single-temperature card is chosen
- **Sources:** ROUND_5_cc_p9.md Proposals L608 (P-R5-5).
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** §20.4 L4141 "does not beat the best in-family single-temperature cards (R∅ for this slot) on
  held-out temperatures": "best" chosen on the held-out temperatures would leak the outcome into the comparator.
  FW-28.08 item 5 carries the discovery-side rule as a default.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L4141 `(R∅ for this slot)` → `(R∅ for this slot, chosen by a statistic predeclared on the
  discovery-side temperatures only and sealed before any held-out access; beads PRP)` (matches once).
- **Granular `br` changes:** FW-28.08 cites the clause; `beads PRP: PRP-034`.

### PRP-035 — SR3 slots slip past M4
- **Sources:** ROUND_5_cc_p9.md Proposals L611 (P-R5-6).
- **Family:** claude-only.
- **Disposition:** **Merge into PRP-015** (option (a) there closes FW-36 at M3, which removes the slip).

### PRP-036 — The month-6 freeze summaries disagree (§40.2 against §54.10)
- **Sources:** ROUND_6_cod_p3.md Proposals L93 (BD-135, BD-138); related: cc_p8's two BD-310 Questions.
- **Family:** codex-only.
- **Category:** 6.
- **Verification:** live §40.2 L9376 reads "KILL-WEDGE-06 (< 3 protocols green) or KILL-VV-01 …| Freeze new crates, new
  rows and all [F]/[M] lanes", and §54.10 L13191 "Freeze new crates, new rows and all [F]/[M] lanes": both now agree on
  the either-trigger condition and the wider freeze, the proposal's exact target. Both strings entered in `83f6da9`
  (cod_f3's H1, D1_PROPOSALS_FIX_cod_f3.md). §51.1's own KILL-WEDGE-06 consequence is unchanged, as the proposal
  asked.
- **Disposition:** **Resolved** by `83f6da9`.

### PRP-037 — Refusal no. 959 and BD-100.07's mixed gate-citation plant
- **Sources:** ROUND_7_cod_p4.md "Scope and follow-up" L131–133 (its only open items; the log has no Proposals or
  Questions section).
- **Family:** codex-only.
- **Category:** 3.
- **Verification:** §29.6 carries refusal no. 959 `FCHEM-CLM-GATE-AS-EVIDENCE` (cc_v5's FIX2). BD-100.07's live text
  now refuses the mixed plant with it ("refuses `FCHEM-CLM-GATE-AS-EVIDENCE` (§29.6 CLM use row, refusal no. 959;
  INV-WEDGE-05)", with a superseding acceptance item 5), and its notes carry "R8 cc_p11: mixed gate-and-measured-pair
  plant now refuses FCHEM-CLM-GATE-AS-EVIDENCE". The count half is PRP-022.
- **Disposition:** **Resolved** by R8 cc_p11, with PRP-022's fail-closed re-check at its PASS line.

### PRP-038 — Row 10 cites rows 41 and 44 by FW id, not by table position
- **Sources:** found while checking ROUND_3_cc_p4.md Question 3 (L487) and ROUND_4_cc_p7.md Question 10 (L558)
  (FW-10.07 "exported via row 44's replay capsules").
- **Family:** claude-only.
- **Category:** 7.
- **Verification:** the plan's "§56.6 row N" means the Nth table row (row 1, 3, 8, 12, 36 elsewhere). Counted over
  the table with awk from L14226: row 42 (L14267) is "Live endpoint validation and selected-candidate confirmation",
  row 45 (L14270) "Replay capsules and the evidence dependency graph". Row 10 (L14235) says "(coordinated with §56.6
  row 41 for live endpoint confirmation)" and "(exported via row 44's replay capsules when available)": those are the
  FW ids (FW-41, FW-44), which run one ahead of the row ordinal after row 36 (D1P-037). Both strings entered with the
  D1 integration (`0cda2d5`). No other plan line cites a row above 36.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L14235, each matching once: `(coordinated with §56.6 row 41 for live endpoint confirmation)`
  → `(coordinated with §56.6 row 42 for live endpoint confirmation)`; `(exported via row 44's replay capsules when
  available)` → `(exported via row 45's replay capsules when available)`.
- **Granular `br` changes:** FW-10's epic cell and FW-10.07 (and any FW-10 child quoting "row 41" or "row 44") take
  the corrected ordinals, citing FW-41 and FW-44 by id beside them; `beads PRP: PRP-038`.

Settled inside the logs, recorded for the source count: cc_p7's "Settled during the round" (L532: [B-2] FW-14.01 edge
and title, done by cc_f5 under cod_v2 H3; [D-1] §16.8 size fractions and [D-2] §16.9 `Indeterminate`, fixed by the D1
Phase C fix; [D-4] FW-25's heading), and cc_p9's L620–623 status line (its "still open" list is PRP-006, -007, -008,
-011, -013 to -016, -018, -019). ROUND_3_cc_p2.md (L362) and ROUND_4_cc_p6.md (L439) report no proposals.

### Proposal rows raised from questions (PRP-039…PRP-053)

These come from questions whose verdict is **Plan defect** (§2). PRP-039…048 are the lane-3 and pilot questions
(cc_p1, cc_p6, cc_p8); PRP-049…053 are the lanes 1–2 and forward-epic questions (cc_p2…cc_p9). PD-637 and PD-638 were
confirmed unused by grep (PD-634…PD-659 all unused at baseline).

### PRP-039 — Name the re-open trigger of an early module shelving (§56.7 item 5)
- **Sources:** cc_p1 Q#21 (L639, BD-400), Q#30 (L660, BD-403), Q#34 (L671, BD-404).
- **Family:** claude-only.
- **Verification:** §54.9 L13150-13151 says each module is "recorded with its re-open trigger (§56.7 item 5 holds the
  state rules …)". §56.7 item 5 (L14328-14335) defines a trigger only for a never-entered module ("with the host's
  admission as its re-open trigger"). An early shelving, "because a known-answer or synthetic arm fails or the data are
  absent at a phase cut", has none. So the three beads carry three [U] forms: BD-400.11 uses "the §56.6 M3 row's opening
  condition, PROT-DSC-60 data", BD-403.10 uses "G-DUR-61 arms (a), (b), (d) and (e) recorded green", and BD-404.10 uses
  "G-DUR-60 arm (a) recorded green". BD-400 shelves when "G-RUNG-61's synthetic arms cannot pass by the M2 cut"
  (L14174), so its data-arrival trigger does not address the cause.
- **Disposition:** Accept with correction (the inserted sentence names its subject, below).
- **Exact edit (plan):** one replacement in §56.7 item 5 (L14331-14332), which matches once:
  - Current: `module re-opens and is measured first. A module never entered because its host row or lane, or its data, never`
  - Replacement: `module re-opens and is measured first. An early shelving's re-open trigger is the failed arm recorded green on a later candidate or, where the data were absent, their admission (beads PRP). A module never entered because its host row or lane, or its data, never` (rewrap to 118; the consolidator's wording, so the sentence names its subject).
- **Granular `br` changes:**
  - BD-400.11's [U] trigger becomes "G-RUNG-61's M2 synthetic arms recorded green on a later candidate (§56.7 item 5)",
    with an appended superseding item.
  - BD-403.10 and BD-404.10 keep their defaults, which the rule yields, and replace "[U: the plan names none]" with the
    §56.7 citation. No acceptance change.
  - Notes line `beads PRP: PRP-039`.
  - No Done-when changes.

### PRP-040 — State what the §56.0 log line's `policy` field holds
- **Sources:**
  - cc_p1 Q#43 (L689, BD-306), Q#47 (L697, BD-307), Q#50 (L706, BD-309);
  - cc_p6 Q#2 (L449, BD-302/303/304);
  - cc_p8 Q#21 (L736, BD-036).
- **Family:** claude-only.
- **Verification:** §56.0 L13641-13647 reads "field names fixed by BD-018, values illustrative", with the example
  `"policy":"v1"`. §7.2 A10 L1380 reads "The decision names exactly the receipt's policy fingerprint". This gap caused:
  - round 3's "policy version in force";
  - R4's 27 superseding items;
  - three cc_p1 supersessions;
  - live [U]s in BD-608.03 L49, FW-26.01 L84, FW-26.02 L62, FW-26.03 L58, FW-26.05 L77 and FW-29.03 L41.
- **Disposition:** Accept. Wording only: the beads' fingerprint-or-null default becomes the plan's rule.
- **Exact edit (plan):** one replacement in §56.0 (L13642), which matches once:
  - Current: ``name their fixture in `"stage"`; beads R1):``
  - Replacement: ``name their fixture in `"stage"`; `"policy"` is the admission policy fingerprint in force (§7.2 A10), or null for an event that records no admission decision, and a decision-function or design digest goes in `"inputs"`; beads R1; beads PRP):`` (rewrap).
- **Granular `br` changes:**
  - BD-608.03, FW-26.01, FW-26.02, FW-26.03, FW-26.05 and FW-29.03 replace `policy` [U] with the rule. These are body
    edits only, since no acceptance item names the value.
  - Notes line.
  - No Done-when changes.

### PRP-041 — A planted defect for G-RUNG-51's frame-invariance arm
- **Sources:** cc_p1 Q#25 (L649, BD-353).
- **Family:** claude-only.
- **Verification:**
  - §16.6 L3354 defines the arm: "a ternary case … with nonzero Maxwell–Stefan cross terms conserves each species' mass
    and gives the same species histories in volume-, mass- and polymer-fixed frames".
  - §50.2 L12322 lists "PD-151, PD-417 and PD-418 fail". PD-151 is a self-D in the Fick slot (L16870), PD-417 density on
    a fixed mesh (L16916) and PD-418 backward Fick (L16917), so none plants a frame defect.
  - §56.0 rule 4 (L13630-13633) needs "both directions live".
  - BD-353.06 and BD-353.09 carry it as [U].
  - PD-634 and above are unused (grep).
- **Disposition:** Accept (R1 category 4).
- **Exact edit (plan):** three replacements, each matching once.
  1. §50.2 L12322:
     - Current: `PD-151, PD-417 and PD-418 fail`
     - Replacement: `PD-151, PD-417, PD-418 and PD-637 (a ternary frame map that drops the Maxwell–Stefan cross terms; beads PRP) fail`
  2. §56.5 BD-353 row:
     - Current: `PD-151, PD-152 and PD-418 failing`
     - Replacement: `PD-151, PD-152, PD-418 and PD-637 failing`
     - Clause survival: all three old PDs stay, and one is added.
  3. App. K: after PRP-008's PD-636 row (the PD rows stay in number order), add `| PD-637 | a ternary frame map dropping the Maxwell–Stefan cross terms | §16.6 (G-RUNG-51; BD-353; beads PRP) |`.
     Recount the PD total if one is stated.
- **Granular `br` changes:**
  - BD-353's Done-when and acceptance item 1, together with the §56 row.
  - BD-353.06 and BD-353.09 cite PD-637 in place of "[U] (the plan names none)", each with an appended superseding
    item.
  - Notes line.

### PRP-042 — A planted defect for G-DUR-50 GF-53 arm (c)
- **Sources:** cc_p1 Q#31 (L662, BD-354; arm (b) resolved by D1's PD-625).
- **Family:** claude-only.
- **Verification:** G-DUR-50 L2047 defines arm (c): "a sealed, no-reaction arm conserves total migrant mass and returns
  to its equilibrium pa[rtition]". §50.2 L12325 plants only PD-625 (arm b), PD-153 (arm a, "fails both ways") and
  PD-423 (arm d). The live BD-354.06 item 4 reads "(c)'s planted non-returning repartition ([U]) fails".
- **Disposition:** Accept (R1 category 4).
- **Exact edit (plan):** two replacements, each matching once.
  1. §50.2 L12325:
     - Current: `PD-625 unbooked wipe mass on arm (b) fails; beads D1); PD-153 fails both ways`
     - Replacement: `PD-625 unbooked wipe mass on arm (b) fails; beads D1; PD-638, a sealed repartition that does not return to its equilibrium partition, fails arm (c); beads PRP); PD-153 fails both ways`
  2. App. K, after PD-637: `| PD-638 | a sealed no-reaction repartition that does not return to its equilibrium partition | §50.2 (G-DUR-50 arm (c); BD-354; beads PRP) |`.

  BD-354's §56.5 Done-when ("G-DUR-50 (GF-53 arms a–c) with PD-153 failing both ways") is left as it is, as D1 did for
  PD-625.
- **Granular `br` changes:**
  - BD-354.06 desc L20 and table L46 cite PD-638 in place of [U].
  - An appended item supersedes item 4's "([U])".
  - Notes line.

### PRP-043 — Let `fchem-durability` raise `FCHEM-GYM-TACK-BY-FRICTION` (§29.6)
- **Sources:** cc_p1 Q#29 (L658, BD-403).
- **Family:** claude-only.
- **Verification:**
  - §29.6 L6420 names "`fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1)" as the code's raisers, and L6410
    reads "a code in the table above takes the owning crates of its area's row".
  - BD-403 is `fchem-durability` (L14183), and its Done-when says "friction offered as tack refuses
    (`FCHEM-GYM-TACK-BY-FRICTION`)". §39.2 L8977-8978 states the separate-observables rule at the surface state.
  - R1P (R1_PROPOSALS L922-923) kept the raiser list unchanged, so the contradiction predates beads.
- **Disposition:** Accept (R1 category 6, owner mismatch). Smallest fix: add the raiser, and move no test.
- **Exact edit (plan):** one replacement in §29.6 L6420, which matches once:
  - Current: ``beads R2); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1) |``
  - Replacement: ``beads R2); `fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1); `fchem-durability` (-TACK-BY-FRICTION, at the surface-state endpoint boundary, BD-403; beads PRP) |``
- **Granular `br` changes:**
  - BD-403.03 replaces its [U] placement note with the §29.6 citation. No acceptance change.
  - Notes line.

### PRP-044 — The portfolio action when no decision policy is registered (§54.0 rule 7)
- **Sources:**
  - cc_p1 Q#35 (L673, BD-174);
  - cc_p8 Q#2 (L641, BD-155), Q#5 (L659, BD-166), Q#7 (L668, BD-171), Q#11 (L690, BD-176/BD-177).
- **Family:** claude-only.
- **Verification:** §54.0 rule 7 L12986-12987 says the action is "chosen by the registered decision policy". No §51.1
  row registers a policy, and each states a fallback in prose (KILL-RUNG-02 L12469: "MD frozen to united-atom …";
  KILL-WEDGE-12 L12518: "Stop J-B-04 screen investment"). The live beads diverge:
  - BD-174.06 and BD-171.07 derive `Stop`/`Continue`;
  - BD-176.08 L13-14 and BD-177.06 L17 leave the action to the unregistered policy;
  - BD-166.05 and BD-171.07 refuse a record with the action empty.

  As written, BD-176/177's kill record could never be written.
- **Disposition:** Accept, not OPEN: the rule adopts each kill's own §51.1 fallback, which the plan already states, so
  no owner choice is made. Related, defaults confirmed in §2: cc_p9 Q#5 (KILL-DUR-02 `Stop`).
- **Exact edit (plan):** one replacement in §54.0 rule 7 (L12987), which matches once:
  - Current: ``       chosen by the registered decision policy. `CriterionNotMet` may justify `Stop` while the conclusion stays``
  - Replacement: ``       chosen by the registered decision policy; until a kill has a registered policy, its §51.1 fallback is that policy: a fired kill records the fallback's action (`Stop`, or `Shelve` where the fallback keeps the design with re-entry criteria, §54.9) and a kill that does not fire records `Continue` (beads PRP). `CriterionNotMet` may justify `Stop` while the conclusion stays`` (rewrap).
- **Granular `br` changes:**
  - BD-155.03, BD-166.05, BD-171.07, BD-174.06, BD-176.08 and BD-177.06 cite the rule in place of their [U]s.
  - BD-176.08 records KILL-GYM-07's fallback action and BD-177.06 KILL-GYM-06's, each with an appended item.
  - Notes line.
  - No Done-when changes.

### PRP-045 — A sizing rule for property tests over random inputs (§56.0 rule 3)
- **Sources:** cc_p8 Q#1 (L636; BD-460, BD-458, BD-158, BD-456; the BD-308 precedent; BD-309.07).
- **Family:** claude-only.
- **Verification:** §56.0 rule 3 L13623-13624 reads "every invariant the row names has a property or metamorphic test",
  with no generator, seed or case-count rule. Children in many families mark the case count [U] (for example BD-309.07
  L49), and the ee rule on GF-73 asks for sample sizes to be stated.
- **Disposition:** Accept (wording; it codifies the beads' common default).
- **Exact edit (plan):** one replacement (L13624), which matches once (grep -F):
  - Current: ``   invariant the row names has a property or metamorphic test; and an **e2e journey check** passes: an integration``
  - Replacement: ``   invariant the row names has a property or metamorphic test (a property test over random inputs states its generator and case count, logs its seed in `inputs`, and prints the seed of a failing case; beads PRP); and an **e2e journey check** passes: an integration`` (rewrap).
- **Granular `br` changes:** none required, since the children already do this. Later polishing may replace "[U]" seed and
  case-count notes with a §56.0 rule 3 citation.

### PRP-046 — What a `CONTRACT.md` conformance-list entry holds, and who writes it (§48.2)
- **Sources:**
  - cc_p8 Q#4 (L651; BD-161, BD-165, BD-457), Q#12 (L696; BD-302/303), Q#13 (L704; BD-302.08/.10, BD-303.02-.04);
  - related, defaults confirmed: cc_p8 Q#6 (BD-167), Q#8 (BD-353).
- **Family:** claude-only.
- **Verification:** §48.2 L11544 says "Gates live in the crate under test (`tests/` plus the `CONTRACT.md` conformance
  list)", with no entry content. `check-contracts` checks "ten headings" (L11248). The parents' evidence ("`CONTRACT.md`
  (conformance) entries updated in <crates>") left about 20 families to invent a form (ee memory, R5 cc_p8).
- **Disposition:** Accept (wording). It adds no `check-contracts` duty, whose owner bead would change otherwise.
- **Exact edit (plan):** one replacement (L11544), which matches once:
  - Current: ``(`tests/` plus the `CONTRACT.md` conformance list). Shared drivers,``
  - Replacement: ``(`tests/` plus the `CONTRACT.md` conformance list: one entry per gate arm or rule, naming its id, its planted defect where it has one, and its test names, written by the bead that runs that arm; beads PRP). Shared drivers,`` (rewrap).
- **Granular `br` changes:**
  - The children cc_p8 lists cite §48.2 in place of "[U] form". They keep their read-back unit tests.
  - Where an item says a missing test "fails `check-contracts`", an appended item states that the bead's own read-back
    test fails instead (BD-302.08, BD-302.10, BD-303.02-.04).
  - Notes line.

### PRP-047 — Codes for two refusals that OPEN-RUNG-07's default implies (local ψ_mix FH solve; δ-partition)
- **Sources:** cc_p8 Q#26 (L754, BD-352); the plan half of cc_p8 Q#20 (L731, BD-152).
- **Family:** claude-only.
- **Verification:**
  - §16.7 L3396 reads "(OPEN-RUNG-07 default unchanged: no local absolute FH solve)", with no code.
  - BD-352 (`fchem-rung-meso`, L14181) admits ψ_mix only "through `fchem-thermo-bridge` or a measured card", and
    BD-352.01 refuses the third route with "code [U]".
  - `FCHEM-PROT-FH-NO-BRIDGE` (L17174, "Flory–Huggins fit without fchem-thermo-bridge") is the nearest code. It is raised
    by PROT crates, and BD-144 and BD-141 are ancestors of BD-352.
  - §23.3's sorption row (L4901) lists the refusal "partition from δ without a declared model" with no code, though
    `-PARTITION-UNMEASURED` (L17175) matches it.
- **Disposition:** Accept, reusing existing codes, so no mint. Alternative if the consolidator prefers a RUNG code:
  CODE-NEW-A1 `FCHEM-RUNG-PSI-MIX-UNADMITTED`, raised by `fchem-rung-meso`. The consolidator takes the reuse: no
  code is minted.
- **Exact edit (plan):** four replacements, each matching once (grep -F):
  1. §16.7 L3396:
     - Current: `(OPEN-RUNG-07 default unchanged: no local absolute FH solve)`
     - Replacement: `` (OPEN-RUNG-07 default unchanged: no local absolute FH solve; a ψ_mix from neither the bridge nor a measured card refuses `FCHEM-PROT-FH-NO-BRIDGE`, beads PRP) ``
  2. §29.6 L6421:
     - Current: ``| PROT | `fchem-protocol`; `fchem-thermo-bridge` (-PARTITION-UNMEASURED)``
     - Replacement: ``| PROT | `fchem-protocol`; `fchem-thermo-bridge` (-PARTITION-UNMEASURED); `fchem-rung-meso` (-FH-NO-BRIDGE for a ψ_mix provider; beads PRP)``
  3. App. K L17174:
     - Current: `| FCHEM-PROT-FH-NO-BRIDGE | Flory–Huggins fit without fchem-thermo-bridge (UA-08) |`
     - Replacement: `| FCHEM-PROT-FH-NO-BRIDGE | Flory–Huggins fit, or a ψ_mix provider, without fchem-thermo-bridge (UA-08) |`
  4. §23.3 L4901:
     - Current: `Non-Fickian traces: the D fit is refused, the trace kept; partition from δ without a declared model`
     - Replacement: `` Non-Fickian traces: the D fit is refused, the trace kept; partition from δ without a declared model (`FCHEM-PROT-PARTITION-UNMEASURED`; beads PRP) ``
- **Granular `br` changes:**
  - BD-352.01 asserts `FCHEM-PROT-FH-NO-BRIDGE` in place of "code [U]", with an appended item.
  - BD-152.07 asserts `FCHEM-PROT-PARTITION-UNMEASURED` (the cc_p8 Q#20 overturn), with an appended item.
  - Notes lines.

### PRP-048 — Who declares each register gate's `GateKind` (§48.2)
- **Sources:**
  - cc_p1 Q#15 (L626, BD-163);
  - cc_p8 Q#24 (L746; BD-500, BD-159, BD-160, BD-503, BD-168), Q#29 (L766, BD-309).
- **Family:** claude-only.
- **Verification:**
  - §48.2 L11520-11529 maps each pass rule to a kind, INV-VV-80 (L11549-11550) says every register gate declares one,
    and CGR-80 L11712 repeats that requirement.
  - BD-505 (L13984) delivers "`GateKind` on every register gate", and BD-505.01 tests "Over the whole register at the
    revision, every row has exactly one kind". BD-505 is an ancestor of BD-163, 159, 160, 168, 309, 500 and 503 (graph).
  - The M2 gate children also declare [U] kinds, so two beads declare the same gate's kind with no rule for which one
    governs. A gate added after BD-505's revision has no declarer.
- **Disposition:** Accept (R1 category 6, owner mismatch).
- **Exact edit (plan):** one insertion after the kind table (L11529), which matches once:
  - Current: ``  | `EmpiricalValidation` | Agreement with measured data | §10.5 and §25 designs | Planted arms of those designs |`` + `\n\n  A stochastic gate registers`
  - Replacement: the same row, `\n\n`, then the new paragraph ``  BD-505 declares each register gate's kind from its pass rule in this table; a gate registered later declares its kind in the PR that registers it, and a gate's own bead reads that declaration and never re-declares it (beads PRP).``, then `\n\n  A stochastic gate registers`.
  - Mixed-arm gates (for example G-GYM-08: paired bounds on arms (a)-(c), exact assertions on arm (d)) are left to
    BD-505's reading of the table. Flag this to the lead if the consolidator wants the rule spelled out.
- **Granular `br` changes:**
  - BD-163.04, the gate children of BD-500, BD-159, BD-160, BD-503 and BD-168, and BD-309.08 replace "declares a [U]
    kind" with "reads the kind BD-505 declared", keeping their read-back tests.
  - BD-309's M3/M4 scored arms declare their kind at registration per the new sentence.
  - Notes lines.

### PRP-049 — §33.7 `RightsRecord` carries no rationale, which §47.3 requires
- **Sources:** cc_p5 Q#2 (L423, BD-550); agy_p1 Q#3 (L374, standing).
- **Family:** multi-family (claude-only cc_p5; gemini-only agy_p1).
- **Category:** 3 (spec gap).
- **Verification:** §33.7 L7611–7618 gives `RightsRecord` with `evidence: Vec<ContentHash>, signed_by: [CuratorId; 2] }`
  and no rationale. §47.3 L11204–11206: "when FrankenChemistry produces a signed record, the attestation is an immutable
  content-addressed record carrying author, reviewer and rationale, refused without them (§30.8)". `signed_by` covers
  author and reviewer; rationale has no slot. BD-550.01's live item rejects "a blank rationale". The bead adds a field
  the verbatim struct lacks. No D1, R2 or fix log rules on it.
- **Disposition:** Accept.
- **Exact edit (plan):** one replacement, matched once.
  - Current: `    evidence: Vec<ContentHash>, signed_by: [CuratorId; 2] }`
  - Replacement: `    evidence: Vec<ContentHash>, rationale: String, signed_by: [CuratorId; 2] }  // §47.3: blank rationale refused`
    (113 columns.)
- **br changes:** BD-550.01: append a notes line (`beads PRP: PRP-049`). Its item already rejects a blank rationale; no
  acceptance change. No Done-when change, no edge, no new ID.

### PRP-050 — FW-01.09's title calls CG2-08 a G-RUNG-05 arm (br-only)
- **Sources:** cc_p4 Q#5 (L495).
- **Family:** claude-only.
- **Category:** 7 (wording; br title).
- **Verification:** live title "FW-01.09 Run the G-RUNG-05 arm CG2-08: cross-code MD against RadonPy PI1070".
  §50.2 G-RUNG-05 L12298 lists "G-VV-CG1-05, CG2-03…05, CG3-03; … CG2-60 … CG2-61 and CG3-60 … CG3-61"; CG2-08 L11618
  is its own M3 tier gate (§48.14 L11883 "CG2-03…05, -08"). The body already counts CG2-08 only in FW-01.14's census.
- **Disposition:** Accept (lead's title change). Batch it with PRP-030's title change (PRP-021's titles are already Resolved).
- **Exact edit (plan):** none.
- **br changes:** retitle FW-01.09 → "FW-01.09 Run the M3 tier gate CG2-08: cross-code MD against RadonPy PI1070"; notes
  line `beads PRP: PRP-050`. No acceptance or edge change.

### PRP-051 — INV-RUNG-470's reuse-at-unequal-spec rule has no refusal code
- **Sources:** cc_p4 Q#11 (L511, FW-37.01).
- **Family:** claude-only.
- **Category:** 3 (refusal with no §29.6 code).
- **Verification:** INV-RUNG-470 L3948 types three cases with `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`, then "A rate is
  reused only at an equal `KineticDynamicsSpec` and INV-RUNG-63's mandatory axes (R6X review, S15)." with no code. The
  axes half has one already (INV-RUNG-63 L3945, `FCHEM-RUNG-BARRIER-STATE-MISMATCH`). The §29.6 RUNG gloss L6419 and
  App. K L17261 also omit the biased-clock case that INV-RUNG-470 types. FW-37.01 item 4 carries the default [U].
- **Disposition:** Accept (use the existing code; mint nothing).
- **Exact edit (plan):** three replacements, each matched once.
  - INV-RUNG-470 L3948. Current: ``A rate is reused only at an equal `KineticDynamicsSpec` and INV-RUNG-63's mandatory
    axes (R6X review, S15). |`` → Replacement: ``A rate is reused only at an equal `KineticDynamicsSpec` (a reuse at an
    unequal spec refuses the same code) and INV-RUNG-63's mandatory axes (R6X review, S15; beads PRP). |``
  - §29.6 L6419. Current: ``-RATE-DYNAMICS-UNDECLARED (a rate claim without a `KineticDynamicsSpec`, or a rate asked of an
    equilibrium free-energy method; §18.5, INV-RUNG-470; R6X review, S15) |`` → Replacement: ``-RATE-DYNAMICS-UNDECLARED
    (a rate claim without a `KineticDynamicsSpec`, a rate asked of an equilibrium free-energy method, a biased clock
    reused without its time-recovery assumption, or a rate reused at an unequal spec; §18.5, INV-RUNG-470; R6X review,
    S15; beads PRP) |``
  - App. K L17261. Current: `| FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED | Rate claim without dynamics, or a rate asked of a
    free-energy method | §18.5 (also §29.6) |` → Replacement: `| FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED | Rate claim without
    dynamics, a rate asked of a free-energy method, or a rate reused at an unequal spec | §18.5 (also §29.6) |`
- **br changes:** FW-37.01 removes the [U] from step and item 4 through a superseding item ("the plan's code, INV-RUNG-470
  as amended"); notes line `beads PRP: PRP-051`. No count change: no new code.

### PRP-052 — §54.10's cap rule does not cover forward rows that open before the M4 exit
- **Sources:** cc_p7 Q#16 (L571, FW-31, FW-32), Q#13 (L565, FW-24.10); cc_p9 Q#2 (L630, FW-33, FW-34); related cc_p7 Q#8
  (L553) and cc_p9 Q#3 (L633).
- **Family:** claude-only.
- **Category:** 2 (forward-row scope).
- **Verification:** §54.10 L13194 records at the M4 exit "every M5/M6 kill whose forward row does not open". Rows 24
  and 31–34 can open at M3–M4 and still have M5/M6 kills undecided at the cap. Only KILL-DUR-02 has its own clause
  (row 12 L14237). Every lane's default is the same: a measured arm completed before M4 keeps its measured
  disposition, and anything else takes the cap record. That is rule 3's line (never `MEASURED-MISS` without a measured
  miss, never unmeasured when measured).
- **Disposition:** Accept.
- **Exact edit (plan):** two replacements in the §54.10 cap row, each matched once.
  - Current: `every M5/M6 kill whose forward row does not open (among them` → Replacement: `every M5/M6 kill not decided
    on a completed measured arm by the M4 exit, whether its forward row never opened or opened with that arm
    incomplete (among them`
  - Current: ``with `OPEN-DUR-80`'s governing default recorded beside them (beads D1) |`` → Replacement: ``with
    `OPEN-DUR-80`'s governing default recorded beside them (beads D1); an arm measured to completion before the M4 exit
    keeps its measured disposition, never `MEASURED-MISS` without a measured miss (beads PRP) |``
- **br changes:** FW-10.10 (the cap assembler): a superseding item quoting the amended row. FW-24.10, FW-31, FW-32,
  FW-33 and FW-34 close-outs: notes line only (their defaults already match). No edge, no new ID. PRP-031 names the writer of the
  branch manifest this row cites.

### PRP-053 — §54.2's short form of KILL-ID-01 drops the anchor arm
- **Sources:** ROUND_4_cc_p5.md Question 3 (L426, BD-075.05; Overturned in part in §2.2); ROUND_5_agy_p1.md Question 3
  (standing).
- **Family:** multi-family (claude cc_p5; gemini agy_p1).
- **Category:** 7.
- **Verification:** §51.1 L12500 and §8.7 L1714 fire KILL-ID-01 when "A re-key is not invertible, or creates an anchor
  from a method-unstated row". §54.2 L13043 gives only "KILL-ID-01 (re-key not invertible)", and BD-075.05's
  superseding item 4 copied that short form, narrowing the trigger. Narrowing a kill's scope is a High under R2's
  lesson, so the source of the narrowing is fixed too, not only the bead.
- **Disposition:** **Accept.**
- **Exact edit (plan):** L13043 `KILL-ID-01 (re-key not invertible)` → `KILL-ID-01 (re-key not invertible, or an anchor
  from a method-unstated row; beads PRP)` (matches once).
- **Granular `br` changes:** BD-075.05: an appended item superseding item 4's trigger with §51.1's two arms (G-ID-02's
  zero-anchors arm, BD-055); `beads PRP: PRP-053`.

---

## 2. Questions register (157 rows)

Every question in the 14 logs has a row. Verdicts: **Default confirmed**, **Overturned** (with the fix and the beads
it touches), **Plan defect → PRP-xxx**, **Resolved** (with the commit or log), or **Merge** (same as another row,
whose verdict it takes). Row refs give the log, the item number in its Questions section and the log line.

### 2.1 Lane 3 and the pilots: cc_p1, cc_p6, cc_p8 (85 rows)

| Ref | Family | Question & default in force | Verdict | Verification / fix |
|---|---|---|---|---|
| cc_p1 Q#1 (L595) | claude-only | BD-004: §41.5 names no lock field for a not-admitted row's reopening event. Default: a per-row field named in the evidence, holding the row's gate-cell text (BD-004.05). | **Default confirmed** | §41.1 L9460: "Each such row names the event that would reopen it". The §41.5 lock sketch (L9560-9600) has `admission_gate` and `fallback` keys but no reopening key. The [U] default is fail-closed, and the gate-cell text is the event. |
| cc_p1 Q#2 (L596) | claude-only | BD-020: items 3 of BD-020.08 and BD-020.18 name the old `bead`. Default: the appended superseding items govern. | **Default confirmed** | Live br: BD-020.08 item 4 reads "Supersedes item 3's 'bead BD-020' … bead = BD-020.08", and BD-020.18 item 5 supersedes its item 3. This follows the D1 ruling cc_d2 Q-03 (`bead` is the child's own ref). |
| cc_p1 Q#3 (L598) | claude-only | BD-130: §38.4's near-1 s refusal has no FCHEM code. Default: the point carries §23.3's `out-of-domain` flag and is not scored (BD-130.04). | **Overturned** | The code exists. §38.7 L8701: "Refused below the validated contact time (`FCHEM-PROT-SCALE-SEPARATION`)", in §29.6 L8824 and App. K L17193 since the initial commit c36ad2f. BD-130.04's failure row still reads "(no code in the plan [U])". **Fix:** BD-130.04 refuses with `FCHEM-PROT-SCALE-SEPARATION` and its test asserts the code, with an appended superseding acceptance item; the point stays unscored. |
| cc_p1 Q#4 (L600) | claude-only | BD-154: the container table lists .02 as depending on .01 only. Default: the edge in br governs. | **Resolved** | cc_p1 updated the row itself (log note). Live BD-154 table: BD-154.02 depends on "BD-154.01, BD-154.06". |
| cc_p1 Q#5 (L603) | claude-only | BD-501: the plan gives no false-failure rates or seed counts for G-GYM-80 (a)/(d). Default: stated in the CGR-80 registration, then frozen by CGR-05 (BD-501.05). | **Default confirmed** | §50.2 L12276 says only "honest blocked design holds nominal level over seeds". CGR-80 L11712: "a `StochasticOperatingCharacteristic` gate registers false-failure rate, power …, seed count". So registration is the plan's own route. |
| cc_p1 Q#6 (L605) | claude-only | BD-501: `PerProtocolCausal` without identification assumptions, and an edit after sealing, have no code. Default: refused at sealing / refused on digest mismatch. | **Default confirmed** | §25.7 L5317-5318: "`PerProtocolCausal` requires explicit preregistered identification assumptions". `FCHEM-GYM-DEVIATION-STRATEGY` (L17296) covers post-hoc reassignment, not a missing assumption, so no code fits. Both refusals are fail-closed. |
| cc_p1 Q#7 (L607) | claude-only | BD-460: the container row for .04 lists .02 only. Default: the new edge governs. | **Resolved** | cc_p1 updated the rows (log note). Live: BD-460.04 depends on "BD-460.02, BD-460.03". |
| cc_p1 Q#8 (L610) | claude-only | BD-460: the plan gives no bisection bracket width. Default: an input, recorded and printed beside `e*`. | **Default confirmed** | §11.3 L2458-2463 defines the tipping point and does not mention bisection. Recording the bracket as an input is fail-safe. |
| cc_p1 Q#9 (L611) | claude-only | BD-458: may a CGO-03 reviewer who shares the transcriber's weights pass the workflow check? Default: yes, logged as one actor, with the independent check mandatory. | **Default confirmed** | §27.1 L5722-5733: such an agent "is an independent actor for workflow purposes, not independent evidence"; "critical equations and parameter tables also need an independent numerical or analytic check". |
| cc_p1 Q#10 (L612) | claude-only | BD-155: the plan gives no cohort count for BD-155.04's false-pass property. Default: registered as a CGR-80 entry before the test runs. | **Default confirmed** | CGR-80 (L11712) requires a stochastic gate to register its seed count. Registering it before the run is the plan's route. |
| cc_p1 Q#11 (L614) | claude-only | BD-162: the plan gives no estimator or arm (a) contrast for "95 % paired lower bound > 0". Default: one-sided Student-t, df 9; arm (a) per seed `0.7×baseline_cost − voi_cost` (BD-162.05). | **Default confirmed** | §27.4 L5978-5982: ten paired seeds; "≤ 0.7× the cost of `heuristic_choice` and of the fixed ladder". The live BD-162.05 applies the contrast "against each baseline", so both are covered, and both choices are frozen before any run. |
| cc_p1 Q#12 (L617) | claude-only | BD-159: band construction, out-of-domain baseline, refusal source and what the alarm demotes are not stated. Default (BD-159.11 [U]): registered per-endpoint bands; a missing band refuses `-MONITOR-UNREGISTERED`; the alarm freezes promotion; only `DataDefect` cascades demotions. | **Default confirmed** | §11.3 L2445: "A per-endpoint rate leaves its control band", with no construction given. The AN lifecycle (L2437-2438) puts no promotion while open and has `DataDefect` "cascade demotions". L2228 gives the `-MONITOR-UNREGISTERED` refusal. |
| cc_p1 Q#13 (L621) | claude-only | BD-159: the `**Container.**` line still says 10 children. Default: the Decomposition governs. | **Resolved** | cc_p1 rewrote it to 11 children. Residue: live BD-159 Decomposition L22 still says "Ten children, following the code pattern", which is left for a polishing round. |
| cc_p1 Q#14 (L624) | claude-only | BD-506: the plan gives no Bayes-error threshold for a confusion edge. Default: the fixture's 0.05 target (BD-506.03). | **Default confirmed** | §27.1 L5903-5905: "needs about 174 specimens for 0.05, so at that precision the pair carries a confusion edge". The 0.05 is the plan's own worked target. |
| cc_p1 Q#15 (L626) | claude-only | BD-163: the plan names no `GateKind` for G-GYM-05. Default: fixed at registration before the run. | **Plan defect → PRP-048** | Merge with cc_p8 Q#24 and Q#29. BD-505 (an ancestor) "declares `GateKind` on every register gate" (L13984; BD-505.01), so a child that re-declares the kind can conflict with it. |
| cc_p1 Q#16 (L628) | claude-only | BD-503: §26.5 does not say what happens to a Decision STOP with unresolved cells and no justification. Default: refused, and the campaign continues (BD-503.03). | **Default confirmed** | §26.5 L5567-5569: such a STOP is allowed only "when further evidence has insufficient expected or robustly bounded decision value", and the report then lists each unresolved cell. An unjustified STOP fails that condition. |
| cc_p1 Q#17 (L630) | claude-only | BD-457: the container row says "four planted/honest pairs". Default: BD-457.06's six govern. | **Resolved** | cc_p1 updated the row. Live: "the six planted/honest pairs (four, plus the frozen-model and shared-draw arms added in R3)". |
| cc_p1 Q#18 (L633) | claude-only | BD-457: which analysis law serves which target level on the six-lab case? Default: a law that cannot serve a level refuses it (BD-457.05). | **Default confirmed** | §10.4 L2276-2283: `DependenceDesign` records "the target population level and the analysis law"; "The estimand decides the treatment" (SE 0.18 vs 0.84). |
| cc_p1 Q#19 (L635) | claude-only | BD-166: no code for a scoring run reading the MVC-1 holdout before its seal. Default: `FCHEM-GYM-SEALED-READ` [840] (BD-166.04). | **Default confirmed** | §27.1 L5717: "Evaluation-only content is readable only by the confirmation service (FCHEM-GYM-SEALED-READ; INV-GYM-07)". App. K L17116: "Lane violation: a sealed read". |
| cc_p1 Q#20 (L637) | claude-only | BD-166: the container says "signed shortfall record". Default: attributed and review-attested per §47.3. | **Default confirmed** | §47.3 L11204-11209: "a recorded attribution, never an authenticated signature, until OPEN-OWN-100's ruling names an external custodian". This follows R1P-023's deferral. |
| cc_p1 Q#21 (L639) | claude-only | BD-400: the re-open trigger of the §54.9 shelving record is unnamed. Default: the §56.6 M3 row's opening condition, PROT-DSC-60 data (BD-400.11). | **Plan defect → PRP-039** | §54.9 L13151 requires a re-open trigger, but §56.7 item 5 (L14328-14335) defines one only for a never-entered module. BD-400/403/404 chose three different forms. BD-400 shelves when its synthetic arms fail (L14174), so a data-arrival trigger does not address the cause, and PRP-039's rule changes its default. |
| cc_p1 Q#22 (L641) | claude-only | BD-400: the container says "Signed §54.9 record". Default: attributed and review-attested (§47.3). | **Default confirmed** | Merge: same ruling as cc_p1 Q#20 (§47.3 L11204-11209). |
| cc_p1 Q#23 (L643) | claude-only | BD-167: no journey composes the Shadow round trip. Default: `journey` null and `stage` = the fixture name (BD-167.08). | **Default confirmed** | §56.0 L13641-13642: "non-journey plan, probe or gate checks set `"journey": null` and name their fixture in `"stage"`". |
| cc_p1 Q#24 (L645) | claude-only | BD-170: no ancestor names the in-band Prony card for J-A-03's comfort term. Default: a measured sealed-corpus card, else a flipping unknown, unscored where the worker refuses (BD-170.05/.07). | **Default confirmed** | J-A-03 row L8366 lists "Prony comfort at skin temperature". The ancestor BD-128 (true per the graph) supplies the Prony fit workflow (L14040), and §38.7 L8715 notes the one Prony card has an unknown test temperature (DR-X2-07). A measured card, or else unscored, is fail-closed. |
| cc_p1 Q#25 (L649) | claude-only | BD-353: §16.6 names no planted defect for the frame arm. Default: [U] ternary frame map dropping the Maxwell–Stefan cross terms (.06, .09). | **Plan defect → PRP-041** | §50.2 L12322 lists "PD-151, PD-417 and PD-418 fail", none of them a frame defect (L16870, L16916-16917). The frame-invariance arm (L3354) has no PD, so §56.0 rule 4 cannot be met from the plan. |
| cc_p1 Q#26 (L651) | claude-only | BD-191: do test files count under G-PROT-02's "any `fchem-protocol` source file"? Default: yes, so tests load cards as data. | **Default confirmed** | §50.2 L12308: "if any `fchem-protocol` source file names a protocol code or a flagship". The stricter reading is fail-closed and keeps INV-SUB-05. |
| cc_p1 Q#27 (L653) | claude-only | BD-403: how is a counterface removal booked? Default: unbookable, refuses `FCHEM-DUR-SURFACE-MASS-UNCLOSED`; burnish-only `Rub` (BD-403.02). | **Plan defect → PRP-001** | The same defect as cc_p1's own proposal (reservoir list without a counterface). The consolidator owns PRP-001. |
| cc_p1 Q#28 (L655) | claude-only | BD-403: how is a bloom booked without a bulk-to-surface `MigrantTransition`? Default: an internal bulk→surface move under the card's `Rest` map, total unchanged. | **Plan defect → PRP-001** | Merge: the same as cc_p1 Q#27 (the second half of the PRP-001 proposal). |
| cc_p1 Q#29 (L658) | claude-only | BD-403: §29.6 names `fchem-claim` with `fchem-gym` as the raisers of `FCHEM-GYM-TACK-BY-FRICTION`. Default: the check sits in `fchem-durability` at the endpoint boundary (BD-403.03). | **Plan defect → PRP-043** | §29.6 L6420: "`fchem-claim` with `fchem-gym` (-TACK-BY-FRICTION) (beads R1)", so the code takes its row's crates (L6410). But BD-403 is `fchem-durability` (L14183) and its Done-when requires "friction offered as tack refuses (`FCHEM-GYM-TACK-BY-FRICTION`)". The plan contradicts itself. |
| cc_p1 Q#30 (L660) | claude-only | BD-403: the shelving record's re-open trigger is unnamed. Default: G-DUR-61 arms (a), (b), (d), (e) recorded green (BD-403.10). | **Plan defect → PRP-039** | Merge with cc_p1 Q#21. BD-403.10 keeps its default, which PRP-039's rule then cites. |
| cc_p1 Q#31 (L662) | claude-only | BD-354: §9.8 names no planted defect for GF-53 arms (b) and (c). Default: (b) an unbooked wipe removal; (c) [U] a repartition that does not return to equilibrium (.06). | **Plan defect → PRP-042** (arm b **Resolved**) | Arm (b) is resolved by D1: PD-625 "unbooked wipe mass on G-DUR-50 arm (b)" (L16985; §50.2 L12325), which BD-354.06 now cites. Arm (c) still has no PD: BD-354.06 item 4 has "(c)'s planted non-returning repartition ([U]) fails". |
| cc_p1 Q#32 (L664) | claude-only | BD-404: arm (a) needs a common readout giving different predictions, with no admitted card. Default: a frozen fixture-only structural-relaxation card, never admitted, `Estimated` (BD-404.08). | **Default confirmed** | G-DUR-60 (a) (L2050) runs on "frozen planted worlds". A fixture-only card in a planted world admits nothing and emits only `Estimated`. |
| cc_p1 Q#33 (L667) | claude-only | BD-404: no code for a missing slot, a transfer across a different known history, an unkeyed Tg, or erasure past the degradation threshold. Default: `-STRUCTURAL-STATE-UNKNOWN` for the first two; refuse before evaluation for the last two. | **Default confirmed** | App. K L17083: "A readout or card transfer depends on an Unknown structural slot". §9.3.1 L1797-1800 says the slot is "measured, computed by an admitted … card …, or `Unknown`". The last two are pre-evaluation input refusals (D1 lead ruling Q-4 precedent). |
| cc_p1 Q#34 (L671) | claude-only | BD-404: the shelving record's re-open trigger is unnamed. Default: G-DUR-60 arm (a) recorded green (BD-404.10). | **Plan defect → PRP-039** | Merge with cc_p1 Q#21. |
| cc_p1 Q#35 (L673) | claude-only | BD-174: §54.0 rule 7's "registered decision policy" is not stated for KILL-RUNG-02. Default: `Stop` on all-atom MD when it fires, `Continue` when not (BD-174.06). | **Plan defect → PRP-044** | §54.0 rule 7 L12986-12987: action "chosen by the registered decision policy". No kill registers one. Six beads chose differently: BD-176.08 and BD-177.06 leave the action to an unregistered policy, and BD-166.05 and BD-171.07 refuse an empty action. |
| cc_p1 Q#36 (L676) | claude-only | BD-173: does a `Pending` quarter extend, reset or keep the KILL-WK-02 streak? Default: it keeps it, and is never `PASS`. | **Default confirmed** | §51.1 L12466: "a quarter with no admitted worker under KILL-WK-03 records no measurement and neither extends nor resets the streak". |
| cc_p1 Q#37 (L678) | claude-only | BD-173: which disposition does "no admitted worker, no RECONV measurement" carry? Default: `OperationallyBlocked`, or `Unavailable` on KILL-WK-03's no-qualified-host branch. | **Default confirmed** | §43.4 L10325-10326: with no qualified host, "G-WK-01 is then `Unavailable`, never `MEASURED-MISS`". §54.0 rule 7 lists `OperationallyBlocked` as an unmeasured disposition. |
| cc_p1 Q#38 (L680) | claude-only | BD-173: what date anchors the 30-day `fs-material` churn window? Default: the pinned FrankenSim rev's commit date, stored in the record. | **Default confirmed** | G-WK-02 L10312 and L12190 say "fs-material churn below 50 commits per 30 days (unvalidated starting value)", with no anchor. A pinned anchor is reproducible. |
| cc_p1 Q#39 (L682) | claude-only | BD-176.02: item 1 has the old INV-GYM-01 gloss. Default: the appended item governs. | **Default confirmed** | Live item 4 supersedes it, quoting INV-GYM-01 as at L4745. |
| cc_p1 Q#40 (L683) | claude-only | BD-178.07: item 1 says "slope 2.0 ± 0.2" for CG1-06. Default: the superseding item governs. | **Default confirmed** | CG1-06 L11600: "slope 2 until the roundoff floor". Live item 4 supersedes item 1, with the band from `fchem-gate-tolerances.toml` (INV-VV-02). |
| cc_p1 Q#41 (L685) | claude-only | BD-184: no bead attaches the six-field contract to `FCHEM-PROT-NO-ADMITTED-RUNG`. Default: BD-184.09 checks it and fails closed. | **Default confirmed** | BD-184.09 quotes the plan ("… which carries the same contract"). No other bead owns the check, and putting it at the G-GYM-102 level-1 arm is fail-closed. |
| cc_p1 Q#42 (L687) | claude-only | BD-301.02: item 1 credits `A03` to UA-40. Default: the superseding item governs. | **Default confirmed** | App. F L15125-15126: UA-40 "R3X review, S01"; UA-41 "R3X review, S01, A03". Live item 4 matches. |
| cc_p1 Q#43 (L689) | claude-only | BD-306: items log `policy` as the decision-function digest. Default: the superseding items govern (digest in `inputs`, `policy` null). | **Plan defect → PRP-040** | The default is right in substance: §7.2 A10 L1380, the `policy` field is the "receipt's policy fingerprint". But §56.0 L13641 leaves the value "illustrative" (`"policy":"v1"`), which caused round 3's divergent wording and the [U]s still in FW-26.01/.02/.03/.05, FW-29.03 and BD-608.03. Live BD-306.03 item 5 and BD-306.09 item 5 supersede. |
| cc_p1 Q#44 (L691) | claude-only | BD-302: §20A.3 caps the integrator at 64 lumped states with no code. Default: refused before any step, no `ProcessPrediction`, code [U]. | **Default confirmed** | §20A.3 L4297 ("at most 64 lumped states") is a design bound, not a named refusal. An internal capacity error before any step is fail-closed. |
| cc_p1 Q#45 (L693) | claude-only | BD-305.06: item 3 glosses INV-WEDGE-03 as "fresh receipt on every merge". Default: the superseding item governs. | **Default confirmed** | INV-WEDGE-03 L8317 is the "Outcome ratchet, scoped to an unchanged evidence context". Live item 4 supersedes. |
| cc_p1 Q#46 (L695) | claude-only | BD-303.01: item 1 has `n_CO2_gen = n_H2O_0·X_W`. Default: the superseding item governs (CO₂ = water reacted). | **Default confirmed** | §20A.2 L4269: X_W is "NCO consumed by … water". L4271 says CO₂ is "stoichiometric from X_W", so 1 mol CO₂ per mol water. Live item 4 supersedes. |
| cc_p1 Q#47 (L697) | claude-only | BD-307.07: item 3 logs `policy` as the decision-function digest. Default: the superseding item governs. | **Plan defect → PRP-040** | Merge with cc_p1 Q#43. Live item 4 supersedes. |
| cc_p1 Q#48 (L699) | claude-only | BD-307: the refusals in .01, .06 and .07 map to no §29.6 code. Default: no code minted; the cluster or observable is recorded ineligible or unscored, [U]. | **Default confirmed** | §20A.6 L4453-4456: the consequence is that the cluster is "ineligible for arm (r)" or the analysis is "recorded unmeasured", not a typed refusal. |
| cc_p1 Q#49 (L703) | claude-only | BD-304.04: item 3 needs a `WaterView` round trip, which needs BD-354 (not an ancestor). Default: the emitter-side item governs, and the view half stays with BD-354. | **Default confirmed** | The graph shows BD-354 is neither an ancestor nor a descendant of BD-304. BD-354's row L14182 owns "`CoatingState.water` a view of the inventory's water entry". Live item 4 supersedes. |
| cc_p1 Q#50 (L706) | claude-only | BD-309.05: item 3 logs `policy` with no value. Default: `policy` null, selection-policy digest in `inputs`. | **Plan defect → PRP-040** | Merge with cc_p1 Q#43. Live item 4 supersedes. |
| cc_p1 Q#51 (L708) | claude-only | BD-309: the .03 digest-mismatch, .07 second-reveal and .08 seal-before-arms refusals map to no code. Default: none minted; reported with evidence, design unsealed, score zero, [U]. | **Default confirmed** | These are design-freeze validation outcomes (BD-309 row L14205), and §20A.6's consequence is ineligibility. BD-309.07 records a zero score and BD-309.08 refuses the seal, both fail-closed. |
| cc_p1 Q#52 (L711) | claude-only | BD-311: items put the PD id in `refusal`. Default: the superseding items govern (defect in `outcome`, `refusal` null). | **Default confirmed** | §56.0 L13646: `refusal` holds an FCHEM code or null, and a PD id is not a refusal. Live BD-311.04 item 4 and BD-311.10 item 4 supersede. |
| cc_p6 Q#1 (L446) | claude-only | BD-165: DR-X2-07 (the Prony reference "cannot serve as a TTS anchor") names no code. Default: `FCHEM-DATA-AXES-MISSING`, [U] (BD-165.04). | **Default confirmed** | L8039: the reference has "`source_test_temperature_known 0`". §30.5 lists `temperature` as a mandatory axis of `storage_modulus`/`loss_modulus`, and App. K L17053 reads "Card missing its endpoint's mandatory axes". `-TTS-INVALID` (L17200) covers data that are not thermorheologically simple, a different condition. |
| cc_p6 Q#2 (L449) | claude-only | BD-302/303/304: round 3 wrote `policy` as "the policy version in force". Default: the fingerprint-or-null reading in all 27 children, each with a superseding item. | **Plan defect → PRP-040** | Merge with cc_p1 Q#43. The superseding items are live (e.g. BD-303.01 item 5, BD-304.04 item 5). |
| cc_p6 Q#3 (L453) | claude-only | BD-188.01: does BD-188 extend BD-119's bonded types or add its own? Default: extend them, with a bit-identical UA-chain regression test. | **Default confirmed** | BD-188 row L14187: "All-atom extension of the `probes/w7-md-pilot/` engine". BD-119 L14015: "general all-atom bonded terms … stay in BD-188" (D1P-026). BD-119 is an ancestor of BD-188. |
| cc_p8 Q#1 (L636) | claude-only | BD-460/458/158/456: no seed, case count or generator for property tests. Default: a seeded generator, seed in `inputs`, case count stated, [U], and a failing case prints its seed. Should §56.0 say so? | **Plan defect → PRP-045** | §56.0 rule 3 L13623-13624 asks for "a property or metamorphic test" with no sizing rule. The same [U] recurs in the BD-308 precedent and BD-309.07 ("case count [U]"). |
| cc_p8 Q#2 (L641) | claude-only | BD-155: rule 7's three fields for `PASS` and `UNMEASURED-KILLED`. Default: `Inconclusive` unless a registered rule supports another; action from the registered policy; PASS `CriterionMet`. | **Plan defect → PRP-044** (fields confirmed) | Disposition and conclusion follow §54.0 rule 7 L12971-12985 ("`Inconclusive` (the default)"). The action half has no registered policy, which is PRP-044. |
| cc_p8 Q#3 (L647) | claude-only | BD-157.06: item 1's lead-in "all refuse `[850]`" clashes with cases 5 and 6. Default: an appended R5 item supersedes the lead-in. | **Resolved** | Settled by R2_PROPOSALS_FIX3_cod_v4.md §"BD-157.06 item 1" (commit 47ce5b8). Live item 1 now reads "Planted cases (1)–(4) refuse … [850] … Cases (5) and (6) refuse with their own codes". |
| cc_p8 Q#4 (L651) | claude-only | BD-161/165/457: parents' `CONTRACT.md` conformance entries are unspecified. Default: gate and rule ids with planted defects and test names, written by the child that runs them, read back by a test. | **Plan defect → PRP-046** | §48.2 L11544: "Gates live in the crate under test (`tests/` plus the `CONTRACT.md` conformance list)", with no entry content. `check-contracts` checks headings (L11248), not entries. |
| cc_p8 Q#5 (L659) | claude-only | BD-166: KILL-DUR-01's rows do not say which zero-eligible case fires, and no policy picks its action. Default: a completed search with zero eligible datasets fires `UNMEASURED-KILLED` (`Unavailable`), kept apart from a search never run; an empty action is refused. | **Plan defect → PRP-044** (basis confirmed) | §51.0 L12441-12443 requires zero-eligible cases to be "recorded apart". KILL-DUR-01's trigger (L12501, "No partner, owner lab or public dataset") is itself the zero-eligible case, so the basis default holds. The action half is PRP-044. |
| cc_p8 Q#6 (L665) | claude-only | BD-167: the evidence gives no gate-to-crate map for G-DATA-10/11. Default: G-DATA-10 in `fchem-gym`, G-DATA-11 in `fchem-protocol`, each read back. | **Default confirmed** | §50.1 gives "§35" as the owner of both (no crate). The Shadow backend is `fchem-gym` and the shared extractor `fchem-protocol` (§35.2), which matches §48.2's "crate under test". |
| cc_p8 Q#7 (L668) | claude-only | BD-171: KILL-WEDGE-12 names no field separating zero pairs from missing evidence, and no action for PASS. Default: `basis` `zero-eligible`/`missing-evidence`; `Stop` on fire, `Continue` on PASS. | **Plan defect → PRP-044** (basis confirmed) | §51.1 L12518 names "Zero eligible … pairs" as a trigger, and §51.0 L12441 says "recorded apart", so the `basis` field implements that. The PASS action is PRP-044. |
| cc_p8 Q#8 (L674) | claude-only | BD-353: G-RUNG-51/52 also list `fchem-claim` and `fchem-rung-network`, but the evidence names `fchem-rung-meso` only. Default: entries in `fchem-rung-meso/CONTRACT.md` alone. | **Default confirmed** | §48.2 L11544 puts gates "in the crate under test", and the GF-51/52 fixtures run in `fchem-rung-meso` (BD-353 row). PRP-046 states the entry rule (the bead that runs the arm writes it). |
| cc_p8 Q#9 (L679) | claude-only | BD-176: §37.5 row 5 does not list which G-GYM-13 cases the month-12 battery reruns. Default: all three G-GYM-13 cases plus the over-envelope case (BD-176.05). | **Default confirmed** | §37.5 L8381+ row 5: "catches 100% of planted gaming candidates", with no list given. G-GYM-13 L12312 gives the three cases. Including them is the stricter reading. |
| cc_p8 Q#10 (L685) | claude-only | BD-184: J-C's `thermal_impedance` axes are not in §30.5. Default: the axes J-C declares (`contact_pressure`, `thickness`) are mandatory for lint, and the query check refuses `-ID-MISSING-AXIS`. | **Default confirmed** | §37.6 step 3 L8469: "new keys such as `thermal_impedance` with `contact_pressure` and `thickness` axes are data … A query that omits a declared axis is refused". |
| cc_p8 Q#11 (L690) | claude-only | BD-176/BD-177: no decision policy for KILL-GYM-07/-06. Default: `CriterionNotMet`, `Inconclusive`, the action the registered policy chooses, and the fallback recorded beside it. | **Plan defect → PRP-044** | Merge with cc_p1 Q#35. With no registered policy, BD-176.08 and BD-177.06 have no action to write, while BD-166.05 refuses a record with the action empty. |
| cc_p8 Q#12 (L696) | claude-only | BD-302/303: G-RUNG-41's conformance entry is split per child. Is that the intended form? Default: each child that runs an arm adds its own line, read back by `check-contracts`. | **Plan defect → PRP-046** | Merge with cc_p8 Q#4. |
| cc_p8 Q#13 (L704) | claude-only | BD-302.08/.10, BD-303.02-.04: no form for a conformance entry. Default: [U], one line per arm (gate id, PD, tests); a missing test fails `check-contracts`. | **Plan defect → PRP-046** | Merge with cc_p8 Q#4. Note: making `check-contracts` refuse such an entry goes beyond L11248's check scope. PRP-046 leaves it to the bead's own read-back test. |
| cc_p8 Q#14 (L707) | claude-only | BD-307: eligibility leaves fewer than G-RUNG-40's 5 clusters. Which `UNMEASURED-KILLED` disposition applies? Default: `Underpowered` ([U], BD-307.07); `Unavailable` for none. | **Plan defect → PRP-026** | The consolidator's PRP-026 (§20A.6 L4453-4454, "recorded unmeasured"). Its proposed text is this default. |
| cc_p8 Q#15 (L710) | claude-only | BD-307: no record field carries the SRP fit's cluster provenance. Default: an SRP fit that consumed a held-out cluster refuses `FCHEM-DATA-CIRCULAR-TARGET` (`TrainTestLeakage`); unscored without provenance. | **Default confirmed** | §20A.6 L4442: fits are made "on discovery clusters disjoint from the holdout". L4399-4400 already uses `FCHEM-DATA-CIRCULAR-TARGET` `TrainTestLeakage` for a baseline "fitted on held-out clusters". The same code applies. |
| cc_p8 Q#16 (L714) | claude-only | BD-311: no schema names for the scorecards. Default: [U], declared once in the `xtask scorecards` output schema. | **Default confirmed** | BD-311 row L14207 makes `xtask scorecards` the emitter, and §56.0 L13641 has BD-018 fix only the log-line field names. One declaration point, read by every sibling, is fail-safe. |
| cc_p8 Q#17 (L718) | claude-only | BD-308: its children add public operations but the row names no determinism rows. Default: none added. | **Overturned** | CG5-01 L11663 (M0, every crate): "a crate's `CONTRACT.md` lists each operation's properties". BD-604 L13912 (an ancestor of BD-308): each is "declared per public operation … and `check-contracts` reads them". **Fix:** the BD-308 children that add public operations (`CandidateDesign.architecture`, the layer/interface/geometry records, `SlotSemantics::Tensor`) add their §45.5 rows to `fchem-formulation/CONTRACT.md` and `fchem-claim/CONTRACT.md` `## Determinism class`, read back by test. Appended acceptance items. No plan change. |
| cc_p8 Q#18 (L721) | claude-only | BD-004: §41.5 defines `deps_clone_blake3` for `.deps/` only; the five sibling clones have no encoding. Default: the same recorded command and encoding (BD-004.03). | **Plan defect → PRP-027** | The consolidator's PRP-027. §41.5 L9588: "`deps_clone_blake3` … of the `.deps/` clone". The default is fail-safe until PRP-027 lands. |
| cc_p8 Q#19 (L726) | claude-only | BD-020: does xtask run BD-004's recorded command or reimplement the encoding? Default: test whichever path xtask runs against the a/bc–ab/c fixtures and BD-004's lock value. | **Default confirmed** | §41.5 (via cc_f5 and cod_f3 M2): "every recomputing check (BD-020, BD-605) use this one encoding", so either path qualifies if the digests agree. The default tests exactly that. |
| cc_p8 Q#20 (L731) | claude-only | BD-152.07: §23.3's "partition from δ without a declared model" has no code. Default: BD-152.07 asserts none; the code would come from the plan or BD-144. | **Overturned** | App. K L17175: `FCHEM-PROT-PARTITION-UNMEASURED` is "Partition coefficient requested with no measurement under OPEN-RUNG-07's default", and L4009 reads "partition coefficients from measurement or refused". PROT codes are raised by `fchem-protocol` (§29.6 L6421; `fchem-thermo-bridge` is listed in addition), and BD-141, which generates the codes, is an ancestor of BD-152. **Fix:** BD-152.07 asserts that code for the δ-partition refusal (appended item). The plan cell's wording is in PRP-047 edit (4). |
| cc_p8 Q#21 (L736) | claude-only | BD-036: what does a claim-free event put in `policy`? Default: null (§7.2 A10), in all 17 children; [U] still in BD-608.03, FW-26.*, FW-29.03. | **Plan defect → PRP-040** | Merge with cc_p1 Q#43. Live br confirms the [U]s in BD-608.03, FW-26.01/.02/.03/.05 and FW-29.03. |
| cc_p8 Q#22 (L739) | claude-only | BD-130: `recharge` keeps its card-boundary `-SUPERCOOL-UNMODELLED`, not stage 5's `-WK-NOT-ADMITTED`. Default: the exception is stated and tested in .02 and .07. | **Default confirmed** | D1_LEAD_RULINGS Q-08: "the same code in every form, raised at the card boundary". §29.6 L8823. Live BD-130.02 L44/L72 and BD-130.07 carry it. |
| cc_p8 Q#23 (L743) | claude-only | BD-154: an unsourced NULL-R rule is "not admitted" with no code. Default: `refusal` null, the line names OPEN-GYM-11, no code invented. | **Default confirmed** | §25.5 L5225 and OPEN-GYM-11 L12780: "An unsourced rule is not admitted", a pack-admission outcome. No §29.6 code fits, and D1 ruling Q-4 is the precedent. |
| cc_p8 Q#24 (L746) | claude-only | BD-500/159/160/503/168: INV-VV-80 needs a `GateKind` per gate, and no §50 row states one. Default: each gate child declares a [U] kind from its pass rule, with a read-back test. | **Plan defect → PRP-048** | §48.2 L11520-11529 maps pass rules to kinds. BD-505 (an ancestor of all five, per the graph) delivers "`GateKind` on every register gate" (L13984; BD-505.01: "every row has exactly one kind"). So a child that re-declares the kind duplicates BD-505's declaration, and the plan does not say who declares. |
| cc_p8 Q#25 (L751) | claude-only | BD-159: the container body omits `FCHEM-CLM-ANOMALY-OPEN`. Default: left as is. | **Default confirmed** | The code exists (L17309, D1 no. 953), and the children name it. A body that omits the code is not wrong, and polishing does not edit container bodies. |
| cc_p8 Q#26 (L754) | claude-only | BD-352.01: a ψ_mix from neither the bridge nor a measured card. Is `FCHEM-PROT-FH-NO-BRIDGE` the code? Default: code [U], a typed provider-admission error. | **Plan defect → PRP-047** | §16.7 L3396 reads "no local absolute FH solve", and BD-352's row L14181 allows "ψ_mix (through `fchem-thermo-bridge` or a measured card)". `-FH-NO-BRIDGE` (L17174) covers only a "Flory–Huggins fit", with PROT raisers, while BD-352 is `fchem-rung-meso`. The refusal has no code. |
| cc_p8 Q#27 (L758) | claude-only | BD-310: may lane records be written during a month-6 KILL-VV-01/-WEDGE-06 freeze? Default: they wait until the ratio holds, then the frozen interval is recorded un-entered (BD-310.02). | **Default confirmed** | Both §40.2 L9376 and §54.10 L13191 now read "Freeze new crates, new rows and all [F]/[M] lanes; work only wedge rows until the ratio holds". Lane records are not wedge rows. PRP-036's text is already live (83f6da9). |
| cc_p8 Q#28 (L763) | claude-only | BD-310.02 follows cod_f3's uncommitted H1 edit ("[F]/[M]" in §54.10). Default: follow the live text; drop the clause if the edit does not land. | **Resolved** | The edit landed in 83f6da9 (cod_f3): `git log -S` finds both the §54.10 "[F]/[M]" text and §40.2's "or". The clause in BD-310.02 stands. |
| cc_p8 Q#29 (L766) | claude-only | BD-309: G-GYM-40 declares no `GateKind`, and BD-309 registers no `GateId` for its design-freeze arms. Default: BD-309.08 lists the arms without a kind; the scored arms declare one at M3/M4. | **Plan defect → PRP-048** | Merge with cc_p8 Q#24. |
| cc_p8 Q#30 (L769) | claude-only | BD-175: which manifest carries the M5/M6 kill list under the OPEN-OWN-08 24-month cap? Default (BD-175.07, [U]): BD-143's branch manifest, else every module kill after month 24; FW-10.10 writes the entries. | **Plan defect → PRP-031** | The consolidator's PRP-031 (§56.7 item 5 names no writer for a horizon branch). The default stands until then; PRP-031 names BD-139, the selecting bead, not BD-143, so BD-175.07 then reads BD-139's manifest. |

The lane notes in cc_p8 L776-L782 are corrections to its own lane lines (the BD-307 §54.10 location, the BD-310.02 quote, the
two BD-175.07 items). They hold no question and need no row.

### 2.2 Lanes 1–2 and the forward epics: cc_p2, cc_p3, cc_p5, agy_p1, agy_p2, cc_p4, cc_p7, cc_p9 (72 rows)

| Ref | Family | Question & default in force | Verdict | Verification / fix |
|---|---|---|---|---|
| cc_p2 Q#1 (L372) | claude-only | 18 children's item 1 (BD-192.03: item 7 quote) log the parent's ref as `bead`. Default: the appended superseding item governs. | **Default confirmed** | Live br: all 18 carry an appended item setting `bead` to the child's own ref (BD-600.12…BD-069.03 item 4/5; BD-192.03 item 6; BD-064.08 item 4). BD-601.13 names no old value. No plan text involved. |
| cc_p2 Q#2 (L380) | claude-only | BD-192: what counts as a "sibling shim" bead (F4, RISK-04). Default: a bead adapting to, working around or patching a sibling's API, lock or toolchain, listed with its basis; unclassifiable counts as a shim. | **Default confirmed** | Plan has no definition: F4 L12603 "> 20% of month 1–2 beads are sibling shims"; RISK-04 L12618. Counting the unclassifiable as shims can only fire the signal earlier (fail-closed). BD-192.02 item carries the share. |
| cc_p2 Q#3 (L383) | claude-only | BD-192: F4 reads weeks 2–4 but no bead takes week-3/4 readings. Default: BD-192 takes week 2; later readings fall to BD-069's monthly re-checks. | **Default confirmed** | The kill schedule is §51.1 L12481 "Week 2, then monthly" and §54.12 L13253 "Week 2, then monthly \| KILL-WEDGE-01 \| BD-192, BD-069"; F4 is the pre-mortem signal window, not a decision date. BD-192 row L13931 "the monthly re-checks continue on BD-069's M0 measurement". |
| cc_p3 Q#1 (L163) | claude-only | BD-095: what a `Refused` protocol run emits (§22.1). Default: its `RunReceipt` only, never a `VirtualObservation`. | **Default confirmed** | §22.1 L4634 "emits one observation record and one `RunReceipt`" reads per executed run; L4699 "Run completion is separate from verdicts", `RunOutcome::Refused{code}` L4702 carries no shape to observe. Emitting an observation for a refused run would fabricate a value. BD-095.05 states it. |
| cc_p3 Q#2 (L165) | claude-only | BD-147: G-DUR-02 gives no seed count. Default (BD-147.11 [U]): CGR-80's worked counts, 500 honest seeds ≤ 11 failures at 0.01 and 200 seeds ≥ 170 detections at 0.90. | **Overturned** | The detector's registered false-positive target is ≤ 5 %, not 0.01: §37.5 row 2 L8428 and G-WEDGE-03 L12394 ("≥ 90% power and ≤ 5% false positives (G-DUR-02 arm (b))"), §56.6 row 5 L14230. CGR-80 L11539–11541 gives that arm's count: ≤ 18 of 200 or ≤ 38 of 500. At ≤ 11/500 an honest 3 %-FPR detector fails (draw-level anti-pattern, L11910), and FW-05.01 item 4 registers ≤ 38/500 for the same detector. Fix: BD-147.11 body [U] and a superseding item: arm (b) detection ≥ 170 of 200 at power 0.90; the honest one-channel arm (c) at the ≤ 0.05 count (default ≤ 38 of 500, as FW-05.01); arm (a) reported with its exact binomial interval. Touches BD-147.11 only. |
| cc_p3 note (L166) | claude-only | BD-122, BD-610, BD-124, BD-126, BD-453, BD-559: `bead` moved to the child's own ref; no acceptance item named the old value. | **Default confirmed** | Scan of every acceptance item in these six families finds no `bead` = parent ref. No question; recorded for accounting. |
| cc_p5 Q#1 (L420) | claude-only | BD-034.01 item 1 reads `SO42-` and `[Cu(NH3)4]2+` chemically. Default: appended item 5 governs (grammar-literal parses; sulfate(2-) is `SO4-2`). | **Default confirmed** | §13.2 L2829–2834: `part := group+ charge?`, `charge := ("+" \| "-") digits?`, so `SO42-` is S 1, O 42, charge −1 and `[Cu(NH3)4]2+` is the group twice, charge +1. BD-034.01 item 5 states exactly that. The wording proposal is PRP-010. |
| cc_p5 Q#2 (L423) | claude-only | BD-550: §33.7's `RightsRecord` has no rationale field, yet §47.3 refuses a produced record's attestation without author, reviewer and rationale. Default: the shape gains a non-blank `rationale` beside `signed_by`. | **Plan defect → PRP-049** | §33.7 L7618 `evidence: Vec<ContentHash>, signed_by: [CuratorId; 2] }`; §47.3 L11204–11206 "the attestation is an immutable content-addressed record carrying author, reviewer and rationale, refused without them (§30.8)". The bead now adds a field to a verbatim plan struct, so the plan must carry it. No earlier ruling (no D1/R2 entry on it). |
| cc_p5 Q#3 (L426) | claude-only | BD-075.05 item 1 "KILL-ID-01 (re-key invertible)". Default: superseding item 4 governs ("fires if the re-key is not invertible, §54.2"). | **Overturned** (in part) | The direction is right, but item 4 narrows the trigger: §51.1 L12500 and §8.7 L1714 fire KILL-ID-01 when "a re-key is not invertible, or creates an anchor from a method-unstated row"; §54.2 L13043's "(re-key not invertible)" is a short form. Fix: append to BD-075.05 an item superseding item 4's trigger with §51.1's two arms (G-ID-02's zero-anchors arm, BD-055). Plan edit: PRP-053 (§54.2's short form, the source of the narrowing). |
| cc_p5 Q#4 (L428) | claude-only | 17 children of round 3's stale `bead` question. Default: appended items govern. | **Default confirmed** | Merge: same as cc_p2 Q#1. |
| agy_p1 Q#1 (L357) | gemini-only | 12 children with post-D1P superseding items (BD-033/037/040/042 .04/.05 `check-substrate`; BD-064.06; BD-071.05; BD-074.06; BD-081.18). Default: each appended item governs. | **Default confirmed** | All 12 items are live. §56.0 rule 2 L13622: `check-substrate` "enforced at BD-019 and CI/phase exits, never as an ancestor wait". Plan rows: BD-064 L13920 deps include BD-059 (D1P-020); BD-074 L13930 includes BD-064 (D1P-021); BD-071 L13927 lacks BD-054 (D1P-022); BD-081 is an ancestor of BD-607 (graph). |
| agy_p1 Q#2 (L371) | gemini-only | BD-551.06 item 1 `crate fchem-elements/fchem-admit`. Default: appended item (one crate per JSON line) governs. | **Default confirmed** | BD-551.06 item 4 is live and matches Design step 3 and §56.0's one-`crate` log field. |
| agy_p1 Q#3 (L374) | gemini-only | Standing R4 questions: BD-034.01, BD-550.01, BD-075.05. Default: the appended items govern. | **Merge** (multi-family) | Same as cc_p5 Q#1 (Default confirmed), Q#2 (Plan defect → PRP-049) and Q#3 (Overturned in part). |
| agy_p1 Q#4 (L377) | gemini-only | Standing 17 `bead` children plus BD-192's RISK-04 questions. Default: the appended items and R3's defaults govern. | **Merge** (multi-family) | Same as cc_p2 Q#1–Q#3 (all Default confirmed). |
| agy_p2 Q#1 (L117) | gemini-only | Two 0-byte untracked root files, `BD-111.05` and `BD-119.02`, made by a scratch mistake. Default: kept in place until the owner authorizes removal. | **Default confirmed** | RULE 1 (AGENTS.md): no deletion without the owner's express permission. git status still lists both untracked. Not a plan matter; the owner decides. |
| cc_p4 Q#1 (L475) | claude-only | FW-14.01's ruled edge to FW-12.08 against D1P-049 (row 14 Opens-on still "G-WEDGE-05"). Default: the edge stands until D1P-049 lands. | **Resolved** | D1P-049 is in the plan: row 14 L14239 Opens-on names "G-DUR-80 green … M5 DUR2/DUR3 checkpoint series under way" with no G-WEDGE-05. Live FW-14.01 depends on FW-12.04 only and is retitled (cc_f5 under cod_v2 H3, 98e7921; cc_p7 "[B-2]"). |
| cc_p4 Q#2 (L482) | claude-only | Whole-epic edges (FW-24.01, .03, .04–.07, .10, .11, .12; FW-32.01). Default: they stand. | **Default confirmed** | Live br still has them. A containment-expanded walk finds no self-wait or wait on FW-24/FW-32 from them; waiting longer is fail-closed. cc_p7 L264 and cc_p9 L436 kept the same default. |
| cc_p4 Q#3 (L487) | claude-only | FW-10.07 → FW-44.07 (D1P-063 "add polishing cross-reference"). Default: no edge; adopt FW-44.07's format by citation; never wait. | **Default confirmed** | D1_PROPOSALS L972 asks for a cross-reference, not an edge. FW-44 opens on "BD-610's dependency query; FD-09 admitted" and may never open; row 10 L14235 now reads "exported via row 44's replay capsules when available". FW-10.07 item 4 and body follow. |
| cc_p4 Q#4 (L492) | claude-only | 62 over-width lines in text the D1 integration added. Default: left to that integration. | **Resolved** | cc_p7 rewrapped them (ROUND_4_cc_p7 L17, 3f46a99). Live scan: 0 prose lines over 118 in any FW child. |
| cc_p4 Q#5 (L495) | claude-only | FW-01.09's title calls CG2-08 "the G-RUNG-05 arm". Default: the body governs; polishing changes no title. | **Default confirmed** (title → PRP-050) | §50.2 G-RUNG-05 L12298 members are CG1-05, CG2-03…05, CG3-03, CG2-60, -61, CG3-60, -61; CG2-08 L11618 is a separate M3 tier gate (§48.14 L11883). The live title is still wrong; the lead's title change is PRP-050. |
| cc_p4 Q#6 (L498) | claude-only | FW-14.03 and FW-14.05 consume each other's records with no edge. Default: concurrent; FW-14.06 joins them. | **Default confirmed** | Row 14 L14239: prognoses are "sealed before each checkpoint" and anchors sit on reserved lots; neither needs the other to start. Live: .03 ← .02, .05 ← .01, .06 ← .03, .04, .05. |
| cc_p4 Q#7 (L501) | claude-only | FW-16.06's dissipation fixture was "listed as a proposal" and was not. Default: the [U] fixture stands; P-L2-1 is the proposal. | **Resolved** | D1P-051 minted PD-622: §50.2 G-RUNG-50 L12321 "dissipation ≥ 0 once transport is coupled (PD-622 negative-dissipation / leaked-mass transport mutant fails; beads D1)"; App. K L16982. FW-16.06 item 4 names PD-622 in both forms. So PRP-005 is Resolved (see Notes). |
| cc_p4 Q#8 (L503) | claude-only | FW-19.08: no planted defect for G-RUNG-491's M3 arm. Default: the uniform-profile provider, [U]; appended item governs. | **Plan defect → PRP-006** | §50.2 G-RUNG-491 L12360 names no M3-arm planted defect. FW-19.08 item 4 carries the [U] fixture. |
| cc_p4 Q#9 (L505) | claude-only | FW-20.06 item 1 omits `OperationallyBlocked`. Default: appended item 4 governs. | **Resolved** | Live FW-20.06 item 1 now lists all four unmeasured dispositions (rewritten in place by cc_f5, 98e7921; checked by cc_p9 L276). Matches §54.0 rule 7 L12977–12979. |
| cc_p4 Q#10 (L508) | claude-only | FW-34.07: no comparator for KILL-RUNG-495's transfer edge. Default: G-RUNG-40's transfer arm on the same held-out clusters, sealed; unset counts as a miss. | **Resolved** | Comparator confirmed: G-RUNG-495 entry L12364 "G-RUNG-40's transfer arm scored"; KILL-RUNG-495 L12544 fallback "Transfer stays G-RUNG-40's transfer arm". "Unset = miss" was wrong (a miss needs a measurement, §54.0 rule 3) and is fixed: cc_f5 #37 (FIX_cc_f5 L1940) and cc_p9 (step 2; FIX2_cc_v5 L299). Live: Pending, then OperationallyBlocked. |
| cc_p4 Q#11 (L511) | claude-only | FW-37.01: refusal for reusing a rate at a different `KineticDynamicsSpec`. Default: `FCHEM-RUNG-RATE-DYNAMICS-UNDECLARED`. | **Plan defect → PRP-051** | INV-RUNG-470 L3948 types three cases, then "A rate is reused only at an equal `KineticDynamicsSpec`" with no code; the §29.6 gloss L6419 and App. K L17261 omit the reuse and biased-clock cases. Every refusal must be typed. The default code is the right family; the plan should say so. |
| cc_p4 Q#12 (L513) | claude-only | FW-37.10: host admitted, G-RUNG-66 passed, no measured in-family rates by the kill date. Default: `UNMEASURED-KILLED`, `Unavailable`, never `MEASURED-MISS`. | **Default confirmed** | KILL-RUNG-151 L12531: "misses measured in-family rates" needs rates; with none there is no measurement (§54.0 rule 3; rule 7 L12975 "`Unavailable` (no eligible data or host)"). FW-37.10 item 4 tests it. |
| cc_p4 Q#13 (L516) | claude-only | FW-46.10: conservation obligations and planted defects for the third-domain package. Default: solvent mass and contact non-penetration; a solvent leak and a penetration as planted defects, [U]. | **Default confirmed** | §37.6 L8517–8518: "a swelling polymer network with coupled transport and contact"; L8510–8511 require "conservation obligations" and "known-answer and planted-defect fixtures". The default names that problem's conserved quantity and constraint. |
| cc_p4 Q#14 (L520) | claude-only | FW-47.03's "10% reserve": 10% of the cap, or 10% added to the estimate? Default: 10% of the RULE 1.1 cap. | **Default confirmed** | python3: 3,240/0.70 = 4,628.6 and 3,240/10 = 324, matching §18.1 L3828 and L3834; 3,600/1.1/0.70 = 4,675 does not. |
| cc_p7 Q#1 (L539) | claude-only | FW-05.01: 200 or 500 seeds for the CGR-80 count. Default: 500 seeds at ≤ 38, registered before any run. | **Default confirmed** | CGR-80 L11539–11541 gives both forms for a ≤ 0.05 false-positive arm; 500/≤ 38 rejects a 0.10-FPR detector (passes it with probability 0.039, against 0.372 at 200). FW-05.01 item 4 (D1P-044). |
| cc_p7 Q#2 (L540) | claude-only | FW-02.02's condensed-phase density method and reference are [U]. Default: frozen in the manifest with the sealed thresholds; no density comparison, no pass. | **Default confirmed** | OPEN-RUNG-02 L12703: thresholds on "partial charges, molecular dipole and condensed-phase density sealed before evaluation"; method and reference unstated. Fail-closed. |
| cc_p7 Q#3 (L542) | claude-only | FW-04.01's cohort size and hypothesis signatures are [U]. Default: sealed per journey before opening; none sealed or below cohort takes the row's typed refusal. | **Default confirmed** | Row 4 L14229 Opens-on "(minimum cohort and hypothesis signatures sealed before opening)" gives no values. FW-04.01 items 4–5 (D1P-043). |
| cc_p7 Q#4 (L544) | claude-only | Row 8's unfunded `NoClaim`/`Unavailable` against rule 7's `NotApplicable`. Default: row 8 governs, never `CriterionMet`. | **Resolved** | Row 8 L14233 Closes-on "unfunded `NoClaim`/`Unavailable`"; rule 7 L12974 keeps `NotApplicable` for arms outside the branch. cc_f5 rewrote FW-08.08 (cod_v2 M3, 98e7921). Live items 1, 2, 5 and 7 separate the per-arm label from the corpus disposition. |
| cc_p7 Q#5 (L547) | claude-only | §50.1 G-ID-07 dropped "permutation-invariant". Default: CG3-01 stays in FW-03.05 as a property the identity partition implies. | **Default confirmed** | PLAN_R7 L12075 had "permutation-invariant canonical SMILES"; live L12198 has iff-equivalence with RDKit's (permutation-invariant) partition, which implies invariance on permuted fixture inputs. CG3-01 L11630 is its own M0 gate. |
| cc_p7 Q#6 (L549) | claude-only | The expired probe slot G-RUNG-08 (FW-07.02) and KILL-WEDGE-07 (FW-06.09) reuse is [U]. Default: no slot free → `UNMEASURED-KILLED` (`OperationallyBlocked`). | **Default confirmed** | G-RUNG-08 L12299 and KILL-WEDGE-07 L12487 both reuse "an expired off-graph probe slot"; a missing slot is an operational block, not "no eligible data or host" (rule 7 L12975). |
| cc_p7 Q#7 (L551) | claude-only | FW-10.10 assembles row 11 with no edge to FW-11.08. Default: no edge; FW-11 "cited when FW-11 closes", never PASS. | **Default confirmed** | Row 11 L14236 closes on "The M4 exit record", which FW-10.10 writes, so an edge would make each wait on the other. FW-11.05/.06 record their kills at the M4 exit; an uncited arm stays non-PASS (rule 7). |
| cc_p7 Q#8 (L553) | claude-only | FW-12.03 under the cap: row 12 opens at M3, but §54.10 covers rows that do not open. Default: no attempt run → `UNMEASURED-KILLED` `Unavailable` at M4; an attempt run keeps its measured outcome. | **Default confirmed** | Row 12 L14237 itself says "under the 24-month cap, KILL-DUR-02 is recorded `UNMEASURED-KILLED` at the M4 exit"; KILL-DUR-02 L12502 date "month 24 under a 24-month cap". The general gap is PRP-052. |
| cc_p7 Q#9 (L556) | claude-only | FW-14.01: amended row 14 asks only that a DUR3 admission be "attempted". Default: a pair whose KILL-DUR-02 fired stays closed. | **Resolved** (overturned) | cod_v3 H2 (RECHECK_cod_v3 L46) overturned it and cod_f3 applied it (83f6da9): live FW-14.01 item 2 opens a pair whose attempt failed, with the DUR3 mapping and decision-grade use barred. |
| cc_p7 Q#10 (L558) | claude-only | FW-10.07: "exported via row 44's replay capsules when available". Default: built from journey receipts' replay handles until FW-44.07's export exists; no FD-09 → no bundle, row 3 red. | **Default confirmed** | Merge: same as cc_p4 Q#3. Row 10 L14235; §37.5 G-WEDGE-04 row 3 fallback `none`. FW-10.07 item 4 and failure table. |
| cc_p7 Q#11 (L562) | claude-only | FW-20.06's month-18 record and the containment opening rule (cod_v2 M8). Default: left as is. | **Resolved** | cc_f5 exempted FW-20.06 (and the minimal not-opened records of .01–.05) from the epic's opening rule (FIX_cc_f5 L1731, 98e7921). Live FW-20 body L26–28. |
| cc_p7 Q#12 (L564) | claude-only | PD-624's mutant form (FW-17.03) and FW-18.03's combination rule. Default: both [U], fail-closed. | **Default confirmed** | PD-624 L16984 gives only "finite-strain provider failing the small-strain GF-03 limit"; G-DUR-50 gives "combined measurement uncertainty sealed before scoring" with no rule. FW-18.03 item 4 seals before scoring, and a late seal leaves the arm unscored. |
| cc_p7 Q#13 (L565) | claude-only | FW-24.10: a transfer arm scored before the M4 exit under the cap. Default: it keeps its measured disposition; only an unscored arm gets the cap record. | **Plan defect → PRP-052** | Merge into cc_p7 Q#16: §54.10 L13194 covers only kills "whose forward row does not open". The default is right (rule 3: never unmeasured when measured). |
| cc_p7 Q#14 (L567) | claude-only | FW-24.13: which arms count as "flagship". Default: every arm in FW-24.03 to .07 run on measured J-A or J-B cards. | **Default confirmed** | Row 24 L14249: "measured cards from MVC-1 or MVC-2 (§56.6 row 8; else flagship arms `Unavailable`)". The flagship demonstrations it names are G-GYM-40 (p), G-GYM-43 (b), X01, X02 and X05 (FW-24.03–.07). A04 (.08), G-ID-40 (.09), A03 transfer (.10), A08 (.11) and A10 synthetic (.12) are not flagship demonstrations. |
| cc_p7 Q#15 (L569) | claude-only | FW-26: does "G-RUNG-07 passed" still bind after amended row 26 dropped "the SR3 row open (BD-120)"? Default: yes, in all six children. | **Overturned** | D1P-058 (accepted) replaced the cell with L14251 "BD-553; `fchem-rung-md` (§56.6 row 1) or the live BD-402-passing probe engine (BD-120; …)". G-RUNG-07 passed binds only on the first disjunct (row 1 opens on "BD-120 (BET-09 passed)"). The probe-engine disjunct needs a live probe whose samplers passed BD-402, not G-RUNG-07. The default restores the cell D1P-058 removed and closes a route the plan opens. Fix: FW-26.01–.06 bodies and a superseding item each, plus the FW-26 Inputs bullet. Opening precondition: BD-553 closed, and either row 1 open or the probe engine live with BD-402-passing samplers. |
| cc_p7 Q#16 (L571) | claude-only | FW-31 and FW-32 open before the M4 exit, which §54.10's cap rule ("whose forward row does not open") does not cover. Default: FW-10.10 records the measured outcome if the measured arm completed; never `MEASURED-MISS` without a measured miss. | **Plan defect → PRP-052** | §54.10 L13194 covers only unopened rows; rows 31–34 can open before M4. The question recurs in cc_p7 Q#13, cc_p9 Q#2 and Q#3. The default is right under rule 3. |
| cc_p7 Q#17 (L574) | claude-only | FW-30.09's title says "recorded Underpowered (Inconclusive)" against the three-way disposition. Default: the body governs. | **Resolved** | cod_f3 retitled it (83f6da9; cc_v6 re-check H3, RECHECK_cc_v6 L65). Live title: "G-RUNG-62 measured equal-G′ discrimination and its scoped disposition". |
| cc_p7 Q#18 (L576) | claude-only | Does amended §18.5's ratio rule bind G-RUNG-64's SR3 sentence? Default (FW-36.08): yes, as [U]. | **Default confirmed** | L3946: "within its declared ratio (sealed per model family before evaluation; default conservative factor [0.5×, 3×] …)" for pathways; the SR3 sentence says only "the estimate brackets the wall time". The same rule is the plan-consistent reading. Fold "within its declared ratio" into the SR3 sentence with PRP-019. |
| cc_p7 Q#19 (L578) | claude-only | G-DUR-61 arm (c)'s pre-fit tolerance form (FW-35.02). Default: a numeric tolerance per reserved observable in a pre-fit declaration, never derived from the fit. | **Default confirmed** | G-DUR-61 L2051 (c) "with tolerance declared and held-out counts reserved by digest before fitting"; §50.2 L12343 same. |
| cc_p7 Q#20 (L580) | claude-only | FW-44.08's independent-branch requalifier: a PD id? Default: an unnumbered [U] case beside PD-633. | **Plan defect → PRP-016** | Merge into PRP-016 (P-R4-7): §50.2 G-GYM-103's PD-633 lists no independent-branch case. |
| cc_p7 Q#21 (L582) | claude-only | FW-46.03: the code for an event without author, reviewer or rationale (§47.3, §30.8 name none). Default: rejected naming the missing field, as FW-46.02 rejects an unregistered event. | **Default confirmed** | §47.3 L11206 "refused without them" names no code. D1_LEAD_RULINGS Q-4 binds: API-level malformed input takes a crate-level typed error, not a §29.6 code (D1_PROPOSALS L1612, Default confirmed). No new plan evidence. |
| cc_p7 Q#22 (L584) | claude-only | FW-47.04: which way G-RUNG-64's ratio runs. Default: estimate ÷ measured within [0.5, 3]. | **Plan defect → PRP-019** | Merge into PRP-019 (P-R4-10). The default is the fail-closed reading: it lets a run take at most 2× its estimate, where measured ÷ estimate would allow 3×. |
| cc_p7 Q#23 (L585) | claude-only | FW-48.04 and .07: when the restart reference kind is declared. Default: with the criterion, before the first attempt. | **Plan defect → PRP-018** | Merge into PRP-018 (P-R4-9). |
| cc_p7 Q#24 (L587) | claude-only | The bead ids of the M3, M5 and M6 exit records (FW-47.05, FW-48.08, FW-49.06). Default: [U], minted at the exit; only M4 has a named writer (FW-10.10). | **Default confirmed** | §56.6 L14212: "Beads for M3 and later are minted at each exit record". Row 10 L14235 names only the M4 writer. |
| cc_p9 Q#1 (L628) | claude-only | Which exit is "the last exit OPEN-OWN-08 sets" while its default governs? Default: the M4 exit (M5 needs a 36-month ruling). | **Default confirmed** | OPEN-OWN-08 L12815 default "No DUR4 claim within the plan", resolution "36 → M5 and M6 run"; §54.7 L13112 "OPEN-OWN-08 must have set 36 months". KILL-RUNG-151 L12531 date. |
| cc_p9 Q#2 (L630) | claude-only | A forward row that opens before the M4 exit under the cap (now KILL-GYM-494, KILL-RUNG-495; FW-33, FW-34). Default: a completed measured arm goes to FW-10.10 with its measured outcome. | **Plan defect → PRP-052** | Merge: same as cc_p7 Q#16. |
| cc_p9 Q#3 (L633) | claude-only | FW-34.01: does a cap-killed G-RUNG-40 transfer arm count as "scored"? Default: no; nothing opens, and FW-34.09 writes KILL-RUNG-495's cap record. | **Default confirmed** | G-RUNG-495 L12364 entry "G-RUNG-40's transfer arm scored"; a §54.10 cap record is `UNMEASURED-KILLED`, so nothing was scored. |
| cc_p9 Q#4 (L635) | claude-only | FW-25's M5/M6 kills under the cap (KILL-GYM-510 multi-task arm; BET-46, -48, -550 falsifiers). Default: FW-10.10's branch manifest decides and enters them; no FW-25 edit. | **Default confirmed** | §54.10 L13194 "the branch manifest, §56.7, lists each applicable one"; the manifest's writer is PRP-031. A removed gate is never PASS (rule 7). |
| cc_p9 Q#5 (L637) | claude-only | KILL-DUR-02's portfolio action under the cap (FW-12.03). Default: `Inconclusive`, action `Stop` for DUR3, §9.8's fallback unchanged ([U]). | **Default confirmed** | KILL-DUR-02 fallback L2045/L12502 "no DUR3 `AccelerationMapping` … DUR2 only where admitted" is a `Stop` on DUR3; rule 7's default conclusion is `Inconclusive`. FW-12.03 item 5 requires both fields. |
| cc_p9 Q#6 (L639) | claude-only | "The cut" in the `Pending`/`OperationallyBlocked` rule (FW-25; FW-30.09–.11). Default: the M4 exit (KILL-RUNG-60's date). | **Overturned** (FW-25 only) | Right for FW-30: KILL-RUNG-60 L12527 "Month 24 (M4 exit)". Wrong for FW-25, whose arms are M5–M6 (row 25 L14250: G-GYM-42 M5, G-GYM-44 M5, G-CLM-40 M5–M6, G-GYM-45 M6 physical). An M4 cut would mark an arm `OperationallyBlocked` before its tranche opens. Fix: FW-25.05, .07 and .11 define the cut as the decision date of the gate the arm feeds (its §51.1 kill date or tranche end), with a superseding item each. Under the cap, PRP-031/PRP-052 govern. |
| cc_p9 Q#7 (L641) | claude-only | Who carries §54.0 rule 5's no-data inventory at the M3, M5 and M6 exits? Default: each row's close-out inventories its outputs; FW-49.05 assembles ([U]); FW-10.10 at M4. | **Default confirmed** | Rule 5 L12941–12943: "Each affected phase exit inventories its own candidate's outputs in that branch". FW-49.05 item 5 carries it (M4 cited from FW-10.10). |
| cc_p9 Q#8 (L644) | claude-only | Refusal code for an undeclared capability operation (FW-17.02, FW-19.02). Default: `FCHEM-WK-UNSUPPORTED-ASSAY` ([U]); `-FRAME-MALFORMED` for an unknown request kind. | **Default confirmed** | App. K L17270 "Assay outside the worker law set"; G-WK-03 L12191; §43.6 operations are `Describe`-declared (L4328, L14244). An undeclared operation is outside the declared set. |
| cc_p9 Q#9 (L646) | claude-only | Which crate emits `FCHEM-CLM-ANOMALY-OPEN` at K-PROMO (FW-10.02, FW-41.02, .03)? Default: K-PROMO refuses with it whenever BD-159.03's query reports an open AN. | **Default confirmed** | §29.6 CLM use row L6416 raises it from "`fchem-vv` with `fchem-claim`"; App. K L17309; INV-CLM-16. The default fixes the behaviour. The children's `crate` field should name the raising pair, not `fchem-admit`. |
| cc_p9 Q#10 (L648) | claude-only | FW-21.03's evolving-viscoelastic refusal (§28A.1 names no code). Default: `FCHEM-GYM-EXTENSION-GAP` ([U]). | **Default confirmed** | §28A.1 L6212: an unjustified operation "refuses `FCHEM-GYM-EXTENSION-GAP` naming the missing field"; L6214–6215 make the exchanged-energy term a required part of an evolving viscoelastic declaration. |
| cc_p9 Q#11 (L649) | claude-only | How FW-24.10's M4 interim transfer record is bound to the M4 exit candidate. Default: bound to the candidate's revision, cited by digest; path [U]. | **Default confirmed** | Row 24 L14249: "G-RUNG-40 transfer arm (scored by the M5 exit …)"; FW-24.13 item 6 "recorded as FW-24.10's interim disposition, never PASS". Digest binding follows §47.6's receipt join. |
| cc_p9 Q#12 (L651) | claude-only | FW-38.11: KILL-GYM-150 when only the tolerance was never registered. Default: `UNMEASURED-KILLED`, `OperationallyBlocked`, virtual mode shelved; never `MEASURED-MISS` or `Continue`. | **Default confirmed** | KILL-GYM-150 L12532 needs "beyond the declared tolerance", so with none declared there is no measured miss. Fallback "Comfort observables stay measured-ingest only"; G-GYM-60 L12351. |
| cc_p9 Q#13 (L654) | claude-only | FW-47.04 arm (c) with fewer than three pathways. Default: one or two `Underpowered`, none `Unavailable`; never PASS. | **Default confirmed** | G-RUNG-64 L3946 "on ≥ 3 measured pathways"; rule 7 L12975 definitions. FW-47.04 item 5. |
| cc_p9 Q#14 (L656) | claude-only | FW-20.07 on a row that never opens (the epic exempts only FW-20.01–.06). Default: FW-20.07 stays under the rule; the epic stays open. | **Default confirmed** | FW-20 body L26–28 exempts the deadline records only. No issue outside FW-20 depends on FW-20 or its children (live scan), so an open epic blocks nothing. §56.6: "Nothing below may start before its opening condition". |
| cc_p9 Q#15 (L658) | claude-only | FW-08.08 item 6's "expiry". Default: the month-24 seal date. | **Default confirmed** | Row 8 L14233 "MVC-2 sealed by month 24"; §54.12 L13267 "Month 24 \| … MVC-2 sealed". No other expiry is defined. FW-08.08 item 7 fails a seal dated after month 24. |
| cc_p9 Q#16 (L659) | claude-only | FW-29.01: a panel short of a §23.3 count. Default: the affected arm is `Underpowered`, never a pass. | **Default confirmed** | FW-29.01 items 1 and 5 (§23.3 PROT-DSC-60; D1P-059): non-conforming panels are ingested and stay ineligible. Rule 7 `Underpowered`. |
| cc_p9 Q#17 (L661) | claude-only | FW-23.02: exclusion rule for a contaminated cluster. Default: excluded and recorded, never silently kept. | **Default confirmed** | Row 23 L14248 (BD-309's sealed held-out set; §20A.6); FW-23.02 items 2 and 4 (EP-24 screen). |
| cc_p9 Q#18 (L663) | claude-only | Acceptance lists rewritten in place by fixers (FW-08.08, FW-10.10, FW-14.01, FW-38.11). Default: left where the plan agrees; superseding items where sentences ran together. | **Default confirmed** | Live FW-14.01 item 4 still reads "…opens the row; Once G-DUR-80 is green…". The meaning is intact, and polishing may not rewrite items. A br wording fix rides with any later FW-14 edit. |
| cc_p9 note (L668) | claude-only | Round 4's Question 9 is overtaken by cod_v3 H2. | **Resolved** | Merge: same as cc_p7 Q#9. |

---

## 3. For Phase B

### 3.1 Give overlapping entries to one integrator

Several entries edit the same plan lines or the same register block. Each group below goes to one integrator, and
its entries are applied in the order listed:

| Group | Plan region (live lines) | Entries |
|---|---|---|
| G1 | §50.2 PD clauses (L12318, L12322, L12325, L12360, L12363); App. K PD rows after L16993; the PD heading L16771 (219 → 224); the Total line L15597 | PRP-006, 008, 016, 041, 042 |
| G2 | §29.6 code-table rows L6419–6421; App. K L17174, L17261 | PRP-043, 047, 051 |
| G3 | §56.7 item 5 (L14296, L14332); §56.5 BD-139 row L14064 | PRP-031, 039 |
| G4 | §56.0 rule 3 and the log-line rule (L13624, L13642) | PRP-040, 045 |
| G5 | §54.2 L13043, §54.6 L13098, §54.9 L13170, §54.10 L13194 | PRP-053, 032, 014, 052 |
| G6 | §56.6 L14214, L14235, L14260 | PRP-028, 038, 015 |
| G7 | §20A L4329, L4453–4454, L4504; §53.1 L12790 | PRP-012, 026 |
| G8 | G-RUNG-62's four restatements (L3606, L3627, L12346, L14255) | PRP-033 |
| G9 | §16.4 L3275, §39.2 L9016–9026, §39.3 L9095–9096, glossary L14511 | PRP-001, 013 |
| G10 | the new edge BD-167 → BD-152 and the §56.1 count L13656 | PRP-023 |

The remaining plan entries touch one line each: PRP-010 (L2834), 011 (L12299, L16007), 018 (L11123), 019 (L3946,
twice), 024 (L8273), 027 (L7294, L9623), 029 (L2336), 034 (L4141), 046 (L11544), 048 (L11529), 049 (L7618). The
`br`-only entries are PRP-007, 030 and 050. Line numbers drift as edits land, so each integrator locates every old
string afresh and confirms it matches once.

### 3.2 New IDs (beads PRP)

PD-634 (PRP-006), PD-635 and PD-636 (PRP-008), PD-637 (PRP-041) and PD-638 (PRP-042). All were confirmed unused by
grep at baseline. No refusal code is minted: PRP-043, 047 and 051 reuse existing codes. Recount App. K's PD heading
and Total line with python3 after G1 lands, because R8 `cc_p11` and the cycle-2 logs may also have changed the Total.

### 3.3 Done-when changes (R2's lesson for integrators)

Three entries change a §56.5 Done-when or deps cell, so each needs the clause table in its integration log:
- PRP-023 (BD-167 deps; the Done-when text is unchanged);
- PRP-031 (BD-139, one clause added);
- PRP-041 (BD-353, PD-637 added beside PD-151, PD-152 and PD-418).

Every other entry leaves the §56 rows' Done-when text alone and lands in children.

### 3.4 Overturned defaults: `br` fixes that need no plan change

Each takes an appended superseding acceptance item and a `beads PRP` notes line:
- cc_p1 Q#3: BD-130.04 refuses `FCHEM-PROT-SCALE-SEPARATION`, and its failure table drops "(no code in the plan [U])";
- cc_p3 Q#2: BD-147.11's seed counts (≥ 170 of 200 detections; the ≤ 0.05 arm at ≤ 38 of 500);
- cc_p5 Q#3: BD-075.05's KILL-ID-01 trigger keeps both arms (its plan source is PRP-053);
- cc_p7 Q#15: FW-26.01–.06 and the FW-26 Inputs bullet open on BD-553 and either row 1 or the live BD-402-passing
  probe engine;
- cc_p8 Q#17: BD-308's children add their §45.5 determinism rows;
- cc_p8 Q#20: BD-152.07 asserts `FCHEM-PROT-PARTITION-UNMEASURED` (the plan cell is PRP-047);
- cc_p9 Q#6: FW-25.05, .07 and .11 take the cut as the decision date of the gate each arm feeds.

### 3.5 Pending re-checks and residue

- PRP-022 and PRP-037 rest on R8 `cc_p11`'s live, uncommitted `br` edits. Re-check BD-141.01 and BD-100.07 once its log
  ends with its PASS line; if they have not landed, apply the fix in Phase B.
- `br` wording residue that no entry carries (for a polisher, not Phase B):
  - BD-159's Decomposition still says "Ten children" (cc_p1 Q#13);
  - FW-14.01 item 4 reads "…; Once G-DUR-80 is green" and FW-38.11 item 1 runs on (cc_p9 Q#18);
  - FW-10.02 and FW-41.02/.03 name `fchem-admit` as the `crate` for `FCHEM-CLM-ANOMALY-OPEN`, where §29.6 gives
    `fchem-vv` with `fchem-claim` (cc_p9 Q#9).
- The two 0-byte root files `BD-111.05` and `BD-119.02` (agy_p2 Q#1) stay until the owner rules; no phase deletes
  them.

## 4. Summary

### 4.1 Proposal sources

| Log | Family | Proposal items | Entries |
|---|---|---:|---|
| `ROUND_3_cc_p1.md` | claude | 1 | PRP-001 |
| `ROUND_3_cc_p2.md` | claude | 0 | — ("None new", L364) |
| `ROUND_3_cc_p3.md` | claude | 3 | PRP-002, 003, 004 |
| `ROUND_3_cc_p4.md` | claude | 4 | PRP-005, 006, 007, 008 |
| `ROUND_4_cc_p5.md` | claude | 2 | PRP-009, 010 |
| `ROUND_4_cc_p6.md` | claude | 0 | — ("None", L441) |
| `ROUND_4_cc_p7.md` | claude | 11 (+4 settled in-log) | PRP-011…020 and 008 (P-R4-6) |
| `ROUND_4_cod_p1.md` | codex | 2 | PRP-021, 022 |
| `ROUND_5_agy_p1.md` | gemini | 2 (standing) | PRP-009, 010 |
| `ROUND_5_agy_p2.md` | gemini | 2 (standing) | PRP-021, 022 |
| `ROUND_5_cc_p8.md` | claude | 8 | PRP-023…030 |
| `ROUND_5_cc_p9.md` | claude | 6 | PRP-031…035 and 012 (P-R5-3) |
| `ROUND_6_cod_p3.md` | codex | 1 | PRP-036 |
| `ROUND_7_cod_p4.md` | codex | 2 follow-up items | PRP-022, 037 |
| **Total** | | **44** | **PRP-001…037**; PRP-038 found while checking them; PRP-039…053 raised from questions |

### 4.2 Proposals by category and disposition

| Category | Accept | Accept with correction | Resolved | Reject | Merge | Total |
|---|---:|---:|---:|---:|---:|---:|
| 1 — e2e stage or input outside the ancestry | 1 | 0 | 0 | 0 | 0 | **1** |
| 2 — other missing dependency | 0 | 0 | 1 | 0 | 0 | **1** |
| 3 — refusal with no §29.6 code | 2 | 0 | 1 | 0 | 0 | **3** |
| 4 — gate arm with no planted defect | 5 | 0 | 1 | 0 | 0 | **6** |
| 5 — code bead with no e2e stage | 0 | 0 | 0 | 0 | 0 | **0** |
| 6 — owner or register mismatch | 6 | 2 | 3 | 1 | 1 | **13** |
| 7 — wording, rule gap or `br`-only | 15 | 9 | 5 | 0 | 0 | **29** |
| **Total** | **29** | **11** | **11** | **1** | **1** | **53** |

By disposition (PRP numbers):
- **Accept:** 001, 006, 008, 011, 013, 015, 016, 018, 019, 023, 024, 030, 032, 034, 038, 040, 041, 042, 043, 044, 045, 046, 047, 048, 049, 050, 051, 052, 053.
- **Accept with correction:** 007, 010, 012, 014, 026, 027, 028, 029, 031, 033, 039.
- **Resolved:** 002, 003, 004, 005, 009, 017, 020, 021, 022, 036, 037.
- **Reject:** 025.
- **Merge:** 035.

No entry is OPEN: none needs an owner ruling. PRP-044 adopts each kill's own §51.1 fallback as its policy, so it makes
no owner choice.

### 4.3 Questions by log and verdict

| Log | Family | Default confirmed | Overturned | Plan defect | Resolved | Merge | Total |
|---|---|---:|---:|---:|---:|---:|---:|
| `ROUND_3_cc_p1.md` | claude | 34 | 1 | 13 | 4 | 0 | **52** |
| `ROUND_3_cc_p2.md` | claude | 3 | 0 | 0 | 0 | 0 | **3** |
| `ROUND_3_cc_p3.md` | claude | 2 | 1 | 0 | 0 | 0 | **3** |
| `ROUND_3_cc_p4.md` | claude | 7 | 0 | 2 | 5 | 0 | **14** |
| `ROUND_4_cc_p5.md` | claude | 2 | 1 | 1 | 0 | 0 | **4** |
| `ROUND_4_cc_p6.md` | claude | 2 | 0 | 1 | 0 | 0 | **3** |
| `ROUND_4_cc_p7.md` | claude | 14 | 1 | 5 | 4 | 0 | **24** |
| `ROUND_4_cod_p1.md` | codex | — | — | — | — | — | **0** ("None new") |
| `ROUND_5_agy_p1.md` | gemini | 2 | 0 | 0 | 0 | 2 | **4** |
| `ROUND_5_agy_p2.md` | gemini | 1 | 0 | 0 | 0 | 0 | **1** |
| `ROUND_5_cc_p8.md` | claude | 11 | 2 | 15 | 2 | 0 | **30** |
| `ROUND_5_cc_p9.md` | claude | 16 | 1 | 1 | 1 | 0 | **19** |
| `ROUND_6_cod_p3.md` | codex | — | — | — | — | — | **0** ("None") |
| `ROUND_7_cod_p4.md` | codex | — | — | — | — | — | **0** (no section) |
| **Total** | | **94** | **7** | **38** | **16** | **2** | **157** |

The rows include cc_p3's informational note (L166) and cc_p9's note on round 4's Question 9 (L668), one row each.
cc_p8's lane notes (L776–782) correct its own lane lines and need no row. cc_p1 Q#31 is split: arm (b) is Resolved by
PD-625, and arm (c) is PRP-042. cc_p8 Q#2, Q#5 and Q#7 confirm their disposition fields and send the action half to
PRP-044.

### 4.4 Families

| Family marking | Proposal entries | Question rows |
|---|---:|---:|
| claude-only (`cc_*`) | 45 | 152 |
| codex-only (`cod_*`) | 2 (PRP-036, 037) | 0 |
| gemini-only (`agy_*`) | 0 | 5 (two of them merge into claude rows) |
| multi-family | 6: PRP-009, 010, 053 (claude, gemini); PRP-021, 022 (codex, gemini); PRP-049 (claude, gemini) | — |
| **Total** | **53** | **157** |

Every codex and gemini proposal item was checked against the live plan here, as the claude ones were; none rests on
its raiser's reading alone.

PASS PRP REGISTER DONE
