# Round D1f, agent cc_f2: forward-epic decomposition (FW-24 to FW-46)

Brief: `planning/beads/DECOMPOSE_BRIEF.md` ("Forward epics (FW-NN)" and every general rule), with the plan-fidelity
rules of `planning/beads/BEADS_BRIEF.md`. Model: Claude Opus 5.5 (Claude Code). Started 2026-11-29.

Method: one spec directory per FW epic under the session scratchpad (`cc_f2/FW-NN/`: one file per child with front
matter, body and acceptance list, plus the epic's `decomposition.md` and a `notes.md` for this log), applied by a
scratch helper (`cc_f2/mk.py`, cc_f1's helper adapted to this partition). Before any write it checks the child
numbering and title prefix, the starred headings in template order, lines of at most 118 characters outside tables,
no code span split across lines, at least two `- [ ]` acceptance items, one `kind:` from the child set, the edge
rules (earlier siblings, any plan bead or child, existing forward work, never the own epic), a last close-out child
of `kind:receipt` that depends on every sibling, the Decomposition table both ways, a drop-nothing pass
(`import_beads.tokens`) over the epic's Work, Opens-on and Closes-on cells, and that every `COVERAGE_CLOSURE.md` row
the epic owns is named by a child. It then creates the children with `br create --parent <FW id>` (no epic-to-child
edge), inserts `## Decomposition` above `## Plan references` with every other byte asserted unchanged
(`br update --description-file`, never `--force`), and appends the notes line once. Labels: one `kind:`, the epic's
`phase:`, one `wp:` per Work-packages entry. Priority: the epic's.

Baseline before any write: verify reports only `nest` problems on other agents' plan beads (BD-005, BD-006, BD-043,
BD-044, BD-045, BD-095, BD-152, BD-192, BD-601, BD-607 and others); lint 258 pass, 0 problems; 21 of 258 plan beads
decomposed, 165 children; no FW children.

## Partition

`planning/beads/partitions/D1f_cc_f2.txt` (23 forward epics, §56.6 rows 24–46, in order):

FW-24 `fc-fw-24-xpuv`, FW-25 `fc-fw-25-f4w9`, FW-26 `fc-fw-26-la9o`, FW-27 `fc-fw-27-wx2y`, FW-28 `fc-fw-28-t0pc`,
FW-29 `fc-fw-29-02be`, FW-30 `fc-fw-30-gswg`, FW-31 `fc-fw-31-5f9l`, FW-32 `fc-fw-32-8th8`, FW-33 `fc-fw-33-0vkd`,
FW-34 `fc-fw-34-fgik`, FW-35 `fc-fw-35-30ib`, FW-36 `fc-fw-36-h434`, FW-37 `fc-fw-37-rwtk`, FW-38 `fc-fw-38-qjgm`,
FW-39 `fc-fw-39-r8jk`, FW-40 `fc-fw-40-9sch`, FW-41 `fc-fw-41-c92q`, FW-42 `fc-fw-42-z5sx`, FW-43 `fc-fw-43-5jqh`,
FW-44 `fc-fw-44-5xyf`, FW-45 `fc-fw-45-goc5`, FW-46 `fc-fw-46-jcvo`.

## Epics, appended as each is finished

- FW-26 (`fc-fw-26-la9o`): 6 children (FW-26.01–.06); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems; verify and lint report nothing on FW-26.
- FW-35 (`fc-fw-35-30ib`): 7 children (FW-35.01–.07); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems; verify and lint report nothing on FW-35. (Done before FW-30: FW-30's M4 transfer arm
  depends on FW-35.03's arm (c) record.)
- FW-27 (`fc-fw-27-wx2y`): 9 children (FW-27.01–.09); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems; verify and lint report nothing on FW-27.
- FW-24 (`fc-fw-24-xpuv`): 13 children (FW-24.01–.13); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems; verify and lint report nothing on FW-24.
- FW-30 (`fc-fw-30-gswg`): 11 children (FW-30.01–.11); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems (one warning: FW-30.08 depends on FW-35.03, the plan-stated arm (c) input); verify and lint
  report nothing on FW-30.
- FW-28 (`fc-fw-28-t0pc`): 10 children (FW-28.01–.10); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems; verify and lint report nothing on FW-28.
- FW-31 (`fc-fw-31-5f9l`): 7 children (FW-31.01–.07); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems (one warning: FW-31.01 depends on FW-35.01, the measured liquid-inventory input); verify and
  lint report nothing on FW-31.
- FW-32 (`fc-fw-32-8th8`): 11 children (FW-32.01–.11); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems; verify and lint report nothing on FW-32. (FW-32.01's entry edges go to the FW-05, FW-16
  and FW-18 epics, which had no children when it was decomposed; see FW-32/notes.md.)
- FW-29 (`fc-fw-29-02be`): 11 children (FW-29.01–.11); Work, Opens-on, Closes-on and coverage rows covered;
  mk.py check 0 problems; verify and lint report nothing on FW-29.

## Proposals

The lead stopped this agent mid-partition at the owner's request to save tokens. Two of its subagents finished FW-26 to FW-32 and FW-35. Their proposals, questions and notes are copied here from their scratch notes, unedited.

### FW-24

### Proposals
- FW-24-P1 (plan defect: undated arm): the Closes-on cell lists "G-RUNG-40 transfer arm" for an M4 row, but §50.2
  G-RUNG-40 dates the transfer arm "M4–M5" and §54.0 decides "KILL-RUNG-40's transfer arm" at the M5 exit, while
  §56.6's FW-34 row (M4–M5) opens on "G-RUNG-40's transfer arm scored". The row does not say whether FW-24 closes at
  the M4 exit with the arm deferred or waits for it. Proposed: state in the §56.6 FW-24 row "G-RUNG-40 transfer arm
  (scored by the M5 exit; KILL-RUNG-40's transfer arm decided there)". Default used (FW-24.13): the arm's disposition
  is recorded at the M4 exit, never `PASS`, and FW-24 stays open until the arm's record exists.
- FW-24-P2 (missing input statement): G-GYM-40 arm (p), G-GYM-43 (b) and the X02/X05 flagship arms need measured J-B
  (or J-A) data at M4, but the row names no data source; §54.6 names MVC-2 (OPEN-OWN-06). Proposed: add "measured
  cards from MVC-1 or MVC-2 (FW-08)" to the row's Opens-on cell. Default used: the arm is `Unavailable` without them.

### Questions
- FW-24-Q1: Does A10's entry gate "G-GYM-40 recorded" mean arm (r)'s M3 record? Default used: yes (FW-23), since
  arm (p) closes only at the M4 exit together with A10's synthetic arm.
- FW-24-Q2: BET-47 and BET-44 under the OPEN-OWN-43 and OPEN-OWN-42 defaults: no declared prices means no loss
  comparison, and no authorized request means no confirmed product. Default used: the unmeasurable arm is
  `Unavailable` and the bet is recorded `UNMEASURED-KILLED` with status `Unavailable` at its date (E036), never
  `MEASURED-MISS`; the planted refusal arms still run.

### Notes
- Edges to cc_f1's FW-19, FW-21, FW-22 and FW-23 epics (no children minted when FW-24 was applied); narrow later.
- G-GYM-61 and G-GYM-62 (FW-38, M3) are preconditions of FW-24.11 and FW-24.07, stated in Inputs, not as edges.

### FW-26

### Proposals
- FW-26-P1 (plan defect, unspecified engine): §56.6's FW-26 row opens on "the SR3 row open (BD-120)", but the
  FrankenChemistry side of G-CLM-90 needs an MD engine that computes a liquid density and an enthalpy of
  vaporization; the probe expires at the month-12 K2 decision (OPEN-RUNG-17) and `fchem-rung-md` is FW-01's crate.
  Proposed: name the engine in the row ("on `fchem-rung-md` (§56.6 row 1)") and add the FW-01 crate as an opening
  input, or state that the probe engine may serve. Default used in FW-26.04: `fchem-rung-md` if FW-01 created it
  at the closing revision, else the BD-402-passing probe engine while it is live; neither → the child stays open.
- FW-26-P2 (plan defect, gas-phase leg): App. I.4 and §17 never say how FrankenChemistry computes the enthalpy of
  vaporization (a gas-phase leg) inside one RULE 1.1 run. Default used: the oracle's documented protocol in the
  frozen spec, and the observable `Unavailable` on FrankenChemistry if it cannot run within the envelope.
### Questions
- FW-26-Q1: Which external oracle stack runs G-CLM-90 (OpenFF Evaluator alone, or through AiiDA)? Default used:
  OpenFF Evaluator recorded through AiiDA if both licences and pinned releases allow, else Evaluator alone with the
  AiiDA columns kept [U] with that reason.
- FW-26-Q2: What is the "decision output" of a density / enthalpy-of-vaporization workflow? Default used: per
  observable and state, inside or outside a band frozen in the workflow spec before either run.
### Notes
- FW-26 has no COVERAGE_CLOSURE row. G-CLM-90's report proposes, never applies, App. I.4 cell changes.

### FW-27

### Proposals
- FW-27-P1 (plan defect, card admission undefined): §9.3.1 couples the `structural` slot to response only through "an
  admitted structural-relaxation card", and §20.1 binds the adapter "only for a `glass_in_window` family with an
  admitted card", but no section says what admits such a card (which gate, which evidence). Default used in
  FW-27.05/.08: a card couples only after G-DUR-60's held-out check passes on measured data for its own family;
  a synthetic-only card never couples. Proposed: state the admission rule in §9.3.1 or G-DUR-60's row.
- FW-27-P2 (plan defect, missing refusal): §9.3.1 says a known structural slot without an admitted card is "a
  recorded state with no response coupling", but names no outcome for a readout that needs the coupling. Default
  used in FW-27.07: `FCHEM-PROT-NO-PHYSICS` naming the missing card. Proposed: name the code in §9.3.1.
### Questions
- FW-27-Q1: May the card-only held-out prediction decide KILL-DUR-60 when the worker is unadmitted (the coupled live
  arm `Unavailable`)? Default used: yes; the kill's criterion is the card's held-out prediction, the coupled arm is
  recorded `Unavailable` beside it.
- FW-27-Q2: Where does the structural-relaxation card fitter live? Default used: the `fchem-protocol` analysis
  workflows (WP-36's card generation), `fchem-laws` only consuming the card.
### Notes
- FW-27 has no COVERAGE_CLOSURE row. The measured series' source (lab, partner, MVC-2 via FW-08, public data) is
  [U]; FW-27.01 records absence with its date so KILL-DUR-60 can fire `UNMEASURED-KILLED`.

### FW-28

### Proposals
- FW-28-P1 (plan defect, undeclared measured metric): G-RUNG-60 says the fitted provider "predicts the held-out
  isotherm within its declared tolerance" and KILL-RUNG-62 fires if it "does not beat the best in-family
  single-temperature cards", but neither names the error metric, the tolerance or what "beat" means on measured
  data. Default used in FW-28.08: GF-61's metric (largest log10 deviation in decades over the sweep, E′ and E″), the
  tolerance fixed before the seal opens, "beat" = strictly smaller error than R∅. Proposed: state them in the
  G-RUNG-60 row.
- FW-28-P2 (plan defect, missing refusal): §20.4 stage 2 says extrapolation is "never across a Tg band that no
  measured isotherm brackets" but names no refusal. Default used in FW-28.09: `FCHEM-PROT-THROUGH-TG`
  (INV-RUNG-17's code). Proposed: name the code in §20.4 stage 2 (or add a -RUNG- code to App. K).
- FW-28-P3 (plan defect, missing refusal): §20.4 requires each evolving state to declare its driving force and
  source, but names no outcome for a provider that evaluates a state change under load without one. Default used in
  FW-28.05: `FCHEM-RUNG-OUT-OF-DOMAIN`, the code the frozen-state case already uses. Proposed: say so in §20.4.
### Questions
- FW-28-Q1: Is a `first-order-in-window` refusal (§36.1: a PCM melt or soft-segment crystallization band in the
  shift window) also routed to the multiphase fit? Default used in FW-28.03: no; only `FCHEM-PROT-TWO-TG` and
  thermorheologically complex `FCHEM-PROT-TTS-INVALID` sets are routed, as §20.4 names only those.
- FW-28-Q2: How is "the best in-family single-temperature card" (KILL-RUNG-62's R∅) chosen? Default used in
  FW-28.08: the in-family card with the lowest error on the non-held-out temperatures, chosen and recorded before the
  held-out isotherm opens.
- FW-28-Q3: How is the stage-1 hull taken when the measured isotherms span fewer than three axes (one RH, one
  composition)? Default used in FW-28.04: the hull lives in the subspace the measured points span, and any query
  off it (an unmeasured RH or composition) refuses `FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL`.
### Notes
- FW-28 owns COVERAGE_CLOSURE row FCHEM-RUNG-MULTIPHASE-OUT-OF-HULL, carried by FW-28.04 (planted tests) and rerun
  in FW-28.06.
- CG0-80's owner is `fchem-rung-meso` and the worker; its (iii) result activates at M3 through G-RUNG-60's
  evolving-state arms. FW-28.07 records that arm outcome; the CG0-80 record itself is not this epic's.
- FW-28.02 reads FW-27's structural-relaxation shift only where FW-27.08 recorded `CriterionMet` for the family; no
  edge to FW-27 is added (the default without it is no structural shift).
- The source of the multi-temperature film dataset is [U]; FW-28.01 records absence with its date so KILL-RUNG-62
  can fire `UNMEASURED-KILLED` (E036).

### FW-29

### Proposals
- FW-29-P1 (plan defect, undeclared measured metric): G-RUNG-61's measured arm says "within the declared tolerance"
  but names neither metric nor tolerance, nor how OPEN-RUNG-60's two-variant envelope is scored. Default used in
  FW-29.04: absolute error on `recharge_latent_fraction`, tolerance recorded before the seal opens, pass only if both
  variants are inside it. Proposed: state them in the G-RUNG-61 row.
- FW-29-P2 (plan defect, admission undefined): §16.8 and INV-RUNG-490 let integrity enter "only through an admitted
  orthogonal observation model" but no section says what admits one. Default used in FW-29.09: admitted only when it
  separates GF-75's worlds (i) and (ii) on BD-400's planted fixture, with `weighting`, `method` and `sampled_volume`
  recorded. Proposed: state the admission rule in §16.8 or G-RUNG-61's capsule-state arm.
- FW-29-P3 (plan gap, recorder): §54.9 names BD-400 (an M2 bead) as the capsule population's recorder, but the
  module's state is decided at the M4 exit, after BD-400 has closed. Default used in FW-29.11: the close-out writes
  the M4 entry in BD-175's table and names BD-400 as recorder. Proposed: name the M3/M4 recorder in the table.
### Questions
- FW-29-Q1: PROT-DSC-60 needs "at least two size fractions", but a held-out fraction then leaves one to fit, which
  cannot fit a size law that "is a fitted, testable property of the family". Default used in FW-29.01/.04: acquire at
  least three; with two, the size-fraction arm is `Underpowered`, never a pass.
- FW-29-Q2: Does the S17 extension need both the synthetic M3 arm and the two-mass measured demonstration to survive
  KILL-RUNG-61? Default used in FW-29.11: both; a missing demonstration makes the extension `UNMEASURED-KILLED`.
- FW-29-Q3: What statistic decides OPEN-RUNG-60? Default used in FW-29.08: the cycle-to-cycle rank correlation of
  per-capsule induction times, with threshold, sample size and level declared before the data open.
- FW-29-Q4: Does FW-29 run G-RUNG-06's admission of `as_made_intact_fraction` against the new observation? Default
  used in FW-29.09: no; it supplies and records the observation, and the admission stays G-RUNG-06's.
### Notes
- FW-29 has no COVERAGE_CLOSURE row.
- The population kernel is lumped and worker-free (§16.8; BD-400 "no worker needed"); §56.6 keeps worker-free
  fixtures, measured cards and non-worker providers eligible under no-runner, so no FW-29 child depends on BD-606 or
  BD-082. A spatial run is worker-backed and stays behind UA-62 or an admitted scalar reduction (INV-RUNG-65).
- BD-400 holds the ADR-063 module's shelved form; FW-29.04, .05, .07 and .10 carry the shelved-input form (cite its
  §54.9 record, KILL-RUNG-61's fallback in force); FW-29.05 also carries the S17 extension's own shelved form.

### FW-30

### Proposals
- FW-30-P1 (plan defect: missing planted defects): G-RUNG-62's Kendall/JKR limits arm and its energy-balance arm
  have no named planted defect (only PD-420 and the tack-by-modulus mutant are named), although §56.0 rule 4 needs
  a gate that can fail on a defective implementation. Plan text, §16.9 G-RUNG-62: "the Kendall and JKR half-space
  limits to 10⁻³; over each complete loading–dwell–detachment history, work in equals stored plus dissipated plus
  surface energy within 10⁻⁶ relative". Proposed: mint PD ids for a geometry-swapped pull-off and for a balance that
  omits dwell and unloading (or a negative-dissipation mutant). FW-30.02/.03 carry them unnumbered meanwhile.
- FW-30-P2 (plan gap: `Indeterminate` against §54.0 rule 7): G-RUNG-62 records the measured discrimination arm
  `Indeterminate` when no pair separates, but §54.0 rule 7's test dispositions have no `Indeterminate`. Plan text:
  "if no eligible pair separates, the arm is `Indeterminate`, never a pass". Proposed: name the disposition
  (`Underpowered` or `Unavailable`) with conclusion `Inconclusive`. FW-30.09 uses `Underpowered` by default.
- FW-30-P3 (missing plan edge, informational): the M4 transfer's dependence on G-DUR-61 arm (c) is an edge from
  FW-30 work into FW-35 work (a higher-numbered §56.6 row). When the exit record mints plan beads, the transfer bead
  needs an edge to the arm (c) bead.
### Questions
- FW-30-Q1: First fracture law (Gent–Schultz or cohesive zone). Default used: Gent–Schultz, cohesive zone behind a
  declared variant id (FW-30.01).
- FW-30-Q2: Source of the PROT-TACK-60 panel. Default used: §35 lab kit on MVC-2 coupons if OPEN-OWN-06 funds it,
  else an owner-approved partner panel; absent data → KILL-RUNG-60 `UNMEASURED-KILLED` (FW-30.07, .10).
- FW-30-Q3: Does a failed synthetic arm at the M3 cut shelve the lane early? Default used: yes, as
  `UNMEASURED-KILLED`, status `OperationallyBlocked`, with KILL-RUNG-60 keeping its M4 date (§56.7 item 5).
### Notes
- FW-30.08 depends on FW-35.03 (higher-numbered forward work, done first in this batch) for the Opens-on arm (c)
  condition; mk.py warns, not errors, on this.

### FW-31

### Proposals
- FW-31-P1 (plan gap: drainage limits unstated): G-RUNG-492 requires "drained and undrained conditions give their
  declared limits" but the plan states neither limit's form. Plan text, §16.9: "inside declared domain limits (gap,
  capillary and Reynolds numbers, drained or undrained)". Proposed: state the drained limit (solid plus capillary,
  no viscous suction) and the undrained limit (Stefan term at conserved layer volume), or point to a derivation
  fixture. FW-31.03 uses that default.
- FW-31-P2 (plan defect: missing planted defects): the drainage and mode-label arms of G-RUNG-492 have no named
  planted defect (PD-429 covers the Stefan scaling only). Proposed: mint PD ids for a drainage-blind branch and a
  readout that never emits liquid-bridge rupture. FW-31.03 carries them unnumbered meanwhile.
- FW-31-P3 (plan gap: M5 under a 24-month cap): KILL-RUNG-492 is dated "Month 30 (M5 exit)", but under
  OPEN-OWN-08's 24-month cap M5 does not exist and the plan does not say when the kill is decided. Proposed: state
  that under the 24-month cap the wet branch is recorded at the M4 exit as `UNMEASURED-KILLED`, `Unavailable`.
### Questions
- FW-31-Q1: When the dry lane is shelved by KILL-RUNG-60, may the wet branch still run its solid contribution?
  Default used: no; the branch is not entered and KILL-RUNG-492 is recorded `UNMEASURED-KILLED`,
  `OperationallyBlocked` (FW-31.01, .06).
- FW-31-Q2: The metric for BET-491's "edge over the dry lane". Default used: the sealed tolerance-hit-rate difference
  on identical held-out rows, with its interval (FW-31.05).
- FW-31-Q3: Source of the wet panel. Default used: §35 lab kit on MVC-2 coupons if OPEN-OWN-06 funds it, else an
  owner-approved partner; absent data → `UNMEASURED-KILLED` (FW-31.04, .06).
### Notes
- "G-DUR-61's mass closure" is read as a measured surface-liquid series whose reservoirs close (INV-DUR-61, BD-403's
  arm (a)); FW-31.01 depends on FW-35.01 (the measured series) and BD-403 (the closure), not on FW-35.03 (arm (c)).
- FW-31.01 depends on FW-30.05 because that child writes the "G-RUNG-62 synthetic arms" record covering
  FW-30.02–.05.

### FW-32

### Proposals
- FW-32-P1 (plan gap: rate-constant source vs OPEN-DUR-02): the regime map needs k in φ = L·√(k/D), but §39.4 stage 5
  says "oxidative scission has no kinetics owner (measured markers only)" and OPEN-DUR-02's default is "no local
  rate-law algebra". Plan text, §39.3: "the Thiele modulus φ = L·√(k/D) for internal control". Proposed: state that
  k comes only from a fixture or from a mechanism card calibrated on measured discovery markers (`ConstitutiveFit`,
  §36.8), and that any other k refuses `FCHEM-DUR-KINETICS-OWNER`. FW-32.01 and FW-32.09 use that default.
- FW-32-P2 (plan gap: no refusal code for a bulk rate outside the boundary): §39.3 says the marker forecast outside
  the boundary is "a depth profile read through the marker's protocol, never a bulk rate", and names no refusal.
  Proposed: name the code (reuse `FCHEM-DUR-MECHANISM-CHANGE`, or mint one in §29.6). FW-32.03 uses
  `FCHEM-DUR-MECHANISM-CHANGE` by default.
- FW-32-P3 (plan defect: missing planted defect): G-DUR-493's cross-regime refusal arm has no named planted defect
  (PD-428 covers the depth and thickness arms; the total-acid law covers the buffer arm). Proposed: mint a PD id for
  a regime-blind `AccelerationMapping` path. FW-32.07 carries it unnumbered meanwhile.
- FW-32-P4 (plan gap: M5 under a 24-month cap): KILL-DUR-493 is dated "Month 30 (M5 exit)". The same gap as
  FW-31-P3; FW-32.10 uses the same default (`UNMEASURED-KILLED`, `Unavailable`, at the M4 exit).
### Questions
- FW-32-Q1: Which reactive-transport solves are worker-backed (host-dependent)? Default used: any solve using the
  fs-thermal diffusion operator or fs-material moisture laws (§39.4 stage 5) needs BD-606 and BD-082, with
  `Unavailable` and `FCHEM-WK-NOT-ADMITTED` under no-runner; closed-form fixtures need no worker (FW-32.03, .09).
- FW-32-Q2: The evidence rule for enabling a `Crosslinking` channel. Default used: a measured sol-fraction fall, or a
  modulus or gel-content rise, beyond the declared measurement uncertainty on that family; enabling without it
  refuses `FCHEM-DUR-MECHANISM-UNRANKED` (FW-32.05).
- FW-32-Q3: The held-out service-like condition. Default used: 23 °C in air at the thicker film, at the longest
  control timepoint, sealed before any holdout opens (FW-32.08).
### Notes
- Entry inputs from cc_f1's epics: no child of FW-05, FW-16 or FW-18 had been minted when FW-32 was decomposed
  (checked in `br list`), so FW-32.01 depends on those epics: FW-18 (G-DUR-50's measured arms), FW-16 (G-RUNG-51's
  moving-domain arm) and FW-05 (G-DUR-02's powered regression). It also depends on the plan beads that carry the
  same gates' earlier arms: BD-354 (G-DUR-50), BD-353 (G-RUNG-51 at M2) and BD-147 (G-DUR-02's four frozen arms).
  When those children are minted, the lead may retarget the edges to them. After FW-32 was applied, lint showed
  FW-05 with 4 children (cc_f1's apply in progress, no Decomposition section yet): the FW-05 edge on FW-32.01
  (`fc-fw-32-8th8.1`) should move to the FW-05 child that carries G-DUR-02 arm (b)'s regression.
- The §39.3 fixture values were recomputed independently (φ 2.308 and 3.033; η 0.924, 0.425 and 0.328; ratios 0.887,
  0.197 and 0.096; 0.599 on halving; apparent 64.0 kJ/mol; 1.95-fold overstatement). All match the plan.

### FW-35

### Proposals
- FW-35-P1 (plan defect: missing planted defect): G-DUR-61 arm (c) has no named planted defect, although §56.0
  rule 4 requires every gate to fail on a defective implementation. Plan text, §9.8 G-DUR-61: "(c) a transition card
  predicts held-out rub or wipe counts inside its box and refuses outside it, before any tack transfer is
  attempted". Proposed: mint PD ids for (i) a card scored on its own fitted counts, (ii) a card that extrapolates
  outside its box instead of refusing, and add them to the G-DUR-61 row and §50.2. FW-35.03 carries these as
  unnumbered planted arms meanwhile.
- FW-35-P2 (plan gap: held-out tolerance and sealing): neither G-DUR-61 (c) nor KILL-DUR-61 states the held-out
  tolerance or that the held-out counts are sealed before the fit. Proposed: "a transition card, its tolerance
  declared and its held-out counts reserved by digest before its fit, predicts ...". FW-35.01/.02 carry the
  fail-closed default (reservation before fit; tolerance on the card before the holdout opens).
### Questions
- FW-35-Q1: May the surface module re-open for arm (c) at M3 if BD-403 closed on its shelved form? Default used:
  no card is calibrated while any of BD-403's arms (a), (b), (d), (e) is not passing; KILL-DUR-61 is then
  `UNMEASURED-KILLED`, status `OperationallyBlocked`, at the M4 exit.
- FW-35-Q2: Source of the rub and wipe series. Default used: §35 lab kit on MVC-2 coupons if OPEN-OWN-06 funds
  MVC-2 (FW-08), else an owner-approved partner series; with neither the series is recorded absent.
### Notes
- Order deviation: FW-35 was decomposed before FW-30 (both in this batch) because FW-30's M4 transfer arm needs
  G-DUR-61 arm (c) to have a recorded outcome, produced by FW-35.03, and an edge needs the child to exist.
- FW-35.05 records the §16.4 transport-coupled provider as a design only; the plan gives it no gate or date.

## Questions for the lead

## Notes for the lead on the forward-epic section of the brief

## Check outputs
