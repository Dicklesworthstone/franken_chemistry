# Round D1f, agent cc_f3: forward-epic decomposition (the FW epics cc_f2 left, plus FW-47 to FW-49)

Brief: `planning/beads/DECOMPOSE_BRIEF.md` ("Forward epics (FW-NN)" and every general rule), with the plan-fidelity
rules of `planning/beads/BEADS_BRIEF.md`. Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29.

Method: cc_f2's helper and house style, unchanged except for the partition path (`cc_f3/mk.py` and
`cc_f3/CONVENTIONS.md` in the session scratchpad). One spec directory per FW epic (`cc_f3/FW-NN/`: one file per child
with front matter, body and acceptance list, plus `decomposition.md` and `notes.md`). Before any write the helper
checks numbering, title prefix, starred headings in template order, lines of at most 118 characters outside tables,
no code span split across lines, at least two acceptance items, one child `kind:`, the edge rules (earlier siblings,
any plan bead or child, existing forward work, never the own epic), a last close-out child of `kind:receipt` that
depends on every sibling, the Decomposition table both ways, a drop-nothing pass (`import_beads.tokens`) over the
epic's Work, Opens-on and Closes-on cells, and that every `COVERAGE_CLOSURE.md` row the epic owns is named by a
child. It creates the children with `br create --parent <FW id>` (no epic-to-child edge), inserts `## Decomposition`
above `## Plan references` with every other byte asserted unchanged (`br update --description-file`, never
`--force`), and appends the notes line once. Labels: one `kind:`, the epic's `phase:`, one `wp:` per Work-packages
entry. Priority: the epic's. Work split: cc_f3 itself and at most two subagents at once.

