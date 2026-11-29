# R7 fix integration: brief for the integrators

## Context

**Plan.** `/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. At dispatch it is
byte-identical to `planning/reviews/snapshots/PLAN_R6X.md` (16,904 lines, v0.8; SHA-256 prefix `4ad4f9f26c0df6ab`;
commit `daa9f03`). The reviews' line numbers are therefore correct at the start. They drift as integrators edit, so
always locate text by **content**.

**Sources (all in `planning/reviews/`).** Round R7, ordered by `../brenner/intake/MO-07-plan-review-R7.md`, combined
a fresh review with the entry-by-entry audit of the R6X integration:

| Review | Lens and audit partition | Verdict | Findings |
|---|---|---|---|
| `R7_agy_1.md` (Gemini) | the science; audits K-SCI1 and K-SCI2 | NOT STEADY | 14: 5 High, 6 Medium, 3 Low |
| `R7_cc_7.md` (Claude) | coherence for the first implementer; audits K-STAT and K-DATA; R3X re-trace | NOT STEADY (narrowly) | 12: 1 High, 7 Medium, 4 Low |
| `R7_cc_8.md` (Claude) | the §56 walk under the default hosts; audits K-ENG | NOT STEADY | 8: 3 High, 3 Medium, 2 Low |
| `R7_cc_9.md` (Claude) | every number R6X added; §54/§56 gate-phase consistency | STEADY | 11: 6 Medium, 5 Low |
| `R7_agy_2.md` (Gemini) | governance coherence; audits K-GOV | NOT STEADY | 10: 3 High, 6 Medium, 1 Low |

In total there are **55 findings: 12 High, 28 Medium, 15 Low**. agy_2 landed after wave 1 was dispatched, so its
findings and their rules are listed at the end. `planning/tools/fix_manifest.py`
located every quoted old-text block exactly once, except cc_8's, which quotes its text inline: locate those by
content. Findings that share plan lines or a concept go to one integrator (the reconciliation rules below).

**Why this pass matters more than the last.** R7 is the last plan round before the beads. After this pass and a
consolidation, `docs/delivery/import_beads.py` turns every §56 row into a `br` issue, and polishing rounds then expand
each bead from the sections it cites. A wrong rule, an unsatisfiable "Done when" or a fixture with a missing
parameter would be copied into an issue and then elaborated. Give such defects the most care.

## Your job, per finding you own

1. **Verify before applying.** Confirm that the problem exists in the current plan text. Then judge the fix:
   - Numerical and statistical claims: recompute with python3 under `$TMPDIR/<your-name>/`. Check any counterexample
     the reviewer gives. A reviewer's number is a claim, not a fact.
   - Code claims: check the pinned code read-only (`git -C /Users/jemanuel/projects/<repo> show <rev>:<path>`). Never
     run builds or mutating commands in sibling repos.
   - Physics claims: state the form of the equation you are checking (enthalpy or temperature form, molar or mass
     basis, ideal or real phase) before you call it wrong. A term can be exact in one form and wrong in another.
2. **Make the smallest sufficient fix.** Prefer, in this order:
   1. correcting or scoping the existing text;
   2. citing an existing gate, PD, GF or bead;
   3. adding a clause to an existing row;
   4. and only then, a new mechanism (a new arm, fixture, PD, field, edge or bead).

   Where the plan promises more than it can test, narrow the promise rather than build new machinery. Never fix a
   defect by loosening an epistemic rule. Correct a wrong rule; never weaken a right one.
3. **Write a decidability statement for every test you add or change** (gate arm, PD, GF, honest or negative control,
   "Done when" check). Put it in your log, not in the plan:
   - (i) the defect input and its computed failing outcome;
   - (ii) the honest input and its computed passing outcome;
   - (iii) the decision rule that separates them, with any threshold.

   If you cannot compute (i) and (ii), the test is not decidable as written: fix that first.
4. **Sweep the whole plan for residue** of the concept you changed. Check the summaries in Part 0 and Part I, the
   §50–§54 tables, the §56 beads, the glossary and App. K. Fix residue in rows no other integrator owns. Record
   residue in another integrator's rows under "cross-integrator notes".
5. **Log** every finding: `Applied`, `Applied with correction`, `Rejected` (with evidence) or `Merged into <id>`.

**R7 is the last plan round before the beads.** After this pass and a consolidation, `docs/delivery/import_beads.py`
turns every §56 row into a `br` issue with the same edges, and each bead's "Done when" is copied verbatim. So:
- a "Done when" must be satisfiable by the bead's ancestors under the default hosts, or name the branch record that
  covers the case;
- a bead row must stay parseable: keep the column layout, and keep each BD id, its dependency list and its work
  package in their own cells;
- after any bead or edge edit, run both `python3 -I planning/tools/check_beads_dag.py
  COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?` and `python3 -I planning/tools/check_plan_ids.py
  COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`.

## Hard rules

- **Targeted exact-string edits only, for the plan.**
  - Claude: the Edit tool.
  - Gemini: the `replace` tool with exact `old_string`.
  - Never use `write_file`, scripts, `sed -i`, redirects or a whole-file rewrite on the plan.
  - Re-read the region before each edit. Others edit the same file concurrently. If an edit misses, re-read and
    retry. Never revert, reflow or tidy text you do not own. Keep each edit small and local.
- **Usage limits are tight.** Work directly and run at most two subagents at once.
- **Never delete any file.** That includes files you create. Write only to the plan and to your own log, plus the
  files your row of the partition names.
- **New IDs.**
  - Use a finding's proposed ID (from the reviewer's block) after a grep confirms it is unused; otherwise use your
    block below.
  - Every new ID gets its owning register row and an Appendix K row. The owning registers are §50 gates, §51 kills,
    §53 OPEN plus the §53.2 owner packet for OPEN-OWN, §29.6 refusal codes, App. J ADRs and the §56 bead table.
  - New beads are discouraged. One that is truly needed takes your BD block, sits above its first dependent,
    depends only on earlier rows, and names its tests and gates.
- **No summary-count edits.** List the counts you affect in your log; the consolidation pass recounts them.
- **Style.**
  - FACT / DESIGN / TARGET / OPEN / HYPOTHESIS labels, and prose wrapped at about 118 characters.
  - Provenance "(R7 review)"; when a fix completes an R6X item, "(R6X review, <item>)"; an R3X entry, "(R3X review,
    <entry>)".
  - No other review-process chatter.
- **Bead edits** keep §56 in topological order. A cycle, an unknown dependency or a work-package draws-on drift
  (§55.1) that you introduce is yours to fix. Prefer edges that stay inside a work package or follow an existing
  draws-on relation.

## Output

Write `planning/reviews/R7_FIX_<integrator>_LOG.md` containing:

1. A table: finding | severity | disposition | plan sections changed | new IDs minted | note.
2. Corrections made to proposed fixes, with the evidence (recomputations, code citations).
3. **Decidability statements** for every test you added or changed.
4. Counts affected, for the consolidation pass.
5. Cross-integrator notes.

End the log with the line `PASS R7-FIX <integrator> DONE`. Final reply: at most 8 lines.

After all integrators finish, the lead asks each to re-verify its own edits by content. Each then appends
"Final re-verification" and the line `PASS R7-FIX <integrator> REVERIFIED`.

**Independence.** No integrator takes the findings of its own model family's review, with one exception, recorded
here because of capacity: Codex is at its usage limit until 2026-12-05 and only one Gemini pane exists. So:
- Claude integrates Gemini's findings (F-SCI-A, F-SCI-B, F-GOV).
- Gemini integrates every Claude-found High finding and its coupled findings (F-GEM).
- **F-STAT** is a fresh Claude context that integrates Claude-found Medium and Low findings. It is the exception. To
  compensate, after F-GEM, Gemini audits F-STAT's dispositions and its decidability statements.

## Partition

| Integrator | Pane | Findings | ID block (G, KILL, OPEN, INV, BET) | Other blocks |
|---|---|---|---|---|
| **F-SCI-A**: equations, constants and fixtures | cc (Claude), pane 2 | R7-agy_1-02 (H), -03 (H), -04 (H), -10, -11, -12; R7-cc_9-09 | 660–674 | PD-505–509; GF-83–84; BD-676–677; ADR-163–164 |
| **F-SCI-B**: science residue, GF-73, milestone rows | cc (Claude), pane 3 | R7-agy_1-01 (H), -05 (H), -06, -07, -08, -09, -13, -14; R7-cc_9-06, -07, -10 | 675–689 | PD-510–514; GF-85–86; BD-678–679; ADR-165–166 |
| **F-STAT**: statistics and data (Claude-found) | cc (Claude), pane 1 | R7-cc_7-02 … -12; R7-cc_9-02, -03, -04, -05, -11 | 690–704 | PD-515–519; GF-87–88; BD-680–681; ADR-167–168; NL-76–77 |
| **F-GEM**: delivery, the bead graph, the checker; ED-12 | agy (Gemini), pane 5, after agy_2 | R7-cc_8-01 (H), -02 (H), -03 (H), -04 … -08; R7-cc_7-01 (H); R7-cc_9-01 | 705–719 | PD-520–524; GF-89–90; BD-682–683; ADR-169–170 |
| **F-GOV**: governance (Gemini-found) | cc (Claude), first free pane, after agy_2 | every R7-agy_2 finding; R7-cc_9-08 | 720–734 | PD-525–529; GF-91–92; BD-684–685; ADR-171–172; NL-78–79 |

Files beyond the plan and your log: F-GEM may edit `planning/tools/check_beads_dag.py` and
`planning/tools/plan_beads_parse.py` (R7-cc_8-05). If it changes `plan_beads_parse.py`, it must also run
`python3 -I docs/delivery/import_beads.py --help` and confirm the importer still loads it.

## Reconciliation rules for findings that share a concept

1. **The gas constant and every number that depends on it** (F-SCI-A: R7-agy_1-04, -02, -03).
   - One value of R, in App. E, as the plan's constant of record. Recompute every printed fixture value that uses R
     plan-wide (GF-50, GF-70, GF-77, CG0-05 and any others you find) with that value. Fix the fixture or the
     constant, whichever is wrong; do not loosen a tolerance to absorb the offset.
   - F-SCI-B (R7-agy_1-14 on G-RUNG-50) changes wording and normalization only; any number in G-RUNG-50 that depends
     on R is F-SCI-A's to recompute.
2. **The open-system first law** (F-SCI-A: R7-agy_1-02). The plan writes a temperature form with C = Σ nᵢ·c̄_p,i;
   in that form the pressure term is α_T·T·V·dp/dt, which equals V·dp/dt only for an ideal gas. Correct the general
   statement, and check GF-77's sign convention for ṁ against its own result (T = 227.357 K). Add a condensed-phase
   arm only if the existing arms cannot fail the wrong term.
3. **Mechanical fixtures** (F-SCI-A: R7-agy_1-03). GF-70 must name the tangent and the protocol that its moduli are
   defined by, and compare at a tolerance the stated precision supports.
4. **GF-73** (F-SCI-B: R7-agy_1-05, R7-cc_9-06). One complete parameterization (starting point, bias form,
   estimator, sample size), recomputed with your own code; every target in G-RUNG-66 follows from it.
5. **G-RUNG-50** (F-SCI-B: R7-agy_1-14, R7-cc_9-10). One fix for the normalization and PD-410.
6. **Residue of S09, S10 and S11 in beads and summaries** (F-SCI-B: R7-agy_1-01, -13, R7-cc_9-07). BD-304's "Done
   when" uses S11's admission rule and S09's kinematic form, and states which water view it reads (S10). The §29.6
   RUNG row names every owning crate.
7. **Milestone rows and §56.6** (F-SCI-B: R7-agy_1-08, -09, R7-cc_9-07).
   - §54.0 rule 2 makes §50's phase column the register of record; each milestone list names its exit-critical
     gates. Apply that rule to the four new M5 and Month-30 kills and gates. Do not paste IDs the rule does not
     require.
   - Every §56.6 row whose work draws on WP-41 names it, consistent with §55.1. This also closes C-R6X's open risk on
     the M3 sensitivity row.
8. **The crossing forecast** (F-GEM: R7-cc_7-01, R7-cc_9-01). One fix for ED-12's marginal-only bound and its
   `absorbing` field, with a gate arm that exercises the field. The reviewers disagree on severity (High versus
   Medium). Record your own call and its evidence; the fix is needed either way.
9. **`IdentifiedResult` and decision invariance** (F-STAT: R7-cc_7-02, -04, R7-cc_9-04, -05).
   - K-STAT's contract (§26.6, §27.4) is the one definition. Define the type there once and make every other use
     cite it.
   - Decision invariance is certified over the identified set, not over a finite list of fitted spectra. State the
     compatibility tolerance.
10. **The calibration assessment** (F-STAT: R7-cc_7-05, R7-cc_9-02, -03). One honest positive control for G-CLM-07
    (c), and α spent across maturity cohorts. One decidability statement each.
11. **Phase-column residue in §50** (F-STAT: R7-cc_9-11, with R7-cc_9-05 on G-DATA-12†). Correct the rows the finding
    lists; other integrators do not touch §50 phase columns.
12. **Builds under the default hosts** (F-GEM: R7-cc_8-01).
    - RULE 1.1 (AGENTS.md; plan Part 0 rule 9; §46) enforces the run envelope by cooperative and sampled caps
      everywhere, and as a hard limit only at a qualified host's OS boundary, whose receipt says which limit was
      enforced. A rule that makes every build `Unavailable` on a default host contradicts that.
    - The fix keeps every receipt honest about which limit was enforced. It must not invent an owner ruling.
      - If the walk needs an owner answer, bind it to an existing OPEN-OWN item, with its fail-closed default,
        deadline and §53.2 packet entry.
      - Or state the default-host branch explicitly.
    - Make §0.4 item 16, OPEN-OWN-01, §46.1, §54.1 and §54.16 agree.
13. **Bead order** (F-GEM: R7-cc_8-02, -03, -04).
    - A bead that owns a gate arm must have, among its ancestors, the beads that supply the records and paths the
      arm exercises. Otherwise, split the arm to a later bead that has them.
    - A new edge across work packages must follow an existing §55.1 draws-on relation, or route through an existing
      upstream bead. Check the §56.1 chain lengths and its strongly-connected-component sentence after each edge, and
      run the checker each time.
    - A permanent fence needs a lifting bead or an explicit statement that it stays.
14. **The checker** (F-GEM: R7-cc_8-05). Each new assertion gets a mutated-plan negative control that exits 1 with
    the intended diagnostic, and the real plan must exit 0. Record the runs in your log.
15. **Refusal codes.** Any refusal you add or edit uses a canonical `FCHEM-<AREA>-<CODE>` name from §29.6, never a
    retired numeric alias.

## agy_2's findings (F-GOV)

agy_2 audited K-GOV (R01–R06, ED-21, X07, ORDER) and walked the R6X status vocabulary through three gates. Its call
is **NOT STEADY**, for three High findings in R6X-added governance text:
- **R7-agy_2-01:** §49.1's `provider_scope: null` rule and stale `X-Exact` wording in §48.12 put inapplicable gates
  into M0 seed rows' `gate_battery` (BD-059).
- **R7-agy_2-02:** §48.12 maps `proposition_kind: refusal` only to the chaotic-trajectory claim class, breaking
  J-B-02 and every non-chaotic refusal row (BD-059, BD-066).
- **R7-agy_2-03:** BD-600 keeps a flat six-variant outcome enum that contradicts §54.0 rule 7 and BD-610's
  three-field status record.

F-GOV owns R7-agy_2-01 … -10 and R7-cc_9-08. Its further rules:

16. **Seed rows and proposition kinds** (F-GOV: R7-agy_2-01, -02, -06, -10). §48.12 is the one owner of the
    proposition-kind → claim-class map, and §49.1–§49.4 cite it. Every M0 seed row and J0 example in §49.2 must get
    an applicable `gate_battery`; check each with the rule as you rewrite it. A refusal row maps to the claim class
    of the proposition refused, not to one upstream class.
17. **One status vocabulary** (F-GOV: R7-agy_2-03, -04). §54.0 rule 7 owns the outcome and status record. BD-600's
    outcome type, BD-610 and the §50.4 wedge rows cite it, and G-VV-102's single-definition rule then holds for
    G-WEDGE-00 … -02 and §37.5.
18. **Shared rows.**
    - §54.12's Month-30 calendar row is shared. F-SCI-B adds the four R6X kills and gates (R7-agy_1-08); F-GOV adds
      X07's (R7-agy_2-07, R7-cc_9-08). Each edits only its own IDs in the row, re-reading the row first.
    - For R7-agy_2-08, F-GOV fixes the wording: BD-675 in the §56.0 id list and §54.16 item 3, and a next-id rule
      in §56.6 that cannot collide.
    - It does not change the bead counts in §56.0 or §56.7 item 1. This pass may mint beads, so C-R7 recounts and
      writes them; list them under "counts affected".
    - F-GEM owns the rest of §54.16.
