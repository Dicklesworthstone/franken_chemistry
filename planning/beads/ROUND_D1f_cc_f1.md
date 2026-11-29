# Round D1f, agent cc_f1: forward-epic decomposition

Brief: `planning/beads/DECOMPOSE_BRIEF.md` ("Forward epics (FW-NN)" and every general rule), with the plan-fidelity
rules of `planning/beads/BEADS_BRIEF.md`. Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29.

Method: one spec directory per FW epic under the session scratchpad (`cc_f1/FW-NN/`: one file per child with front
matter, body and acceptance list, plus the epic's `decomposition.md`), applied by a scratch helper (`cc_f1/mk.py`).
Before any write it checks the child numbering and title prefix, the starred headings in template order, lines of
at most 118 characters outside tables, no code span split across lines, at least two `- [ ]` acceptance items, one
`kind:` from the child set, the edge rules (earlier siblings, any plan bead or child, earlier forward work only, never
the own epic), a last close-out child of `kind:receipt` that depends on every sibling, the Decomposition table both
ways, and a drop-nothing pass (`import_beads.tokens`) over the epic's Work, Opens-on and Closes-on cells. It then
creates the children with `br create --parent <FW id>` (no epic-to-child edge), inserts `## Decomposition` above
`## Plan references` with every other byte asserted unchanged (`br update --description-file`, never `--force`),
and appends the notes line. Labels: one `kind:`, the epic's `phase:`, one `wp:` per Work-packages entry. Priority:
the epic's.

Baseline before any write: verify reports only BD-043, BD-095 and BD-192 needing `nest` (other agents' beads); lint
258 pass, 0 problems; 13 of 258 plan beads decomposed, 102 children; no FW children.

## Partition

`planning/beads/partitions/D1f_cc_f1.txt` (23 forward epics, §56.6 rows 1–23, in order):

FW-01 `fc-fw-01-3lx7`, FW-02 `fc-fw-02-qhte`, FW-03 `fc-fw-03-gicj`, FW-04 `fc-fw-04-w1gp`, FW-05 `fc-fw-05-9ok1`,
FW-06 `fc-fw-06-qi2r`, FW-07 `fc-fw-07-qc1z`, FW-08 `fc-fw-08-av2u`, FW-09 `fc-fw-09-fyfc`, FW-10 `fc-fw-10-2oy7`,
FW-11 `fc-fw-11-cekn`, FW-12 `fc-fw-12-aloe`, FW-13 `fc-fw-13-07ym`, FW-14 `fc-fw-14-lbz3`, FW-15 `fc-fw-15-h3kz`,
FW-16 `fc-fw-16-tetl`, FW-17 `fc-fw-17-goj2`, FW-18 `fc-fw-18-8qe5`, FW-19 `fc-fw-19-c89x`, FW-20 `fc-fw-20-d3hr`,
FW-21 `fc-fw-21-i07k`, FW-22 `fc-fw-22-8vyl`, FW-23 `fc-fw-23-z766`.

## Epics, appended as each is finished

FW-01: 14 children (FW-01.01–.14: fc-fw-01-3lx7.1 … .14); coverage complete (every Work, Opens-on and Closes-on
item, and the 8 coverage-closure rows owned by FW-01); helper drop-nothing pass clean; verify and lint report nothing
for FW-01
FW-02: 7 children (FW-02.01–.07: fc-fw-02-qhte.1 … .7); coverage complete (every Work, Opens-on and Closes-on item,
and the 4 coverage-closure rows owned by FW-02); helper drop-nothing pass clean; verify and lint report nothing for
FW-02
FW-06: 10 children (FW-06.01–.10: fc-fw-06-qi2r.1 … .10); coverage complete (every Work, Opens-on and Closes-on
item, and the 1 coverage-closure row owned by FW-06); helper drop-nothing pass clean; verify and lint report nothing
for FW-06
FW-03: 7 children (FW-03.01–.07: fc-fw-03-gicj.1 … .7); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-03); helper drop-nothing pass clean; verify and lint report nothing for FW-03
FW-07: 10 children (FW-07.01–.10: fc-fw-07-qc1z.1 … .10); coverage complete (every Work, Opens-on and Closes-on
item, and the 1 coverage-closure row owned by FW-07); helper drop-nothing pass clean; verify and lint report nothing
for FW-07
FW-04: 5 children (FW-04.01–.05: fc-fw-04-w1gp.1 … .5); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-04, and the §40.1 row naming it is carried by FW-04.05); helper drop-nothing
pass clean; verify and lint report nothing for FW-04
FW-08: 8 children (FW-08.01–.08: fc-fw-08-av2u.1 … .8); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-08); helper drop-nothing pass clean; verify and lint report nothing for FW-08
FW-05: 5 children (FW-05.01–.05: fc-fw-05-9ok1.1 … .5); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-05); helper drop-nothing pass clean; verify and lint report nothing for FW-05
FW-09: 6 children (FW-09.01–.06: fc-fw-09-fyfc.1 … .6); coverage complete (every Work, Opens-on and Closes-on
item, and the 1 coverage-closure row owned by FW-09); helper drop-nothing pass clean; verify and lint report nothing
for FW-09
FW-11: 8 children (FW-11.01–.08: fc-fw-11-cekn.1 … .8); coverage complete (every Work, Opens-on and Closes-on
item, and the 1 coverage-closure row owned by FW-11); helper drop-nothing pass clean; verify and lint report nothing
for FW-11
FW-14: 10 children (FW-14.01–.10: fc-fw-14-lbz3.1 … .10); coverage complete (every Work, Opens-on and Closes-on
item; no coverage-closure row is owned by FW-14); helper drop-nothing pass clean; verify and lint report nothing for
FW-14 (FW-14.01 depends on the FW-12 epic, whose children did not exist yet)
FW-15: 6 children (FW-15.01–.06: fc-fw-15-h3kz.1 … .6); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-15); helper drop-nothing pass clean; verify and lint report nothing for FW-15
FW-10: 11 children (FW-10.01–.11: fc-fw-10-2oy7.1 … .11); coverage complete (every Work, Opens-on and Closes-on
item, and the 2 coverage-closure rows owned by FW-10); helper drop-nothing pass clean; verify and lint report nothing
for FW-10
FW-16: 7 children (FW-16.01–.07: fc-fw-16-tetl.1 … .7); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-16); helper drop-nothing pass clean; verify and lint report nothing for FW-16
FW-17: 6 children (FW-17.01–.06: fc-fw-17-goj2.1 … .6); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-17); helper drop-nothing pass clean; verify and lint report nothing for FW-17
FW-12: 8 children (FW-12.01–.08: fc-fw-12-aloe.1 … .8); coverage complete (every Work, Opens-on and Closes-on item,
and the 3 coverage-closure rows owned by FW-12); helper drop-nothing pass clean; verify and lint report nothing for
FW-12
FW-13: 7 children (FW-13.01–.07: fc-fw-13-07ym.1 … .7); coverage complete (every Work, Opens-on and Closes-on item,
and the 1 coverage-closure row owned by FW-13); helper drop-nothing pass clean; verify and lint report nothing for
FW-13
FW-18: 6 children (FW-18.01–.06: fc-fw-18-8qe5.1 … .6); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-18); helper drop-nothing pass clean; verify and lint report nothing for FW-18
FW-19: 11 children (FW-19.01–.11: fc-fw-19-c89x.1 … .11); coverage complete (every Work, Opens-on and Closes-on
item; no coverage-closure row is owned by FW-19); helper drop-nothing pass clean; verify and lint report nothing for
FW-19
FW-20: 7 children (FW-20.01–.07: fc-fw-20-d3hr.1 … .7); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-20); helper drop-nothing pass clean; verify and lint report nothing for FW-20
FW-21: 17 children (FW-21.01–.17: fc-fw-21-i07k.1 … .17); coverage complete (every Work, Opens-on and Closes-on
item, and the 13 coverage-closure rows owned by FW-21: GOAL-42, GOAL-43, GOAL-45, NS-41, PD-147, PD-148, PD-261,
PD-262, PD-263, PD-315, PD-316, PD-436, PD-482); helper drop-nothing pass clean; verify and lint report nothing for
FW-21
FW-22: 6 children (FW-22.01–.06: fc-fw-22-8vyl.1 … .6); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-22); helper drop-nothing pass clean; verify and lint report nothing for FW-22
FW-23: 5 children (FW-23.01–.05: fc-fw-23-z766.1 … .5); coverage complete (every Work, Opens-on and Closes-on item;
no coverage-closure row is owned by FW-23); helper drop-nothing pass clean; verify and lint report nothing for FW-23

## Proposals

### Cross-cutting