Baseline before any write: verify fails only on BD-125 (another agent's bead, needs `nest`); lint 258 pass, 0
problems; hierarchy: 2342 children, one problem (BD-143, another agent's bead, in progress); no cycles; 272 FW
children (FW-01 to FW-24, FW-26 to FW-32, FW-35); none in this partition.

## Partition

`planning/beads/partitions/D1f_cc_f3.txt` (17 forward epics):

FW-25 `fc-fw-25-f4w9`, FW-33 `fc-fw-33-0vkd`, FW-34 `fc-fw-34-fgik`, FW-36 `fc-fw-36-h434`, FW-37 `fc-fw-37-rwtk`,
FW-38 `fc-fw-38-qjgm`, FW-39 `fc-fw-39-r8jk`, FW-40 `fc-fw-40-9sch`, FW-41 `fc-fw-41-c92q`, FW-42 `fc-fw-42-z5sx`,
FW-43 `fc-fw-43-5jqh`, FW-44 `fc-fw-44-5xyf`, FW-45 `fc-fw-45-goc5`, FW-46 `fc-fw-46-jcvo`, FW-47 `fc-fw-47-n9b9f`,
FW-48 `fc-fw-48-87c4l`, FW-49 `fc-fw-49-btzc4`.

## Epics, appended as each is finished

- FW-39 (`fc-fw-39-r8jk`): 8 children (FW-39.01–.08); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-39.
- FW-36 (`fc-fw-36-h434`): 10 children (FW-36.01–.10); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-36.
- FW-45 (`fc-fw-45-goc5`): 11 children (FW-45.01–.11); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-45.
- FW-42 (`fc-fw-42-z5sx`): 6 children (FW-42.01–.06); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-42.
- FW-47 (`fc-fw-47-n9b9f`): 5 children (FW-47.01–.05); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-47.
- FW-43 (`fc-fw-43-5jqh`): 9 children (FW-43.01–.09); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-43.
- FW-38 (`fc-fw-38-qjgm`): 12 children (FW-38.01–.12); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-38.
- FW-48 (`fc-fw-48-87c4l`): 8 children (FW-48.01–.08); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-48.
- FW-44 (`fc-fw-44-5xyf`): 9 children (FW-44.01–.09); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-44.
- FW-49 (`fc-fw-49-btzc4`): 6 children (FW-49.01–.06); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-49.
- FW-37 (`fc-fw-37-rwtk`): 11 children (FW-37.01–.11); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-37.
- FW-40 (`fc-fw-40-9sch`): 7 children (FW-40.01–.07); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-40.
- FW-41 (`fc-fw-41-c92q`): 7 children (FW-41.01–.07); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-41.
- FW-46 (`fc-fw-46-jcvo`): 13 children (FW-46.01–.13); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-46.
- FW-25 (`fc-fw-25-f4w9`): 15 children (FW-25.01–.15); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-25.
- FW-33 (`fc-fw-33-0vkd`): 9 children (FW-33.01–.09); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-33.
- FW-34 (`fc-fw-34-fgik`): 10 children (FW-34.01–.10); Work, Opens-on, Closes-on and coverage rows covered; mk.py check 0 problems; verify and lint report nothing on FW-34.

## Proposals

Merged from each epic's `notes.md` (scratchpad `cc_f3/FW-NN/notes.md`), in partition order. Nothing here changes the
plan or a plan bead; each item is for the owner or the next round.

### FW-25
- FW-25-P1 (plan defect): the epic's title names only "A05 blinded physical challenges" while its Work cell covers
  A05, A06, A09, A10, the longitudinal arm, franken_threed views and every lane's tranche-end state. Proposed: a title
  naming the M5–M6 lane arms. (Title not changed: plan-bead titles are fixed.)
- FW-25-P2 (missing cell item): A09's acceptance (§28A.1) lists "G-GYM-510 multi-task arm (X02)" and G-GYM-510's
  phase is "M4–M5 flagship/A09", but FW-25's Closes-on omits it and no other bead owns the A09 arm (FW-24.06 is the
  flagship arm, FW-21.15 the synthetic arm). FW-25.08 carries it. Proposed: add "G-GYM-510 (A09 arm)" to row 25's
  Closes-on.
- FW-25-P3 (owner): A06's "M4 design" (§28A.1) has no M4 owner; FW-24.01 enters A01, A03, A04, A08 and A10 only.
  FW-25.04 builds the design machinery once OPEN-OWN-41 authorizes it, matching OPEN-OWN-41's "design frozen in M4".

### FW-33
- FW-33-P1 (missing row): KILL-GYM-494 shelves "the workbench ... with its grammar and harness (ADR-063)", but §54.9's
  module table has no workbench row. FW-33.01 and FW-33.08 record its shelved form in A05's lane record and BD-175's
  portfolio record. Proposed: add a §54.9 row for A05's model-revision workbench.
- FW-33-P2 (missing PD id): G-GYM-494's "planted selector that picks one by marginal fit" and its "planted
  non-conserving or dimensionally inconsistent proposal" have no PD ids. FW-33.03 and FW-33.05 name them by
  description. Proposed: mint PD ids in App. K.
- FW-33-P3 (missing code): §28A.1 says the grammar proposes "a small declared number" of candidates but names no
  refusal for a request above it. Proposed: a `FCHEM-GYM-` code in §29.6; until then FW-33.02 records the refusal
  without a code.

### FW-34
- FW-34-P1 (missing owner): no bead builds `annex/fchem-gymnasium`, yet KILL-GYM-05 ("When the annex runs") and
  G-RUNG-495's control arm need it. FW-34.04 builds its process-control task interface and bandit-adapter shrunk form
  as the minimum the control arm needs. Proposed: name the annex's build in §56.6 row 34's Work cell, or in its own
  row.
- FW-34-P2 (missing code): §29.6 has no refusal for a formulation-edit step offered as the annex's task unit
  (NONGOAL-08). Proposed: a `FCHEM-GYM-` code; until then FW-34.04 raises a typed construction error.

### FW-36
- FW-36-P1 (missing recorder ruling): §54.9's module table names "The M3 SR3 bead" as `SpatialCure`'s recorder and
  KILL-RUNG-150 falls at the M4 exit (month 24), so FW-36 (an M3 row) cannot close until the M4 exit; FW-01.14 waits
  on FW-36's close for four G-RUNG-05 members that exist at M3. Proposed: in FW-01.14, cite FW-36's member records
  (FW-36.02, .03, .04, .07, .08) rather than the epic close; or move the KILL-RUNG-150 decision to the M4 exit-record
  bead. Default in force: FW-36.09 holds the decision and FW-36 stays open until then; FW-36.10 states that it does
  not wait on FW-01.14.
- FW-36-P2 (undefined comparison owner): KILL-RUNG-150's evidence includes "G-RUNG-06 record" of `SpatialCure`
  against the graph-first builder on held-out measured data, but no row or bead runs that comparison. Default in
  FW-36.09: it runs it through BD-117's machinery when data exist, else records the absence (UNMEASURED-KILLED,
  `Unavailable`). Proposed: name it in the §54.9 row's Gates cell.

### FW-37
- FW-37-P1 (methods left open): §18.5 marks the SR3 rate methods "forward-flux or transition-path sampling for rates
  [U methods]". Default in FW-37.03: the first implemented method is named in the module identity and any other
  refuses. Proposed: name the first method in §18.5 or in the bead minted at host admission.
