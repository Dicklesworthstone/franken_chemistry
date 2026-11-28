# R6X: integrating the external deep review (brief for the six integrators)

## Context

**The owner's instruction.** The owner supplied a deep external review and asked that **all of it** be reflected in
the plan, in place. "All" means every item: each one changes the normative rule it concerns, gains an executable
acceptance test, and leaves no residue of the old rule anywhere in the plan. A mention or a cross-reference is not
integration.

**Sources (all in `planning/reviews/`).**

| File | What it is |
|---|---|
| `R6X_deep_review_external.md` | The full review: 71 revision items (R01–R07, S01–S20, ED-01–ED-24, E01–E20) and 8 extensions (X01–X08), about 26,600 words. Each item gives locations, the problem, a proposed revision, often suggested normative text, and decisive tests. |
| `R6X_summary_external.md` | The reviewer's own summary, verbatim. It adds the central diagnosis (§1), extension sketches A–F (= X01, X02, X03, X04, X05, X07) and a five-group revision order (§8). |

The review's IDs are review-local. In the plan, cite them only as **`(R6X review, <ID>)`**, e.g. `(R6X review, S01)`,
`(R6X review, E05–E07)`. Plain `S01` or `A01` in the plan means something else (R3X entries and the §28A lanes).

**Which plan the review read.** The review read **PLAN_R5** (v0.6, SHA-256 `e77a9130a7443aee…`). Its line numbers
refer to `planning/reviews/snapshots/PLAN_R5.md`: read the cited lines there, then **locate the text by content** in
the live plan. Since PLAN_R5, round R6 changed about 80 lines. Notably:
- BD-183 records host availability, and BD-606 qualifies the host;
- the no-runner forms in M1–M3;
- BD-603's candidate-pinned checkout;
- §9.7 is the one conforming-prognosis definition;
- PD-395.

At dispatch the live plan is byte-identical to `planning/reviews/snapshots/PLAN_R6.md`. Where R6 already fixed part
of an item, integrate the rest and say so in your log.

**The central diagnosis to keep in mind (summary §1).** In this plan, a sound local principle has often been stated
as a universal rule, and an enforcement mechanism then makes the mistake permanent. Correct the scope of such a rule.
Do not delete the safeguard. Every correction must keep the architecture the review asks to preserve (review,
"Important architecture to preserve", items 1–10) and the full scientific ambition.

## Your job, for each item you own

