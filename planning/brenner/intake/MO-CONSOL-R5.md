# Marching order: R5 consolidation (registers, counts, graph, residue)

You are the consolidator **C-R5** for round R5 of the FrankenChemistry plan. Work in the repo
`/Users/jemanuel/projects/franken_chemistry`. The plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`; read it in parts.

**Read first, in this order:**

1. `AGENTS.md`.
2. `planning/reviews/R5_FIX_INTEGRATION_BRIEF.md`. Its hard rules bind you.
3. All four logs `planning/reviews/R5_FIX_J-*_LOG.md`, especially their "counts affected" and "cross-integrator
   notes" sections.
4. The three R5 reviews (`R5_agy_1.md`, `R5_cc_5.md`, `R5_cod_1.md`), only as needed to check a disposition.

**Context.** Four integrators applied the 32 R5 findings (6 High):
- J-DEL (Codex): delivery, wiring and the bead checker;
- J-STAT1 and J-STAT2 (Claude): statistics and science;
- J-EPI (Gemini): epistemic residue.

The plan before their work is `planning/reviews/snapshots/PLAN_R4.md` (commit `11e549e`); their re-verified work
is commit `7524191`. Dispositions: 8 applied, 23 applied with correction, 1 merged, 0 rejected (the `7524191`
message says 22; 23 is right). `git diff 11e549e --
COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/tools/` shows everything they changed. You are the only
consolidator, and the whole plan is your region.

## Tasks

1. **Review every integrator edit against its finding.** Read the full diff hunk by hunk:
   - Does each fix do what the log claims?
   - Is it coherent with the rest of the plan?
   - Does it loosen no epistemic rule?

   Pay most attention to the six High findings (R5-agy_1-01, -02; R5-cod_1-01, -02, -03, -04). Correct a fix that is
   wrong or incomplete, and state why. For a numerical or statistical fix, recompute it with python3 under
   `$TMPDIR/c-r5/`.
2. **Check the reconciliation rules.** Confirm that rules 1–9 of the brief hold across partitions: the utility-kill
   doctrine, the route→product analysis lock, the qualified prognosis, CG0-80, no-runner semantics, the checker's
   claims in §56.1/§56.7/BD-003, DSR hosting, and the §54.4 citations. Where two integrators' edits disagree, make
   them agree.
3. **Verify every "cross-integrator notes" item** in the four logs. Apply each one not yet addressed, or record why
   none is needed. Several are already known:
   - §39.4 row 10 still says "`FCHEM-DUR-SERVICE-LIFE` for any field time". J-EPI and J-STAT1 both flagged it; it
     needs rule 3's conforming-`ConditionalPrognosis` exemption.
   - §23.3 PROT-AGE-06's radiant-dose refusal: check it against the same exemption.
   - Several S15 sites (§9.8 G-DUR-61, the §39.2 struct comment, §50.2 G-DUR-61, the §56.6 M3 row) call
     `SurfaceTransitionCard`s "measured cards". Under D11 they are calibrated cards fitted to measured series.
   - The §45.1 INV-SUB-12 body says "neither is ever stronger than its weakest owner" for numerical semantics.
   - §54.4 and §54.5 do not cite G-DUR-60 arm (a) (BD-404, M2) or G-RUNG-61's M2 synthetic arms by ID (J-STAT2,
     note 2).
3a. **Concurrent-write losses.** During the pass, one integrator's applied edit silently disappeared after another
   pane's write, and each integrator then re-verified its own edits (each log's section 5). For every finding, check
   that the final plan carries the change its log describes. Treat a log claim with no matching plan text as a lost
   edit, and reapply it.
4. **Recount every stated count from the text itself,** never from the logs, and correct it. Write a small python3
   counter under `$TMPDIR/c-r5/` and record its output in your log. The counts are:
   - the App. K total and every family header;
   - the §50 and §51.0 totals, and §51.0's per-family counts;
   - §53's OPEN counts and the §53.2 owner packet;
   - §29.6's catalogue totals;
   - the glossary term count;
   - the §48 section-map counts;
   - the Part VIII and Part IX map rows;
   - the §56 bead and edge counts;
   - every count in the Part 0 and Part I summaries.
5. **§0.6.1 and the version row.**
   - The snapshot list becomes R0–R5. PLAN_R5 is the plan after this consolidation; the lead freezes it.
   - Add an R5 row: one reviewer per family (agy_1 Gemini, cod_1 Codex, cc_5 Claude); verdicts NOT STEADY, NOT
     STEADY, STEADY; 32 findings (6 High, 12 Medium, 14 Low); the R3X sample result (10 REFLECTED, 5 PARTIAL, 0
     MISSING); four integrators (J-DEL Codex, J-STAT1 and J-STAT2 Claude, J-EPI Gemini), with dispositions
     summarized from the logs; and this consolidation (Claude).
   - In the churn cell, give PLAN_R4 15,054 → the line count after your work, and the bead and edge counts.
   - Add R6 as "Pending".
   - The version row becomes 0.6, incorporating R1–R5.
6. **Residue sweep across the whole plan** for every rule R5 replaced. Fix true residue and leave correct uses alone.
   At minimum:
   - a comparative or utility win (or a utility miss) that creates, blocks or revokes an `EndpointValidation` or a
     grant;
   - "no predictive claim" or refusals as the consequence of a utility kill;
   - M1 beads that execute the worker with no no-runner form;
   - KILL-WK-03 described without the no-runner branch, if J-DEL kept that routing;
   - G-WK-07's status tied to G-WK-01;
   - FCHEM-DUR-SERVICE-LIFE triggered by a qualified `ConditionalPrognosis`;
   - "measured Prony" or "measured WLF" for fitted cards;
   - "names the next measurement" without the evidence-action-plan wording;
   - "only replay scope is ordered";
   - "not new code" or "without new crates" claims beside §37.6's two-level contract;
   - PROT-AGE-07 "measured only";
   - the earliest-DUR4 wording at M6.

## Rules

- Edit the plan with targeted exact-string edits only (the Edit tool). Never use scripts, `sed -i` or whole-file
  rewrites. You may fix `planning/tools/check_beads_dag.py` only if J-DEL left it claiming a check it does not run.
- Never delete any file.
- Do not loosen any epistemic rule. Do not renumber IDs.
- New IDs only if a fix truly needs them: block 380–389 (PD-365–369), each with its register row and an App. K row.

## Finish

Run:

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?`
  (it must now exit 0 on success and non-zero on failure)
- `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`

Also check that the code fences are balanced.

Write `planning/reviews/R5_CONSOLIDATION_LOG.md` with:

- the hunk review: each correction made, with its evidence;
- the reconciliation-rule check;
- the cross-integrator items and their dispositions;
- the counts table (old → new);
- the residue sweep: each grep, its hit count and the disposition;
- the checker outputs.

End the log with a final line: `PASS C-R5 DONE planning/reviews/R5_CONSOLIDATION_LOG.md`.