- FW-37-P2 (unnamed refusal): §18.5 says the reduced forms run "where their validity tests pass" but names no refusal
  for a form without its passing test. Default in FW-37.05: `FCHEM-RUNG-OUT-OF-DOMAIN`. Proposed: name the code in
  §18.5.

### FW-38
- FW-38-P1 (cell names the wrong bead): the Opens-on cell says "The `diffusion_cell` row (BD-152)", but BD-152 only
  reserves `diffusion_cell` (BD-152.01); the kernel lands in §56.6 row 3 (FW-03.01, which opens on BD-152). Proposed:
  "The `diffusion_cell` row (§56.6 row 3, opened by BD-152)". Default in force: FW-38.01 depends on FW-03.01.
- FW-38-P2 (recorder at M4, row at M3): the three §54.9 modules name "The M3 bead from §56.6" as recorder, and their
  kills fall at the M4 exit, so FW-38 stays open to month 24; FW-21.16 and FW-24 wait for G-GYM-62's record. Proposed:
  let FW-21 and FW-24 cite FW-38.08 and FW-38.09 (the G-GYM-62 records, M3) rather than the epic close. Default:
  FW-38.11 decides the kills; FW-38.12 cites them.

### FW-39
- FW-39-P1 (plan gap: arm criterion for a bound): OPEN-CLM-70 requires "a passing G-CLM-71 arm" per bound family, but
  G-CLM-71's arms (§6.9) are written for selected-candidate confirmation and the marginal guarantee, not for a bound
  used in its place. Plan text (§53.1 OPEN-CLM-70 row): "A registered validity argument per bound family that passes
  G-CLM-71's selection arm". Proposed: state the bound-family arm in G-CLM-71's §6.9 row, for example "a registered
  bound family covers neither the PD-170 island's top 37 nor PD-121's marginal-only top 37, meets the 400-frame
  envelope, refuses one-episode picks as 20 episodes and refuses reuse after M 20 → 10,000". Default used (FW-39.06):
  exactly those four parts, sealed before the run; a family failing any part is not registrable.
- FW-39-P2 (plan gap: where a registered bound lives): §6.4 route (b) says "registered under OPEN-CLM-70" but names
  no registry or fingerprint. Default used (FW-39.02): a versioned, fingerprinted registry file read by `grant()`
  like `registries/permission_policy.toml` (path [U]). Proposed: name the file in §6.4 or §6.9.

### FW-40
- FW-40-P1 (plan gap: where a receipt carries the set): G-CLM-74 runs "on journey receipts", but `JourneyReceipt`
  (§37.4) has no ambiguity field. Default used (FW-40.04): the stage outcome and the claim passport (IW-03) carry the
  set digest, tipping point and scoped label; no new receipt field. Proposed: state the carrier in §11.3 or §37.4.
- FW-40-P2 (plan gap: how a tipping point feeds the plan): §11.3 says the tipping point "is what the evidence-action
  plan (§27.4) should bound next" without saying how it enters `EvidenceActionPlan`. Default used (FW-40.05): the gap
  ladder's first applicable step for the named output becomes the plan's head step, with discrimination from
  registered operators, never asserted; otherwise `NoKnownIdentifyingAction`.

### FW-41
- FW-41-P1 (overlap with FW-10): §56.6's FW-10 row (M4: the ER-V design registration; "K-PROMO after G-CLM-05, with the
  per-query claim binding") and the FW-41 row both cover K-PROMO at M4. FW-41's children depend on FW-10.02 (K-PROMO)
  and FW-10.05 (G-CLM-05) rather than rebuilding them. Proposed: state in the FW-41 row that K-PROMO and G-CLM-05 are
  the FW-10 row's, and FW-41 adds the live endpoint and selection arms.

### FW-42
- FW-42-P1 (plan gap: no planted defect for the level-2 arm): G-GYM-102's level-2 arm (§37.6; §50.2) names no planted
  defect, although §56.0 rule 4 needs a gate that can fail on a defective implementation. Plan text (§50.2): "The
  data-only and generic-extension journey controls pass". Proposed: mint PD ids for (a) the capability implemented in
  a flagship-named module or behind a journey-id branch (caught by the INV-WEDGE-01 lints) and (b) an incomplete
  extension package accepted. FW-42.05 carries them unnumbered meanwhile.
- FW-42-P2 (plan gap: no refusal code for an invalid package): §37.6 lists the package parts but names no code for a
  package that omits one. Default used (FW-42.02): the package is rejected and the capability stays a gap, so requests
  refuse `FCHEM-GYM-EXTENSION-GAP`. Proposed: name the code in §37.6 or §29.6's GYM row.

