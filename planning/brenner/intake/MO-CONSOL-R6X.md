# Marching order: R6X consolidation (registers, counts, graph, residue, decidability, coverage)

You are the consolidator **C-R6X** for the integration of the R6X external deep review into the FrankenChemistry
plan. Work in the repo `/Users/jemanuel/projects/franken_chemistry`. The plan is
`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`; read it in parts.

**Read first, in this order:**

1. `AGENTS.md`.
2. `planning/reviews/R6X_INTEGRATION_BRIEF.md`. Its hard rules and reconciliation rules 1–17 bind you.
3. All six logs `planning/reviews/R6X_K-*_LOG.md`, especially:
   - the decidability statements;
   - the residue greps;
   - "counts affected";
   - "cross-integrator notes".
4. The review (`R6X_deep_review_external.md`) and its summary (`R6X_summary_external.md`), as needed to check a
   disposition.

**Context.** Six integrators applied the review's 79 items, plus its integration order (ORDER):

| Integrator | Family | Items |
|---|---|---|
| K-SCI1 | Claude | S01, S02, S06, S07, S08, S09, S13, S15, S16, X01 |
| K-SCI2 | Claude | S03, S04, S05, S10, S11, S12, S14, S17, S18, S19, S20, X03, X04 |
| K-STAT | Gemini | ED-02–06, ED-10–12, ED-17–20, ED-22, X02, X05 |
| K-DATA | Gemini | ED-01, ED-07–09, ED-13–16, ED-23, ED-24, X06, X08 |
| K-GOV | Claude | R01–R06, ED-21, X07, ORDER |
| K-ENG | Codex | R07, E01–E20 |

Two irregularities need extra care:
- **K-SCI2 had two agents.** The first edited the plan, then hit a usage limit without writing a log. The second
  reconstructed those edits from the diff, checked each one against its item, and finished the partition. Edits with
  no log entry behind them are most likely in §16.8, §16.9, §20A, §39.2–§39.3 and G-RUNG-60/61/62.
- **Five re-verifications were by proxy.** Only K-SCI2's own agent re-verified its edits. The other five ("Final
  re-verification (by proxy)") were done by a fresh agent from the log alone. Such an agent can miss an edit that
  its log does not describe.

Before their work the plan was `planning/reviews/snapshots/PLAN_R6.md` (commit `758b9b1`). Their re-verified work
is commit `<R6X integration commit>`. To see everything they changed, run
`git diff 758b9b1 <R6X integration commit> -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/tools/`.
- The lead's `planning/tools/r6x_coverage.py` (commit `6b65c21`) is in that diff; it is not integrator work.
- You are the only consolidator, and the whole plan is your region.

## Tasks

1. **Review every integrator edit against its item,** hunk by hunk. Check five things:
   - Does it do what the log claims?
   - Is it coherent with the rest of the plan and with the other integrators' edits?
   - Does it loosen no epistemic rule?
   - Is it sized to the item's type (definite error, contract risk or enhancement)?
   - Does it keep the ambition and the architecture the review asks to preserve?

   Pay most attention to the P0 items:
   - R01–R04;
   - S01–S04, S06, S07, S11, S13;
   - ED-01–ED-03;
   - E01, E02, and any other E item the review marks P0.

   Correct a fix that is wrong, incomplete or needlessly large, and state why.
2. **Check every decidability statement.** For each test the integrators added or changed, recompute (i) the
   defect's failing outcome and (ii) the honest arm's passing outcome with python3 under `$TMPDIR/c-r6x/`. Then
   confirm (iii) that the plan states the decision rule exactly as the log does. A test with no statement, or with a
   statement that does not hold, is a finding for you to fix.
3. **Check reconciliation rules 1–17.** Each shared concept must have exactly one owning definition, which the others
   cite. Where two integrators' edits disagree or both define the concept, make them agree and keep the owner's text.
4. **Verify every "cross-integrator notes" item** in the six logs. Apply each one, or record why none is needed.
5. **Check for concurrent-write losses.** For every item, confirm that the final plan carries the change its log
   describes. A log claim with no matching plan text is a lost edit: reapply it.
