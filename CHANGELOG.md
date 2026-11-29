# Changelog

This is a synthesized, agent-facing changelog for the full history of `franken_chemistry`.

Scope window: project inception on 2026-11-27 through review round R7 and the final plan freeze (plan version 0.9)
on 2026-11-28, plus the work in progress: the `br` bead conversion.

## Scope and method

- **Plan-only project.** No crate, workspace or code exists. The specification is
  [`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md), and its history is
  the history of the plan.
- **No git history before the initial commit.** This changelog was reconstructed from the planning record: the four
  frozen plan snapshots in [`planning/reviews/snapshots/`](planning/reviews/snapshots/), the review files and
  integration logs in [`planning/reviews/`](planning/reviews/), the plan's version line and §0.6.1 "Review rounds",
  the Brenner session record in [`planning/brenner/`](planning/brenner/), and the modes-of-reasoning run in
  [`.mor/`](.mor/).
- **No tags and no releases.** No git tag and no GitHub Release exists. The revisions R0–R3 below are frozen plan
  snapshots tied to review rounds, not tags. Do not look for `v*` tags.
- **Commit links begin with the initial commit** to
  [`Dicklesworthstone/franken_chemistry`](https://github.com/Dicklesworthstone/franken_chemistry), branch `main`.
  [`c36ad2f`](https://github.com/Dicklesworthstone/franken_chemistry/commit/c36ad2f) holds the R3 plan and the whole planning record up to that point. Revisions R0–R3 predate
  git, so their evidence is repo-relative links to the frozen snapshots and logs. R4 and later have commit links.
- **Dates and churn.** Dates are local file dates (UTC−5) and the plan's in-document dates. In-document times in
  the Brenner and MOR records are UTC. Churn is counted with `diff` between consecutive snapshots ("added or
  changed" lines are `>` lines, "removed" are `<` lines).
- **Research memo.** Commands, hashes, reconciliations and open questions are in
  [`planning/changelog/CHANGELOG_RESEARCH.md`](planning/changelog/CHANGELOG_RESEARCH.md).

The document is organized by landed capability, with the version timeline for chronology.

## Unreleased / in progress

State on 2026-11-29, evening. The last frozen snapshot is
[`PLAN_R7.md`](planning/reviews/snapshots/PLAN_R7.md) (17,114 lines, plan version 0.9). R7 was the last plan round.
From here on a plan defect reaches the plan only as a bead-polishing proposal, applied to the plan and to `br`
together (§56.7). The live plan is now 17,221 lines (+436 / −329 against PLAN_R7). Every change is marked "(beads
R1)", "(beads R1, Phase C)" or "(beads R2)".

- **The `br` conversion, at the owner's request.**
  [`import_beads.py`](docs/delivery/import_beads.py) creates one issue per §56 row, with the same edges, and refuses
  to run if the §56.1 graph check fails.
  - Its `verify` mode checks the issue graph against the plan, and its `lint` mode checks each body against
    [`BEADS_BRIEF.md`](planning/beads/BEADS_BRIEF.md).
  - **Import** ([`398636f`](https://github.com/Dicklesworthstone/franken_chemistry/commit/398636f)): 258 issues
    and 674 edges, verified. The SQLite database is ignored; [`.beads/issues.jsonl`](.beads/issues.jsonl) and
    [`bead_map.tsv`](docs/delivery/bead_map.tsv) are tracked.
- **Round 1, elaboration**
  ([`3ab7bca`](https://github.com/Dicklesworthstone/franken_chemistry/commit/3ab7bca)). Every skeleton became a full
  body, following two reference bodies ([`EXAMPLE_BODIES.md`](planning/beads/EXAMPLE_BODIES.md)). All 258 pass the
  lint.
  - Claude wrote phases P1–P3 and part of the P4 tail; Gemini wrote the first 52 P4 rows and the last 15 skeletons
    after the Claude panes hit their weekly limit.
  - The logs are `planning/beads/ROUND_1_<agent>.md`.
- **Round-1 proposals, applied to the plan and to `br` together.** Round-1 agents wrote the plan defects they found
  as proposals; [`R1_PROPOSALS_BRIEF.md`](planning/beads/R1_PROPOSALS_BRIEF.md) sets three phases.
  - **Phase A, register** (Gemini;
    [`0c76fa8`](https://github.com/Dicklesworthstone/franken_chemistry/commit/0c76fa8)).
    [`R1_PROPOSALS.md`](planning/beads/R1_PROPOSALS.md) has 154 entries: 133 Accept, 18 Accept with correction,
    3 Reject, 0 OPEN.
  - **Lead notes.** The lead's check ([`R1_PROPOSALS_LEADNOTES.md`](planning/beads/R1_PROPOSALS_LEADNOTES.md))
    found 7 quoted `br` ids that do not exist, so beads resolve only through `bead_map.tsv`. It also tested the ten
    proposed edges on a scratch plan.
  - **Phase B, integration** (Gemini;
    [`e995d35`](https://github.com/Dicklesworthstone/franken_chemistry/commit/e995d35)).
    - 151 entries applied and 26 IDs minted.
    - Ten new edges take the graph from 674 to 684. WP-40 now draws on WP-05 and WP-08, and the longest chain is 42.
  - **Phase C, cross-family check** (Claude;
    [`185547a`](https://github.com/Dicklesworthstone/franken_chemistry/commit/185547a)).
    - Three verifiers found 6 High, 23 Medium and 38 Low; the commit message's "5 High" undercounts by one.
    - Five Highs share one pattern: a Done-when rewrite dropped a test, an output or a guard. The sixth (R1P-023) is
      a change of meaning that must defer to OPEN-OWN-100.
    - The mechanical checks held throughout: verbatim Done-when sections, acceptance item 1, verify, lint, no cycles.
  - **Fix pass** (Gemini;
    [`3edf48a`](https://github.com/Dicklesworthstone/franken_chemistry/commit/3edf48a)). It applied all 67 Phase C
    findings per [`R1_PROPOSALS_FIX_BRIEF.md`](planning/beads/R1_PROPOSALS_FIX_BRIEF.md). R1P-085 had been raised to
    High ([`0a13bad`](https://github.com/Dicklesworthstone/franken_chemistry/commit/0a13bad)).
  - **Re-check** (Claude;
    [`e46bff4`](https://github.com/Dicklesworthstone/franken_chemistry/commit/e46bff4)). The three verifiers found no
    High left, which closed the round-1 proposal cycle.
- **Round 2, polishing** on rotated partitions ([`make_partitions.py`](planning/beads/make_partitions.py)), so no
  agent polishes what it wrote ([`9bfa136`](https://github.com/Dicklesworthstone/franken_chemistry/commit/9bfa136)).
  - It changed 229 of 258 beads, so the set is not at steady state.
  - [`R2_PROPOSALS.md`](planning/beads/R2_PROPOSALS.md) registers 22 plan-defect proposals (Claude, with family
    marking, because Gemini's quota ran out): 21 accepted, 1 rejected.
- **Round-2 proposals, Phase B** (Claude;
  [`7e951cd`](https://github.com/Dicklesworthstone/franken_chemistry/commit/7e951cd)).
  - All 21 accepted entries applied to the plan and to `br`, with the clause-by-clause check that
    [`R2_PROPOSALS_BRIEF.md`](planning/beads/R2_PROPOSALS_BRIEF.md) requires for every changed Done-when.
  - Four new edges (685 to 689): BD-132 → BD-128, BD-172 → BD-506, BD-185 → BD-089 and BD-553 → BD-018.
  - **Phase C**, a cross-family check of the claude-only entries and of every hunk, waits for Gemini or Codex quota.
- **The 258 beads were too coarse, so they are being decomposed.**
  - The owner asked how a 17k-line plan became "just 258 beads". The answer:
    - the import was 1:1 with the plan's §56 table, and the briefs forbade creating issues;
    - the median body was about 12,800 characters, often a whole crate or a whole gate;
    - M3 and later had no issues at all.
  - [`DECOMPOSE_BRIEF.md`](planning/beads/DECOMPOSE_BRIEF.md) sets a hierarchy:
    - 41 WP-NN epics, each holding its BD-NNN plan beads (now features, with ids, titles, edges and Done-whens
      unchanged);
    - BD-NNN.NN child tasks under each plan bead, each self-contained with its own tests, e2e logging and edges, the
      last one a close-out;
    - 46 FW-NN forward epics, one per §56.6 row.
  - Tooling ([`4805f0c`](https://github.com/Dicklesworthstone/franken_chemistry/commit/4805f0c),
    [`ac59eab`](https://github.com/Dicklesworthstone/franken_chemistry/commit/ac59eab)):
    - [`import_beads.py`](docs/delivery/import_beads.py) gains `epics` and `forward` modes;
    - `verify` checks the hierarchy rules (child edges stay inside the parent's ancestry, every child reaches its
      parent's dependencies, no plan work depends on forward work);
    - `lint --decomposed` requires every plan bead to be decomposed or marked `Atomic`.
  - **The granular beads replace the coarse ones**
    ([`b481655`](https://github.com/Dicklesworthstone/franken_chemistry/commit/b481655),
    [`948901e`](https://github.com/Dicklesworthstone/franken_chemistry/commit/948901e)).
    - `contain` archives each reviewed parent's full body under `planning/beads/archive/`, and rewrites the parent as
      a thin container that `br ready` never offers while a child is open.
    - It refuses while any ID, backticked name or threshold of the old body appears in no child.
  - [`bead_coverage.py`](planning/tools/bead_coverage.py)
    ([`476241e`](https://github.com/Dicklesworthstone/franken_chemistry/commit/476241e)) checks that every plan
    subsection and every Appendix K ID is named by some issue, or exempted with a reason. The baseline was 32 of 359
    subsections and 223 of 1,554 IDs uncovered.
  - **Pilots:** seven beads on two Claude panes, becoming the reference examples. BD-036 has 17 children, BD-020 18
    (one per gate arm), BD-004 8, BD-035 3, and BD-002 is Atomic.
  - **Wave D1b**, in progress
    ([`6a2917d`](https://github.com/Dicklesworthstone/franken_chemistry/commit/6a2917d)): the other 251 plan beads,
    in three size-balanced lanes. The forward epics and a coverage-closure round follow, then polishing on the
    granular set until two consecutive rounds change wording only.
- **Not started.** No code. No tag or release.

---

## Version Timeline

`Kind`: every row is a frozen plan snapshot. None is a git tag or a GitHub Release.

| Revision | Kind | Date | Plan version | Lines | Churn vs previous | Driven by |
|---|---|---|---|---|---|---|
| [`R0`](planning/reviews/snapshots/PLAN_R0.md) | Snapshot | 2026-11-27 | 0.1 draft | 8,799 | — (first assembly) | Parallel part drafts written against [`PLAN_SPINE.md`](planning/PLAN_SPINE.md) from the Brenner session, the MOR run and the idea wizard. Part IX is a placeholder. This is the text R1 reviewed. |
| [`R1`](planning/reviews/snapshots/PLAN_R1.md) | Snapshot | 2026-11-27 | 0.1 draft (row not updated) | 10,083 | +1,791 / −507 (394 hunks) | Round R1: 4 reviews, 69 findings, 4 integrators. Part IX (milestones, work packages, 180 beads) inserted during the round. |
| [`R2`](planning/reviews/snapshots/PLAN_R2.md) | Snapshot | 2026-11-27 | 0.3 (R1 and R2 integrated) | 10,456 | +772 / −399 (219 hunks) | Round R2: 3 reviews, 30 findings, 2 integrators, and the lead's fail-closed ruling on the unadmitted worker. |
| [`R3`](planning/reviews/snapshots/PLAN_R3.md) | Snapshot | 2026-11-28 | 0.4 (R1, R2, R3, R3X, consolidation) | 14,476 | +4,928 / −908 (818 hunks) | Round R3 (1 review, 7 findings, NOT STEADY), then the R3X external deep review (99 entries, 7 integrators), then a two-consolidator pass. In git as [`c36ad2f`](https://github.com/Dicklesworthstone/franken_chemistry/commit/c36ad2f). |
| [`R4`](planning/reviews/snapshots/PLAN_R4.md) | Snapshot | 2026-11-28 | 0.5 (adds R4 and the R3X second-pass audit) | 15,054 | +1,503 / −925 (631 hunks) | Round R4: 2 reviews (18 findings, both NOT STEADY) plus a 7-auditor second-pass audit of R3X (138 findings); 156 findings, 21 High, integrated by 10 integrators and consolidated by 2 ([`3f060fa`](https://github.com/Dicklesworthstone/franken_chemistry/commit/3f060fa), then [`584044e`](https://github.com/Dicklesworthstone/franken_chemistry/commit/584044e)). |
| [`R5`](planning/reviews/snapshots/PLAN_R5.md) | Snapshot | 2026-11-28 | 0.6 (adds R5) | 15,206 | +487 / −335 (194 hunks) | Round R5: 3 reviews, one per model family (NOT STEADY, NOT STEADY, STEADY); 32 findings, 6 High, integrated by 4 integrators and 1 consolidator ([`11e549e`](https://github.com/Dicklesworthstone/franken_chemistry/commit/11e549e), [`7524191`](https://github.com/Dicklesworthstone/franken_chemistry/commit/7524191), then the consolidation commit). |
| [`R6`](planning/reviews/snapshots/PLAN_R6.md) | Snapshot | 2026-11-28 | 0.7 (adds R6) | 15,288 | +259 / −177 (114 hunks) | Round R6: 3 reviews, one per model family (NOT STEADY, NOT STEADY, STEADY); 24 findings, 6 High, integrated by 4 integrators under two new rules (smallest sufficient fix; a decidability statement per test), then 1 consolidator. |
| [`R6X`](planning/reviews/snapshots/PLAN_R6X.md) | Snapshot | 2026-11-28 | 0.8 (adds R6X) | 16,904 | +2,594 / −978 (536 hunks) | R6X: a second external deep review (a GPT-family model) of PLAN_R5, with 71 items, 8 extensions and an integration order. 6 integrators (Codex on the engineering items only) applied all 80 entries (74 as proposed, 6 with a correction); every partition was re-verified by content; then 1 consolidator. |
| [`R7`](planning/reviews/snapshots/PLAN_R7.md) | Snapshot | 2026-11-28 | 0.9 (adds R7) | 17,114 | +480 / −270 (199 hunks) | Round R7, the last plan round: a fresh review plus the entry-by-entry audit of the R6X integration, by 3 Claude and 2 Gemini reviewers (4 NOT STEADY, 1 STEADY); 55 findings, 12 High. 5 integrators (4 Claude, 1 Gemini) applied all 55, each re-verified by content; then a Gemini consolidator and a two-part Claude cross-check of every Gemini-written hunk (no High). |

R3 is a composite: R3's own integration took the plan from 10,456 to 10,511 lines, the seven R3X integrations to
14,392, and consolidation to 14,476. From R0 to R3 the plan gained 6,934 lines and lost 1,257. No snapshot carries
version 0.2.

Register growth, from the Appendix K group headers of each snapshot, plus the §56 bead graph as measured by
[`planning/tools/check_beads_dag.py`](planning/tools/check_beads_dag.py):

| Register | R0 | R1 | R2 | R3 | R4 | R5 | R6 | R6X | R7 |
|---|---|---|---|---|---|---|---|---|---|
| Gates (G) | 164 | 162 + 2 aliases | 162 + 2 aliases | 251 + 2 aliases | 252 + 2 aliases | 252 + 2 aliases | 252 + 2 aliases | 264 + 2 aliases | 264 + 2 aliases |
| Decision records (ADR) | 29 | 30 | 32 | 85 | 85 | 85 | 85 | 85 | 85 |
| Open items (OPEN) | 109 | 110 | 110 | 132 | 133 | 133 | 133 | 133 | 133 |
| Invariants (INV) | 120 | 120 | 120 | 160 | 162 | 162 | 162 | 166 | 166 |
| Kill criteria (KILL) | 56 | 56 | 56 | 67 | 72 | 72 | 72 | 82 | 82 |
| No-laundering rules (NL) | 11 | 11 | 11 | 13 | 13 | 13 | 13 | 13 | 13 |
| Planted defects (PD) | 63 | 66 | 66 | 108 | 133 | 133 | 134 | 184 | 194 |
| Known-answer fixtures (GF) | 11 | 12 | 12 | 28 | 28 | 28 | 28 | 36 | 36 |
| Refusal codes (FCHEM-*) | 33 | 43 | 188 | 255 | 256 | 256 | 256 | 267 | 267 |
| Scale rungs (SR) | 9 | 9 | 9 | 10 | 10 | 10 | 10 | 10 | 10 |
| Crates (§44.2 rows) | 27 | 27 | 27 | 28 | 28 | 28 | 28 | 28 | 28 |
| Beads / edges (§56) | placeholder | 191 / 435 | 193 / 453 | 257 / 657 | 257 / 667 | 257 / 667 | 257 / 671 | 258 / 673 | 258 / 674 |

The R0 → R1 gate change is a recount, not a removal: the 164 had counted the two aliases (R1-cc_1-23). The R2 jump in
refusal codes is R2-cc_2-03: §29.6 became the complete catalogue and Appendix K's FCHEM group became an index
generated from it.

---

## 1) Research record that produced R0

Two independent analyses ran on 2026-11-27 before any plan text existed, both against one question of record: what
architecture, scale ladder, gym, representation, consumption posture toward FrankenSim and build order would let a
bottom-up system design a cooling viscoelastic foam and a soft-touch coating that does not turn sticky, while every
claim stays inside FrankenSim's evidence discipline. The question carried its paradox from the start: the owner asked
for a complete bottom-up system, and FrankenSim forbids calling anything computed "validated". The lead then
condensed both analyses into a binding spine, and parallel drafters wrote the plan's parts against it. Coordination
ran in a degraded mode: Agent Mail timed out, so phases were dispatched by hand-written marching orders over
ntm-inbox, and no pipeline run id exists.

### Delivered capability

- A neutral case file, [`MOR_CASE.md`](MOR_CASE.md), with a decision contract and an evidence index E001–E147,
  built before any design argument.
- A modes-of-reasoning run with five isolated operator passes (baseline, systems and dependency with executions,
  failure modes, Fermi budgets against RULE 1.1, statistics and calibration). Its 152 claims were audited by
  auditors who wrote none of them: VERIFIED 91, PARTIALLY_SUPPORTED 50, HYPOTHESIS 9, REJECTED 1, DUPLICATE 1
  (recounted from [`MOR_CLAIMS.jsonl`](MOR_CLAIMS.jsonl)).
- A Brenner squad session (three Claude panes, one Codex, one Gemini): passes B1–B5, gap passes B6 and B7,
  cross-examinations X1–X5, three adjudications by panes that wrote neither the pass nor the attack, per-family
  distillations, a disagreement register (D-001–D-015), a meta-synthesis, and a reconciled crate map, ID scheme and
  key schema that became ADR-001–014.
- 32 tracked hypotheses with recorded outcomes: 9 survived, 10 killed, 12 downgraded. The survivors include the
  process airlock (H-B1-E), the middle-out parameter-slot ladder (H-B2-E), the protocol run as the unit of work
  (H-B3-C), specimen histories with evidence-qualified mechanism comparisons (H-B4-D), the coupon-first split-horizon
  wedge (H-B5-E) and claim-row obligations with gate liveness (H-B6-E).
- An idea-wizard pass, 30 → 5 → 15, whose best five became plan pillars: journey-first spine (IW-01), authority by
  admission only (IW-02), formulator-native design space (IW-05), lab round-trip kit (IW-09) and foil audit (IW-04).
- The drafting spine: a fixed Part 0–IX structure, nine subsystem codenames, and ADR-015–019 (the full ladder as
  gated campaign lanes; a dependency-closed crate schedule; milestones M0–M6 in "month n" over 36 months;
  owner-question defaults; "consume, never fork").

### Closed workstreams

- Brenner phases 0–6, each closed with "Decision: advance":
  [`PHASE_LOG.md`](planning/brenner/.brenner_workspace/PHASE_LOG.md).
- Hypothesis records Q-001, H-000 and H-B1-A … H-B6-E, with verdicts in each record's `state:` line (tracker status
  is still `open` for all 32): [`issues.jsonl`](planning/brenner/.beads/issues.jsonl).
- MOR run closed with 0 errors and 2 warnings from its validator:
  [`STATE.md`](.mor/run-20261127T185330Z/STATE.md).
- Disagreement register lint clean at 15 entries:
  [`disagreement_register.md`](planning/brenner/distillations/disagreement_register.md).

### Representative evidence

- [`question_of_record.md`](planning/brenner/intake/question_of_record.md): the question, the paradox and the
  falsifier.
- [`MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`](MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md):
  the MOR report, folded into the plan as Appendix H.
- [`meta_synthesis.md`](planning/brenner/distillations/meta_synthesis.md): verdicts, bets, build order and the
  owner packet the spine treats as canonical.
- [`R1_unified_crate_map_and_schema.md`](planning/brenner/analyses/R1_unified_crate_map_and_schema.md): the crate
  map and ADR-001–014.
- [`IDEA_WIZARD_30_5_15.md`](planning/idea_wizard/IDEA_WIZARD_30_5_15.md).
- [`PLAN_SPINE.md`](planning/PLAN_SPINE.md): the binding drafting brief.
- [`DRAFTER_NOTES.md`](planning/reviews/DRAFTER_NOTES.md): each part drafter's contradictions and departures,
  stripped from the plan at integration.

---

## 2) Architecture and the scale ladder

R0 fixed an architecture that no later round replaced: nine bounded contexts (Alembic identity, Assayer claim
authority, Stockroom data, Ladder rungs, Patina durability, Bench gym, Airlock runtime and worker, Titration
verification, Hood agent surface) over 27 crates, and a scale ladder from SR0 identity through SR1a group
contribution and QSPR, SR1b network statistics, SR2 mesoscale and SR3 classical MD, with SRM-QM, -CG, -MLIP and -PF
lanes. Rungs connect through typed parameter slots W1–W7 and handoff contracts. The plan's summary sentence is
"Bottom-up is the architecture; middle-out is the build order; evidence decides authority": molecular rungs are gated
campaign lanes that earn authority per slot against a cheaper null, never dropped (ADR-015). R1 corrected the
chemistry the rungs compute. R3X corrected what crosses the rung boundaries and added a tenth rung, SRP (section 10).

### Delivered capability

- R0: the codename-to-crate map (§0.5, §44.2), the ladder and its per-slot admission gate G-RUNG-06 (§12), and
  "consume, never fork": FrankenSim and its siblings are read-only, and fs-material and fs-couple are never edited
  (ADR-019, ADR-011).
- R1 polymer and materials corrections (R1-cc_3): gel point and Macosko–Miller averages weighted by group fractions,
  not mass fractions (-01); ν_e used consistently as a strand density (-02); PCM melt-front flux replacing a capacity
  quotient (-03); flexible-PU-foam compression-set keys (ISO 1856, ASTM D3574) instead of rubber keys (-04); a
  light-exposure card and an `Irradiance` segment (-05); surface state in `CoatingState` (-06); a TTS vertical shift
  b_T and a first-order-transition refusal (-08).
- R1 (R1-cc_1-01): SR3 had been dropped by mechanics, because no bead built the all-atom timing case. `fchem-rung-md`
  was re-keyed to BET-09 (G-RUNG-07) at united-atom scope, all-atom scope stays gated by G-RUNG-15, and BD-188 adds
  the all-atom extension of the probe engine.
- R2 (R2-cod_1-03): the K1 plateau test needs at least 5 independent untied units; eight specimens give at most
  four disjoint pairs.
- R3X handoff corrections (I-S1, I-S2): coupled elastic-swelling free energy for crosslinked uptake, §16.7 (S02); MD
  self-diffusion is not wired into a Fick coefficient, and the thermodynamic factor is explicit (S03); a
  species-resolved `MobileSpeciesInventory` (S04); the one-phase Stefan oracle scoped to its scenario (S06); shear
  plateau versus equilibrium modulus at the slot boundary (S08); linear Prony recovery barred as a product model at
  25–90% foam strain (S09, applied with correction).
- R3X new modelling lanes: physical aging as structural state, §9.3.1 (S10); a multiphase viscoelastic provider,
  §20.4 (S11); PCM recharge as a capsule population, §16.8 (S12, applied with correction); normal adhesion and
  debonding, §16.9 (S14); force-field identity, ensemble verification and an unbiased network builder (S17–S19);
  environmental barrier slots and mechanism-conditioned rare-event modules, §18.5 (S20, S23).
- R3: 10 rungs (SRP added) and 28 crates (`fchem-process` added).

### Closed workstreams

- R1 physical-chemistry review: [`R1_cc_3.md`](planning/reviews/R1_cc_3.md) →
  [`R1_cc_3_INTEGRATION.md`](planning/reviews/R1_cc_3_INTEGRATION.md) (17 findings; 14 wholehearted, 3 adapted).
- R1 executability review of the SR3 lane: [`R1_cc_1.md`](planning/reviews/R1_cc_1.md) →
  [`R1_cc_1_INTEGRATION.md`](planning/reviews/R1_cc_1_INTEGRATION.md).
- R3X science entries S02–S09: [`R3X_I-S1_INTEGRATION.md`](planning/reviews/R3X_I-S1_INTEGRATION.md) (6 applied,
  1 with correction, 1 adopted).
- R3X science entries S10–S12, S14–S21, S23:
  [`R3X_I-S2_INTEGRATION.md`](planning/reviews/R3X_I-S2_INTEGRATION.md) (7 applied, 1 with correction, 4 adopted).

### Representative evidence

- [`B2_scale_ladder.md`](planning/brenner/analyses/B2_scale_ladder.md) and its cross-examination
  [`X3_cc3_on_B2.md`](planning/brenner/analyses/X3_cc3_on_B2.md): where middle-out won over atoms-first.
- [`PLAN_R0.md`](planning/reviews/snapshots/PLAN_R0.md) Part III against
  [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md) Part III (§12–§21, new §16.7–§16.9, §18.5, §20.4, §20A).
- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) Part I (S01–S23).

---

## 3) Evidence contract: claims, admission and statistics

The epistemic core was in R0 and every round kept it: a claim model of origin × form × permission with evidence rungs
and colours; `Verified` only for model-free enclosures; every model output `Estimated`; `Validated(regime)` minted
only by the `AdmissionVerifier` in `fchem-admit`, deny-all until a receipt store and an independent acquisition
commitment exist (ADR-004 as amended); no-laundering rules NL-01–NL-11; typed refusals that name the deciding
measurement; every claim beside its nulls (R∅, NULL-0/1/2/R); and durability expressed as forecasts and comparisons
on a DUR0–DUR4 ladder, never service life. The R1 statistics reviewer judged that positive authority and statistical
qualification were underspecified for implementation, and R1 and R2 made each gate's numbers computable. R3X then
changed what a permission is (sections 8 and 9).

### Delivered capability

- R1 (R1-cod_1): admission bound to the claim it admits (-01); an acquisition witness on the positive arm (-02);
  the ER-V threshold derived from the actual design by an exact binomial test (p₀ = 0.8; n = 30 needs 28 successes,
  power 0.812 at p₁ = 0.95) (-03); the DUR4 bound computed on the enrolled cohort (-04); the NULL-R comparison with a
  magnitude arm (-05); conditional validity of virtual confirmation (-07); parity paths and measured ingest (-08).
- R1 (R1-cc_3-09): "≥ 59 units" holds only with zero failures; one, two or three failures need 93, 124 or 153 units.
- R2 (R2-cod_1): ER-V cannot run on MVC-2's 6–10 coupons, since no critical count exists at α = 0.05 for n ≤ 10
  (-02); DUR4 counts ascertained units, so an early failure cannot drop out of the denominator (-05); receipts that
  survive publication (-07); a fresh protected holdout per repair attempt (-08).
- R2 (R2-cc_2-03): §29.6 became the complete refusal catalogue (43 → 188 codes in Appendix K).
- R3X statistical corrections (I-EP2): typed error-control targets, so FWER and FDR are not interchangeable
  admission policies (EP-05); confidence-sequence thresholds and monitor-reset semantics (EP-06, with correction);
  second-law checks separated from equilibrium convergence (EP-08); a causality negative control that is actually
  noncausal (EP-09, with correction); DUR4 sample size and horizon as parameters, not one worked example (EP-19);
  stochastic correctness tests separated from deterministic fixture liveness (EP-20).
- R3X (I-EP1): scoped reference uncertainty (EP-11); proper scores for the representation actually emitted (EP-12);
  population calibration that complete-case Brier scores cannot fake (EP-13); an explicit inference hierarchy in
  place of transitive clustering (EP-14); contamination of public data and model training as a separate blind-eval
  threat (EP-24).

### Closed workstreams

- [`R1_cod_1.md`](planning/reviews/R1_cod_1.md) →
  [`R1_cod_1_INTEGRATION.md`](planning/reviews/R1_cod_1_INTEGRATION.md) (13 findings, 6 critical; 9 wholehearted,
  4 adapted).
- [`R2_cod_1.md`](planning/reviews/R2_cod_1.md) →
  [`R2_cod_1_INTEGRATION.md`](planning/reviews/R2_cod_1_INTEGRATION.md) (8 findings, all adopted).
- [`R2_cc_2.md`](planning/reviews/R2_cc_2.md) → [`R2_agy_1_cc_2_INTEGRATION.md`](planning/reviews/R2_agy_1_cc_2_INTEGRATION.md)
  (13 cross-part coherence findings).
- [`R3X_I-EP2_INTEGRATION.md`](planning/reviews/R3X_I-EP2_INTEGRATION.md) (15 entries; 9 applied, 2 with correction,
  4 adopted).

### Representative evidence

- [`B4_representation_and_durability.md`](planning/brenner/analyses/B4_representation_and_durability.md) and
  [`B6_verification_gauntlet.md`](planning/brenner/analyses/B6_verification_gauntlet.md): the representation and
  verification passes behind Part II and Part VIII.
- Plan Part II (§6–§11) in [`PLAN_R0.md`](planning/reviews/snapshots/PLAN_R0.md),
  [`PLAN_R1.md`](planning/reviews/snapshots/PLAN_R1.md) and [`PLAN_R2.md`](planning/reviews/snapshots/PLAN_R2.md).
- The recomputations recorded in the integration logs: exact binomial tails, sign-test floors and DUR4 bounds,
  reproduced again by I-EP1 under the review's "independently checked mathematics that should remain".

---

## 4) The gym (Bench)

R0's gym takes the protocol run as its atom: a run on a virtual specimen produces a record with the shape of a lab
record, and studies, tasks and campaigns are built from runs. Lanes are separated, predictions are sealed before
their measurements, and every claim is scored beside null comparators. A foil audit and anti-exploitation detectors
guard against rewards paid for simulator artefacts. The agent surface (`fchem` robot CLI, `fchemd`, an MCP adapter)
returns typed refusals with next actions. This traces to the Brenner verdicts: the protocol run (H-B3-C) and the
typed study IR (H-B3-D) survived, and the RL environment step (H-B3-B) was killed. R3X turned the gym from a scorer
into an experiment-design system.

### Delivered capability

- R0: protocol cards, kernels and virtual instruments (§23); specimens and exposure histories (§24); tasks, verdicts
  and nulls (§25); the Study IR and design campaigns (§26); discovery and confirmation lanes with prediction seals
  (§27); integrity, foil audit and detectors (§28); the agent surface and Five Explicits (§29).
- R1: KILL-GYM-01 given a date and a ladder (R1-cod_1-11); CGX-05 (a BO optimum in a surrogate hole), live at M1
  before any surrogate exists, now runs on a `SurrogateView` fixture (BD-105) and reruns on the real fs-bo surrogate
  (BD-161) (R1-cc_1-13).
- R2: fs-voi consumed in `fchem-gym`, not the worker (R2-agy_1-06).
- R3X (I-EP2): an allocation plan, blocking and an experimental-unit hierarchy, with pseudoreplication refused,
  §25.7 (EP-07); a `CampaignState` for sequential experiment design, §26.5 (EP-16); VOI gates that measure decision
  value (EP-17); an `EvidenceActionPlan` and an irreducible-ambiguity result, §7.6 (EP-21); observability through
  forward measurement operators, §27.4 (EP-22); foils as assignment roles rather than permanent exclusions (EP-23).
- R3X (I-AR, I-S2): replay capsules with incremental requalification, §29.7 (AR24, ADR-119); failure envelopes,
  robust Pareto maps and identifiability design, §26.6 (S23).

### Closed workstreams

- Brenner gym pass and cross-exam: [`B3_gym.md`](planning/brenner/analyses/B3_gym.md),
  [`X4_cod1_on_B3.md`](planning/brenner/analyses/X4_cod1_on_B3.md).
- [`R1_cod_1_INTEGRATION.md`](planning/reviews/R1_cod_1_INTEGRATION.md),
  [`R2_agy_1_cc_2_INTEGRATION.md`](planning/reviews/R2_agy_1_cc_2_INTEGRATION.md).
- [`R3X_I-EP2_INTEGRATION.md`](planning/reviews/R3X_I-EP2_INTEGRATION.md) (EP-07, EP-16, EP-17, EP-21–EP-23).

### Representative evidence

- Plan Part IV (§22–§29) in [`PLAN_R0.md`](planning/reviews/snapshots/PLAN_R0.md) against
  [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md), where §26.6 and §29.7 are new.
- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) Part II (EP-07, EP-16–EP-23).

---

## 5) Materials data (Stockroom)

R0's data layer keys every property by method and state (§8), represents designs as formulator-native recipes
(§31), extends FrankenSim's matdb through pack families and a destination-agnostic emitter whose output can be
offered upstream as pack PRs (§32), sorts sources into four licence tiers behind a clean-room firewall (§33), sizes
a minimum validation corpus (§34), and returns measurements through a lab round-trip kit (§35). The plan states that
its binding constraint is data and owner rulings, not code. R1 and R2 checked this layer against FrankenSim's real
corpus. R3X separated recipe, measurement event, rights and derivation role (section 11 covers identity and roles).

### Delivered capability

- R0: method-keyed property identity (`Tg_DSC_mid` is not a DMA Tg), state-qualified subjects, licence tiers
  T-OPEN, T-SHAREALIKE, T-FACTS and T-QUARANTINE, quarantine and corpus sealing, and `data/chemdb` restricted to
  measured or reference data.
- R1: 42 `seed-v1` packs across 18 unlisted licence strings would silently quarantine (R1-agy_1-11); FrankenSim's
  `xtask` fails workspace resolution inside `.deps/frankensim` (R1-agy_1-02); method keys for compression set,
  probe tack and DMA carry temperature, RH, probe geometry, film thickness and substrate (R1-cc_3-04, -10);
  formulator constants aligned with PU-CONV-1 (R1-cc_3-16).
- R2: `.deps/` sibling revisions for FrankenSim's `xtask`, and an OPEN-DATA-10 fallback for G-ID-02
  (R2-agy_1-01).
- R3X (I-D): a portable evidence bundle under `planning/evidence-bundle/v1/`, accepted by rerunning one derivation,
  one closure probe, one statistic and one census from a clean clone (D05, ADR-098, G-DATA-94); an analytical-record
  interop contract for real instrument data, §35.5 (D09); isotope-conditional molar mass (D12); uncertainty
  components and a measurement-model audit, §34.7 (D13, D14); dated acquisition leads that count toward no gate,
  §34.8 (Part VII); a feature matrix against workflow prior art such as AiiDA and OpenFF Evaluator (D06).

### Closed workstreams

- Brenner data pass and cross-exam: [`B5_wedge_data_premortem.md`](planning/brenner/analyses/B5_wedge_data_premortem.md),
  [`X2_cc2_on_B5.md`](planning/brenner/analyses/X2_cc2_on_B5.md).
- [`R1_agy_1.md`](planning/reviews/R1_agy_1.md) → [`R1_agy_1_INTEGRATION.md`](planning/reviews/R1_agy_1_INTEGRATION.md)
  (11 findings; 5 wholehearted, 6 adapted).
- [`R2_agy_1.md`](planning/reviews/R2_agy_1.md) →
  [`R2_agy_1_cc_2_INTEGRATION.md`](planning/reviews/R2_agy_1_cc_2_INTEGRATION.md) (9 findings; 7 wholehearted,
  2 adapted).
- [`R3X_I-D_INTEGRATION.md`](planning/reviews/R3X_I-D_INTEGRATION.md) (14 entries plus Part VII; 12 adopted,
  1 applied, 1 with correction).

### Representative evidence

- [`B7_prior_art_adopt_adapt_reject.md`](planning/brenner/analyses/B7_prior_art_adopt_adapt_reject.md): licence
  postures and prior art behind §33 and Appendix I.
- Plan Part V (§30–§36) in [`PLAN_R0.md`](planning/reviews/snapshots/PLAN_R0.md) against
  [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md), where §30.8, §30.9, §31.8, §32.11, §33.7, §34.7, §34.8,
  §35.5 and §36.8 are new.

---

## 6) Airlock and runtime

R0 kept FrankenSim's continuum laws out of the main dependency graph. They run in a separate worker workspace behind
the `FCHEMWK` wire until the G-WK-02 reconvergence gate passes. The main graph consumes only FrankenSim's
asupersync-free leaf crates, by exact git revision (Tier A), and `fchem-runtime` is the only constructor of
`asupersync::Cx`, with one asupersync package id per workspace. This traces to the surviving Brenner hypotheses for a
process airlock (H-B1-E) and a closure split (H-B1-D); upstream-first chemistry crates inside FrankenSim (H-B1-C) were
killed. Rounds R1–R3 were mostly about whether this builds on the real code at the pinned revisions, and R2 settled
what happens when the worker never qualifies.

### Delivered capability

- R1 (R1-agy_1): the worker workspace linked git and path copies of the same `fs-*` crates, producing duplicate
  package ids (-01, critical); missing `fs-system` and `fs-conduction` closures (-04); a finite-rate supercooling
  PCM law placed on the stateless `ThermalLaw` trait (-05); thin M0 slices (ADR-016.13).
- R2, the lead's fail-closed ruling: while the worker is unadmitted, every continuum-backed claim or verdict refuses
  `FCHEM-WK-NOT-ADMITTED`; offline batch runs are labelled diagnostics that mint no claim and feed no gate;
  `FCHEM-WK-UNAVAILABLE` became an alias, so one state has one code. Also the worker's asupersync path-versus-git
  split (R2-agy_1-05; its exact-URL `[patch]` claim was rejected because Cargo canonicalises the key) and the
  `RAYON_NUM_THREADS` re-exec (R2-agy_1-08).
- R3 (R3-agy_1): `confined_to` checked against direct, not transitive, dependents (-01); the week-1 BD-003/005/006
  bootstrap on an empty workspace (-02); BD-079's `fs-material` API calls rewritten against the real code (-03, with
  the reviewer's API facts corrected); KILL-WK-03 wired into every composed branch (-04); `license-file` and
  `LicenseRef-*` handling in the licence check (-06).
- R3X (I-AR), besides the execution boundary in section 12: DSR as the direct CI path with compare-and-swap
  integration, §47.6 (AR04, ADR-103); crash-durable receipt commit, run intents and terminal states, §42.8 (AR06,
  AR07; ADR-104, ADR-105); deterministic payloads separated from execution receipts and a complete FCHEMWK v1
  session protocol, §43.6 (AR08, AR09; ADR-106); numerical semantics and replay scope as independent properties,
  §45.5 (AR10, AR25; ADR-107); a common-random-number coupling namespace, §45.6 (AR11, ADR-108); build qualification
  attestation, §41.7 (AR12, AR13; ADR-109); one runtime identity per workspace, which resolves the MCP adapter's
  asupersync `=0.6.2` pin (AR14, ADR-110); principals, custody and the authority boundary, §47.7 (AR15, ADR-111).

### Closed workstreams

- Brenner substrate pass and cross-exam: [`B1_substrate_and_consumption.md`](planning/brenner/analyses/B1_substrate_and_consumption.md),
  [`X5_agy1_on_B1.md`](planning/brenner/analyses/X5_agy1_on_B1.md).
- [`R1_agy_1_INTEGRATION.md`](planning/reviews/R1_agy_1_INTEGRATION.md),
  [`R2_agy_1_cc_2_INTEGRATION.md`](planning/reviews/R2_agy_1_cc_2_INTEGRATION.md) (§2 records every site of the
  worker ruling).
- [`R3_agy_1.md`](planning/reviews/R3_agy_1.md) → [`R3_agy_1_INTEGRATION.md`](planning/reviews/R3_agy_1_INTEGRATION.md)
  (7 findings; 6 wholehearted, 1 adapted).
- [`R3X_I-AR_INTEGRATION.md`](planning/reviews/R3X_I-AR_INTEGRATION.md) (25 entries; 16 applied, 3 with correction,
  6 adopted).

### Representative evidence

- Plan Part VII (§41–§47) in [`PLAN_R2.md`](planning/reviews/snapshots/PLAN_R2.md) against
  [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md), where §41.7, §42.8, §43.6, §45.5, §45.6, §46.6–§46.8,
  §47.6 and §47.7 are new.
- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) Part IV (AR01–AR25).

---

## 7) Delivery plan: milestones and the bead DAG

R0 had only a placeholder for Part IX. The drafted Part IX entered the plan during round R1, while three integrators
were editing Parts II–VIII: milestones M0–M6 over 36 months with G-WEDGE-00…06 exits, 39 work packages, and 180 beads
(BD-001…BD-180, 401 edges, single sink BD-180). Only one R1 reviewer read it. R2 and R3 found the design stable and
the delivery wiring wrong: fallback branches that could not execute, beads with no legal workspace host, missing
edges. After R3X added 64 beads, a consolidation pass made the graph whole again. Each snapshot's graph is acyclic,
with BD-001 and BD-013 as sources and BD-180 as the only sink.

### Delivered capability

- R1: §54 milestones with exit gates, conditional paths and a calendar of dated checks; §55 work packages; §56 beads
  with dependencies and "Done when" criteria. R1-cc_1 re-keyed the MD rung, added BD-188 for the all-atom probe
  engine and fixed the campaign-lane cap (-01, -02), made the D-003 freeze and KILL-WK-03 paths exit (-03, -04), defined CI and version
  control for a project root with no `.git` (-07), and set the rule that new beads take BD-181 onward, never
  decimals. Graph: 191 beads, 435 edges.
- R2: executable fallback branches for "worker never built", "worker built but not admitted", the D-003 freeze and
  their combinations (R2-cod_1-01); row-bead and journey-bead edges (R2-agy_1-02). Graph: 193 beads, 453 edges.
- R3: 12 of the 25 M0 row beads had no path to the LOC-budget bead BD-021; two edges (BD-028 and BD-031 → BD-021)
  fixed all 12, and BD-129 now depends on BD-100 (R3-agy_1-05). Edges 459.
- R3X: 64 beads in per-integrator blocks BD-300…BD-610; scientific milestones, revision stages and the three
  scorecards, §54.15; a capacity-aware schedule, §54.16 (AR21, ADR-116); repeated registers to be generated from one
  typed specification once BD-600 lands (AR22, ADR-117); size treated as a diagnostic that never blocks a
  correctness fix (AR23, ADR-118).
- Consolidation (C-GRAPH): 33 beads reached no phase exit, not the 6 the brief expected; 27 edges were added and
  none removed (630 → 657); sinks went from 22 to 1; longest chains are 7, 27, 41 and 50 beads to BD-016, BD-075,
  BD-142 and BD-180; §55.1 "Draws on" was regenerated. Graph: 257 beads, 657 edges.

### Closed workstreams

- [`R1_cc_1.md`](planning/reviews/R1_cc_1.md) → [`R1_cc_1_INTEGRATION.md`](planning/reviews/R1_cc_1_INTEGRATION.md)
  (28 findings; 24 wholehearted, 4 adapted).
- [`R2_cod_1_INTEGRATION.md`](planning/reviews/R2_cod_1_INTEGRATION.md),
  [`R2_agy_1_cc_2_INTEGRATION.md`](planning/reviews/R2_agy_1_cc_2_INTEGRATION.md).
- [`R3_agy_1_INTEGRATION.md`](planning/reviews/R3_agy_1_INTEGRATION.md).
- [`CONSOLIDATION_BRIEF.md`](planning/reviews/CONSOLIDATION_BRIEF.md) →
  [`CONSOLIDATION_C-GRAPH_LOG.md`](planning/reviews/CONSOLIDATION_C-GRAPH_LOG.md).

### Representative evidence

- [`PLAN_R0.md`](planning/reviews/snapshots/PLAN_R0.md) Part IX (the placeholder) against
  [`PLAN_R1.md`](planning/reviews/snapshots/PLAN_R1.md) Part IX.
- [`DRAFTER_NOTES.md`](planning/reviews/DRAFTER_NOTES.md), the D9a block: the original graph check.
- [`MO-07-plan-review-R2.md`](planning/brenner/intake/MO-07-plan-review-R2.md): "Part IX … is new since R1. It was
  reviewed only once, by one reviewer."
- [`check_beads_dag.py`](planning/tools/check_beads_dag.py), run on each snapshot, reproduces the bead and edge
  counts above.

---

## 8) R3X: operation-specific grants and selection scope

Through R2, permissions formed an ordered ladder (`SeedPrior` below `Rank`, and so on), and "weakest input wins"
composed them. The owner-commissioned external review, written against PLAN_R2, argued that an ordering, a contrast
and a threshold decision are different guarantees, and that an average predictive guarantee does not authorize a
point an optimizer selected (EP-01, EP-02). The owner's instruction was binding: reflect every entry, with no
"rejected and dropped" disposition. I-EP1 replaced the ladder with operation-scoped grants, each tied to the
selection policies it covers, and wrote the new rules into a normative §6.0.

### Delivered capability

- §6.0 "The evidence contract (normative)": an eight-question table and six rules covering compositional use
  (NL-07), endpoint use (NL-70), selection scope (NL-71), future methods (INV-CLM-71), measurement origin and campaign
  stopping.
- `OperationGrant` variants `PriorUse`, `RankGrant`, `ContrastGrant` and `ThresholdGrant`; a private `GrantSet`
  replacing `GrantedPermission`; `UsePermission` kept only as an unordered label with no `Ord`; registry
  `permission_ceiling` replaced by `permitted_uses`. New IDs: INV-CLM-70, G-CLM-70, PD-171, ADR-070,
  `FCHEM-CLM-NO-IMPLICATION`, BD-450.
- `PredictiveGuarantee` and `SelectionPolicy` (EP-01), NL-71 and OPEN-CLM-70. The check behind it: with a 1% region
  of +100 overprediction, a random holdout of 37 passes with probability 0.9995, while the optimizer's top 37 all
  fall in that region and none succeeds.
- "Rank-capped" renamed "Rank-only" throughout (12 uses in R2, 1 in R3, the glossary entry that records the rename).
  §0.4 sentence 3 now states that grants are operation-scoped, not ranks on a ladder.

### Closed workstreams

- [`R3X_I-EP1_INTEGRATION.md`](planning/reviews/R3X_I-EP1_INTEGRATION.md): the central contract change, EP-01 and
  EP-02 applied.
- [`CONSOLIDATION_C-REG_LOG.md`](planning/reviews/CONSOLIDATION_C-REG_LOG.md) §6: seven uses of the permission
  ladder as an order rewritten in the terminology sweep.
- Still open: R4-cc_4-01 found "weakest input wins on every axis" surviving for permissions, and R4-cc_4-07 found
  a residual ladder in GR-3 (see Unreleased).

### Representative evidence

- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md): "The central contract change" and
  EP-01, EP-02.
- [`PLAN_R2.md`](planning/reviews/snapshots/PLAN_R2.md) §6.3–§6.4 against
  [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md) §6.0, §6.3–§6.4.

---

## 9) R3X: EndpointValidation and shared uncertainty

R0's composition rule (NL-07, "weakest input wins") meant a multi-rung chain could never be stronger than its weakest
component. EP-03, merged with S22, showed that a frozen whole pipeline can be valid at its endpoint while no component
is: with a common bias of SD 10 and a measurement SD of 0.5, each component's error has SD 10.01 while the difference
has SD 0.71. I-EP1 kept the compositional rule as the default and added endpoint validation as a separate route,
which never propagates authority back to components or to mechanism truth. EP-04 made the shared errors explicit, so
they are counted once.

### Delivered capability

- NL-70 and the split between `ComposedEvidence` and `EndpointValidation` in §6.7, retitled "Composition (NL-07),
  endpoint validation (NL-70) and shared uncertainty". New IDs: G-CLM-72, PD-172, ADR-071,
  `FCHEM-CLM-ENDPOINT-SCOPE`, BD-459.
- INV-CLM-71, permission policy v1: method ceilings (GC/QSPR, MD, MLIP, surrogates, X-Est) restated as policy rows
  that a validated upgrade may amend, instead of permanent bans. W4–W6 stay physically refused, and the raw
  `tg_md_descriptor` never carries an absolute threshold.
- A joint uncertainty graph (EP-04): `SourceContribution` and named `sources` on each claim; INV-CLM-73, G-CLM-73,
  PD-173, PD-174, ADR-073, `FCHEM-CLM-SOURCE-DOUBLE-COUNT`.
- A robust representation of unknown model discrepancy (EP-25) and frozen semantic estimands (EP-26), both adopted
  as designed capabilities; evidence quality kept distinct from authenticity and predictive independence (EP-27,
  applied with correction).

### Closed workstreams

- [`R3X_I-EP1_INTEGRATION.md`](planning/reviews/R3X_I-EP1_INTEGRATION.md) (13 entries; 10 applied, 1 with
  correction, 2 adopted).
- Still open: R4-cc_4-01 lists residue at INV-CLM-04, G-CLM-03, WP-05, BD-047 and ADR-071; audit V1 covers the same
  entries.

### Representative evidence

- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) EP-03, EP-04 and S22.
- [`PLAN_R2.md`](planning/reviews/snapshots/PLAN_R2.md) §6.7 ("Weakest-input-wins through multi-rung chains")
  against [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md) §6.7.

---

## 10) R3X: ProcessModel and the SRP rung

The review's first scientific entry, S01, found the plan stronger at saying what may be claimed than at predicting
the material that a recipe and a process produce. Through R2 the plan said achieved state is "predicted, never set",
but no rung predicted it. I-A added SRP, the tenth rung: the `ProcessModel` family in a new crate, `fchem-process`
(crate 28 in §44.2), covering the chain recipe + route → achieved state → measured behaviour → decision. Process
actions are the decision variables, and achieved state is predicted, measured, or labelled hypothetical.

### Delivered capability

- §20A contract. The first implementation is 0-D at M2: cure extents; energy, including latent sinks; CO₂ dissolved,
  in bubbles and escaped; Castro–Macosko rheology; vitrification; bubble moments; open-cell closure as a SeedPrior;
  film solvent loss; capsule integrity; residuals. A 1-D path follows at M3 (OPEN-RUNG-40), and geometry and flow
  enter only through a FrankenSim owner (UA-41).
- Separate `HypotheticalState` and `ProcessPrediction` types, refused if confused
  (`FCHEM-GYM-HYPOTHETICAL-AS-ROUTE`). SRP runs inside `specimen.bind`, so opcodes, kernels and worker kinds are
  unchanged, and each of its nine emitted slots has a consumer.
- Acceptance: G-RUNG-40, a held-out route-and-formulation test on at least 5 route clusters against a
  formulation-only baseline, R∅ and NULL-0, scored by CRPS; G-RUNG-41, a conservation ledger across CO₂ loss,
  solvent removal and shrinkage. KILL-RUNG-40 applies per observable. ADR-040; OPEN-OWN-40.
- The correction: fs-thermochem kinetics binds to a gas-phase NASA-9 bank and cannot detect a mislabelled condensed
  species, so authoring condensed pseudo-species as gas would launder. The kinetics path is staged, and the default
  is measured `CureTrajectory` cards evaluated inside their measured box.
- Known answers and planted defects: GF-42 (CO₂-only reference density, 62–76 kg/m³), GF-43 (PCM exotherm sink,
  8.3–9.4 K), PD-140…PD-145.
- Manufacturing geometry and loading as co-design variables (S13, adopted); process-to-microstructure transfer as
  research lane A03 (section 13).

### Closed workstreams

- [`R3X_I-A_INTEGRATION.md`](planning/reviews/R3X_I-A_INTEGRATION.md): S01 applied with correction, S13 adopted.
- Still open: R4-agy_1-04 reports that `fchem-process` fails `check-stack-lock` on its first commit (FD-02 omits it)
  and that the `fsci-integrate` dev oracle (FD-19) has no dev-only confinement.

### Representative evidence

- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) S01 and S13.
- [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md) §20A (new) and §44.2 row 28.

---

## 11) R3X: data identity and transformation roles

Through R2 the corpus rule was NL-05 (computed values never enter the measured corpus), and the §36 workflow table
labelled a Prony fit "Measured-derived". D11 separated physical provenance from the transformation that derived a
result: each derived artifact carries a role, a root and rights, and its allowed destination follows from them.
D01, D02 and D07 applied the same separation to identity: what was commanded versus what was realized, a stored
record versus a physical measurement event.

### Delivered capability

- Transformation roles and destinations, §36.8; §32.7 item 4 rewritten as role-, root- and rights-based
  eligibility; a `data/chemdb/models/` home for calibrated models. New IDs: INV-DATA-94, G-DATA-97, ADR-094,
  `FCHEM-DATA-ROLE-DESTINATION`, BD-557 (a dependency of BD-128). §6.0 rule 5 (measurement origin) is the normative
  statement; I-D supplied the types and pack rules.
- The correction: the Prony fit is now a "Calibrated model", and the GAB/FH and WLF cards are each split into a
  calibrated model and the measured-derived observables behind it.
- Commanded `ExactRecipe` versus uncertain `RealizedComposition` from weighed masses, §31.8 (D01, ADR-090).
- De-duplication on `PhysicalMeasurementEventId` rather than record identity, §30.9 (D02): FrankenSim's
  `ObservationDataset::content_hash` frames specimen, method, artifact, caveats, provenance and licence, so it
  identifies the record, not the physical event.
- Record, equivalence, specimen and interpretation identity, §30.8 (D07); a composite scientific object with
  downgraded views for legacy packs, §32.11 (D03); purpose-specific rights records separating admissibility, access
  and redistribution, §33.7 (D04).

### Closed workstreams

- [`R3X_I-D_INTEGRATION.md`](planning/reviews/R3X_I-D_INTEGRATION.md) (D01–D14, Part VII).
- [`R3X_I-EP1_INTEGRATION.md`](planning/reviews/R3X_I-EP1_INTEGRATION.md) (§6.0 rule 5 and the §7.4 NL-05 row).
- Still open: NL-05 is stated in both §7.4 and §32.8, and R4-cc_4-05 finds §32.8 drops §7.4's retention clause;
  audit V5 extends that check to every place that defines what `data/chemdb` may hold.

### Representative evidence

- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) Part III (D01–D14).
- [`PLAN_R2.md`](planning/reviews/snapshots/PLAN_R2.md) §36 against
  [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md) §36 and §36.8.

---

## 12) R3X: the OS execution boundary and resource contracts

From the spine onward, RULE 1.1 (≤ 16 GiB, ≤ 8 cores, ≤ 3600 s per run, builds and tests included) was "enforced as a
hard cap", with a sampled RSS watchdog. AR01 argued that a sampled watchdog cannot guarantee a hard limit. I-AR
checked the platforms and restated the guarantee per host class: hard only where the operating system enforces it,
and recorded in each run's receipt.

### Delivered capability

- The execution boundary by host class, §46.6 (ADR-100). On `linux-cgroup2` the limit is a hard cgroup v2 boundary
  on a delegated subtree. On `macos-dev` there is no per-job hard memory cap: containment is cooperative, the
  watchdog only detects, and hard-bounded heavy kernels refuse or route to a qualified runner. New IDs: G-SUB-100,
  OPEN-SUB-100, `FCHEM-SUB-HOST-UNQUALIFIED`, BD-606. Whether the rch workers qualify is marked unverified.
- §0.4 sentence 9 now reads: "It is enforced by cooperative and sampled caps everywhere, and as a hard limit only by
  the OS execution boundary of a qualified host class, whose receipt states which limit was enforced."
- A `ResourceContract` with one definition of each currency, distinguishing cores, threads and logical partitions,
  §46.7 (AR02, ADR-101).
- Attempts, resumable studies and budgeted campaigns, §46.8 (AR03, ADR-102). The per-run envelope stays binding;
  campaigns refuse (`FCHEM-SUB-CAMPAIGN-UNAPPROVED`, `-CAMPAIGN-BUDGET`) and only a dry-run feasibility report runs
  until OPEN-OWN-02 is ruled.
- Worker scientific admission separated from performance targets (AR16, ADR-112), and an explicit single-ISA phase
  branch in place of an impossible cross-ISA acceptance conjunction (AR17, ADR-113).
- "hard cap" now appears 3 times in the plan (11 in R2), each qualified per host class.

### Closed workstreams

- [`R3X_I-AR_INTEGRATION.md`](planning/reviews/R3X_I-AR_INTEGRATION.md): AR01 applied with correction, AR02
  applied, AR03 adopted.
- [`CONSOLIDATION_C-REG_LOG.md`](planning/reviews/CONSOLIDATION_C-REG_LOG.md) §6: the "hard cap" sweep.
- Follow-up recorded by I-AR: M1 may exit with KILL-SUB-03 recorded for `macos-dev`, and the G-WEDGE-01 record
  should list that disposition.

### Representative evidence

- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) AR01–AR03.
- [`PLAN_R2.md`](planning/reviews/snapshots/PLAN_R2.md) §0.4 item 9 and §46 against
  [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md) §0.4 item 9 and §46.6–§46.8.
- [`AGENTS.md`](AGENTS.md) "RULE 1.1", which carries the host-class wording.

---

## 13) R3X: ten research lanes and three scorecards

Part V of the review (A01–A10) proposed ambitious extensions, and Part VI a revision program. Under the owner's
instruction none could be dropped, and the integration brief ruled that a vague mention does not count. I-A gave
each extension a designed lane in §28A; the R4 orders call them the ten ambition programs. Part VI.4 asked that
progress be measured on the right axis, and that became three independent scorecards.

### Delivered capability

- The §28A lane register: A01 coupled inference and decision graph; A02 certified feasibility and impossibility;
  A03 process-to-microstructure and manufacturing transfer (through SRP); A04 synthesis-aware creation; A05
  discovery through model disagreement and partial identification; A06 qualified human perception; A07 a visual
  workbench (an offline franken_manim CLI by default, because a main-workspace edge would break the one-asupersync
  rule; ADR-042, OPEN-SUB-40); A08 decision economics and yield; A09 transferable learning; A10 a discovery
  benchmark.
- Each lane has owner crates, a phase (M3–M6), an entry gate, an acceptance gate and a kill, plus GOAL-40…49 and
  BET-40…49. At most three lanes are active, none before G-WEDGE-02, and shelving goes through KILL-PORT-40
  (ADR-041).
- An earned extension path, §28A.3: a new law, operator, instrument, surrogate, synthesis route or architecture
  enters with a versioned contract and a qualification package, and reuse counts in valid new decisions and
  information gained, never in shared crate calls (with AR20, ADR-115).
- Three scorecards, §1.7 and §54.15: engineering integrity, scientific capability, and research and product value.
  Passing engineering gates is never cited as evidence of materials discovery, and an incomplete second or third
  scorecard is reported as incomplete. BD-311 generates them, with a planted mislabel.
- A worked trace `trace-0` at M1 (BD-300, Part VI.1) and a coupled decision kept separate from wedge exits
  (G-GYM-40, KILL-GYM-40; Part VI.2).

### Closed workstreams

- [`R3X_I-A_INTEGRATION.md`](planning/reviews/R3X_I-A_INTEGRATION.md): A01–A10 adopted, Part VI items 1–5 applied.
- [`CONSOLIDATION_C-REG_LOG.md`](planning/reviews/CONSOLIDATION_C-REG_LOG.md) §8: the missing plan citations for
  A04, A05, A09 and A10 added, after which every R3X entry has both a disposition and a citation.
- [`CONSOLIDATION_C-GRAPH_LOG.md`](planning/reviews/CONSOLIDATION_C-GRAPH_LOG.md): BD-301…BD-311 wired to the M2 exit
  record BD-180 as records, not as G-WEDGE-02 rows.

### Representative evidence

- [`R3X_deep_review_external.md`](planning/reviews/R3X_deep_review_external.md) Parts V and VI.
- [`PLAN_R3.md`](planning/reviews/snapshots/PLAN_R3.md) §1.7, §28A and §54.15 (all new).
- [`r3x_coverage.py`](planning/tools/r3x_coverage.py): reports 99 entries, none without a disposition or a plan
  citation.

---

## 14) R4: second-pass audit, convergence fixes and consolidation

After the R3X integration, the owner asked for a pass to make sure every deep-review entry was fixed and reflected
optimally. Coverage scripts had only proved that each entry left some trace in the plan. Seven read-only auditors
therefore traced each of the 99 entries:
- its normative rule;
- its executable acceptance test;
- a whole-plan grep for residue of the rule it replaced;
- recomputation of any integrator correction;
- whether the reflection was optimal.

They found 138 defects, mostly residue: the old rule survived in summaries, tables, beads and appendices after its
normative section had changed. The two fresh-eyes R4 reviews added 18 more, among them seven build and wiring breaks
that an agent following §56 in order would hit. All 156 findings were extracted mechanically, and each of the 511
old-text blocks was located exactly once in the plan, so that overlapping findings went to one integrator. Ten
partitioned, Edit-only integrators then verified each finding before applying it. None was rejected, and 81 were
applied with an evidence-backed correction or extension.

### Delivered capability

- **Evidence contract**:
  - "Weakest input wins" now has a per-axis meaning.
  - Prediction quality is separated from incremental utility, so no utility kill (KILL-RUNG-01, -03) gates a grant.
  - Refusals name the measurement or experiment set that would decide the question, or return an
    irreducible-ambiguity result.
  - Selection-policy coverage reaches the ER-V design and VOI, with a winner's-curse honest arm (PD-121).
- **Data identity**:
  - Three provenance root kinds (lab, reported event, evaluated reference) make literature data admissible.
  - A sealed `data/inferred/` partition holds latent-state inferences (INV-DATA-160/161).
  - The M0 lint no longer rejects DSC latent heats or fitted cards.
- **Delivery semantics**:
  - ADR-063 shelving never blocks the M2 exit, and an early shelving records `UNMEASURED-KILLED`.
  - The scoped D-003 freeze is the default, so PCM crystallization and coating transport stay live.
  - Under the defaults no host runs the worker, so those gates are `Unavailable`, never a miss (OPEN-SUB-170).
- **Build wiring**:
  - Worker attestation hashes the full resolved closure.
  - `depgraph-receipt` is invoked correctly, and `check-stack-lock` is ordered correctly.
  - Week-1 beads have a host workspace.
  - `fchem-process` gets its stack-lock row and FD-19 dev-only confinement.
  - The contract heading is unified, and BD-021 gains the `DEBT-nnn` escape hatch.
- **Runtime**:
  - Replay never compares execution cost, and determinism is reported per property.
  - Planted over-cap tests run as scaled fixtures on hosts without a hard cap (PD-250).
- **Science and statistics**, each recomputed:
  - the GF-41 heated-mould bound (peak 323.826 K);
  - the GF-54 rear-plane ledger (19.109 %);
  - the restart-spending figures;
  - the S21 sampling budget.

  KILL-WEDGE-05 now exempts only a qualified prognosis.
- **Ambition**:
  - BET-180 makes the integration-novelty claim falsifiable, with a fixed-selection-policy ablation.
  - The franken_manim route is corrected to JSON/SVG views.
- **Tooling**: [`check_beads_dag.py`](planning/tools/check_beads_dag.py) gains 37 shelving and freeze projection
  cases and 8 negative controls, and [`fix_manifest.py`](planning/tools/fix_manifest.py) detects overlapping
  findings.

### Closed workstreams

- R3X second-pass audit V1–V7 (`R3XA-Vn-NN`, 138 findings).
- R4 reviews `R4-agy_1-01…08` and `R4-cc_4-01…10`.
- Ten integration logs (`R4_FIX_I-*_LOG.md`).
- Consolidation by C-REG (registers, counts, residue; Claude) and C-GRAPH (milestones and bead graph; Codex).

### Representative evidence

- Audit brief and results: [`R3X_AUDIT_BRIEF.md`](planning/reviews/R3X_AUDIT_BRIEF.md),
  [`R3X_AUDIT_V1.md`](planning/reviews/R3X_AUDIT_V1.md) … [`R3X_AUDIT_V7.md`](planning/reviews/R3X_AUDIT_V7.md).
- Reviews: [`R4_agy_1.md`](planning/reviews/R4_agy_1.md), [`R4_cc_4.md`](planning/reviews/R4_cc_4.md).
- Integration: [`R4_FIX_INTEGRATION_BRIEF.md`](planning/reviews/R4_FIX_INTEGRATION_BRIEF.md),
  [`R4_FIX_I-EV_LOG.md`](planning/reviews/R4_FIX_I-EV_LOG.md) (and the nine sibling logs),
  [`R4_CONSOLIDATION_NOTES.md`](planning/reviews/R4_CONSOLIDATION_NOTES.md).
- Consolidation: [`R4_CONSOLIDATION_C-REG_LOG.md`](planning/reviews/R4_CONSOLIDATION_C-REG_LOG.md),
  [`R4_CONSOLIDATION_C-GRAPH_LOG.md`](planning/reviews/R4_CONSOLIDATION_C-GRAPH_LOG.md).
- Result: [`PLAN_R4.md`](planning/reviews/snapshots/PLAN_R4.md).

### Representative commits

- [`c36ad2f`](https://github.com/Dicklesworthstone/franken_chemistry/commit/c36ad2f) Initial commit: the R3 plan and
  its planning record.
- [`3f060fa`](https://github.com/Dicklesworthstone/franken_chemistry/commit/3f060fa) Plan R4: integrate 156 review
  and audit findings.

---

## 15) R5: convergence confirmation, one reviewer per model family

R5 was meant to confirm that R4 had converged. Three fresh reviewers, one per model family, each took one angle:
- Gemini: build and wiring against the pinned code, and the bead checker;
- Codex: recomputing every number and statistical design R4 had added;
- Claude: a first-implementer read and a seeded random sample of 15 R3X entries.

Claude called the plan STEADY. Its sample came back 10 REFLECTED, 5 PARTIAL and 0 MISSING, and every PARTIAL was
local residue. Gemini and Codex called it NOT STEADY, with 6 High findings between them. The High findings clustered
where R4 had added new material:
- M1 beads that still launched the worker on the default no-runner hosts;
- a checker that exited 0 on failure;
- a route-to-product gate that turned a comparative score into endpoint authority;
- underdetermined truth laws for two planted selection defects;
- shared-cluster analysis locks;
- a DUR4 bound that treated dependent coupons as independent.

Four integrators applied the 32 findings, none taking its own model family's findings. They applied 8 as proposed,
23 with a correction or extension, and merged 1, rejecting none. One concurrent-write loss occurred during the pass,
and its owner reapplied it. All four then re-verified their edits by content (234 sites, none missing). A
consolidator reviewed every hunk, recounted every register (88 counts, none wrong) and cleared the summary-site
residue of the rules R5 changed. The residue sat in Part I, the Part III map, the NS rows, §38–§40, §54 and App. K;
its log's §2 and §4 list each site.

### Delivered capability

- **Delivery under the default hosts**:
  - M1 has a worker-free path. BD-183 records host availability, and every M1 bead that launched the worker has a
    no-runner form.
  - KILL-WK-03 names its three branches. G-WK-07 keeps its own measured status (ADR-112).
- **A fail-closed bead checker** ([`check_beads_dag.py`](planning/tools/check_beads_dag.py)):
  - a non-zero exit on any failure;
  - clause-level parsing of shelved-input forms;
  - 75 projections, including the all-shelved freezes and the no-runner variants;
  - 29 negative controls.

  Mutated plans exit 1 with the intended diagnostic.
- **Claim authority**:
  - G-RUNG-40 and G-RUNG-140 get slot and endpoint authority only from a sealed risk predicate through GR-8; the
    comparison against baselines is a `UtilityComparison`.
  - KILL-RUNG-01, KILL-RUNG-40 and KILL-WEDGE-12 are utility kills that revoke no grant.
  - One joint seal covers every analysis scored on shared route clusters.
  - The qualified-prognosis exemption is bound to a sealed model bank, independent of the payload.
- **Statistics and fixtures**, each recomputed:
  - PD-121's truth law and its 400-frame envelope;
  - PD-120's own 100-candidate panel;
  - DUR4's lot-unit rule (59 coupons from 12 shared-fate lots give zero failures with probability 0.540);
  - GF-41's heat-capacity and heat-input hypotheses;
  - GF-54's similarity rear face;
  - computable GF-55 verdicts;
  - a separating tack fixture;
  - discriminating values for PD-230, -231, -262 and -268;
  - CG0-80's separate loss-sign and representation results.
- **Build and release wiring**:
  - DSR hosting matches `doodlestein_self_releaser@e58169f330`;
  - the licence check covers dev closures;
  - the nested `a-star-check` lock is checked;
  - LOC debt records have a schema.

### Closed workstreams

- R5 reviews `R5-agy_1-01…07`, `R5-cod_1-01…10`, `R5-cc_5-01…15`.
- Four integration logs (`R5_FIX_J-*_LOG.md`) and one consolidation log.

### Representative evidence

- Orders: [`MO-07-plan-review-R5.md`](planning/brenner/intake/MO-07-plan-review-R5.md),
  [`R5_FIX_INTEGRATION_BRIEF.md`](planning/reviews/R5_FIX_INTEGRATION_BRIEF.md),
  [`MO-CONSOL-R5.md`](planning/brenner/intake/MO-CONSOL-R5.md).
- Reviews: [`R5_agy_1.md`](planning/reviews/R5_agy_1.md), [`R5_cod_1.md`](planning/reviews/R5_cod_1.md),
  [`R5_cc_5.md`](planning/reviews/R5_cc_5.md).
- Integration: [`R5_FIX_J-DEL_LOG.md`](planning/reviews/R5_FIX_J-DEL_LOG.md),
  [`R5_FIX_J-STAT1_LOG.md`](planning/reviews/R5_FIX_J-STAT1_LOG.md),
  [`R5_FIX_J-STAT2_LOG.md`](planning/reviews/R5_FIX_J-STAT2_LOG.md),
  [`R5_FIX_J-EPI_LOG.md`](planning/reviews/R5_FIX_J-EPI_LOG.md).
- Consolidation: [`R5_CONSOLIDATION_LOG.md`](planning/reviews/R5_CONSOLIDATION_LOG.md).
- Result: [`PLAN_R5.md`](planning/reviews/snapshots/PLAN_R5.md).

### Representative commits

- [`11e549e`](https://github.com/Dicklesworthstone/franken_chemistry/commit/11e549e) Plan R5: reviews and the
  fix-integration brief.
- [`7524191`](https://github.com/Dicklesworthstone/franken_chemistry/commit/7524191) Plan R5: integrate 32 review
  findings. Its message says 22 findings were applied with correction; the logs say 23.

## 16) R6: convergence confirmation under two new fix rules

R6 again had one fresh reviewer per model family, each reviewing work another family had integrated:
- Gemini walked §56 under the default no-runner hosts, checked DSR, and wrote its own mutations of the bead checker;
- Codex recomputed every number and statistical design that R5 had changed;
- Claude read the plan end to end, re-traced R5's five PARTIAL R3X entries and drew a fresh seeded sample.

Claude called the plan STEADY. All five re-traced entries were now REFLECTED, and the fresh sample came back
10 REFLECTED, 5 PARTIAL and 0 MISSING, each PARTIAL being local residue. Gemini and Codex called it NOT STEADY, with
6 High findings between them. As in R5, most sat in text the previous fix pass had added:
- a cycle between BD-183's new host record and BD-606;
- M2–M3 beads with no no-runner form;
- a DSR clean-worktree qualification that could not run `cargo xtask ci`;
- a planted selection control that could not fail its defect;
- a seal with two dates;
- a cutoff that ignored the allocated α.

The fix brief therefore added two rules: the **smallest sufficient fix**, and a **decidability statement** for every
added or changed test (the defect's computed failing outcome, the honest arm's computed passing outcome, and the
decision rule). Four integrators applied the 24 findings, none taking its own family's findings. They applied 8 as
proposed and 16 with a correction, merging and rejecting none, and minted one ID (PD-395). All four re-verified their
edits by content: 140 plan regions plus 18 tool edits, none missing. The consolidator:
- reviewed all 105 change blocks;
- recomputed all 24 decidability statements, all of which hold;
- reran the 18 mutated-plan controls, all of which bite;
- made six corrections, including a live e2e restored to BD-183 and the edge and PD recounts.

### Delivered capability

- **Delivery under the default hosts, beyond M1.**
  - BD-187 has a no-runner form, and BD-177 and BD-178 carry the worker-free M2 battery.
  - BD-183 records host availability without running a qualified-host arm. BD-606 owns host qualification, the
    full-size arms and the child e2e, and BD-081, BD-120 and BD-189 depend on it. BD-451 depends on BD-505's OC
    driver.
- **DSR qualification:**
  - a locked `xtask` alias (BD-017);
  - candidate-pinned checkouts with `.deps/` materialized;
  - a dirty-checkout refusal before dispatch (BD-603).
- **Build wiring:**
  - the trusted boundary now includes `br`, the shimmed `cargo`, the BD-181 binary and `frankenlab`;
  - standalone probe workspaces with intentional lock generation.
- **The bead checker** rejects orphan work packages, malformed rows and tokens and descending ranges. It parses full
  worker-form lists, and 18 mutated-plan controls exit 1.
- **Milestone lists:** §54.0 rule 2 makes §50 each milestone's gate inventory; the acceptance lists name the
  exit-critical gates.
- **Selection and seals:**
  - PD-120's control has a fixed panel with computed gaps under both objectives;
  - the shared-cluster family is chosen at month 9 and adopted by digest;
  - the endpoint swap reverses the registered statistic;
  - the receipt controls sit on BD-459's test-only grant path;
  - BD-306 uses the allocated α.
- **Fixtures:**
  - GF-41 integrates a pointwise derivative bound and adds a capacity-and-work known answer;
  - GF-55's assay basis is sealed;
  - the tack sign test uses a sealed modulus-only bound;
  - PD-180 has a sealed negative-loss frequency (13 rad/s).
- **Epistemics:**
  - §9.7 is the one conforming-prognosis definition, and the M5 rows carry its exemption;
  - G-GYM-44's false-transfer rate is defined, with a planted defect (PD-395);
  - CG0-10 is labelled causality and CG0-80 passivity.

### Closed workstreams

- R6 reviews `R6-agy_1-01…07`, `R6-cod_1-01…09`, `R6-cc_6-01…08`.
- Four integration logs (`R6_FIX_J-*_LOG.md`), each with its decidability statements and a final re-verification, and
  one consolidation log.

### Representative evidence

- Orders: [`MO-07-plan-review-R6.md`](planning/brenner/intake/MO-07-plan-review-R6.md),
  [`R6_FIX_INTEGRATION_BRIEF.md`](planning/reviews/R6_FIX_INTEGRATION_BRIEF.md),
  [`MO-CONSOL-R6.md`](planning/brenner/intake/MO-CONSOL-R6.md).
- Reviews: [`R6_agy_1.md`](planning/reviews/R6_agy_1.md), [`R6_cod_1.md`](planning/reviews/R6_cod_1.md),
  [`R6_cc_6.md`](planning/reviews/R6_cc_6.md).
- Integration: [`R6_FIX_J-DEL_LOG.md`](planning/reviews/R6_FIX_J-DEL_LOG.md),
  [`R6_FIX_J-STAT1_LOG.md`](planning/reviews/R6_FIX_J-STAT1_LOG.md),
  [`R6_FIX_J-STAT2_LOG.md`](planning/reviews/R6_FIX_J-STAT2_LOG.md),
  [`R6_FIX_J-EPI_LOG.md`](planning/reviews/R6_FIX_J-EPI_LOG.md).
- Consolidation: [`R6_CONSOLIDATION_LOG.md`](planning/reviews/R6_CONSOLIDATION_LOG.md).
- Result: [`PLAN_R6.md`](planning/reviews/snapshots/PLAN_R6.md).

### Representative commits

- [`24d0ea2`](https://github.com/Dicklesworthstone/franken_chemistry/commit/24d0ea2) Plan R6: the three reviews. Its
  message says 25 findings; the reviews contain 24.
- [`8b8321b`](https://github.com/Dicklesworthstone/franken_chemistry/commit/8b8321b) Plan R6: the fix-integration
  brief.
- [`e397f7e`](https://github.com/Dicklesworthstone/franken_chemistry/commit/e397f7e) Plan R6: integrate 24 review
  findings. Its "158 plan regions" counts the 18 tool edits too; the plan regions number 140.
- [`758b9b1`](https://github.com/Dicklesworthstone/franken_chemistry/commit/758b9b1) Plan R6 consolidated; PLAN_R6
  frozen.

---

## 17) R6X: a second external deep review, integrated in full

The owner supplied a second external deep review
([`R6X_deep_review_external.md`](planning/reviews/R6X_deep_review_external.md), summary
[`R6X_summary_external.md`](planning/reviews/R6X_summary_external.md)), written against PLAN_R5. Its central
diagnosis is that sound local principles had been stated as universal rules and then enforced by gates. Examples:
- exact bounds that were never meant to move;
- zero VOI for every infeasible candidate;
- monotone rates;
- per-species mass closure under reaction;
- one experimental unit for every factor.

It has 71 revision items:
- R01–R07 cross-cutting;
- S01–S20 science;
- ED-01–ED-24 evidence and statistics;
- E01–E20 engineering.

It also has eight extensions (X01–X08) and an integration order.

The owner asked for all of it to be reflected in place. Six integrators did so under
[`R6X_INTEGRATION_BRIEF.md`](planning/reviews/R6X_INTEGRATION_BRIEF.md), each with type-sized fixes, a decidability
statement per test and residue sweeps. Codex shares the review author's model family, so it took only the engineering
items.
- **Dispositions:** of the 80 entries, 74 were applied as proposed and 6 with a correction (R07, S02, S03, S14, S18,
  ED-04). None were merged or rejected.
- **Corrections** included:
  - R6's density row was kept (S02);
  - the SRP closure is 10⁻¹² once dissipation is a state (S03);
  - FrankenSim's pinned revision lacks `fs_voi::finite`, so correlated discrete EVSI is evaluated locally (ED-04).
- **Re-verification:** after all six finished, each partition's edits were re-checked by content, and none needed
  reapplying.
  - K-SCI2's first agent hit a usage limit without a log; a second agent reconstructed its 22 edits from the
    transcript and finished the partition.
  - Five re-verifications were done by proxy agents working from the logs.

A consolidator, C-R6X (Claude), followed. Its first agent hit a usage limit; the second verified the four cross-note
hunks its predecessor had applied, then redid every task. It:
- reviewed all 512 integration hunks, and found every P0 item sound;
- recomputed every decidability statement, all of which hold;
- applied or disposed of every cross-integrator note;
- applied 29 verified reviewer corrections, among them ED-05's degrees of freedom (16 → 18), a missing `StateEffect`
  struct and a reference to a nonexistent `ScoringTransform`;
- recounted every register, and every count matches the text;
- swept 26 residue patterns, finding no true residue.

It minted no ID; its edits were +334 / −294 lines over 117 hunks. `PLAN_R6X.md` is 16,904 lines, version 0.8. R6X
minted 106 Appendix K IDs (BET 11, INV 4, G 12, KILL 10, GF 8, PD 50, FCHEM 11) and one bead, BD-675.

### Delivered capability

- **Evidence typed by proposition (R01, §48.12):** each check proves a declared kind of proposition with a matching
  certificate. Integrity and coverage are reported separately (R02). A task has one of three feasibility states,
  `FeasibilityWitnessed`, `FeasibilityUnknown` and `InfeasibilityCertified`, separately from its evaluator's
  `EvaluatorQualified` status (R03, §38.5; G-GYM-50). Thresholds are requalified by type: exact bounds never move, numerical bounds stay one decade above their enclosure, and statistical bounds
  need requalification (R04, CGR-05). One status vocabulary is shared by §54.0 and the calibration assessment (ED-21,
  ED-11).
- **Constrained thermodynamics and transport:**
  - a single constrained formulation with its Lagrange multiplier Π (S01);
  - push-forward stress and tangent rows next to R6's kept density row (S02);
  - per-reaction K_c(ΔG°, c°) under a declared rate convention, with Wegscheider affinity as necessary but not
    sufficient (S06);
  - ensemble-declared potentials (S07);
  - declared spatial, reference or ALE film transport (S09);
  - a stoichiometric ledger with a single water inventory (S10);
  - an open-system first law for the SRP (S12);
  - rates only from an admitted `RateClaim` (S15).
- **Science gates that can fail:**
  - debond energy without false monotonicity (S03);
  - four separately identified capsule states, with the DSC ratio as `recoverable_latent_fraction` (S04);
  - a corrected hazard metamorphic test, F_c(t) = F_1(ct) (S05);
  - lumped reductions admitted on their own Biot and Damköhler balances (S11);
  - evolving-state passivity (S14);
  - a decidable buffered-acid regime boundary (S18);
  - wet tack (S19);
  - an identifiable phase state (S20).
- **Statistics:**
  - explicit missingness contracts in place of capped IPCW (ED-02);
  - observation filtrations (ED-03);
  - the experiment action set separated from product feasibility, so an infeasible candidate can still be worth a
    diagnostic (ED-04, X02);
  - contrast-specific experimental units (ED-05);
  - deviation strategies bound to the estimand (ED-06);
  - `ScoringTarget` and proper scoring of observables (ED-10);
  - path-functional crossing forecasts (ED-12);
  - discrepancy-aware inverse claims (ED-17);
  - discriminating versus independent markers (ED-18);
  - equivalence classes versus confusion graphs (ED-19);
  - selection episodes as the sampling unit (ED-20);
  - scoped power monotonicity (ED-22);
  - `IdentifiedResult` as a first-class inverse output (X05).
- **Data:**
  - certified composition enclosures (ED-01);
  - a directed target audit for circularity (ED-07);
  - procedure-only protocol identity (ED-08);
  - identifiable Prony fixtures (ED-09);
  - immutable equivalence classes with signed split and merge mappings and declared purposes (ED-13, ED-14);
  - fail-closed rights with provisional grants (ED-15);
  - experimental evidence qualified by its properties rather than by owning a lab (ED-16);
  - material-flow and instrument-calibration state (ED-23, ED-24);
  - an executable option map (X06);
  - redistributable replay capsules kept separate from recovery archives (X08).
- **Governance:**
  - safeguards state their scope (ORDER, §0.7);
  - enforcement by lints and two-consumer fixtures (R05);
  - one spec compiler (R06);
  - a longitudinal arm, synthetic at M5 and physical at M6 (X07).
- **Engineering (R07, E01–E20):**
  - lineage-owned OS groups with separate lease and reaping lifetimes;
  - early build admission;
  - immutable segments with a synced atomic head pointer;
  - durable command keys reconciled before retry;
  - DSR promotion through an installed verifier and protected writer;
  - bare integration with detached review;
  - bounded control sockets;
  - interval accounting with conservative unknown charges;
  - capacity monotonicity;
  - M1 restore qualification with a fenced deferred disposition (BD-675).
- **Extensions:**
  - compiled swelling under lane A01 (X01);
  - a model-revision workbench (X03);
  - field and regime transfer with observation-informed control (X04).

### Closed workstreams

- R6X entries R01–R07, S01–S20, ED-01–ED-24, E01–E20, X01–X08 and ORDER.
- Six integration logs (`R6X_K-*_LOG.md`), each with decidability statements and a final re-verification, and one
  consolidation log.

### Representative evidence

- Inputs: [`R6X_deep_review_external.md`](planning/reviews/R6X_deep_review_external.md),
  [`R6X_summary_external.md`](planning/reviews/R6X_summary_external.md).
- Orders: [`R6X_INTEGRATION_BRIEF.md`](planning/reviews/R6X_INTEGRATION_BRIEF.md),
  [`MO-CONSOL-R6X.md`](planning/brenner/intake/MO-CONSOL-R6X.md).
- Integration: [`R6X_K-GOV_LOG.md`](planning/reviews/R6X_K-GOV_LOG.md),
  [`R6X_K-SCI1_LOG.md`](planning/reviews/R6X_K-SCI1_LOG.md), [`R6X_K-SCI2_LOG.md`](planning/reviews/R6X_K-SCI2_LOG.md),
  [`R6X_K-STAT_LOG.md`](planning/reviews/R6X_K-STAT_LOG.md), [`R6X_K-DATA_LOG.md`](planning/reviews/R6X_K-DATA_LOG.md),
  [`R6X_K-ENG_LOG.md`](planning/reviews/R6X_K-ENG_LOG.md).
- Coverage: [`r6x_coverage.py`](planning/tools/r6x_coverage.py), 80 of 80.
- Consolidation: [`R6X_CONSOLIDATION_LOG.md`](planning/reviews/R6X_CONSOLIDATION_LOG.md).
- Result: [`PLAN_R6X.md`](planning/reviews/snapshots/PLAN_R6X.md).

### Representative commits

- [`6b65c21`](https://github.com/Dicklesworthstone/franken_chemistry/commit/6b65c21) R6X inputs, integration brief,
  coverage tool and orders.
- [`d81362f`](https://github.com/Dicklesworthstone/franken_chemistry/commit/d81362f) Plan R6X: integrate the
  external deep review in full (80 entries), re-verified.
- [`daa9f03`](https://github.com/Dicklesworthstone/franken_chemistry/commit/daa9f03) Plan R6X consolidated;
  PLAN_R6X frozen (v0.8, 16,904 lines).

---

## 18) R7: the last plan round, a fresh review plus the audit of R6X

R7 ([`MO-07-plan-review-R7.md`](planning/brenner/intake/MO-07-plan-review-R7.md)) was the last plan round before the
`br` conversion. It combined a fresh review with an entry-by-entry audit of the R6X integration. No partition was
audited by its integrator's model family. Codex was at its usage limit until 2026-12-05, so the five reviewers were
three Claude panes and two Gemini runs:
- agy_1 (Gemini; science lens; audited K-SCI1 and K-SCI2): NOT STEADY, 14 findings (5 High);
- agy_2 (Gemini; governance lens; audited K-GOV): NOT STEADY, 10 (3 High);
- cc_7 (Claude; coherence lens; audited K-STAT and K-DATA): NOT STEADY narrowly, 12 (1 High);
- cc_8 (Claude; delivery lens; audited K-ENG): NOT STEADY, 8 (3 High);
- cc_9 (Claude; numbers lens): STEADY, 11 (no High).

In all there were 55 findings: 12 High, 28 Medium, 15 Low. As in R5 and R6, most High findings sat in text the previous
pass had added: R6X's new fixtures, bounds, beads and governance rows.

Five integrators applied all 55 under [`R7_FIX_INTEGRATION_BRIEF.md`](planning/reviews/R7_FIX_INTEGRATION_BRIEF.md):
- **F-SCI-A** (Claude; agy_1's equations, constants and fixtures). R is now N_A·k_B = 8.31446261815324 in App. E,
  and every R-dependent fixture was recomputed. The general pressure term is α_T·T·V·dp/dt, with a GF-77 arm. GF-70
  is defined by its shear protocol, and CG0-05 gains PD-505.
- **F-SCI-B** (Claude; agy_1's residue, GF-73 and the milestone rows). BD-304 uses S11's admission rule and S09's
  kinematic form. GF-73 has one recomputed parameterization, and the new M5 kills are on the milestone rows.
- **F-STAT** (Claude; Claude-found statistics and data findings, under a capacity exception). `IdentifiedResult` is
  defined once, in `fchem-claim`. G-CLM-07 (c) has one honest positive control, alpha is spent across maturity
  cohorts, and 12 §50 phase cells are corrected.
- **F-GEM** (Gemini; every Claude-found High).
  - Builds on a default host have a branch bound to OPEN-OWN-01 and RULE 1.1, rather than reading `Unavailable`.
  - BD-675 now follows the run intents it restores (edge BD-607 → BD-675; 673 → 674 edges), and BD-606's production
    arms split onto beads that have the ledger and intent paths.
  - ED-12's marginal-only crossing bound is restricted to the combinations it covers, and the graph checker gains new
    assertions with negative controls.
- **F-GOV** (Claude; agy_2's governance findings).
  - §48.12 owns the seed-row gate batteries and the proposition-kind map.
  - A refusal maps to the refused proposition's claim class.
  - BD-600, BD-610 and the wedge rows share one status vocabulary (§54.0 rule 7).

Dispositions (the consolidator's recount):
- 17 applied, 31 applied with a correction and 5 merged;
- 2 applied in part, with the rest rejected on evidence (R7-agy_2-06 (a)(ii) and R7-agy_2-10);
- none rejected outright.

R7 minted 10 planted defects (PD-480…486, -495, -497, -505), added 20 glossary terms and one edge, and added no bead.
Every integrator re-verified its edits by content with a script, now kept in
[`planning/reviews/r7_verify/`](planning/reviews/r7_verify/).

The consolidator, C-R7, ran on Gemini, because the Claude account had reached its weekly limit mid-pass. It:
- reviewed all 1,892 diff lines hunk by hunk;
- audited F-STAT's 16 Claude-on-Claude dispositions independently, concurring with all of them after recomputing the
  numbers;
- recomputed every decidability statement;
- closed the M4 kill-list residue (KILL-GYM-510, -511 and -530…-533 on the §54.0, §54.6 and §54.12 Month-24 lists);
- recounted every register and summary;
- filled the §0.6.1 R7 row and set version 0.9.

A Claude verifier, V-R7, then checked every Gemini-written hunk:
- **Part 1** (F-GEM's hunks) found no High, and 3 Medium and 5 Low findings. C-R7 applied them, including two in-memory
  negative controls in `check_beads_dag.py` (an emptied Depends-on cell and a dropped edge).
- **Part 2** (C-R7's hunks) found no High and no Medium, and 6 Low findings. A Gemini integrator, F-P2, applied them
  as proposed.

`PLAN_R7.md` is 17,114 lines, version 0.9, +480 / −270 against PLAN_R6X.

### Delivered capability

- One exact gas constant of record, with every R-dependent fixture recomputed against it.
- A complete first-law pressure term, α_T·T·V·dp/dt, with its own known-answer arm.
- Fully specified GF-70 and GF-73 fixtures.
- Builds on a default host that can succeed under RULE 1.1, rather than being deferred by construction.
- A bead order in which BD-675 and BD-606's production arms follow the records they exercise.
- One owner for each shared rule:
  - `IdentifiedResult`, defined once in `fchem-claim`;
  - the proposition-kind map (§48.12);
  - the status vocabulary (§54.0 rule 7).
- A crossing bound stated only for the cases it covers, with explicit event semantics for `DiscreteInspectionOnly`
  and `ContinuousTimeBridge`.
- Graph-checker assertions whose negative controls bite.

### Closed workstreams

- R7 reviews: agy_1, agy_2, cc_7, cc_8, cc_9; 55 findings, all disposed of.
- Five fix logs (`R7_FIX_F-*_LOG.md`), each with decidability statements and a final re-verification.
- The consolidation log, the two-part cross-check and the F-P2 log.

### Representative evidence

- Orders: [`MO-07-plan-review-R7.md`](planning/brenner/intake/MO-07-plan-review-R7.md),
  [`R7_FIX_INTEGRATION_BRIEF.md`](planning/reviews/R7_FIX_INTEGRATION_BRIEF.md),
  [`MO-CONSOL-R7.md`](planning/brenner/intake/MO-CONSOL-R7.md).
- Reviews: [`R7_agy_1.md`](planning/reviews/R7_agy_1.md), [`R7_agy_2.md`](planning/reviews/R7_agy_2.md),
  [`R7_cc_7.md`](planning/reviews/R7_cc_7.md), [`R7_cc_8.md`](planning/reviews/R7_cc_8.md),
  [`R7_cc_9.md`](planning/reviews/R7_cc_9.md).
- Fix pass: [`R7_FIX_F-SCI-A_LOG.md`](planning/reviews/R7_FIX_F-SCI-A_LOG.md),
  [`R7_FIX_F-SCI-B_LOG.md`](planning/reviews/R7_FIX_F-SCI-B_LOG.md),
  [`R7_FIX_F-STAT_LOG.md`](planning/reviews/R7_FIX_F-STAT_LOG.md),
  [`R7_FIX_F-GEM_LOG.md`](planning/reviews/R7_FIX_F-GEM_LOG.md),
  [`R7_FIX_F-GOV_LOG.md`](planning/reviews/R7_FIX_F-GOV_LOG.md).
- Consolidation and cross-check: [`R7_CONSOLIDATION_LOG.md`](planning/reviews/R7_CONSOLIDATION_LOG.md),
  [`R7_VERIFY_cc.md`](planning/reviews/R7_VERIFY_cc.md), [`R7_FIX_P2_LOG.md`](planning/reviews/R7_FIX_P2_LOG.md).
- Result: [`PLAN_R7.md`](planning/reviews/snapshots/PLAN_R7.md).

### Representative commits

- [`6a799f1`](https://github.com/Dicklesworthstone/franken_chemistry/commit/6a799f1) Four R7 reviews and the fix brief.
- [`c9f1e32`](https://github.com/Dicklesworthstone/franken_chemistry/commit/c9f1e32) The fifth review (agy_2), brief rules 16–18 and the beads brief.
- [`9f6da02`](https://github.com/Dicklesworthstone/franken_chemistry/commit/9f6da02) Plan R7 fix pass: 55 findings integrated by five integrators, re-verified.
- [`83fcbcc`](https://github.com/Dicklesworthstone/franken_chemistry/commit/83fcbcc) Plan R7 consolidated (C-R7, Gemini) and cross-checked (V-R7, Claude): v0.9.

---

## Notes for Agents

- **Chronology:** read the version timeline. **Substance:** diff the snapshots, for example
  `diff -u planning/reviews/snapshots/PLAN_R2.md planning/reviews/snapshots/PLAN_R3.md`. Read a round's integration
  log before its diff; each log lists the changed sections and IDs, the corrections and the rejected parts.
- **Live plan versus snapshots.** The live plan equalled PLAN_R3 until 2026-11-28 14:06, then PLAN_R4 from that
  round's close, PLAN_R5 from R5's close, PLAN_R6 from R6's close until the R6X integration began, PLAN_R6X from R6X's close until
  the R7 fix pass began, and PLAN_R7 from R7's close. Cite snapshot line numbers, or run `cmp` against a snapshot before citing live ones.
- **IDs.** IDs are never renumbered. R3X minted in blocks 40–119, with beads BD-300…BD-610; the R3X audit used
  blocks 120–189 and R4's integrators 190–309 (PD-270–329). R5 reserved blocks 310–389 (PD-330–369, BD-620–639,
  ADR-120–128) and minted none. R6 reserved 390–469 and minted only PD-395. R6X used blocks 470–599 (PD-410–469,
  BD-650–689, ADR-140–162; consolidation 600–609). It minted 106 Appendix K IDs (BET 11, INV 4, G 12, KILL 10, GF 8,
  PD 50, FCHEM 11) and one bead, BD-675. R7 reserved 610–659 (PD-480–504) for its findings and 660–744 (PD-505–534) for the fix pass and consolidation.
  It minted 10 planted defects (PD-480…486, -495, -497, -505) and no bead. A gap is unassigned, not a deletion
  (§0.3).
- **Beads.** `BD-###` are rows of the plan's §56 tables. They become `br` issues when
  [`import_beads.py`](docs/delivery/import_beads.py) imports them after the R7 freeze. Each issue's title starts with its BD id, and
  its `external_ref` is the BD id. The only checked-in tracker is
  [`planning/brenner/.beads/issues.jsonl`](planning/brenner/.beads/issues.jsonl), the 32 Brenner hypotheses; read
  each record's `state:` line, because every tracker `status` is `open`.
- **Known stale text.** The R4 orders cite `CONSOLIDATION_LOG.md`, which does not exist; the R3 consolidation logs
  are `CONSOLIDATION_C-GRAPH_LOG.md` and `CONSOLIDATION_C-REG_LOG.md`. The version row skipped 0.2. (The §0.6.1
  snapshot list and R3X line figure were corrected in R4, closing R4-cc_4-10.)
- **Reviews assigned but not written.** The R1 orders assigned a cc_2 pane, the R3 orders cc_4 and cod_1, and the
  R4 orders cod_1. No such review files exist for those rounds, and §0.6.1 counts only the reviews that were
  written. R4's cc_4 review was written in R4.
- **Times.** File dates are local (UTC−5). Brenner bead timestamps and MOR dispatch times are UTC.
- **Large files.** The plan and its snapshots are 0.9–1.9 MB. GitHub may decline to render them in the browser; use
  "Raw" or a local clone.
- **The PDF** is a render of an earlier revision and is excluded by `.gitignore`; do not cite it.
- **Commits.** From R4 on, each round's section lists representative commits. When the first tag or GitHub Release
  exists, add it to the version timeline with the correct `Kind`.
- **Capacity note (2026-11-28).** This session's own subagents hit a weekly usage limit during R4 consolidation; the
  consolidation, R5 and its fix pass ran in NTM panes (Claude on another account, Codex, Gemini) instead. During
  R6X the Claude panes moved across three accounts (`ntm respawn` relaunches a pane on the current login), and
  Codex reached its usage limit (it resets 2026-12-05). In R7 the Claude account reached its weekly limit mid fix
  pass. The owner switched accounts, the panes were respawned, and the consolidation ran on Gemini with a Claude
  cross-check.
- **Concurrent edits.** Several integrators edit the plan at once. In R5 one applied edit was silently overwritten
  by another pane's write, so every fix pass now ends with each integrator re-verifying its own edits by content.