### FW-43
- FW-43-P1 (plan gap: opening conditions without owners): the Opens-on cell "Qualified primals, smooth domain and
  FCHEMWK capability entry" names no bead or gate for "qualified". Default used (FW-43.01): A01's primal is qualified
  by G-GYM-43 arm (c) (FW-21.08), SRP's by G-RUNG-41 on the spatial routes and G-RUNG-491 (FW-19.09, FW-19.08); the
  capability entry is a `fchem.cap.sens.*` manifest row (FW-42.03, FW-43.03). Proposed: name these in the §56.6 row.
- FW-43-P2 (plan gap: no refusal code for an unsupported sensitivity): §37.6 allows "unsupported" at non-smooth points
  but names no code. Default used: the scope stays a gap (`FCHEM-GYM-EXTENSION-GAP`) and primal execution continues;
  stale checkpoints or law versions use `FCHEM-WK-SEAL-MISMATCH` and `FCHEM-WK-VERSION-MISMATCH` [U].
- FW-43-P3 (plan gap: no planted-defect ids): the sensitivity arm's planted failures (wrong unit, checkpoint or law
  version; a smooth result at a planted kink) have no PD ids. FW-43.04, .05, .07 carry them unnumbered.

### FW-44
- FW-44-P1 (plan gap: no planted defects for G-GYM-103): the gate (§29.7; §50.2) names no PD id, although §56.0 rule 4
  needs a gate that fails on a defective implementation. Proposed: mint PD ids for a replay that silently fetches a
  missing member from the store, a requalifier that leaves a dependent qualified or touches the independent branch,
  and an exporter that embeds quarantined bytes. FW-44.08 carries them unnumbered.
- FW-44-P2 (missing edge, informational): FW-10.07 ships the M4 verification bundle that §29.7 item 5 calls the capsules'
  exported form. Proposed for a polishing round: an edge FW-10.07 → FW-44.07 (the export format), or FW-44.09.

### FW-45
- FW-45-P1 (plan defect, missing refusal): §24.3 item 4 (b) requires descendants to close "mass and species
  conservation ... against parent mass (`parent = Σ descendants + registered UnretainedLoss`)", but §29.6 names no
  code for a flow set that does not close. Default used in FW-45.02: the mint returns a typed error and no
  descendants. Proposed: mint a code (an ID- or PROT- code beside `FCHEM-ID-HISTORY-MISMATCH`) in §29.6's register.
- FW-45-P2 (plan defect, missing refusal): §8.4 says calibration actions "never enter the terminal product set or
  relax any requirement", but names no refusal for a planner or request that offers one as a product. Default used in
  FW-45.08: the planner rejects it with a typed error. Proposed: name the code in §8.4 or §29.6 (GYM area).
- FW-45-P3 (plan defect, undefined metric): G-GYM-530 and BET-530 turn on "specimen/assay cost per decision bit", and
  KILL-GYM-531 on "net gain over material-only VOI plus fixed-interval calibration", but neither the decision-bit
  measure, the cost, the statistic, the margin nor the fixed interval is stated. Default used in FW-45.04, .05, .08,
  .10: each is sealed in the gate's pre-analysis plan before the run; unsealed or tied is no gain. Proposed: state
  them in the §50.2 rows.

### FW-46
- FW-46-P1: §29.6 has no code for a contribution package that fails §47.6 qualification (failed or stale receipt,
  candidate-claimed pass). Default used (FW-46.09): no code is emitted; the package stays unqualified and the record
  names the failed control.
- FW-46-P2: §29.6 has no code for a contribution whose change set edits core admission (`crates/fchem-admit/`).
  Default used (FW-46.09): qualification fails on a path check, recorded.
- FW-46-P3: §29.6 has no code for an unregistered (free-text) invalidation event passed to `fchem explain --recover`.
  Default used (FW-46.02): a usage error naming the missing registration.

### FW-47
- FW-47-P1 (plan defect, undeclared value): G-RUNG-64's bracket arm says "the preflight estimate brackets the
  measured wall time within its declared ratio" (§18.5) but no ratio is declared anywhere. Default used in FW-47.04:
  the ratio is sealed in the arm's plan before any measured pathway runs. Proposed: state the ratio in the §18.5 row.

### FW-48
- FW-48-P1 (plan defect, missing refusal): §46.8 gives a `ResumableStudy` "A checkpoint identity (the content hash of
  the saved state)" and restart-equivalence tests, but names no refusal for a resume against a mismatched checkpoint
  hash or a study with no declared criterion. Default used in FW-48.04: refuse with a typed error. Proposed: mint a
  SUB code in §29.6's register.