6. **Check coverage.** Run `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md
   COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`. It must exit 0. Then spot-check ten items at random
   (`python3 -c "import random; random.seed(66); print(sorted(random.sample(range(80),10)))"` gives positions in the
   tool's item order). For each, confirm a normative rule, an executable acceptance test and no residue.
7. **Recount every stated count from the text itself,** never from the logs, and correct it. Write a counter under
   `$TMPDIR/c-r6x/` and record its output. Recount:
   - the App. K total and family headers;
   - §50.0 and §51.0;
   - §53.0 and the §53.2 owner packet;
   - §29.6 and the glossary;
   - §48.0 and §48.14;
   - the Part VIII and Part IX maps;
   - §56's bead and edge counts;
   - every count in the Part 0 and Part I summaries.
8. **§0.6.1 and the version row.**
   - Add an R6X row:
     - the external deep review of PLAN_R5;
     - 71 items and 8 extensions, plus the integration order;
     - the six integrators with dispositions from their logs, then this consolidation (Claude);
     - churn PLAN_R6 → your final line count, with the bead and edge counts.
   - Keep R7 as "Pending". The lead freezes `PLAN_R6X`.
   - The version row becomes 0.8, incorporating R1–R6 and R6X.
9. **Residue sweep across the whole plan** for every rule R6X replaced. Fix true residue and leave correct uses alone.
   At minimum, check for:
   - a seed row or claim class assigned by nearest enum rather than by proposition (R01);
   - a ratchet that forbids withdrawal under an invalidation event (R02);
   - "no positive-control card ⇒ unsatisfiable" (R03);
   - "tightening is free" or "a tighter threshold is always admissible" (R04);
   - µ without the pΩ term, or fixed-F ∂/∂C after substituting C(J) (S01);
   - a modulus "rescaled by J" or divided by the volume ratio (S02);
   - work or peak stress required to be monotone in rate for passive rheology (S03);
   - a DSC enthalpy ratio read as the intact-shell fraction (S04);
   - k_f/k_r = K without standard-state factors, cycle-only consistency, or 10⁻¹² |G| (S06, S07);
   - thermal Biot number used as proof of composition or cure uniformity (S11);
   - "every species is conserved" (S10);
   - "extrema at polytope vertices" for a general composition expression (ED-01);
   - a capped IPCW score presented as the population score (ED-02);
   - a reveal-order monitor without a registered filtration (ED-03);
   - zero VOI for an infeasible candidate (ED-04);
   - "Calibrated{n, coverage}" as full calibration (ED-11);
   - a versioned equivalence ID required to stay identical (ED-13);
   - the provisional noncommercial default (ED-15);
   - "no new lab ⇒ no validation" (ED-16);
   - a criterion miss written as disproof (ED-21);
   - per-attempt cgroups for a warm worker (E01);
   - jobs-only build caps called a hard envelope (E02);
   - "acknowledged prefix" (E05);
   - `update-ref` onto a checked-out branch (E10);
   - "charged wall never exceeds the interval union" as the only accounting check (E15);
   - "every task starts no later" under added capacity (E16).

## Rules

- Edit the plan with targeted exact-string edits only (the Edit tool). Never use scripts, `sed -i` or whole-file
  rewrites. You may fix `planning/tools/check_beads_dag.py` only if an integrator left a claimed check that the code
  does not run.
- Never delete any file.
- Do not loosen any epistemic rule. Do not reduce scope. Do not renumber IDs.
- New IDs only if a fix truly needs them: block 600–609 (PD-470–474), each with its register row and an App. K row.

## Finish

Run:

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?`
- `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`
- `python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews; echo exit=$?`

Also check that the code fences are balanced.

Write `planning/reviews/R6X_CONSOLIDATION_LOG.md` with:

- the hunk review, giving each correction and its evidence;
- the decidability check, one row per test, recomputed;
- the reconciliation-rule check;
- the cross-integrator items;
- the presence check;
- the coverage spot-check;
- the counts table;
- the residue sweep;
- the checker outputs.

End it with the line `PASS C-R6X DONE planning/reviews/R6X_CONSOLIDATION_LOG.md`.
