# Marching order: R6 consolidation (registers, counts, graph, residue, decidability)

You are the consolidator **C-R6** for round R6 of the FrankenChemistry plan. Work in the repo
`/Users/jemanuel/projects/franken_chemistry`. The plan is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`; read it in parts.

**Read first, in this order:**

1. `AGENTS.md`.
2. `planning/reviews/R6_FIX_INTEGRATION_BRIEF.md`. Its hard rules bind you, including the smallest-sufficient-fix
   rule.
3. All four logs `planning/reviews/R6_FIX_J-*_LOG.md`, especially their decidability statements, "counts affected"
   and "cross-integrator notes".
4. The three R6 reviews (`R6_agy_1.md`, `R6_cod_1.md`, `R6_cc_6.md`), as needed to check a disposition.

**Context.** Four integrators applied the 24 R6 findings (6 High):

| Integrator | Model family | Scope |
|---|---|---|
| J-DEL | Codex | delivery, DSR, the bead checker, the milestone lists |
| J-STAT1 | Claude | selection, seals and route statistics |
| J-STAT2 | Claude | fixtures, durability and frequency-domain controls |
| J-EPI | Gemini | residue and labels |

Before their work the plan was `planning/reviews/snapshots/PLAN_R5.md` (commit `8b8321b`). Their re-verified work
is commit `e397f7e`. Dispositions: 8 applied, 16 applied with correction, 0 merged, 0 rejected; one ID minted
(PD-395); edges 667 → 671. Re-verification covered 140 plan regions plus 18 tool edits. The `e397f7e` message says
"158 plan regions", but 158 is the total including the tool edits. `git diff 8b8321b -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
planning/tools/` shows everything they changed. You are the only consolidator, and the whole plan is your region.

## Tasks

1. **Review every integrator edit against its finding,** hunk by hunk. Check four things:
   - Does it do what the log claims?
   - Is it coherent with the rest of the plan?
   - Does it loosen no epistemic rule?
   - Is it the smallest sufficient fix?

   Pay most attention to the six High findings (R6-agy_1-01, -02, -03; R6-cod_1-01, -02, -03). Correct a fix that is
   wrong, incomplete or needlessly large, and state why.
2. **Check every decidability statement.** For each test the integrators added or changed, recompute (i) the defect's
   failing outcome and (ii) the honest arm's passing outcome with python3 under `$TMPDIR/c-r6/`. Then confirm (iii)
   that the plan text states the decision rule exactly as the log does. A test with no statement, or with a
   statement that does not hold, is a finding for you to fix.
3. **Check the reconciliation rules.** Confirm that rules 1–9 of the brief hold across partitions. Where two
   integrators' edits disagree, make them agree.
4. **Verify every "cross-integrator notes" item** in the four logs. Apply each one, or record why none is needed.
5. **Check for concurrent-write losses.** For every finding, confirm that the final plan carries the change its log
   describes. A log claim with no matching plan text is a lost edit: reapply it.
6. **Recount every stated count from the text itself,** never from the logs, and correct it. Write a counter under
   `$TMPDIR/c-r6/` and record its output. Recount:
   - the App. K total and family headers;
   - §50.0 and §51.0;
   - §53.0 and the §53.2 owner packet;
   - §29.6 and the glossary;
   - §48.0 and §48.14;
   - the Part VIII and Part IX maps;
   - §56's bead and edge counts;
   - every count in the Part 0 and Part I summaries.
7. **§0.6.1 and the version row.**
   - The snapshot list becomes R0–R6; the lead freezes PLAN_R6.
   - Add an R6 row:
     - reviewers agy_1 (Gemini), cod_1 (Codex) and cc_6 (Claude), with verdicts NOT STEADY, NOT STEADY and STEADY;
     - 24 findings (6 High, 12 Medium, 6 Low);
     - the R3X results: R5's five PARTIAL entries all REFLECTED; the fresh seed-6 sample 10 REFLECTED, 5 PARTIAL, 0
       MISSING;
     - the four integrators with dispositions from their logs, then this consolidation (Claude);
     - churn PLAN_R5 15,206 → your final line count, with the bead and edge counts.
   - Add R7 as "Pending".
   - The version row becomes 0.7, incorporating R1–R6.
8. **Residue sweep across the whole plan** for every rule R6 replaced. Fix true residue; leave correct uses alone. At
   minimum, check for:
   - M2–M3 beads that need the worker on a no-runner projection with no no-runner form;
   - BD-183 running a qualified-host arm;
   - a qualified-host bead without its qualifying ancestor;
   - DSR qualification without `.deps/` materialization or the dirty-worktree refusal;
   - "Slot admissions (G-RUNG-06, -40)";
   - "passivity and causality (CG0-10)";
   - a conforming-prognosis site whose refusal code or exemption differs from §9.7;
   - an M5 no-field-time sentence without the exemption;
   - "Through-Tg … only from a measured master curve";
   - [503]'s "C1 pairing";
   - an undefined "false-transfer rate".

## Rules

- Edit the plan with targeted exact-string edits only (the Edit tool). Never use scripts, `sed -i` or whole-file
  rewrites. You may fix `planning/tools/check_beads_dag.py` or `plan_beads_parse.py` only if J-DEL left a claimed
  check that the code does not run.
- Never delete any file.
- Do not loosen any epistemic rule. Do not renumber IDs.
- New IDs only if a fix truly needs them: block 460–469 (PD-400–404), each with its register row and an App. K row.

## Finish

Run:

- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md; echo exit=$?`
- `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`

Also check that the code fences are balanced.

Write `planning/reviews/R6_CONSOLIDATION_LOG.md` with:

- the hunk review, giving each correction and its evidence;
- the decidability check, one row per test, recomputed;
- the reconciliation-rule check;
- the cross-integrator items;
- the presence check;
- the counts table;
- the residue sweep;
- the checker outputs.

End it with the line `PASS C-R6 DONE planning/reviews/R6_CONSOLIDATION_LOG.md`.