- FW-48-P2 (plan gap, undefined reference): G-SUB-102's multiday arm needs a result "equivalent to the uninterrupted
  one", but a campaign that needs many runs cannot run uninterrupted under RULE 1.1. Default used in FW-48.07: a
  scaled-down twin of the same study small enough for one attempt, declared before the run. Proposed: say so in §46.8.

### FW-49
- None.

## Questions

Each question carries the fail-closed default the children use until it is answered (never blocking).

### FW-25
- FW-25-Q1: G-CLM-40's preregistered effect and power, G-GYM-44's false-transfer bound and the longitudinal arm's
  effect are not given. Default: each frozen in its pre-analysis plan before outcomes open; unset = miss.
- FW-25-Q2: the qualification criteria for franken_threed's renderer path (FD-35 says "a qualified renderer path for
  the named view" only). Default: franken_threed stays not admitted and the fallback holds.
- FW-25-Q3: the longitudinal sequence's length and order and the §54.16 slot date. Default: one episode of each of
  the ten kinds, order fixed and sealed by the custodian; the first M5 slot after G-GYM-44 closes.

### FW-33
- FW-33-Q1: G-GYM-494's sealed margin, fraction of worlds and false-discovery bound are not given. Default in FW-33.06:
  frozen in the pre-analysis plan before release; unset = miss.
- FW-33-Q2: the declared number of candidates per signature and the signature's fields. Default in FW-33.02: frozen
  in the workbench's sealed configuration; the AN record's trace features plus residual summaries.

### FW-34
- FW-34-Q1: G-RUNG-495's powered effect, its power and the field-observable tolerances are not given. Default: frozen
  in the sealed analysis before outcomes open; unset = miss.
- FW-34-Q2: the controller's state-update form (the filter). Default in FW-34.05: a declared sequential Bayesian
  update named in the controller's identity.
- FW-34-Q3: fs-bo's admission through the worker (FD-12, R002 probe) by M5. Default in FW-34.06: if not admitted, the
  BO baseline is `Unavailable` and the comparison is unscored.

### FW-36
- FW-36-Q1: The reserve fraction and bracketing ratio of G-RUNG-64's SR3 arm are not stated. Default used in
  FW-36.08: both declared in the run identity before the runs; a run outside the ratio fails.
- FW-36-Q2: CG3-61's distribution arm ("loop-order and strand-length distributions and residual stress over ≥ 3
  build histories") gives no pass band. Default used in FW-36.07: reported, not scored; the arm is judged on the
  exact invariants.

### FW-37
- FW-37-Q1: G-RUNG-66's free-energy "declared tolerance" and the committor pass criterion are not given. Default used
  in FW-37.06 and FW-37.08: frozen in the fixture record before the first run; unset = miss.
- FW-37-Q2: the cheaper null for a computed `activation_free_energy` provider at G-RUNG-06. Default used in FW-37.09:
  measured rates only (the shelved form), which the provider must beat.

### FW-38
- FW-38-Q1: `R_et_max` and TASK-J-A-60-01's declared T, RH and compression are not given. Default used in FW-38.02:
  declared in the task file before any scoring, never fitted.
- FW-38-Q2: G-GYM-60's virtual tolerance ("beyond the declared tolerance", KILL-GYM-150) is not given. Default used in
  FW-38.10: frozen before the held-out data open; unset = miss.
- FW-38-Q3: G-GYM-62 (a)'s nominal level and replicate count are not given. Default used in FW-38.08: registered
  before the run as a CGR-80 operating-characteristic envelope.
- FW-38-Q4: what admits "the fs-porous vapour path"? Default used in FW-38.10: an admitted fs-porous worker request
  for vapour flux on `diffusion_cell` (building on FW-03.03) on a BD-606-qualified host; otherwise `Unavailable`.