- **Three §56.6 rows have no forward epic.** `import_beads.py do_forward` keeps only rows whose phase cell matches
  `M\d`, so it skipped row 37 ("At SRM-QM entry": barrier slot split and budget preflight; closes on G-RUNG-64's and
  G-RUNG-65's SRM-QM arms), row 48 ("After OPEN-OWN-02 admits campaigns": budgeted campaigns, §46.8, ADR-102) and
  row 49 ("Every phase": RECONV, journey receipts, pin bumps, delivery records). Proposed: mint all three as
  forward epics, or record in DECOMPOSE_BRIEF.md why row 49 (standing work) needs none. Default in force: no child of
  FW-01 to FW-23 depends on them, and a child that needs their work names the row in Inputs (FW-07.03 cites row 37).
- **Forward-epic ids drift from row numbers after row 36.** Because row 37 was skipped, FW-37 is row 38 (rare-event
  modules) and FW-46 is row 47 (the evidence-option map). Proposed: keep the ids and add a row-to-FW map to
  DECOMPOSE_BRIEF.md, or re-mint the epics with row-aligned ids. Default: logs and bodies cite FW ids; where a child
  cites a row it uses the row's own text.
- **Later-row work cited by earlier epics.** The rule "earlier forward work only" leaves several close-outs
  that cannot close until a later epic closes, for example FW-01.14 on FW-36, FW-02 and FW-03 on FW-08, FW-17, FW-36
  and FW-38, FW-10.07 on FW-44, and FW-10.10 on more than a dozen later epics. Each such close-out marks the item
  "cited when FW-MM closes" and stays open until the record exists. Proposed: after the later epics are decomposed,
  the lead makes each citing close-out depend on the later epic's close-out child, after checking `br dep cycles`
  (a later child that depends on the earlier epic as a whole would close a cycle), or re-orders the rows. Default: no
  edge, and the citing close-out is never PASS while a cited record is missing.

### FW-01

- **FW-01 and FW-36 overlap (§56.6 rows 1 and 36).** Row 1 closes on "G-RUNG-05; all 74 tier gates live", but four
  of the ten M3 gates (G-VV-CG2-60, the production CG2-61 and CG3-60, CG3-61) and G-RUNG-05's matching members are
  row 36's Work ("G-VV-CG2-60 with PD-169, the full G-VV-CG2-61 and CG3-60 on the production engine, … G-VV-CG3-61";
  closes on "G-RUNG-05 with the new members"). Row 36 sits later in the table and opens on the same BD-120, so FW-01
  can neither depend on it nor close without it. Proposed: in row 1's Closes-on cell, replace "G-RUNG-05; all 74 tier
  gates live" with "G-RUNG-05's pre-S17 members (CG1-05, CG2-03…05, CG3-03, OpenMM parity, the MD parts of CG3-09,
  CG4-02, CG5-05, CGX-03) and CG2-08; the full G-RUNG-05 and all 74 tier gates live close on row 36", or move row 36
  above row 1. Default in force: FW-01.14 cites FW-36's records "when FW-36 closes", and FW-01 stays open until then.
- **The journey stage that exercises `fchem-rung-md` (G-SUB-06).** §44.2 requires the crate in a receipt's
  `crates_exercised` within 14 days of creation; no plan text names the journey stage (the §54.11 consumer is "SR3
  lane"). Proposed: name the stage (for example a J-A W1 δ/χ or W3 D stage recording a typed refusal until G-RUNG-06
  admits a slot). Default: FW-01.02 records the deadline and the crate freezes under KILL-WEDGE-10 without a receipt.
- **CG2-08's c_p and k (§48.5) have no MD analysis in §17.1**, whose analysis lists density, CED, D and Tg_MD.
  Proposed: add the c_p (enthalpy fluctuation or finite difference) and k (Green–Kubo or NEMD) analyses to §17.1's
  Analysis row, or narrow CG2-08 to ρ at M3. Default: FW-01.09 compares ρ and lists c_p and k deferred, never PASS.
- **OpenMM parity arm has no named planted defect** (§17.6, §50.2). Proposed: name PD-169's retyped `0.8333` on a
  fixture whose 1-4 Coulomb share exceeds 2.5% as the parity arm's planted defect (§17.1's arithmetic), or mint one.
  Default: FW-01.10 uses that arithmetic as its planted arm.
- **The G-RUNG-07 re-run under KILL-RUNG-04 has no owner.** §56.6 row 1 keeps the row gated "until a passing G-RUNG-07
  re-run", and no bead or row owns the re-run. Proposed: name its owner (a re-run of BD-120 by a new id). Default:
  FW-01.01 records the gated form and its re-open trigger; nothing else in FW-01 starts.
- **FD-19's admission for `fsci-fft` at M3 has no bead** (§41.3: "Consume (`fchem-rung-md`, M3)"). Proposed: mint the
  admission with the row's opening bead. Default: the SPME path does not build until FD-19 is admitted.

### FW-02

- **OPEN-RUNG-02 has no numeric pass criterion (§53.1, §17.2).** The row names the test (library, QEq and
  NAGL-style charges against RESP/AM1-BCC on 15 urethane/ester/plasticizer molecules) but no threshold, metric or
  molecule list. Proposed: add to OPEN-RUNG-02's decision cell a registered criterion (for example a per-atom RMS
  charge deviation, or rank parity on a downstream W1 or W3 observable) and the fixture list. Default in force:
  FW-02.02 freezes the criterion before the run, and no scheme passes until one is frozen; charged-FF slots stay
  `PriorUse`, discrepancy `+∞`.
- **KILL-RUNG-07 when W3 is never attempted on a polar system.** §51.1 measures it "When W3 is attempted (≥ M3)";
  under the OPEN-OWN-02 default W3 needs 650–6,500 runs per candidate, so it may never be attempted. Proposed: state
  the §54.0 rule 7 disposition for that case (for example "unmeasured; polar slot `Prior`", re-dated with W3).
  Default: FW-02.04 records it not yet measured with its trigger, the polar slot `Prior`, never `MEASURED-MISS`.
- **W1 eligibility has no refusal code.** §12.2 runs W1 "only where GC lacks groups or loses the
  `UtilityComparison`", but no code refuses an ineligible W1 candidate. Proposed: mint one in §29.6 (for example
  `FCHEM-RUNG-W1-INELIGIBLE`) or name the existing code. Default: a crate-local error (D1 lead ruling Q-4).
- **The W3 and W1 validity cohorts are unnamed.** §17.5 says W3 "admission scores the downstream uptake observable"
  and W1's null is "GC density and δ", but no measured cohort, source or acquisition is named for either test.
  Proposed: name the cohorts (or their acquisition route through OPEN-OWN-06) in §17.5. Default: the sealed test
  record names them before outcome access; with none eligible the slot resolves `Pending`, then `UnmeasuredKilled` at
  month 18 (E036).
- **W2's "network build" depends on FW-36 (§56.6 row 36).** W2 needs the graph-first network builder (§12.2 "+
  network build"), which row 36 owns, while row 2 sits earlier. Proposed: add "a network-cell W2 pilot after row 36's
  builder" to row 2's Work cell, or move the builder's row above row 2. Default: FW-02.06 runs only non-network
  pilots, and a network-cell pilot cites FW-36's record when FW-36 closes.

### FW-03