1. **Verify before applying.**
   - Read the item in full in the review (and in the summary, where it appears there).
   - Confirm the problem in the current plan text.
   - Recompute every counterexample and number with python3 under `$TMPDIR/<your-name>/`. Examples: the J = 8 modulus
     factor; f = x(1−x); the capped-IPCW Brier table; P ≈ 0.999145; the 49-unit VOI; the binomial 0.52% and 38.4%;
     the N(0,1) + N(0,9) scoring example.
   - Check code claims read-only, at the plan's pinned revision: `git -C /Users/jemanuel/projects/<repo> show
     <rev>:<path>`. The review sometimes inspected a newer revision; say which one you checked. Never build or run
     mutating commands in sibling repos.
2. **Integrate, sized by the item's type.** The review labels each item as one of three types:
   - **Definite error or contradiction.** Correct the rule where it is stated, then everywhere it is restated. Fix the
     gate or test that enforces it so that it now fails the defect and passes a correct implementation.
   - **Contract risk.** Add the missing condition, field or case to the existing contract, gate or bead "Done when".
     Do not invent a parallel mechanism.
   - **Enhancement (most of S17–S20, ED-23, ED-24, E17–E20, X01–X08).** Extend the existing lane or mechanism: the
     §28A lane register (A01–A10), SRP (§20A), the existing milestones and beads. Give it:
     - a capability statement (DESIGN);
     - its target (TARGET or HYPOTHESIS);
     - an entry gate, an acceptance gate and a kill criterion;
     - its phase;
     - a first concrete demonstration.

     Never reduce the plan's scope. Put enhancement work on the M0–M2 critical path only when the review marks it P0
     and it corrects an M0–M2 foundation.

   Prefer, in order: correct or scope the existing text; cite an existing gate, PD, GF or bead; add a clause to an
   existing row; and only then add a new mechanism. Adapt the review's suggested normative text to the plan's style
   and keep its meaning exactly. Never paste review prose or chatter.
3. **Write a decidability statement for every test you add or change.** Put it in your log, not the plan:
   - (i) the defect input and its computed failing outcome;
   - (ii) the honest input and its computed passing outcome;
   - (iii) the decision rule that separates them, with any threshold.

   If you cannot compute (i) and (ii), the test is not decidable as written; fix that first. A test that cannot fail
   its defect is the defect class that rounds R5 and R6 kept finding.
4. **Sweep the whole plan for residue** of every rule you corrected. Grep for the old wording and its paraphrases in:
   - Part 0 (especially §0.4) and Part I summaries;
   - the §50 gates, §51 kills, §53 OPEN items and §54 milestone rows;
   - the §56 beads' "Done when";
   - the glossary, App. E, App. J and App. K.

   Fix residue in text you own. Record residue in another integrator's text under "cross-integrator notes". Log each
   grep you ran.
5. **Cite.** Every item must leave at least one `(R6X review, <ID>)` citation at the place where its normative rule
   now lives. `planning/tools/r6x_coverage.py` checks this.
6. **Log each item** with one disposition:
   - `Applied`;
   - `Applied with correction`, when the review's fix was wrong or incomplete; give the evidence;
   - `Merged into <ID>`;
   - `Rejected`.

   The default is to integrate. `Rejected` needs a computed counterexample or a code citation showing that the item
   is false. Even then, integrate any part of the item that is correct.

**Independence.** The review's author is a GPT-family model, the family Codex belongs to. So Codex takes only the
engineering partition, where every claim can be checked against pinned source or a disposable reproduction, and a
different model family audits that work afterwards. Claude and Gemini integrators take everything else.

## Hard rules

- **Targeted exact-string edits only, for the plan.**
  - Claude: the Edit tool.
  - Codex: `apply_patch` hunks with exact context.
  - Gemini: the `replace` tool with exact `old_string`.
  - Never use `write_file`, scripts, `sed -i`, redirects or a whole-file rewrite on the plan.
  - Re-read the region before each edit, because four integrators edit concurrently. If an edit misses,
    re-read and retry. Never revert, reflow or tidy text you do not own. Keep each edit small and local; in R5 one
    applied edit was silently overwritten by another pane's write.
- **Never delete any file.** That includes files you create. Write only to the plan and to your own log. K-ENG and
  K-GOV may also write to `planning/tools/check_beads_dag.py`, and only to model a bead rule they changed.
- **New IDs.**
  - Use your block below, after a grep confirms the ID is unused. Families not listed take the next free number after
    a grep: refusal codes `FCHEM-<AREA>-<CODE>` (canonical names only, never numeric aliases), CG*, CGR, GR, glossary
    terms.
  - Every new ID gets its owning register row and an Appendix K row. The owning registers are §50 gates, §51 kills,
    §53 OPEN plus the §53.2 owner packet for OPEN-OWN, §29.6 refusal codes, App. J ADRs, §56 beads, and the GF, PD and
    UA tables.
  - **Never renumber.** New beads are allowed where an item truly needs one. A new bead sits above its first
    dependent, depends only on earlier rows, and names its tests and gates.
- **No summary-count edits.** List the counts you affect in your log; the consolidation pass recounts them.
- **Owner questions** become OPEN items with fail-closed defaults (and a §53.2 owner-packet row for OPEN-OWN). Never
  block on them.
- **Style.**
  - FACT / DESIGN / TARGET / OPEN / HYPOTHESIS labels; prose wrapped at about 118 characters.
  - Provenance `(R6X review, <ID>)`, and no other review-process chatter.
  - Do not loosen epistemics. Correct a wrong rule; never weaken a right one. A rule that was too broad becomes a
    precisely scoped rule, not a weaker one.
- **Bead edits** keep §56 in topological order. After any bead or edge edit, run
  `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?`.
  - It must exit 0. A cycle, an unknown dependency or a draws-on drift (§55.1) that you introduce is yours to fix.
  - Prefer edges that stay inside a work package or follow an existing draws-on relation.

## Partition

| Integrator | Pane | Items | G/KILL/OPEN/INV/BET | PD | BD | ADR | GF | UA |
|---|---|---|---|---|---|---|---|---|
| **K-SCI1**: continuum thermodynamics, conversions, kinetics, network topology, spinodal, rates, MD conventions, the model compiler | cc_1 (Claude) | S01, S02, S06, S07, S08, S09, S13, S15, S16, X01 | 470–489 | 410–419 | 650–654 | 140–142 | 70–73 | 101–104 |
| **K-SCI2**: product physics (debonding, capsules, PCM, hazard scaling, species ledger, process reductions, evolving passivity, durability regimes, wet contact), model expansion, manufacturing transfer | wave 2 (Claude) | S03, S04, S05, S10, S11, S12, S14, S17, S18, S19, S20, X03, X04 | 490–509 | 420–429 | 655–659 | 143–145 | 74–77 | 105–108 |
| **K-STAT**: scoring targets, censoring, delayed outcomes, calibration, temporal prognosis, VOI and the experiment action set, split plots, deviations, discrepancy identifiability, markers, confusion sets, selection episodes, power, identified sets | agy_1 (Gemini) | ED-02, ED-03, ED-04, ED-05, ED-06, ED-10, ED-11, ED-12, ED-17, ED-18, ED-19, ED-20, ED-22, X02, X05 | 510–529 | 430–439 | 660–664 | 146–148 | 78–79 | 109–110 |
| **K-DATA**: composition enclosures, shared inputs, protocol cards, Maxwell recovery, equivalence identity, rights, archive evidence, assay products, instrument calibration, the evidence map, re-execution | wave 2 (Gemini or Claude) | ED-01, ED-07, ED-08, ED-09, ED-13, ED-14, ED-15, ED-16, ED-23, ED-24, X06, X08 | 530–549 | 440–449 | 665–669 | 149–151 | 80–81 | 111–112 |
| **K-GOV**: proposition-typed evidence, withdrawal versus the ratchet, open discovery, threshold requalification, generic names, the spec compiler, stopping labels, the longitudinal benchmark, the integration order | cc_2 (Claude) | R01, R02, R03, R04, R05, R06, ED-21, X07, ORDER | 550–569 | 450–459 | 670–674 | 152–155 | 82 | 113–114 |
| **K-ENG**: source admission, worker and job lifetimes, durable commit, runtime profile, resources, hermetic builds, trust root, CAS, cancellation, timing, capacity, sensitivities, store restoration | cod_1 (Codex) | R07, E01–E20 | 570–599 | 460–469 | 675–689 | 156–162 | 83–84 | 115–118 |

**Waves.** Four panes are available: pane 3 is at its weekly limit, and the machine-wide agent cap blocks a new
pane. Wave 1 runs K-ENG, K-GOV, K-STAT and K-SCI1. K-SCI2 and K-DATA start on the first two panes to finish.
Wave-2 integrators build on the wave-1 text, so read the wave-1 logs' cross-integrator notes first.

`ORDER` is the review's closing "Integration order that preserves the full ambition", together with summary §8 (the
five revision groups and the joined scientific demonstration) and summary §1 (the central diagnosis). Cite it as
`(R6X review, integration order)`.

## Reconciliation rules: one owner per shared concept

Where several items share a concept, the owner below writes it once and the others cite that text. Never restate
another owner's definition.

1. **Proposition-typed evidence** (owner K-GOV, R01).
   - K-GOV owns the four dimensions in §48.12 and §49.4: proposition kind, numerical guarantee, empirical
     permission, provider applicability. It also owns the 13 seed rows and KILL-VV-06.
   - The sentence "exact evaluation of an empirical law certifies the evaluation, not the law's physical adequacy"
     lives there once.
   - K-SCI1's X01 compiler emits obligations under this schema. K-DATA's ED-09 (the Prony row) and K-SCI1's S16 (MD
     conventions) cite it.
2. **Constrained thermodynamics and conversions** (owner K-SCI1: S01, S02, S13, and X01's swelling demonstration).
   - In the §12.3 conversion table, K-SCI1 owns the modulus and tangent rows (S02) and the spinodal row (S13).
     K-SCI2 owns the species-conservation row (S10).
   - Edit only your own rows.
3. **Film transport** (owners split by section).
   - K-SCI1 (S09) owns §16.4's moving-domain kinematics, App. E.13 and E.22.
   - K-SCI2 owns §16.4's `MobileSpecies` inventory sentence and the §39.2 ledger (S10), and the §20A reductions (S11,
     S12).
   - K-SCI2's intermediate model (uniform temperature with spatially resolved species and conversion) uses K-SCI1's
     transport contract by citation.
4. **Passivity and energy** (owner K-SCI2).
   - K-SCI2 owns G-RUNG-62 (S03), and G-RUNG-60 and CG0-80 for evolving state (S14).
   - K-SCI1 owns CG0-05, CG0-06 and CG0-09 (S06, S07).
   - X01's evolving-viscoelastic energy rule cites S14's text.
5. **Partial identification** (owner K-STAT, X05). K-STAT owns the identified-set and decision-invariance output in
   §26.6 and §27.4. K-SCI2's capsule and PCM items (S04, S17, S20), K-DATA's ED-09 and K-STAT's own ED-17 and ED-19
   use it.
6. **The experiment action set and VOI** (owner K-STAT: ED-04, X02, ED-18, ED-19, ED-20).
   - K-STAT owns §27.4's VOI rule and the action set. The action set may include:
     - infeasible or deliberately unsuitable diagnostic formulations;
     - calibration standards and blanks;
     - repeats;
     - exposure-order reversals;
     - destructive analyses with descendants;
     - structural measurements;
     - no experiment.
   - Product-choice feasibility stays a terminal-set restriction.
   - K-DATA defines two kinds of object:
     - assay products and residual specimens (ED-23, in §24);
     - instrument calibration state and reference actions (ED-24, in §8.4 and §23.1).

     It registers both as action kinds by citing K-STAT's set. K-DATA's X06 also cites the action set and the X05
     output.
7. **Feasibility states** (owner K-GOV, R03).
   - K-GOV owns `EvaluatorQualified`, `FeasibilityWitnessed`, `InfeasibilityCertified` and `FeasibilityUnknown`, and
     G-GYM-50 and the meaning of `FCHEM-GYM-TASK-UNSATISFIABLE`.
   - K-DATA's ED-01 owns the expression-class certificate and the sound nonlinear enclosure (§31.8, G-DATA-90).
     `InfeasibilityCertified` and lane A02 rely on it, and K-GOV cites ED-01.
8. **Status vocabulary** (owner K-GOV: R02, ED-21).
   - K-GOV owns integrity versus coverage and the registered invalidation event (R02).
   - It also owns `CriterionNotMet`, the scientific conclusion and the portfolio action (ED-21).
   - K-STAT's ED-11 calibration assessment and K-ENG's E20 store restoration use this vocabulary. Do not create a
     third status lattice.
9. **Threshold changes** (owner K-GOV, R04). K-GOV owns the requalification rule (CGR-05, §48.13). K-STAT's ED-22
   cites it.
10. **Calibration, scoring and delayed outcomes** (owner K-STAT: ED-02, ED-03, ED-10, ED-11, ED-12).
    - ED-12 extends R6's single conforming-prognosis definition in §9.7. It does not restate it.
    - K-SCI2's S05 hazard and time identities (§16.8) stay separate and cite ED-12 only where they forecast a crossing
      time.
11. **Selection** (owner K-STAT, ED-20). Keep R6's G-RUNG-140 design, the month-9 shared-cluster family and the seal
    decisions intact. Add the selection episode as the sampling unit.
12. **Experimental units** (owner K-STAT: ED-05, ED-06, ED-22). This covers §25.7, BD-501, INV-GYM-80 and G-GYM-80.
13. **The spec compiler** (owner K-GOV, R06).
    - K-GOV owns BD-600 and ADR-117's authority and timing. K-ENG's E16 and E18 cite it.
    - If K-GOV moves BD-600 earlier, it keeps §56's topological order and the draws-on relations. Its log states the
      new edges for K-ENG.
14. **The engineering state machine** (owner K-ENG).
    - Keep R6's structure: BD-183 records availability, BD-606 qualifies the host, M1–M3 keep their no-runner forms,
      and BD-603 keeps its candidate-pinned checkout.
    - E02's earlier minimal build-runner qualification must not recreate a BD-183 ↔ BD-606 cycle, and it keeps
      BD-008's and BD-009's probe workspaces.
    - E19's sensitivity interface names K-SCI1's X01 as its first scientific consumer.
15. **Archive evidence and re-execution** (owner K-DATA: ED-16, X08).
    - Evidence is qualified by its properties and acquisition mode. Possessing a new lab is not the test.
    - X08's contribution pathway builds on replay capsules and on ED-16. Contributed code meets K-ENG's E09 trust-root
      rule, by citation.
16. **The integration order** (owner K-GOV, ORDER).
    - K-GOV maps the five revision groups and the joined scientific demonstration onto the existing milestones (§54):
      recipe and route → achieved state → protocol trace → noisy observation → compatible explanations → chosen
      intervention → independent confirmation, compared against the components run separately.
    - Strengthen an existing milestone exit where one already fits; never add a parallel milestone ladder.
    - It also records the central diagnosis as one Part 0 rule, the smallest form that works.
17. **Cross-partition edits.** If your fix needs a change in text another integrator owns, do not make it. Write a
    cross-integrator note giving the exact text and why.

## Output

Write `planning/reviews/R6X_<integrator>_LOG.md`, for example `R6X_K-SCI1_LOG.md`, containing:

1. A table: item | priority | type | disposition | plan sections changed | new IDs | note.
2. Verification evidence: your recomputations (numbers in, numbers out) and code citations at pinned revisions.
3. **Decidability statements** for every test you added or changed: (i) defect → failing outcome, (ii) honest →
   passing outcome, (iii) the decision rule.
4. The residue greps you ran and what each found.
5. Counts affected, for the consolidation pass.
6. Cross-integrator notes.

End the log with the line `PASS R6X <integrator> DONE`. Final reply: at most 8 lines.

**Then the lead asks for re-verification.** After all six integrators finish, the lead asks each to re-verify its
own edits by content. Each appends a "Final re-verification" section and the line `PASS R6X <integrator>
REVERIFIED`. A consolidator follows. Then an entry-by-entry audit by a different model family checks that every item
is fully and optimally reflected, with no residue, before the next review round.