### FW-39
- FW-39-Q1: Does registering a bound family need an owner-approved ADR (INV-CLM-71's policy-amendment rule), or is
  OPEN-CLM-70's evidence decider enough? Default used: evidence (the §53.1 row names "evidence" as owner); no
  permission-policy row changes, and route (b) only covers selection, never a use the guarantee lacks.

### FW-40
- FW-40-Q1: Which J-A and J-B journeys emit decision-facing recommendations at M3? Default used (FW-40.01): every journey
  whose receipt carries one (for example J-B-04's within-family screen); a journey with none records none.
- FW-40-Q2: Who declares each set? Default used: the journey owner, every parameter labelled `AssumedAmbiguity`.

### FW-41
- FW-41-Q1: Which pipelines need a policy-v1 amendment at M4? Default used (FW-41.04): none is assumed; the list comes
  from the intended uses the M4 attempts declare, and without owner approval v1 stays in force
  (`FCHEM-CLM-PERMISSION-EXCEEDED` outside its rows).

### FW-42
- FW-42-Q1: What does "the M3 row of `fchem-gym` open" mean? Default used (FW-42.01): §56.6's M3 rows are open once
  BD-180 closed and `xtask check-schedule` accepts `fchem-gym`'s M3 entries (§44.3; §56.6 DESIGN).
- FW-42-Q2: Which crate owns the package schema? Default used: `fchem-gym`, G-GYM-102's first owner.

### FW-43
- FW-43-Q1: What is "the smooth reduced-process → thermal/contact operator" for SRP (which stages)? Default used
  (FW-43.07): the SRP stages with green primal records, irreversible transitions excluded from the smooth domain.
- FW-43-Q2: Which decision does SRP's fixed-budget arm choose? Default used (FW-43.08): one decision declared in the
  sealed pre-analysis record; without one the arm is `Pending`.

### FW-44
- FW-44-Q1: When does incremental requalification recompute rather than withdraw a dependent claim? Default used
  (FW-44.06): withdraw unless a recompute path is registered for the claim's kind; a recompute never inherits the old
  admission.
- FW-44-Q2: Which bead owns `RightsRecord` and its purpose checks (§33.7)? FW-44.07 names §33.7 and ADR-093 only;
  default: the Stockroom rights bead, to be cited by id in polishing.

### FW-45
- FW-45-Q1: Which G-DUR-50 record opens G-GYM-530's entry: BD-354's M2 record, or FW-18's measured-card arms (M3)?
  Default used (FW-45.01, .06): BD-354's record opens the synthetic arm; the M4 flagship arm also needs FW-18's
  measured arm (a) and (b) records, checked as a precondition, not an edge.
- FW-45-Q2: Do the M4 flagship arms need physical J-B and J-A data, and from which source? Default used (FW-45.06,
  .10): yes, from J-B's measured extraction records (FW-18.02's register where they exist) and J-A's measured DSC
  cards; without them the arm is `AwaitingAcquisition` or `Unavailable`, never `PASS`.
- FW-45-Q3: With a passing synthetic arm and an unrun flagship arm at the M4 exit, is the kill's cost-per-bit or
  net-gain criterion "unmeasured"? Default used (FW-45.11): yes; the kill records `UNMEASURED-KILLED` with status
  `AwaitingAcquisition` or `Unavailable` (E036), and its fallback takes force.

### FW-46
- FW-46-Q1: Does G-GYM-102's sensitivity arm (FW-43.09) gate FW-46, or only its level-2 arm (FW-42.05)? Default
  used (FW-46.01): the level-2 arm, since §37.6 links the contribution pathway to "the level-2 qualified extension
  contract above"; the sensitivity arm's state is recorded beside it.
- FW-46-Q2: What makes a contributor "independent"? Default used (FW-46.07): a §47.7 principal with no read access to
  internal lab stores, restricted `evidence/` payloads or E20 recovery archives, with its access manifest recorded.
- FW-46-Q3: Does G-GYM-532's M4 "measured recovery-cost reduction" need the recovery executed? Default used
  (FW-46.06): yes; without execution by month 24 the arm is `AwaitingAcquisition` and KILL-GYM-532 records
  `UNMEASURED-KILLED` (FW-46.13).
- FW-46-Q4: Which flagship decisions serve G-GYM-532's and G-GYM-533's M4 arms? Default used (FW-46.06, FW-46.12):
  the first decision set of the required shape on the M4 receipts, chosen and sealed before the event or contribution;
  none → `Unavailable`.

### FW-47
- FW-47-Q1: Into which exit record do the SRM-QM arms feed, since the row is dated "At SRM-QM entry" rather than by
  phase? Default used (FW-47.05): the first exit after FW-47.01's opening date, and FW-07's lane record (G-WEDGE-04
  row 5).
- FW-47-Q2: Which refusal covers a `ReferenceFragmentBarrierDescriptor` missing one of its declared fields (§18.1)?
  Default used (FW-47.02): `FCHEM-RUNG-BARRIER-STATE-MISMATCH`, the gate's code.
- FW-47-Q3: Do the timing receipts for G-RUNG-64's SRM-QM arm need a BD-606-qualified host? The plan says "Test;
  timing receipts" only. Default used (FW-47.03): each receipt records its host class (§46.6); no BD-606 edge.

### FW-48
- FW-48-Q1: Is an expired campaign approval refused `FCHEM-SUB-CAMPAIGN-UNAPPROVED` or `FCHEM-SUB-CAMPAIGN-BUDGET`?
  Default used (FW-48.05): `-UNAPPROVED`, since an expired approval is no approval.
- FW-48-Q2: Does G-SUB-102's scaled-down battery campaign need its own owner approval and ADR? Default used
  (FW-48.06): a test-scoped approval record marked as a battery fixture, refused outside the battery.
- FW-48-Q3: How is a campaign attempt started outside the DSR and rch runners (§46.8 "never a second compute path")
  detected? Default used (FW-48.05): each attempt record needs the runner's attestation field; one without it is
  refused.

### FW-49
- FW-49-Q1: Does the "Every phase" row continue past M6 ("beyond the plan" appears only in FW-14's row)? Default used
  (FW-49.06): the epic closes after the last exit the plan reaches (G-WEDGE-06, or G-WEDGE-04 under OPEN-OWN-08's
  24-month cap); any later continuation is a new bead minted then.
- FW-49-Q2: Is "owner reviews" the §54.0 rule 5 phase review, or a separate owner meeting? Default used (FW-49.05):
  the phase review at each exit, which carries the OPEN-OWN escalation of §53.0 rule 4 and the phase's owner rulings
  (WP-37's "phase reviews and gate records").

## Notes

### FW-25
- FW-33 (A05's workbench) uses FW-25.02's blinded physical challenge set for G-GYM-494's physical arm.

### FW-33
- FW-33.07 depends on FW-25.02 (A05's blinded physical challenge set), which closes with the set or its recorded
  absence, so KILL-GYM-494's "no blinded challenge exists" branch stays reachable.

### FW-34
- FW-34.01 reads route-varied data from FW-22.01 and BD-306 without an edge, so missing data cannot block the
  never-entered branch that KILL-RUNG-495 must record.

### FW-36
- FW-36 builds on FW-01's children (FW-01.03, .04, .06, .07, .10), all minted; no edge to FW-01.14 (it waits on FW-36).
- The SRM-QM arm of G-RUNG-64 is FW-47's (cc_f3c).

### FW-37
- No child depends on FW-36.08 or FW-47.03 (the host preflights): both open only after their host is admitted, so an
  edge would deadlock the never-admitted branch that KILL-RUNG-151 must record. They are named as inputs instead.
- FW-37.04 depends on FW-07.03, which closes with the crate or its shelved form.

### FW-38
- `eval.knobflip` (IW-13) has no owning BD row (cc_f1's FW-21 note); FW-38.04 checks the verb is registered with a
  passing receipt before starting.
- PD-437's fixture is FW-21.06's (cc_f1 default); FW-38.09 reuses its digest and depends on FW-21.06.

### FW-39
- No `COVERAGE_CLOSURE.md` row is owned by FW-39. FW-41 (G-CLM-71's M4 arm with K-PROMO) reads FW-39.07's decision; no
  edge is added from FW-39 to later forward work.

### FW-40
- No `COVERAGE_CLOSURE.md` row is owned by FW-40.

### FW-41
- Edges to forward work: FW-06.08 (KILL-CLM-02), FW-10.02 and FW-10.05 (K-PROMO, G-CLM-05), FW-39.07 (OPEN-CLM-70). No
  `COVERAGE_CLOSURE.md` row is owned by FW-41.

### FW-42
- No `COVERAGE_CLOSURE.md` row is owned by FW-42. FW-46 (G-GYM-533) enters on G-GYM-102 and should cite FW-42.06.

### FW-43
- Edges to forward work: FW-42.02, FW-42.03 (this round), FW-21.03, FW-21.05, FW-21.08 (cc_f1), FW-19.08, FW-19.09
  (cc_f1). FW-46 enters on G-GYM-102 and should cite FW-43.09 with FW-42.06.

### FW-44
- Coverage closure row FCHEM-GYM-REPLAY-INCOMPLETE is carried by FW-44.04 and FW-44.08. FW-46 (G-GYM-532, G-GYM-533)
  enters on G-GYM-103 and should cite FW-44.09.

### FW-45
- FW-45 owns coverage rows BET-530, BET-531, PD-448 and PD-449; each is carried (see the Decomposition section).
- §28A.1's A01 row lists G-GYM-530 and G-GYM-531 "on the coupled graph" among A01's acceptance items (FW-21). No
  edge to FW-21 was added: §24.3 and §23.1 state the gates' own entries without A01, and an edge would block FW-45 if
  A01 shelved. FW-45.11 records the gate records for A01's use.
- Opening edges go to the gate-owning plan beads BD-045, BD-453, BD-162, BD-503 and BD-354 (FW-45.01), since the
  Opens-on cell names gates, not beads.

### FW-46
- cc_f3b's FW-42, FW-43 and FW-44 children existed when FW-46 was written, so edges go to specific children:
  FW-42.02 (package format), FW-42.05 (G-GYM-102 level-2 record), FW-44.05 (graph and `--stale`), FW-44.06
  (incremental requalification), FW-44.07 (rights-respecting export), FW-44.08 (G-GYM-103 record). No FW-43 edge
  (Q1). G-GYM-510 → FW-21.15, whose done-when closes on the record or its miss; the M4 verification bundle → FW-10.07.
- INV-WEDGE-03 (BD-068) is already an epic edge of FW-46; G-SUB-103 → BD-603 and G-DATA-93 → BD-550 are child edges.
- A07's workbench shows the option map once A07's lane opens (§28A.1); FW-46 does not wait on A07.
- §47.3 governs "signed": attributed and recorded, never an authenticated signature (FW-46.03, FW-46.05).

### FW-47
- FW-47.01's edges point at FW-07.02 (G-RUNG-08 run) and FW-07.03 (crate creation), the children that own the
  Opens-on condition.
- Campaign-envelope routing (INV-RUNG-62) is `NotApplicable` while OPEN-OWN-02's default holds; FW-48 builds the
  `Campaign` object.

### FW-48
- No edges to the first-user lanes (FW-01, FW-02, FW-07, FW-47): FW-48.07 checks them as preconditions, so a shelved
  lane cannot block the row; a lane not open makes the multiday arm `NotApplicable`, never `PASS`.
- FW-48.02 restates §47.3 (no signing keys) and §47.7 rule 4 (integrity, not identity) for the approval record.

### FW-49
- Each child continues an M0–M2 owner's work after the M2 exit: RECONV (BD-173), journeys (BD-068, BD-112), pin bumps
  (BD-004, BD-005, BD-006, BD-010, BD-605), docs (BD-141, BD-179), scorecards (BD-311). Edges go to those beads.
- No cadence was invented: RECONV is "Quarterly from month 6" (G-WK-02), journeys run on every merge (§37.3), the
  pin-bump window is "every 4 weeks (TARGET), or for a named fix" (§41.6), and a phase review is held at each exit
  (§54.0 rule 5).

### Round notes
- Order: FW-25 was decomposed before FW-33 (the partition lists them in the same order), and FW-33.07 depends on
  FW-25.02, the blinded physical challenge set. FW-36, FW-38, FW-37 then FW-25, FW-33 and FW-34 were done by cc_f3;
  FW-39 to FW-44 by subagent cc_f3b; FW-45, FW-47, FW-48, FW-49 and FW-46 by subagent cc_f3c (two at most at once).
- cc_f3c reports it may have overwritten a shared scratch helper `cc_f3/reflow.py`; cc_f3 never used it (cc_f3 used
  `cc_f3/wrap.py`), and nothing was deleted.
- Not this lane: during the round verify and lint briefly flagged other lanes' beads (BD-125, BD-127, BD-143,
  BD-144, BD-145, BD-148, BD-455, BD-557, BD-558, BD-562 needing `nest` or a Decomposition section); none remain at
  hand-over.
- Nothing was closed, deleted, committed or forced; no plan text and no plan-bead Done-when, acceptance item 1, id,
  title or plan-to-plan edge was changed.

## Checks at hand-over

- `import_beads.py verify`: "VERIFY OK: br equals the plan (ids, titles, blocks edges); no cycles; every issue has a
  BD, WP or FW id; epics, children and their edges follow DECOMPOSE_BRIEF.md" (3052 issues: plan 258, child 2276, fw
  49, fwchild 428, wp 41; 689 blocks edges between BD issues).
- `import_beads.py lint`: "258 beads; 258 pass; 0 still skeletons; 0 with problems"; hierarchy: "2704 children; 0
  with problems".
- `br dep cycles --json`: `{"cycles":[],"count":0,...}`.
- This partition: 156 children across the 17 epics (FW-25 15, FW-33 9, FW-34 10, FW-36 10, FW-37 11, FW-38 12,
  FW-39 8, FW-40 7, FW-41 7, FW-42 6, FW-43 9, FW-44 9, FW-45 11, FW-46 13, FW-47 5, FW-48 8, FW-49 6); forward
  children 272 → 428. Every epic has its log line above and its `## Decomposition` section with clause coverage.

PASS BEADS D1f cc_f3 DONE