- **PROT-PERM-01's keys have no §30.5 row.** §23.3 lists "Permeability, D, S†" (new keys owned by Part V), but §30.5
  has no row giving their names, mandatory axes or consumer. Proposed: add a §30.5 row (for example
  `gas_permeability`, `permeation_diffusivity`, `permeation_solubility`, axes `permeant`, `temperature`,
  `pressure_difference`, `film_thickness`, `relative_humidity`, with its `DiffusionSpec`), naming the consumer
  (FW-38's PROT-COMF-60 or a J-A or J-B stage). Default in force: FW-03.02 registers them through §30's route before
  the first run, and `protocol.check` refuses the card until they are.
- **The `DiffusionKind` of a permeation-cell D is unstated.** §12.2's `DiffusionSpec` needs a kind, frame and basis.
  A steady-flux cell gives the permeability, not D and S apart. Proposed: state the kind (likely `FickMutual` in a
  polymer-fixed frame) and the extraction that separates D from S (a time-lag rule beside "Steady flux") in §23.3.
  Default: the card declares the kind, and no conversion runs without a §12.3 `ConversionLaw`.
- **fs-porous is "food-oriented" (E024), and no bead admits it.** FD-12 admits fs-porous "worker only, named
  consumer", but no bead does that admission (BD-161 covers fs-bo only), and nothing shows the law fits polymer
  films. Proposed: name the admission (a BD-161-style worker bead for fs-porous at PROT-PERM-01) and its qualification
  domain. Default: FW-03.03 admits it under G-WK-01 for this consumer only, inside its receipt's domain.
- **G-ID-07's canonical-SMILES parity relation is ambiguous.** "Permutation-invariant canonical SMILES … parity with
  RDKit" could mean equal strings or an equal identity partition. Byte equality would need RDKit's canonicalization
  algorithm. Proposed: state in §50.1 that the compared relation is the identity partition plus ring, stereo and
  SMARTS match sets. Default: FW-03.04 freezes the relation in the manifest.
- **G-ID-07's fixture source is unnamed.** "≥ 5,000-molecule offline RDKit fixtures" gives no source or licence tier.
  Proposed: name the source (for example BD-039's pinned PolyMetriX record plus the NIH-origin PubChem subset).
  Default: the manifest names and pins each source with its §33.2 tier.

### FW-04

- **"Dry and humid aging data" and "exposure markers" have no minimum.** §56.6 row 4 opens on them, and G-WEDGE-03
  rows 4–5 fall back to "typed refusal", but no count, matching rule or seal requirement says when the data exist.
  Proposed: state in §37.5 that a row's data exist only when every discriminator its §38.3 or §39.6 row names has a
  sealed, measured record on matched specimens (for J-A-04: dry and humid at the same hold, a recovery series under
  one method key, FTIR carbonyl). Default in force: FW-04.01 applies that rule, and otherwise the typed refusal
  governs.
- **J-A-04's hypothesis signatures are unstated.** §38.3 names the discriminators but not the pattern each of
  physical, chemical (E093) and structural (E094) set predicts on them. Proposed: add the predicted pattern per
  hypothesis to §38.3 or a mechanism-card row in §38.6. Default: FW-04.02 cards declare sourced patterns, frozen
  before outcome access; a card without one leaves the hypothesis set.
- **Row 4's typed refusal code is unnamed.** G-WEDGE-03 row 4 says only "typed refusal". Proposed: name
  `FCHEM-DUR-CHEMICAL-SET` (BD-187's code until the M3 step), with `FCHEM-PROT-NO-ADMITTED-RUNG` under the widest
  D-003 freeze form. Default: FW-04.03 and FW-04.05 use those.
- **"Ordinal hydrolysis claims from measured rates" (§40.2 month 18; §54.5 May claim) has no §56.6 owner.** Proposed:
  add it to row 4's Work cell or name its owner. Default: FW-04.04 treats it as a ceiling only, never an exit item.

### FW-05

- **The ≤ 5 % false-positive envelope has no registered acceptance count.** CGR-80 gives worked counts only for 0.01
  over 500 seeds (≤ 11) and power 0.90 over 200 seeds (≥ 170). Proposed: add the 0.05 false-positive count and its
  seed number to G-DUR-02's row (computed by BD-505's exact-binomial driver). Default in force: FW-05.01 computes and
  registers the count before any run, never after a result.
- **The regression world is unspecified.** G-DUR-02 arm (b) says "a powered, identifiable in-window switch", and §9.4
  shows only the 60/75/90 °C window reaching 0.93 power, at the top of its range. Proposed: name the regression design
  in §9.8 (channel energies, crossover inside the window, temperatures, replicates, scatter) with its computed power.
  Default: FW-05.01 picks it by the §9.4 noncentral-F computation, freezes it, and never uses the C141 hot window.
- **"Identifiable" has no test.** §50.4 says "planted, powered and identifiable", but G-DUR-02 has no check for
  identifiability. Proposed: tie it to BD-506's nuisance-robust separability on the frozen design (§9.5). Default:
  FW-05.01 records that argument and refuses a world that is not separable.

### FW-06

- **G-CLM-01 names no planted defect** (§25.8, §50.2), so CGR-06's liveness pair has no plan-given failing build.
  Proposed: name a planted below-threshold scorer for each arm (the ordinal arm's count one below the sealed threshold
  count, for example 18 of 20 at α = 0.05, p₀ = 0.75; the magnitude arm's success count one below its threshold).
  Default: FW-06.02 and FW-06.03 plant exactly that and an honest planted-truth control.
- **KILL-WEDGE-07's benchmark is undefined** (§51.1: "a 1,000-polymer regression benchmark"). The plan names neither
  the polymer set, the regression target, the split, the gradient-check tolerance, the determinism class nor the
  API-stability criterion. Proposed: a §51.1 note or a new bead naming them. Default: FW-06.09 seals a licence-clean
  1,000-polymer set and the three criteria (central-difference gradients within a sealed tolerance; C2 bit-identity,
  §21.4; reproduction across every pin bump in months 12–14) before the first run, and records `UNMEASURED-KILLED`
  (`Unavailable`) if no set exists by month 14.
- **KILL-WEDGE-07 has no host and no probe.** `fchem-rung-mlip` opens only after G-RUNG-12, and ADR-016.8 lists only
  `probes/r002-tierb/` and `probes/w7-md-pilot/` (at most 2 live). Proposed: name a KILL-WEDGE-07 probe in ADR-016.8's
  row, for months 12–14, after the W7 probe expires at the K2 decision. Default: FW-06.09 runs it as an off-graph
  probe only when a slot is free, otherwise `UNMEASURED-KILLED` (`OperationallyBlocked`) at month 14.
- **frankenjax is "Not admitted" (FD-23; C019) yet named in KILL-WEDGE-07's trigger.** Proposed: say the frankenjax
  arm runs in a separate workspace (UA-19's fallback) or drop it from the trigger. Default: FW-06.09 runs it only
  outside the fchem workspace, never linked, else records its arm `Unavailable`.
- **The month-18 witness approval has no bead.** OPEN-CLM-01 closes on "UA-16 answer, or a named external witness
  passing both G-GYM-09 arms" by M4, but no bead asks the owner for the approval or enrolls the witness before the
  month-18 KILL-CLM-02 cut. Proposed: cite FW-06.06 as OPEN-CLM-01's owner bead in §53.1. Default: FW-06.06 asks
  through the owner packet; past the deadline the deny-all default governs and KILL-CLM-02 fires.

### FW-07

- **§56.6's "At SRM-QM entry" row has no forward epic.** The row (Work: "Barrier slot split and budget preflight …:
  G-RUNG-65's SRM-QM arm on computed descriptors …; the G-RUNG-64 SRM-QM preflight arms on measured per-gradient
  costs"; WPs WP-16, WP-10; opens on "G-RUNG-08 passed"; closes on "G-RUNG-64's and G-RUNG-65's SRM-QM arms") sits
  between FW-36 and FW-37, and no br issue carries it (FW-36 is SR3 identity, FW-37 rare-event modules; only BD-146
  quotes its text). Its phase cell is not an "M…" value, which may be why the importer skipped it. Proposed: mint it
  as a forward epic opening on FW-07.02 (G-RUNG-08 passed). Default: FW-07.03 enforces INV-RUNG-62 and cites those
  arms when that row's issue exists.
- **G-RUNG-08 names no planted defect and no reference.** §18.1 gives the test ("relative method error against a
  pinned independent homologous reference and one experimentally identified mechanism, below the candidates'
  rate-ratio spread") but no reference set (the ester example is [U]) and no planted defect. Proposed: name both.
  Default: FW-07.02 plants a method at exactly the spread (fails) beside an honest one, and records
  `UNMEASURED-KILLED` (`Unavailable`) if no reference is pinned by the M4 exit.
- **G-RUNG-08's harness has no home.** KILL-RUNG-05 keeps "no crate beyond its test harness", and ADR-016.8 names only
  `probes/r002-tierb/` and `probes/w7-md-pilot/` (at most 2 live). FW-06.09's KILL-WEDGE-07 benchmark also needs a
  probe in months 12–14. Proposed: name both probes in ADR-016.8, or allow a third. Default: each runs only when a
  probe slot is free.
- **PROT-CAL-01's refusal code is unnamed** (§23.3 "Refuses": "Every virtual prediction until the SRM-QM gate
  passes"), and no SRM-QM slot serves reaction enthalpies (§18.1's slots are barriers and charges). Proposed: name the
  code and the provider that lifts it. Default: FW-07.04 refuses `FCHEM-PROT-NO-ADMITTED-RUNG` naming SRM-QM, and the
  refusal stays after a G-RUNG-08 pass until a provider is admitted under G-RUNG-06.
- **SRM-PF's fs-flux consumer needs "a new FD row, §41"** with no admission bead. Proposed: mint the FD row's
  admission with SRM-PF's entry. Default: FW-07.07 adds no fs-flux edge before §41.7 source and §46.1 build admission.

### FW-08

- **FW-08's Closes-on cell has no unfunded form.** "MVC-2 sealed by month 24" cannot hold when OPEN-OWN-06's default
  governs ("wet-lab spend zero"), and the row gives no alternative. Proposed: "MVC-2 sealed by month 24, or the
  recorded OPEN-OWN-06 default (MVC-2 `NotApplicable`; Estimated ceiling)". Default: FW-08.08 closes on that record,
  with the disposition `NotApplicable` (§54.0 rule 7), never `CriterionMet` (G-VV-100).
- **G-WEDGE-03 row 3's L4 attempt has no owner in §56.6.** OPEN-OWN-06 promises "an L4 attempt at G-WEDGE-03" and
  §37.5 row 3 reads "MVC-2 scoped validation runs if the owner funded the lab" (fallback "no L4"), but no §56.6 row
  names it. Proposed: add it to row 8's Work cell. Default: FW-08.06 records it at month 18, an L4 attempt only under
  FW-06.07's live witness receipt.
- **No refusal code for an ER-V or rate-claim request on MVC-2 coupons alone.** §34.3 and §54.6 forbid it, and §29.6
  names no code for it. Proposed: name the code (or cite K-PROMO's G-CLM-05 refusal). Default: FW-08.05 refuses
  through K-PROMO's G-CLM-05 path in `fchem-admit`.

### FW-09

- **The planted 10-coupon cohort has no refusal code.** §56.6 row 9 says the cohort "is refused", and §29.6 names no
  code for a cohort that cannot reach its critical count at qualification. Proposed: name one (or cite A9's
  `FCHEM-CLM-INSUFFICIENT-CLUSTERS` for qualification as well as promotion). Default: FW-09.03 refuses with
  `FCHEM-CLM-INSUFFICIENT-CLUSTERS`.
- **p₁ has no register entry.** §10.5 needs "p₀ and a material p₁" and the planned power at p₁, but only OPEN-CLM-05
  (p₀) is an open item; p₁ = 0.95 appears only in worked cases. Proposed: an OPEN-CLM row for p₁ per regime, decided
  with p₀. Default: FW-09.02 registers p₁ per regime with a stated reason before access, never after.
- **"The M2 review names candidate sources" has no bead.** No M2 bead's acceptance names the candidate-source list.
  Proposed: add it to BD-180's phase-review acceptance (or name the §34.8 eligibility reports, BD-561, as the list).
  Default: FW-09.01 reads the M2 phase review and BD-561's reports, and counts no source without a passed report.

### FW-10

- **The verification bundle depends on a later epic.** §56.6 FW-44's row: "the M4 verification bundle is its exported
  form", so G-WEDGE-04 row 3 needs FW-44's replay capsules, but FW-44 is numbered after FW-10 and cannot be an edge.
  Proposed: an FW-44 → FW-10.07 edge once FW-44's children exist (or renumber). Default: FW-10.07 cites FW-44 when it
  closes, and row 3 is not recorded green without the capsule export (fallback `none`).
- **G-WEDGE-04 row 1 is undefined beyond "reproduce".** "Blind held-out formulation rankings reproduce for both
  flagships where eligible data exist" names no held-out set, metric or meaning of "reproduce". Proposed: name the
  sets and the rule. Default: FW-10.08 scores the ranking registered before outcome access once on an eligible sealed
  MVC-1 or MVC-2 set beside the M2 comparators, with a byte-identical replay; otherwise "unscored".
- **"Default-path claim-integrity defect" (row 2) and "anchored-source receipt" (row 4) are undefined.** Proposed:
  define both. Default: FW-10.09 counts open KILL-CLM-01, KILL-WEDGE-05 and KILL-WEDGE-14 class defects on the shipped
  CLI/MCP path; FW-10.06 requires a K-OBS receipt passing A8 for every reference observation.
- **No bead makes a capability L4.** A11 needs "The producing capability is L4", and no §56 or §56.6 row records the
  L4 entry in `capability-maturity.json`. Proposed: a row that records L4 from the fs-vvreg corpus, coverage and
  discrepancy. Default: FW-10.03 reads the registry as written; a capability not recorded L4 refuses
  `FCHEM-CLM-MATURITY`.
- **The M4 exit record cites many later epics.** FW-11, FW-12, FW-24, FW-25, FW-27–FW-30, FW-35, FW-36, FW-38 and
  FW-44–FW-46 each own an item §54.6 lists. Proposed: the lead adds their close-outs as edges into FW-10.10 after
  they are decomposed. Default: FW-10.10 lists each "cited when FW-MM closes", never PASS.

### FW-11

- **BET-10's test is not specified beyond "powered per D-004".** §23.4 and §39.9 give the cohort ("≥ 8 oil-exposed
  films with a reserved probe-tack hold-out"), but no statistic, probe-tack key, power target or minimum useful
  effect; §23.4 notes that "probe-tack studies report different determinants for maximum stress and debonding energy
  [U]". Proposed: a BD-193-style design row for BET-10 naming the statistic, the primary key and the power target.
  Default: FW-11.01 freezes a one-sided exact ordering test over independent untied units on one registered primary
  key, and refuses `FCHEM-GYM-DESIGN-INELIGIBLE` without a stated power target.
- **"Oil-exposed" names no protocol.** Proposed: cite the exposure card (PROT-AGE-03's medium segment or another).
  Default: FW-11.01 requires a declared PROT-AGE-03 medium segment.
- **KILL-RUNG-08's "plateau premise" has two readings.** INV-RUNG-11 (Tg band below use by a margin) and OPEN-WEDGE-04
  (an in-band trace showing the plateau) are both cited, and no plateau criterion on a trace is defined. Proposed:
  state which test the kill reads and the trace criterion. Default: FW-11.04 requires both, with the criterion
  declared before the traces are read.
- **No refusal code for a withdrawn G_N slot.** Proposed: name one in §29.6, or confirm the premise code. Default:
  FW-11.07 refuses `FCHEM-RUNG-PLATEAU-PREMISE` (G′ at use: `FCHEM-RUNG-OFF-PLATEAU`).
- **"The M4 exit record" has no single owner.** FW-07 closes G-WEDGE-04 row 5, FW-10 rows 1–4 and the §54.6 carry,
  FW-11 the two kills. Proposed: name one assembler. Default: FW-11.08 writes the two kill entries under
  `docs/delivery/`, and FW-10's close-out cites them when FW-11 closes (no edge).

### FW-12

- **KILL-DUR-02 is owned by an epic that does not exist under a 24-month cap.** COVERAGE_CLOSURE.md gives the record
  to FW-12 at "month 30; M4 exit under a 24-month cap", yet FW-12 opens only when "OPEN-OWN-08 sets 36 months" and
  §54.10 removes M5 under the cap. Proposed: move the capped-branch record to the M4 exit (FW-10's close-out or an
  M4 exit-record bead), or state that FW-12 opens for this record alone. Default: FW-12.03 alone runs on the capped
  branch and writes the KILL-DUR-02 record at month 24; every other FW-12 child records `NotApplicable`.
- **"Running exposure series" is not defined.** G-WEDGE-05 row 1 needs forecasts "for every running exposure series"
  with fallback `none`, but no rule says which series count or when one stops running. Proposed: define it in §37.5.
  Default: FW-12.01 counts every series on test at the registration date with a checkpoint due before month 30, and a
  series never leaves the list.
- **Row 1 has no reading when OPEN-OWN-06's default governs.** With no MVC-2, nothing is running, and a forecast over
  zero series would pass row 1 vacuously. Proposed: state the row-1 disposition. Default: FW-12.01 records zero
  series with test disposition `Unavailable`, never PASS.
- **No refusal code for a non-original mass basis.** B4 fixes retention to the original composite mass, but only a
  missing axis has a code (`FCHEM-ID-MISSING-AXIS`). Proposed: name a code in §29.6 for `mass_basis ≠ original`.
  Default: FW-12.02 excludes such a record from retention scoring and logs it.
- **J-A-05 has no M3 bead.** §37.4 dates J-A-05 to M3 (`fchem-durability`) and §40.1 to month 18 as DUR1 measured, but
  no BD bead builds `data/journeys/j-a-05`; the coverage row adds it to FW-12. Proposed: mint an M3 J-A-05 bead.
  Default: FW-12.02 builds the journey and its DUR1 stage, on BD-147's adapters.

### FW-13

- **No bead freezes the CR-07 DUR4 design packet before enrollment.** §9.6 requires the packet sealed "before
  acquisition", and a 36-month horizon needs units on test at month 0 (month 12 on the MVC-2 calendar allows H ≤ 24),
  yet FW-13 opens only once units are on test and BD-139 records only the deadline. Proposed: a BD-139 or FW-08 child
  that freezes the packet (population, sampling unit, lot draw, roster, failure predicate, H, q_max, α, analysis
  date). Default: FW-13.01 gives no DUR4 to a cohort without a packet sealed before its first acquisition.
- **A shorter-horizon DUR4 claim has no owner under a 24-month cap.** §9.6 and §37.5 say it "still qualifies", but
  §54.10 removes M6 and FW-13 is the only DUR4 epic. Proposed: name an M4 owner for capped-branch DUR4. Default:
  FW-13.01–FW-13.04 run for every registered cohort at its own frozen analysis date under either branch, and FW-13.06
  records G-WEDGE-06 as not existing under the cap.
- **G-WEDGE-06 row 2 has fallback `none` and no rule for a replay mismatch.** Proposed: state whether a non-replaying
  final receipt blocks the exit. Default: FW-13.05 keeps row 2 red until every final receipt replays.
- **"Replay handles" is not tied to the §29.7 replay capsule.** Row 2 cites `fchem replay <receipt>` (BD-110), but
  §29.7's capsule (FW-44) is the archival form. Proposed: say which the archive needs. Default: BD-110's replay
  handle; the capsule is cited when FW-44 closes, with no edge.

### FW-14

- **The row opens on the review it closes on.** §56.6 row 14 opens on "G-WEDGE-05", OPEN-DUR-80 is "Reviewed at the
  G-WEDGE-05 exit (month 30)" (§53.1), and the Closes-on cell accepts "OPEN-DUR-80's default recorded at the
  G-WEDGE-05 exit". The package cannot exist before the review, so the review always records the default. Proposed:
  review OPEN-DUR-80 at the G-WEDGE-06 exit or at a named post-plan review, or open the row on the DUR3 mapping alone.
  Default in force: FW-14.01 records OPEN-DUR-80's state at the G-WEDGE-05 review. FW-14.09 cites a default recorded
  there and records any later approval as a new record, never a silent re-admit (§7.2).
- **"At least one DUR3 `AccelerationMapping` admitted" has no owner.** No bead or §56.6 row admits a DUR3 mapping.
  BD-147 builds the type, FW-12 forecasts DUR2/DUR3 checkpoints, and KILL-DUR-02 only says when none may exist.
  Proposed: name the DUR3 admission's owner and gate under WP-17. Default: FW-14.01 counts a pair open only with an
  admission record.
- **How a `ConditionalPrognosis` is "prospectively scored" is undefined.** §9.7's `ProspectivelyScored{forecast_ids}`
  names forecast ids, but no rule maps a prognosis range to a checkpoint forecast or a proper score (§10.2). Proposed:
  state the mapping in §9.7. Default: FW-14.02 accepts a §10.1 registration naming the prognosis and the same subject,
  endpoint contract and stress path, with its representation and rule fixed from §10.2 at registration.
- **"Generic Arrhenius fit" and "reserved lots" are undefined.** Proposed: define both in §9.2 or §9.8. Defaults:
  - FW-14.06 counts an Arrhenius element only through an admitted DUR3 mapping.
  - FW-14.05 reads "reserved" as A13's independence ("no fit, calibration or tuning lineage") from registration on.
- **The amendment's reach is unstated.** An approved route would collide with:
  - NONGOAL-01 ("Service-life claims ... at any horizon");
  - INV-DUR-01 ("no `ServiceLife` type");
  - MR47, INV-DUR-80 and KILL-WEDGE-05.

  Proposed: say in OPEN-DUR-80 which of these an amendment may change. Default: the FW-14.07 draft names each one and
  leaves all of them in force until the owner approves the ADR.
- **The amendment's "own admission gate" has no ID, criterion, threshold or planted defect.** Proposed: mint a G-DUR
  row with the amendment. Default: FW-14.08 seals them from the ADR draft before running. The gate is never PASS
  without a live planted defect and honest control (CGR-06), and G-DUR-80's loopholes must keep failing.
- **There is no review point under OPEN-OWN-08's 24-month cap.** G-WEDGE-05 "does not exist" under the cap, so FW-14
  can neither open nor close by its cells. Proposed: name the M4 exit, as KILL-DUR-02 does under the cap ("month 24
  under a 24-month cap"). Default: FW-14.01 and FW-14.09 record the default at the M4 exit.

### FW-15

- **"Prospective calibration" has no sufficiency criterion.** §27.4 and GF-10 require calibrated probabilities, losses
  and effects "before any physical VOI number is reported", but name no status or tolerance that suffices. Proposed:
  state it in §27.4, for example all three scoped `CalibrationAssessment` views `CompatibleWithRegisteredTolerances`.
  Default in force: FW-15.05 uses that criterion, and any other status keeps the numbers unreported.
- **Loss and effect forecasts have no representation.** §10.1–§10.2 cover property, event and ordinal forecasts; a
  policy's predicted loss and effect have no registered representation or proper rule. Proposed: add rows to §10.2.
  Default: FW-15.02 registers each as a forecast of its realized value, scored by the §10.2 rule for its
  representation.
- **An early physical VOI number has no refusal code.** `FCHEM-GYM-VOI-GATED` covers only G-GYM-08's admission.
  Proposed: extend its text to "physical calibration record missing", or mint a code. Default: FW-15.04 refuses with
  `FCHEM-GYM-VOI-GATED` and names the missing record.
- **"MVC-1 campaigns" are undefined.** MVC-1 is a curated literature tier (§34.3), so a policy cannot acquire from it
  prospectively unless its records are released after each seal. Proposed: say whether an MVC-1 campaign means
  §27.3's blinded-archive mode. Default: FW-15.04 lets only records released per chosen action after its seal score a
  prediction (A1, A13).

### FW-16

- **G-RUNG-50's coupled-transport arm has no planted defect or tolerance for dissipation.** The arm reads only "total
  mass closes; dissipation is non-negative once transport is coupled"; PD-150 and PD-410 belong to the M2 arms.
  Proposed: name a PD for the dissipation sub-arm and state both tolerances. Default in force: FW-16.06 uses a
  wrong-sign mobility fixture as the planted defect, 1e-12 relative mass closure (G-RUNG-51 and G-RUNG-52's value) and
  a round-off dissipation bound from `fchem-gate-tolerances.toml`.
- **The moving-boundary slab's balance has no tolerance.** In G-RUNG-51's moving-domain arm, "a moving-boundary
  swelling slab closes its balance" states no tolerance. Proposed: state one. Default: FW-16.04 uses the
  passive-species sub-arm's 1e-12.
- **The 1-D fallback's boundary conditions and mobility law are unstated.** UA-50 says only "species flux driven by
  ∇μ". Proposed: add them to §16.7 stage 2 or App. E.21. Defaults: FW-16.05 uses a traction-free top face, a bonded
  bottom face (each face a declared source face or zero-flux, §16.4), and a declared non-negative mobility per
  species carried like a `DiffusionSpec`.
- **The upstream route's host dependence is missing from row 16.** fs-material runs only in the worker (§12), so the
  UA-50 route falls under §56.6's host-dependent rule, but row 16's cells name no worker or BD-606 (row 17's do).
  Proposed: add "the worker route also needs an admitted worker and a BD-606-qualified host" to row 16's Opens-on
  cell. Default: FW-16.02 depends on BD-606, and its arms are `Unavailable` under no-runner.

### FW-17

- **GF-57 cannot run on a surrogate.** G-PROT-50 (§23.5) says GF-57 "runs when UA-51 or a surrogate exists", but a
  protocol surrogate "serves only its own protocol strain" (§36.4) and cannot be taken to strain → 0. Proposed: amend
  §23.5 to "runs when the finite-strain owner (UA-51) exists". Default in force: FW-17.03 runs GF-57 on the owner only
  and records "GF-57 not applicable" for a surrogate-only route.
- **GF-57 has no planted defect, strain sequence or tolerance.** Proposed: state them in the GF-57 row (App. K,
  §23.5). Default: FW-17.03 uses BD-351's registered fixture values from `fchem-gate-tolerances.toml`. Its planted
  defect is a strain-independent offset whose strain → 0 limit is not GF-03's 0.3894; that defect is a proposal, not a
  plan PD.
- **The high-strain arm's "declared tolerance" has no owner.** Each provider declares its own tolerance for
  reproducing load–unload and recovery. No rule bounds it, so a loose tolerance could admit anything. Proposed: state
  a ceiling, or require the tolerance to be sealed before the holdout is read. Default: FW-17.04 and FW-17.05 seal it
  with the fit/holdout split, before any holdout outcome is read (A13).
- **The surrogate form is unstated.** Proposed: none needed if any declared form is acceptable. Default: FW-17.04
  accepts any declared form fitted only at its own protocol strain, dwell, recovery time and environment.

### FW-18

- **G-DUR-50's measured arms have no closure tolerance.** The computed arms close "to 1e-12 relative" (§9.8), but no
  tolerance is stated for the measured arms. Proposed: state in G-DUR-50's phase cell that the measured arms close
  "within the declared measurement error", as §39.2 and INV-DUR-61 say for surface transitions, with the error
  propagation named. Default in force: FW-18.03 uses the records' propagated declared error with no inflation.
- **Arm (b) has no planted defect.** PD-153 is defined on the drying arm (ethanol kept, or the film reset), and
  BD-354.06 plants it on arm (a) only. Proposed: add a plan PD for arm (b), such as a ledger that drops the wipe
  reservoir. Default: FW-18.05 plants that mutant as a refusal check on `FCHEM-DUR-SURFACE-MASS-UNCLOSED` and says it
  is not a plan PD.
- **Arm (a) can be non-discriminating on real data.** If the dried film does not differ from its unexposed twin
  beyond measurement error, PD-153's "reset to unexposed" variant cannot fail. Proposed: state that the arm then
  reports "not discriminating" and is not live. Default: FW-18.04 records that and never reports PASS.
- **The exposure data have no named source.** The Opens-on cell says "exposure data"; §54.5 asks for "exposure
  markers for J-B-05" and MVC-2 is conditional on OPEN-OWN-06. Proposed: name the source, or tie it to MVC-2. Default:
  FW-18.01 records whichever source exists, and the row stays unopened without one.

### FW-19

- **"One new worker request kind" conflicts with §43.6.** §20A.5, OPEN-RUNG-40 and the §56.6 row say the 1-D path
  "lowers through `worker.call` as one new worker request kind under the ≤ 12 ratchet". §43.6 (R3X review, AR09,
  AR20) says "The seven request kinds stay as the transport's control verbs", and that scientific operations are
  "declared in versioned, typed capability manifests returned by `Describe` ... never a new frame kind". Proposed:
  reword §20A.5, OPEN-RUNG-40 and the row to "one new capability-manifest operation (or, if the ADR rules it, one
  request kind)". Default in force: FW-19.01 records the form the ADR chose; FW-19.02 implements that form, and adds a
  ratchet edit only for a new kind.
- **The opening condition makes the Closes-on `Unavailable` clause moot.** The row opens only when "an admitted
  worker is available on a BD-606-qualified runner", yet it closes with "runner-dependent measurements are
  `Unavailable` until the host qualifies". Proposed: say whether the in-process work (contract types, adapter, MMS
  declarations, lab-replay tests) may start on the ADR alone. Default: the row does not open without both conditions
  (§56.6: nothing starts before the condition holds), and each child still lists any runner-dependent arm whose host
  is not qualified at run time as `Unavailable`.
- **G-RUNG-40's rescoring has no data condition.** Rescoring on spatial routes needs route clusters that no analysis
  sealed before the spatial predictions has opened (§20A.6's seal rule), but the row's Opens-on cell names no data.
  Proposed: add "OPEN-DATA-40 untouched route clusters" to the Opens-on cell. Default: FW-19.10 records "rescoring
  unmeasured" below the cluster floor, and BD-307's M2 KILL-RUNG-40 records stand.
- **The foam half of the path has no gate of its own.** G-RUNG-491's M3 arm covers the film only. `Spatial1D` for the
  J-A slab or coupon rise (the ADR's consumer) is checked only through G-RUNG-41 and G-RUNG-40. Proposed: a known
  answer for the 1-D foam slab, such as a Bi → 0 limit against the 0-D core trace. Default: FW-19.05 tests that limit
  and mirror symmetry as property tests, which are not a plan gate.
- **The bubble population on the 1-D path is unspecified.** §20A.5 defers mould geometry, venting and flow to UA-41,
  but says nothing about cell-size moments per cell. Default: FW-19.05 keeps BD-303's lumped moments, and refuses
  `FCHEM-RUNG-PROCESS-SPATIAL` for any output that needs a resolved population.

### FW-20

- **G-RUNG-42 has no effect size, power, unit or decision rule.** KILL-RUNG-41 fires on "no powered improvement", but
  G-RUNG-42 (§50.2) gives only "Sealed test record". Proposed: state the minimum useful improvement per objective, the
  power target, the decision rule and whether the comparison is predicted-only or needs physical coupons. Default in
  force: FW-20.05 seals these before any objective is read, on predicted objectives under propagated uncertainty; a
  plan that cannot reach its sealed power is recorded `Underpowered`, which FW-20.06 records as `UNMEASURED-KILLED`.
- **The interface-resistance card has no protocol and no validation test.** The Opens-on cell needs "a measured
  interface-resistance card", and §26.3 says the slot is "validated separately", but neither names a PROT card or a
  validation test. Proposed: name them. Default: FW-20.02 uses the card's own specimens and replicate scatter as its
  validation, and refuses points outside its measured axes (`FCHEM-PROT-OUT-OF-BOX`).
- **"Equal" inventory has no tolerance.** Default: FW-20.03 uses exact equality in the inventory's own units and
  records the rounding.
- **G-RUNG-42 has no planted defect.** Default: FW-20.05 plants two refusal checks, an over-inventory layered design
  and interface resistance folded into bulk k, and says they are not plan PDs. Proposed: register them as PDs.
- **The row has no worker or host condition.** §26.5 says J-A's "compliance and touch atoms run on closed-form and
  worker chains", and layered conduction goes through fs-thermal in the worker, but the row names no host condition.
  The parent's note on FW-16 raised the same gap. Default: §56.6's host-dependent rule applies, so worker-chain
  predictions are `Unavailable` under no-runner (FW-20.04, FW-20.05, FW-20.07).

### FW-21

- **A07 is the fourth capped lane at M3, yet FW-21 closes on G-IO-40.** §28A's order puts A02, A05 and A08 first, the
  cap is three, and A10, A04 and A09 have no M3 entry records. That leaves A07 `CAP-QUEUED` until a slot frees.
  §54.5 says "then A07's workbench" without saying when. Proposed: state when a capped slot frees, or record a
  phase-review ruling that lets A07 in at M3. Default in force: FW-21.01 frees a slot only at a recorded
  continuation decision or shelving. FW-21.14 records A07's queued state and builds nothing. FW-21.17 lists
  G-IO-40 as pending, never PASS, and the epic stays open.
- **X05 opens on G-GYM-62, which closes in a later row (FW-38).** No edge is allowed, so FW-21 cannot wait on it
  structurally. Proposed: move G-GYM-62's identifiability arm earlier, or move G-GYM-511 (synthetic) to the FW-38 row.
  Default: FW-21.01 and FW-21.16 check for the G-GYM-62 record when they start. X05 stays not opened until FW-38's
  record exists, and FW-21.17 lists G-GYM-511 as pending.
- **PD-437's fixture direction.** COVERAGE_CLOSURE assigns PD-437 to FW-38 and says FW-21 reuses it, but FW-21 runs
  first and its G-GYM-43 arm (a) needs the fixture. Default: FW-21.06 builds the ED-17 fixture and the PD-437 mutant
  from §26.6's computed values and registers them by digest. FW-38's G-GYM-62 arm (b) reuses that digest.
- **"Knob-flip live" (A02's entry) has no owning bead.** BD-108.01 leaves `eval.knobflip` to "their gym beads", and
  no BD row mints it. Proposed: name the bead that lands `eval.knobflip` (IW-13, M2 in the idea table). Default:
  FW-21.01 accepts A02's entry only when the verb is registered with a passing receipt. Otherwise A02 is recorded
  `design (unfunded/gated)`.
- **The compiler's tangents and adjoints.** §28A.1 routes them "through §37.6's typed sensitivity product over
  FCHEMWK". That product is qualified in the later typed-sensitivity row (FW-43), which names A01's compiled
  operators as its first consumer. Yet G-GYM-43 arm (c) at M3 checks compiled derivatives. Proposed: state that
  in-process declarations derive tangents in `fchem-ir`, and that only cross-scale tangents wait for §37.6. Default:
  FW-21.03 does exactly that. Worker-crossing operators are `Unavailable` under no-runner.
- **G-GYM-511's "Sound" enclosure.** §26.6 computes the set minima "by a linear program over nonnegative spectral
  weights on a dense τ grid". A grid restriction shrinks the feasible set, so the grid minimum can lie above the true
  infimum, and it is therefore not an outer enclosure of every compatible spectrum. Proposed: require an off-grid
  error bound, or an enclosure method that covers continuous τ. Default: FW-21.16 labels the result `Sound` only with
  a §45.5 `CertifiedEnclosure` receipt that bounds off-grid spectra. Without one the result is `Sampled` and certifies
  nothing.
- **Several sealed quantities have no plan values.** These are G-GYM-43 (a)'s world count and binomial tolerance,
  G-GYM-41's battery and BET-43's "declared share", G-GYM-42's comparison statistic and false-recovery rate,
  G-GYM-510's task count ("multiple tasks"), G-GYM-511's OC-envelope seed count, false-failure count and power, and
  BET-181's reviewer design. Proposed: state them, or state who seals them and when. Default: each gate child seals
  them before its run. An unsealed value counts as a miss, and BET-43's share counts as unmet.
- **ED-23 and ED-24 inside A01's experiment selection.** These are the material-flow descendants and the joint
  calibration actions, and they belong to the later FW-45 row (G-GYM-530 and G-GYM-531). Default: FW-21.05 offers
  those action kinds with only their §27.4 base specification and makes no G-GYM-530 or G-GYM-531 claim.
- **G-GYM-42's "VOI on one model" baseline when G-GYM-08 did not admit `eval.voi` for the objective.** Default:
  FW-21.12 records that comparison unscored and judges the arm against the gap ladder only.

### FW-22

- **K-PROMO endpoints cannot pass at M3.** G-RUNG-140 allows "a K-PROMO receipt for a threshold", but K-PROMO is
  "Deny-all until K-OBS is live and G-CLM-05 passes" (§7.1), and that gate is in the later live endpoint-validation
  row (FW-41, M4). Proposed: state that threshold endpoints are scored at M3 only for utility, and that their
  endpoint-risk record waits for FW-41. Default in force: FW-22.03 records no `EndpointValidation` for a K-PROMO
  endpoint at M3.
- **How an `EndpointValidation` is issued under the production policy is unstated.** BD-459 proves the receipt
  boundary only on a test-only fingerprint, and "production policy stays deny-all (OPEN-CLM-01)". Proposed: state
  which production policy admits a GR-2 or GR-3 endpoint grant at M3. Default: FW-22.03 admits the grant only where
  the policy in force admits its kind. Otherwise it keeps the passing record together with the policy's refusal and
  never shows the grant as live.
- **The refusal for using an endpoint grant outside the scored thickness, mould, mixing and scale is unnamed.**
  G-RUNG-40 names `FCHEM-RUNG-OUT-OF-DOMAIN` for SRP slots, but no code is given for the chain's endpoint grant.
  Default: `FCHEM-CLM-ENDPOINT-SCOPE`, the NL-70 scope refusal.
- **A digest mismatch at scoring time has no refusal.** Default: FW-22.02 records the run as ineligible with both
  digests and scores nothing.
- **Product predictions may not need a seal of their own.** If the chain is deterministic, sealing the pipeline
  digest fixes the predictions. Default: FW-22.02 seals the predictions with `predict.seal` as well, before any
  product outcome opens.

### FW-23

- **No one owns the "one frozen analysis".** It is shared by two epics: G-RUNG-140 is scored in FW-22, and arm (r)
  in FW-23. Proposed: name the record that holds the joint analysis. Default in force: each epic scores its own part
  at the level the sealed joint plan allocates, and FW-23.04 records the joint analysis by citing FW-22.03 and
  FW-22.04. FW-23 may depend on FW-22, but not the reverse.
- **Contaminated clusters have no exclusion rule.** EP-24 requires the screen, but the plan does not say what a
  flagged cluster does. Default: FW-23.02 excludes it from arm (r) and records the exclusion.
- **The unequal-budget comparison has no PD of its own for G-GYM-40.** PD-266 is G-GYM-45's. BD-309 checks that the
  paired inputs and budgets match. Default: FW-23.03 and FW-23.04 run a planted unequal-budget comparison as a
  refusal check and say it is not a plan PD.

## Questions for the lead

Each question states the fail-closed default used until the lead rules.

### Cross-cutting

- **Do the three skipped §56.6 rows (37, 48, 49) get forward epics, and under which ids?** Default used: none exist
  in this round; no FW-01 to FW-23 child depends on them, and a child needing their work names the row in Inputs.
- **Should a citing close-out get an edge to a later epic's close-out once that epic is decomposed?** Default used:
  no edge; the close-out lists the item "cited when FW-MM closes" and is never PASS while the record is missing.

### FW-01

- **`ForceFieldRef` type versus its identity gate.** §17.1 sketches `ForceFieldRef` with `variant_id`, and FW-01's
  parity arm runs "at one `ForceFieldRef.variant_id`", while row 36 owns "`ForceFieldRef` with `variant_id`
  (ADR-061)". Default used: FW-01.03 provides the type and fields; FW-36 owns CG2-60, INV-RUNG-61 and ADR-061.
- **NVT/NPT verification runs before FW-36's ensemble records.** Default used: CG2-04 and CG2-05 (FW-01.08) run as
  code-path checks and are never PASS until FW-36's CG2-61 and CG3-60 records exist at the run's convention vector.

### FW-02

- **Which record closes G-RUNG-05 for FW-02's opening?** FW-01.14 closes on the pre-S17 G-RUNG-05 members while FW-36
  owns the new ones (notes_FW-01.md). Default used: FW-02.01 opens on FW-01.14's G-RUNG-05 record; a slot whose
  verification needs a FW-36 member (for example an NPT ensemble record) is not attempted until FW-36 closes.
- **The W1 narrow single-run exception is a DERIVATION (§17.4).** "One 5 ns W1 CED replica might fit one run at the
  8-core target" is unmeasured. Default used: FW-02.01 records W1's envelope class from a timing receipt, and FW-02.05
  treats the full 3 × 5 ns × 3 design as a campaign (dry-run feasibility report under the OPEN-OWN-02 default).

### FW-03

- **G-ID-07's SD-tag arm when `fchem-io` is unopened.** BD-149 may close on a D-009 deferral, which leaves no SDF
  reader, while G-ID-07 is due at M3 and names `fchem-io`. Default used: FW-03.06 records the arm "deferred with
  `fchem-io`", never PASS, and G-ID-07's record names it, so G-ID-07 is not green while the arm is deferred.
- **PROT-PERM-01's journey stage.** No journey names PROT-PERM-01 (PROT-COMF-60, FW-38, is the only named
  `diffusion_cell` consumer). Default used: FW-03's end-to-end tests run bead-owned fixtures with `journey` = `null`;
  no journey claims permeation until one names the card.

### FW-04

- **J-A-04's mechanism cards.** The plan never says that J-A-04's discrimination needs new mechanism cards. J-B's
  cards come through BD-147 and BD-506, but no bead writes the compression-set cards. Default used: FW-04.02 writes
  the three cards as signature-only cards and builds no chemical-set law (§38.2 row 8b: "Not built before a
  discriminating test").

### FW-05

- **"As a regression" cadence.** The plan does not say whether the regression runs on every merge or only as the
  envelope run. Default used: one seeded draw per arm runs on every merge as the CGR-06 code-path check (FW-05.02,
  FW-05.03). The full envelope run (FW-05.04) is the gate, and its receipt must be current at the closing revision
  (§49.3 rule 7).

### FW-06

- **Is KILL-WEDGE-07 scoped per library?** The trigger reads "frankentorch or frankenjax fails". §54.0 rule 7 scopes
  consequences to what was tested. Default used: FW-06.09 fires the kill if either library fails any check, names
  that library and check, and applies the whole fallback (ML surrogates and MLIPs off the critical path).
- **What makes a G-GYM-09 positive-arm receipt "current"?** The plan gives no validity window. Default used: FW-06.07
  counts a receipt as current only if it ran under the live fingerprint at a revision no older than the last change to
  `fchem-admit`, `fchem-ledger` or the witness policy.
- **Which unmeasured status fits KILL-CLM-02 with no approved witness?** Default used: FW-06.08 records
  `UNMEASURED-KILLED` with `OperationallyBlocked` when no witness was approved, and `AwaitingAcquisition` when one was
  approved but its live run had not completed by month 18.
- **Which property families does G-CLM-01 score, and from which measured series?** Default used: FW-06.01 lists the
  eligible families and their pair sources; a family with no powered design is recorded `Underpowered` or
  `Unavailable`, and KILL-GYM-03's dated no-measurement rule (E036) applies to it.

### FW-07

- **May SRM-MLIP enter after KILL-WEDGE-07 fires?** The fallback is "ML surrogates and MLIPs stay off the critical
  path"; the lanes are already off it. Default used: FW-07.06 does not enter while the fallback is in force, and
  records `design (gated)` with the trigger "a passing KILL-WEDGE-07 benchmark rerun".
- **Is GF-72 owed when SRM-PF's consumer is claimed but SRM-PF does not graduate?** G-RUNG-51 says "due when a phase
  claims that provider"; the Closes-on cell says "if SRM-PF graduates". Default used: FW-07.08 runs whenever the
  provider is claimed, and SRM-PF cannot graduate without it.
- **Who owns the SR3 and ADR-063 module halves of G-WEDGE-04 row 5?** Default used: FW-07 records the SRM lanes only;
  the SR3 lane (FW-01/FW-02) and the modules (FW-37 and the module epics) record theirs for the M4 exit.

### FW-08

- **Does an OPEN-OWN-06 ruling that names a qualified `BlindedArchive` partner and no lab start MVC-2?** §34.5 asks
  "Prospective lab batch or qualified `BlindedArchive` partner", but MVC-2 is defined as lab coupons. Default used:
  FW-08.01 runs MVC-2 only for a funded prospective lab batch, and the archive enters through FW-09's cohort
  qualification.
- **Do MVC-2's sealed predictions count toward BET-23?** BET-23 asks for ≥ 10 sealed-then-scored predictions in one
  family by month 24. Default used: FW-08.08 counts MVC-2 predictions only for BET-23's named family.

### FW-09

- **Does FW-09.05 wait for KILL-CLM-02 at month 18?** FW-09 is "M3, before acquisition or archive access", and
  KILL-CLM-02's fallback makes ER-V unreachable in-plan. Default used: FW-09.05 depends on FW-06.08, so the
  dispositions are written after the month-18 record; qualification and sealing (FW-09.01–.04) do not wait.
- **Which unmeasured status fits a regime with no cohort source?** Default used: `UNMEASURED-KILLED` with
  `Unavailable` (no source), or with `Underpowered` (too few independent blocks), never `MEASURED-MISS`.

### FW-10

- **Does FW-10.01 wait for FW-09's close-out or only FW-09.05?** Default used: FW-09.06 (FW-09's exit), which also
  carries KILL-CLM-02 (FW-06.08) to row 4.
- **Is G-CLM-71's M4 arm FW-10's or FW-41's?** G-CLM-05's §6.9 row includes the `OptimizerSelected` refusal
  ("G-CLM-71's M4 arm"), while FW-41 closes on "G-CLM-71 and G-CLM-72 live arms". Default used: FW-10.02 tests the A12
  refusal as part of K-PROMO, and the live G-CLM-71/72 arms stay FW-41's.

### FW-11

- **Should the unmeasured arms carry a hard edge to FW-08's close-out?** `UNMEASURED-KILLED` at month 24 needs
  MVC-2's status, but a measured decision should fire "when data exist". Default used: no edge; FW-11.05 and FW-11.06
  read FW-08's records in Inputs on the unmeasured branch only.
- **What portfolio action does a fired KILL-WEDGE-13 or KILL-RUNG-08 record?** No decision policy is registered.
  Default used: `Stop` on a fired kill and `Continue` otherwise, each with its re-entry condition stated.
- **Is a mix of measured failures and no-evidence families a measured kill?** Default used: `UNMEASURED-KILLED`
  (FW-11.06), so a missing measurement is never a measured miss (E036).

### FW-12

- **Is OPEN-WEDGE-09 FW-12's to rule on, given its deadline is the M4 review (month 24)?** Default used: FW-12.07 is
  an owner-ruling child that records the ADR from the M4 review or the default governing (§53.0 rule 4), with no edge
  to an M4 bead.
- **Should FW-12.01 depend on FW-08.08 (MVC-2 sealed) instead of FW-08.01?** The series run on MVC-2's coupons, but a
  checkpoint forecast must be sealed while the series runs, long before the corpus seal. Default used: FW-08.01 (the
  branch) on FW-12.01 and FW-08.04 (ingest) on FW-12.02.

### FW-13

- **Should FW-13.05 (the final archive) wait for FW-12's close-out?** The archive covers "final journey receipts" at
  month 36, including J-A-05's, but the plan states no edge. Default used: no edge; FW-13.05 reruns any stale journey
  at the exit revision.
- **Is a second look ever allowed?** §9.6 says a sequential path "needs its own approved CR-07 test and receipt", and
  none is registered. Default used: FW-13.03 runs the fixed one-look design only, and a second look refuses.

### FW-14

- **FW-14.01 depends on the FW-12 epic, not its close-out child.** G-WEDGE-05 is FW-12's Closes-on, and FW-12 had no
  children when FW-14 was applied. Default used: the epic edge. By containment it covers the same subtree. Narrow it
  to FW-12's close-out once that child exists, if preferred.
- **Can FW-14 close on the default before any package work?** Default used: yes, when no pair opens. The children
  quantify over open pairs and record "not opened" otherwise, and FW-14.10 accepts the recorded default. If a pair
  opens, FW-14.09 waits for FW-14.08's gate record.

### FW-15

- **Who chooses physical actions before calibration?** §26.5 says the agent chooses among the proposals and that the
  gap ladder is the default policy. Default used: the deployed policy, the gap ladder and both baselines all propose
  at every step and are recorded. The agent chooses, and no physical VOI number is reported until FW-15.05's record.
- **No edge to FW-08 (MVC-2).** Either MVC-1 or MVC-2 suffices. Default used: FW-15.04 checks for an available
  campaign as an opening precondition instead of depending on FW-08.

### FW-16

- **Does OPEN-RUNG-50's default ruling permit the local fallback?** The default reads "no coupled-transport claim";
  the row reads "else a 1-D local fallback". Default used: under the default ruling the fallback is built and gated,
  and no coupled-transport claim is emitted unless the ruling names an owner (FW-16.01, FW-16.05, FW-16.07).
- **Is the kernel built when the upstream route is taken?** Default used: yes. FW-16.03's kernel is the fixture
  reference for G-RUNG-51's arm on either route.

### FW-17

- **Do both routes run when both open?** Default used: yes. The worker route and the surrogate route are independent
  providers, FW-17.05 admits each one that passes, and BD-351's router serves a request from whichever provider's
  admitted domain contains it.

### FW-18

- **Is G-DUR-50's arm (c) (sealed reversible repartition) a measured arm?** §56.6 names only the exposure-and-dry and
  oil-wipe arms, while §9.8 says "measured-card arms M3" without naming them. Default used: arm (c) stays computed at
  M2 (BD-354.06), and FW-18.06 only reruns it as a regression.
- **Which refusal fires for a measured residual?** INV-DUR-61 gives `FCHEM-DUR-SURFACE-MASS-UNCLOSED` for an unbooked
  surface removal, and arm (d) gives `FCHEM-DUR-TRANSITION-UNDECLARED` for an unbooked bulk loss. Default used:
  `FCHEM-DUR-SURFACE-MASS-UNCLOSED` at surface, wipe or other removed reservoirs, and
  `FCHEM-DUR-TRANSITION-UNDECLARED` in the bulk, medium or vapour balance (FW-18.03).

### FW-19

- **Does GF-76 on the profiled path declare the fixed-domain form?** GF-76 is defined at a fixed thickness, while
  §20A.5 requires each drying run to declare §16.4's kinematic form or a fixed-domain swelling-strain bound. Default
  used: FW-19.08 declares the fixed-domain form as GF-76's fixture definition, and the J-B film-cure e2e declares a
  moving-domain form (FW-19.06).
- **Which MMS orders and levels apply to the coupled-source rows?** CG1-01 states its gate as |p_obs − p_th| ≤ 0.2 on
  ≥ 4 levels, with PD-03's values for its own fixture. Default used: FW-19.04 uses the same gate, plants PD-03's form
  on the coupled source, and computes each new row's p_th and error values when the row is declared.

### FW-20

- **Is KILL-RUNG-41 recorded if the row never opens?** The epic's rule is that nothing starts before the Opens-on
  condition holds, while §51.0 fires a deadline kill that has not been measured by its date. Default used: FW-20.06
  has no opening precondition and records KILL-RUNG-41 at month 18 in every case, as `UNMEASURED-KILLED` with its
  fallback when G-RUNG-42 did not run.

### FW-21

- **When does a capped lane free its slot?** It could be when its acceptance record exists mid-tranche, or only at
  its tranche-end continuation decision. Default used: only at a recorded continuation decision or shelving.
- **Can FW-21 close while G-IO-40 (A07 `CAP-QUEUED`) or G-GYM-511 (X05 not opened) is pending?** Default used: no.
  The close-out lists each item as pending with its owner and trigger, and the epic stays open.
- **Where does lane state live?** It could go in BD-310's `docs/delivery/lanes-28a.md` or in a separate FW-21 record.
  Default used: a separate append-only FW-21 record that cites `lanes-28a.md`, with BD-310's file unchanged.

### FW-22

- **Is the eligible-cluster floor per endpoint set by the joint allocation?** Under §20A.6's rule the floor is 6 at
  k = 3 and 7 at k = 6, not G-RUNG-140's "≥ 5". Default used: each endpoint uses the floor that BD-306's sealed plan
  states for its allocated per-test level. An endpoint below its floor is recorded unmeasured.

### FW-23

- **Does arm (r) depend on FW-22.02 when its family is J-B on clusters that are not shared?** Default used: the edge
  stays. The FW-22.02 run (the sealed chain) is an input only where clusters are shared, and a J-B arm on disjoint
  clusters cites it as not used.

## Notes for the lead

On DECOMPOSE_BRIEF.md's "Forward epics (FW-NN)" section:

- **Where the Decomposition goes.** The section does not say where `## Decomposition` sits in an FW epic body. I put
  it directly above `## Plan references`, with every other byte of the body unchanged.
- **Earlier forward work only.** The rule works, but it leaves close-outs waiting on later epics with no edge (see
  the cross-cutting proposal). The section could say how such an item is written; I used "cited when FW-MM closes"
  in the close-out, plus a proposal.
- **Drop-nothing for FW epics.** `contain --check` does not cover FW epics. My helper ran the same token pass
  (`import_beads.tokens`) over each epic's Work, Opens-on and Closes-on cells against the union of its children's
  bodies. Adding FW epics to `contain --check` would make that check repeatable.
- **Coverage-closure rows.** Nothing in lint checks that a COVERAGE_CLOSURE.md item whose Owner is an FW epic appears
  in one of its children. My helper refused to apply an epic until it did; a lint check would hold that for all
  rounds.
- **Labels.** The section names no group label for FW children, so they carry only `kind:`, the epic's `phase:` and
  one `wp:` per Work-packages entry.
- **Opening preconditions with no bead** (a lane's entry gate, an owner ruling, a funded lab) went into each child's
  Inputs as preconditions, as the section says. Host-dependent rows record worker arms `Unavailable` under no-runner.
- **Log order.** The epics ran in blocks, at most two subagents at once, so the lines under "Epics, appended as each
  is finished" are in the order each epic finished, not in FW order.

## Final check outputs

Run from the repository root with `RUST_LOG=error`, after the last epic was applied.

```text
$ python3 -I docs/delivery/import_beads.py verify COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md   (exit 1)
issues by kind: child 1992, fw 46, fwchild 272, plan 258, wp 41
plan: 258 beads, 689 edges; br: 2609 issues, 689 blocks edges between BD issues
VERIFY FAILED
 - BD-022 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-023 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-024 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-025 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-026 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-027 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-028 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-029 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-030 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-031 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-032 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-033 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-034 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-037 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-038 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-040 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-041 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-042 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-055 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-056 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-057 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-058 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-059 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-060 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-061 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-062 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-063 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-064 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-065 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-066 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-067 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-068 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-069 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-073 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-074 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-081 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-082 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-083 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-084 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-085 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-086 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-087 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-088 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-089 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-090 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-091 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-092 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-093 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-103 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-104 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-105 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-106 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-107 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-108 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-109 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-110 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-111 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-112 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-113 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-115 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-121 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-122 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-123 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-124 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-126 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-135 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-136 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-137 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-138 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-139 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-140 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-141 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-158 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-159 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-160 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-161 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-162 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-163 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-164 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-172 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-173 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-180 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-182 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-185 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-186 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-188 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-189 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-190 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-191 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-193 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-300 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-301 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-302 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-303 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-304 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-305 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-306 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-307 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-308 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-309 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-310 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-311 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-352 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-353 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-354 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-403 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-404 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-450 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-451 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-452 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-453 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-456 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-500 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-503 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-506 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-550 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-554 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-555 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-559 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-561 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-600 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-602 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-603 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-604 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-605 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-608 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-610 has children, so it must be an epic, is feature (import_beads.py nest)
 - BD-675 has children, so it must be an epic, is feature (import_beads.py nest)
```

```text
$ python3 -I docs/delivery/import_beads.py lint COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md   (exit 0)
lint: 258 beads; 258 pass; 0 still skeletons; 0 with problems
lint (hierarchy): 263 of 258 plan beads decomposed; 2264 children; 0 with problems
```

```text
$ br dep cycles --json --lock-timeout 60000   (exit 0)
{"cycles":[],"count":0,"active_count":0,"archived_closed_count":0,"total_count":0,"blocking_only":false,"include_closed":false,"scope":"active"}
```

PASS BEADS D1f cc_f1 DONE
